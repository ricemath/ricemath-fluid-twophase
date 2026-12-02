Implement fixture replay through the C exports, comparing core bits, error codes, and error details.
Keep the function mapping shared between the core and C calls and verify both fixture precisions.
Demonstrate the Smith-to-Zivi mutation is detected, then restore the implementation.
Run the focused replay test and tools/gate.sh; record counts, timing, and outcomes here for the launcher commit.
- 2026-12-02T11:46:29Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-522b2f3a934c42d99951ed8ecfb89abd.md.
Read the core replay semantics and C exports; added the shared function table and both-precision replay checks, now compiling the focused tests.
Initial compilation caught a missing Friedel gravity argument in the new table; corrected it and switched to direct precision-specific to_bits comparison before lint validation.
Both files pass: 3578 rows each; f64 644 errors, f32 658 errors, 396 phase-position errors each, all 31 functions; focused runtime 0.08 seconds. Corrected Rouhani argument names in the table; addressing lint diagnostics without exemptions.
Workspace clippy now passes with no lint exemptions; the test module is explicitly cfg(test). Next: run the requested Smith mutation and restore the export in a finally block.
Smith-to-Zivi mutation detected: replay_values_f64 failed and named smith_void_fraction; export restored byte-for-byte; mutation command took 10.927 seconds.
Mutation check caught 52 differing Smith rows and printed at most 20 row diagnostics; full gate is running after restoration, with no source changes remaining.
Restored replay passes in 0.10 seconds (f64 0.071927 s; f32 0.096647 s). Gate passed fixtures, specs, rustdoc sections, formatting, clippy, lint self-tests and C lint; workspace tests are compiling.
Workspace tests and validation report comparison passed; gate is now running no_std host tests, followed by documentation and C header/smoke checks.
Complete: tools/gate.sh exited 0 with final line GATE GREEN, including workspace tests, no_std host and microcontroller builds, generated-header check, and 252 C smoke checks. Final focused replay: 3578/3578 rows, 644/658 errors, 396/396 phase errors, 31 functions each, 0.10 seconds total; Smith mutation detected and restored. Only capi/tests/replay.rs and this required notes file are retained; no fixtures, dependencies, lint baselines, or production source changes.
