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
