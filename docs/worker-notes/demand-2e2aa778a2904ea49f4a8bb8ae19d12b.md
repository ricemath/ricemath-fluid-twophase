I will update the README and package metadata from the public API, specs, and validation report.
I will keep changes within the documentation, metadata, and documentation example tests authorized by this task.
I will verify every Rust example with a public API test and run the declared project gate.
Read the root exports, all specs, provenance, and validation report; found 31 free functions and no language bindings. Next: add failing documentation checks before rewriting the README.
- 2026-12-01T15:27:57Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-2e2aa778a2904ea49f4a8bb8ae19d12b.md, tests/doc_examples.rs.
The README block parity test failed against the original README as intended. Wrote the replacement README, shorter package description, and discovery metadata; next run focused tests and lint.
Focused documentation tests pass. The first gate stopped at rustfmt's import layout; aligned the README and test bodies with its layout while retaining ten example lines. Next: metadata bounds and full gate.
Metadata bounds passed the local TOML check. Added Rust assertions for metadata limits; Cargo does not supply keyword/category environment variables, so the test now reads those declarations from the manifest. Rerunning focused tests and the gate.
The gate caught clippy's assert_is_empty lint in the new metadata test; replaced the assertion as suggested without suppressions. All requested content is written; rerunning the gate for final validation.
Completed: README indexes all 31 root functions with SI units, metadata fits its limits, and all four documentation tests pass. The full gate ended GATE GREEN, including no_std host tests and the microcontroller build; planned guide pages remain for their assigned later rows.
