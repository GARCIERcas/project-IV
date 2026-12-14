# Physical hardware queue

All pending. Use Windows 11 x64, owned synthetic workloads and [the measurement protocol](PERFORMANCE_PLAN.md). Record the exact device, driver, chipset, topology, OS, profile, build and raw traces. Begin on RTX 5090 and Ryzen 7 9800X3D if available. Retest each [target cohort](HARDWARE_TARGETS.md) before extending a claim.

ID | Experiment | Evidence to collect
---|---|---
H01 | RTX 50 adapter selection and D3D12 under the restricted profile | per-adapter feature tiers, driver closure, debug validation, device-loss cleanup and effective grants
H02 | Direct queue vs copy and compute, residency pressure | reference images, fences, retirement, local and nonlocal budgets, timing and p99 on reference and smaller-memory variants
H03 | DXC, PSOs, DXR and cache invalidation | cold and warm traces, stale driver key rejection, scratch peaks, image checks
H04 | Official DLSS SR, DLAA, RR, Reflex, FG and MFG if prerequisites hold | input contracts, resets, measured native baseline, generated stream separately, calibrated latency
H05 | Single and asymmetric multi-CCD Ryzen X3D | group-aware L3 sharing, eligibility and independent CCD identification on Zen 3, 4 and 5 cohorts
H06 | Default scheduling vs bounded stealing, layout and reversible CPU Sets | identical output, restoration after cancellation, contention, clock, thermal, migration and frame-time distributions
H07 | NVMe, DirectStorage and GPU decode under pressure | matching tile digests, cancellation, bandwidth, VRAM and RAM peaks, no stale publication
H08 | Combined audio, controllers and GPU load | routing, focus changes, hotplug, underruns, input latency, no expansion of privileges
H09 | RTX 50 tile_max dispatch | compare shared and supported WaveOps variants against iv_graphics::reference at 1, 127, 128, 129 and 65535 × 128 samples. Check readback before slot release
H10 | X3D staging | measure contention and cross-domain reuse using verified L3 relationships, unchanged default scheduling and identical inputs

A cloud build cannot close any row. Mark unsupported capabilities explicitly and keep them off.
