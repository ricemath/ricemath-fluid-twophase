# Methods of `critical_fittings`

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Form: docs/bibliography/README.md.

## critical_pressure_ratio_leung

- **Calculates:** the Leung critical pressure ratio r = p_c / p0 for an omega w.
- **Equation:** r is the root in (0, 1) of r^2 + (w^2 - 2 w)(1 - r)^2 + 2 w^2 ln r + 2 w^2 (1 - r) = 0. No unit.
- **Steps in the code:**
  1. Check `w` finite and > 0.
  2. Set the bracket lo = 0, hi = 1.
  3. Repeat at most 200 times: `mid = (lo + hi) / 2`; stop when `mid <= lo` or `mid >= hi`; if the residual at mid is < 0 set lo = mid, else hi = mid.
  4. Return `(lo + hi) / 2`; `NoValue` when not finite.
- **Range and errors:** `w > 0`. Stop rule: the bracket cannot shrink in the type, or 200 steps. Error: `InvalidInput` named `w`; `NoValue`.
- **Derivation:** The model is homogeneous equilibrium flow with `v / v0 = w (p0 / p - 1) + 1`. With `r = p / p0` the energy equation is `G^2 v^2 / 2 = integral of v dp from p to p0 = p0 v0 ((1 - w)(1 - r) - w ln r)`. Choking is `G^2 = -dp / dv`: from `dv / dp = -v0 w p0 / p^2` it follows `G^2 = p0 r^2 / (w v0)`. Since `v = v0 (w + (1 - w) r) / r`, `G^2 v^2 / 2 = p0 v0 (w + (1 - w) r)^2 / (2 w)`. Equate the two and multiply by `2 w`: `(w + (1 - w) r)^2 = 2 w (1 - w)(1 - r) - 2 w^2 ln r`. Move all to one side: `F(r) = (1 - w)^2 r^2 + 4 w (1 - w) r + 3 w^2 - 2 w + 2 w^2 ln r = 0`. Expanding `r^2 + (w^2 - 2 w)(1 - r)^2 + 2 w^2 ln r + 2 w^2 (1 - r)` gives the same `F`, which is the coded residual. One root in (0, 1): `F(r) -> -infinity` for `r -> 0` (the term `2 w^2 ln r`), and `F(1) = 1 > 0`. Also `F'(r) = 2 (1 - w)^2 r + 4 w (1 - w) + 2 w^2 / r = 2 ((1 - w) r + w)^2 / r`, which is positive on (0, 1) (the factor `(1 - w) r + w` is zero only at `r = w / (w - 1) > 1`, for `w > 1`). So `F` rises strictly, has exactly one root, and the bisection (residual < 0 moves `lo` up) finds it.

## critical_mass_flux_leung

- **Calculates:** the Leung critical mass flux.
- **Equation:** G = r sqrt(p0 rho0 / w), r from `critical_pressure_ratio_leung`. p0 in Pa, rho0 in kg/m^3, G in kg/(m^2 s).
- **Steps in the code:**
  1. Check `w`, `p0`, `rho0` finite and > 0.
  2. `r = critical_pressure_ratio_leung(w)`.
  3. Return `r sqrt(p0 rho0 / w)`; `NoValue` when not finite.
- **Range and errors:** All inputs > 0. Error: `InvalidInput`; `NoValue`.
- **Derivation:** From the choking condition derived in `critical_pressure_ratio_leung`, `G^2 = -dp / dv = p0 r^2 / (w v0)`. With `rho0 = 1 / v0` this is `G = r sqrt(p0 rho0 / w)`, with `r` the root of that section.

## critical_slip_ratio_fauske

- **Calculates:** the Fauske critical slip ratio.
- **Equation:** S = (rho_l / rho_g)^(1/2). No unit.
- **Steps in the code:**
  1. Check `rho_liquid`, `rho_gas` finite and > 0 and `rho_liquid >= rho_gas`.
  2. Return `sqrt(rho_liquid / rho_gas)`; `NoValue` when not finite.
