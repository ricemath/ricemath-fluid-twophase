KEY_TAIL: SVERIF-FIX-R2-1-API-AND-SPEC-CHECKS
TITLE: Fluidtwophase SVERIF fix R2-1: check the API list, the spec fields and the compile-fail rule
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (SKIPPED statements D1.3, D1.8, D1.10 of docs/sverif/report.md). No ignored test to turn on. Map the upstream function list from the specs and the citations (not from fluids source), list the 14 fields of each spec file, and add a compile-fail check for D1.10. Record each result in docs/sverif/report.md as yes, no with a finding, or SKIPPED with the reason. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 14 files in spec/, when the new check in tests/sverif.rs runs, then it lists each of the 14 fields of D1.8 for each file and passes.
2. Given the D1.10 rule, when `cargo test --offline --test sverif` runs, then the compile-fail check passes.
3. Given docs/sverif/report.md, when it is read, then D1.3, D1.8 and D1.10 are not SKIPPED without a reason.

KEY_TAIL: SVERIF-FIX-R2-2-FRESH-POINTS-20-PER-FUNCTION
TITLE: Fluidtwophase SVERIF fix R2-2: 20 fresh points per function, route S and route X
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (SKIPPED statements D2.1 to D2.18). No ignored test to turn on. Draw 20 fresh points per function with tools/sverif/fresh_points.py under mpmath 1.4.1, add route S for D2.18, and try route X with fluids; when fluids is absent, keep SKIPPED with that reason. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif/generated/fresh_points.tsv, when it is made again, then it has 20 rows for each of the 47 functions and no row equals a fixture row.
2. Given those rows, when `cargo test --offline --test sverif` runs, then every row passes in f64 and f32 within the fixture tolerance factors.
3. Given D2.18, when the route S check runs at the fresh points, then it passes or the report names a finding.

KEY_TAIL: SVERIF-FIX-R2-3-INPUT-AND-ERROR-CHECKS
TITLE: Fluidtwophase SVERIF fix R2-3: input and error checks for every function
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (SKIPPED statements D3.1, D3.2, D3.5, D3.6, D3.7, D3.9, D3.10, D3.13, D3.14, D3.16 to D3.19). No ignored test to turn on. Extend the checks of tests/sverif.rs from one or nine functions to all 47 functions. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of the 47 functions and a bad quality x (NaN, -0.1, 1.1), when it is called in f64 and f32, then it returns `InvalidInput` that names x.
2. Given each D3 statement of the list, when `cargo test --offline --test sverif` runs, then its test passes in under 5 seconds.
3. Given docs/sverif/report.md, when it is read, then none of the listed D3 statements is SKIPPED without a reason.

KEY_TAIL: SVERIF-FIX-R2-4-PROPERTY-CHECKS
TITLE: Fluidtwophase SVERIF fix R2-4: the remaining property checks
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (SKIPPED statements D4.1 to D4.3, D4.5, D4.6, D4.8, D4.9, D4.11 to D4.17). No ignored test to turn on. Add the property checks to `properties` or new tests in tests/sverif.rs. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the listed D4 statements, when `cargo test --offline --test sverif` runs, then each one has a test that passes.
2. Given D4.14, when the phi_g relation is checked at 79 points, then it holds within the stated bound.
3. Given docs/sverif/report.md, when it is read, then none of the listed D4 statements is SKIPPED without a reason.

KEY_TAIL: SVERIF-FIX-R2-5-BINDING-CHECKS
TITLE: Fluidtwophase SVERIF fix R2-5: checks of the C, wasm, Go and Python bindings
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (SKIPPED statements D5.2 to D5.7, D5.9, D5.10, D5.12, D5.13). No ignored test to turn on. List the wasm `Functions` keys and the Python `_functions.TABLE` against the spec names, check the C header items, and add one `errors.Is` call for each Go error. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given wasm/js/fluid-twophase.d.ts and python/, when the new name check in tests/sverif.rs runs, then each lists all 47 functions.
2. Given go/errors.go, when the check runs, then `ErrInvalidInput` and `ErrNoValue` are matched through `InvalidInputError` and `NoValueError`.
3. Given docs/sverif/report.md, when it is read, then none of the listed D5 statements is SKIPPED without a reason.

KEY_TAIL: SVERIF-FIX-R2-6-DOCS-AND-RELEASE-CHECKS
TITLE: Fluidtwophase SVERIF fix R2-6: documentation and release checks
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (SKIPPED statements D6.1 to D6.6, D7.1 to D7.3, D7.5 to D7.7, D7.10). No ignored test to turn on. Check units and the f32 rule in the function documents, and the release statements of D7. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 52 public functions, when the documentation check runs, then each states its units and the f32 rule of D6.1.
2. Given the listed D6 and D7 statements, when `cargo test --offline --test sverif` runs, then each check passes in under 5 seconds.
3. Given docs/sverif/report.md, when it is read, then none of the listed D6 and D7 statements is SKIPPED without a reason.
