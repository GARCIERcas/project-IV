//! Compile only against our peer.c. No Windows host APIs are invoked.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

#[repr(C)]
#[derive(Debug, PartialEq, Clone, Copy)]
struct Record {
    first: u64,
    second: u64,
    sum: f64,
}
type Callback = extern "win64" fn(u64, f64, u32, f32, u64, f64) -> u64;

// SAFETY: peer.c is the sole provider. Fixed-width scalar types and repr(C)
// match its declarations. The peer retains no pointers and never unwinds.
unsafe extern "win64" {
    fn iv_roundtrip(f: Callback, seed: u64) -> u64;
    fn iv_record(a: u64, b: f64, c: u64, d: f64, e: u64) -> Record;
    fn iv_fold(r: Record, salt: u64) -> u64;
}

extern "win64" fn callback(a: u64, b: f64, c: u32, d: f32, e: u64, f: f64) -> u64 {
    // Do not panic through the ABI boundary.
    if b == 1.25 && c == 0xfeed && d == 2.5 && e == !a && f == 16.0 {
        a
    } else {
        0
    }
}

#[test]
fn positional_arguments_and_stack() {
    for seed in 1..=4096u64 {
        let value = seed.wrapping_mul(0xf013_4321_3456_7801);
        // SAFETY: callback has the matching signature and static lifetime.
        assert_eq!(unsafe { iv_roundtrip(callback, value) }, value);
    }
}

#[test]
fn aggregate_argument_and_return() {
    assert_eq!(std::mem::size_of::<Record>(), 24);
    for seed in [1, 0x1234_5678_9abc_def0, u64::MAX] {
        // SAFETY: C uses unsigned modular arithmetic and fills every field.
        let record = unsafe { iv_record(seed, 3.5, !seed, -1.25, 8) };
        assert_eq!(
            record,
            Record {
                first: seed.wrapping_add(8),
                second: !seed,
                sum: 2.25
            }
        );
        // SAFETY: record is fully initialized, aligned and passed by value.
        let folded = unsafe { iv_fold(record, 71) };
        assert_eq!(folded, (record.first ^ 71).wrapping_add(record.second));
    }
}
