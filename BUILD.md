# Offline build and checks

Linux x86-64 cloud, 2026-12-14. Verified the Rust stable manifest dated 2026-11-27 from [the official distribution](https://static.rust-lang.org/dist/) against the Rust release signing fingerprint 108F66205EAEB0AAA8DD5E1C85AB96E6FA1BE5FE. Manifest SHA-256 5b7037aed7436905b9c8ebc5af92554df9e045408a294a8f08f216ff7687d273. Matched all six archive SHA-256 values in [the recorded list](tools/rust-1.100.1.sha256) before copying component payloads into a workspace-only prefix. No downloaded installer ran.

Rust 1.100.1, Cargo 1.100.1, rustfmt 1.11.0, Clippy 0.1.100 and matching std for x86_64-unknown-linux-gnu and x86_64-pc-windows-msvc. Use an isolated toolchain with these components. The checks also use GCC with x86-64 ms_abi support and the [Microsoft DXC Linux x86-64 archive v1.10.2611](https://github.com/microsoft/DirectXShaderCompiler/releases/tag/v1.10.2611). Verify archive linux_dxc_2026_11_25.x86_x64.tar.gz against SHA-256 71ee050836a94a9086dd8dfae37c7aa82e7bec55743f4601c3c38d6fb648f005. Extract in isolation and set DXC_ROOT to that directory. The offline check verifies the compiler, validator and libraries before use.

In this cloud instance:

```sh
export PATH=/workspace/iv-tools/prefix/bin:/usr/bin:/bin
export CARGO_HOME=/workspace/iv-tools/cargo-home
export TMPDIR=/workspace/iv-tools/tmp
sh tools/check-cloud.sh
```

The check runs offline, including native tests, all-target Clippy and release libraries for both targets. The format experiment uses the host rust-lld with no default libraries to produce synthetic EXE and DLL fixtures under target/. Only the native inspector reads the file. No Windows program runs. Clean checkouts on other hosts need their own verified toolchain, Linux linker and Python 3.11+.

A full Windows std executable needs SDK import libraries. The [MSVC target notes](https://doc.rust-lang.org/rustc/platform-support/windows-msvc.html) describe host constraints. On Windows 11 x64 use verified Microsoft C++ Build Tools, MSVC and Windows SDK in the x64 developer PowerShell. Follow [Windows queue](WINDOWS_TEST_QUEUE.md). Do not use a passing cross-check as Windows evidence.
