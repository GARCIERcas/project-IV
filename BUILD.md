# Source-only build plan

Cargo builds two source-only libraries. The v3 lock was manually extended by one local entry for iv-security. Neither the original nor the extended lock has been accepted by Cargo yet. No Cargo binary target or Windows lab build is enabled.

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

## B3 · observed environment and proposed qualification

2026-12-14 UTC, Linux x86_64. PATH and filesystem searches found no rustc, cargo, rustup, rustfmt, cargo-clippy, clippy-driver, cl.exe, link.exe, Windows SDK or x86_64-pc-windows-msvc installation. No Windows 11 execution surface. Versions and locations for all required build tools are unavailable. No artifacts were acquired, installed or qualified.

Observed inspection tools were Git 2.56.1 at /usr/local/bin/git and Python 3.12.14 at /opt/codex/runtimes/codex-primary-runtime/dependencies/python/bin/python3. They are pre-existing inspection utilities, not approved build inputs.

Proposed reproducibility pins for evaluation only, subject to security review and official availability. Do not treat these as current security recommendations or automatically substitute other builds.

- Rust 1.90.0-x86_64-pc-windows-msvc with the matching bundled Cargo, rustfmt and Clippy components, using rustup 1.28.2 if needed. [Rust distribution](https://www.rust-lang.org/tools/install) and [official release archive](https://static.rust-lang.org/dist/).
- Visual Studio 2022 Build Tools 17.14.0, MSVC v143 x64 toolset directory 14.44.35207 and Windows SDK target 10.0.26100.0. [Microsoft build tools](https://visualstudio.microsoft.com/downloads/) and [SDK archive](https://developer.microsoft.com/en-us/windows/downloads/sdk-archive/). Record actual compiler, linker and installer servicing revisions separately.

1. Obtain separate acquisition and installation authorization for a disposable Windows 11 x64 builder. Require an administrator only for reviewed installer steps if required. Keep application and tests standard-user. Verify vendor-signed catalogs or independent trusted hashes, exact packages, licenses and dated advisories before use. Reject unavailable, vulnerable or unverified pins and propose a reviewed replacement.
2. On the approved builder use the Microsoft C++ desktop workload with the exact x64 toolset and SDK. Provision the exact MSVC Rust host with the minimal profile plus rustfmt and clippy from verified media. Do not let toolchain proxies auto-install. Remove network access before starting source checks.
3. In the x64 developer shell record Get-Command paths, rustc -vV, cargo -V, rustfmt --version, cargo clippy -V, cl /Bv, link /?, SDK directories and executable SHA-256 values. Confirm target std libraries exist and host matches. Review source, profile and tool evidence before authorizing execution.
4. Use separate clean worktrees for d087739 and Phase 1. Run the frozen sequence above for each, compare lock bytes before and after and record each exit code. The optional experiments/windows files are outside Cargo. After native tool qualification, compile each separately with cl /std:c++20 /W4 /WX /c for object review. No linking, execution or artifact publication is implied.
