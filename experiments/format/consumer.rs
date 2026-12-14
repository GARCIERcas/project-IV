#![no_std]

// SAFETY: the link-only fixture declares exactly the ABI exported by math.rs.
unsafe extern "system" {
    fn iv_double(input: u32) -> u32;
}

// SAFETY: unique symbols in this standalone image. Export a pointer to make the
// linker emit a base relocation. The inspector reads metadata and never calls it.
#[unsafe(no_mangle)]
pub static IV_REFERENCE: unsafe extern "system" fn(u32) -> u32 = iv_double;

#[unsafe(no_mangle)]
pub extern "system" fn iv_consumer() -> u32 {
    23
}
