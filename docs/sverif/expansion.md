# Expansion plan after release 0.1

Written from PLAN.md, PROVENANCE.md, spec/, the `pub use` lines of src/lib.rs and docs/sverif/dod.md only.

- SKIPPED: download of the `fluids` 1.3.1 documentation. No network was used. The upstream function names below come from PLAN.md and PROVENANCE.md; no upstream module list was read.
- SKIPPED: the cited papers. No paper text was read; every draft spec has `read: none` and locator `missing`.
- No `fluids` source was read, and none is written from memory. Licences: `fluids` is MIT (PROVENANCE.md). Papers and books are cited, not copied.
- Size is in rows of size m. A Rust function with spec, oracle and fixtures is 1 to 2 rows. Each done-bar binding (C, wasm, Go, ctypes, pyo3) adds more work: count 1 row for all bindings of one small group.
- Oracle route: O (mpmath), X (`fluids` or numpy), P (property test), as in the spec files.
- Finding: spec/ already holds `chisholm_b`, `gronnerud`, `acceleration`, `void_slip_2` (Fauske, Huq-Loth, Baroczy), `drift_2`, `flow_2`. PLAN.md section "Not in 0.1" still names them, so those items are not candidates here.

## Candidates

| # | Kind | Name and sketch | Why a user wants it (source) | Source and licence | Oracle | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `phase_reynolds_liquid/gas(x, phases, G, D) -> Result<T>` | Chisholm's C and the friction factors need the phase Reynolds numbers (textbook topic, Collier and Thome) | textbook definition; no licence issue | O, P | 1 row + bindings | none |
| 2 | Convenience | `chisholm_c(re_liquid, re_gas, threshold) -> Result<T>` | picks C = 20, 12, 10 or 5 so the user does not choose by hand (frequent use of `chisholm_*`) | Lockhart-Martinelli paper (as commonly cited) | X (numpy), P | 1 row | owner decision on the threshold value |
| 3 | Convenience | `liquid_only_gradient`, `gas_only_gradient(x, phases, G, D, f)` | inputs of `martinelli_parameter` from flow data (frequent use) | textbook separated-flow model | O, P | 1 row | decide the module |
| 4 | Convenience | `homogeneous_quality(alpha, phases)` | inverse of `homogeneous_void_fraction` (inverse form) | textbook homogeneous model | O, P | 1 row | none |
| 5 | Convenience | `armand_quality`, `zivi_quality(alpha, phases)` | quality from a measured void fraction (inverse form of `armand_void_fraction`, `zivi_void_fraction`) | Armand, Zivi papers (as commonly cited) | O, P | 1 to 2 rows | none |
| 6 | Convenience | `mass_flux_from_superficial`, `quality_from_superficial(jg, jl, phases)` | users measure superficial velocities, not G and x (inverse of `superficial_*_velocity`) | textbook flow definitions | O, P | 1 row | none |
| 7 | Convenience | slice forms `*_into(&[T], &mut [T])` of the void fraction and multiplier functions | profiles along a pipe without a loop in each binding (batch form) | frequent use | P (equals the scalar function) | 1 row per group | owner decision: no allocation, so slices only; lint baseline check |
| 8 | Convenience | `segment_pressure_change(friction, hydrostatic, acceleration, length)` | one total for a pipe segment from the three existing parts (frequent use) | textbook pressure balance | P | 1 row | none |
| 9 | Sibling | `thom_void_fraction` | PLAN.md: table-based or unread methods. The reason holds until the paper is read | Thom paper; any table data has its own source terms: owner check | X unknown (SKIPPED), O | 2 rows | paper reading; owner check of data terms |
| 10 | Sibling | `beggs_brill_gradient` | PLAN.md: not in 0.1. Reason holds: it has flow regimes and inclination | Beggs and Brill paper; coefficient tables: owner check | O | 3 rows | paper reading; regime selection design |
| 11 | Sibling | `taitel_dukler_map` (flow pattern from phases and flow) | PLAN.md: flow-pattern maps not in 0.1. Reason holds: needs a result type for a pattern name | Taitel and Dukler paper | O (boundaries), P | 3 rows | an enum result type; paper reading |
| 12 | Sibling | `baker_map` | same reason as 11. Chart data: own source terms | Baker paper; chart data: owner check | O | 3 rows | digitised chart terms; owner check |
| 13 | Sibling | `thom_baroczy_table_gradient` and other table methods | PLAN.md: table-based methods not in 0.1. Reason holds: tables are data with their own terms | paper tables: owner check | none until data is cleared | 3 rows | owner check; table format in an owner-approved place |
| 14 | Adjacent | critical (choked) two-phase flow, homogeneous equilibrium model | PLAN.md: not in 0.1. Relief sizing needs it. Owner: the compressible or relief crate of the catalog (not FLUID-8) | textbook model | O | 4 rows | property derivatives; another crate |
| 15 | Adjacent | boiling and condensation heat transfer | users of the gradients want the heat transfer next. Owner: the heat-transfer crate of the catalog | papers; `fluids` is MIT but its source is not read | O | 6+ rows | another crate; research |
| 16 | Adjacent | two-phase fittings multipliers (bends, valves) | PLAN.md: fittings in two-phase flow not in 0.1. Owner: the fittings crate of the catalog | papers | O | 3 rows | another crate; research |

## Ranked list (best ratio of use to size first)

Draft specs are in docs/sverif/proposed/. Each line: what must be decided before work starts.

1. `phase_reynolds` (docs/sverif/proposed/phase_reynolds.yaml): decide the module (flow) and whether `x = 0` or `x = 1` returns 0 for the absent phase.
2. `chisholm_c_selector` (docs/sverif/proposed/chisholm_c_selector.yaml): the owner picks the laminar limit (commonly quoted values 1000 and 2000 differ) or accepts the input `threshold`.
3. `phase_gradients` (docs/sverif/proposed/phase_gradients.yaml): decide the module (gradient or chisholm) and that friction factors stay inputs (PLAN.md adjustment 2).
4. `mass_flux_from_superficial` (docs/sverif/proposed/mass_flux_from_superficial.yaml): decide the `NoValue` reason when both velocities are 0.
5. `homogeneous_quality` (docs/sverif/proposed/homogeneous_quality.yaml): decide whether a function that equals `slip_quality` with slip 1 is worth a public name.
6. `void_quality_inverses` (docs/sverif/proposed/void_quality_inverses.yaml): decide the error for Armand with alpha at or above 0.833, and whether Smith and Chisholm inverses follow.
7. Candidate 8: decide the sign convention of the three parts.
8. Candidate 7: decide the slice form against the no-allocation rule and the binding cost.
9. Candidates 9 to 13: the owner reads or clears the papers and any table data terms first; then plan a milestone.
10. Candidates 14 to 16: the owner assigns the catalog crate first; this crate adds no work.
