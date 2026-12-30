# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| fluids (`homogeneous`, `Zivi`, `Smith`, `Chisholm_voidage`, `Armand`, `Lockhart_Martinelli_Xtt`, `gas_liquid_viscosity`, `Steiner`, `Muller_Steinhagen_Heck`, `friction_factor`; `Friedel` called and not used) | 1.3.1 | MIT | documentation only | route X values: the functions were CALLED from the owner's oracle environment (function signatures listed, no docstring or source read); the source was NOT read |
| The papers and books cited in `spec/*.yaml` | as published | papers and books (cite, no text copied) | text | named as the sources of the relations; not read for the seed (`read: none`) |
<!-- parts -->

The Rust code is written new from the mathematical relations (the homogeneous model, the void fraction
from a slip ratio, the drift-flux model, the Lockhart-Martinelli and Chisholm relations, the Friedel and
Muller-Steinhagen-Heck correlations, the separated-flow definitions) as they are commonly quoted. No
upstream code is ported. The stable forms of the stub docs (Smith's ratio multiplied by `x`, the gradient
`dp_l + C sqrt(dp_l) sqrt(dp_g) + dp_g`, Friedel's `(mu_l - mu_g) / mu_l`, the ratio forms of the
homogeneous model) were derived in the seed session from these relations and checked against the oracle.

The Python package `fluids` (MIT, named by the plan as a source): its functions were called for values
only, to compute route X of the fixtures. No `fluids` source was read, translated or copied, and a row does
not read it. Where `fluids` has no matching relation, route X is numpy of the textbook form. Its `Friedel`
function gave values about 0.3 % away from the commonly quoted form with the same friction factors; it is
not used as a route (`PLAN.md`, adjustment 3).

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, or the source of `fluids`, while writing this repository. Nothing was downloaded.

## Citation table

The specifications record these sources with `read: none`. No paper or book text was read, and the locators are
`missing`. They are recorded attributions of commonly quoted forms, not claims that the original publications
were checked. The specs also record `fluids` 1.3.1 (MIT) as `read: none`, with the locator "route X values only
(called for values; its source was not read)".

| Recorded source | Relation | Spec | Read |
|---|---|---|---|
| Lockhart and Martinelli (1949); McAdams and others (1942) | Xtt, frictional gradient; mixture viscosity | [basic](spec/basic.yaml), [chisholm](spec/chisholm.yaml) | none |
| Zivi (1964); Chisholm (1973); Smith (1969); Armand (1946); Butterworth (1975) | Slip and void fraction correlations | [void_slip](spec/void_slip.yaml) | none |
| Zuber and Findlay (1965); Rouhani and Axelsson (1970); Steiner, VDI Heat Atlas (1993) | Drift-flux and Rouhani-Axelsson forms | [void_drift](spec/void_drift.yaml) | none |
| Chisholm (1967) | Lockhart-Martinelli multipliers | [chisholm](spec/chisholm.yaml) | none |
| Friedel (1979) | Liquid-only friction multiplier | [friedel](spec/friedel.yaml) | none |
| Muller-Steinhagen and Heck (1986) | Frictional pressure gradient | [gradient](spec/gradient.yaml) | none |
| Collier and Thome, Convective Boiling and Condensation | Separated-flow and flow definitions | [separated](spec/separated.yaml), [flow](spec/flow.yaml) | none |
| Thom (1964), *Int. J. Heat Mass Transfer* | Thom slip-factor void fraction (analytical form; no table copied) | `boiling_condensation` (planned; papers and books, cite only, no GPL/CeCILL code) | none |
| Thom, Walker, Fallon and Reising (1965), *Proc. Inst. Mech. Eng.* | Thom subcooled/nucleate boiling superheat correlation | `boiling_condensation` (planned; papers and books, cite only, no GPL/CeCILL code) | none |
| Cooper (1984), *Advances in Heat Transfer* | Cooper reduced-pressure nucleate pool boiling heat transfer coefficient | `boiling_condensation` (planned; papers and books, cite only, no GPL/CeCILL code) | none |
| Chen (1966), *Ind. Eng. Chem. Process Des. Dev.* (curve fits via Collier and Thome) | Chen convective boiling enhancement factor F and suppression factor S | `boiling_condensation` (planned; papers and books, cite only, no GPL/CeCILL code) | none |
| Nusselt (1916), *Z. Ver. Dtsch. Ing.* | Nusselt laminar film condensation on a vertical plate | `boiling_condensation` (planned; papers and books, cite only, no GPL/CeCILL code) | none |
| Shah (1979), *Int. J. Heat Mass Transfer* | Shah in-tube film condensation heat transfer coefficient | `boiling_condensation` (planned; papers and books, cite only, no GPL/CeCILL code) | none |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
