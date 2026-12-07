# demand-ce14ca28 notes
Task R3-5: D3.6 sign table, D3.13/D3.16 oracle points in tests/sverif.rs + fresh_points.py/tsv; update report.
Plan: read AGENTS.md, report F4, sverif.rs fresh_points usage; add points via generator; add tests; run gate.
- tried: read range notes
- generator edge_points added, 48 rows, committed
- added sign table test + edge replays in tests/sverif.rs; running tests
- 61 sverif tests pass; updating report
- report updated; running gate
- clippy match_same_arms fixed; rerun gate
