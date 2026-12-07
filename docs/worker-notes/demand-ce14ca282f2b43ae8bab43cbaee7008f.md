# demand-ce14ca28 notes
Task R3-5: D3.6 sign table, D3.13/D3.16 oracle points in tests/sverif.rs + fresh_points.py/tsv; update report.
Plan: read AGENTS.md, report F4, sverif.rs fresh_points usage; add points via generator; add tests; run gate.
- tried: read range notes
- generator edge_points added, 48 rows, committed
- added sign table test + edge replays in tests/sverif.rs; running tests
- 61 sverif tests pass; updating report
- report updated; running gate
- clippy match_same_arms fixed; rerun gate
- 2026-12-07T11:54:03Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-ce14ca282f2b43ae8bab43cbaee7008f.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T11:55:04Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-ce14ca282f2b43ae8bab43cbaee7008f.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T11:56:04Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-ce14ca282f2b43ae8bab43cbaee7008f.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T11:57:05Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-ce14ca282f2b43ae8bab43cbaee7008f.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T11:58:05Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-ce14ca282f2b43ae8bab43cbaee7008f.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- done: gate GREEN, sverif 61 passed, regenerated tsv identical after ruff fix. Last line.
