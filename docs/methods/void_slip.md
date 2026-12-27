# Methods of `void_slip`

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Form: docs/bibliography/README.md.

`x` is the flow quality (no unit); `r = rho_l / rho_g`. Slip forms call `slip_void_fraction(x, phases, S)` of `basic`, which gives `alpha = 1 / (1 + S (1 - x) rho_g / (x rho_l))`; the result has no unit. The public constant `SMITH_K = 0.4` is the entrainment ratio K of Smith. Every coefficient is `T::from_f64` of its decimal. No correlation range is checked in any function.

## zivi_void_fraction

- **Calculates:** the void fraction for the slip ratio of Zivi.
- **Equation:** S = (rho_l / rho_g)^(1/3); alpha from S.
- **Steps in the code:**
  1. Check `x` finite in [0, 1].
  2. `S = cbrt(rho_l / rho_g)`; `NoValue` if not finite.
  3. Return `slip_void_fraction(x, phases, S)`.
- **Range and errors:** Error: `InvalidInput` with name `"x"`; `NoValue`.
- **Derivation:** For separated flow with slip `S = u_g / u_l` the kinetic energy flux is `G^3 v_e^2 / 2` with `v_e^2 = (x v_g + (1 - x) S v_l)^2 (x + (1 - x) / S^2)`, `v = 1 / rho`. Its derivative with respect to `S` is `2 (a + b S)(b x - (1 - x) a / S^3)` with `a = x v_g`, `b = (1 - x) v_l`; it is zero at `S^3 = v_g / v_l`, the minimum. So `S = (rho_l / rho_g)^(1/3)` (no entrainment, no wall friction; the full steps are in `critical_slip_ratio_moody`). The void fraction is the slip form `alpha = 1 / (1 + S (1 - x) rho_g / (x rho_l))` of `slip_void_fraction` with this `S`, which is derived from the mass balance of each phase.

## chisholm_void_fraction

- **Calculates:** the void fraction for the quality-dependent slip ratio of Chisholm.
- **Equation:** S = sqrt(1 + x (r - 1)); alpha from S.
- **Steps in the code:**
  1. Check `x` in [0, 1].
  2. `S = sqrt(1 + x (r - 1))`; `NoValue` if not finite.
  3. Return `slip_void_fraction(x, phases, S)`.
- **Range and errors:** Error: `InvalidInput`; `NoValue`.
- **Source:** Chisholm (1973, as the spec cites it; the paper on the slip ratio). Nobody read it.

## smith_void_fraction

- **Calculates:** the void fraction for the slip ratio of Smith, with liquid entrainment K.
- **Equation:** q = K (1 - x); S = K + (1 - K) sqrt((x r + q) / (x + q)); K = 0.4. alpha from S.
- **Steps in the code:**
  1. Check `x` in [0, 1].
  2. `q = K (1 - x)`; `S = K + (1 - K) sqrt((x r + q) / (x + q))`. This is the published ratio with numerator and denominator multiplied by `x`, so `S = 1` at `x = 0` (the published form gives NaN there).
  3. `NoValue` if `S` is not finite; return `slip_void_fraction`.
- **Range and errors:** Error: `InvalidInput`; `NoValue`.
- **Derivation:** A part `K` of the liquid flow, `q = K (1 - x)` per unit of mass flux, travels in the gas core with the core speed `u_m`. The core has the mass flux `x + q` and the volume flux `x / rho_g + q / rho_l`, so its density is `rho_m = (x + q) / (x / rho_g + q / rho_l)`. Equal dynamic pressure of core and liquid film, `rho_m u_m^2 = rho_l u_l^2`, gives `u_m / u_l = sqrt(rho_l / rho_m) = sqrt((x r + q) / (x + q))`, `r = rho_l / rho_g`. The gas area is proportional to `x / (rho_g u_m)`. The liquid area is proportional to `q / (rho_l u_m) + (1 - x - q) / (rho_l u_l) = (1 / (rho_l u_m)) (q + (1 - x - q) u_m / u_l)`. With `q = K (1 - x)` the bracket is `(1 - x) (K + (1 - K) u_m / u_l) = (1 - x) S`. So `alpha = 1 / (1 + S (1 - x) rho_g / (x rho_l))`, the slip form, with `S = K + (1 - K) u_m / u_l` as coded. The value `K = 0.4` is empirical; no source for it was read. Multiplying the root argument by `x` (as the code does) only keeps `S = 1` at `x = 0`.

