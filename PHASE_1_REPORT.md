# Project IV · Phase 1 local report

2026-12-14 UTC · source milestone · full acceptance BLOCKED

## 1. Executive summary

Implemented pure Rust review logic and a bounded synthetic session protocol. Added Windows SDK experiment source without any process creation path. The Python source and fixture checks passed. Rust and Windows sources have never been compiled or run here. All execution authority remains disabled.

## 2. Baseline repository verification

Local main and its cached tracking ref matched d08773945dd7ca8043d2f20b7def96dffde1e874. Clean checkout with 28 tracked files, Git integrity and structural V0 checks passed before changes. Reviewed all 13 requested documents. Created the separate local branch from the exact commit. No remote refresh, merge or publication.

## 3. Clean-room compliance status

Original S1 handoff recorded before implementation. Consulted only permitted Microsoft documentation and the project record. No excluded project material, game data, downloaded scripts or binaries. Same author, no independent review or role separation evidence. Formal compliance UNVERIFIED.

## 4. Actual toolchain availability

Linux x86_64. Required Rust compiler, Cargo, rustfmt, Clippy, MSVC, Windows SDK, Windows 11 and MSVC Rust target unavailable. No versions, approved artifacts or hashes for those tools. [Build plan](BUILD.md) records inspection utilities, proposed exact pins, official sources, installation permissions and qualification sequence. No tool acquisition performed.

## 5. Created and modified files

Added .gitattributes, crates/iv-security/Cargo.toml, six Rust source files (lib, path, policy, manifest, checkpoint and broker), three Rust test files (policy, manifest and broker), review.ivm and reserve.hex fixtures, experiments/windows/profile.cpp and probe.cpp, tests/preflight.py and five documents including this report.

Updated Cargo.toml, Cargo.lock, AGENTS, ARCHITECTURE, BLOCKERS, BUILD, COMPATIBILITY, DECISIONS, DEPENDENCY_POLICY, README, RESEARCH_LOG, ROADMAP, SECURITY, SOURCE_PROVENANCE, TECHNICAL_REFERENCES, TESTING and THREAT_MODEL. iv-core is unchanged.

## 6. Implemented security components

[Design](SECURITY_CORE_DESIGN.md) covers the single added Rust package. All logic is uncompiled source. No external dependencies or unsafe Rust. Profile setup and benign Windows self-inspection are isolated from the workspace. No privileged service, loader, network listener or OS file broker.

## 7. Trust manifest implementation

[Schema 1](TRUST_MANIFEST_SPEC.md) requires ordered canonical bytes, strict keys, bounded lists, identity and version checks, Windows target, path binding, digest syntax, time window, generation floor and single-root graph with locally permitted edges. Review output cannot grant execution. The only root is the synthetic probe.

## 8. Trust bootstrap status

Snapshot comparison checks release, generation, exact bytes, active and revoked IDs, and freshness. A forged inventory plus forged snapshot can agree. No verified root, cryptographic signature, trusted time, authenticated rotation, durable rollback store or launcher integrity. B4 BLOCKED.

## 9. Policy engine

Eight closed capability classes. Only synthetic IPC with explicit object scope can pass. Empty, missing and malformed policies convey no privileges. File and device access, arbitrary execution, unrelated processes, elevation and network are disabled.

## 10. Secure path validation

ASCII-only bounded relative names reject namespaces, traversal, alternate streams, ambiguous separators, DOS devices and unsupported normalization. No filesystem operation occurs. An accepted string cannot establish identity or protect against replacement.

## 11. Verified loading status

Design only. Restricted search, authenticated inventory, expected publisher, offline trust, immutable mapping and transitive import coverage must hold together. No DLL or executable loading path available.

## 12. Broker and IPC implementation

[Protocol](BROKER_PROTOCOL.md) defines a 44-byte little-endian frame, per-session object bindings, strict sequence, reserve and cancel operations, 32 outstanding markers and terminal cleanup. No transport, endpoint authentication or cross-controller uniqueness proof.

## 13. Windows isolation status

Implemented source for job setup/readback, AppContainer creation attributes, mitigations and a self-inspection probe. No child was started. Restricted token creation, ACL provisioning, effective handle checks, sanitized startup, monitoring and controller lifecycle remain unimplemented. See [matrix](ISOLATION_TEST_MATRIX.md). Device configurations remain blocked.

## 14. Dependency inventory

Two unpublished local packages at 0.0.0. No external Cargo dependencies, scripts or SDK downloads. Manual v3 lock delta adds only iv-security. SDK source requires future native tool and system library approval. No independent SBOM or build provenance claim.

## 15. Actual build results

Git diff --check and Git fsck --full returned exit 0. Baseline and updated source inventory checks returned 0. Cargo metadata, fmt, check, test, clippy and release build all skipped for missing tools. No exit codes for skipped commands. No artifacts produced.

## 16. Actual unit test results

python3 -I -B tests/preflight.py -v ran four inventory and fixture checks, four passed, zero failed, exit 0. They inspect declared package data, links, canonical example payload and binary layout control. They do not execute the implementation. Rust tests executed 0 of 17 declared (one existing, seven manifest/checkpoint, three path/policy, six broker). No Rust pass count inferred. Signature and actual mapped-file replacement tests remain blocked.

## 17. Windows integration test results

Zero runs. No V1 Windows qualification, V3 denial or cleanup observations, V4 filesystem races or hardware probes. No positive control was observed. No conclusion on actual grants, survivors or isolation.

## 18. Remaining vulnerabilities and risks

Compilation and behavior remain uncertain. Fabricated review context, mutable paths, hostile loading, session reuse, ambient permissions and incomplete monitoring remain open risks. Denial in a pure function cannot substitute for kernel enforcement.

## 19. Updated blocker register

[B9](BLOCKERS.md) permits local Phase 1 work. B1, B3, B4, B7 and B8 remain BLOCKED. B2, B5 and B6 remain UNVERIFIED. Full Phase 1 exit requires accepted V1–V4 and independent review.

## 20. Required user actions

To advance qualification, supply an approved build environment or separately authorize acquisition after reviewing the candidate pins. Arrange independent review and a Windows lab. Live testing requires distinct authorization after trust prerequisites. Any merge, publication or Phase 2 needs separate approval.

## 21. Git branch and commit identifiers

Local phase-1-security-core. Baseline d087739. Scope 64ece21, policy 757a57b, manifest 9e72af8, broker 09526e3, fixture 1049d99, Windows experiment 5501bc0, checkpoint 190ff5e, preflight c4865c1, design 3eef2a3. The final report revision is identifiable with git log -1 -- PHASE_1_REPORT.md.

## 22. Phase 2 readiness verdict

Scope | Verdict | Basis
---|---|---
Platform-independent Security Core | CONDITIONAL GO | ready for compilation and review only, runtime behavior UNVERIFIED
Windows build qualification | BLOCKED | B3, no qualified toolchain or lab
Trusted loading | BLOCKED | B4, no authenticated bootstrap or immutable mapping
Filesystem isolation | UNVERIFIED | lexical checks only, writes blocked
Network isolation | UNVERIFIED | policy denial only, no OS observations
Process isolation | UNVERIFIED | uncompiled setup and self-inspection, no lifecycle tests
GTA VI feasibility | BLOCKED | B1 and F1 unchanged
Phase 2 readiness | NO-GO | Phase 1 acceptance unmet, no authorization

Stop here. No Phase 2 work started.
