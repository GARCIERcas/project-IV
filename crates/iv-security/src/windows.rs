//! Metadata checks on an already-open object. No path resolution or access grants.
use std::fs::File;
use std::io;
use std::os::windows::fs::MetadataExt;

const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

/// Only a preliminary reject filter. An open that already followed a link can
/// hide the reparse point. Require independent ancestor and identity checks.
pub fn inspect_file(file: &File, max_bytes: u64) -> io::Result<u64> {
    let info = file.metadata()?;
    if !info.is_file()
        || info.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || info.file_size() > max_bytes
    {
        return Err(io::Error::from(io::ErrorKind::InvalidData));
    }
    Ok(info.file_size())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn owned_fixture_obeys_byte_limit() {
        let f = File::open(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/review.ivm"
        ))
        .unwrap();
        let size = include_bytes!("../tests/fixtures/review.ivm").len() as u64;
        assert_eq!(inspect_file(&f, size).unwrap(), size);
        assert_eq!(
            inspect_file(&f, size - 1).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
}

#[cfg(test)]
mod sharing {
    use std::fs::OpenOptions;
    use std::os::windows::fs::OpenOptionsExt;

    #[test]
    fn exclusive_fixture_handle_denies_second_reader_until_drop() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/reserve.hex");
        let exclusive = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path)
            .unwrap();
        let second = std::fs::File::open(path);
        drop(exclusive);
        assert_eq!(second.unwrap_err().raw_os_error(), Some(32)); // ERROR_SHARING_VIOLATION
        std::fs::File::open(path).unwrap();
    }
}
