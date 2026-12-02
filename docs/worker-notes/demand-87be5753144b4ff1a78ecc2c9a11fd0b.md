Implement the optional cgo package over the existing C ABI, with typed errors and both precisions.
Write fixture agreement, concurrent-call tests, and four benchmarks before wrappers.
Update Go documentation with measured results, then run the declared gate.
Confirmed the header exposes 31 flow functions per precision, plus the phase constructor; wrappers will cover the actual header.
Wrote tests first, then both-precision wrappers for every header flow function and constructor; typed errors copy per-call details.
