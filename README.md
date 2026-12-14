# Project IV

Independent compatibility research for Windows 11 x64, NVIDIA Blackwell and AMD Ryzen X3D. Primary research question: can an authorized execution environment for Grand Theft Auto VI be established?

**GTA VI execution is BLOCKED.** [The evidence gate](FEASIBILITY.md) has no verified title-specific authorization or execution contract. No game, launcher, emulator, graphics backend or sandbox is delivered. ProjectIV.exe is the future launcher name. The scope excludes general-purpose Xbox emulation.

Phase 1 local branch adds uncompiled Rust security logic and separate Windows experiment sources. No signing, loading, process creation or live isolation is authorized. Formal clean-room separation is UNVERIFIED. See [Phase 1 report](PHASE_1_REPORT.md), [security design](SECURITY_CORE_DESIGN.md), [manifest format](TRUST_MANIFEST_SPEC.md), [broker](BROKER_PROTOCOL.md) and [lab matrix](ISOLATION_TEST_MATRIX.md).

## Review path

1. Read [Phase 0 report](PHASE_0_REPORT.md), [compatibility status](COMPATIBILITY.md), [blockers](BLOCKERS.md) and [roadmap](ROADMAP.md).
2. Review [independence policy](CLEAN_ROOM_POLICY.md), [provenance](SOURCE_PROVENANCE.md), [research record](RESEARCH_LOG.md) and [primary references](TECHNICAL_REFERENCES.md).
3. Inspect [architecture](ARCHITECTURE.md), [decisions](DECISIONS.md), [security contract](SECURITY.md) and [threat model](THREAT_MODEL.md).
4. Compare [hardware targets](HARDWARE_TARGETS.md), [Blackwell design](BLACKWELL_DESIGN.md), [X3D experiments](X3D_DESIGN.md) and [measurement plan](PERFORMANCE_PLAN.md).
5. Check [dependency admission](DEPENDENCY_POLICY.md), [build constraints](BUILD.md), [validation register](TESTING.md), [contribution rules](CONTRIBUTING.md) and [agent instructions](AGENTS.md).

Priority order is security, correctness, authorized compatibility, stability, native rendering performance, frame-time consistency, input latency, GPU utilization, CPU utilization, memory efficiency, maintainability and user experience. A performance gain cannot override an earlier constraint.
