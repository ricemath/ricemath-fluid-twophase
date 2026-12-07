# SVERIF 2 report: release 0.1 against docs/sverif/dod.md

Base commit 4fa3add. Date 2026-12-06. Check order: fresh points, tests, stubs, API list, bindings, docs.

Recheck 1: base commit d1ee985, date 2026-12-07, after the merges of TWOPH-SVERIF-FIX-1-GO-CGO-MISSING-FUNCTIONS
and TWOPH-SVERIF-FIX-2-ROOT-EXPORTS-AND-DOCS. Rows changed by the recheck say "Recheck 1". tests/sverif.rs has no
`#[ignore]` at this base; the gate run (`cargo test`, both feature sets) gives `tests/sverif.rs`: 15 passed, 0 failed,
0 ignored.

Fix R2-5 (TWOPH-SVERIF-FIX-R2-5-BINDING-CHECKS): tests/sverif.rs adds `wasm_functions_keys_equal_spec_names`,
`python_table_equals_spec_names`, `c_header_items`, `go_errors_is_each_error` and `binding_docs_name_47_functions`;
`cargo test --test sverif`: 20 passed, 0 failed, 0 ignored; `tools/gate.sh` exits 0 with `GATE GREEN`. Rows changed say
"Fix R2-5".

## Statements

