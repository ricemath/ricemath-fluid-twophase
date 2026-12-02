I will implement the acceleration pressure change functions in the assigned separated-flow module.
I will inspect existing checks, Float operations, fixture conventions, and spec format first.
I will add tests and oracle-generated data only in the assigned paths.
I will run focused tests and the project gate, then record results.
Inspected module, fixture helper, and spec format; CodeGraph index is empty.
Added both acceleration functions, property tests, spec, and oracle script/data paths.
Focused Rust test first exposed test tolerance mismatch; changed identity check to relative scale.
Focused test and spec checker pass. Ruff is not installed; running project gate next.
- 2026-12-02T03:03:50Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/worker-notes/demand-1eef054f2ac040ffbad060888d7fa86f.md, spec/acceleration.yaml, src/separated.rs, tests/acceleration.rs, tests/data/acceleration.tsv, tests/data/acceleration_f32.tsv, tools/oracle/gen_acceleration.py.
