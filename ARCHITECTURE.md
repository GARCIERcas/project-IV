# Project IV system boundaries

Windows 11 x64 target. S0 and the uncompiled S1 library exist. See SECURITY_CORE_DESIGN.md for the implemented subset. The following contracts are design proposals, with no executable path or supported device yet. Names identify responsibilities, not packages. Split a crate when isolation, independent validation or build ownership requires it. Keep unsafe platform bindings out of pure data logic. No C++ layer until a documented SDK ABI requires a small separately reviewed adapter with explicit ownership, fixed layouts and contained exceptions.

## Proposed data flow

1. A standard-user launcher (future ProjectIV.exe) consumes bounded preferences and independently authenticated policy. It displays verified inventory, capability and warning states. Treat configuration, filenames and hardware reports as untrusted. Do not parse content or load optional graphics libraries here.
2. Trusted security logic verifies a frozen runtime closure. Trusted sandbox setup constrains a fresh child before workload access. A broker opens only scoped objects. Launcher retains termination and policy authority. Child cannot mint rights.
3. Restricted runtime receives a versioned session descriptor and minimum handles. Decode synthetic content there. Submit bounded work to device owners. Return only counters, enumerated errors and completion records. Observed device support never authorizes a workload.
4. Broker rejects unknown versions, unsolicited handles, stale generations, repeated sequence numbers, unrecognized operations and oversized messages before allocation. Proposed limit 64 KiB per control message and 32 pending per session. Use private inherited endpoints, no public listener, fixed-width fields and checked lengths. Bind each opaque object ID to session, rights and lifetime. Never accept arbitrary host paths, pointers, commands or raw log text. On violation close channel, terminate job, discard pending writes. Confirm limits under stress.
5. On normal stop reject new work, cancel reads, drain bounded queues and wait for device completion with a deadline. On timeout discard the process and transient state. Commit only validated records. Do not automatically restart.

## Contract matrix

All rows deny network, including loopback and shares. All return explicit typed errors on failure, validate input sizes with checked arithmetic, bound allocations, prohibit unwinding across ABI boundaries and require malformed input plus cancellation tests where applicable. No unsafe Rust by default. Device and OS boundaries additionally require audited handle ownership, lifetimes and thread constraints.

Trust and filesystem profiles apply to every named unit below. P is pure and has no IO privileges. T runs in trusted standard-user control code. R is restricted and has no direct path access. I is a separate offline instrument for synthetic runs only. FS codes are maximum grants. None means no filesystem. V reads verified immutable runtime artifacts, A reads authorized content, W brokers per-session save/config/cache/temp objects subject to SECURITY.md, C accesses preferences and local diagnostic records only, B writes consented benchmark results only. R access to A or W is through scoped broker objects only. Dependencies below are logical contracts. Use iv-core values across domains, never link R implementations into T.

