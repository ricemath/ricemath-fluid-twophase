# Methods of `void_drift`

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Form: docs/bibliography/README.md.

All six functions end in the private helper `drift_fraction`: with `w = 1 - x`, it returns `value(x / (c0 (x + w rho_gas / rho_liquid) + rho_gas vgj / mass_flux))`, and `NoValue` when the result is not finite. This is the drift-flux form `alpha = (x / rho_g) / (C0 (x / rho_g + (1 - x) / rho_l) + v_gj / G)` multiplied through by `rho_g`. The unit of each input is: `x` no unit, densities kg/m^3, `mass_flux` kg/(m^2 s), `sigma` N/m, `g` m/s^2, `diameter` m, `vgj` m/s. The result has no unit.

## drift_flux_void_fraction

- **Calculates:** the void fraction (gas share of the flow area) of the drift-flux model for a given distribution parameter and drift velocity.
- **Equation:** alpha = x / (C0 (x + (1 - x) rho_g / rho_l) + rho_g v_gj / G). No unit.
- **Steps in the code:**
  1. Check `x` finite in [0, 1], `mass_flux` finite and > 0, `c0` finite and >= 1 (`check_between(c0, 1, f64::MAX)`), `drift_velocity` finite and >= 0, in this order.
  2. Call `drift_fraction` with the four values.
- **Range and errors:** As in step 1. Error: `InvalidInput` with the name of the first bad input; `NoValue` for a result that is not finite. No range of the source data is checked.
- **Derivation:** The definition of the distribution parameter `C0` and the drift velocity `v_gj` is: the mean gas speed `u_g = j_g / alpha = C0 j + v_gj`, with total volume flux `j = G (x / rho_g + (1 - x) / rho_l)` and gas volume flux `j_g = G x / rho_g`. Solve for alpha: `alpha = j_g / (C0 j + v_gj) = (G x / rho_g) / (C0 G (x / rho_g + (1 - x) / rho_l) + v_gj)`. Multiply numerator and denominator by `rho_g / G`: `alpha = x / (C0 (x + (1 - x) rho_g / rho_l) + rho_g v_gj / G)`, the coded form.

## rouhani_axelsson_void_fraction

- **Calculates:** the void fraction by the Rouhani-Axelsson correlation in the form of Steiner.
- **Equation:** C0 = 1 + 0.12 (1 - x); v_gj = 1.18 (1 - x) (g sigma (rho_l - rho_g) / rho_l^2)^(1/4); alpha by the drift-flux form. No unit.
- **Steps in the code:**
  1. Check `x` in [0, 1], then `sigma`, `mass_flux`, `g` finite and > 0.
  2. `c0 = 1 + 0.12 w`; `vgj = 1.18 w sqrt(sqrt(g sigma ((rho_l - rho_g) / rho_l) / rho_l))` (two square roots, so no overflow of the product in `f32`).
  3. Call `drift_fraction`.
- **Range and errors:** As in step 1. Error: `InvalidInput`; `NoValue`. No range of the source data is checked.
- **Source:** Rouhani and Axelsson (1970) and the form of Steiner (VDI Heat Atlas, 1993), as the spec cites them. Nobody read them.

## gregory_scott_void_fraction

- **Calculates:** the void fraction of the drift-flux form with a fixed C0 and no drift.
- **Equation:** alpha = x / (1.19 (x + (1 - x) rho_g / rho_l)). No unit.
- **Steps in the code:**
  1. Check `x` in [0, 1].
  2. Call `drift_fraction` with `mass_flux = 1`, `c0 = 1.19`, `vgj = 0` (the drift term is zero, so any positive mass flux gives the same result).
- **Range and errors:** `x` in [0, 1]. Error: `InvalidInput`; `NoValue`.
- **Source:** The number 1.19 is named for Gregory and Scott in the doc comment. The spec of this module names no source for it; no work was read.

## nicklin_wilkes_davidson_void_fraction

- **Calculates:** the void fraction of the drift-flux form with C0 = 1.2 and a drift velocity from the pipe diameter.
- **Equation:** v_gj = 0.35 sqrt(g D); C0 = 1.2; alpha by the drift-flux form. No unit.
- **Steps in the code:**
  1. Check `x` in [0, 1], then `mass_flux`, `diameter`, `g` finite and > 0.
  2. `vgj = 0.35 sqrt(g D)`.
  3. Call `drift_fraction` with `c0 = 1.2`.
- **Range and errors:** As in step 1. Error: `InvalidInput`; `NoValue`. The doc comment says the form is for vertical flow; the code checks no flow direction.
- **Source:** The numbers are named for Nicklin, Wilkes and Davidson in the doc comment. The spec of this module names no source for them; no work was read.

## dix_void_fraction

- **Calculates:** the void fraction of the drift-flux form with the distribution parameter of Dix.
- **Equation:** beta = x / (x + (1 - x) rho_g / rho_l); b = (rho_g / rho_l)^0.1; C0 = beta + beta^(1 - b) (1 - beta)^b; v_gj = 2.9 (g sigma (rho_l - rho_g) / rho_l^2)^(1/4). No unit.
- **Steps in the code:**
  1. Check `x` in [0, 1], then `sigma`, `mass_flux`, `g` finite and > 0.
  2. `ratio = rho_g / rho_l`; `denominator = x + w ratio`; `beta = x / denominator`; `1 - beta` is computed as `w ratio / denominator` (no cancellation near beta = 1).
  3. `b = ratio^0.1`; `c0 = beta + beta^(1 - b) (1 - beta)^b` with `powf`.
  4. `vgj = 2.9 drift_scale` (the fourth root of the equation above); call `drift_fraction`.
- **Range and errors:** As in step 1. Error: `InvalidInput`; `NoValue`. No range of the source data is checked.
- **Source:** The numbers are named for Dix in the doc comment. The spec of this module names no source for them; no work was read.

## rouhani_axelsson_2_void_fraction

- **Calculates:** the void fraction of the second Rouhani-Axelsson form, with C0 that depends on diameter and mass flux.
- **Equation:** C0 = 1 + 0.2 (1 - x) (g D)^(1/4) (rho_l / G)^(1/2); v_gj = 1.18 (1 - x) (g sigma (rho_l - rho_g) / rho_l^2)^(1/4). No unit.
- **Steps in the code:**
  1. Check `x` in [0, 1], then `sigma`, `mass_flux`, `diameter`, `g` finite and > 0.
  2. `c0 = 1 + 0.2 w sqrt(sqrt(g D)) sqrt(rho_l / G)`; `vgj = 1.18 w drift_scale`.
  3. Call `drift_fraction`.
- **Range and errors:** As in step 1. Error: `InvalidInput`; `NoValue`.
- **Source:** The form is named for Rouhani and Axelsson in the doc comment. The spec of this module cites their paper (1970) for the first form only; no work was read for this form.
