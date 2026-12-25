# Methods of `gradient`

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Form: docs/bibliography/README.md.

## friction_gradient

- **Calculates:** the single-phase friction pressure gradient.
- **Equation:** dp/dz = f G^2 / (2 D rho), f the Darcy friction factor; Pa/m for G in kg/(m^2 s), D in m, rho in kg/m^3.
- **Steps in the code:**
  1. Check `darcy_f` > 0, `mass_flux` >= 0, `diameter` > 0, `density` > 0.
  2. Return `f G (G / rho) / (2 D)`; `NoValue` when not finite.
- **Range and errors:** As checked.
- **Derivation:** Start from the Darcy-Weisbach equation `dp/dz = f rho v^2 / (2 D)` and `v = G / rho`. Then `dp/dz = f G^2 / (2 D rho)`.

## muller_steinhagen_heck_gradient

- **Calculates:** the Muller-Steinhagen and Heck two-phase gradient.
- **Equation:** dp = (A + 2 (B - A) x) (1 - x)^(1/3) + B x^3, A = dp_lo, B = dp_go, in the unit of the gradients.
- **Steps in the code:**
  1. Check `x` in [0, 1], `dp_liquid_only` >= 0, `dp_gas_only` >= 0.
  2. Return the equation with a cube root; `NoValue` when not finite.
- **Range and errors:** As checked; x = 0 gives A and x = 1 gives B. No published range is checked.
- **Source:** The form of Muller-Steinhagen and Heck (1986) as commonly quoted; nobody read the paper.

## gronnerud_multiplier

- **Calculates:** the Gronnerud two-phase friction multiplier.
- **Equation:** phi_gd = 1 + dp_fr (rho_l / rho_g / (mu_l / mu_g)^0.25 - 1); dp_fr = f (x + 4 (x^1.8 - x^10 sqrt(f))); f = 1 if Fr_l >= 1, else Fr_l^0.3 + 0.0055 (ln(1 / Fr_l))^2; Fr_l = (G / rho_l)^2 / (g D). No unit.
- **Steps in the code:**
  1. Check `x` in [0, 1], `mass_flux`, `diameter`, `g` > 0.
  2. Form `Fr_l`; `f` by the branch; `dp_fr`; the density-viscosity ratio.
  3. Return the equation; `NoValue` when not finite.
- **Range and errors:** As checked. No published range is checked. Error: `InvalidInput`; `NoValue`.
- **Source:** The spec says that no paper was read.

## gronnerud_gradient

- **Calculates:** the Gronnerud two-phase friction gradient.
- **Equation:** dp = phi_gd dp_lo.
- **Steps in the code:**
  1. Check `x` in [0, 1] and `dp_liquid_only` >= 0.
  2. Return `gronnerud_multiplier(...) dp_liquid_only`; `NoValue` when not finite.
- **Range and errors:** As `gronnerud_multiplier`.
- **Source:** The product of the multiplier and the liquid-only gradient; the multiplier is of Gronnerud, which nobody read.
