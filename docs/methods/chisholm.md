# Methods of `chisholm`

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Form: docs/bibliography/README.md.

## martinelli_parameter

- **Calculates:** the Martinelli parameter from the two single-phase gradients.
- **Equation:** X = sqrt(dp_l) / sqrt(dp_g), no unit; the gradients in one unit (for example Pa/m).
- **Steps in the code:**
  1. Check `dp_liquid` finite and >= 0, then `dp_gas` finite and > 0.
  2. Return `sqrt(dp_liquid) / sqrt(dp_gas)`.
- **Range and errors:** `dp_liquid >= 0`, `dp_gas > 0`. Error: `InvalidInput`. Two square roots avoid an overflow of the ratio.
- **Definition:** The Martinelli parameter is defined as `X = sqrt(dp_l / dp_g)`, where each gradient is for its phase flowing alone. The code takes the two roots separately.

## chisholm_liquid_multiplier

- **Calculates:** the Chisholm multiplier of the liquid-alone gradient.
- **Equation:** phi_l^2 = 1 + C / X + 1 / X^2. No unit.
- **Steps in the code:**
  1. Check `martinelli` finite and > 0, `c` finite and >= 0.
  2. `r = 1 / X`; return `1 + r (c + r)`; `NoValue` when not finite.
- **Range and errors:** `X > 0`, `c >= 0`. Error: `InvalidInput`; `NoValue`.
- **Definition:** The family is `dp = dp_l + C sqrt(dp_l dp_g) + dp_g`, with the coefficient `C` as input and each gradient for its phase flowing alone. The liquid multiplier is `phi_l^2 = dp / dp_l`. With `X^2 = dp_l / dp_g`, `sqrt(dp_g / dp_l) = 1 / X` and `dp_g / dp_l = 1 / X^2`, so `phi_l^2 = 1 + C / X + 1 / X^2`; the code computes `1 + r (C + r)`, `r = 1 / X`. Edge cases: `C = 0` is no interaction between the phases, `phi_l^2 = 1 + 1 / X^2`; `X -> infinity` gives 1 (liquid alone); `X = 0` or negative is refused with `InvalidInput`, and a result above the largest value of the type gives `NoValue`. The values of `C` for flow regimes are empirical and are not part of this definition.

## chisholm_gas_multiplier

- **Calculates:** the Chisholm multiplier of the gas-alone gradient.
- **Equation:** phi_g^2 = 1 + C X + X^2. No unit.
- **Steps in the code:**
  1. Check `martinelli` and `c` finite and >= 0.
  2. Return `1 + X (c + X)`; `NoValue` when not finite.
- **Range and errors:** `X >= 0`, `c >= 0`. Error: `InvalidInput`; `NoValue`.
- **Definition:** The family is `dp = dp_l + C sqrt(dp_l dp_g) + dp_g` (see `chisholm_liquid_multiplier`). The gas multiplier is `phi_g^2 = dp / dp_g`. With `X^2 = dp_l / dp_g`, `sqrt(dp_l / dp_g) = X`, so `phi_g^2 = 1 + C X + X^2`; the code computes `1 + X (C + X)`. Edge cases: `X = 0` gives 1 (gas alone); `C = 0` gives `1 + X^2`; a negative `X` or `C`, or one that is not finite, is refused with `InvalidInput`; a result that is not finite gives `NoValue`. The values of `C` for flow regimes are empirical and are not part of this definition.

## lockhart_martinelli_gradient

- **Calculates:** the two-phase friction gradient of the Chisholm form.
- **Equation:** dp = dp_l + C sqrt(dp_l) sqrt(dp_g) + dp_g, in the unit of the gradients.
- **Steps in the code:**
  1. Check `dp_liquid`, `dp_gas`, `c` finite and >= 0.
  2. Return `dp_l + c sqrt(dp_l) sqrt(dp_g) + dp_g`; `NoValue` when not finite.
- **Range and errors:** All inputs >= 0; a zero gradient is a single-phase limit. Error: `InvalidInput`; `NoValue`.
- **Definition:** The two-phase gradient is the one-parameter family `dp = dp_l + C sqrt(dp_l dp_g) + dp_g`, with `C` as input and `dp_l`, `dp_g` the gradients of each phase flowing alone. Dividing by `dp_l` or by `dp_g` gives the two multipliers of `chisholm_liquid_multiplier` and `chisholm_gas_multiplier` (`dp = phi_l^2 dp_l = phi_g^2 dp_g`). Edge cases: `C = 0` gives `dp_l + dp_g`, no interaction; `dp_g = 0` gives `dp_l`, and `dp_l = 0` gives `dp_g` (single-phase limits); a negative or not finite input is refused with `InvalidInput`; a result that is not finite gives `NoValue`. The code takes two square roots, `sqrt(dp_l) sqrt(dp_g)`, to avoid an overflow of the product. The values of `C` for flow regimes are empirical and are not part of this definition.

## chisholm_b_coefficient

- **Calculates:** the piecewise B coefficient of the Chisholm B method.
- **Equation:** With gamma = sqrt(dp_go) / sqrt(dp_lo) and the mass flux G in kg/(m^2 s): gamma <= 9.5: B = 4.8 for G <= 500, 2400 / G for 500 < G < 1900, 55 / sqrt(G) for G >= 1900. 9.5 < gamma <= 28: B = 520 / (gamma sqrt(G)) for G <= 600, else 21 / gamma. gamma > 28: B = 15000 / (gamma^2 sqrt(G)). No unit.
- **Steps in the code:**
  1. Check `gamma` and `mass_flux` finite and > 0.
  2. Pick the branch above with the comparisons `gamma <= 9.5`, `gamma <= 28`, `G <= 500`, `G < 1900`, `G <= 600`.
  3. Return the branch value; `NoValue` when not finite.
- **Range and errors:** Both inputs > 0. Error: `InvalidInput`; `NoValue`.
- **Source:** The numbers are fitted constants and cannot be derived. The spec cites Chisholm (1973); the Crossref register proves the publication data only; nobody read the work.

## chisholm_b_multiplier

- **Calculates:** the Chisholm B method multiplier of the liquid-only gradient.
- **Equation:** phi_lo^2 = 1 + (gamma^2 - 1) (B (x (1 - x))^0.875 + x^1.75), gamma = sqrt(dp_go / dp_lo); B from `chisholm_b_coefficient`. No unit.
- **Steps in the code:**
  1. Check `x` in [0, 1], then `dp_liquid_only`, `dp_gas_only`, `mass_flux` finite and > 0.
  2. Return 1 when `x = 0` or the two gradients are equal.
  3. `gamma = sqrt(dp_gas_only) / sqrt(dp_liquid_only)`; `B = chisholm_b_coefficient(gamma, mass_flux)`.
  4. Return the equation above; `NoValue` when not finite.
- **Range and errors:** As checked; no source range is checked. Error: `InvalidInput`; `NoValue`.
- **Source:** The form of Chisholm (1973) with n = 0.25. The spec cites it; nobody read it.

## chisholm_b_gradient

- **Calculates:** the Chisholm B method friction gradient.
- **Equation:** dp = phi_lo^2 dp_lo, with phi_lo^2 from `chisholm_b_multiplier`.
- **Steps in the code:**
  1. Call `chisholm_b_multiplier` (it checks all inputs).
  2. Return the multiplier times `dp_liquid_only`; `NoValue` when not finite.
- **Range and errors:** As `chisholm_b_multiplier`.
- **Source:** The product of the multiplier and the liquid-only gradient; the multiplier is of Chisholm (1973), which nobody read.
