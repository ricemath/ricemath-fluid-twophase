# Open findings after the independent recheck

Base: 57fb7eab970cf6eaf0131f7a82673cf13e4c4efd. Date: 2026-12-31.
Grade C: F4 remains B and the new F12 is C. No implementation code was
changed by this independent check. Commands and results are in report.md.

## F12 (C): restore fresh-point regeneration in a separate repair

`python3 -I tools/sverif/fresh_points.py` exits 1 before writing any data:
`AttributeError: module 'gen_acceleration' has no attribute 'separated'`.
The adapter at tools/sverif/fresh_points.py:109 calls a removed helper.
The acceleration generator now exposes `densities`. The stored fresh-point
replays pass, but this does not reproduce their high-precision generation.

A repair should update the acceleration adapters to the current oracle API,
retain the independent O/S route definitions and precision settings, and
check both acceleration functions. Generate reference data only through the
generator; do not type expected values or change bounds to obtain agreement.
After regeneration, compare all existing rows and explain any difference,
then rerun `fresh_points_f64`, `fresh_points_f32`,
`fresh_points_route_s_agrees` and the three binding SVERIF programs.

Given the current oracle API, when the fresh-point generator runs, then it
must exit 0 and generate all 940 fresh rows plus the 48 edge rows. Given
regenerated data, when the focused SVERIF target and binding programs run,
then every numerical row must pass its existing bound. These are repair
requirements, not results of this recheck.

## F4 (B): external route and fresh binding bit comparisons

- Route X where requested by D2.1 to D2.16 remains an offline input limit:
  `python3 -I -c 'import fluids'` exits 1 with `ModuleNotFoundError`.
  No permitted package is available here and no download is authorized in
  this run. Keep grade B until the external numerical calls can be checked.
  Do not read or reconstruct package source, or infer unread papers or
  validity ranges from numerical agreement.
- D5.10 remains partial: the C, wasm and Python fresh-point programs compare
  against oracle tolerances. They do not prove fresh-point bit equality
  with Rust for every binding (including both Go surfaces). A separate
  verification repair should generate a native reference stream for the
  same fresh inputs and compare actual results/statuses by precision in
  each binding. Preserve independent oracle bounds as a separate check.

The former cross-platform limit is narrowed by equal fixture streams from
x86_64 Linux and emulated aarch64 Linux, plus wasm/native fixture bit replay
(9174 rows in each comparison). This does not claim unmeasured platforms.

## Closed repair checks

F1 to F3 and F5 to F11 are closed with rerun evidence in the report. The
three local F4 checks (D6.4, D7.2, D5.12) pass independently. Both SVERIF
feature modes pass all 66 tests with no ignored test. No follow-up repair
is requested for those closed defects.

## Factory validation

The full gate must run on the resulting head and end in `GATE GREEN`.
The session explicitly reserves that run for the factory; no current-head
gate success is claimed here. This pending execution does not change the
observed finding grades or require an implementation edit in this task.
