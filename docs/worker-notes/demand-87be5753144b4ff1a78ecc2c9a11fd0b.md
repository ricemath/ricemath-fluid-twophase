Implement the optional cgo package over the existing C ABI, with typed errors and both precisions.
Write fixture agreement, concurrent-call tests, and four benchmarks before wrappers.
Update Go documentation with measured results, then run the declared gate.
Confirmed the header exposes 31 flow functions per precision, plus the phase constructor; wrappers will cover the actual header.
Wrote tests first, then both-precision wrappers for every header flow function and constructor; typed errors copy per-call details.
Agreement passes with equal bits on 2766/2934 f64 rows and 2869/2920 f32 rows. Corrected concurrency test to use valid phases because C validates phase structs before core inputs.
Focused race tests and all four one-iteration benchmarks pass; lint reports zero issues. Full gate is running.
Documented cgo setup, coverage, and measured 100ms benchmark run; pure Go remains default. No Rust property-test ports were requested or omitted from the defined cgo scope.
First gate reached Go staticcheck after Rust and C checks passed; staticcheck could not write its default cache. Rerun with XDG_CACHE_HOME under /tmp.
Full Go race suite, staticcheck, golangci-lint, and four gate benchmarks passed with writable caches; five cgo-disabled cross builds are running.
Finished: tools/gate.sh exited 0 with final line GATE GREEN, including race tests, benchmarks, and all five cross builds. Equal-bit counts: f64 2766/2934; f32 2869/2920. Package code and tests total 800 lines; launcher owns commits.
