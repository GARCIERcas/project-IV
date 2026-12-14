# Benchmark protocol · D6

No measured runs. Primary benchmark uses native output resolution with upscaling and generation off. Record upscaled rendered frames and generated display events in separate series. Label repeated, dropped and discarded frames. Never add generated events to rendered throughput.

## Run record

Store run ID, UTC start, commit and binary SHA-256, toolchain, policy hash, OS build, chipset and GPU drivers, CPU topology, GPU variant, RAM configuration, storage, display refresh and VRR, resolution and render scale, full graphics and pacing settings, workload revision, seed, camera path, input replay hash, duration, warm-up, cache state, power source, temperatures, clock ranges, background load and instrumentation version. Exclude machine identifiers, paths and raw input. Store local raw events with frame ID, queue, monotonic timestamp, clock domain and units. Version the reducer and retain invalid runs with reason.

## Measurements

- Use successive completed native render events in order. With n valid positive intervals in seconds, average FPS = n / sum(intervals). Report frame times in ms at p50, p90, p95, p99 and p99.9 using sorted nearest rank ceil(p × n). For 1% and 0.1% lows take the reciprocal of the arithmetic mean of the slowest ceil(fraction × n) intervals. Report sample counts. Separately record present and displayed cadence. Missing or reversed events invalidate affected series.
- Record CPU frame start to submission and wait time separately with a monotonic high-resolution clock. Use calibrated per-queue GPU timestamps and frequencies. Report overlapping spans separately, never sum parallel queue durations as elapsed time. Log clock uncertainty and disjoint or unsupported samples.
- Record input receipt to simulation, submission and present by ID. Report physical click-to-photon only with calibrated external instrumentation. Distinguish software delay, display latency and generated cadence.
- Sample process CPU time divided by wall time and eligible logical processors, plus per-core utilization. Record per-engine GPU busy time over wall time with documented counters. Sample at 100 ms where supported, report gaps. Record RAM private commit and working set, VRAM local/nonlocal usage, budget and allocator peaks. Mark unavailable counters explicitly.
- Record shader and PSO queue wait and execution separately, hit rate and failures. Measure asset request to usable fence completion, IO wait, decode and upload. Report completed storage bytes per wall second separately from decoded output.
- Proposed stutter metric counts intervals exceeding both 33.33 ms and twice the previous 120-frame median, per eligible minute. Exclude first 120 from that rate only. Also report absolute counts over 50 and 100 ms and longest stall. Keep outliers.

## Comparison gates

Pre-register a primary metric and practical margin before testing. Default experiment uses five or more paired trials per condition in randomized AB/BA order. Use identical deterministic traces, 60 s warm-up for steady state, then fixed duration at least 300 s with at least 10,000 intervals per trial for tail comparison. If insufficient, lengthen both arms and rerun. Measure cold startup separately from first request with fresh project caches, never purge OS caches. Record uncontrolled effects.

Compare per-pair differences and report all samples, median and a paired bootstrap 95% interval with fixed seed and 10,000 resamples. Small samples limit inference. Expand trials if inconclusive. Require interval entirely beyond the declared improvement margin and within predeclared regression tolerances for p99, latency and memory. Require identical validated output, no additional errors and unchanged protections. Repeat on a second matching system before recommending a profile. No automatic promotion.
