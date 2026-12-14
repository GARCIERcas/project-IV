# Dependency admission and supply chain

Phase 0 inventory is one local unpublished package iv-core 0.0.0. Zero external packages, native libraries, build scripts, procedural macro packages, SDKs or vendored binaries. Implicit Rust standard library, compiler, Cargo, linker and target SDK belong to the future build environment. Versions, hashes and advisories are UNVERIFIED. No installation authorized.

## Required ledger row for each direct, transitive, build and runtime input

Record package and maintainer identity, exact version and source revision, official source URL, artifact SHA-256 and signature verification, license expression and redistribution review, narrowly stated purpose and rejected alternatives, dated vulnerability sources and findings, native code and ABI, enabled features and target, build-time execution including macros and subprocesses, runtime permissions and network needs, dependent edges, reviewer and expiry. Unknown fields block admission. A lack of advisory data is not a clean result.

1. Prefer already reviewed standard facilities. Require explicit permission before acquiring anything. Reject unofficial binary mirrors, floating versions, implicit downloads, unreviewed features and unlocked dependency graphs. Pin direct versions exactly and commit complete lock resolution for all targets.
2. Review sources and expanded graph before building. Treat build.rs, proc macros, compiler plugins, generated bindings, native tools and link search directives as executable supply chain inputs. Deny by default. Where justified require independent review, isolated offline build, explicit read and write sets and a recorded output digest. No credentials in the build environment.
3. Check maintainer changes, known advisories, licenses, checksums and signed provenance on each change and again at release. Quarantine mismatches. Rebuild dependents and re-run security tests after any approved update. No application updater.
4. Produce a versioned SPDX SBOM from the locked graph plus native, generated and shipped files. Include relationships, supplier, license, checksums and build-only scope. Reconcile against actual package contents and loader observations. Resolve unknown files before signing. Keep the SBOM, build attestation and signed runtime manifest distinct and bind them to one release ID.

## Reproduction boundary

Follow BUILD.md. Seek bit-identical unsigned outputs on independently provisioned builders. Compare file lists, raw hashes, embedded paths, PDB IDs, PE timestamps and generated data. Document irreducible differences. Archive signed hashes separately. Vendor binaries, Windows components, signing timestamps, firmware and driver compilation cannot be claimed independently reproducible from this source. Record verified identities or exclude them.

## Phase 1 delta

iv-security 0.0.0 is a second local unpublished Rust package with no dependency edges. No Cargo build scripts, registry dependencies or FFI. The isolated Windows lab sources reference Windows SDK declarations and would require approved MSVC, SDK, Kernel32, Advapi32 and Userenv platform inputs. They are outside Cargo and have no build hooks. No such tools or binaries were acquired. BUILD.md records candidate versions only. Licenses, hashes, advisory checks and approval remain outstanding. Python standard-library checks are developer-side inventory tools only.
