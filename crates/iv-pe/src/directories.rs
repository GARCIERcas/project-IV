//! PE32+ metadata only. All references must lie in file-backed section data.
use super::{Bytes, Error, Image};
use std::collections::BTreeSet;

const LIMIT: usize = 4096;
#[derive(Debug, PartialEq, Eq)]
pub enum Symbol {
    Name { hint: u16, name: String },
    Ordinal(u16),
}
#[derive(Debug, PartialEq, Eq)]
pub struct Import {
    pub library: String,
    pub symbol: Symbol,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Target {
    Address(u32),
    Forwarder(String),
}
#[derive(Debug, PartialEq, Eq)]
pub struct Export {
    pub ordinal: u32,
    pub name: Option<String>,
    pub target: Target,
}

struct View<'a> {
    data: &'a [u8],
    sections: &'a [super::Section],
}
impl<'a> View<'a> {
    fn tail(&self, rva: u32) -> Result<&'a [u8], Error> {
        let index = self.sections.partition_point(|s| s.rva <= rva);
        let s = &self.sections[index.checked_sub(1).ok_or(Error::Bounds)?];
        let offset = rva - s.rva;
        let length = s.virtual_size.min(s.file_size);
        if offset >= length {
            return Err(Error::Bounds);
        }
        // Parent parser checked section.offset + file_size against file length.
        Ok(&self.data[(s.offset + offset) as usize..(s.offset + length) as usize])
    }
    fn block(&self, rva: u32, length: usize) -> Result<Bytes<'a>, Error> {
        Ok(Bytes(self.tail(rva)?.get(..length).ok_or(Error::Bounds)?))
    }
    fn name(&self, rva: u32, limit: usize) -> Result<String, Error> {
        let bytes = self.tail(rva)?;
        let n = bytes
            .iter()
            .take(256.min(limit))
            .position(|b| *b == 0)
            .ok_or(Error::Name)?;
        if n == 0 || !bytes[..n].iter().all(u8::is_ascii_graphic) {
            return Err(Error::Name);
        }
        String::from_utf8(bytes[..n].to_vec()).map_err(|_| Error::Name)
    }
}

#[derive(Clone, Copy, Default)]
struct Directory {
    start: u32,
    end: u32,
}
impl Directory {
    fn size(self) -> usize {
        (self.end - self.start) as usize
    }
}

pub(super) fn inspect(
    bytes: &Bytes<'_>,
    base: usize,
    flags: u16,
    image: &mut Image,
) -> Result<(), Error> {
    let view = View {
        data: bytes.0,
        sections: &image.sections,
    };
    let mut dirs = [Directory::default(); 16];
    for i in 0..16 {
        let start = bytes.dword(base + i * 8)?;
        let len = bytes.dword(base + i * 8 + 4)?;
        if start == 0 && len == 0 {
            continue;
        }
        if !matches!(i, 0 | 1 | 3 | 5 | 12) || start == 0 || len == 0 {
            return Err(Error::Unsupported);
        }
        let end = start.checked_add(len).ok_or(Error::Bounds)?;
        view.block(start, len as usize)?;
        if dirs[..i].iter().any(|d| start < d.end && d.start < end) {
            return Err(Error::Overlap);
        }
        dirs[i] = Directory { start, end };
    }
    if dirs[0].start != 0 {
        let (module, exports) = exports(&view, dirs[0])?;
        image.module = Some(module);
        image.exports = exports;
    }
    if (dirs[1].start == 0) != (dirs[12].start == 0) {
        return Err(Error::Directory);
    }
    if dirs[1].start != 0 {
        image.imports = imports(&view, dirs[1], dirs[12])?;
    }
    if dirs[3].start != 0 {
        image.frames = frames(&view, dirs[3])?;
    }
    if dirs[5].start != 0 {
        if flags & 1 != 0 {
            return Err(Error::Relocation);
        }
        image.dir64 = relocations(&view, dirs[5])?;
    }
    Ok(())
}

