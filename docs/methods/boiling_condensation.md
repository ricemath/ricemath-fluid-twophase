# Methods of `boiling_condensation`

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Form: docs/bibliography/README.md.

## thom_void_fraction

- **Calculates:** the Thom void fraction from the quality and a factor gamma.
- **Equation:** alpha = gamma x / (1 + x (gamma - 1)). gamma = rho_l / (S rho_g) has no unit. Coded as gamma x / (1 + x (gamma - 1)).
- **Steps in the code:**
  1. Check `x` finite in [0, 1], then `gamma` finite and > 0.
  2. Return `gamma * x / (1 + x * (gamma - 1))`; `NoValue` when it is not finite.
- **Range and errors:** `x` in [0, 1]; `gamma` > 0. Error: `InvalidInput` named `x` or `gamma`; `NoValue`. The doc comment calls `gamma` the Thom slip factor; the equation below holds when `gamma = rho_l / (S rho_g)`.
- **Derivation:** Start from `alpha = x rho_l / (x rho_l + S (1 - x) rho_g)` (derived in `slip_void_fraction`). Divide the numerator and the denominator by `S rho_g` and write `gamma = rho_l / (S rho_g)`: `alpha = gamma x / (gamma x + 1 - x) = gamma x / (1 + x (gamma - 1))`. The function takes `gamma` as an input and does not compute it. Which value of S or gamma Thom (1964) gives is not stated here; that source was not read.

## thom_boiling_superheat

- **Calculates:** the wall superheat of nucleate boiling of water (Thom and others).
- **Equation:** dT = 0.02265 sqrt(q) exp(-p / 8.7e6). q in W/m^2, p in Pa, dT in K.
- **Steps in the code:**
  1. Check `heat_flux` and `pressure` finite and >= 0.
  2. Return `0.02265 * sqrt(heat_flux) * exp(-pressure / 8.7e6)`; `NoValue` when not finite.
- **Range and errors:** Both inputs >= 0. The published range is not checked. Error: `InvalidInput`; `NoValue`.
- **Source:** The two constants are fitted to data of water. They cannot be derived. The spec cites Thom and others (1965); nobody read it.

## cooper_pool_boiling_htc

- **Calculates:** the Cooper nucleate pool boiling heat transfer coefficient.
- **Equation:** h = 55 p_r^(0.12 - 0.2 log10(R)) (-log10 p_r)^(-0.55) M^(-0.5) q^0.67. p_r reduced pressure, R roughness in micrometre, M molar mass, q in W/m^2; h in W/(m^2 K).
- **Steps in the code:**
  1. Check `p_r` finite in the open interval (0, 1), then `roughness_um`, `molar_mass`, `heat_flux` finite and > 0.
  2. `exponent = 0.12 - 0.2 log10(roughness_um)`.
  3. Return `55 p_r^exponent (-log10 p_r)^(-0.55) M^(-0.5) q^0.67`; `NoValue` when not finite.
- **Range and errors:** `p_r` in the open interval (0, 1); the published range is not checked. Error: `InvalidInput`; `NoValue`.
- **Source:** A fitted correlation; its coefficients cannot be derived. The spec cites Cooper (1984); nobody read it.

## chen_enhancement_factor

- **Calculates:** the Chen factor F of the convective boiling contribution.
- **Equation:** F = 1 if 1/X_tt <= 0.1, else F = 2.35 (1/X_tt + 0.213)^0.736. No unit.
- **Steps in the code:**
  1. Check `x_tt` finite and > 0.
  2. `inverse = 1 / x_tt`; return 1 when `inverse <= 0.1`.
  3. Else return `2.35 (inverse + 0.213)^0.736`; `NoValue` when not finite.
- **Range and errors:** `x_tt` > 0. The published range is not checked.
- **Source:** A fitted correlation; its coefficients cannot be derived. The spec cites Chen (1966); nobody read it.

## chen_suppression_factor

- **Calculates:** the Chen factor S of the nucleate boiling contribution.
- **Equation:** S = 1 / (1 + 2.53e-6 Re_tp^1.17). No unit.
- **Steps in the code:**
  1. Check `re_tp` finite and >= 0.
  2. Return `1 / (1 + 2.53e-6 re_tp^1.17)`; `NoValue` when not finite.
- **Range and errors:** `re_tp` >= 0. The published range is not checked.
- **Source:** A fitted correlation; its coefficients cannot be derived. The spec cites Chen (1966); nobody read it.

## nusselt_vertical_condensation_htc

- **Calculates:** the Nusselt film condensation coefficient on a vertical plate.
- **Equation:** h = 0.943 ((rho_l (rho_l - rho_g) g h_fg k_l^3) / (mu_l L dT))^(1/4). SI: kg/m^3, W/(m K), J/kg, m/s^2, m, K, Pa s; h in W/(m^2 K).
- **Steps in the code:**
  1. Check `rho_liquid` > 0, `rho_gas` > 0 and `rho_gas < rho_liquid`, then `mu_liquid`, `k_liquid`, `h_fg`, `g`, `length`, `delta_t` > 0.
  2. Form `grouped = (rho_l / mu_l) ((rho_l - rho_g) / L) (g / dT) h_fg k_l^3`.
  3. Return `0.943 sqrt(sqrt(grouped))`; `NoValue` when not finite.
- **Range and errors:** All inputs > 0 and `rho_gas < rho_liquid`. The film Reynolds number is not checked. Error: `InvalidInput`; `NoValue`.
- **Source:** The derivation of the laminar film solution is not written in this repository, so the function is not marked derived. The spec cites Nusselt (1916); nobody read it.

## shah_condensation_htc

- **Calculates:** the Shah in-tube film condensation coefficient.
- **Equation:** h = h_l ((1 - x)^0.8 + 3.8 x^0.76 (1 - x)^0.04 / p_r^0.38), in the unit of h_l.
- **Steps in the code:**
  1. Check `h_liquid` >= 0, `x` in [0, 1], `p_r` in the open interval (0, 1).
  2. `first = (1 - x)^0.8`; `second = 3.8 x^0.76 (1 - x)^0.04 / p_r^0.38`.
  3. Return `h_liquid (first + second)`; `NoValue` when not finite.
- **Range and errors:** As checked. The published range is not checked.
- **Source:** A fitted correlation; its coefficients cannot be derived. The spec cites Shah (1979); nobody read it.
