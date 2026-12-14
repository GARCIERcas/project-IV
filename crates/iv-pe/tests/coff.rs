use iv_pe::{
    coff::{inspect, Kind},
    Error,
};

fn sample() -> [u8; 118] {
    let mut b = [0u8; 118];
    b[..2].copy_from_slice(&0x8664u16.to_le_bytes());
    b[2] = 1;
    b[8] = 78;
    b[12] = 2;
    b[36] = 8;
    b[40] = 60;
    b[44] = 68;
    b[52] = 1;
    b[76] = 4;
    b[78..82].copy_from_slice(b"test");
    b[95] = 1;
    b[114] = 4;
    b
}
#[test]
fn metadata_uses_primary_symbol_indices() {
    let b = sample();
    let result = inspect(&b).unwrap();
    assert_eq!(result.symbols.len(), 1);
    assert_eq!(result.symbols[&0], "test");
    assert_eq!(result.relocations[0].kind, Kind::Rel32);
    let mut invalid = b;
    invalid[72] = 1;
    assert_eq!(inspect(&invalid), Err(Error::Relocation));
}
#[test]
fn invalid_offsets_auxiliaries_and_overlaps_are_rejected() {
    for (offset, byte) in [
        (8, 79),
        (12, 255),
        (36, 9),
        (40, 61),
        (44, 67),
        (52, 255),
        (68, 5),
        (95, 2),
        (114, 3),
    ] {
        let mut b = sample();
        b[offset] = byte;
        assert!(inspect(&b).is_err(), "field {offset}");
    }
}
