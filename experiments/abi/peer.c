// Independent compiler peer for the Microsoft x64 ABI on x86-64 Linux.
#include <stdint.h>
#define WIN64 __attribute__((ms_abi))

typedef struct {
    uint64_t first;
    uint64_t second;
    double sum;
} record;
_Static_assert(sizeof(record) == 24, "expected 24-byte record");

typedef uint64_t (WIN64 *callback)(uint64_t, double, uint32_t, float, uint64_t, double);

// Integer and floating-point positions alternate across the fourth-argument boundary.
WIN64 uint64_t iv_roundtrip(callback f, uint64_t seed) {
    return f(seed, 1.25, 0xFEED, 2.5f, seed ^ UINT64_MAX, 16.0);
}

WIN64 record iv_record(uint64_t a, double b, uint64_t c, double d, uint64_t e) {
    return (record){a + e, c, b + d};
}

WIN64 uint64_t iv_fold(record r, uint64_t salt) {
    return (r.first ^ salt) + r.second;
}
