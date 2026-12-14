//! Link-only fixture, no imports, files, network, allocator or runtime.
#![no_std]

// SAFETY: this standalone object is the sole definition of this unique
// entry symbol in a fixture with no other objects or linked libraries.
#[unsafe(no_mangle)]
pub extern "system" fn iv_synthetic_entry() -> u32 {
    42
}
