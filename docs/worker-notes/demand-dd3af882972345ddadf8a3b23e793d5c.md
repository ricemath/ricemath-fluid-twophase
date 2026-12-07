# Worker notes: TWOPH-SVERIF-FIX-1 (go/cgo missing functions)
Plan: add the 16 missing functions (f64 + f32) to go/cgo/fluidtwophasecgo.go, matching the C ABI in capi.
Add replay tests over tests/fixtures in go/cgo test file, plus NaN-quality ErrInvalidInput checks.
Remove #[ignore] from cgo_exposes_every_function in tests/sverif.rs; run cargo test and tools/gate.sh.
- wrappers for 16 functions added and vetted; doc.go coverage updated; next: data replay test
