# Methods of `basic`

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Form: docs/bibliography/README.md.

## slip_void_fraction

- **Calculates:** the gas area share (void fraction) from the quality and the slip ratio.
- **Equation:** alpha = x rho_l / (x rho_l + S (1 - x) rho_g). alpha and x have no unit; S = u_g / u_l has no unit; rho in kg/m^3 or any one unit.
- **Steps in the code:**
  1. Check `x` finite in [0, 1], then `slip` finite and > 0.
  2. `a = x * rho_liquid`.
  3. Return `a / (a + slip * (1 - x) * rho_gas)`.
- **Range and errors:** `x` in [0, 1]; `slip` > 0. Error: `InvalidInput` with the name `x` or `slip`.
- **Derivation:** Start from the mass balance of each phase in a pipe of area A with mass flux G: gas mass flow `G x A = rho_g alpha A u_g` and liquid mass flow `G (1 - x) A = rho_l (1 - alpha) A u_l`. Divide the first by the second: `x / (1 - x) = (rho_g alpha u_g) / (rho_l (1 - alpha) u_l)`. With `S = u_g / u_l`: `x rho_l (1 - alpha) = (1 - x) rho_g S alpha`. Solve for alpha: `alpha (x rho_l + S (1 - x) rho_g) = x rho_l`, which is the equation above.

## homogeneous_void_fraction

- **Calculates:** the gas area share when both phases move at one speed.
- **Equation:** alpha = x rho_l / (x rho_l + (1 - x) rho_g) (S = 1). No unit.
- **Steps in the code:**
  1. Check `x` finite in [0, 1].
  2. `a = x * rho_liquid`.
  3. Return `a / (a + (1 - x) * rho_gas)`.
- **Range and errors:** `x` in [0, 1]. Error: `InvalidInput` named `x`.
- **Derivation:** Take the equation of `slip_void_fraction` (derived in its section from the mass balance of each phase) and set `S = u_g / u_l = 1`. Then `alpha = x rho_l / (x rho_l + (1 - x) rho_g)`.

## homogeneous_density

- **Calculates:** the density of a mixture whose phases move at one speed.
- **Equation:** rho_h = 1 / (x / rho_g + (1 - x) / rho_l), in the unit of rho. Coded as rho_g / (x + (1 - x) rho_g / rho_l).
- **Steps in the code:**
  1. Check `x` finite in [0, 1].
  2. Return `rho_gas / (x + (1 - x) * (rho_gas / rho_liquid))`.
- **Range and errors:** `x` in [0, 1]. Error: `InvalidInput` named `x`. The ratio rho_g / rho_l is below 1, so the form cannot overflow.
- **Derivation:** One kilogram of mixture holds `x` kg of gas and `(1 - x)` kg of liquid. The volume is `x / rho_g + (1 - x) / rho_l` (mass over density for each phase, volumes add). The density is mass over volume: `rho_h = 1 / (x / rho_g + (1 - x) / rho_l)`. Multiply the numerator and the denominator by `rho_g` to get the coded form.

## mcadams_viscosity

- **Calculates:** the mixture viscosity of the McAdams model.
- **Equation:** mu_h = 1 / (x / mu_g + (1 - x) / mu_l), in the unit of mu (for example Pa s). Coded as mu_g / (x + (1 - x) mu_g / mu_l).
- **Steps in the code:**
  1. Check `x` finite in [0, 1].
  2. Return `mu_gas / (x + (1 - x) * (mu_gas / mu_liquid))`.
- **Range and errors:** `x` in [0, 1]. Error: `InvalidInput` named `x`.
- **Definition:** The mixture viscosity is defined by the mixing rule that its reciprocal is the mass-weighted mean of the reciprocals: `1 / mu_h = x / mu_g + (1 - x) / mu_l`, the same form as the homogeneous specific volume `1 / rho_h = x / rho_g + (1 - x) / rho_l`. Multiply by `mu_g` and invert: `mu_h = mu_g / (x + (1 - x) mu_g / mu_l)`, the coded form. Limits: `x = 0` gives `mu_g / (mu_g / mu_l) = mu_l`; `x = 1` gives `mu_g`. Between them `mu_h` lies between `mu_l` and `mu_g`. A choice of mixing rule, not a result of an equation.

## lockhart_martinelli_xtt

- **Calculates:** the Lockhart-Martinelli parameter for turbulent liquid and turbulent gas.
- **Equation:** Xtt = ((1 - x) / x)^0.9 (rho_g / rho_l)^0.5 (mu_l / mu_g)^0.1. No unit.
- **Steps in the code:**
  1. Check `x` finite in [0, 1].
  2. `q = ((1 - x) / x)^0.9`; `d = sqrt(rho_gas / rho_liquid)`; `v = (mu_liquid / mu_gas)^0.1`.
  3. Return `q d v`; `NoValue` when it is not finite (x = 0).
- **Range and errors:** `x` in (0, 1] for a value. Error: `InvalidInput` named `x`; `NoValue` at `x = 0` and when the value is above the largest value of the type.
- **Derivation:** Define `Xtt^2 = (dp/dz)_l / (dp/dz)_g`, with each gradient for its phase flowing alone in the pipe. Start from the friction gradient `f G_k^2 / (2 D rho_k)` of a phase k with mass flux `G_l = G (1 - x)` and `G_g = G x`, and the turbulent friction factor `f_k = C Re_k^(-0.2)`, `Re_k = G_k D / mu_k`, with the same C for both phases. Then `f_k G_k^2 / rho_k` is proportional to `G_k^1.8 mu_k^0.2 / rho_k`. The ratio is `Xtt^2 = ((1 - x) / x)^1.8 (rho_g / rho_l) (mu_l / mu_g)^0.2`. The square root is the equation above. The exponent 0.2 is the stated assumption.
