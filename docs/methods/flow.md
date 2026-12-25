# Methods of `flow`

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Form: docs/bibliography/README.md.

## drift_flux_quality

- **Calculates:** the quality from a drift-flux void fraction.
- **Equation:** x = alpha (C0 q + d) / (1 - alpha C0 p), q = rho_g / rho_l, p = (rho_l - rho_g) / rho_l, d = rho_g v_gj / G. No unit.
- **Steps in the code:**
  1. Check `alpha` in [0, 1], `mass_flux` > 0, `c0` >= 1, `drift_velocity` >= 0.
  2. Form q, p and d; `denominator = 1 - alpha C0 p`.
  3. Return `NoValue` when `denominator <= 0`.
  4. `x = alpha (C0 q + d) / denominator`; `NoValue` when `x` is not finite or `x > 1`; else return it.
- **Range and errors:** As checked. Error: `InvalidInput`; `NoValue` when no quality in [0, 1] gives the void fraction.
- **Derivation:** Start from the drift-flux relation for the gas velocity `u_g = C0 j + v_gj` with `j = j_g + j_l` the total superficial velocity and `alpha = j_g / u_g`, and from `j_g = G x / rho_g`, `j = G (x / rho_g + (1 - x) / rho_l)`. Then `alpha C0 (x / rho_g + (1 - x) / rho_l) + alpha v_gj / G = x / rho_g`. Multiply by `rho_g`: `alpha C0 (x + (1 - x) q) + alpha d = x`. With `1 - q = p`: `x (1 - alpha C0 p) = alpha (C0 q + d)`. Solve for x. The relation `u_g = C0 j + v_gj` is the stated starting equation (the drift-flux model).

## total_superficial_velocity

- **Calculates:** the total volume flow per unit pipe area.
- **Equation:** j = G x / rho_g + G (1 - x) / rho_l, in m/s for G in kg/(m^2 s) and rho in kg/m^3.
- **Steps in the code:**
  1. Check `x` in [0, 1], `mass_flux` >= 0.
  2. Return `G x / rho_gas + G (1 - x) / rho_liquid`; `NoValue` when not finite.
- **Range and errors:** As checked.
- **Definition:** The total superficial velocity is the sum of the two volume flows per unit area; each is mass flow over density.

## superficial_gas_velocity

- **Calculates:** the gas volume flow per unit pipe area.
- **Equation:** j_g = G x / rho_g.
- **Steps in the code:**
  1. Check `x` in [0, 1], `mass_flux` >= 0.
  2. Return `G x / rho_gas`; `NoValue` when not finite.
- **Range and errors:** As checked.
- **Definition:** The superficial gas velocity is the gas mass flux over the gas density.

## superficial_liquid_velocity

- **Calculates:** the liquid volume flow per unit pipe area.
- **Equation:** j_l = G (1 - x) / rho_l.
- **Steps in the code:**
  1. Check `x` in [0, 1], `mass_flux` >= 0.
  2. Return `G (1 - x) / rho_liquid`; `NoValue` when not finite.
- **Range and errors:** As checked.
- **Definition:** The superficial liquid velocity is the liquid mass flux over the liquid density.

## equilibrium_quality

- **Calculates:** the equilibrium quality from enthalpies.
- **Equation:** x = (h - h_l) / (h_g - h_l), enthalpies in one unit (for example J/kg). No unit.
- **Steps in the code:**
  1. Check the three enthalpies finite, then `h_gas > h_liquid`.
  2. Return `(h - h_l) / (h_g - h_l)`; not clamped; `NoValue` when not finite.
- **Range and errors:** `h_gas > h_liquid`. Error: `InvalidInput` (the name `h_gas` for the order). A subcooled liquid gives x < 0; a superheated gas gives x > 1.
- **Definition:** The equilibrium quality is defined by the linear mixing of saturated enthalpies: `h = (1 - x) h_l + x h_g`. Solving for x gives the equation above.

## slip_quality

- **Calculates:** the quality from the void fraction and the slip ratio.
- **Equation:** x = a / (a + (1 - alpha) rho_l), a = alpha S rho_g. No unit.
- **Steps in the code:**
  1. Check `alpha` in [0, 1], `slip` > 0.
  2. `a = alpha * slip * rho_gas`.
  3. Return `a / (a + (1 - alpha) rho_liquid)`; `NoValue` when not finite.
- **Range and errors:** As checked.
- **Derivation:** Start from `x rho_l (1 - alpha) = (1 - x) rho_g S alpha` (the mass balance derived in `slip_void_fraction`). Then `x (rho_l (1 - alpha) + rho_g S alpha) = rho_g S alpha`. With `a = alpha S rho_g`: `x = a / (a + (1 - alpha) rho_l)`.

## slip_ratio

- **Calculates:** the slip ratio from the quality and the void fraction.
- **Equation:** S = (x (1 - alpha)) / ((1 - x) alpha) (rho_l / rho_g). No unit.
- **Steps in the code:**
  1. Check `x` and `alpha` finite in the open interval (0, 1).
  2. Return the equation above; `NoValue` when not finite.
- **Range and errors:** `x` and `alpha` strictly between 0 and 1.
- **Derivation:** Start from `x rho_l (1 - alpha) = (1 - x) rho_g S alpha` (derived in `slip_void_fraction`). Solve for S.
