# Methods of `batch`

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Form: docs/bibliography/README.md.

## batch_kernel

- **Calculates:** the name of the active batch kernel.
- **Equation:** Result: "neon", "avx2" or "scalar" (text, no unit).
- **Steps in the code:**
  1. With the `simd` feature and CPU support (`crate::simd::available()`): "neon" on aarch64, else "avx2".
  2. Otherwise "scalar".
- **Range and errors:** No input and no error.
- **Definition:** The function reports a choice that the build and the CPU make. There is no equation.
