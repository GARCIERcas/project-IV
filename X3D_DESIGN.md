# Ryzen X3D scheduling experiments

D5 · baseline is unmodified Windows scheduling with installed AMD chipset policy. No changes to BIOS, SMT, power plan, overclocking, driver policy or security mitigations. The optimization unit is one workload on a measured configuration.

## Build a topology snapshot

Query GetLogicalProcessorInformationEx for processor cores, groups, NUMA relationships and caches (M7). Join group and logical index to CPU Set IDs from GetSystemCpuSetInformation. Preserve SMT siblings, L3 sharing masks and capacities, parking, eligibility and reservations. Validate record lengths and masks, handle changing buffer sizes with bounded retries, and reject contradictory or incomplete mappings. Never equate a group, NUMA node or L3 domain with a physical CCD by definition. Label CCD and stacked-cache placement only with independent AMD evidence. Recompute after topology or eligibility changes.

Topology | Candidate experiment | Counterexample to test
---|---|---
Single confirmed CCD | compact hot working sets and local queues with normal priorities | extra workers contend on SMT siblings
Multiple domains with confirmed unequal cache | compare soft CPU Sets for cache-sensitive simulation versus unrestricted background decode or shader work | higher frequency or scheduler migration wins
Equal or unknown domains, future CPUs | keep default placement, measure layout alone | misleading model string or partial group view

## Change one variable at a time

1. Measure serial reference, worker-count sweep and bounded shared queue. Compare per-worker deques with local-first stealing and delayed cross-domain stealing. Keep ownership explicit and prohibit cyclic waits between simulation, IO and compilation.
2. Sweep deterministic hot sets below, near and above observed L3 sizes. Compare array-of-structures to hot/cold split or structure-of-arrays layouts. Measure independent padded counters versus shared cache-line writes. Use measured line size. Compare reusable per-worker arenas with ordinary allocation, including peak footprint.
3. Pass owned batches over bounded channels. Vary batch size, record lock wait, queue age, steals, migrations, context switches, throughput and p99 latency. Add decompression and shader compilation contention separately. Reserve foreground headroom by limiting concurrency before testing lower background priority. No real-time priority.
4. Only then compare eligible soft CPU Sets (M6). No global pinning. Snapshot prior selections, restore on cancellation, error and normal exit, verify restoration. Disable overrides if restoration or eligibility cannot be proven.

Require deterministic output and identical security policy. Apply PERFORMANCE_PLAN.md across cold and warm runs with thermal and clock logs. Reject regressions in tail times, input response or stability. Store opt-in profiles keyed by CPU, topology, OS, chipset, build and workload. Expire profiles on mismatch. No measured improvement yet.
