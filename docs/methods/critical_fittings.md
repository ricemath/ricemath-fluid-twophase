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
- **Source:** The equation is the form of Leung (1986) as commonly quoted; the paper was not read here. The bisection is the code's own.

## critical_mass_flux_leung

- **Calculates:** the Leung critical mass flux.
- **Equation:** G = r sqrt(p0 rho0 / w), r from `critical_pressure_ratio_leung`. p0 in Pa, rho0 in kg/m^3, G in kg/(m^2 s).
- **Steps in the code:**
  1. Check `w`, `p0`, `rho0` finite and > 0.
  2. `r = critical_pressure_ratio_leung(w)`.
  3. Return `r sqrt(p0 rho0 / w)`; `NoValue` when not finite.
- **Range and errors:** All inputs > 0. Error: `InvalidInput`; `NoValue`.
- **Source:** The form of Leung (1986) as commonly quoted; nobody read the paper.

## critical_slip_ratio_fauske

- **Calculates:** the Fauske critical slip ratio.
- **Equation:** S = (rho_l / rho_g)^(1/2). No unit.
- **Steps in the code:**
  1. Check `rho_liquid`, `rho_gas` finite and > 0 and `rho_liquid >= rho_gas`.
  2. Return `sqrt(rho_liquid / rho_gas)`; `NoValue` when not finite.
- **Range and errors:** Densities > 0, `rho_liquid >= rho_gas`. Error: `InvalidInput` (the name `rho_gas` for the order).
- **Source:** The form of Fauske (1962) as commonly quoted; nobody read the report.

## critical_slip_ratio_moody

- **Calculates:** the Moody critical slip ratio.
- **Equation:** S = (rho_l / rho_g)^(1/3). No unit.
- **Steps in the code:**
  1. Check as `critical_slip_ratio_fauske`.
  2. Return `(rho_liquid / rho_gas)^(1/3)` with the exponent `1 / 3.0`; `NoValue` when not finite.
- **Range and errors:** As `critical_slip_ratio_fauske`.
- **Source:** The form of Moody (1965) as commonly quoted; nobody read the paper.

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
