KEY_TAIL: SVERIF-FIX-R3-1-DOC-UNITS-F32-RULE-RANGE-NOTE
TITLE: Fluidtwophase SVERIF fix R3-1: units, f32 rule and range note in the function docs, and the one_phase_dP reason
SIZE: m
DEPENDS_ON: none
TEXT: Findings F7, F8, F10 and F11 of docs/sverif/report.md (statements D6.1, D6.2, D6.5 and D1.3). No ignored test to turn on; the tests `d6_1_d6_2_docs_state_units_and_f32_rule`, `d6_5_no_read_claim_and_no_range_check_stated` and `upstream_names_map_to_crate_or_reason` pass with known-case lists. Add the unit word to the 9 docs of F7, the f32 rule to the 12 docs of F8, the sentence "no range is checked" to the 8 docs of F10, and one PLAN.md line that gives the reason why `one_phase_dP` has no crate function (the single-phase gradient is an input). Then empty the lists `F7_NO_UNITS`, `F8_NO_RULE_AT_ALL` and `F10_NO_RANGE_NOTE` in tests/sverif.rs and mark the findings closed. Change only doc comments in src/, no code line. Files it may change: src/basic.rs, src/chisholm.rs, src/flow.rs, src/gradient.rs, src/phases.rs, src/separated.rs, src/void_drift.rs, src/void_slip.rs, PLAN.md, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 52 public function docs, when `d6_1_d6_2_docs_state_units_and_f32_rule` runs with empty lists F7_NO_UNITS and F8_NO_RULE_AT_ALL, then it passes.
2. Given the 8 correlation docs of F10, when `d6_5_no_read_claim_and_no_range_check_stated` runs with an empty list F10_NO_RANGE_NOTE, then it passes.
3. Given PLAN.md, when `upstream_names_map_to_crate_or_reason` runs, then `one_phase_dP` maps to a PLAN.md reason.
4. Given the head, when src/ is compared with the base, then only doc comment lines are changed.

KEY_TAIL: SVERIF-FIX-R3-2-SLIP-OVERFLOW-NO-VALUE
TITLE: Fluidtwophase SVERIF fix R3-2: slip void fractions return NoValue when the slip ratio overflows
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 of docs/sverif/report.md (statements D3.9, D3.14). No ignored test to turn on; `d3_9_10_18_19_extreme_positive_inputs_f64_f32` passes with the 4 functions of the `F6` list as known cases. `zivi_void_fraction`, `chisholm_void_fraction`, `smith_void_fraction` and `fauske_void_fraction` at rho_gas = MIN_POSITIVE/2 or MIN_POSITIVE return `InvalidInput` named `slip`, an argument the caller does not pass. Make them return `NoValue` (or a finite Ok) and empty the `F6` list. Files it may change: src/void_slip.rs, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 4 functions and rho_gas = MIN_POSITIVE/2 and MIN_POSITIVE, when they are called in f64 and f32, then each returns NoValue or a finite Ok, never an error that names `slip`.
2. Given an empty `F6` list, when `cargo test --offline --test sverif` runs, then `d3_9_10_18_19_extreme_positive_inputs_f64_f32` passes.
3. Given the fixtures, when `cargo test --offline` runs, then every fixture row of the 4 functions still passes.

KEY_TAIL: SVERIF-FIX-R3-3-SMALL-DIFFERENCE-GRADIENT-BOUND
TITLE: Fluidtwophase SVERIF fix R3-3: a spec bound for MSH and Chisholm B when dp_gas < dp_liquid
SIZE: m
DEPENDS_ON: none
TEXT: Finding F5 of docs/sverif/report.md (statement D2.17). No ignored test to turn on; `fresh_points_f64` and `fresh_points_f32` pass because tools/sverif/fresh_points.py orders dp_liquid <= dp_gas. At dp_gas < dp_liquid, `muller_steinhagen_heck_gradient` and `chisholm_b_multiplier` / `chisholm_b_gradient` near x = 1 miss the relative bound by cancellation. Write an absolute-plus-relative bound for that range in the specs, remove the ordering of dp_liquid <= dp_gas from fresh_points.py, make the points again with mpmath 1.4.1, and check them against the new bound. Files it may change: spec/gradient.yaml, spec/chisholm_b.yaml, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given spec/gradient.yaml and spec/chisholm_b.yaml, when they are read, then each states the bound that applies when dp_gas < dp_liquid.
2. Given fresh points with dp_gas < dp_liquid, when `fresh_points_f64` and `fresh_points_f32` run, then every row passes within the spec bound.
3. Given docs/sverif/report.md, when it is read, then D2.17 is yes and F5 is closed with the evidence.

