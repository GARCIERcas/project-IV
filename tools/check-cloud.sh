#!/bin/sh
# Offline verification from the repository root. No toolchain or SDK provisioning.
set -eu
export CARGO_NET_OFFLINE=true
python3 -I -B tests/preflight.py -v
cargo metadata --format-version 1 --frozen --no-deps >/dev/null
cargo fmt --all -- --check
rustfmt --edition 2021 --check experiments/format/*.rs experiments/abi/*.rs
sh experiments/abi/check.sh
cargo check --workspace --all-targets --frozen
cargo clippy --workspace --all-targets --frozen -- -D warnings
cargo test --workspace --all-targets --frozen
cargo test --workspace --doc --frozen
cargo build --workspace --release --frozen
cargo run --frozen --release --example system_probe
target=x86_64-pc-windows-msvc
cargo check --workspace --all-targets --target "$target" --frozen
cargo clippy --workspace --all-targets --target "$target" --frozen -- -D warnings
cargo build --workspace --lib --release --target "$target" --frozen
sh experiments/format/build.sh
sh tools/check-shaders.sh
cargo run --frozen --example inspect_probe
git diff --check
