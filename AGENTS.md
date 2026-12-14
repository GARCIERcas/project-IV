# Project IV development

The owner authorized ordinary development, verified official tools, testing and synthetic format and systems research in the cloud. Work on phase-1-security-core. Source publication to that branch is approved. No merge to main before review.

- Use independent implementations, public specs and owned fixtures. Follow CLEAN_ROOM_POLICY.md. No LARP or VODKA material, protected data, bypasses, fabricated checks or compatibility claims.
- Verify tool origins, keep dependencies minimal, use frozen builds. Never publish binaries or private evidence. Keep distribution review separate from independent experiments.
- Run sh tools/check-cloud.sh on Linux with the verified Rust toolchain on PATH. Keep tests requiring Windows or specific hardware in the corresponding queues. Record failures separately from skips.
- Prefer safe Rust, explicit errors and bounded inputs. Preserve OS protections. Do not enable loading or execution based on structural validation.
- Keep changes small, test them, commit them and report evidence concisely.
