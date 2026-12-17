# Notes: R package in r/
- Plan: generate .Call wrappers and R functions from the capi header (all f64 and f32 calls), link the static C library; testthat replays fixtures; gate step; r/README.md; check_pages.
- 2026-12-17T05:18:03Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/expansion/x39-flow-pattern-maps-taitel-duk.md, docs/worker-notes/demand-6ef8205aa2fd47f6a8a6a95b024f7bf9.md, go/docs_test.go, go/licence_test.go, go/readme_test.go, tests/core_bits.rs, tools/lint/baseline.txt.
- wrote generator, src, R, DESCRIPTION; next: tests, gate step, build.
- found earlier attempt's package (feeaf7f2); restored it, dropped my duplicate files; next: user page + man for its API, gate.
- user page, man/, README test, gate check written; next: run R step, then full gate.
- 2026-12-17T05:22:44Z launcher: no commit for 60 s; 371 s elapsed. Files changed so far: README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/expansion/x39-flow-pattern-maps-taitel-duk.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md, docs/worker-notes/demand-6ef8205aa2fd47f6a8a6a95b024f7bf9.md, go/README.md, go/docs_test.go.
- 2026-12-17T05:23:48Z launcher: no commit for 62 s; 435 s elapsed. Files changed so far: README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/expansion/x39-flow-pattern-maps-taitel-duk.md, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md, docs/worker-notes/demand-6ef8205aa2fd47f6a8a6a95b024f7bf9.md, go/README.md, go/docs_test.go.
