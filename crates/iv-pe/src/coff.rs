//! Classic AMD64 COFF object metadata. No linking, loading or relocation writes.
use super::{Bytes, Error, MAX_BYTES};
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub struct Object {
    pub sections: u16,
    /// Primary symbol table indices, excluding auxiliary records.
    pub symbols: BTreeMap<u32, String>,
    pub relocations: Vec<Reference>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Reference {
    pub section: u16,
    pub offset: u32,
    pub symbol_index: u32,
    pub kind: Kind,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Kind {
    Addr64,
    Rel32,
}

fn symbol_name(raw: &[u8; 8], strings: &[u8]) -> Result<String, Error> {
    let name = if raw[..4] == [0; 4] {
        let start = Bytes(raw).dword(4)? as usize;
        if start < 4 {
            return Err(Error::Name);
        }
        let tail = strings.get(start..).ok_or(Error::Bounds)?;
        let end = tail
            .iter()
            .take(256)
            .position(|b| *b == 0)
            .ok_or(Error::Name)?;
        &tail[..end]
    } else {
        &raw[..raw.iter().position(|b| *b == 0).unwrap_or(8)]
    };
    if name.is_empty() || !name.iter().all(u8::is_ascii_graphic) {
        return Err(Error::Name);
    }
    String::from_utf8(name.to_vec()).map_err(|_| Error::Name)
}

pub fn inspect(data: &[u8]) -> Result<Object, Error> {
    if data.len() > MAX_BYTES {
        return Err(Error::TooLarge);
    }
    let b = Bytes(data);
    if b.word(0)? != 0x8664 || b.word(16)? != 0 {
        return Err(Error::Unsupported);
    }
    let sections = b.word(2)?;
    if !(1..=96).contains(&sections) {
        return Err(Error::SectionCount);
    }
    let headers = 20 + usize::from(sections) * 40;
    let table = b.dword(8)? as usize;
    let count = b.dword(12)?;
    if !(1..=16384).contains(&count) || table < headers || table > data.len() {
        return Err(Error::Bounds);
    }
    let start = table + 18 * count as usize;
    let size = b.dword(start)? as usize;
    let strings = data.get(start..).ok_or(Error::Bounds)?;
    if size < 4 || strings.len() != size {
        return Err(Error::Bounds);
    }
    let mut symbols = BTreeMap::new();
    let mut i = 0;
    while i < count {
        let at = table + 18 * i as usize;
        let section = b.word(at + 12)? as i16;
        if section < -2 || section > sections as i16 {
            return Err(Error::Bounds);
        }
        symbols.insert(i, symbol_name(&b.read(at)?, strings)?);
        i += 1 + u32::from(b.read::<1>(at + 17)?[0]);
        if i > count {
            return Err(Error::Bounds);
        }
    }

    let mut relocations = Vec::new();
    let mut ranges = Vec::new();
    for index in 0..sections {
        let at = 20 + usize::from(index) * 40;
        let size = b.dword(at + 16)?;
        let raw = b.dword(at + 20)? as usize;
        let refs = b.dword(at + 24)? as usize;
        let entries = usize::from(b.word(at + 32)?);
        if b.dword(at + 36)? & 0x01000000 != 0 || b.word(at + 34)? != 0 {
            return Err(Error::Unsupported);
        }
        if entries + relocations.len() > 16384 {
            return Err(Error::Limit);
        }
        for (start, len) in [(raw, size as usize), (refs, entries * 10)] {
            if len == 0 {
                continue;
            }
            if start < headers || start > table || len > table - start {
                return Err(Error::Bounds);
            }
            ranges.push((start, start + len));
        }
        for j in 0..entries {
            let record = refs + j * 10;
            let offset = b.dword(record)?;
            let symbol_index = b.dword(record + 4)?;
            let (kind, width) = match b.word(record + 8)? {
                1 => (Kind::Addr64, 8),
                4 => (Kind::Rel32, 4),
                _ => return Err(Error::Unsupported),
            };
            if !symbols.contains_key(&symbol_index)
                || offset.checked_add(width).is_none_or(|end| end > size)
            {
                return Err(Error::Relocation);
            }
            relocations.push(Reference {
                section: index + 1,
                offset,
                symbol_index,
                kind,
            });
        }
    }
    ranges.sort_unstable();
    if ranges.windows(2).any(|p| p[0].1 > p[1].0) {
        return Err(Error::Overlap);
    }
    Ok(Object {
        sections,
        symbols,
        relocations,
    })
}
