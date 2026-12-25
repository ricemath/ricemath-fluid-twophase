# Methods of `separated`

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Form: docs/bibliography/README.md.

## void_weighted_density

- **Calculates:** the mixture density from the void fraction.
- **Equation:** rho = alpha rho_g + (1 - alpha) rho_l.
- **Steps in the code:**
  1. Check `alpha` in [0, 1].
  2. Return `alpha rho_gas + (1 - alpha) rho_liquid`; `NoValue` when not finite.
- **Range and errors:** `alpha` in [0, 1].
- **Definition:** The mass in a volume is the sum of the gas volume share times `rho_g` and the liquid volume share times `rho_l`; the gas volume share is alpha.

## momentum_density

- **Calculates:** the density for the momentum flux of separated flow.
- **Equation:** rho' = 1 / (x^2 / (alpha rho_g) + (1 - x)^2 / ((1 - alpha) rho_l)).
- **Steps in the code:**
  1. Check `x` in [0, 1], `alpha` in the open interval (0, 1).
  2. `w = 1 - x`.
  3. Return `1 / (x x / (alpha rho_gas) + w w / ((1 - alpha) rho_liquid))`; `NoValue` when not finite.
- **Range and errors:** As checked.
- **Derivation:** The momentum flux of the two phases in a pipe is `M = rho_g alpha u_g^2 + rho_l (1 - alpha) u_l^2`. With `u_g = G x / (rho_g alpha)` and `u_l = G (1 - x) / (rho_l (1 - alpha))`: `M = G^2 (x^2 / (alpha rho_g) + (1 - x)^2 / ((1 - alpha) rho_l))`. Define `rho'` by `M = G^2 / rho'`.

## acceleration_pressure_change

- **Calculates:** the momentum flux change between two separated-flow states.
- **Equation:** dp_acc = G^2 / rho'_out - G^2 / rho'_in, in Pa for G in kg/(m^2 s).
- **Steps in the code:**
  1. Check `mass_flux` > 0, then `x_in`, `alpha_in`, `x_out`, `alpha_out`.
  2. `rho'` of each state by `momentum_density`.
  3. Return `G (G / rho'_out) - G (G / rho'_in)`; `NoValue` when not finite.
- **Range and errors:** As checked. Error: `InvalidInput` names the first bad input.
- **Derivation:** In a pipe of constant area with no friction and no gravity, the momentum balance is `p_in + M_in = p_out + M_out`. Hence the pressure change due to the momentum flux is `M_out - M_in`, and `M = G^2 / rho'` (derived in `momentum_density`). The function returns `M_out - M_in`.

## homogeneous_acceleration_pressure_change

- **Calculates:** the momentum flux change between two homogeneous states.
- **Equation:** dp_acc = G^2 / rho_h,out - G^2 / rho_h,in.
- **Steps in the code:**
  1. Check `mass_flux` > 0, `x_in`, `x_out` in [0, 1].
  2. `rho_h` of each state by `homogeneous_density`.
  3. Return `G (G / rho_out) - G (G / rho_in)`; `NoValue` when not finite.
- **Range and errors:** As checked.
- **Derivation:** As `acceleration_pressure_change`, with the momentum flux `M = G^2 / rho_h` of a mixture at one speed (`alpha` from `homogeneous_void_fraction` makes `rho'` equal to `rho_h`).

## hydrostatic_gradient

- **Calculates:** the gravity pressure gradient of the mixture.
- **Equation:** dp/dz = (alpha rho_g + (1 - alpha) rho_l) g sin(theta); Pa/m for rho in kg/m^3, g in m/s^2.
- **Steps in the code:**
  1. Check `alpha` in [0, 1], `g` > 0, `sin_angle` in [-1, 1].
  2. Return `(alpha rho_gas + (1 - alpha) rho_liquid) g sin_angle`; `NoValue` when not finite.
- **Range and errors:** As checked.
- **Derivation:** The hydrostatic gradient of a fluid of density rho in a pipe at angle theta is `rho g sin(theta)`. The density is `void_weighted_density`.

## gas_velocity

- **Calculates:** the actual gas velocity.
- **Equation:** u_g = G x / (rho_g alpha), in m/s.
- **Steps in the code:**
  1. Check `x` in [0, 1], `alpha` in (0, 1), `mass_flux` >= 0.
  2. Return `G x / (rho_gas alpha)`; `NoValue` when not finite.
- **Range and errors:** As checked.
- **Derivation:** The gas mass flow is `G x A = rho_g alpha A u_g`. Solve for `u_g`.

## liquid_velocity

- **Calculates:** the actual liquid velocity.
- **Equation:** u_l = G (1 - x) / (rho_l (1 - alpha)), in m/s.
- **Steps in the code:**
  1. Check `x` in [0, 1], `alpha` in (0, 1), `mass_flux` >= 0.
  2. Return `G (1 - x) / (rho_liquid (1 - alpha))`; `NoValue` when not finite.
- **Range and errors:** As checked.
- **Derivation:** The liquid mass flow is `G (1 - x) A = rho_l (1 - alpha) A u_l`. Solve for `u_l`.
