#![no_std]

// SAFETY: sole definition of the entry symbol in this link-only object.
#[unsafe(no_mangle)]
pub extern "system" fn iv_stack_probe() -> u32 {
    let words = [core::hint::black_box(17u64); 8];
    core::hint::black_box(&words);
    words[0] as u32
}
