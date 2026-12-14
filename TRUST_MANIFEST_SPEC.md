# S1 payload format · schema 1

The Rust entry points are manifest::parse, manifest::validate and checkpoint::compare. This research format describes synthetic inventory only. [Example payload](crates/iv-security/tests/fixtures/review.ivm) contains artificial hashes and no signatures.

## Canonical bytes

1–65536 bytes, ASCII graphic characters and LF only. Every record is key=value followed by exactly one LF, including the last. No whitespace, BOM, quoting, escaping, blank lines, additional equals signs or comments. The caller must bound the read before buffering. The parser borrows the original bytes. Stable ordering avoids reserialization differences.

Position | Required keys in exact order | Validation
---|---|---
Header once | schema, release, generation, from, until, key | schema literal 1, release and signing key IDs, positive canonical decimal u64 generation and Unix seconds
Component block repeated 1–64 times | id, version, arch, path, sha256, publisher, source, license, requires, caps | ascending unique ID order, fixed ten keys per block

Identifiers are 1–64 lowercase ASCII letters, digits or hyphens, beginning with a letter and ending with a letter or digit. Exclude DOS device stems. Publisher, source and license are identifiers for externally reviewed records. They do not prove the existence of those records. Version has exactly three dot-separated decimal u64 values, no leading zeros except single zero. Only x86_64-pc-windows-msvc is accepted. The probe path is bin/probe.exe. Other IDs require bin/ID.dll, with the same validated ID and a 64-byte segment ceiling. Digests contain exactly 64 lowercase hex characters. No digest is computed here.

Use a single hyphen for an empty list. Otherwise use strictly increasing, comma-separated identifiers, maximum 64, no duplicates. Capabilities are device, ipc, read-content, read-runtime, session-temp, write-cache, write-config and write-save. No network tag exists.

## Review sequence

- Parse rejects size, encoding, malformed field positions, numbers and list syntax. validate additionally checks identity, version, architecture, digest shape, path, time and relationships. Required fields in the wrong position produce Field(expected). Never use a partial result.
- Supply independently chosen time and a nonzero generation floor. Require from ≤ now < until and generation ≥ floor. Use an external directed edge ceiling of at most 4096 unique entries. Every dependency must exist and every edge must be listed. Repeatedly resolve nodes with all dependencies resolved. No progress implies a cycle. The resulting finite DAG must have probe as its only source, excluding disconnected components. No capabilities propagate across edges.
- Reviewed exposes immutable components and original bytes. A separate snapshot comparison rejects absence, stale snapshot or payload, more than 256 revoked IDs, revoked or inactive key, different release or generation and any byte change. Recheck time at comparison. A newer release needs its own snapshot. No state persists across calls.
- A malicious caller could fabricate all context inputs. Neither equality nor a well-formed digest authenticates anything. No function can produce a launch authorization. Required future stages are independent anchor verification, signature and status verification, immutable image verification and OS enforcement. See [trust boundaries](SECURITY_CORE_DESIGN.md).