fn imports(view: &View<'_>, dir: Directory, iat: Directory) -> Result<Vec<Import>, Error> {
    if !dir.size().is_multiple_of(20) || dir.size() > 20 * 257 || !iat.start.is_multiple_of(8) {
        return Err(Error::Import);
    }
    let mut records = Vec::new();
    let mut next = iat.start;
    for (i, chunk) in view
        .block(dir.start, dir.size())?
        .0
        .as_chunks::<20>()
        .0
        .iter()
        .enumerate()
    {
        if *chunk == [0; 20] {
            return if (i + 1) * 20 == dir.size() && next == iat.end {
                Ok(records)
            } else {
                Err(Error::Import)
            };
        }
        let row = Bytes(chunk);
        if row.dword(4)? != 0 || row.dword(8)? != 0 || row.dword(16)? != next {
            return Err(Error::Import);
        }
        let library = view.name(row.dword(12)?, 256)?;
        let original = row.dword(0)?;
        let lookup = if original == 0 { next } else { original };
        if !lookup.is_multiple_of(8) {
            return Err(Error::Import);
        }
        let table = Bytes(view.tail(lookup)?);
        let first = records.len();
        loop {
            let item = u64::from_le_bytes(table.read((records.len() - first) * 8)?);
            if iat.end - next < 8 || item != u64::from_le_bytes(view.block(next, 8)?.read(0)?) {
                return Err(Error::Import);
            }
            next += 8;
            if item == 0 {
                break;
            }
            if records.len() == LIMIT {
                return Err(Error::Limit);
            }
            let symbol = if item >> 63 == 1 {
                if item & 0x7fff_ffff_ffff_0000 != 0 {
                    return Err(Error::Import);
                }
                Symbol::Ordinal(item as u16)
            } else {
                if item > 0x7fff_ffff || item % 2 != 0 {
                    return Err(Error::Import);
                }
                let rva = item as u32;
                let hint = view.block(rva, 3)?.word(0)?;
                Symbol::Name {
                    hint,
                    name: view.name(rva + 2, 256)?,
                }
            };
            records.push(Import {
                library: library.clone(),
                symbol,
            });
        }
        if first == records.len() {
            return Err(Error::Import);
        }
    }
    Err(Error::Import)
}

fn exports(view: &View<'_>, dir: Directory) -> Result<(String, Vec<Export>), Error> {
    let header = view.block(dir.start, dir.size())?;
    if dir.size() < 40 || header.dword(0)? != 0 {
        return Err(Error::Export);
    }
    let module = view.name(header.dword(12)?, 256)?;
    let base = header.dword(16)?;
    let count = header.dword(20)? as usize;
    let named = header.dword(24)? as usize;
    if count == 0 || count > LIMIT || named > count {
        return Err(Error::Export);
    }
    let addresses = view.block(header.dword(28)?, count * 4)?;
    let mut names = vec![None; count];
    if named != 0 {
        let pointers = view.block(header.dword(32)?, named * 4)?;
        let ordinals = view.block(header.dword(36)?, named * 2)?;
        let mut previous = None;
        for i in 0..named {
            let slot = usize::from(ordinals.word(i * 2)?);
            let name = view.name(pointers.dword(i * 4)?, 256)?;
            if previous.as_ref().is_some_and(|p| p >= &name) {
                return Err(Error::Export);
            }
            if names
                .get_mut(slot)
                .ok_or(Error::Export)?
                .replace(name.clone())
                .is_some()
            {
                return Err(Error::Export);
            }
            previous = Some(name);
        }
    }
    let mut out = Vec::new();
    for (i, name) in names.into_iter().enumerate() {
        let rva = addresses.dword(i * 4)?;
        if rva == 0 {
            if name.is_some() {
                return Err(Error::Export);
            }
            continue;
        }
        let ordinal = base.checked_add(i as u32).ok_or(Error::Export)?;
        let target = if (dir.start..dir.end).contains(&rva) {
            let value = view.name(rva, (dir.end - rva) as usize)?;
            if !value
                .split_once('.')
                .is_some_and(|(m, s)| !m.is_empty() && !s.is_empty())
            {
                return Err(Error::Export);
            }
            Target::Forwarder(value)
        } else {
            view.tail(rva)?;
            Target::Address(rva)
        };
        out.push(Export {
            ordinal,
            name,
            target,
        });
    }
    Ok((module, out))
}

