#!/bin/sh
# Run from the workspace root with a verified Linux x64 Rust installation.
set -eu
out=target/iv-synthetic
mkdir -p "$out"
rustc --edition 2021 --target x86_64-pc-windows-msvc --crate-type lib --emit=obj \
    -C panic=abort -C opt-level=2 experiments/format/probe.rs -o "$out/probe.obj"
"$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld" \
    -flavor link /machine:x64 /nodefaultlib /subsystem:console /timestamp:0 \
    /entry:iv_synthetic_entry "/out:$out/probe.exe" "$out/probe.obj"
lld="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld"
for name in math consumer; do
    rustc --edition 2021 --target x86_64-pc-windows-msvc --crate-type lib --emit=obj \
        -C panic=abort -C opt-level=2 "experiments/format/$name.rs" -o "$out/$name.obj"
done
"$lld" -flavor link /machine:x64 /nodefaultlib /subsystem:console /timestamp:0 \
    /dll /noentry /export:iv_double "/out:$out/ivmath.dll" "/implib:$out/ivmath.lib" "$out/math.obj"
"$lld" -flavor link /machine:x64 /nodefaultlib /subsystem:console /timestamp:0 \
    /entry:iv_consumer /export:IV_REFERENCE,DATA "/out:$out/consumer.exe" "$out/consumer.obj" "$out/ivmath.lib"
rustc --edition 2021 --target x86_64-pc-windows-msvc --crate-type lib --emit=obj \
    -C panic=abort -C force-unwind-tables=yes -C opt-level=2 experiments/format/stack.rs -o "$out/stack.obj"
"$lld" -flavor link /machine:x64 /nodefaultlib /subsystem:console /timestamp:0 \
    /entry:iv_stack_probe "/out:$out/stack.exe" "$out/stack.obj"
