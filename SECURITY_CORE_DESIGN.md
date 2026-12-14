# S1 · security foundation

## Current authority

The single iv-security library keeps five pure modules together. Manifest, checkpoint, path and policy consume borrowed data. Broker owns at most 32 synthetic reservations. The workspace exposes no launcher or loader. No Rust FFI or unsafe code. Windows SDK experiments are separate source, outside Cargo. No iv-sandbox, iv-broker or iv-test-runtime package until an actual transport, process owner or toolchain boundary needs it.

The controller may configure up to 64 distinct (capability, nonzero object ID) pairs. Duplicate or zero entries reject the entire configuration. Default policy is empty. Only an explicitly matched Ipc pair permits marker reservation or cancellation. Every other operation is disabled, including reads, writes, devices, executable loading, unrelated processes, elevation and network. No paths to personal documents, wallets, profiles or secrets exist in the protocol. Manifest claims never populate the ceiling. Successful checks convey no Windows authority.

## Bootstrap still required

The independent release reviewer must provision a protected launcher identity, anchor and monotonic state outside the mutable distribution. Require a reviewed signature suite with a domain-specific envelope binding the exact schema payload and key ID. Verify canonical bytes, key purpose, validity, publisher and revocation against the independent root. No adjacent key, private signing key or trust on first use. Rotation requires authenticated successor metadata and explicit removal of revoked keys. Never fall back to an old key.

Authenticate offline status and clock evidence before checking windows. Require a strictly increasing generation for updates. Same-generation restart requires the exact pinned release and bytes. Atomically persist new pins and the high-water mark with rollback resistance before activating a release. Deny missing, restored, expired or contradictory records. checkpoint::compare tests equality and freshness predicates only. No cryptographic provider, provisioning, durable counter, trusted clock or signature verification exists.

## Files and image mapping

path::relative accepts 1–240 bytes of slash-separated lowercase ASCII segments of 1–64 bytes. Allow digits, underscores, hyphens and internal dots. Reject consecutive dots, leading or trailing dots, DOS device stems including extensions, backslashes, colons, spaces, NUL, tilde aliases and Unicode. Use path::identifier for the narrower slug grammar. Text acceptance never permits an open.

A future broker must hold non-replaceable root and ancestor handles, enforce minimum access masks and DACLs, establish volume and file IDs, reject reparse tags and hard-link ambiguity, and verify type and link counts on handles (W3). Flagging only the final segment fails to constrain ancestors. Pin identities through commit, staging new data on the same controlled volume. Revalidate both endpoints before atomic replacement and preserve prior data on cancellation. No reviewed race-resistant traversal or replacement primitive has been selected. Writes stay blocked.

Unify EXE, DLL, helper and compiler policy. Inventory initial, forwarded, delayed and transitive imports before workload activation. For each file verify actual digest, expected signing identity, chain and offline status independently. WinVerifyTrust requires its documented success result and a separate publisher match. Exclude current directory, PATH, ASI, mod and arbitrary user-selected binaries. Consider LoadLibraryExW only with an absolute verified path and restricted search flags for immutable dependencies and approved system locations. This cannot constrain imports already mapped at process startup. A validated file handle cannot prove a path-based loader reopened the same object. Until independent launcher trust and immutable mapping are demonstrated, all such loading remains blocked.
