use iv_pe::{inspect, Error};

const PE: usize = 64;
const OPT: usize = PE + 24;
const TABLE: usize = OPT + 240;

fn set(b: &mut [u8], at: usize, n: u32) {
    b[at..at + 4].copy_from_slice(&n.to_le_bytes());
}

fn sample() -> Vec<u8> {
    let mut b = vec![0; 1536];
    b[..2].copy_from_slice(b"MZ");
    set(&mut b, 60, PE as u32);
    b[PE..PE + 4].copy_from_slice(b"PE\0\0");
    set(&mut b, PE + 4, 0x28664);
    set(&mut b, PE + 20, 0x2200f0);
    set(&mut b, OPT, 0x20b);
    set(&mut b, OPT + 16, 4096);
    set(&mut b, OPT + 32, 4096);
    set(&mut b, OPT + 36, 512);
    set(&mut b, OPT + 56, 12288);
    set(&mut b, OPT + 60, 512);
    set(&mut b, OPT + 68, 3);
    set(&mut b, OPT + 108, 16);
    for i in 0..2 {
        let start = TABLE + i * 40;
        set(&mut b, start + 8, 8);
        set(&mut b, start + 12, 4096 * (1 + i as u32));
        set(&mut b, start + 16, 512);
        set(&mut b, start + 20, 512 * (1 + i as u32));
    }
    set(&mut b, TABLE + 36, 0x60000020);
    set(&mut b, TABLE + 40 + 36, 0x40000040);
    b
}

#[test]
fn rejects_every_truncation_and_overlay() {
    let mut b = sample();
    assert_eq!(inspect(&b).unwrap().sections.len(), 2);
    for len in 0..b.len() {
        assert!(inspect(&b[..len]).is_err(), "prefix {len}");
    }
    b.push(0);
    assert_eq!(inspect(&b), Err(Error::Bounds));
}

#[test]
fn address_and_range_checks() {
    for (offset, n, error) in [
        (60, u32::MAX, Error::Truncated),
        (PE + 4, 0x8664, Error::SectionCount),
        (TABLE + 20, 0xffff_fe00, Error::Bounds),
        (TABLE + 8, u32::MAX, Error::Bounds),
        (TABLE + 40 + 20, 512, Error::Overlap),
        (TABLE + 40 + 12, 4096, Error::Overlap),
        (TABLE + 12, 513, Error::Alignment),
        (OPT + 60, 0, Error::Bounds),
        (OPT + 16, 4096 + 8, Error::Entry),
        (OPT + 16, 8192, Error::Entry),
        (TABLE + 36, 0xe0000020, Error::Unsupported),
        (OPT + 112, 1, Error::Unsupported),
        (OPT, 0x10b, Error::Unsupported),
        (PE + 4, 0x2014c, Error::Unsupported),
    ] {
        let mut b = sample();
        set(&mut b, offset, n);
        assert_eq!(inspect(&b), Err(error), "field {offset}");
    }
}

#[test]
fn all_single_byte_header_mutations_are_bounded() {
    let mut b = sample();
    for offset in 0..512 {
        let original = b[offset];
        for value in 0..=255 {
            b[offset] = value;
            if let Ok(image) = inspect(&b) {
                assert!(image.entry_rva < image.image_size);
                for s in image.sections {
                    assert!(s.offset + s.file_size <= b.len() as u32);
                }
            }
        }
        b[offset] = original;
    }
}
