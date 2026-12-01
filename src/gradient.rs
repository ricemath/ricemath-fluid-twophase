//! The frictional pressure gradient of a single-phase flow, and the two-phase gradient of
//! Muller-Steinhagen and Heck.
//!
//! Row: `FRICTION-GRADIENT-MSH`. Spec: `spec/gradient.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), the functions of the same names.
//!
//! With the Darcy friction factor `f`, the mass flux `G`, the diameter `D` and the density
//! `rho`:
//!
//! ```text
//! friction:  dp/dz = f * G * (G / rho) / (2 * D)
//! MSH:       a = dp_liquid_only;  b = dp_gas_only;
//!            (a + 2 * (b - a) * x) * (1 - x).cbrt() + b * (x * x * x)
//! ```
//!
//! `cbrt` is [`Float::cbrt`] (libm). The product `G * G` is not formed first, so a large mass
//! flux does not overflow in `f32`. With the whole mass flux and the liquid (gas) density,
//! the friction gradient is the liquid-only (gas-only) gradient.

use crate::error::{Error, check_fraction, check_non_negative, check_positive, value};
use crate::float::Float;

/// The single-phase frictional pressure gradient `f G^2 / (2 D rho)`.
///
/// `darcy_f` is the Darcy friction factor, `mass_flux` the mass flux, `diameter` the pipe
/// diameter and `density` the density of the phase. Computed as
/// `darcy_f * mass_flux * (mass_flux / density) / (2 * diameter)`.
///
/// `darcy_f`, `diameter` and `density` are finite and greater than 0. `mass_flux` is finite
/// and at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"darcy_f"`, `"mass_flux"`, `"diameter"` or `"density"`, for the
/// first input that is outside its domain. [`Error::NoValue`] when the result is not a finite
/// value of the type.
///
/// # Example
///
/// ```
/// // 2 * 4 * (4 / 2) / (2 * 2) = 4, exact in binary floating point.
/// let y = ricemath_fluid_twophase::gradient::friction_gradient(2.0_f64, 4.0, 2.0, 2.0);
/// assert_eq!(y, Ok(4.0));
/// ```
pub fn friction_gradient<T: Float>(
    darcy_f: T,
    mass_flux: T,
    diameter: T,
    density: T,
) -> Result<T, Error> {
    check_positive("darcy_f", darcy_f)?;
    check_non_negative("mass_flux", mass_flux)?;
    check_positive("diameter", diameter)?;
    check_positive("density", density)?;
    value(darcy_f * mass_flux * (mass_flux / density) / (T::TWO * diameter))
}

/// The two-phase frictional pressure gradient of Muller-Steinhagen and Heck.
///
/// With `a` the liquid-only gradient `dp_liquid_only`, `b` the gas-only gradient
/// `dp_gas_only` and `x` the quality:
/// `(a + 2 (b - a) x) (1 - x)^(1/3) + b x^3`.
///
/// Computed as `(a + 2 * (b - a) * x) * (1 - x).cbrt() + b * (x * x * x)`, where `cbrt` is
/// [`Float::cbrt`]. `x` is finite and in `[0, 1]`. Both gradients are finite and at least 0.
/// At `x = 0` the result is `dp_liquid_only`; at `x = 1` it is `dp_gas_only`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"`, `"dp_liquid_only"` or `"dp_gas_only"`, for the first input
/// that is outside its domain. [`Error::NoValue`] when the result is not a finite value of
/// the type.
///
/// # Example
///
/// ```
/// // At quality 0 the gradient is the liquid-only gradient, exactly.
/// let y = ricemath_fluid_twophase::gradient::muller_steinhagen_heck_gradient(
///     0.0_f64, 100.0, 2000.0,
/// );
/// assert_eq!(y, Ok(100.0));
/// ```
pub fn muller_steinhagen_heck_gradient<T: Float>(
    x: T,
    dp_liquid_only: T,
    dp_gas_only: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_non_negative("dp_liquid_only", dp_liquid_only)?;
    check_non_negative("dp_gas_only", dp_gas_only)?;
    let a = dp_liquid_only;
    let b = dp_gas_only;
    value((a + T::TWO * (b - a) * x) * Float::cbrt(T::ONE - x) + b * (x * x * x))
}
