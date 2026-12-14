# Source provenance ledger

P0 is the project owner's Phase 0 directive in this session, 2026-12-14 UTC. It supplies scope, names, targets, priorities, prohibitions, status words and required phases. It grants no title or SDK rights. External IDs resolve in TECHNICAL_REFERENCES.md. Observations are limited to the referenced documentation. Design choices, thresholds and experiments are original proposals unless explicitly attributed.

Record | Inputs | Derived specification or artifact | Assurance
---|---|---|---
D0 / S0 | P0, R1, RESEARCH_LOG.md S0 | Cargo manifests, manual lock, ignore rules and original iv-core verdict type and distinctness test | authored here, compiler validation pending
D1 | P0, initial repository inspection | CLEAN_ROOM_POLICY.md, CONTRIBUTING.md, AGENTS.md, research log and this ledger | process specified, role separation UNVERIFIED
D2 | P0, M2, M3, M13–M15, M20 | ARCHITECTURE.md process and IPC contracts, SECURITY.md grants, T3–T6 | proposed, no OS evidence
D3 | P0, M11, M12, M14 | manifest, identity and bootstrap requirements, T2 and T9 | proposed, trust root BLOCKED
D4 | P0, M4, M5, M17, M25, N1, N2 | BLACKWELL_DESIGN.md, GPU contracts, T7 | capability experiments only, vendor integration UNVERIFIED
D5 | P0, A1, M6, M7 | HARDWARE_TARGETS.md and X3D_DESIGN.md | device list from brief, scheduling hypotheses untested
D6 | P0, N1, N2 | PERFORMANCE_PLAN.md formulas, trial thresholds and T11 | local methodological choices, no benchmark data
D7 | P0, M5, M25 | allocation, synthetic tile and IO lifecycle, T8 | proposed, no proprietary formats
D8 | P0, M18, M19 | media, focus and UI contracts | experiments only
D9 / F1 | P0, M1, G1, G2, M4, M17 | FEASIBILITY.md, title hold and T10 | missing positive evidence, BLOCKED
D10 | P0, R1 | BUILD.md, DEPENDENCY_POLICY.md and T1 | zero external graph entries, tools unqualified
D11 | P0, D0–D10 | ROADMAP.md, TESTING.md, BLOCKERS.md, COMPATIBILITY.md, README.md, DECISIONS.md and phase report | original review criteria and summaries

All Phase 0 files are new text in the initial Git history. Use the reviewed Git tree to identify revisions. No external code, assets or executable dependencies imported. No outside audit used as a specification. Local Git, shell, Python standard library and HTTPS reader served as inspection and authoring tools only. They are outside the shipped graph. This record is a self-report, not independent certification.

For additions record a unique input ID, permitted source and section, retrieval date, immutable revision or digest where available, rights basis, author and exposure declaration, derived requirements, affected files, reviewer, approval date and test evidence. Record dependency-specific fields in DEPENDENCY_POLICY.md. Mark uncertain origins UNVERIFIED and block implementation until resolved.

## Phase 1 · provisional S1

P1 is the owner's explicit Phase 1 instruction, 2026-12-14 UTC. Commit 64ece21 records the local scope and original S1 handoff. No external code or excluded materials used. One author prepared the handoff and implementation. Independent review, exposure verification and approval remain UNVERIFIED.

Decision | Evidence | Original artifacts
---|---|---
D12 | P1, S1, D0, D2 | workspace delta, policy and path modules, security design
D13 | P1, S1, D3 | manifest and checkpoint modules, synthetic ASCII fixture, schema and mutation cases
D14 | P1, S1, D2 | broker state machine, protocol, little-endian fixture and scoped tests
D15 | P1, S1, M2, M3, M13–M14, W1–W3 | Windows SDK experiment source and test matrix, no binaries
D10–D11 follow-up | local Git, PATH and inventory observations | tests/preflight.py, candidate toolchain plan, status updates and Phase 1 report

The Rust and MSVC pins are proposals from the author, not verified distributions. Fixture digests identify the generated inputs only. No signing or trust-root evidence is claimed.

## Cloud work from ad088c2 · 2026-12-14

Owner approved ordinary development, official toolchains, synthetic experiments and publication to the development branch only. [Tool evidence](BUILD.md) and the hashed archives list identify the external build inputs. Security hardening derives from S1 and new negative tests. The PE inspector and link-only fixture derive from M1 (AMD64 0x8664, PE32+ header layout, 96-section limit) and direct measurements of our own rust-lld output. Directory, alignment and ordering restrictions are deliberate fixture limits. The system probe tests Rust channel, memory visibility and clock semantics. G1 describes Xbox-specific extensions but gives no title ABI. No game data or external implementations used.

## Cloud compatibility experiments · 2026-12-14

- M1 PE/COFF, [x64 calling convention](https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention?view=msvc-170) and [exception handling](https://learn.microsoft.com/en-us/cpp/build/exception-handling-x64?view=msvc-170) informed the independent fixtures, parser and ABI probes. Verified compiler metadata against local objdump. GCC 14.2 and Rust exchange values on Linux. Only classic AMD64 objects and a restricted PE32+ subset are covered. No image mapping, import binding, relocation writes or live unwinding.
- M25, [resource barriers](https://learn.microsoft.com/en-us/windows/win32/direct3d12/using-resource-barriers-to-synchronize-resource-states-in-direct3d-12), [fence completion](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/nf-d3d12-id3d12fence-getcompletedvalue), [WaveOps](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/ns-d3d12-d3d12_feature_data_d3d12_options1) and [numthreads](https://learn.microsoft.com/en-us/windows/win32/direct3dhlsl/sm5-attributes-numthreads) inform the CPU plan and original HLSL. Official DXC release digest from Microsoft GitHub release metadata verified before extraction. No vendor binaries shipped. See BUILD.md.
- Staging budgets, logical domain assignment and tile workloads are original synthetic choices. No CPU placement or GPU performance claim.
