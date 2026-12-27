Plan: write tools/gen_kotlin.py, kotlin/gate.sh, TestMain.kt, README page over Java package.
gen_kotlin.py design: parse Java javadoc+signatures; write Plain/PlainF32/Uncertain .kt, ReplayDispatch.kt, README table between markers, tsv
- 2026-12-27T23:13:58Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-a41e990362fb42cd9c8d6eb1d2ad35bb.md.
gen_kotlin.py + Types.kt written; ruff clean; next: TestMain.kt, gate.sh, compile
first gate run compiled; fixing jrun, running tests
