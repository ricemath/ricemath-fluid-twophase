//! Void fraction by the slip ratios of Zivi, Chisholm and Smith, by Armand's factor and by
//! the Lockhart-Martinelli parameter.
//!
//! Row: `VOID-SLIP-CORRELATIONS`. Spec: `spec/void_slip.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), the functions of the same names.
//!
//! `x` is the flow quality, finite and in `[0, 1]`. `r = rho_liquid / rho_gas` comes from a
//! [`Phases`] value. The first three return [`slip_void_fraction`] of the slip ratio `S`:
//!
//! ```text
//! Zivi:     S = r.cbrt()
//! Chisholm: S = (1 + x (r - 1)).sqrt()
//! Smith:    K = SMITH_K; q = K (1 - x); S = K + (1 - K) ((x r + q) / (x + q)).sqrt()
//! Armand:   alpha = 0.833 * homogeneous void fraction
//! Lockhart-Martinelli: alpha = 1 / (1 + 0.28 t^0.71)
//!     t = ((1 - x) / x)^0.9 (rho_gas / rho_liquid)^0.5 (mu_liquid / mu_gas)^0.1
//! ```
//!
//! Smith's form is the published ratio with the numerator and the denominator multiplied by
//! `x`, so `S = 1` and the void fraction is 0 at `x = 0` (the published form is `NaN` there).
//! In the Lockhart-Martinelli form `t` is infinite at `x = 0` and the void fraction is 0.
//! `t` is computed in the same operation order as
//! [`lockhart_martinelli_xtt`](crate::lockhart_martinelli_xtt); that function is not called
//! (it has no finite value at `x = 0`). Every coefficient is `T::from_f64` of the decimal.
//! No correlation range is checked.

use crate::basic::{homogeneous_void_fraction, slip_void_fraction};
use crate::error::{Error, check_fraction};
use crate::float::Float;
use crate::phases::Phases;

/// Smith's entrainment ratio `K` (the fraction of the liquid traveling with the gas).
pub const SMITH_K: f64 = 0.4;

/// The void fraction by Zivi's slip ratio `S = (rho_liquid / rho_gas).cbrt()`.
///
/// `x` is finite and in `[0, 1]`. `S` is passed to [`slip_void_fraction`]. The cube root is
/// [`Float::cbrt`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` for an `x` outside `[0, 1]` or not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// // rho_liquid / rho_gas = 8, so S = 2. At x = 0.5:
/// // alpha = 4 / (4 + 2 * 0.5 * 1) = 0.8.
/// let p = Phases::new(8.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(
///     ricemath_fluid_twophase::void_slip::zivi_void_fraction(0.5, p),
///     Ok(0.8)
/// );
/// ```
pub fn zivi_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let slip = Float::cbrt(rho_liquid / rho_gas);
    slip_void_fraction(x, phases, slip)
}

/// The void fraction by Chisholm's slip ratio `S = (1 + x (rho_liquid / rho_gas - 1)).sqrt()`.
///
/// `x` is finite and in `[0, 1]`. `S` is passed to [`slip_void_fraction`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` for an `x` outside `[0, 1]` or not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// // rho_liquid / rho_gas = 7 and x = 0.5: S = sqrt(1 + 0.5 * 6) = 2.
/// // alpha = 3.5 / (3.5 + 2 * 0.5 * 1) = 3.5 / 4.5.
/// let p = Phases::new(7.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(
///     ricemath_fluid_twophase::void_slip::chisholm_void_fraction(0.5, p),
///     Ok(3.5 / 4.5)
/// );
/// ```
pub fn chisholm_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let slip = Float::sqrt(T::ONE + x * (rho_liquid / rho_gas - T::ONE));
    slip_void_fraction(x, phases, slip)
}

/// The void fraction by Smith's slip ratio with [`SMITH_K`]:
/// `q = K (1 - x)`, `S = K + (1 - K) ((x r + q) / (x + q)).sqrt()`, `r = rho_liquid / rho_gas`.
///
/// `x` is finite and in `[0, 1]`. `S` is passed to [`slip_void_fraction`]. Multiplying the
/// numerator and the denominator by `x` (the form above) gives `S = 1` and a void fraction
/// of 0 at `x = 0`. The published form divides by `x` and is `NaN` there.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` for an `x` outside `[0, 1]` or not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(
///     ricemath_fluid_twophase::void_slip::smith_void_fraction(0.0, p),
///     Ok(0.0)
/// );
/// assert_eq!(
///     ricemath_fluid_twophase::void_slip::smith_void_fraction(1.0, p),
///     Ok(1.0)
/// );
/// ```
pub fn smith_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let r = rho_liquid / rho_gas;
    let k = T::from_f64(SMITH_K);
    let q = k * (T::ONE - x);
    let slip = k + (T::ONE - k) * Float::sqrt((x * r + q) / (x + q));
    slip_void_fraction(x, phases, slip)
}

/// The void fraction by Armand's factor: `0.833` times the homogeneous void fraction.
///
/// `x` is finite and in `[0, 1]`. At `x = 0` the result is 0; at `x = 1` it is `0.833`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` for an `x` outside `[0, 1]` or not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(
///     ricemath_fluid_twophase::void_slip::armand_void_fraction(0.0, p),
///     Ok(0.0)
/// );
/// assert_eq!(
///     ricemath_fluid_twophase::void_slip::armand_void_fraction(1.0, p),
///     Ok(0.833)
/// );
/// ```
pub fn armand_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let alpha = homogeneous_void_fraction(x, phases)?;
    Ok(T::from_f64(0.833) * alpha)
}

/// The void fraction from the Lockhart-Martinelli parameter:
/// `alpha = 1 / (1 + 0.28 t.powf(0.71))`, with
/// `t = ((1 - x) / x).powf(0.9) (rho_gas / rho_liquid).sqrt() (mu_liquid / mu_gas).powf(0.1)`.
///
/// `x` is finite and in `[0, 1]`. `t` uses the same operation order as
/// [`lockhart_martinelli_xtt`](crate::lockhart_martinelli_xtt). At `x = 0`, `t` is infinite and
/// `alpha` is 0. That function is not called: it has no finite value there. At `x = 1`, `t`
/// is 0 and `alpha` is 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` for an `x` outside `[0, 1]` or not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(
///     ricemath_fluid_twophase::void_slip::lockhart_martinelli_void_fraction(0.0, p),
///     Ok(0.0)
/// );
/// assert_eq!(
///     ricemath_fluid_twophase::void_slip::lockhart_martinelli_void_fraction(1.0, p),
///     Ok(1.0)
/// );
/// ```
pub fn lockhart_martinelli_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let mu_liquid = phases.mu_liquid();
    let mu_gas = phases.mu_gas();
    let t = Float::powf((T::ONE - x) / x, T::from_f64(0.9))
        * Float::sqrt(rho_gas / rho_liquid)
        * Float::powf(mu_liquid / mu_gas, T::from_f64(0.1));
    Ok(T::ONE / (T::ONE + T::from_f64(0.28) * Float::powf(t, T::from_f64(0.71))))
}
