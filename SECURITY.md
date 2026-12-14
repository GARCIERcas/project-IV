# Security contract · enforcement remains unverified

Phase 1 adds [pure checks](SECURITY_CORE_DESIGN.md), [inventory review](TRUST_MANIFEST_SPEC.md) and [in-memory IPC](BROKER_PROTOCOL.md). These are uncompiled. The full contract below remains a target. See [Windows experiment limits](ISOLATION_TEST_MATRIX.md).

Treat every missing, malformed, expired or untested grant as denied. Standard-user, offline, visible sessions only. No launcher elevation. A process split limits shared state, but effective isolation requires measured OS enforcement. See [threat scenarios](THREAT_MODEL.md).

## Trust bootstrap and component identity

The launcher itself needs independent distribution verification and a protected trust anchor. A key next to a writable manifest is insufficient. Determine signer custody, offline root provisioning, authenticated rotation, freshness and rollback protection before enabling execution. A writable portable folder alone cannot defend against same-user replacement.

Proposed signed envelope covers exact canonical bytes, schema version, platform, release ID, monotonic generation, validity window, key ID and complete ordered component list. Specify one serialization and signature suite after review. Enforce size and depth limits before decoding. Reject ambiguous encodings, duplicate IDs, duplicate keys, unknown fields, missing entries, unsupported algorithms, stale versions or uncertain time/trust. No trust on first use.

Component field | Invariant
---|---
name and relative location | unique canonical ID and path under verified root, including architecture and role
version | exact reviewed build, no ranges
sha256 | 64 lowercase hex characters, digest of final distributed bytes
expected_publisher | approved signing identity and key policy, never display text alone
source_provenance | reviewed source revision and build attestation ID
license | license ID and reviewed redistribution evidence
permitted_capabilities | closed list of resource IDs, rights, quotas and applicable session type, empty by default
requires | exact component IDs for the transitive closure, reject unexpected edges

Verify the signature against the independent anchor before trusting claims. Intersect requested rights with local ceiling and tested profile. Verify every app-supplied executable, DLL, native helper, compiler and delayed dependency before load, including digest, expected publisher, chain, revocation status and architecture (M12). Fail closed on unknown status, including stale offline evidence. No implicit online revocation traffic. Require a reviewed offline trust snapshot or refuse. No detection based solely on extensions.

Resolve the entire dependency closure before spawning. Exclude current directory, PATH, user-writable search roots and automatic plugins (M11). Use explicit reviewed absolute locations and constrained dependency search. Prove image mapping uses the same immutable identities checked, including parent directories, initial imports before application code, indirect and driver loads. If the OS loader can reopen mutable paths, verification is inadequate. A hash after loading is too late. Define and independently verify the Windows and driver trust baseline separately, inventory its exact approved images and invalidate on servicing. Unresolved bootstrap or load guarantees block that configuration.

## Restricted creation experiment

1. Establish authenticated profile and a private job with kill-on-close, no breakaway, resource ceilings and bounded process count (M3). Validate nesting behavior. Keep the controlling handle outside the child.
2. Start from no capabilities. Evaluate AppContainer identity (M2), restrictive DACLs (M20) and privilege reduction (M13). Test supported combinations, token groups, privileges, integrity level, device rights and ambient object access. A restricted token alone cannot substitute for proven isolation.
3. Apply compatible creation mitigations before first user instruction. Evaluate DEP, ASLR, CFG, extension-point blocking, child-process restrictions and dynamic code restrictions individually then together. Use explicit handle inheritance list (M14), no inherited console, credentials, parent process handles or writable executable objects. Prepare sanitized environment and working directory.
4. Require verified job association and constrained token before executing the workload. Check effective policy while suspended where supported. Destroy failed starts. No permissive fallback. Terminate on broker disconnect, quota breach or deadline. Test launcher crash, surviving handle copies and descendant containment.
5. Give no internet or private network capabilities. Verify denial of DNS, TCP, UDP, IPv4/IPv6, loopback, LAN, UNC, local proxies and indirect broker requests on an isolated test network. Do not rely on absence of Winsock calls. Never change host firewall, Defender, exclusions or security mitigations.

## Filesystem authority

Broker grants by root ID and minimum operation. Content is read-only data. Verified runtime is read-only with execution only for listed images. Save and configuration permit bounded schema-checked reads and transactional writes. Cache is replaceable untrusted data, temp is session-private with quota and cleanup. No executable mapping from any writable root. Deny personal documents, browser profiles, authentication and credential stores, wallets, unrelated applications, devices, network shares and unspecified paths.

Accept relative segments only. Reject absolute, UNC, drive-relative and device namespaces, dot segments, alternate streams, NUL, separators inside a segment, reserved aliases, ambiguous case or normalization and trailing dots/spaces. Prefer generated ASCII IDs. Resolve each hop relative to a stable authorized directory identity, without following symbolic links, junctions or other reparse points (M15). Deny unexpected volumes, hard-link aliases and mutable ancestors. Validate identity, access mask and type on the actual handle. Never validate a string then reopen. Restrict create, delete, rename and replacement at both endpoints. Stage fresh files under controlled parents and commit atomically only after revalidation. Require a documented race-resistant primitive and hostile concurrency tests before enabling writes. Path filters supplement token and ACL enforcement.

## Device qualification matrix

Run each row under the entire proposed profile and compare to an independently authorized benign control. For each, repeat forbidden file, network, process and handle probes during initialization, operation and failure. Any unauthorized success rejects the profile. A functional failure disables that feature.

Workload | Potential incompatibility | Required evidence
---|---|---
D3D12 and NVIDIA driver | device access, indirect DLLs, shader caches, dynamic code policy | verified module closure, create device, submit, present, remove device, no writes beyond grants
GPU resources | shared handles and residency pressure | no cross-session opens, fence completion and bounded retirement under pressure
Audio | endpoint service permissions | playback and hotplug under minimum rights, no microphone access
Controllers | device enumeration or background events | focused input and reconnect, no cross-app capture
Storage | broker throughput, DirectStorage paths or GPU decode | compare scoped IO, cancellation and decompression with identical confinement

## Non-negotiable exclusions

No hidden telemetry, requests, services, persistence, autostart, automatic executable retrieval or updates, DLL/ASI discovery, unofficial unlockers, unverified extensions, unnecessary obfuscation or anti-debugging. No unauthorized process access, credential access, elevation or license manipulation. No OS protection changes. Report concerns privately to maintainers through a verified private channel. No public secrets or protected samples. Suspend affected approvals, preserve redacted evidence and require regression tests before reopening.
