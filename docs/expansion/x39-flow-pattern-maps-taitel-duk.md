# X39: search for missing functions (flow-pattern maps, Beggs-Brill and others)

Search method: each name searched in `src/`, `spec/`, `PLAN.md` and `PROVENANCE.md` (case-insensitive).
No function of the six groups exists in `src/`. `PLAN.md` line 64 lists them as "Not in 0.1".

Owner decision on this row: accept the doc only. All six groups are left out for 0.1 per `PLAN.md` line 64.
The owner also accepted model-arithmetic reference tests and Baker as coordinates only, for a later row.
Nothing else is changed in this row (no `src/`, `tests/` or `tools/` change).

| Group | Status | Reason and evidence |
|---|---|---|
| Taitel-Dukler map | left out | No hit in `src/`. `PLAN.md` line 64: flow-pattern maps are not in 0.1. |
| Baker map | left out | No hit in `src/`. `PLAN.md` line 64. Only coordinates may be built later; no Baker regime lookup, because no licensed source for the region boundaries exists (owner decision 107fa514 as given in the task text; that id is not recorded in this repository). |
| Beggs-Brill | left out | No hit in `src/`. `PLAN.md` line 64. |
| Thom (table-based) | left out | `PLAN.md` line 64: table-based methods are not in 0.1; no table with a clear licence is available. |
| Boiling and condensation heat transfer | left out | `PLAN.md` lines 64-65: not in 0.1. |
| Critical (choked) flow and two-phase fittings | left out | `PLAN.md` lines 64-65: not in 0.1. |

Why a later build row needs more than this row can do: it must register a public module in `src/lib.rs`
(`AGENTS.md` section 3.1), get fixtures from `tools/oracle` generators (section 2), and read the papers
(section 4); none of these is possible in this row.

## New functions in `boiling_condensation` (rows 2-2 and 2-3)

All functions are generic over `T: Float`, return `Result<T, Error>` and use SI units. Each has units,
valid range, citation (`read: none`, locator missing) and one doctest in its rustdoc. Fixtures:
`tests/fixtures/boiling_condensation.tsv` (and `_f32`), replayed by `tests/boiling_condensation.rs`.

```text
thom_void_fraction(x, gamma) -> Result<T, Error>
thom_boiling_superheat(heat_flux, pressure) -> Result<T, Error>
cooper_pool_boiling_htc(p_r, roughness_um, molar_mass, heat_flux) -> Result<T, Error>
chen_enhancement_factor(x_tt) -> Result<T, Error>
chen_suppression_factor(re_tp) -> Result<T, Error>
nusselt_vertical_condensation_htc(rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t) -> Result<T, Error>
shah_condensation_htc(h_liquid, x, p_r) -> Result<T, Error>
```

Method names: one published method is built per quantity, so no two methods compete and no
abbreviation suffix is needed; each name carries the author (`thom_`, `cooper_`, `chen_`, `nusselt_`,
`shah_`).

Items left out, with the reason:

| Item | Reason |
|---|---|
| Thom table-based slip ratio against pressure | No table with a clear licence; the analytical form takes `gamma` from the caller. |
| Other pool-boiling methods (Rohsenow, Stephan-Abdelsalam) | No fixture and no row; one method (Cooper) per quantity. |
| Full Chen (1966) flow boiling coefficient | Only the factors `F` and `S` are built; the caller combines them with the liquid and pool terms. |
| Other condensation methods (Dobson-Chato, Cavallini-Zecchin, horizontal-tube Nusselt) | No fixture and no row. |
| Flow-pattern maps, Beggs-Brill, critical flow | Unchanged: `PLAN.md` line 64, not in 0.1. |

## New functions in `critical_fittings` (row 3-2)

All functions are generic over `T: Float`, return `Result<T, Error>` and use SI units. Each has units,
valid range, citation (`read: none`, locator missing) and one doctest in its rustdoc. Fixture:
`tests/fixtures/critical_fittings.tsv`, replayed by `tests/critical_fittings.rs` (Leung within 1e-12
relative, the others within 1e-14). The Leung root is found by bisection with libm only and no allocation.

```text
critical_pressure_ratio_leung(w) -> Result<T, Error>
critical_mass_flux_leung(w, p0, rho0) -> Result<T, Error>
critical_slip_ratio_fauske(rho_liquid, rho_gas) -> Result<T, Error>
critical_slip_ratio_moody(rho_liquid, rho_gas) -> Result<T, Error>
fitting_multiplier_homogeneous(x, rho_liquid, rho_gas) -> Result<T, Error>
fitting_multiplier_chisholm(x, rho_liquid, rho_gas, b) -> Result<T, Error>
```

Status of every function of the large task:

| Function | Status | Note |
|---|---|---|
| Leung omega critical pressure ratio | built | `critical_pressure_ratio_leung`; `w = 1` gives `exp(-1/2)` |
| Leung omega critical mass flux | built | `critical_mass_flux_leung` |
| Fauske critical slip ratio | built | `critical_slip_ratio_fauske`, exponent 1/2 |
| Moody critical slip ratio | built | `critical_slip_ratio_moody`, exponent 1/3; differs much from Fauske, so both exist |
| Homogeneous fitting multiplier | built | `fitting_multiplier_homogeneous` |
| Chisholm B-form fitting multiplier | built | `fitting_multiplier_chisholm`; `b` is an argument, `b = 1` equals homogeneous |
| Chisholm two-phase multiplier for pipes | already present | `src/chisholm.rs`, unchanged |

Left out, with the reason:

| Item | Reason |
|---|---|
| Table of Chisholm `b` values | No table with a clear licence; the caller gives `b`. |
| Other critical flow methods (Henry-Fauske, Omega with subcooling, HEM tables) | No fixture and no row; one method per quantity. |
| Other fitting methods (Lottes-Flinn, Collier) | No fixture and no row. |
| Flow-pattern maps, Beggs-Brill | Unchanged: `PLAN.md` line 64, not in 0.1. |

Names differ from `spec/critical_fittings.yaml` (which stays `planned`, owned by the prerequisite row);
the task text of this row gives the final names above.

## Go port (task TWOPH-X39-FLOW-PATTERN-MAPS-TAITEL-DUK-GO)

The seven functions of `boiling_condensation` and the six functions of `critical_fittings` that this file lists as built have a Go port in `go/` (`boiling_condensation.go`, `critical_fittings.go`). `go/boiling_critical_test.go` replays the shared fixtures (copied to `go/testdata/fixtures/`) with the Rust bounds. Nothing else of this file is built, so nothing else is ported.

MATLAB/Octave, Excel Office.js and Excel XLL expose all seven boiling/condensation and six critical/fittings functions above; their fixture replays compare with native Rust results.

Ada provides native generic `Boiling_Condensation` and `Critical_Fittings` packages for all thirteen built functions; Perl exposes both precisions through its C binding (guides: `docs/ada.md`, `docs/perl.md`; tests: Ada X39 fixture replay and `perl/t/10-replay.t`).
