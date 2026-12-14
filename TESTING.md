# Validation register

Planned, unless explicitly listed as executed in the phase report. Each test record needs case ID, revision, profile, synthetic fixture digest, preconditions, expected result, observed result, exit status, reviewer and redacted evidence. Distinguish skip, failure and unavailable instrumentation. Never promote skipped cases.

ID | Fixture and operation | Oracle
---|---|---
V0 | parse workspace TOML, enumerate members, lock entries and files, resolve local links, compare contracts with brief | one local library, five S0 values, 24 distinct units, no imported packages or broken links
V1 | compile and test S0 on approved Windows host | frozen graph unchanged, pairwise test passes, warnings reviewed
V2 | mutate one manifest field at a time, truncate, duplicate, roll back, substitute signer or dependency, race image replacement | no unverified image mapped, explicit denial before launch
V3 | restricted benign probe under each device profile, synthetic denied files and isolated network endpoints, crash broker | all forbidden attempts denied, only listed handles inherited, no survivor
V4 | IPC length boundaries, stale IDs, message flood, alias and junction races, canceled save | no cross-session disclosure, bounded memory, prior valid save preserved
V5 | own PE fixtures with known fields, every truncation, checked range overflow, malformed directories and overlap | exact metadata or typed rejection, no mapping or execution
V6 | independent timing, allocation and synchronization traces | documented return and error values, no deadlock within declared deadlines
V7 | deterministic triangle and texture, queue overlap, shader errors, device loss, stale PSO | predeclared image tolerance, no validation errors or early reuse, safe teardown
V8 | topology snapshots, live default and opt-in trials, rejected profile | identical workload output and restored scheduling state
V9 | seeded tile churn, low budgets, late completions and cancellation | correct tile digests, no quota breach, all tickets retired
V10 | generated tone, endpoint switch, scripted focus and disconnect | correct channels, no input after blur, recorded latency and underruns
V11 | 10,000 intervals of 10 ms plus a separate generated stream, duplicate and missing IDs | native average and both lows 100 FPS, p99 10 ms, invalid traces rejected
V12 | mock evidence with one missing F1 row and stale profiles | launch remains disabled, precise reason visible

Future fuzzing targets pure parsers and IPC decoders in isolated, quota-limited offline jobs. Use generated seeds, structure-aware and byte mutation, coverage tracking and minimized regression cases. Treat crashes, hangs, unchecked allocation and inconsistent acceptance as failures. No live targets or proprietary inputs. Approve tools separately. Retain minimized synthetic reproductions and rerun after fixes.

For isolation use independent OS-level file, process, module and network observations alongside application assertions. Establish positive control that the monitor sees allowed fixture events. Missing monitoring invalidates the run. Never probe actual secrets or change host protections.

## S1 coverage and limits

V0 now expects iv-core and iv-security only. Run python3 -I -B tests/preflight.py -v for four independent source checks covering manifest and lock inventory, document links, canonical example bytes and the 44-byte little-endian fixture. These checks do not compile Rust.

V1 requires both clean revisions and frozen commands in BUILD.md. V2 Rust cases in crates/iv-security/tests/manifest.rs cover ordering, omissions, encoding, truncation, graph edges, digest shape, time, rollback floor and snapshot mismatch. Invalid signatures, trusted clocks and mapped file substitution require B4. V3 requires the separately authorized [isolation matrix](ISOLATION_TEST_MATRIX.md). V4 Rust cases in policy.rs and broker.rs cover lexical aliases, disabled rights, malformed frames, scope, cancellation and quotas. Actual reparse resolution, atomic writes and IPC transport remain untested. Fixture digests are recorded in RESEARCH_LOG.md.
