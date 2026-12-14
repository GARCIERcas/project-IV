//! Inspect only the fixed, locally built fixture. Never launch it.
use std::io::Read;

fn main() -> std::io::Result<()> {
    let mut bytes = Vec::new();
    std::fs::File::open("target/iv-synthetic/probe.exe")?
        .take(iv_pe::MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    let image = iv_pe::inspect(&bytes).expect("expected synthetic console image");
    assert_eq!(image.entry_rva, 4096);
    assert_eq!(image.sections.len(), 1);
    assert_eq!(image.sections[0].name, *b".text\0\0\0");
    for length in 0..bytes.len() {
        assert!(
            iv_pe::inspect(&bytes[..length]).is_err(),
            "accepted prefix {length}"
        );
    }
    println!("image={image:?}, rejected {} truncations", bytes.len());
    Ok(())
}
