# Worker notes: TWOPH-SVERIF-FIX-1 (go/cgo missing functions)
Plan: add the 16 missing functions (f64 + f32) to go/cgo/fluidtwophasecgo.go, matching the C ABI in capi.
Add replay tests over tests/fixtures in go/cgo test file, plus NaN-quality ErrInvalidInput checks.
Remove #[ignore] from cgo_exposes_every_function in tests/sverif.rs; run cargo test and tools/gate.sh.
- wrappers for 16 functions added and vetted; doc.go coverage updated; next: data replay test
- 2026-12-07T05:52:44Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-dd3af882972345ddadf8a3b23e793d5c.md, go/cgo/data_replay_test.go, go/cgo/doc.go, go/cgo/fluidtwophasecgo.go, tests/sverif.rs.
- 2026-12-07T05:53:45Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-dd3af882972345ddadf8a3b23e793d5c.md, go/cgo/data_replay_test.go, go/cgo/doc.go, go/cgo/fluidtwophasecgo.go, tests/sverif.rs.
- 2026-12-07T05:54:45Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-dd3af882972345ddadf8a3b23e793d5c.md, go/cgo/data_replay_test.go, go/cgo/doc.go, go/cgo/fluidtwophasecgo.go, tests/sverif.rs.
- 2026-12-07T05:55:46Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-dd3af882972345ddadf8a3b23e793d5c.md, go/cgo/data_replay_test.go, go/cgo/doc.go, go/cgo/fluidtwophasecgo.go, tests/sverif.rs.
- 2026-12-07T05:56:46Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-dd3af882972345ddadf8a3b23e793d5c.md, go/cgo/data_replay_test.go, go/cgo/doc.go, go/cgo/fluidtwophasecgo.go, tests/sverif.rs.
- tools/gate.sh: GATE GREEN. Done: 16 cgo functions, data replay + NaN tests, sverif test un-ignored.
