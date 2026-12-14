# Project IV · Phase 0 report

2026-12-14 UTC · source and design review · Windows 11 x64 target

## 1. Executive summary

The foundation is ready for review within Phase 0 scope. The repository defines how to evaluate an authorized compatibility environment and how to stop when evidence is missing. **GTA VI execution is BLOCKED.** The only Rust implementation represents research findings. No executable, isolation guarantee or compatibility result exists. Phase 1 has not started.

## 2. Repository verification

GitHub identified GARCIERcas/project-IV as public with default branch main and size zero. The initial local checkout contained only Git metadata, an unborn branch, no refs and zero packed or loose objects. The remote advertised no refs. There was no pre-existing LARP or VODKA code in the inspected tree. No excluded project was accessed for comparison. This observation does not establish anything about deleted history or outside systems.

## 3. Clean-room compliance status

The work used the supplied requirements, public primary documentation and original design. The [protocol](CLEAN_ROOM_POLICY.md) separates research notes, approved specifications and implementation. S0 records the handoff requirement for the only code. One author performed both roles. Formal independent separation remains UNVERIFIED.

## 4. Source provenance

[The ledger](SOURCE_PROVENANCE.md) maps D0–D11, S0, F1 and threat scenarios to the brief and primary-source IDs. [Research notes](RESEARCH_LOG.md) distinguish archived platform material, independent deductions and pending experiments. The references are live pages without immutable snapshots. Revalidate exact versions before implementation.

## 5. Created files

The [index](README.md) links all 22 required root documents including itself in the document count, plus this report. Five additional text files are .gitignore, Cargo.toml, Cargo.lock, crates/iv-core/Cargo.toml and crates/iv-core/src/lib.rs. There are no binaries, SDKs, shipped assets or downloaded implementations.

## 6. Workspace architecture

A virtual workspace owns one unpublished library. Its Verdict enum has five distinct states with no default permission or runtime behavior. The proposed trusted launcher, scoped broker, restricted runtime and offline analysis tools have separate ownership. Future process and device modules wait for their own phases.

## 7. Component responsibilities

[The contract matrix](ARCHITECTURE.md) covers all 24 proposed names. Each row assigns an interface, dependencies, trust, file access, concurrency, memory invariant, failure action, tests and performance constraints. Network denial applies to every row. The proposed loader plans synthetic ranges only. The title entry is solely a hold record.

## 8. Security architecture

The [security design](SECURITY.md) requires an independently rooted signed inventory, verified transitive image identities, minimum privileges, constrained process creation, scoped handles, brokered files and observed network denial. The portable deployment must address mutable paths and offline freshness. No process may substitute weaker controls after an isolation failure.

## 9. Threat model

[T1–T11](THREAT_MODEL.md) cover build compromise, rollback, authority leakage, broker misuse, filesystem races, exfiltration, hostile data, exhaustion, cache substitution, rights violations and invalid measurement. Each has a negative test and residual risk. Trusted kernel, driver and signer assumptions remain unproven.

## 10. Blackwell architecture strategy

Use DXGI and D3D12 capability queries per adapter and driver. Validate a simple direct queue with owned raster workloads first. Track resource state, descriptor reuse, budgets and retirement per queue. Qualify enhanced barriers, async work, DXR, DLSS modes and Reflex individually. See [graphics plan](BLACKWELL_DESIGN.md).

## 11. AMD X3D optimization strategy

Measure Windows defaults first. Join group-aware topology, cache sharing and eligible CPU Sets. Keep unknown CCD placement unknown. Compare data layout, allocation, contention and bounded work stealing before reversible CPU Sets experiments. Require reproducible wins on measured topologies. See [CPU plan](X3D_DESIGN.md).

## 12. Shader architecture strategy

Use owned HLSL fixtures and a separately approved DXC and validator. Bound permutations, validate DXIL and bindings, separate compilation from device PSO identities and reject unauthenticated cached artifacts. Platform translation lacks authorized specifications and remains excluded.

## 13. Memory and streaming strategy