fn relocations(view: &View<'_>, dir: Directory) -> Result<Vec<u32>, Error> {
    if dir.size() > 256 * 1024 || !dir.start.is_multiple_of(4) {
        return Err(Error::Relocation);
    }
    let mut remaining = view.block(dir.start, dir.size())?.0;
    let mut targets = BTreeSet::new();
    while !remaining.is_empty() {
        let header = Bytes(remaining);
        let page = header.dword(0)?;
        let size = header.dword(4)? as usize;
        if page % 4096 != 0 || size < 8 || !size.is_multiple_of(4) || size > remaining.len() {
            return Err(Error::Relocation);
        }
        for pair in remaining[8..size].as_chunks::<2>().0 {
            let code = u16::from_le_bytes(*pair);
            match code >> 12 {
                0 => continue, // IMAGE_REL_BASED_ABSOLUTE padding
                10 => {}
                _ => return Err(Error::Relocation),
            }
            let rva = page + u32::from(code & 0xfff);
            view.block(rva, 8)?;
            if targets.len() == LIMIT {
                return Err(Error::Limit);
            }
            if targets
                .range(rva.saturating_sub(7)..=rva.saturating_add(7))
                .next()
                .is_some()
            {
                return Err(Error::Overlap);
            }
            targets.insert(rva);
        }
        remaining = &remaining[size..];
    }
    Ok(targets.into_iter().collect())
}

/// Only version 1 records with a single fixed allocation and no handlers.
/// Never walk a live stack or execute a handler.
#[derive(Debug, PartialEq, Eq)]
pub struct StackFrame {
    pub begin: u32,
    pub end: u32,
    pub prologue: u8,
    pub allocation: u32,
}

fn frames(view: &View<'_>, dir: Directory) -> Result<Vec<StackFrame>, Error> {
    if !dir.start.is_multiple_of(4) || !dir.size().is_multiple_of(12) || dir.size() / 12 > LIMIT {
        return Err(Error::Unwind);
    }
    let table = view.block(dir.start, dir.size())?;
    let mut previous_end = 0;
    let mut result = Vec::new();
    for at in (0..dir.size()).step_by(12) {
        let begin = table.dword(at)?;
        let end = table.dword(at + 4)?;
        let unwind = table.dword(at + 8)?;
        if begin < previous_end || begin >= end || !unwind.is_multiple_of(4) {
            return Err(Error::Unwind);
        }
        view.block(begin, (end - begin) as usize)?;
        if !view.sections.iter().any(|s| {
            s.flags & 0x20000000 != 0
                && begin
                    .checked_sub(s.rva)
                    .is_some_and(|off| off < s.virtual_size)
        }) {
            return Err(Error::Unwind);
        }
        let info = view.block(unwind, 8)?;
        let [version_flags, prologue, slots, frame_reg, offset, op] = info.read(0)?;
        if version_flags != 1 || frame_reg != 0 {
            return Err(Error::Unsupported);
        }
        if offset == 0 || offset > prologue || u32::from(prologue) > end - begin {
            return Err(Error::Unwind);
        }
        let allocation = match (slots, op & 15, op >> 4) {
            (1, 2, n) => u32::from(n) * 8 + 8,
            (2, 1, 0) => u32::from(info.word(6)?) * 8,
            (3, 1, 1) => view.block(unwind, 12)?.dword(6)?,
            _ => return Err(Error::Unsupported),
        };
        if allocation == 0 || !allocation.is_multiple_of(8) {
            return Err(Error::Unwind);
        }
        result.push(StackFrame {
            begin,
            end,
            prologue,
            allocation,
        });
        previous_end = end;
    }
    Ok(result)
}
