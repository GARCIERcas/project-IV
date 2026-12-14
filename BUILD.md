# Source-only build plan

There is no executable target. Cargo.lock v3 is manually specified for the single local package, pending Cargo validation. The Phase 0 environment had no cargo or rustc on PATH. No build was performed.

After toolchain approval, use a fresh workspace on Windows 11 x64 with an already installed, independently verified Rust toolchain targeting x86_64-pc-windows-msvc, matching MSVC linker and Windows SDK. Record exact versions, official origins and hashes per DEPENDENCY_POLICY.md. No version is qualified yet. Review global Cargo configuration, environment, wrappers and linker search paths before use. Isolate temporary and output directories inside the build workspace. Disable network at the build boundary.

Proposed PowerShell checks in a disposable checkout, with a preselected verified toolchain and no automatic provisioning. Stop at any nonzero exit.

```powershell
$env:CARGO_HOME = Join-Path $PWD ".cargo-local"
$env:CARGO_TARGET_DIR = Join-Path $PWD "target"
cargo metadata --format-version 1 --frozen --no-deps
cargo fmt --all -- --check
cargo check --workspace --all-targets --frozen
cargo test --workspace --frozen
cargo clippy --workspace --all-targets --frozen -- -D warnings
cargo build --workspace --release --frozen
```

Only run tests after source and toolchain review. Require approved rustfmt and Clippy already present. If Cargo requires lock regeneration, stop and review the diff offline. Frozen mode is no substitute for build isolation.

For replication record source tree ID, clean status, target triple, compiler verbose version, linker, SDK, flags, target features, dependency graph, environment allowlist, locale, time zone and build paths. Pin these inputs. Evaluate path remapping and deterministic linker flags with the selected versions. Build twice on separate clean builders and compare unsigned library and metadata digests before any signing. Preserve discrepancy reports. No reproducibility claim until independent comparison.
