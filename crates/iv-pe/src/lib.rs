//! Read-only metadata inspection for Project IV's synthetic AMD64 PE32+ subset.
//! Never map files or interpret the output as authorization to run an image.
#![forbid(unsafe_code)]
pub mod coff;
pub mod compat;
mod directories;
pub use directories::{Export, Import, StackFrame, Symbol, Target};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    TooLarge,
    Truncated,
    Signature,
    Unsupported,
    SectionCount,
    Alignment,
    Bounds,
    Overlap,
    Entry,
    Directory,
    Import,
    Export,
    Relocation,
    Unwind,
    Name,
    Limit,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Image {
    pub is_dll: bool,
    pub module: Option<String>,
    pub imports: Vec<Import>,
    pub exports: Vec<Export>,
    pub dir64: Vec<u32>,
    pub frames: Vec<StackFrame>,
    pub image_base: u64,
    pub image_size: u32,
    pub entry_rva: u32,
    pub subsystem: u16,
    pub sections: Vec<Section>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Section {
    pub name: [u8; 8],
    pub rva: u32,
    pub virtual_size: u32,
    pub offset: u32,
    pub file_size: u32,
    pub flags: u32,
}

struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn read<const N: usize>(&self, pos: usize) -> Result<[u8; N], Error> {
        self.0
            .get(pos..)
            .and_then(|tail| tail.first_chunk())
            .copied()
            .ok_or(Error::Truncated)
    }
    fn word(&self, pos: usize) -> Result<u16, Error> {
        Ok(u16::from_le_bytes(self.read(pos)?))
    }
    fn dword(&self, pos: usize) -> Result<u32, Error> {
        Ok(u32::from_le_bytes(self.read(pos)?))
    }
}

fn extent(start: u32, len: u32, limit: u32) -> Result<u32, Error> {
    start
        .checked_add(len)
        .filter(|end| *end <= limit)
        .ok_or(Error::Bounds)
}

/// Fixed-alignment AMD64 console fixtures and DLLs.
/// Bound input before reading it into memory. See Microsoft PE Format (M1).
pub const MAX_BYTES: usize = 16 * 1024 * 1024;

pub fn inspect(data: &[u8]) -> Result<Image, Error> {
    if data.len() > MAX_BYTES {
        return Err(Error::TooLarge);
    }
    let bytes = Bytes(data);
    if bytes.read::<2>(0)? != *b"MZ" {
        return Err(Error::Signature);
    }
    let pe = bytes.dword(0x3c)? as usize;
    if pe < 64 || bytes.read::<4>(pe)? != *b"PE\0\0" {
        return Err(Error::Signature);
    }
    // The successful signature read bounds all header offsets by MAX_BYTES + 4096.
    let optional = pe + 24;
    let flags = bytes.word(pe + 22)?;
    if bytes.word(pe + 4)? != 0x8664
        || flags & 2 == 0
        || bytes.word(pe + 20)? != 240
        || bytes.word(optional)? != 0x20b
        || bytes.word(optional + 68)? != 3
        || bytes.dword(optional + 108)? != 16
    {
        return Err(Error::Unsupported);
    }
    let count = usize::from(bytes.word(pe + 6)?);
    if !(1..=96).contains(&count) {
        return Err(Error::SectionCount);
    }
    let table = optional + 240;
    let headers = bytes.dword(optional + 60)?;
    let size = bytes.dword(optional + 56)?;
    if bytes.dword(optional + 32)? != 4096
        || bytes.dword(optional + 36)? != 512
        || !headers.is_multiple_of(512)
        || !size.is_multiple_of(4096)
    {
        return Err(Error::Alignment);
    }
    if (headers as usize) < table + 40 * count || headers as usize > data.len() || headers > size {
        return Err(Error::Bounds);
    }
    let mut image = Image {
        is_dll: flags & 0x2000 != 0,
        module: None,
        imports: vec![],
        exports: vec![],
        dir64: vec![],
        frames: vec![],
        image_base: u64::from_le_bytes(bytes.read(optional + 24)?),
        image_size: size,
        entry_rva: bytes.dword(optional + 16)?,
        subsystem: bytes.word(optional + 68)?,
        sections: Vec::with_capacity(count),
    };
    if !image.image_base.is_multiple_of(65536)
        || image.image_base.checked_add(u64::from(size)).is_none()
    {
        return Err(Error::Bounds);
    }
    let mut entry_found = image.is_dll && image.entry_rva == 0;
    let mut file_end = headers;
    let mut memory_end = headers;
    for i in 0..count {
        let start = table + i * 40;
        let section = Section {
            name: bytes.read(start)?,
            virtual_size: bytes.dword(start + 8)?,
            rva: bytes.dword(start + 12)?,
            file_size: bytes.dword(start + 16)?,
            offset: bytes.dword(start + 20)?,
            flags: bytes.dword(start + 36)?,
        };
        if !section.rva.is_multiple_of(4096)
            || !section.offset.is_multiple_of(512)
            || !section.file_size.is_multiple_of(512)
        {
            return Err(Error::Alignment);
        }
        if section.file_size == 0 || section.virtual_size == 0 {
            return Err(Error::Unsupported);
        }
        // This fixture profile requires both file and virtual ranges in ascending order.
        if section.offset < file_end || section.rva < memory_end {
            return Err(Error::Overlap);
        }
        file_end = extent(section.offset, section.file_size, data.len() as u32)?;
        memory_end = extent(
            section.rva,
            section.virtual_size.max(section.file_size),
            size,
        )?;
        let executable = section.flags & 0x2000_0000 != 0;
        if executable && section.flags & 0x8000_0000 != 0 {
            return Err(Error::Unsupported);
        }
        if executable
            && image
                .entry_rva
                .checked_sub(section.rva)
                .is_some_and(|delta| delta < section.virtual_size.min(section.file_size))
        {
            entry_found = true;
        }
        image.sections.push(section);
    }
    if !entry_found {
        return Err(Error::Entry);
    }
    if file_end as usize != data.len() || memory_end.checked_next_multiple_of(4096) != Some(size) {
        return Err(Error::Bounds);
    }
    directories::inspect(&bytes, optional + 112, flags, &mut image)?;
    Ok(image)
}