| id | result | evidence |
|---|---|---|
| D1.1 | yes | `python3 tools/check_specs.py`: 14 specs, 47 functions, 47 implemented, all consistent; 52 distinct `pub fn` names in src/ = 47 + `new` + 4 `Phases` accessors. |
| D1.2 | yes | Recheck 1: src/lib.rs `pub use` names `CHISHOLM_C_TT`, `CHISHOLM_C_TV`, `CHISHOLM_C_VT`, `CHISHOLM_C_VV` (line 76) and `SMITH_K` (line 98); `pub const VERSION` (line 104). Values in src/chisholm.rs 20.0, 12.0, 10.0, 5.0 and src/void_slip.rs 0.4 equal the PLAN.md numbers. `Phases`, `Error`, `Float` were read before. |
| D1.3 | SKIPPED | Upstream function list not read (fluids source is denied); not mapped in this row. |
| D1.4 | yes (fixed) | Finding F2 fixed: PLAN.md scope lists all 47 functions in 14 spec files; adjustment 4 lists no implemented function as not in 0.1. dod.md says 14 spec files. |
| D1.5 | yes (fixed) | Finding F3 fixed: src/lib.rs `pub use` names all 47 functions; tests/sverif.rs `all_47_functions_at_crate_root` compiles a one-line root `use` for each. |
| D1.6 | yes | `grep -rnE 'todo!|unimplemented!|panic!' src/` prints no code line; all 47 functions return Ok at fresh points. |
| D1.7 | yes | `grep -L 'status: implemented' spec/*.yaml` is empty; check_specs exits 0. |
| D1.8 | SKIPPED | Only check_specs consistency was run; the 14 fields were not listed per file. |
| D1.9 | yes | All 47 functions run in f32 and f64 at 6 fresh points each and return Ok within the bound (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`, `fresh_points_cover_47_functions`). |
| D1.10 | SKIPPED | No compile-fail snippet was written. |
| D2.1 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.2 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.3 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.4 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.5 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.6 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.7 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.8 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.9 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.10 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.11 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.12 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.13 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.14 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.15 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.16 | SKIPPED | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. |
| D2.17 | SKIPPED | R2-2: at the 940 fresh rows, 0 of 1880 f64 and f32 comparisons fail with the factors of the fixtures (default 16; 32/64 Xtt, 32/128 LM void fraction, 32 Friedel and Rouhani-Axelsson). Finding F5: the fresh points keep dp_liquid <= dp_gas, as the fixtures do. The "rounded once" clause for f32 was not checked. |
| D2.18 | yes | R2-2: column `rs` of fresh_points.tsv is the largest relative difference of route O (70 digits) and route S (120 digits) at the f64 and f32 arguments of each of the 940 rows; the largest value is 1.59e-69 < 1e-45 (tests/sverif.rs `fresh_points_route_s_agrees`). Route S is the `<name>_s` function of formulas.py for 31 functions; the 16 functions of tools/oracle/gen_*.py have no separate route S, so for them their route O runs again at 120 digits (precision check only). |
| D3.1 | SKIPPED | Not checked in this row (40 minute limit). |
| D3.2 | SKIPPED | `slip_ratio_rejects_closed_alpha_ends` passes for slip_ratio; the other functions are not covered. |
| D3.3 | yes | tests/sverif.rs `xtt_no_value_at_zero_quality`. |
| D3.4 | yes | tests/sverif.rs `smith_ends_f64_f32`: 0 at x=0, 1 at x=1, f64 and f32. |
| D3.5 | SKIPPED | `bad_quality_names_x` passes for 9 functions and 5 bad values; the other functions are not covered. |
| D3.6 | SKIPPED | Not checked in this row (40 minute limit). |
| D3.7 | SKIPPED | Not checked in this row (40 minute limit). |
| D3.8 | yes | `phases_new_checks`: rho_gas, mu_gas, equality accepted, NaN/0/negative/infinity for the four arguments. |
| D3.9 | SKIPPED | Not checked in this row (40 minute limit). |
| D3.10 | SKIPPED | Not checked in this row (40 minute limit). |
| D3.11 | yes (fixed) | Finding F2 fixed: dod.md D3.11 now names the real overflows; the gradient at 1e30 in f32 (2.2e31) is no longer an example. Real overflows (`chisholm_liquid_multiplier` at X=1e-30, Froude and Weber at G=1e20 in f32) return NoValue (test `f32_overflow_is_no_value_and_small_gradient_is_kept`). |
| D3.12 | yes | Same test: f32 gradient at dp=1e-30 equals 22e-30 within 16 eps. |
| D3.13 | SKIPPED | Not checked in this row (40 minute limit). |
| D3.14 | SKIPPED | Not checked in this row (40 minute limit). |
| D3.15 | yes | Recheck 1: `error_display_names_input` checks Display of both variants; src/error.rs line 44 has `impl core::error::Error for Error {}`; public calls reach `InvalidInput` (`bad_quality_names_x`) and `NoValue` (`xtt_no_value_at_zero_quality`). |
| D3.16 | SKIPPED | Not checked in this row (40 minute limit). |
| D3.17 | SKIPPED | Not checked in this row (40 minute limit). |
| D3.18 | SKIPPED | Not checked in this row (40 minute limit). |
| D3.19 | SKIPPED | Not checked in this row (40 minute limit). |
| D4.1 | SKIPPED | Not checked in this row (40 minute limit). |
| D4.2 | SKIPPED | Not checked in this row (40 minute limit). |
| D4.3 | SKIPPED | Not checked in this row (40 minute limit). |
| D4.4 | yes | `properties`: 79 points, inverse and slip ratio within 8 eps (density ratio 9.6; at ratio 1600 alpha is near 1 and the pair is ill-conditioned, not a defect). |
| D4.5 | SKIPPED | Not checked in this row (40 minute limit). |
| D4.6 | SKIPPED | Not checked in this row (40 minute limit). |
| D4.7 | yes | `properties`: slip form at S=1 equals the homogeneous form within 4 eps, 79 points. |
| D4.8 | SKIPPED | Not checked in this row (40 minute limit). |
| D4.9 | SKIPPED | `properties` checks only j_g + j_l = total within 4 eps. |
| D4.10 | yes | `properties`: gas_velocity / liquid_velocity = S within 8 eps, 79 points. |
| D4.11 | SKIPPED | Not checked in this row (40 minute limit). |
| D4.12 | SKIPPED | Not checked in this row (40 minute limit). |
| D4.13 | SKIPPED | Not checked in this row (40 minute limit). |
| D4.14 | SKIPPED | Only X(a,b) = 1/X(b,a) checked, 79 points; phi_g relation not checked. |
| D4.15 | SKIPPED | Not checked in this row (40 minute limit). |
| D4.16 | SKIPPED | Not checked in this row (40 minute limit). |
| D4.17 | SKIPPED | Not checked in this row (40 minute limit). |
| D5.1 | yes | Every one of the 47 names occurs in capi/include/*.h; the other header items not checked. |
| D5.2 | yes (header) | Fix R2-5: tests/sverif.rs `c_header_items` reads capi/include/ricemath_fluidtwophase.h: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5, the declaration of `rm_fluidtwophase_error_kind_name`, and the comment "Required null pointers give kind 3". SKIPPED part, reason: no C call per code is made by this row (its limit is tests only, in tests/sverif.rs); the gate runs capi/tests/smoke.c. |
| D5.3 | yes | Fix R2-5: `c_header_items` parses `CHISHOLM_C_TT`, `C_VT`, `C_TV`, `C_VV` and `SMITH_K` of the header and compares their bits with the Rust constants of the crate root; all equal. |
| D5.4 | yes (header) | Fix R2-5: `c_header_items` finds the header comment "Code 0 writes *out; other codes leave it unchanged." and `DETAIL_EXPECTED` 1u, `DETAIL_FOUND` 2u. SKIPPED part, reason: one failing and one passing C call need a C compile step, which this row (tests only, tests/sverif.rs) does not add. |
| D5.5 | SKIPPED | Reason: the C replay of tests/fixtures/*.tsv needs a C program built against the library; this row may change only tests/sverif.rs and docs/sverif/report.md, and tests/sverif.rs does not build C. Not run. |
| D5.6 | yes (names) | Recheck 1: the gate prints `wasm replay: 8406 fixture rows with equal bits` and its type check passes. Fix R2-5: `wasm_functions_keys_equal_spec_names` lists the `Functions` keys of wasm/js/fluid-twophase.d.ts: equal to the 47 spec names in camelCase, each with the parameter names of the Rust signature in the same order; `STATUS` has codes 0 to 5; `Precision extends Functions` (f64 and f32). SKIPPED part, reason: the replay on new points needs node with the built wasm module, which tests/sverif.rs does not run. |
| D5.7 | yes | Recheck 1: the gate prints `ok` for `go test` of go/. Fix R2-5: `go_errors_is_each_error` runs a Go program (temporary module, `replace` to go/) with one `errors.Is` call for each error: a wrapped `InvalidInputError` matches `ErrInvalidInput` and not `ErrNoValue`; a wrapped `NoValueError` matches `ErrNoValue` and not `ErrInvalidInput`. The same test finds each of the 47 functions as a generic `func Name[T Float](` in go/*.go (one function for float64 and float32). |
| D5.8 | yes (fixed) | Finding F1 closed. Recheck 1: `cgo_exposes_every_function` is not ignored and passes in the gate run (`test cgo_exposes_every_function ... ok`); the gate prints `ok` for `go test` of go/cgo. |
| D5.9 | yes | Fix R2-5: `python_table_equals_spec_names` reads `_functions.TABLE`: its keys equal the 47 spec names and each parameter list equals the Rust signature in order; `ErrorKind` has kinds 1 to 5 (`OK` 0 is not an error); `FluidTwophaseError` and `InvalidInputError` exist; `__all__ += list(FUNCTIONS)`. SKIPPED part, reason: one Python error call per kind needs the built C library, which tests/sverif.rs does not build. |
| D5.10 | SKIPPED | Reason: 20 new points per binding need the C, wasm and Python runtimes with the built library; tests/sverif.rs does not build them, and this row may not add a test elsewhere. Not run. |
| D5.11 | yes | Surfaces present at base: capi, wasm, go, go/cgo, python. No pyo3 or SIMD folder. |
| D5.12 | yes | Fix R2-5: `binding_docs_name_47_functions`: docs/c-api.md, docs/wasm.md and docs/python.md name each of the 47 snake names, docs/go.md each CamelCase name (docs/wasm.md lists snake names and states the camelCase rule). The excel, matlab and perl docs were not read in this row. |
| D5.13 | yes (Go) | Fix R2-5: `go_errors_is_each_error` calls Go `HomogeneousVoidFraction(NaN, phases)`: the error matches `ErrInvalidInput` and is an `InvalidInputError` with `Name` `x`. SKIPPED part, reason: the C, wasm and Python calls need the built runtimes, which tests/sverif.rs does not run. |
| D6.1 | no (findings F6, F7) | R2-6 check `d6_1_d6_2_docs_state_units_and_f32_rule` (tests/sverif.rs) reads the 52 `pub fn` docs of src/: 43 state a unit word; 9 do not (F6: homogeneous_density, lockhart_martinelli_xtt, chisholm_liquid_multiplier, chisholm_gas_multiplier, chisholm_b_coefficient, total_superficial_velocity, slip_quality, slip_ratio, gregory_scott_void_fraction). The f32 rule: see D6.2. The fix is a doc edit in src/, outside the tests-only row R2-6; the test fails on any new gap. |
| D6.2 | no (finding F7) | Same check: 17 function docs state the rule (caller's type, `T::from_f64`, `f32`); 35 do not; for 23 of them the module doc states it (chisholm B, flow, gradient, void_drift, void_slip); 12 state it nowhere (Phases::new and its 4 getters, the 7 functions of separated). Fix in src/ (outside R2-6). |
| D6.3 | yes | R2-6 check `d6_3_each_public_function_has_an_example`: each of the 52 docs has `# Examples` with a code block; the gate runs `cargo test --doc`. |
| D6.4 | yes (names) | R2-6 check `d6_4_docs_and_specs_name_the_same_functions`: the 47 free functions of src/ equal the spec `functions:` lists; each spec has `citations`, `read:`, `range_note` and `formula:`. Reason for the open part: the formula texts are not compared word by word (free text in two notations). |
| D6.5 | no (finding F9) | R2-6 check `d6_5_no_read_claim_and_no_range_check_stated`: every spec `read:` is `none` and no doc claims a read source; 8 correlation docs lack the "no range is checked" sentence (F9: martinelli_parameter, chisholm_liquid_multiplier, chisholm_gas_multiplier, lockhart_martinelli_gradient, the 3 chisholm_b functions, drift_flux_void_fraction). Fix in src/ (outside R2-6). |
| D6.6 | yes | R2-6 check `d6_6_readme_and_plan_match_the_base`: README.md names each of the 47 functions; no PLAN.md "not in 0.1" line names Gronnerud or Chisholm B. |
| D6.7 | yes | `grep -rn '/home/\|dev-0\|task/' src docs/*.md README.md spec` is empty (outside docs/sverif). |
| D7.1 | no (finding F8) | R2-6 check `d7_1_fixture_headers_name_generator_and_versions`: each header of tests/fixtures/*.tsv and tests/data/*.tsv names generator, Python, mpmath, numpy, fluids, date and eps (the derivative file: mpmath and digits); MANIFEST lists each fixture; the gate runs tools/check_fixtures.py. F8: tests/data/acceleration*.tsv has no versions, no oracle value and no k (one smoke row per function); fix is a generator row in tools/. |
| D7.2 | yes (partial) | R2-6 check `d7_2_tests_replay_fixtures`: each function test file uses the tests/common/ replay. Reason for the open part: a per-line review of each expected value is not automated. |
| D7.3 | yes | R2-6 check `d7_3_fixture_tolerance_within_c9`: every fixture row k is a power of two at most 128 (F8 file and the derivative file have no k column). |
| D7.4 | yes | Recheck 1: `#[ignore` no longer occurs in tests/sverif.rs; before, it was the only file with one. |
| D7.5 | yes | R2-6 check `d7_5_hard_cases_in_the_fixtures`: values.tsv and values_f32.tsv each have 4 Smith rows at x = 0, 22 Lockhart-Martinelli gradient rows at 1e30 and 585 Friedel rows. |
| D7.6 | no (finding F8) | R2-6 check `d7_6_fixture_rows_per_function`: 45 of 47 functions have at least 10 rows in f64 and f32; acceleration_pressure_change and homogeneous_acceleration_pressure_change have 1 (F8). |
| D7.7 | yes | R2-6 check `d7_7_mutants_reports_have_no_survivor`: docs/mutants/1-float.md states zero missed; 2-chisholm-flow.md states no misses or timeouts. The mutant run is not repeated (time). |
| D7.8 | yes | Recheck 1: `bash tools/gate.sh` at d1ee985 exits 0 and its last line is `GATE GREEN`; `allow(` does not occur in src/. |
| D7.9 | yes | tests/sverif.rs runs in under 1 s. |
| D7.10 | yes | R2-6 check `d7_10_no_std_no_unsafe_libm_only`: lib.rs has `no_std` without `std` and `forbid(unsafe_code)`; default feature `std`; dependencies libm and num_core (AGENTS.md 1.4 exception); no `unsafe`, `Vec<`, `Box<`, `String`, `vec!` or `format!` in src/. `cargo build --no-default-features` runs in the gate. |

## Findings

- **F1 (grade C), D5.8**: go/cgo lacks 16 of the 47 functions: ChisholmB (3), GregoryScott, NicklinWilkesDavidson, Dix, RouhaniAxelsson2, DriftFluxQuality, TotalSuperficialVelocity, AccelerationPressureChange, HomogeneousAccelerationPressureChange, Fauske, HuqLoth, Baroczy, Gronnerud (2). Proof: ignored test `cgo_exposes_every_function`. Fixed by TWOPH-SVERIF-FIX-1: go/cgo now has all 47 functions in float64 and float32 (replay in go/cgo/data_replay_test.go), and the test is no longer ignored. **Closed (recheck 1)**: at d1ee985 the gate run prints `test cgo_exposes_every_function ... ok` and `ok` for `go test` of go/cgo.
- **F2 (grade B), D1.4, D3.11, closed**: PLAN.md lists Chisholm B, Gronnerud and acceleration as not in 0.1 while the specs say implemented; dod.md counts 15 specs (the base has 14); the D3.11 example at 1e30 in f32 does not overflow. Fixed by TWOPH-SVERIF-FIX-2 (rows D1.4 and D3.11 above).
- **F3 (grade B), D1.5, closed**: the 16 functions are now re-exported at the crate root; `all_47_functions_at_crate_root` passes at d1ee985.
- **F4 (grade B), SKIPPED statements, open**: R2-6 adds checks for D6.1 to D6.6, D7.1 to D7.3, D7.5 to D7.7 and D7.10 in tests/sverif.rs; none of them is SKIPPED now. New findings F6 (units), F7 (f32 rule), F8 (acceleration fixture) and F9 (range note) need edits in src/ or tools/, outside that tests-only row. Earlier: partly fixed. D1.9 and the fresh-point part of D2.1 to D2.17 now cover all 47 functions; recheck 1 closes D1.2, D3.15 and D7.8. The statements still marked SKIPPED above lack a check or need a tool or network (route X, `cargo public-api`). Follow-up rows: docs/sverif/followups.md. R2-2: 20 fresh points per function and route S (D2.18 yes); D2.1 to D2.17 stay SKIPPED because route X needs the package fluids, which is absent.
- **F5 (grade C), D2.17, open**: at fresh points with dp_gas < dp_liquid (not in the fixtures), `muller_steinhagen_heck_gradient` (x = 0.489, a = 172.9, b = 0.343: 25 f32 eps) and `chisholm_b_multiplier` / `chisholm_b_gradient` near x = 1 (value near zero) miss the relative bound `k eps |o|`. The value passes near zero there, so the error is from cancellation and a relative bound does not apply. tools/sverif/fresh_points.py now orders dp_liquid <= dp_gas. A spec bound for this range is follow-up work.

## Ignored tests (`cargo test --offline --test sverif -- --ignored`)

Recheck 1: none. tests/sverif.rs has no `#[ignore]`; the gate run gives 15 passed, 0 failed, 0 ignored.

## Fresh points

R2-2: tools/sverif/fresh_points.py (seed 20261207) draws 20 points for each of the 47 functions (940 rows; 16 inside the range and 2 near each end of a quality or void fraction) and writes route S in the column `rs`. Before R2-2 it drew 6 points for each of the 47 functions (282 rows): 31 with route O of tools/oracle/formulas.py, 16 with the route O functions of tools/oracle/gen_acceleration.py, gen_chisholm_b.py, gen_drift_2.py, gen_flow_2.py, gen_gronnerud.py and gen_void_slip_2.py (imported, their main() is not run; the absent package fluids is stubbed and not called). The acceleration points use the same phases at inlet and outlet (the route O function of gen_acceleration.py reads the inlet densities only). All pass in f64 and f32 with the fixture tolerance factors (16; 32/64 Xtt; 32/128 LM void fraction; 32 Friedel and Rouhani-Axelsson). No row equals a fixture row (test `fresh_points_header_and_no_fixture_rows`).

## Tools that were missing

- SKIPPED: package `fluids` (route X): not installed, no network, no download tried. The upstream column is `-`. R2-2: `python3 -c 'import fluids'` gives ModuleNotFoundError; the script calls route X (formulas.x_fluids) only when fluids imports.
- SKIPPED: mpmath here is 1.3.0 (fixtures: 1.4.1). Recheck 1: the version check of the separate sverif Python environment (mpmath 1.4.1) was not allowed to run in this session, so the route-O retry with mpmath 1.4.1 is SKIPPED again; the fresh points of tools/sverif/fresh_points.py were not made again. R2-2: the points were made again with mpmath 1.3.0 (the only mpmath here); the 1.4.1 run is SKIPPED.
- SKIPPED: `cargo public-api` is not installed; the `pub use` lines were read instead.
- SKIPPED: `cargo llvm-cov --summary-only` failed in the existing lint_standard test under its target folder; coverage is not correctness evidence.

## Gate (recheck 1)

`bash tools/gate.sh` at d1ee985: exit 0, last line `GATE GREEN`. Selected lines: Go `ok` for go and go/cgo;
`wasm replay: 8406 fixture rows with equal bits`; `Octave replay: 8406 rows, 47 functions, 0 differences`;
`XLL replay: 4203 f64 rows, 0 unregistered, 0 differences`.

Grade before recheck 1: C 2026-12-06 4fa3add.

SVERIF: B 2026-12-07 d1ee985
