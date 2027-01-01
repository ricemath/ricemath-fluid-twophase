# SVERIF 2 report: release 0.1 against docs/sverif/dod.md

Base commit 4fa3add. Date 2026-12-06. Check order: fresh points, tests, stubs, API list, bindings, docs.

Recheck 1: base commit d1ee985, date 2026-12-07, after the merges of TWOPH-SVERIF-FIX-1-GO-CGO-MISSING-FUNCTIONS
and TWOPH-SVERIF-FIX-2-ROOT-EXPORTS-AND-DOCS. Rows changed by the recheck say "Recheck 1". tests/sverif.rs has no
`#[ignore]` at this base; the gate run (`cargo test`, both feature sets) gives `tests/sverif.rs`: 15 passed, 0 failed,
0 ignored.

R2-1 (TWOPH-SVERIF-FIX-R2-1): three tests added to tests/sverif.rs for D1.3, D1.8 and D1.10 (18 tests on its own
branch); rows say "R2-1".

Recheck 2: TWOPH-SVERIF-FIX-R2-4 adds the property tests for D4.1 to D4.3, D4.5, D4.6, D4.8, D4.9, D4.11 to
D4.17; rows changed by it say "Recheck 2". `tests/sverif.rs` on that branch alone: 27 passed, 0 failed, 0 ignored.

Fix R2-5 (TWOPH-SVERIF-FIX-R2-5-BINDING-CHECKS): tests/sverif.rs adds `wasm_functions_keys_equal_spec_names`,
`python_table_equals_spec_names`, `c_header_items`, `go_errors_is_each_error` and `binding_docs_name_47_functions`;
`cargo test --test sverif` on that branch alone: 20 passed, 0 failed, 0 ignored; `tools/gate.sh` exits 0 with
`GATE GREEN`. Rows changed say "Fix R2-5".

After the merge of both fixes, `cargo test --test sverif`: 33 passed, 0 failed, 0 ignored.

After the merge of R2-1 and Fix R2-5: `cargo test --test sverif`: 24 passed, 0 failed, 0 ignored.

Recheck 2 of the fix rows (RC2, TWOPH-SVERIF-4-RECHECK-2): base commit da7627b, date 2026-12-07, after the merges of
TWOPH-SVERIF-FIX-R2-1 to R2-6. Rows changed by it say "RC2". tests/sverif.rs has no `#[ignore]`;
`cargo test --offline --test sverif`: 61 passed, 0 failed, 0 ignored. tools/sverif/fresh_points.py was run again
with mpmath 1.4.1, numpy 2.5.5 (the separate sverif Python environment); only the header line of
tests/sverif/generated/fresh_points.tsv changes (mpmath 1.3.0 to 1.4.1), the 940 data rows are byte-equal.

## Statements

