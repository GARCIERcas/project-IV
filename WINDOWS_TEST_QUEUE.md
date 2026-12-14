# Windows integration queue

All pending on Windows 11 x64. From a reviewed checkout in an x64 developer PowerShell with verified tools run `./tools/check-windows.ps1`. Record Git revision, OS build, compiler and SDK identities, status codes and logs. No installation, policy changes or restricted child activation in that script.

ID | Run | Acceptance
---|---|---
W01 | Script, frozen Cargo and Clippy | unchanged lock, zero warnings, native tests and release build pass
W02 | Script, Windows-only metadata and sharing tests | byte ceiling enforced, second open gets ERROR_SHARING_VIOLATION, reopening after close succeeds
W03 | Script, system_probe | 100,000 monotonic reads, 12,800 matching handoffs, 100 timeout, full and disconnect trials
W04 | Script, compile C++ profile and probe as objects | MSVC /W4 /WX clean. No execution implied
W05 | Separate disposable lab, after authenticated bootstrap | reject stale, substituted, incorrectly signed or unapproved initial, delayed and transitive images before mapping
W06 | Separate lab, [V3/V4 matrix](ISOLATION_TEST_MATRIX.md) | verify token, ACL, synthetic deny controls, job lifetime, quotas, inherited handles, descendant and network denial with independent monitoring
W07 | Separate lab, file and IPC races | no leakage across sessions, no write via alias or replacement, teardown removes all synthetic work
W08 | Independent Windows builder | compare unsigned outputs, diagnose every hash difference
W09 | Native ABI and PE control | compare x64 callback, aggregate return and compiler-produced stack metadata with MSVC on independent fixtures
W10 | D3D12 reference device | validate tile_max root bindings and buffer state transitions with debug-layer diagnostics and CPU oracle before hardware runs

Physical device work is in [the hardware queue](HARDWARE_TEST_QUEUE.md). Keep game execution disabled.
