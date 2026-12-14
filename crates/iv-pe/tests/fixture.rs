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

// Give the second section one block of file-backed fixture data (512 bytes).
const META: usize = 1024;
const RVA: u32 = 8192;

fn directory(index: usize, length: u32) -> Vec<u8> {
    let mut b = sample();
    set(&mut b, TABLE + 40 + 8, 512);
    set(&mut b, OPT + 112 + 8 * index, RVA);
    set(&mut b, OPT + 116 + 8 * index, length);
    b
}

#[test]
fn import_tables_require_matching_iat_and_terminators() {
    use iv_pe::Symbol;
    let mut b = directory(1, 40);
    set(&mut b, OPT + 112 + 12 * 8, RVA + 64);
    set(&mut b, OPT + 116 + 12 * 8, 16);
    set(&mut b, META, RVA + 48);
    set(&mut b, META + 12, RVA + 88);
    set(&mut b, META + 16, RVA + 64);
    b[META + 88..META + 92].copy_from_slice(b"test");
    for i in [48, 64] {
        b[META + i..META + i + 8].copy_from_slice(&(1u64 << 63 | 7).to_le_bytes());
    }
    assert_eq!(inspect(&b).unwrap().imports[0].symbol, Symbol::Ordinal(7));
    for (offset, n) in [
        (0, RVA + 500),
        (12, RVA + 512),
        (16, RVA + 72),
        (20, 1),
        (48, 6),
        (72, 9),
    ] {
        let mut bad = b.clone();
        set(&mut bad, META + offset, n);
        assert!(inspect(&bad).is_err(), "offset {offset}");
    }
    for i in [48, 64] {
        b[META + i + 2] = 1;
    }
    assert_eq!(inspect(&b), Err(Error::Import));
}

#[test]
fn forwarder_is_metadata_and_must_terminate_in_export_directory() {
    use iv_pe::Target;
    let mut b = directory(0, 96);
    for (i, n) in [
        (12, RVA + 60),
        (16, 10),
        (20, 1),
        (24, 1),
        (28, RVA + 40),
        (32, RVA + 44),
        (36, RVA + 48),
        (40, RVA + 88),
        (44, RVA + 72),
    ] {
        set(&mut b, META + i, n);
    }
    b[META + 60..META + 63].copy_from_slice(b"lab");
    b[META + 72..META + 75].copy_from_slice(b"run");
    b[META + 88..META + 95].copy_from_slice(b"lab.foo");
    let image = inspect(&b).unwrap();
    assert_eq!(image.exports[0].target, Target::Forwarder("lab.foo".into()));
    assert_eq!(image.exports[0].ordinal, 10);
    b[META + 95] = 1;
    assert_eq!(inspect(&b), Err(Error::Name));
    b[META + 95] = 0;
    b[META + 48] = 1;
    assert_eq!(inspect(&b), Err(Error::Export));
    set(&mut b, META + 20, u32::MAX);
    assert_eq!(inspect(&b), Err(Error::Export));
}

#[test]
fn reject_invalid_relocation_types_ranges_and_overlapping_targets() {
    let mut b = directory(5, 12);
    set(&mut b, META, 4096);
    set(&mut b, META + 4, 12);
    set(&mut b, META + 8, 0xa000);
    assert_eq!(inspect(&b).unwrap().dir64, [4096]);
    for (offset, value) in [
        (0, 4097),
        (0, 0xfffff000),
        (4, 0),
        (4, 11),
        (4, 16),
        (8, 0x3000),
        (8, 0xa001),
        (8, 0xa000a000),
        (8, 0xafff),
    ] {
        let mut bad = b.clone();
        set(&mut bad, META + offset, value);
        assert!(inspect(&bad).is_err(), "{value}");
    }
}

#[test]
fn inventory_compares_names_and_ordinals_without_binding() {
    use iv_pe::compat::{compare, Error as InventoryError, Finding::*};
    use iv_pe::{Export, Import, Symbol, Target};
    let mut consumer = inspect(&sample()).unwrap();
    let mut provider = inspect(&sample()).unwrap();
    provider.is_dll = true;
    provider.module = Some("math.dll".into());
    provider.exports = vec![
        Export {
            ordinal: 32,
            name: Some("Sum".into()),
            target: Target::Address(4096),
        },
        Export {
            ordinal: 33,
            name: None,
            target: Target::Forwarder("other.Sum".into()),
        },
    ];
    consumer.imports = [
        Symbol::Name {
            hint: 999,
            name: "Sum".into(),
        },
        Symbol::Name {
            hint: 32,
            name: "sum".into(),
        },
        Symbol::Ordinal(32),
        Symbol::Ordinal(33),
        Symbol::Ordinal(34),
    ]
    .into_iter()
    .map(|symbol| Import {
        library: "MATH.DLL".into(),
        symbol,
    })
    .collect();
    assert_eq!(
        compare(&consumer, &[&provider]).unwrap(),
        [Present, MissingSymbol, Present, Forwarded, MissingSymbol]
    );
    assert_eq!(compare(&consumer, &[]).unwrap(), [MissingModule; 5]);
    assert_eq!(
        compare(&consumer, &[&provider, &provider]),
        Err(InventoryError::DuplicateModule)
    );
    assert_eq!(
        compare(&consumer, &[&consumer]),
        Err(InventoryError::NotLibrary)
    );
}

#[test]
fn unwind_profile_rejects_bad_code_ranges_handlers_and_slot_counts() {
    let mut b = directory(3, 12);
    set(&mut b, META, 4096);
    set(&mut b, META + 4, 4104);
    set(&mut b, META + 8, RVA + 16);
    b[META + 16..META + 24].copy_from_slice(&[1, 4, 1, 0, 4, 0x92, 0, 0]);
    assert_eq!(inspect(&b).unwrap().frames[0].allocation, 80);
    for (offset, byte) in [
        (0, 8),
        (4, 9),
        (8, 17),
        (16, 9),
        (17, 9),
        (18, 2),
        (19, 5),
        (20, 5),
    ] {
        let mut bad = b.clone();
        bad[META + offset] = byte;
        assert!(inspect(&bad).is_err(), "field {offset}");
    }
    b[META + 18] = 2;
    b[META + 21] = 1;
    b[META + 22] = 32;
    assert_eq!(inspect(&b).unwrap().frames[0].allocation, 256);
    b[META + 18] = 3;
    b[META + 21] = 0x11;
    set(&mut b, META + 22, 0x80000);
    assert_eq!(inspect(&b).unwrap().frames[0].allocation, 0x80000);
}