## armand_void_fraction

- **Calculates:** the void fraction as a fixed factor of the homogeneous void fraction.
- **Equation:** alpha = 0.833 alpha_h; alpha_h = `homogeneous_void_fraction`.
- **Steps in the code:**
  1. Check `x` in [0, 1].
  2. `alpha_h = homogeneous_void_fraction(x, phases)`.
  3. Return `0.833 alpha_h`.
- **Range and errors:** Error: `InvalidInput`; errors of `homogeneous_void_fraction`. The result at `x = 1` is 0.833, not 1.
- **Source:** Armand (1946, as the spec cites it). The spec cites it; nobody read it. The factor 0.833 is a fitted number.

## lockhart_martinelli_void_fraction

- **Calculates:** the void fraction from the Lockhart-Martinelli parameter, in the form 1 / (1 + 0.28 t^0.71).
- **Equation:** t = ((1 - x) / x)^0.9 (rho_g / rho_l)^0.5 (mu_l / mu_g)^0.1; alpha = 1 / (1 + 0.28 t^0.71).
- **Steps in the code:**
  1. Check `x` in [0, 1].
  2. Compute `t` with the same operation order as `lockhart_martinelli_xtt`; that function is not called (it has no finite value at `x = 0`).
  3. Return `1 / (1 + 0.28 t^0.71)`. At `x = 0`, `t` is infinite and alpha is 0; at `x = 1`, `t = 0` and alpha is 1.
- **Range and errors:** Error: `InvalidInput`. The code returns no `NoValue` check: the result is taken as computed.
- **Source:** The form of Butterworth (1975, as the spec cites it). Nobody read it.

## fauske_void_fraction

- **Calculates:** the void fraction for the slip ratio sqrt(rho_l / rho_g).
- **Equation:** S = sqrt(rho_l / rho_g); alpha from S.
- **Steps in the code:**
  1. Check `x` in [0, 1].
  2. `S = sqrt(rho_l / rho_g)`; `NoValue` if not finite.
  3. Return `slip_void_fraction(x, phases, S)`.
- **Range and errors:** Error: `InvalidInput`; `NoValue`.
- **Derivation:** For separated flow with slip `S = u_g / u_l` the momentum flux per area is `G^2 v_m`, `v_m = (1 / S)(1 + x (S - 1))(x v_g + (1 - x) S v_l)`, `v = 1 / rho`. For constant `x`, `d v_m / dS = b x - a (1 - x) / S^2` with `a = x v_g`, `b = (1 - x) v_l`; it is zero at `S^2 = v_g / v_l`, the minimum (full steps in `critical_slip_ratio_fauske`). So `S = sqrt(v_g / v_l) = sqrt(rho_l / rho_g)`. The void fraction is the slip form `alpha = 1 / (1 + S (1 - x) rho_g / (x rho_l))` of `slip_void_fraction` with this `S`.

## huq_loth_void_fraction

- **Calculates:** the void fraction of Huq and Loth from the density ratio.
- **Equation:** s = sqrt(1 + 4 x (1 - x) (r - 1)); lift = 4 (1 - x) (r - 1) / (s + 1) + 2; alpha = (2 r - 1 + s) x lift / (2 r (s + 1)).
- **Steps in the code:**
  1. Check `x` in [0, 1].
  2. Compute `r`, `s`, `lift` and `alpha` as above.
  3. Return `value(alpha)` (`NoValue` if not finite).
- **Range and errors:** Error: `InvalidInput`; `NoValue`. The code uses no viscosity.
- **Source:** The form is named for Huq and Loth in the doc comment. The spec names no source for it; no work was read.

## baroczy_void_fraction

- **Calculates:** the void fraction of Baroczy from the density and viscosity ratios.
- **Equation:** t = ((1 - x) / x)^0.74 (rho_g / rho_l)^0.65 (mu_l / mu_g)^0.13; alpha = 1 / (1 + t).
- **Steps in the code:**
  1. Check `x` in [0, 1].
  2. Compute `t` with `powf`.
  3. Return `value(1 / (1 + t))`. At `x = 0`, `t` is infinite and alpha is 0.
- **Range and errors:** Error: `InvalidInput`; `NoValue`.
- **Source:** The exponents are named for Baroczy in the doc comment. The spec names no source for them; no work was read.
