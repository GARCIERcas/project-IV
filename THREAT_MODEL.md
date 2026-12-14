# Threat model · T0

Protect host credentials and user files, approved code identity, licensing boundaries, save integrity, benchmark credibility and host availability. Assume hostile local input, compromised runtime, malicious package supplier, stale signed release, concurrent same-user file replacement and buggy device components. Respect the Windows kernel and approved driver baseline as trust assumptions. A compromised kernel, hostile administrator, physical attacker or compromised signing root exceeds the proposed guarantee. Stop on evidence of compromise. Same-user control of launcher memory or trust store remains an unresolved prerequisite for stronger claims.

Boundary crossings are supplier → build → portable package, package → launcher, launcher → broker → child, child → OS/driver/device, and child → persisted state or reports → next session. Treat return traffic as hostile. Risk order follows potential authority gained, then availability and diagnostic cost. All controls below are proposals. None has passed.

ID / impact | Attack and asset | Control and negative test | Residual risk and disposition
---|---|---|---
T1 critical | replaced compiler, macro or package runs at build time | close graph, independently attest tools, compare clean builds, inject unexpected build step | compromised common toolchain, block release without independent review
T2 critical | valid old manifest or replaced DLL executes in launcher | authenticated generation, publisher and frozen graph, test rollback, duplicate fields and swap during load | initial imports and root compromise, block launch
T3 critical | compromised runtime inherits access to parent or escapes lifecycle | minimal token, handle list and job, probe synthetic sentinel handle and child creation, kill broker | ambient grants or duplicate handles, reject on survival
T4 critical | crafted IPC turns broker into file deputy | session-bound IDs, strict lengths and state, replay cross-session requests and exhaust credits | parser errors, terminate on violation
T5 critical | junction, hard link or rename redirects save to private data | scoped handles and DACL, race directory swaps against dummy denied tree | unresolved atomicity blocks writes
T6 high | runtime exfiltrates via DNS, loopback, share, logs or input | isolated monitoring with synthetic markers, deny network and background capture, redact records | covert channels and OS services, block on unexplained traffic
T7 high | malicious asset, PE or shader corrupts memory or reaches driver | bounded parsers, approved synthetic inputs only, fuzz offline, reject invalid shader before submission | driver defects remain, disable failing path
T8 high | expansion bomb or stalled fence exhausts RAM or GPU | quotas, bounded expansion and timeout, simulate budget collapse and cancellation | driver timeout may affect desktop, abort stress run
T9 high | tampered cache or stale capability changes behavior | validate identity, schema, bounds and content, reject old driver key and corrupted payload | writable caches untrusted, rebuild from verified inputs
T10 high | unlicensed artifact or contaminated specification enters release | F1 and provenance gate, reject missing approval in mock dossier | ambiguous rights halt distribution
T11 medium | generated frames inflate results or missing clocks hide stalls | immutable raw traces, reconcile frame IDs, test missing event and duplicate samples | instrumentation bias, withhold affected metrics

For each profile collect versioned policy digest, effective rights, fixture ID, expected and actual decisions, termination outcome and redacted monitor evidence. Security reviewer owns T2–T9, build reviewer T1, provenance reviewer T10, benchmark reviewer T11. Roles remain unassigned. Any failed protection reopens the corresponding blocker. Reassess on OS, driver, dependency, grant, protocol or trust-root change.

## S1 residual exposure

T2 and T9 remain critical release gates. An attacker controlling both snapshot and inventory can make them agree. The comparison function authenticates neither. T4 now has a pure state machine, whose controller must never reuse a session pair or select policy from a request. Unlimited session creation and transport starvation still require limits. T5 lexical checks cannot detect a hard link. T3 and T6 require externally observed process and network tests even if profile setup succeeds. No V2–V4 runtime evidence exists.