Budget CPU commitment, staging and GPU residency separately. Prioritize visible seeded tiles, reserve before dispatch, hold buffers through cancellation and reclaim after all consumer fences. Compare asynchronous IO against optional documented acceleration only with matching output and isolation.

## 14. GTA VI feasibility assessment

[F1](FEASIBILITY.md) requires an authorized build, documented host and ABI, licensing path, system and rendering contracts, approved tools and a proven restricted profile. None is established for an exact title build. BLOCKED records insufficient positive evidence. It does not declare universal impossibility or a legal conclusion.

## 15. Technical research results

The [reference register](TECHNICAL_REFERENCES.md) records bounded findings. Microsoft G1 distinguishes shared APIs from Xbox-specific extensions. M1 describes generic machine fields. M4–M7 describe queryable capabilities, budgets and topology. NVIDIA N1–N2 describe feature families. AMD A1 gives a reference CPU specification. These support experiments only.

## 16. External dependency policy

Zero third-party packages are declared. [Admission](DEPENDENCY_POLICY.md) requires exact identities, licenses, advisory checks, execution review, permissions and checksums for the entire graph. Toolchain qualification is pending. Reconcile SPDX inventory against shipped files and compare independently built unsigned outputs before release.

## 17. Development roadmap

[Phases 0–14](ROADMAP.md) have individual deliverables, prerequisites, risks and measured exit checks. A failed gate stops its scope. Synthetic workloads have a separate path from Phase 9. No future phase starts automatically.

## 18. Architectural decisions

[The decision record](DECISIONS.md) explains why the workspace is small, why control stays outside the runtime, why manifests must be independently authenticated and why optional hardware paths require paired measurement. Each decision includes a cost and a way to challenge it.

## 19. Unverified assumptions

No Windows toolchain, hardware variant, driver, runtime permission set, cache topology mapping, vendor license or performance baseline has been qualified. Reference hardware is a target only. Proposed thresholds are experimental criteria.

## 20. Critical technical blockers

[B1–B9](BLOCKERS.md) assign closure evidence. The immediate constraints are explicit phase approval, independent review, a qualified lab, trusted launch bootstrap, prevention of file replacement and effective device isolation. Missing title rights independently block Phase 9.

## 21. Tests actually performed

Read-only Git and GitHub inventory, public documentation review and static V0 checks. Python standard-library TOML parsing compared manifests and lock with the one-package design. Text checks compared the component name set, enum declarations, document inventory, local links, roadmap sequence and report headings. These checks do not invoke Cargo or validate compiler semantics.

## 22. Tests not performed

No Rust compilation, formatting, Clippy, unit test execution, Windows validation, independent build, dependency audit against a live advisory feed, fuzzing, sandbox or traffic observation, device test, benchmark or title execution. Cargo and rustc were unavailable. The lockfile is hand-authored and requires frozen validation. No installations were made.

## 23. Remaining risks

Single-author review can miss assumptions. Mutable distribution roots, implicit dependencies, driver behavior, stale approvals and measurement bias can invalidate a proposed design. Maintain a disabled state until independent observations meet the relevant criteria. Static review provides no malware-free or isolation guarantee.

## 24. Phase 1 readiness verdict

Scope | Verdict | Evidence and limit
---|---|---
Independent project architecture | GO | V0 and D0–D11 support review of a coherent design. Formal clean-room certification remains UNVERIFIED
Security Core development | CONDITIONAL GO | D2–D3 and T1–T11 define bounded work. B9 requires explicit permission. B2–B5 constrain implementation and qualification
Graphics research | CONDITIONAL GO | M4, M5 and M25 support synthetic tests after phase, device and dependency gates
CPU optimization research | CONDITIONAL GO | M6, M7 and A1 support experiments after lab and phase approval. No optimization is validated
GTA VI execution feasibility | BLOCKED | F1 lacks positive evidence for the requested path

Operational decision to start Phase 1 now is **NO-GO** pending explicit authorization. Stop at Phase 0.
