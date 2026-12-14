# Blocker register

Status during Phase 1. Owners are required roles, not assigned people. A closure requires an evidence ID and independent review.

ID | State and effect | Owner and closure evidence
---|---|---
B1 | BLOCKED · GTA VI execution and Phase 9 | rights and technical reviewers, every F1 condition for identical authorized build
B2 | UNVERIFIED · formal clean-room separation | provenance reviewer, named disjoint roles, access records, approved S0 and S1 review or independent replacement
B3 | BLOCKED · build qualification | build owner, approved pinned compiler and Windows x64 environment, V1 and independent reproduction. No Cargo, rustc, MSVC or Windows SDK here. Both lock revisions unvalidated
B4 | BLOCKED · trusted launch | security owner, independent root, offline freshness, immutable import closure and rollback tests (snapshot comparison alone is insufficient) including launcher bootstrap
B5 | UNVERIFIED · sandbox, broker, device compatibility | Windows lab with separate live permission, V2–V4 observations, atomic handle resolution and per-device matrix
B6 | UNVERIFIED · Blackwell and X3D profiles | hardware lab, measured adapters, topology and repeatable V7–V9 traces
B7 | BLOCKED · external SDK integrations | dependency reviewer, versioned official documentation, exact licenses, verified inputs and redistribution approval
B8 | BLOCKED · distribution | release owner, project license decision, SBOM, signing custody, independent builds and Phase 13 assessment
B9 | GO · Phase 1 local source work only | owner directive P1, 2026-12-14. No live Windows run, tool acquisition, remote publication or Phase 2

B1 does not bar independent synthetic design. B4 and B5 are research questions for Phase 1 and bar reliance on a running boundary. No deadline or silent waiver converts them into approvals.