| id | result | evidence |
|---|---|---|
| D1.1 | yes | `python3 tools/check_specs.py`: 14 specs, 47 functions, 47 implemented, all consistent; 52 distinct `pub fn` names in src/ = 47 + `new` + 4 `Phases` accessors. |
| D1.2 | yes | Recheck 1: src/lib.rs `pub use` names `CHISHOLM_C_TT`, `CHISHOLM_C_TV`, `CHISHOLM_C_VT`, `CHISHOLM_C_VV` (line 76) and `SMITH_K` (line 98); `pub const VERSION` (line 104). Values in src/chisholm.rs 20.0, 12.0, 10.0, 5.0 and src/void_slip.rs 0.4 equal the PLAN.md numbers. `Phases`, `Error`, `Float` were read before. |
| D1.3 | yes | R2-1: tests/sverif.rs `upstream_names_map_to_crate_or_reason` maps the 22 upstream names that PLAN.md, PROVENANCE.md and the spec `validation` texts name (the fluids source is not read): 20 map to a spec function (for example `Steiner` to `rouhani_axelsson_void_fraction`, `gas_liquid_viscosity` to `mcadams_viscosity`, `Rouhani_2` to `rouhani_axelsson_2_void_fraction`); `friction_factor` has the PLAN.md reason (adjustment 2); `one_phase_dP` has no crate function (finding F11). The rest of the `fluids` two_phase module is not known (source not read). R3-1 (TWOPH-SVERIF-FIX-R3-1): PLAN.md adjustment 2 now gives the reason for `one_phase_dP` (the single-phase gradient is an input); the test checks the PLAN.md line. F11 closed. |
| D1.4 | yes (fixed) | Finding F2 fixed: PLAN.md scope lists all 47 functions in 14 spec files; adjustment 4 lists no implemented function as not in 0.1. dod.md says 14 spec files. |
| D1.5 | yes (fixed) | Finding F3 fixed: src/lib.rs `pub use` names all 47 functions; tests/sverif.rs `all_47_functions_at_crate_root` compiles a one-line root `use` for each. |
| D1.6 | yes | `grep -rnE 'todo!|unimplemented!|panic!' src/` prints no code line; all 47 functions return Ok at fresh points. |
| D1.7 | yes | `grep -L 'status: implemented' spec/*.yaml` is empty; check_specs exits 0. |
| D1.8 | yes | R2-1: tests/sverif.rs `spec_files_have_14_fields` lists the 14 fields for each of the 14 spec files and passes. `read` is a field of each citation in all 14 files; chisholm_b, drift_2, flow_2 and gronnerud also have a top-level `read`. |
| D1.9 | yes | All 47 functions run in f32 and f64 at 6 fresh points each and return Ok within the bound (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`, `fresh_points_cover_47_functions`). |
| D1.10 | yes | R2-1: tests/sverif.rs `float_is_sealed_compile_fail` runs rustc on snippets against the built rlibs: a bound `T: Float` accepts `f32` and `f64`; `impl Float for Local` fails (E0046, and E0277 `BaseFloat` not satisfied); `impl ricemath_core::Scalar for Local` (the base of the `BaseFloat` bound) fails with E0277 `scalar::sealed::Sealed` not satisfied. |
| D2.1 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.2 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.3 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.4 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.5 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.6 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.7 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.8 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.9 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.10 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.11 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.12 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.13 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.14 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.15 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.16 | yes (route O and S; route X SKIPPED) | R2-2: 20 fresh points per function for all 47 functions (940 rows, tests/sverif/generated/fresh_points.tsv) pass in f64 and f32 within the fixture tolerance factors (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`: 0 failed rows); none equals a fixture row (`fresh_points_header_and_no_fixture_rows`); route X not run (SKIPPED: package fluids absent, upstream column `-`); points drawn with mpmath 1.3.0, not 1.4.1. RC2: the 940 rows were made again with mpmath 1.4.1 (the fixture version): the data rows are byte-equal to the mpmath 1.3.0 rows, and `fresh_points_f64`, `fresh_points_f32` and `fresh_points_route_s_agrees` pass. Route X part SKIPPED, reason: `import fluids` fails (ModuleNotFoundError) in the mpmath 1.4.1 environment too, and there is no network. Recheck 4: both replay tests pass; the fresh route X import still fails. Complete O/S regeneration fails separately (F12). |
| D2.17 | yes (stored points) | Recheck 4: `fresh_points_f64` and `fresh_points_f32` pass all 940 points with the spec cancellation scale. The latter uses oracle values at f32-rounded inputs. No release spec requires rounding a completed f64 result once. Regeneration is separately open as F12. |
| D2.18 | yes (stored O/S evidence); regeneration failed | Recheck 4: `fresh_points_route_s_agrees` passes the committed O/S difference column. A new run of `python3 -I tools/sverif/fresh_points.py` fails at the removed acceleration helper (F12); no fresh high-precision recomputation is claimed. |
| D3.1 | yes | R2-3: `d3_1_quality_ends_f64_f32`: each quality argument (x, x_in, x_out: 34 arguments) at 0 and 1 gives a finite Ok or NoValue in f64 and f32; the slip-type void fractions give 0 and 1; homogeneous density and McAdams viscosity give the single-phase values of the row (16 eps). Armand and Gregory-Scott do not reach 1 by their formulas; `slip_ratio` rejects both ends (D3.2). |
| D3.2 | yes | R2-3: `d3_2_alpha_ends_f64_f32`: slip_ratio and momentum_density reject alpha 0 and 1, gas_velocity rejects 0, liquid_velocity rejects 1, each with the name `alpha`; Ok at eps, 0.5 and 1 - eps/2, f64 and f32; also `slip_ratio_rejects_closed_alpha_ends`. |
| D3.3 | yes | tests/sverif.rs `xtt_no_value_at_zero_quality`. |
| D3.4 | yes | tests/sverif.rs `smith_ends_f64_f32`: 0 at x=0, 1 at x=1, f64 and f32. |
| D3.5 | yes | R2-3: `d3_5_bad_quality_all_functions_f64_f32`: all 34 quality arguments (x, x_in, x_out) of the 47 functions give `InvalidInput` with their own name for NaN, infinity, -infinity, -0.1 and 1.1, in f64 and f32. The other 13 functions have no quality argument; D3.6 covers their inputs. |
| D3.6 | yes (fixed) | R2-3: `d3_6_non_finite_inputs_named_f64_f32`: each scalar input of the 47 functions gives `InvalidInput` with its own name for NaN, infinity and -infinity, in f64 and f32; `phases_new_checks` covers the Phases inputs. R3-5: `d3_6_zero_and_negative_inputs_by_sign_table_f64_f32`: `sign_class` in tests/sverif.rs is a range table per input, taken from the `range_note` of each spec (classes pos, nonneg, ge1, above, free); each input of the 47 functions (the Phases slots too) set to 0 and to -1 gives `InvalidInput` with its own name where the class refuses the value, and no `InvalidInput` with its name where the spec allows it (for example x = 0, mass_flux = 0 of the velocities, sin_angle = -1, the enthalpies), in f64 and f32. |
| D3.7 | yes | R2-3: `d3_7_argument_order_f64_f32`: with all scalar arguments NaN the first is named; with the last two NaN the first of the two is named; all 47 functions, f64 and f32. |
| D3.8 | yes | `phases_new_checks`: rho_gas, mu_gas, equality accepted, NaN/0/negative/infinity for the four arguments. |
| D3.9 | yes | R2-3: `d3_9_10_18_19_extreme_positive_inputs_f64` and `_f32`: MIN_POSITIVE/2 and MIN_POSITIVE for each input that is positive in the base row (the Phases slots too) give a finite Ok, NoValue, or InvalidInput of that input or of a relation with it (for example rho_gas < rho_liquid). Finding F6 is fixed by TWOPH-SVERIF-FIX-R3-2: the `F6` list is empty and the test asserts no known case. |
| D3.10 | yes | R2-3: the same tests with f64::MAX and f32::MAX: no Ok result is infinite or NaN. |
| D3.11 | yes (fixed) | Finding F2 fixed: dod.md D3.11 now names the real overflows; the gradient at 1e30 in f32 (2.2e31) is no longer an example. Real overflows (`chisholm_liquid_multiplier` at X=1e-30, Froude and Weber at G=1e20 in f32) return NoValue (test `f32_overflow_is_no_value_and_small_gradient_is_kept`). |
| D3.12 | yes | Same test: f32 gradient at dp=1e-30 equals 22e-30 within 16 eps. |
| D3.13 | yes (fixed) | R2-3: `d3_13_friedel_equal_viscosities`: Friedel at mu_g = mu_l and at mu_l (1 - 1e-6) is finite, and the two values agree within 1e-3. R3-5: `d3_13_friedel_equal_viscosities_route_o_f64_f32`: 12 route O points (tag `d3_13` in tests/sverif/generated/fresh_points.tsv, made by `edge_points` of tools/sverif/fresh_points.py) at mu_g = mu_l and at mu_l (1 - 1e-6), x 0.05, 0.4, 0.9, G 200 and 1500, agree with the oracle within the fixture factors (32) in f64 and f32. |
| D3.14 | yes | `xtt_no_value_at_zero_quality` and `f32_overflow_is_no_value_and_small_gradient_is_kept` (D3.3, D3.11). R2-3 found one exception: finding F6, fixed by TWOPH-SVERIF-FIX-R3-2 (`f6_slip_overflow_gives_no_value_f64_f32`). |
| D3.15 | yes | Recheck 1: `error_display_names_input` checks Display of both variants; src/error.rs line 44 has `impl core::error::Error for Error {}`; public calls reach `InvalidInput` (`bad_quality_names_x`) and `NoValue` (`xtt_no_value_at_zero_quality`). |
| D3.16 | yes (fixed) | R2-3: `d3_16_chisholm_b_switches`: at Gamma 28 the value equals the value one float step below (middle band) and differs from the value one step above; at 9.5 the value equals one neighbor. R3-5: `d3_16_chisholm_b_band_edges_route_o_f64_f32`: 36 route O points (tag `d3_16`): the coefficient one f64 step below, at and one step above Gamma 9.5 and 28, and the gradient at dp_gas_only = Gamma^2 (1 - 1e-9, 1, 1 + 1e-9) with dp_liquid_only 1, at G 300, 1000 and 2500, agree with the oracle within the factor 16 in f64 and f32; in f64 the gradient is continuous from below to each edge (1e-6) and jumps above it (more than 1e-3). |
| D3.17 | yes | R2-3: `d3_17_branch_values_are_limits`: drift_velocity = 0 and c0 = 1 (drift-flux void fraction and quality), sin_angle = -1, 0, 1 (hydrostatic gradient) and slip = 1 (slip void fraction, slip quality) agree with the values 1e-9 away within 1e-6; slip_void_fraction at slip 1 equals homogeneous_void_fraction within 8 eps. |
| D3.18 | yes | R2-3: the extreme-input tests of D3.9 include 1e-300 in f64 and 1e-30 in f32 for each positive input. |
| D3.19 | yes | R2-3: the tables of D3.5 to D3.10 run without a panic in debug (`cargo test --offline --test sverif`) and in release (`cargo test --offline --release --test sverif`): 26 passed in each. |
| D4.1 | yes | Recheck 2: `void_fractions_rise_and_stay_in_unit_range`: 15 void fraction forms (slip, drift and drift_2 forms), 200 points inside (0, 1), density ratios 1600 and 9.6; no fall, all in [0, 1]. |
| D4.2 | yes | Recheck 2: `multipliers_monotone_and_friedel_at_least_one`: Chisholm liquid multiplier falls and gas multiplier rises with X on 200 points in [1e-3, 1e3] for C = 20, 12, 10, 5; Friedel >= 1 on 200 x points, G 50, 400, 2000, two density ratios. |
| D4.3 | yes (bound scaled) | Recheck 2: `homogeneous_density_matches_void_weighted`: density falls with x (so with alpha) on 200 points; equals `void_weighted_density` at the homogeneous alpha within 4 eps (1 + c), c = alpha (rho_l - rho_g) / rho the condition number in alpha. The flat 4 eps fails at ratio 1600 (10 eps at x = 0.015): the rounding of alpha is amplified, as in D4.4; not a defect. |
| D4.4 | yes | `properties`: 79 points, inverse and slip ratio within 8 eps (density ratio 9.6; at ratio 1600 alpha is near 1 and the pair is ill-conditioned, not a defect). |
| D4.5 | yes (bound scaled) | Recheck 2: `drift_flux_quality_inverts_void_fraction`: 100 x points, 7 c0 values in [1, 1.3], 5 drift velocities in [0, 0.2], G 100 and 1500, two density ratios; inverse within 16 eps (1 + c), c = 1 / (1 - alpha c0 p) the condition number of x(alpha). The flat 16 eps fails at ratio 1600 near alpha = 0.96; not a defect. |
| D4.6 | yes (scope stated) | Recheck 2: `single_phase_limits` and `smith_ends_f64_f32`: all 15 void fractions are exactly 0 at x = 0; the 8 slip forms (homogeneous, Zivi, Chisholm, Smith, Lockhart-Martinelli, Fauske, Huq-Loth, Baroczy) are 1 within 4 eps at x = 1. Armand (0.833 alpha_h) and the drift forms (C0 > 1 or v_gj > 0) are below 1 at x = 1 by their spec formula, so the statement does not apply to them. Friedel and Gronnerud multipliers are 1 at x = 0; MSH gives dp_l at x = 0 and dp_g at x = 1; Lockhart-Martinelli gradient with dp_g = 0 is dp_l exactly. |
| D4.7 | yes | `properties`: slip form at S=1 equals the homogeneous form within 4 eps, 79 points. |
| D4.8 | yes | Recheck 2: `zivi_and_smith_are_slip_forms`: S from the spec formulas (Zivi (rho_l/rho_g)^(1/3), Smith with K = `SMITH_K`), 100 points, two density ratios; both equal `slip_void_fraction` within 16 eps. |
| D4.9 | yes | Recheck 2: `superficial_velocities_and_mass_conservation`: 100 points, G 50, 400, 3000, two density ratios; j_g + j_l = total, j_g = x G / rho_g and j_l = (1 - x) G / rho_l, each within 4 eps. |
| D4.10 | yes | `properties`: gas_velocity / liquid_velocity = S within 8 eps, 79 points. |
| D4.11 | yes | Recheck 2: `superficial_velocities_and_mass_conservation`: alpha rho_g u_g = x G and (1 - alpha) rho_l u_l = (1 - x) G within 8 eps, alpha from `slip_void_fraction` with S in [1.1, 11], 100 points, 3 mass fluxes, two density ratios. |
| D4.12 | yes | Recheck 2: `void_fractions_rise_and_stay_in_unit_range`: alpha in [0, 1] and alpha + (1 - alpha) == 1 for all 15 forms at all grid points. |
| D4.13 | yes | Recheck 2: `units_invariance`: length unit by k (G / k^2, rho / k^3, D and g by k) and mass unit by m (G, rho, sigma, dp, phases by m) for k, m = 3, 0.1, 1000: Froude, Weber, X, homogeneous alpha, Xtt, Zivi, Friedel and slip quality change by less than 8 eps; friction gradient scales by 1/k^2 and by m, Lockhart-Martinelli gradient by m, within 8 eps. |
| D4.14 | yes | Recheck 2: `properties` checks X(a,b) = 1/X(b,a) within 4 eps; `gas_liquid_multiplier_relation` checks phi_g^2 = X^2 phi_l^2 within 16 eps at the same 79 points for C = 20, 12, 10, 5. |
| D4.15 | yes | Recheck 2: `hydrostatic_sign_and_ends`: alpha 0, 0.1, 0.5, 0.97, 1: exactly 0 at sin_angle = 0, rho_mix g within 4 eps at 1 (rho_mix = `void_weighted_density`), negative at -0.5 and positive at 1. |
| D4.16 | yes (scope stated) | Recheck 2: `momentum_density_at_homogeneous_alpha`: at the homogeneous alpha the momentum density equals the homogeneous density (the separated.yaml formula gives equality) within 16 eps (1 + c), c the condition number in alpha, 100 points, two density ratios; never smaller beyond that bound. At x = 0 and 1 the spec domain of alpha is open, so the call returns InvalidInput naming alpha; at x = 1e-9 and 1 - 1e-9 the two agree within 1e-6. |
| D4.17 | yes (tested targets) | Recheck 4: `determinism_bit_identical_on_repeat` passes 940 rows twice in each precision. Native and emulated aarch64 `fixture_results` streams compare byte-equal (9174 rows, both precisions); wasm replay also matches native bits. The exact commands and target limits are below; this is measured target coverage, not a proof for every platform. |
| D5.1 | yes | Every one of the 47 names occurs in capi/include/*.h; the other header items not checked. |
| D5.2 | yes (runtime) | Recheck 4: the strict C build and `target/capi/sverif_replay target/capi/fixture_results.tsv tests/sverif/generated/fresh_points.tsv` exit 0, checking codes 0 to 5 and the output/detail rules. Unreachable panic/unknown kinds are checked through the status/name helpers, not a fabricated public-call panic. |
| D5.3 | yes | Fix R2-5: `c_header_items` parses `CHISHOLM_C_TT`, `C_VT`, `C_TV`, `C_VV` and `SMITH_K` of the header and compares their bits with the Rust constants of the crate root; all equal. |
| D5.4 | yes (runtime) | Recheck 4: the same C replay exits 0 with the `*out` sentinel rule; successful calls write output and tested error calls preserve it. |
| D5.5 | yes (runtime) | Recheck 4: C replay reports 9174 fixture rows with equal native bits/status/field; the native stream is produced anew by `cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-twophase-wasm --example fixture_results`. |
| D5.6 | yes (runtime) | Recheck 4: `node wasm/tests/check-types.mjs` reports 60 current Functions members (including all 47 release functions). `node wasm/tests/replay.mjs` reports 9174 fixture rows with equal bits. `node wasm/tests/sverif_points.mjs target/wasm/ricemath_fluid_twophase_wasm.wasm tests/sverif/generated/fresh_points.tsv` passes 940 fresh points in f64/f32 within k and error kinds 1/2. |
| D5.7 | yes | Recheck 1: the gate prints `ok` for `go test` of go/. Fix R2-5: `go_errors_is_each_error` runs a Go program (temporary module, `replace` to go/) with one `errors.Is` call for each error: a wrapped `InvalidInputError` matches `ErrInvalidInput` and not `ErrNoValue`; a wrapped `NoValueError` matches `ErrNoValue` and not `ErrInvalidInput`. The same test finds each of the 47 functions as a generic `func Name[T Float](` in go/*.go (one function for float64 and float32). |
| D5.8 | yes (fixed) | Finding F1 closed. Recheck 1: `cgo_exposes_every_function` is not ignored and passes in the gate run (`test cgo_exposes_every_function ... ok`); the gate prints `ok` for `go test` of go/cgo. |
| D5.9 | yes (runtime) | Recheck 4: `python_table_equals_spec_names` passes; `PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_TWOPHASE_LIB="$PWD/target/release/libricemath_fluid_twophase_capi.so" python3 python/tests/sverif_points.py tests/sverif/generated/fresh_points.tsv` passes 940 points in f64/f32 within k and error kinds 1 to 5. |
| D5.10 | partial (fresh tolerances; fixture bits) | Recheck 4: C, wasm and Python SVERIF programs each pass 940 fresh points in f64/f32 against the stored oracle bounds. C and wasm fixture replay also prove equal native bits. Fresh-point scripts compare tolerances, not native fresh-point bits; fresh bit equality across every binding is not proved by these commands. This remaining verification gap belongs to F4 (B). |
| D5.11 | yes | Surfaces present at base: capi, wasm, go, go/cgo, python. No pyo3 or SIMD folder. |
| D5.12 | yes (independently rechecked) | Recheck 4: `d5_12_other_binding_docs_have_no_unknown_functions` extracts qualified calls and reference headings in docs/excel.md, docs/excel-xll.md, docs/matlab.md and docs/perl.md, checks names against specs and checks coverage of the 47 release names. Implemented post-release spec names and documented helper calls are distinguished from unknown names. A synthetic unknown call exercises extraction. Existing `binding_docs_name_47_functions` covers C, wasm, Go and Python. |
| D5.13 | yes (runtime) | Recheck 4: C, wasm and Python SVERIF programs pass their NaN quality error assertions (kind 1, field x), in f64/f32. `go_errors_is_each_error` passes the Go error identity/name checks. |
| D6.1 | yes | R2-6 check `d6_1_d6_2_docs_state_units_and_f32_rule` (tests/sverif.rs) reads the 52 `pub fn` docs of src/: 43 state a unit word; 9 do not (F7: homogeneous_density, lockhart_martinelli_xtt, chisholm_liquid_multiplier, chisholm_gas_multiplier, chisholm_b_coefficient, total_superficial_velocity, slip_quality, slip_ratio, gregory_scott_void_fraction). The f32 rule: see D6.2. The fix is a doc edit in src/, outside the tests-only row R2-6; the test fails on any new gap. R3-1 (TWOPH-SVERIF-FIX-R3-1): the 9 F7 docs now state their units; the list `F7_NO_UNITS` is empty and the test passes. |
| D6.2 | yes | Same check: 17 function docs state the rule (caller's type, `T::from_f64`, `f32`); 35 do not; for 23 of them the module doc states it (chisholm B, flow, gradient, void_drift, void_slip); 12 state it nowhere (Phases::new and its 4 getters, the 7 functions of separated). Fix in src/ (outside R2-6). R3-1 (TWOPH-SVERIF-FIX-R3-1): the 12 F8 docs (Phases::new, its 4 getters, the 7 functions of separated) now state the f32 rule (caller's type `T`); `F8_NO_RULE_AT_ALL` is empty and the test passes. |
| D6.3 | yes | R2-6 check `d6_3_each_public_function_has_an_example`: each of the 52 docs has `# Examples` with a code block; the gate runs `cargo test --doc`. |
| D6.4 | yes (independently rechecked) | Recheck 4: `d6_4_spec_text_in_function_docs` compares all 47 function docs with the formula, range_note and every source, locator, read and work scalar of their spec. Normalisation folds case, whitespace, Markdown backticks, quotes and subscript underscores; signs, decimal points and powers remain significant. Generated sections from `tools/sverif/sync_spec_docs.py` state the shared spec relations and the applicable function names. The test failed before the sections were added. These repeat the spec claims and do not claim any outside source was read. |
| D6.5 | yes | R2-6 check `d6_5_no_read_claim_and_no_range_check_stated`: every spec `read:` is `none` and no doc claims a read source; 8 correlation docs lack the "no range is checked" sentence (F10: martinelli_parameter, chisholm_liquid_multiplier, chisholm_gas_multiplier, lockhart_martinelli_gradient, the 3 chisholm_b functions, drift_flux_void_fraction). Fix in src/ (outside R2-6). R3-1 (TWOPH-SVERIF-FIX-R3-1): the 8 F10 docs now state "No range is checked"; `F10_NO_RANGE_NOTE` is empty and the test passes. |
| D6.6 | yes | R2-6 check `d6_6_readme_and_plan_match_the_base`: README.md names each of the 47 functions; no PLAN.md "not in 0.1" line names Gronnerud or Chisholm B. |
| D6.7 | yes | `grep -rn '/home/\|dev-0\|task/' src docs/*.md README.md spec` is empty (outside docs/sverif). |
| D7.1 | yes | R2-6 check `d7_1_fixture_headers_name_generator_and_versions`: each header of tests/fixtures/*.tsv and tests/data/*.tsv names generator, Python, mpmath, numpy, fluids, date and eps (the derivative file: mpmath and digits); MANIFEST lists each fixture; the gate runs tools/check_fixtures.py. F9 fixed by TWOPH-SVERIF-FIX-R3-4: tests/data/acceleration*.tsv now come from tools/oracle/gen_acceleration.py with the versions header (fluids not installed in the oracle Python of that run, so the header says so and there is no route X). |
| D7.2 | yes (independently rechecked) | Recheck 4: `d7_2_each_test_states_expected_value_provenance` checks each test in all 14 release test files for fixture replay or an explicitly named route P. The source audit in docs/sverif/expected-values.md records the expected-value origins, including the six custom replay parsers. Cross-precision, inverse and related-function comparisons are explicitly properties, not independent oracles. The check failed before property annotations were added; it also rejects an undocumented synthetic self-oracle. This source convention check is not a general Rust data-flow proof. |
| D7.3 | yes | R2-6 check `d7_3_fixture_tolerance_within_c9`: every fixture row k is a power of two at most 128 (the derivative file has no k column; the acceleration files have k 16 since F9 is fixed). |
| D7.4 | yes (with writer exception) | Recheck 4: both SVERIF runs have 0 ignored tests. `tests/plain_api_write.rs` intentionally ignores its data writer with a reason; `tests/plain_api_unchanged.rs` is the non-writing API check. No ignored writer was run. |
| D7.5 | yes | R2-6 check `d7_5_hard_cases_in_the_fixtures`: values.tsv and values_f32.tsv each have 4 Smith rows at x = 0, 22 Lockhart-Martinelli gradient rows at 1e30 and 585 Friedel rows. |
| D7.6 | yes | R2-6 check `d7_6_fixture_rows_per_function`: each of the 47 functions has at least 10 rows in f64 and f32; since TWOPH-SVERIF-FIX-R3-4 acceleration_pressure_change has 24 value and 15 error rows and homogeneous_acceleration_pressure_change 24 value and 9 error rows in each type, replayed by tests/acceleration.rs (F9 fixed). |
| D7.7 | yes | R2-6 check `d7_7_mutants_reports_have_no_survivor`: docs/mutants/1-float.md states zero missed; 2-chisholm-flow.md states no misses or timeouts. The mutant run is not repeated (time). |
| D7.8 | pending factory gate | The gate result at d1ee985 below is historical. The session explicitly forbids a full-gate invocation; no GATE GREEN result is claimed for this base. Focused checks are recorded in the independent recheck. The factory must run the whole gate. |
| D7.9 | yes (focused targets) | Recheck 4: the SVERIF binary reports 9.91 seconds with default features and 12.59 seconds without default features; both are under one minute. Historical under-one-second wording is superseded. No whole-suite timing is claimed. |
| D7.10 | yes | R2-6 check `d7_10_no_std_no_unsafe_libm_only`: lib.rs has `no_std` without `std` and `forbid(unsafe_code)`; default feature `std`; dependencies libm and num_core (AGENTS.md 1.4 exception); no `unsafe`, `Vec<`, `Box<`, `String`, `vec!` or `format!` in src/. `cargo build --no-default-features` runs in the gate. |

## Findings

Current disposition at the independent recheck of base
57fb7eab970cf6eaf0131f7a82673cf13e4c4efd on 2026-12-31.
Historical grades below describe earlier bases; this table governs the final grade.
The test names below are in tests/sverif.rs unless another file is named.

| Finding | Grade | State | Independently rerun evidence |
|---|---|---|---|
| F1, cgo functions | C | closed | `cgo_exposes_every_function` passes and checks all 47 release names. |
| F2, scope and overflow docs | B | closed | `d6_6_readme_and_plan_match_the_base` and `f32_overflow_is_no_value_and_small_gradient_is_kept` pass. |
| F3, crate-root exports | B | closed | `all_47_functions_at_crate_root` passes. |
| F4, skipped verification | B | open limit | The repository checks now pass: `d6_4_spec_text_in_function_docs`, `d7_2_each_test_states_expected_value_provenance`, `d5_12_other_binding_docs_have_no_unknown_functions`. Runtime evidence is below. Fresh route X remains unavailable: `python3 -I -c 'import fluids'` exits 1 with `ModuleNotFoundError`. The offline run permits no download. Numerical agreement with stored O/S values does not substitute for fresh external route X. Grade B is retained for this limit and the unproved fresh-point bit comparisons across all bindings (D5.10). |
| F5, cancellation bounds | C | closed | `fresh_points_f64` and `fresh_points_f32` pass, including reversed gradient order and the spec term-magnitude bound. No tolerance changed. |
| F6, overflow error kinds | B | closed | `f6_slip_overflow_gives_no_value_f64_f32` and `d3_9_10_18_19_extreme_positive_inputs_f64_f32` pass; no known-case exemption remains. |
| F7, units | C | closed | `d6_1_d6_2_docs_state_units_and_f32_rule` passes with no known unit gap. |
| F8, f32 rule | C | closed | `d6_1_d6_2_docs_state_units_and_f32_rule` passes with no known precision-rule gap. |
| F9, acceleration fixtures | C | closed | `d7_1_fixture_headers_name_generator_and_versions` and `d7_6_fixture_rows_per_function` pass without known exceptions; `python3 -I tools/check_fixtures.py` reports 12 matching manifest files. This closes fixture header/coverage defects, not the separate fresh-point generator failure F12. |
| F10, range disclaimers | C | closed | `d6_5_no_read_claim_and_no_range_check_stated` passes with no known range-note gap. |
| F11, upstream helper naming | C | closed | `upstream_names_map_to_crate_or_reason` passes, including the reason for `one_phase_dP`. |
| F12, fresh-point regeneration | C | open | `python3 -I tools/sverif/fresh_points.py` exits 1: `AttributeError: module 'gen_acceleration' has no attribute 'separated'`. At tools/sverif/fresh_points.py:109 the acceleration adapter calls `ACC.separated`; the current oracle exposes `densities` instead. Regeneration stops before writing the output file. Existing rows still replay successfully, but their complete high-precision regeneration was not reproduced on this base. Repair requires a separate implementation task. |

## Ignored tests (`cargo test --offline --test sverif -- --ignored`)

Recheck 1: none. tests/sverif.rs has no `#[ignore]`; the gate run gives 15 passed, 0 failed, 0 ignored.

RC2: none. The open findings F4 to F11 have passing tests with known-case lists (no failing test to ignore); `cargo test --offline --test sverif`: 61 passed, 0 failed, 0 ignored.

## Fresh points

R2-2: tools/sverif/fresh_points.py (seed 20261207) draws 20 points for each of the 47 functions (940 rows; 16 inside the range and 2 near each end of a quality or void fraction) and writes route S in the column `rs`. Before R2-2 it drew 6 points for each of the 47 functions (282 rows): 31 with route O of tools/oracle/formulas.py, 16 with the route O functions of tools/oracle/gen_acceleration.py, gen_chisholm_b.py, gen_drift_2.py, gen_flow_2.py, gen_gronnerud.py and gen_void_slip_2.py (imported, their main() is not run; the absent package fluids is stubbed and not called). The acceleration points use the same phases at inlet and outlet (the route O function of gen_acceleration.py reads the inlet densities only). All pass in f64 and f32 with the fixture tolerance factors (16; 32/64 Xtt; 32/128 LM void fraction; 32 Friedel and Rouhani-Axelsson). No row equals a fixture row (test `fresh_points_header_and_no_fixture_rows`).

## Tools that were missing

- SKIPPED: package `fluids` (route X): not installed, no network, no download tried. The upstream column is `-`. R2-2: `python3 -c 'import fluids'` gives ModuleNotFoundError; the script calls route X (formulas.x_fluids) only when fluids imports. RC2: `import fluids` fails in the mpmath 1.4.1 environment too; still SKIPPED.
- Closed (RC2): mpmath here is 1.3.0 (fixtures: 1.4.1). Recheck 1: the version check of the separate sverif Python environment (mpmath 1.4.1) was not allowed to run in this session, so the route-O retry with mpmath 1.4.1 is SKIPPED again; the fresh points of tools/sverif/fresh_points.py were not made again. R2-2: the points were made again with mpmath 1.3.0 (the only mpmath here); the 1.4.1 run is SKIPPED. RC2: `python3 -I -c 'import mpmath'` gives 1.3.0; the separate sverif Python environment gives mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1, and the fresh points made with it equal the 1.3.0 rows (only the header changes).
- SKIPPED: `cargo public-api` is not installed; the `pub use` lines were read instead.
- SKIPPED: `cargo llvm-cov --summary-only` failed in the existing lint_standard test under its target folder; coverage is not correctness evidence.

## Gate (recheck 1)

`bash tools/gate.sh` at d1ee985: exit 0, last line `GATE GREEN`. Selected lines: Go `ok` for go and go/cgo;
`wasm replay: 8406 fixture rows with equal bits`; `Octave replay: 8406 rows, 47 functions, 0 differences`;
`XLL replay: 4203 f64 rows, 0 unregistered, 0 differences`.

Grade before recheck 1: C 2026-12-06 4fa3add.

Grade before RC2: B 2026-12-07 d1ee985. RC2 grade C: the lowest open findings F5, F7, F8, F9, F10 and F11 are grade C (F5 and F11 were open and grade C before RC2 too).

## Recheck 3 (base e33bd8f)

Findings open before this row: F4 (B), F5 (C), F6 (B), F7 (C), F8 (C), F9 (C), F10 (C), F11 (C).
Closed by the fix rows R3-1 to R3-6, with the evidence in each finding above: F5, F6, F7, F8, F9, F10, F11.
The known-case lists of tests/sverif.rs are empty (`F6`, `F7_NO_UNITS`, `F8_NO_RULE_AT_ALL`, `F9_FUNCTIONS`,
`F10_NO_RANGE_NOTE`). tests/sverif.rs has no `#[ignore]`. `cargo test --offline --test sverif`:
`test result: ok. 62 passed; 0 failed; 0 ignored`. Still open: F4 (grade B), see the finding.
Gate: the gate command was not allowed to run in this session (the permission check asked for approval);
the gate result of this row is the launcher's gate run.

Grade before recheck 3: C 2026-12-07 da7627b. Recheck 3 grade B: the only open finding F4 is grade B.

Historical grade: B 2026-12-07 e33bd8f

## Repair evidence for the remaining open checks

The three repository-local gaps of F4 are repaired above. External and execution
limits are itemised in docs/sverif/followups.md. This repair does not assign a grade.
The earlier results and grades above are the historical independent reports.


## Independent recheck after the last fixes

Recheck base: 57fb7eab970cf6eaf0131f7a82673cf13e4c4efd; date: 2026-12-31.
This checks the release 0.1 statements (47 functions in 14 release specs).
Later API additions are outside that historical statement set. The current
spec consistency command reports 16 specs and 60 functions.

The focused run `MW_TEST_SELECT=0 nice -n 10 mw-test --full tests/sverif.rs`
exits 0: 66 passed, 0 failed, 0 ignored; binary runtime 9.91 seconds.
`python3 -I tools/sverif/sync_spec_docs.py --check` reports 47 functions,
0 files stale. `python3 -I tools/check_specs.py` and
`python3 -I tools/check_fixtures.py` also exit 0 (12 manifest files match).
The findings table records the current closures and the two open grades.


Binding commands rerun on this base (all exit 0):

- `nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-twophase-capi -p ricemath-fluid-twophase-wasm`;
  `nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-twophase-wasm --target wasm32-unknown-unknown`.
- `nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/capi/fixture_results.tsv`;
  `nice -n 10 cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/sverif_replay.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o target/capi/sverif_replay`;
  `target/capi/sverif_replay target/capi/fixture_results.tsv tests/sverif/generated/fresh_points.tsv`:
  9174 fixture rows with equal bits, 940 fresh points in f64/f32 within k,
  codes 0 to 5 and the output rule.
- After copying the built wasm module and native fixture stream to target/wasm,
  `node wasm/tests/check-types.mjs`: 60 current function members;
  `node wasm/tests/replay.mjs`: 9174 fixture rows with equal bits;
  `node wasm/tests/sverif_points.mjs target/wasm/ricemath_fluid_twophase_wasm.wasm tests/sverif/generated/fresh_points.tsv`:
  940 points in f64/f32 within k, error kinds 1 and 2.
- The Python command in D5.9: 940 points in f64/f32 within k, error kinds 1 to 5.

Cross-platform recheck: the available ARM64 compiler and emulator allow the
previous second-platform limitation to be narrowed. The command
`CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER='qemu-aarch64 -L /usr/aarch64-linux-gnu' nice -n 10 cargo run --offline --locked -j 2 --quiet --target aarch64-unknown-linux-gnu -p ricemath-fluid-twophase-wasm --example fixture_results > target/capi/fixture_results_aarch64.tsv`
exits 0. `cmp target/capi/fixture_results.tsv target/capi/fixture_results_aarch64.tsv`
exits 0 without output. These streams cover 9174 fixture rows, including both
precisions and error statuses. This checks x86_64 Linux, emulated aarch64 Linux
and the wasm replay on the available Node runtime; other platforms remain
unmeasured. The historical one-platform-only limitation is superseded for
these tested targets.

Other skipped claims and limits:

- `python3 -I -c 'import mpmath; print(mpmath.__version__)'` succeeds: 1.3.0;
  no alternative Python is needed. Fresh-point regeneration was attempted
  without writing any output and fails as F12. The committed data is unchanged.
- `python3 -I -c 'import fluids'` exits 1, `ModuleNotFoundError` (F4).
  No upstream source or paper was read, and no package was downloaded.
  Original input-limit statements in dod.md describe its definition-writing
  session; later tests do not establish paper citations or validity ranges.
- `cargo public-api --version` exits 101: no such command. The executed
  `all_47_functions_at_crate_root`, `spec_files_have_14_fields`,
  `signatures_cover_47_functions_and_base_rows_are_ok` and the plain API
  snapshot test provide the repository API checks; no public-api run is claimed.
- D7.7 asks for the existing mutation reports to be read rather than a full
  rerun. Both reports were read, and `d7_7_mutants_reports_have_no_survivor`
  passes. They state 44 caught/zero missed and 194 caught/49 unviable/zero
  missed respectively. No new mutation or coverage percentage is claimed.
  The old llvm-cov failure is historical and does not support a fresh claim.
- D7.8 remains a factory validation step under the explicit session restriction;
  the historical gate success is not evidence for this base. No check or gate
  step was weakened, and no full-gate command was invoked here.

Additional focused validation:

- `MW_TEST_SELECT=0 nice -n 10 mw-test --full tests/sverif.rs --no-default-features`:
  66 passed, 0 failed, 0 ignored; binary runtime 12.59 seconds.
- `MW_TEST_SELECT=0 nice -n 10 mw-test --full tests/basic.rs tests/chisholm.rs tests/flow.rs tests/friedel.rs tests/gradient.rs tests/separated.rs tests/void_drift.rs tests/void_slip.rs tests/acceleration.rs tests/chisholm_b.rs tests/drift_2.rs tests/flow_2.rs tests/gronnerud.rs tests/void_slip_2.rs tests/plain_api_unchanged.rs tests/replay_guard.rs tests/mutants_1_float.rs tests/mutants_2_chisholm_flow.rs`:
  exit 0 in 8 seconds for all 18 selected targets. This includes the actual
  acceleration fixture replays, the pinned API and the mutation regression tests.
- From go/, `nice -n 10 go test -tags ricemath_capi -count=1 ./cgo`:
  exit 0, package tests pass in 0.630 seconds.
- `nice -n 10 cargo test --offline --locked -j 2 --doc`:
  197 passed, 0 failed, 0 ignored; all doctests complete in 1.70 seconds.

The final report audit passes: 94 statement rows, 10 closures with explicit
test evidence, F4/F12 in followups.md, and the last-line grade equals the
lowest open grade. `git diff --check` passes; the generated fresh points and
the definition in dod.md are unchanged from the recheck base.

Current grade: C, the lowest open finding grade (F4 B, F12 C).
The repaired repository checks close their original defects, but do not close
these remaining verification gaps. See followups.md for the remaining work.

SVERIF: C 2026-12-31 57fb7eab970cf6eaf0131f7a82673cf13e4c4efd
