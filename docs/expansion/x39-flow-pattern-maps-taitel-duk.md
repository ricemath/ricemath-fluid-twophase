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
