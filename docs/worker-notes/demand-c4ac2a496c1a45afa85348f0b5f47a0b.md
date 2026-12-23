Plan: add _u and _propagate for the 14 functions of critical_fittings, flow, friedel using src/uncertain.rs eval (pattern of boiling_condensation.rs).
Exact analytic gradients; Leung ratio uses the implicit derivative. Then tests/uncertain.rs replays tests/data/uncertain_reference.tsv (made by tools/oracle/uncertain_reference.py).
Then Go pendingGo list, csharp exclusion, scope/page docs.
- 2026-12-23T19:43:12Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-c4ac2a496c1a45afa85348f0b5f47a0b.md, src/uncertain.rs.
- 2026-12-23T19:44:13Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-c4ac2a496c1a45afa85348f0b5f47a0b.md, src/uncertain.rs.
Wrote _u/_propagate for 14 functions via generator (src/critical_fittings.rs, flow.rs, friedel.rs; MeasuredPhases in uncertain.rs). Clippy clean. Next: oracle rows, tests/uncertain.rs, docs, Go/csharp/checks.
Tests tests/uncertain.rs pass (replay, MC, bits). Next: Go pendingGo, csharp, check scripts, pages, then gate.
- 2026-12-23T19:50:15Z launcher: no commit for 60 s; 574 s elapsed. Files changed so far: CHANGELOG.md, docs/pages/functions.md, docs/worker-notes/demand-c4ac2a496c1a45afa85348f0b5f47a0b.md, go/void_slip_test.go, src/critical_fittings.rs, src/flow.rs, src/friedel.rs, src/uncertain.rs, tests/data/uncertain_reference.tsv, tests/sverif.rs, tests/uncertain.rs, tests/uncertain_boiling.rs.
