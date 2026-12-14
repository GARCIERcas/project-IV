//! Inspect only fixed, locally built fixtures. Never launch them.
use iv_pe::{inspect, Symbol, Target};
use std::io::Read;

fn read(name: &str) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    std::fs::File::open(format!("target/iv-synthetic/{name}"))?
        .take(iv_pe::MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}
fn image(name: &str) -> std::io::Result<iv_pe::Image> {
    let bytes = read(name)?;
    let image = inspect(&bytes).expect("expected synthetic image");
    for length in 0..bytes.len() {
        assert!(
            inspect(&bytes[..length]).is_err(),
            "accepted {name} prefix {length}"
        );
    }
    println!(
        "{name}: {} truncations rejected, imports={:?} exports={:?} DIR64={:?}",
        bytes.len(),
        image.imports,
        image.exports,
        image.dir64
    );
    Ok(image)
}

fn main() -> std::io::Result<()> {
    inspect_object()?;
    let stack = image("stack.exe")?;
    assert_eq!(stack.frames.len(), 1);
    assert_eq!(stack.frames[0].begin, stack.entry_rva);
    assert_eq!(stack.frames[0].allocation, 80);
    println!("stack.exe: {:?}", stack.frames);
    let probe = image("probe.exe")?;
    assert_eq!(probe.entry_rva, 4096);
    assert_eq!(probe.sections.len(), 1);
    assert_eq!(probe.sections[0].name, *b".text\0\0\0");
    let dll = image("ivmath.dll")?;
    assert!(dll.is_dll);
    assert_eq!(dll.entry_rva, 0);
    assert_eq!(dll.exports.len(), 1);
    assert_eq!(dll.exports[0].name.as_deref(), Some("iv_double"));
    assert_eq!(dll.exports[0].target, Target::Address(4096));
    let exe = image("consumer.exe")?;
    use iv_pe::compat::{compare, Finding};
    assert_eq!(compare(&exe, &[&dll]).unwrap(), [Finding::Present]);
    assert_eq!(compare(&exe, &[]).unwrap(), [Finding::MissingModule]);
    assert_eq!(exe.imports.len(), 1);
    let import = &exe.imports[0];
    assert_eq!(dll.module.as_ref(), Some(&import.library));
    assert_eq!(
        import.symbol,
        Symbol::Name {
            hint: 0,
            name: "iv_double".into()
        }
    );
    assert_eq!(exe.dir64, [8192]);
    assert_eq!(exe.exports[0].name.as_deref(), Some("IV_REFERENCE"));
    assert_eq!(exe.exports[0].target, Target::Address(exe.dir64[0]));
    Ok(())
}

fn inspect_object() -> std::io::Result<()> {
    use iv_pe::coff::{inspect, Kind};
    let bytes = read("consumer.obj")?;
    let object = inspect(&bytes).unwrap();
    assert!(object
        .relocations
        .iter()
        .any(|r| r.kind == Kind::Addr64 && object.symbols[&r.symbol_index] == "iv_double"));
    for end in 0..bytes.len() {
        assert!(inspect(&bytes[..end]).is_err());
    }
    println!(
        "consumer.obj: {} primary symbols, {} relocations, {} truncations rejected",
        object.symbols.len(),
        object.relocations.len(),
        bytes.len()
    );
    Ok(())
}
