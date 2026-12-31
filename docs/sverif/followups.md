# Disposition of the independent findings

No grade is assigned by this repair. Historical results remain in report.md.
The commands below are focused checks; the factory runs the full gate.

| Finding | Disposition and proof |
|---|---|
| F1, missing cgo functions | repaired previously; `cgo_exposes_every_function` in tests/sverif.rs checks all 47 names. |
| F2, scope and overflow documentation | repaired previously; `d6_6_readme_and_plan_match_the_base` and `f32_overflow_is_no_value_and_small_gradient_is_kept`. |
| F3, crate-root exports | repaired previously; `all_47_functions_at_crate_root`. |
| F4, D6.4 citation/domain/formula text | repaired; `d6_4_spec_text_in_function_docs` checks all 47 functions, including citation locators and read/work fields. It failed on the original docs. `python3 -I tools/sverif/sync_spec_docs.py --check` checks the generated sections. Case, whitespace, quotes, Markdown backticks and subscript underscores are normalised; mathematical signs, decimal points and exponent values are preserved. Shared spec formulas are labelled with the functions they cover. |
| F4, D7.2 expected-value origins | repaired; `d7_2_each_test_states_expected_value_provenance` failed before the route annotations. The per-file source audit is in expected-values.md. Every value comparison outside fixture replay is a named route P, including cross-precision comparisons and inverse relations. The static guard is a source convention check, not a general data-flow proof. The actual 14 test targets run the assertions. |
| F4, D5.12 four unchecked binding guides | repaired; `d5_12_other_binding_docs_have_no_unknown_functions` checks qualified calls and function headings in the Excel, XLL, MATLAB and Perl guides, requires all 47 release names, and rejects unknown names. The 13 implemented later functions are checked against their own specs. Documented helper calls and measured/precision suffixes are handled explicitly. |
| F5, cancellation bounds | repaired previously; `fresh_points_f64` and `fresh_points_f32` use the spec term-magnitude scale when gradients reverse order. No tolerance is changed by this repair. |
| F6, overflow error kinds | repaired previously; `f6_slip_overflow_gives_no_value_f64_f32`. |
| F7, unit docs | repaired previously; `d6_1_d6_2_docs_state_units_and_f32_rule`, empty F7 list. |
| F8, precision docs | repaired previously; the same test, empty F8 list. |
| F9, acceleration fixtures | repaired previously; `d7_1_fixture_headers_name_generator_and_versions`, `d7_6_fixture_rows_per_function`, tests/acceleration.rs. |
| F10, range disclaimers | repaired previously; `d6_5_no_read_claim_and_no_range_check_stated`, empty F10 list. |
| F11, upstream helper naming | repaired previously; `upstream_names_map_to_crate_or_reason`. |

## Every remaining SKIPPED or partial statement

- D2.1–D2.16, route X: cannot close in this offline repository. `python3 -c
  'import fluids'` fails with `ModuleNotFoundError`. No package source was read
  or reconstructed. The existing 20 fresh points per function still have the
  independent high-precision route O/S checks and numerical f64/f32 replay.
  Fresh-point generation is not rerun with a fabricated route X column.
- D2.17, “rounded once”: no spec requires rounding an f64 result once to obtain
  f32. Computation is in the caller's type (PLAN C1 and the function docs).
  `fresh_points_f32` instead compares against the oracle at f32-rounded inputs.
  The historical untested wording is not a missing rounding requirement.
- D4.17, cross-platform bits: cannot close on one platform. The deterministic
  repeat check and existing binding replays run locally; a second platform
  must compare the same fixture results. No cross-platform result is claimed.
- D5.2, D5.4–D5.6, D5.9, D5.10, D5.13: repaired previously by the runtime tests
  capi/tests/sverif_replay.c, wasm/tests/sverif_points.mjs and
  python/tests/sverif_points.py, already wired into the gate. Earlier SKIPPED
  phrases in report.md describe superseded results, as each row explains.
- `cargo public-api`: unavailable in the original report. The checked API
  surface is instead proved by `all_47_functions_at_crate_root`,
  `spec_files_have_14_fields`, signature checks and the plain API snapshot
  test. No tool installation or outside source is needed for those checks.
- Coverage and mutation reruns: not performed here. Coverage is not numerical
  correctness evidence; the existing mutation reports are checked by
  `d7_7_mutants_reports_have_no_survivor`. A fresh coverage or mutation claim
  would require a separate tool run. No existing check was weakened.
- dod.md input limits: the original definition-writing row did not execute
  tests or read upstream source/papers. Later tests do not turn an unread
  source into a read citation. Original validity ranges and source text cannot
  be established from numerical agreement; no source-read claim is added.
- Ignored tests: tests/sverif.rs has none. The sole ignored
  `write_plain_api_data` in tests/plain_api_write.rs is an intentional data
  writer requiring an owner decision, not a skipped correctness assertion.
  Its non-writing companion tests/plain_api_unchanged.rs checks the pinned API.
- D7.8, full gate on this head: reserved for the factory by this session's
  explicit rule. No `GATE GREEN` result for this head is claimed here.

## Focused validation of this repair

- `MW_TEST_SELECT=0 mw-test --full tests/sverif.rs`: 66 passed, 0 failed,
  0 ignored. The new checks execute in well under one minute.
- The same SVERIF target with `--no-default-features`: 66 passed.
- All 14 release integration targets and tests/plain_api_unchanged.rs passed
  together through `mw-test --full`.
- `cargo test --offline --locked -j 2 --doc`: 197 passed.
- Focused clippy with warnings denied, rustfmt, ruff, bibliography consistency,
  spec checks, generated spec-doc checks and fixture integrity checks passed.
- The new gate part runs the generated spec-doc consistency check. The whole
  gate remains a factory check, not a result claimed by this session.
