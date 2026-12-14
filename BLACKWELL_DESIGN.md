# Blackwell graphics and shader design

D4 · experimental policy for owned workloads. All details below are proposed experiments. M4, M5, M17 and M25 establish the query and synchronization context. Require versioned SDK contracts before implementation.

## Device and frame plan

Enumerate DXGI adapters, distinguish software and hardware, bind the selected adapter identity to a session and create a D3D12 device at an explicitly tested feature level. Query shader model, root signature version, resource binding tier, typed format support, enhanced barriers, raytracing tier and queue capabilities. Record query status separately from returned values. Unknown disables that option. Invalidate all derived plans at device loss, driver change or adapter switch. Require a validated baseline raster path before optional paths.

Start with a single direct queue. Track resource use per subresource, producer queue, access, layout and last consumer completion points. Compile explicit pass dependencies into transitions, UAV ordering and aliasing barriers. Compare documented enhanced barriers against a separately validated legacy plan. Never remove ordering based on timing alone. Detect cycles before submission.

Give each recording worker its own command allocator per in-flight slot. Reset only after its GPU work completes. Record independent command lists in parallel and submit in dependency order through queue owners. Partition descriptor heaps into stable and transient ranges, validate root signature compatibility and defer reuse of descriptors, uploads, PSOs, resources and backing heaps until every consumer fence passes. Bound frames in flight. CPU waits only on required reuse, pacing, drain or recovery.

Add copy and asynchronous compute queues individually. Signal a monotonic fence per queue and wait at the first dependent consumer. Measure actual overlap and contention against direct-only operation. Feed M5 local and nonlocal usage to admission control before staging. Test pressure, paging, device removal, queue timeout and teardown. Validate image output before evaluating idle gaps, transitions, allocations, GPU timestamps and p99 frame intervals.

## HLSL, DXIL and pipeline lifecycle

Accept only approved project HLSL and scoped includes. Pin an official DXC compiler and validator after dependency approval. Record source and include digests, sorted definitions, entry, stage, target profile, flags, compiler and validator identities. Limit include depth, source size, time, worker count and variant count. Enumerate only required permutations. Reject unsupported targets, compilation failures, invalid DXIL, mismatched reflection, resource bindings or root signatures before device use. No undocumented translation.

Separate portable compilation keys from device PSO keys. Extend the latter with validated bytecode digest, serialized root signature, formats, samples, fixed-function state, adapter, driver, runtime and cache schema. Deduplicate concurrent requests. Prewarm known scenes in bounded low-priority batches. Never silently substitute a different shader on error. Mark missing required PSOs as failed workload preparation.

Treat disk blobs as untrusted. Length-check and authenticate against trusted metadata, validate before use, discard mismatches and atomically replace only after verification. A digest stored beside a mutable blob cannot establish origin. Disable persistent native pipeline blobs until safe provenance is demonstrated. Compare cold, warm, corrupted and driver-invalidated runs.

## Optional DXR

Gate on device tier and validated shader targets. Query prebuild sizes, alignment and scratch budgets. Build BLAS per geometry group and TLAS from versioned instances. Retain referenced BLAS while any TLAS depends on them. Compare rebuild, permitted updates and compaction. Synchronize builds before traversal and scratch reuse. Validate state object exports, shader table identifiers, stride, alignment, record ranges and local root data. Measure peak and steady memory and queue overlap. Skip the workload if the verified raster alternative cannot preserve its declared semantics.

## Vendor integration gates

N1 and N2 describe feature families. No SDK version, redistribution license, input set or hardware entitlement is approved. For each feature verify official access, exact binary identity, license and redistribution, capability query, required resources, color space, coordinate systems, synchronization, reset rules, driver limits and isolation tests. The following are candidate checks to reconcile with the selected guide, never a sufficient integration contract.

Feature | Evidence to request and validate | Failure behavior
---|---|---
DLSS Super Resolution | lower-resolution color, motion vectors, depth, jitter, exposure and history resets | native render
DLAA | native-resolution temporal inputs and supported mode | validated native AA
Ray Reconstruction | renderer-owned noisy lighting, guide buffers, motion and denoising contract | existing validated denoiser or skip
Reflex | simulation, submission and present markers, pacing ownership, supported latency capture | baseline pacing
Frame Generation | stable measured native baseline, motion/depth, UI separation, present integration, required Reflex mode | rendered frames only
Multi Frame Generation | independently queried mode and multiplier support, presentation timing and latency validation | disable generation

No proprietary binary patches or unofficial feature enablement. Reject missing data instead of synthesizing undocumented engine signals. Report temporal artifacts, HUD errors and latency alongside throughput.
