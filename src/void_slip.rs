//! The void fraction by four slip-ratio correlations (Zivi, Chisholm, Smith, Armand) and by
//! the Lockhart-Martinelli parameter.
//!
//! Status: planned. Row `VOID-SLIP-CORRELATIONS` writes this module and its test file `tests/void_slip.rs`, and
//! sets `status: implemented` in `spec/void_slip.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes; `Phases` is `crate::phases::Phases`):
//!
//! ```text
//! pub const SMITH_K: f64 = 0.4;
//! pub fn zivi_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error>
//! pub fn chisholm_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error>
//! pub fn smith_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error>
//! pub fn armand_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error>
//! pub fn lockhart_martinelli_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs: `crate::error::check_fraction("x", x, false)` first (`InvalidInput` `"x"` outside
//! `[0, 1]` or not finite). `phases` was checked by `Phases::new`. Every coefficient is
//! `T::from_f64(<decimal>)`. `r = rho_l / rho_g` (`phases.rho_liquid() / phases.rho_gas()`).
//!
//! Method (design point C7 of `PLAN.md`). The first three give a slip ratio `S` and return
//! `crate::basic::slip_void_fraction(x, phases, S)`:
//!
//! ```text
//! Zivi:      S = r.cbrt()
//! Chisholm:  S = (1 + x * (r - 1)).sqrt()
//! Smith:     K = SMITH_K;  q = K * (1 - x);
//!            S = K + (1 - K) * ((x * r + q) / (x + q)).sqrt()
//! Armand:    alpha = 0.833 * crate::basic::homogeneous_void_fraction(x, phases)
//! Lockhart-Martinelli (the form 1 / (1 + 0.28 Xtt^0.71)):
//!            t = ((1 - x) / x).powf(0.9) * (rho_g / rho_l).sqrt() * (mu_l / mu_g).powf(0.1)
//!            alpha = 1 / (1 + 0.28 * t.powf(0.71))
//! ```
//!
//! Smith's published form `K + (1 - K) sqrt((r + K (1 - x) / x) / (1 + K (1 - x) / x))` is
//! NaN at `x = 0` (infinity over infinity); the form above (numerator and denominator
//! multiplied by `x`) gives `S = 1` and `alpha = 0` there. `tests/replay_guard.rs` proves that
//! the fixture rows reject the published form. In the Lockhart-Martinelli form `t` is
//! infinite at `x = 0` and `alpha` is 0: do not call `lockhart_martinelli_xtt` (it gives
//! `NoValue` there); compute `t` in the same operation order as that function. No result
//! needs `crate::error::value`: each one is in `[0, 1]`.
