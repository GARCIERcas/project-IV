# Qualification matrix

The reference development target is Windows 11 x64, RTX 5090, Ryzen 7 9800X3D, 64 GB DDR5 and NVMe. Minimum requirements are unknown. No device in this matrix is qualified. A1 lists 96 MB L3 for the reference CPU. Do not extrapolate availability, clocks or topology from model strings.

Cohort | Intended coverage | Why separate
---|---|---
Blackwell | RTX 5090, 5080, 5070 Ti, 5070, 5060 Ti, 5060 and other officially supported RTX 50 Series variants | record exact device, subsystem, mobile/desktop variant, memory, node, feature tiers, budget, power envelope and driver per test
Zen 3 X3D | Ryzen 7 5800X3D | include an earlier cache and memory platform
Zen 4 X3D | Ryzen 7 7800X3D, Ryzen 9 7900X3D and 7950X3D | compare single and multiple cache domains, asymmetric configurations and core counts
Zen 5 X3D | Ryzen 7 9800X3D, Ryzen 9 9900X3D and 9950X3D | retest scheduling per chipset and OS revision
Future X3D | verified compatible parts only | unknown mappings take the OS baseline

Begin with reference hardware, then repeat on a lower-budget GPU and at least one measured asymmetric CPU before generalizing. Repeat baseline tests on each named model before claiming that model. Cover mixed adapters, changed drivers, unknown topology and missing features with synthetic capability snapshots. A snapshot tests decision logic only. Keep test IDs tied to exact measured hardware and profile. Determine minima only from a published workload, quality target, stability duration and passing boundary tests.
