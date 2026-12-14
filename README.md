# Project IV

Independent compatibility research for Windows 11 x64, NVIDIA Blackwell and AMD Ryzen X3D. Primary research question: can an authorized execution environment for Grand Theft Auto VI be established?

**GTA VI execution is BLOCKED.** [The evidence gate](FEASIBILITY.md) has no verified title-specific authorization or execution contract. No game, launcher, emulator, graphics backend or sandbox is delivered. ProjectIV.exe is the future launcher name. The scope excludes general-purpose Xbox emulation.

Cloud development includes a Rust security library, an in-memory broker, a bounded PE/COFF inspector, synthetic ABI and staging probes, and a CPU-side D3D12 dispatch planner with offline HLSL checks. [Run offline checks](BUILD.md). Native Windows and device work remains in the [Windows queue](WINDOWS_TEST_QUEUE.md) and [hardware queue](HARDWARE_TEST_QUEUE.md). Formal clean-room separation is UNVERIFIED.

## Review path

1. Read [Phase 0 report](PHASE_0_REPORT.md), [compatibility status](COMPATIBILITY.md), [blockers](BLOCKERS.md) and [roadmap](ROADMAP.md).
2. Review [independence policy](CLEAN_ROOM_POLICY.md), [provenance](SOURCE_PROVENANCE.md), [research record](RESEARCH_LOG.md) and [primary references](TECHNICAL_REFERENCES.md).
3. Inspect [architecture](ARCHITECTURE.md), [decisions](DECISIONS.md), [security contract](SECURITY.md) and [threat model](THREAT_MODEL.md).
4. Compare [hardware targets](HARDWARE_TARGETS.md), [Blackwell design](BLACKWELL_DESIGN.md), [X3D experiments](X3D_DESIGN.md) and [measurement plan](PERFORMANCE_PLAN.md).
5. Check [dependency admission](DEPENDENCY_POLICY.md), [build constraints](BUILD.md), [validation register](TESTING.md), [contribution rules](CONTRIBUTING.md) and [agent instructions](AGENTS.md).

Prioritize working code, security and correctness. Validate compatibility with permitted specifications and independent experiments before hardware tuning. Keep distribution review for release preparation.
