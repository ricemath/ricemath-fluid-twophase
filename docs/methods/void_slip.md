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
- **Source:** Zivi (1964, as the spec cites it). The spec cites it; nobody read it.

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
- **Source:** Smith (1969, as the spec cites it). Nobody read it.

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
- **Source:** The slip ratio is named for Fauske in the doc comment. The spec names no source for it; no work was read.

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