KEY_TAIL: SVERIF-FIX-R3-4-ACCELERATION-FIXTURE-ROWS
TITLE: Fluidtwophase SVERIF fix R3-4: oracle fixture rows for the two acceleration functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F9 of docs/sverif/report.md (statements D7.1, D7.6). No ignored test to turn on; `d7_1_fixture_headers_name_generator_and_versions` and `d7_6_fixture_rows_per_function` pass with `F9_FUNCTIONS` as known cases. Make tools/oracle/gen_acceleration.py write at least 10 rows per function in f64 and f32 with oracle value, k and the version header, run it, and empty `F9_FUNCTIONS`. Do not type a fixture value. Files it may change: tools/oracle/gen_acceleration.py, tests/data/acceleration.tsv, tests/data/acceleration_f32.tsv, tests/fixtures/MANIFEST, tests/acceleration.rs, tests/sverif.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generator, when it runs, then the acceleration files have a header with generator, Python, mpmath, numpy, fluids, date and eps.
2. Given the files, when `d7_6_fixture_rows_per_function` runs with an empty `F9_FUNCTIONS`, then each of the 2 functions has at least 10 rows in f64 and f32.
3. Given the new rows, when `cargo test --offline` runs, then each row passes within its k.

KEY_TAIL: SVERIF-FIX-R3-5-D3-SIGN-TABLE-AND-ORACLE-POINTS
TITLE: Fluidtwophase SVERIF fix R3-5: sign table for D3.6 and oracle points for D3.13 and D3.16
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md (open parts of D3.6, D3.13, D3.16). No ignored test to turn on. Add a range table per input from the specs and check that zero or a negative value of each positive input gives `InvalidInput` with its name (D3.6); add route O points from tools/sverif/fresh_points.py for Friedel at mu_g = mu_l (D3.13) and for the Chisholm B Gamma band edges (D3.16), and compare in f64 and f32. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each positive input of the 47 functions, when it is 0 or -1 in f64 and f32, then the call returns `InvalidInput` that names it, or the spec states why the value is allowed.
2. Given the new oracle points for D3.13 and D3.16, when `cargo test --offline --test sverif` runs, then they pass within the fixture tolerance factors.
3. Given docs/sverif/report.md, when it is read, then D3.6, D3.13 and D3.16 are yes with no open part.

KEY_TAIL: SVERIF-FIX-R3-6-BINDING-RUNTIME-CALLS
TITLE: Fluidtwophase SVERIF fix R3-6: runtime calls of the C, wasm and Python bindings
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md (SKIPPED statements D5.5, D5.10 and the open parts of D5.2, D5.4, D5.6, D5.9, D5.13). No ignored test to turn on. Add checks that call the built bindings: the C replay of tests/fixtures/*.tsv, one C call per error code with the *out rule, 20 fresh points per binding (C, wasm with node, Python), and one error call per kind in C, wasm and Python. Files it may change: tests/sverif.rs, capi/tests/sverif_replay.c, wasm/tests/sverif_points.mjs, python/tests/sverif_points.py, tools/gate.sh, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the built C library, when the C replay runs in the gate, then every fixture row has equal bits.
2. Given the 20 fresh points per function, when the C, wasm and Python checks run, then every value passes within the fixture tolerance factors.
3. Given a bad input and a NoValue input, when each binding is called, then it returns the error kind of D5.2, D5.9 and D5.13 and leaves *out unchanged in C.
4. Given docs/sverif/report.md, when it is read, then D5.5 and D5.10 are not SKIPPED.
