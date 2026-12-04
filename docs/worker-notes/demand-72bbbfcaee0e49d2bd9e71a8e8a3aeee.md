Implement the 22 Excel wrappers and bit-exact fixture replay within the named Excel files.
Write and run the replay test before adding wrappers, then run the declared project gate.
Preserve generated fixtures, the wasm wrapper, dependencies, and existing task scope.
The inherited commit already contains the wrappers and replay implementation; checking correctness and formatting before the full gate.
Confirmed replay fails when RESULTS is unset; wasm release build passes and native fixture stream generation is in progress.
Native replay exposed an anchored error regex matching Error.toString instead of Error.message; fixed the assertion. All eight Excel tests now pass; 2,384 f64 lines replay with equal bits or mapped errors.
Focused replay passes in 0.25 seconds; TypeScript, ESLint, and Prettier checks pass. Full project gate is running.
Reviewed wrapper signatures and Rust input ranges; retained all inherited wrappers. Gate has passed formatting and lint steps and is running Rust tests.
The strict TypeScript check for Excel test modules also passes. No additional source changes needed; awaiting full gate completion.
Full gate passed standard Rust tests and doc tests; no_std tests are compiling. Excel replay fix remains the only functional change.
Standard and no_std Rust test suites pass. Gate is continuing through binding and Excel checks; no failures so far.
Gate passed Rust documentation, microcontroller no_std builds, and 560 C smoke checks; Go lint checks are running.
Gate stopped at Go staticcheck because its default cache is read-only. Retrying with XDG_CACHE_HOME in writable /tmp; no project files changed for this environment fix.
Retried gate with writable cache; Rust and C checks pass again. Go analysis now runs without cache permission errors.
Go staticcheck and golangci-lint pass with zero issues using writable cache. Waiting for Go race tests and remaining language checks.
Go race tests and benchmarks pass. Gate is cross-building the supported Go targets before wasm and Excel validation.
Wasm replay passes all 8,406 fixture rows; Python binding tests pass (121). Gate is checking Perl and remaining bindings.
Perl tests and MATLAB lint checks pass. Full gate is running Octave replay before final Excel checks.
Completed: corrected replay error matching against Error.message. Full gate exits 0 with final line GATE GREEN using writable XDG cache; all eight Excel tests pass and 2,384 bound f64 lines replay. No wrappers or fixtures required changes.