Unit | Responsibility and proposed public operation | Requires | Trust / FS | Thread and safety invariant | Failure response | Required test and performance criterion
---|---|---|---|---|---|---
iv-core | classify review via Verdict | Rust std | P none | immutable values | no default verdict | distinct values, no heap
iv-launcher | present status and request session(profile) | security, sandbox, broker | T C | UI owner, bounded events | show refusal | malformed settings, no UI waits on GPU
iv-security | verify inventory against signed policy | trusted root, Windows trust | T V | serialized immutable snapshot | deny session | mutation corpus, one verification pass per frozen object
iv-sandbox | create restricted session(policy) | security decision, Windows | T V | single owner of process handles | destroy child | rights probes, setup outside frame loop
iv-vfs | open(root ID, segments, rights) | policy, Windows handles | T A/V/W | broker pool, no path reopen | deny object | replacement races, bound outstanding requests
iv-runtime | run synthetic session(descriptor) | IPC client, workload modules | R none | coordinator owns cancellation | stop session | broker loss, bounded shutdown
iv-pe | inspect bytes into validated metadata | bounded slices | P none | reentrant checked ranges | reject input | truncation corpus, linear scan plus bounded tables
iv-loader | plan synthetic image layout(metadata) | pe, memory limits | P none | immutable ranges, never execute | reject overlap | overflow fixtures, cap sections
iv-hle | compare documented API observations(test ID) | approved system specs | R none | per-test state | unsupported operation | independent oracle, bounded calls
iv-compat | match evidence(build, profile) | signed evidence summaries | P none | immutable lookup | UNVERIFIED | stale evidence, no hot-loop queries
iv-gta6 | reserved assessment record only | F1, compat | P none | no code or entry point | BLOCKED | require all F1 rows, zero runtime work
iv-x3d | propose placement(topology, profile) | Windows topology snapshot | P none | immutable plan, no affinity writes | OS defaults | asymmetric and unknown maps, recompute on changes only
iv-memory | reserve(bytes, domain) and retire(ticket) | budget snapshot | R none | sharded pools, generation IDs | backpressure | pressure and stale ticket, stay within quotas
iv-streaming | request(asset ID, deadline) | memory, broker, copy queue | R A | IO pool, owned buffers | cancel or lower detail | churn, track p99 delivery
iv-blackwell | select render plan(caps) | D3D12 snapshot | P none | immutable policy | disable unsupported path | mixed capabilities, once per device generation
iv-d3d12 | probe, submit(batch), retire(fence) | DXGI, D3D12, memory | R none | queue owners, audited COM lifetimes | device lost stops session | debug validation, no per-frame global drain
iv-shader | compile(owned source, target) | verified DXC | R A | isolated bounded workers | reject diagnostics | invalid profiles, compilation off render thread
iv-pipeline | resolve(key, validated blob) | shader, device, broker | R W | deduplicate pending tasks | discard cache | tamper tests, one job per key
iv-raytracing | build scene and dispatch(plan) | DXR, pipeline, memory | R none | fence-protected scratch | raster fallback if verified | rebuild stress, fit budget
iv-dlss | evaluate feature(frame inputs) | approved NVIDIA SDK, device | R none | render owner, validate extents | disable feature | missing inputs, measure overhead separately
iv-reflex | mark(frame ID, stage) | approved SDK, runtime | R none | ordered IDs across owner threads | disable markers | order tests, measure latency delta
iv-audio | enqueue(samples, timestamp) | WASAPI or XAudio2 | R none | single consumer ring | silence and report | unplug test, zero callback allocations
iv-input | poll(focus, time) | Raw Input, XInput or GameInput | R none | foreground event owner | clear stale state | focus and unplug, bounded queue age
iv-benchmark | summarize(trace, run context) | metric schema | I B | offline reduction, validate clocks | invalidate incomplete runs | known traces, linear ingest

## Ownership and staging

Group launcher, security, sandbox and broker behind a control interface, retaining a pure policy module. Runtime owns rendering, media and streaming. Keep CPU policy pure over snapshots (iv-x3d). Keep offline evaluation independent from the shipping graph. Create apps only at first process experiment, tests and fuzz directories with their first fixtures, shaders at first owned HLSL sample, benchmarks with the first trace, tools only for reviewed automation. Root documents stay directly discoverable. Keep protected research outside this public repository.

## Memory and streaming contract

Track reserved virtual space separately from committed pages, resident RAM, upload staging and local/nonlocal GPU usage. Each allocation consumes a checked reservation before enqueue. Maintain per-class ceilings plus emergency headroom. Sample DXGI budget changes (M5). Deduct only outstanding bytes absent from reported usage, with saturating arithmetic. On stale telemetry freeze optional admissions. Never treat installed capacity as available budget.

Use page-backed arenas for transient CPU work, size classes for recurring objects and dedicated large allocations. Record high water, internal slack and largest free range. Move only idle relocatable objects through versioned indirection. A cancelled IO request retains its buffer until completion. GPU retirement requires the last completion on every consuming queue.

Generate seeded grid tiles with declared sizes, content digests and bounded expansion. Sweep camera paths through dense cells, reversal and teleport. Prioritize visible deadlines then speculative neighbors with aging. Cap read-ahead by bandwidth and free staging. Flow is requested → reserved → asynchronous NVMe read → validated decode → upload → resident → retiring. Drop stale generation completions. Evict cold unreferenced tiles first. Under pressure shrink read-ahead, then degrade optional detail, then fail explicitly. Compare ordinary overlapped IO against DirectStorage and documented GPU decompression only after rights, isolation, output equality and resource bounds are verified.

## Media and launcher contracts

Measure event-driven WASAPI shared playback against XAudio2 separately. Negotiate endpoint, format and channel mask, use bounded timestamped blocks, track device clock drift against session time and reset on device change. Count underruns and test stereo and multichannel routing. No capture. Raw Input keyboard and mouse only while focused (M19). Poll supported controllers through one selected API per device, deduplicate IDs, timestamp at receipt and flush on blur. Never record key content.

Phase 12 portable native UI uses local validated profiles, explicit monitoring controls and redacted rotating logs. Show last verified build, isolation result, missing prerequisites and separate native/generated metrics. No embedded web, accounts, ads, updates or background agents. Absent evidence leaves launch disabled.
