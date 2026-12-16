# X39: flow-pattern maps, Beggs-Brill and the other missing groups

Searched `src/` by function name before the work: none of the six groups existed. `PLAN.md`
("Scope of release 0.1", adjustment 4) lists them as not in 0.1. That is a release scope, not a
prohibition. No recorded decision or licence forbids them.

## The six groups

- Flow-pattern map, Taitel-Dukler: built (`flow_pattern::taitel_dukler_flow_pattern`), horizontal
  pipe only. The inclined form is left out: its momentum balance can have more than one level.
  Not yet checked against a published reference point.
- Flow-pattern map, Baker: built in part (`flow_pattern::baker_coordinates`, the two chart
  coordinates). The regime lookup is left out: the boundaries are hand-drawn chart curves, and no
  source with a clear licence was readable in the offline run. No curve was made up.
- Beggs-Brill: built (`beggs_brill::beggs_brill_holdup`, `beggs_brill_gradient`, and the
  `beggs_brill_payne_*` forms). Not yet checked against a published example.
- Thom and other table-based methods: left out. The task builds only the two maps and Beggs-Brill;
  evidence: `PLAN.md` adjustment 4, and no Thom function in `src/`.
- Boiling and condensation heat transfer: left out. Not named to build by this task; evidence:
  `PLAN.md` adjustment 4, and no such function in `src/`.
- Critical (choked) two-phase flow and two-phase fittings: left out. Not named to build by this
  task; evidence: `PLAN.md` adjustment 4, and no such function in `src/`.

## Sources and checks

The formulas are the commonly quoted forms, written from recollection of the cited methods. No
paper was read (`read: none`, locator missing), and no code of another library was read.

The tests are Rust tests in `tests/flow_pattern.rs` and `tests/beggs_brill.rs`. The Beggs-Brill
values are computed in the test by a second arrangement of the same quoted form. The Taitel-Dukler
cases lie far from the transition curves. These checks find coding errors. They cannot find an
error in the recalled coefficients.

## Not done

- A published reference regime for each map, and a published Beggs-Brill example.
- Baker region boundaries.
- `spec/` files, fixtures and root re-exports: `tools/check_specs.py` accepts only its fixed
  module list and needs fixtures from `tools/oracle`, both outside this task's paths.
- Bindings (C, WebAssembly, Python and others): the task is for the Rust crate only.
