# V3 and Windows V4 · no live tests authorized

The two SDK translation units in experiments/windows are intentionally outside the Cargo graph. profile.cpp prepares an unnamed non-inheritable kill-on-close job with a single active process and 128 MiB process memory ceiling. It checks readback and prepares creation attributes for job assignment, a derived lab AppContainer SID with no capabilities, child-process restriction, DEP, extension point and dynamic-code restrictions. It releases the list before borrowed storage, then SID and job. Preparation ends without creating a process.

probe.cpp is a benign child source. It inspects only its own job membership, AppContainer token flag, restricted token state and child/dynamic-code policies. Exit 10–16 signals a specific failure in that order including token open and close errors. Exit zero would cover these observations alone. It cannot verify job identity, ACLs, network denial, handle leakage or cleanup.

## Prerequisites for a future controller

Require separate live approval, isolated disposable Windows 11 x64 lab, reviewed SDK build, authenticated images including probe imports, a dedicated provisioned identity and restricted token with unnecessary privileges removed. No inherited handles for this probe, no console or parent secrets, private working directory and an explicit minimal Unicode environment. Establish DACLs on synthetic fixtures first. Create suspended with effective restrictions from creation, verify token identity, job membership, process mitigations and no unintended grants before resume. Abort and destroy on discrepancy. No activation path exists while B4 is open.

Case | Required observation and positive control | Status
---|---|---
Token and ACL | scoped synthetic fixture readable, separate dummy denied tree inaccessible, no writes beyond grants | BLOCKED
Network | authorized monitor sees control endpoint traffic, restricted session fails controlled DNS, IPv4/IPv6, TCP, UDP, loopback and share probes | BLOCKED
Handles and descendants | control sees synthetic sentinel, child cannot use it or create another owned probe, no job handle leaks | BLOCKED
Lifecycle | observe successful controlled exit, disconnect and terminate controller mid-run, verify zero survivors independently within predeclared deadline | BLOCKED
Quotas | confirm job and PID, bounded allocations under cap, excess denied with host intact | BLOCKED
V4 files | race disposable junction, symlink, hard-link and directory replacement against denied sentinel, cancel staged writes, no external change | BLOCKED
Graphics | RTX 50, D3D12 and driver imports may need device rights or dynamic code. Verify identity, resource sharing and cache writes | BLOCKED
CPU and media | X3D scheduling under job quotas may skew timing. Check default CPU eligibility, focused controllers and playback without capture | BLOCKED
Storage | scoped NVMe and DirectStorage may require different handle rights. Verify cancellation and budgets | BLOCKED

No host firewall or security changes. Use only owned test images and synthetic resources. Record policy digest, allowed-control observations, expected and actual decisions, lifecycle timestamps and monitor coverage independently. Lack of monitor evidence invalidates the run. Never weaken a profile to obtain a pass.
