#![no_std]

// SAFETY: this is the only definition of the exported name in the isolated DLL.
#[unsafe(no_mangle)]
pub extern "system" fn iv_double(input: u32) -> u32 {
    input.wrapping_mul(2)
}