- **Range and errors:** Densities > 0, `rho_liquid >= rho_gas`. Error: `InvalidInput` (the name `rho_gas` for the order).
- **Derivation:** Take separated flow with `S = u_g / u_l`. Continuity of each phase gives `alpha = x v_g / D` with `D = x v_g + (1 - x) S v_l` (this is the slip form of `slip_void_fraction`, `v = 1 / rho`). The momentum flux per area is `G^2 (x^2 v_g / alpha + (1 - x)^2 v_l / (1 - alpha))`. With `1 - alpha = S (1 - x) v_l / D` this is `G^2 D (x + (1 - x) / S) = G^2 v_m`, `v_m = (1 / S)(1 + x (S - 1))(x v_g + (1 - x) S v_l)`. For constant `x`, write `a = x v_g`, `b = (1 - x) v_l`: `v_m = a x + a (1 - x) / S + b x S + b (1 - x)`. Then `d v_m / dS = b x - a (1 - x) / S^2`, zero at `S^2 = a (1 - x) / (b x) = v_g / v_l`, and `d^2 v_m / dS^2 > 0`, so this is the minimum of the momentum flux. The result does not depend on `x`: `S = sqrt(v_g / v_l) = sqrt(rho_l / rho_g)`. The choice of the minimum as the choking condition is the model of the method.

## critical_slip_ratio_moody

- **Calculates:** the Moody critical slip ratio.
- **Equation:** S = (rho_l / rho_g)^(1/3). No unit.
- **Steps in the code:**
  1. Check as `critical_slip_ratio_fauske`.
  2. Return `(rho_liquid / rho_gas)^(1/3)` with the exponent `1 / 3.0`; `NoValue` when not finite.
- **Range and errors:** As `critical_slip_ratio_fauske`.
- **Derivation:** Same flow and `alpha` as `critical_slip_ratio_fauske`. The kinetic energy flux is `G^3 v_e^2 / 2` with `v_e^2 = (x v_g + (1 - x) S v_l)^2 (x + (1 - x) / S^2)`. Write `a = x v_g`, `b = (1 - x) v_l`. Then `d v_e^2 / dS = 2 (a + b S) [b x + b (1 - x) / S^2] - 2 (1 - x)(a + b S)^2 / S^3 = 2 (a + b S) [b x - (1 - x) a / S^3]`. The first factor is positive, so the derivative is zero at `S^3 = (1 - x) a / (b x) = v_g / v_l`; it is negative below and positive above, so this is the minimum. `S = (v_g / v_l)^(1/3) = (rho_l / rho_g)^(1/3)`, independent of `x`. The model assumes no entrainment and no wall friction; minimising the energy flux is the model choice.

## fitting_multiplier_homogeneous

- **Calculates:** the homogeneous two-phase multiplier of a fitting loss.
- **Equation:** phi^2 = 1 + x (rho_l / rho_g - 1). No unit.
- **Steps in the code:**
  1. Check `x` in [0, 1], then the densities as `critical_slip_ratio_fauske`.
  2. Return `1 + x (rho_liquid / rho_gas - 1)`; `NoValue` when not finite.
- **Range and errors:** As checked. Error: `InvalidInput`; `NoValue`.
- **Derivation:** Start from a fitting loss `dp = K G^2 / (2 rho)` with a loss coefficient K that does not change with the fluid. For the liquid alone the density is `rho_l`. For the homogeneous mixture the density is `rho_h = 1 / (x / rho_g + (1 - x) / rho_l)` (derived in `homogeneous_density`). The ratio is `dp_tp / dp_lo = rho_l / rho_h = rho_l (x / rho_g + (1 - x) / rho_l) = 1 + x (rho_l / rho_g - 1)`. The stated assumption is a constant K and equal mass flux.

## fitting_multiplier_chisholm

- **Calculates:** the Chisholm B-form multiplier of a fitting loss.
- **Equation:** phi^2 = 1 + (rho_l / rho_g - 1)(B x (1 - x) + x^2). No unit.
- **Steps in the code:**
  1. Check `x` in [0, 1], the densities, and `b` in [0, f64::MAX].
  2. Return the equation above; `NoValue` when not finite.
- **Range and errors:** As checked. Error: `InvalidInput`; `NoValue`.
- **Source:** The spec names the "Chisholm B-form" with no author, year or locator, so no work is registered for it. No source was read.
