# PLAN: ricemath-fluid-twophase

Status 2026-12-01: all rows of release 0.1 are done; the owner publishes
(`docs/release-checklist-0.1.md`). The rows below were drafted for the SkyBuild project
`fluidtwophase`; a row key is written here by its tail (the service adds the prefix `TWOPH-`).
Nothing is published. Plan source: the owner's
`ricemathplan` directory (domains/fluid-fluids-aero.md row FLUID-8; 08-owner-decisions.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate (the plan row's risk notes)

1. The plan row names `fluids` two_phase*.py (MIT) as the port source; `fluids` is pure Python, has no
   `no_std` or `f32` form and no bindings for other languages. This crate gives the same relations in
   Rust, `no_std`, for `f32` and `f64`, bit-identical on every platform.
2. Each value is checked against a 70-digit oracle with a second independent mpmath route, and where
   `fluids` has the relation, against `fluids` (route X). Fixtures, specs and provenance are part of it.
3. The shelf risk "`fluids` depends on `thermo` for properties" is met: properties are inputs
   (`Phases`), there is no property dependency.
4. The shelf risk "narrow validity ranges, the range field is mandatory": the published ranges were not
   read; each spec has a `range_note` that says so (design point C4). This is an owner decision.
5. No design-code content (owner gate D13): these are flow correlations, not code checks.

## Scope of release 0.1

Gas-liquid two-phase flow in pipes, for `f32` and `f64`:

- `Phases<T>`: the densities and viscosities of the liquid and the gas, checked once.
- The homogeneous model: void fraction, density, `McAdams` viscosity; the Lockhart-Martinelli parameter
  `Xtt`; the void fraction from any slip ratio (seed).
- Void fraction correlations: Zivi, Chisholm, Smith (K = 0.4), Armand, Lockhart-Martinelli
  (`1 / (1 + 0.28 Xtt^0.71)`); the drift-flux model and Rouhani-Axelsson (Steiner's form).
- Frictional pressure gradient: the Martinelli parameter, Chisholm's multipliers with C = 20, 12, 10, 5,
  the Lockhart-Martinelli gradient, Friedel's multiplier with its Froude and Weber numbers, the
  single-phase friction gradient and Muller-Steinhagen-Heck.
- Separated-flow quantities: the void-weighted density, the momentum density, the hydrostatic gradient,
  the true phase velocities; flow quantities: superficial velocities, equilibrium quality, the quality
  from a void fraction and a slip ratio, the slip ratio.
- Added by the rows after the seed (specs acceleration, chisholm_b, drift_2, flow_2, gronnerud,
  void_slip_2): the Chisholm B-coefficient coefficient, multiplier and gradient; Gregory-Scott,
  Nicklin-Wilkes-Davidson, Dix and Rouhani-Axelsson (second form) void fractions; Fauske, Huq-Loth and
  Baroczy void fractions; the drift-flux quality and the total superficial velocity; Gronnerud's
  multiplier and gradient; the separated and homogeneous accelerational pressure change.

Release 0.1 has 47 functions in 14 spec files (`spec/*.yaml`), all `status: implemented`. Each of the
47 is available at the crate root and in its public module.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; dependency `libm` only, no dev-dependency, no other ricemath crate; lint standard v1
(`tools/lint/`) from the first commit.

Adjustments to the plan row (2026-12-01), each one an owner choice to confirm:

1. No `fluids` source was read: the Rust code is written from the mathematics. `fluids` 1.3.1 (MIT) was
   CALLED for route X values only (`homogeneous`, `Zivi`, `Smith`, `Chisholm_voidage`, `Armand`,
   `Lockhart_Martinelli_Xtt`, `gas_liquid_viscosity`, `Steiner`, `Muller_Steinhagen_Heck`).
2. The friction factors are inputs (Friedel takes `f_liquid_only` and `f_gas_only`; MSH and
   Lockhart-Martinelli take single-phase gradients). No dependency on `ricemath-fluid-friction`.
   For the same reason the upstream `one_phase_dP` has no crate function: the single-phase gradient
   is an input (route X calls it only to normalise values).
3. `fluids.Friedel` gives values about 0.3 % away from the commonly quoted form used here (same friction
   factors; checked in the seed session). The cause is not known (its source was not read). Route X of
   Friedel is numpy of the quoted form; a row that reads Friedel's paper may correct it (owner).
4. Not in 0.1: flow-pattern maps (Taitel-Dukler, Baker), Beggs-Brill, Thom and other table-based
   methods, condensation and boiling heat transfer, critical (choked) two-phase flow, fittings in
   two-phase flow, units. (The Chisholm B-coefficient method, Gronnerud, Baroczy and the accelerational
   pressure change were first listed here; later rows added them, and their specs are implemented.)

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float` (f32, f64) with `ZERO`, `ONE`, `TWO`, `HALF`, `NAN`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS` and `from_f64`, `to_f64`, `abs`, `min`, `max`, `sqrt`, `cbrt`, `powf`, `is_nan`, `is_finite`; `sqrt`, `cbrt` and `powf` go through `libm`. |
| C2 | Units: the crate is unit-neutral (one consistent set per call, for example SI). Quality, void fraction, slip ratio, multipliers and the Martinelli parameter have no unit. Properties are inputs: `Phases::new(rho_liquid, rho_gas, mu_liquid, mu_gas)` checks each value finite and greater than 0, then `rho_gas < rho_liquid` (error name `rho_gas`) and `mu_gas <= mu_liquid` (error name `mu_gas`). These two relations are crate choices (a gas-liquid pair below the critical point); they make Friedel's factor `(1 - mu_g / mu_l)^0.7` real. |
| C3 | `Error` (`#[non_exhaustive]`, `Display`, `core::error::Error`): `InvalidInput { name, reason }` and `NoValue { reason }` (no finite value: `Xtt` at `x = 0`, a result above the largest value of the type). Checks come first, in the order of the arguments; a `Phases` value was checked when made. Helpers in `crate::error`: `check_finite`, `check_non_negative`, `check_positive`, `check_between(name, v, lo, hi)`, `check_fraction(name, v, open)`, `value`. |
| C4 | Ranges: no correlation range is checked in 0.1. The published ranges were not read; a value outside them is extrapolated. Each spec says so in `range_note`. A row that reads a paper may add `OutOfRange` (a new variant: the enum is `#[non_exhaustive]`) with the owner's approval. |
| C5 | Free functions with unique names, so the crate root can re-export all of them. One public module per row, declared in the seed; a stub holds only its doc (row, signatures, method). The report row adds the root re-exports; no function row edits `src/lib.rs`. |
| C6 | Inputs at the ends: `x = 0` and `x = 1` are valid for every quality argument (void fractions 0 and 1, the gradients at their single-phase values). Functions that divide by `alpha` or `1 - alpha` (and `slip_ratio` by `x` and `1 - x`) take the open interval. |
| C7 | Stable forms (each stub doc states them): Smith's slip ratio with numerator and denominator multiplied by `x` (the published form is NaN at `x = 0`); the Lockhart-Martinelli gradient as `dp_l + C sqrt(dp_l) sqrt(dp_g) + dp_g` (no `X`, no overflow of the product in `f32`); Friedel's `1 - mu_g / mu_l` as `(mu_l - mu_g) / mu_l`; ratios `rho_g / rho_l <= 1` and `mu_g / mu_l <= 1` inside the homogeneous forms; `G (G / rho)` instead of `G^2`; the Rouhani-Axelsson drift velocity as one fourth root of `g sigma ((rho_l - rho_g) / rho_l) / rho_l`. |
| C8 | Unchecked coefficients: Armand 0.833, Smith K = 0.4, Zivi 1/3, Chisholm's C values, the Lockhart-Martinelli void form (0.28, 0.71), Friedel (3.24, 0.78, 0.224, 0.91, 0.19, 0.7, 0.045, 0.035), Rouhani-Axelsson (0.12, 1.18), MSH (1/3, 3) are the commonly quoted forms; no paper was read. `fluids` agrees to about 1e-15 for Zivi, Smith, Chisholm, Armand, Xtt, `McAdams`, Rouhani-Axelsson (`Steiner`) and MSH; not for Friedel (adjustment 3). |
| C9 | Accuracy: each fixture row holds its bound `|y - o| <= k eps scale`. `scale` is `|o|`, for `equilibrium_quality` plus the rounding of its two differences. `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`), at least 16. In the seed `k = 16` except `lockhart_martinelli_xtt` (32 in f64, 64 in f32), `lockhart_martinelli_void_fraction` (32, 128) and `friedel_multiplier` (f32: 32): the powers of large ratios amplify the rounding. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. Each spec cites the paper or
book of its relation with `read: none` and locator `missing`. `fluids` (MIT) was called for values;
its source was not read (`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | The commonly quoted form in mpmath at 70 digits | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath route at 120 digits: another algebraic arrangement (superficial velocities, the void-weighted density, one denominator, sums of logarithms) with every power as `exp(p log b)`. The generator stops when O and S differ by more than 1e-45 relative (largest: about 1e-69) | the generator only |
| X | `fluids` 1.3.1 where it has the relation; else numpy float64 of the textbook form; an `x` farther than 1e-6 scale from `o` is dropped (42 rows per file: no `fluids` value at `x = 0` and `x = 1`) | the `x` column |
| P | Properties: the `mono` column (void fractions rise with x, multipliers fall with X, the density falls with alpha), limits at x = 0 and 1, inverse pairs (`slip_quality` and `slip_void_fraction`, `slip_ratio`), relations (homogeneous density = void-weighted density at the homogeneous void fraction), f32 against f64 | `tests/common/`, the test files |

Hard cases in the fixtures: `x = 0` for Smith (the published form is NaN) and for Lockhart-Martinelli
(`Xtt` infinite: `NoValue`; the void fraction 0); `x = 1e-30`; `dp_l = dp_g = 1e30` and `1e-30` (the
product overflows and underflows in `f32`); Friedel with `mu_g = mu_l (1 - 1e-6)` and `mu_g = mu_l`;
`X = 1e-30` (a value in f64, `NoValue` in f32); `G = 1e20` (Froude and Weber `NoValue` in f32); the
`Phases` relations. `tests/replay_guard.rs` proves that the published forms fail those rows.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `tests/common/` or `tools/`. The tolerances of the
stub functions come from a float mirror of the stated method, not from the code of the row. If a row cannot
meet a tolerance with a correct method, the author does not change the fixture and writes in the commit
message: the function, the fixture rows (arguments), the largest measured error in units of the fixture
bound, and the method used. The owner then decides on a new generator run.

## Lint standard v1

This crate follows lint standard v1 (`tools/lint/`): the workspace lint tables of `Cargo.toml`,
`tools/lint/check_lints.py` (rules R1 to R6, with `--self-test`) and the lint steps of `tools/gate.sh`. New
code passes it, and no row weakens `tools/lint/` or the lint tables. The baseline holds one exception
(`src/float.rs`: the `f64` to `f32` cast of `from_f64`, an `#[expect]` with its reason); the ruff table
holds `S603` of `check_lints.py` (it runs ruff) and `PLR0913`/`PLR0917` (argument counts) of the oracle
files `formulas.py` and `mirror.py`, whose functions take the arguments of the Rust signatures.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `Phases`, `basic`, oracle, fixtures, stubs, specs, gate | - |
| VOID-SLIP-CORRELATIONS | `void_slip`: Zivi, Chisholm, Smith, Armand, Lockhart-Martinelli void fraction | - |
| VOID-DRIFT-FLUX | `void_drift`: drift-flux form, Rouhani-Axelsson | - |
| LOCKHART-MARTINELLI-CHISHOLM | `chisholm`: Martinelli parameter, two multipliers, gradient | - |
| FRIEDEL-MULTIPLIER | `friedel`: Friedel multiplier, Froude and Weber numbers | - |
| FRICTION-GRADIENT-MSH | `gradient`: single-phase friction gradient, Muller-Steinhagen-Heck | - |
| SEPARATED-FLOW | `separated`: void-weighted and momentum densities, hydrostatic gradient, phase velocities | - |
| FLOW-QUANTITIES | `flow`: superficial velocities, equilibrium quality, slip quality, slip ratio | - |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 31 functions in f64 and f32, error details, generated header, C test, no_std static library, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -5 | WebAssembly module `wasm/`, f64 and f32 JavaScript wrapper, types check, fixture replay with native bits, checked Node example, docs/wasm.md (done, private, not published) | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Python ctypes package `python/`, f64 and f32 API, fixture replay with native bits, thread test, checked example and docs/python.md (done, not published, no wheel) | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file, so the
seven rows without a dependency run in parallel with disjoint files.

## Not measured or not done in the seed

- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float mirror
  uses the C library of the host, the crate uses `libm`; the factor 4 covers the difference.
- The coefficients of design point C8 are not checked against a paper; Friedel disagrees with `fluids`.
- No comparison with measured void fractions or pressure drops.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. No WebAssembly or other language binding; the C library is `capi/` (docs/c-api.md).
- Speed is not measured.
