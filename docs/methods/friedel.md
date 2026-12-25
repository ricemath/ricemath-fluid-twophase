# Methods of `friedel`

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Form: docs/bibliography/README.md.

## friedel_multiplier

- **Calculates:** the Friedel multiplier of the liquid-only gradient.
- **Equation:** phi_lo^2 = E + 3.24 F H / (Fr^0.045 We^0.035); E = (1 - x)^2 + x^2 (rho_l f_go) / (rho_g f_lo); F = x^0.78 (1 - x)^0.224; H = (rho_l / rho_g)^0.91 (mu_g / mu_l)^0.19 (1 - mu_g / mu_l)^0.7; Fr and We of the homogeneous mixture. No unit.
- **Steps in the code:**
  1. Check `x` in [0, 1], then `sigma`, `mass_flux`, `diameter`, `f_liquid_only`, `f_gas_only`, `g` finite and > 0.
  2. `rho_h = homogeneous_density(x, phases)`.
  3. Form E, F, H as above and Fr, We from `rho_h`.
  4. Return the equation; `NoValue` when not finite.
- **Range and errors:** As checked. Friction factors need one convention (Darcy or Fanning). Error: `InvalidInput`; `NoValue`.
- **Source:** The form of Friedel (1979) as commonly quoted; its coefficients are fitted and nobody read the paper.

## two_phase_froude_number

- **Calculates:** the Froude number of the homogeneous mixture.
- **Equation:** Fr = G^2 / (g D rho^2). No unit.
- **Steps in the code:**
  1. Check `mass_flux` >= 0; `density`, `diameter`, `g` > 0.
  2. `v = G / rho`; return `v v / (g D)`; `NoValue` when not finite.
- **Range and errors:** As checked.
- **Definition:** The Froude number is the mixture velocity squared over `g D`, with `v = G / rho`.

## two_phase_weber_number

- **Calculates:** the Weber number of the homogeneous mixture.
- **Equation:** We = G^2 D / (sigma rho). No unit.
- **Steps in the code:**
  1. Check `mass_flux` >= 0; `density`, `diameter`, `sigma` > 0.
  2. Return `G (G / rho) D / sigma`; `NoValue` when not finite.
- **Range and errors:** As checked.
- **Definition:** The Weber number is `rho v^2 D / sigma`, with `v = G / rho`.
