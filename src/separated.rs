//! Quantities of the separated-flow model at a known void fraction: the void-weighted density,
//! the momentum density, the hydrostatic gradient and the true velocities of the two phases.
//!
//! Row `SEPARATED-FLOW`; spec: `spec/separated.yaml`. The momentum density `rho'` gives
//! the accelerational pressure change `G^2 (1 / rho'_out - 1 / rho'_in)`.

use crate::error::{
    Error, check_between, check_fraction, check_non_negative, check_positive, value,
};
use crate::float::Float;
use crate::phases::Phases;

/// The void-weighted density: `alpha * rho_g + (1 - alpha) * rho_l`.
///
/// The void fraction `alpha` must be finite and in `[0, 1]`. Properties use one consistent
/// set of units, for example SI.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `alpha`; [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::separated::void_weighted_density;
/// let p = Phases::new(8.0_f64, 2.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(void_weighted_density(0.5, p), Ok(5.0));
/// ```
pub fn void_weighted_density<T: Float>(alpha: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("alpha", alpha, false)?;
    value(alpha * phases.rho_gas() + (T::ONE - alpha) * phases.rho_liquid())
}

/// The momentum density:
/// `1 / (x * x / (alpha * rho_g) + (1 - x) * (1 - x) / ((1 - alpha) * rho_l))`.
///
/// Quality `x` must be finite and in `[0, 1]`; void fraction `alpha` must be finite and
/// strictly between 0 and 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument, `x` then `alpha`;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::separated::momentum_density;
/// let p = Phases::new(8.0_f64, 2.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(momentum_density(1.0, 0.5, p), Ok(1.0));
/// ```
pub fn momentum_density<T: Float>(x: T, alpha: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_fraction("alpha", alpha, true)?;
    let w = T::ONE - x;
    value(
        T::ONE
            / (x * x / (alpha * phases.rho_gas())
                + w * w / ((T::ONE - alpha) * phases.rho_liquid())),
    )
}

/// The hydrostatic pressure gradient: `(alpha * rho_g + (1 - alpha) * rho_l) * g * sin_angle`.
///
/// Void fraction `alpha` must be finite and in `[0, 1]`; gravity `g` must be finite and
/// positive; `sin_angle` must be finite and in `[-1, 1]`. Positive angles describe upward
/// flow. Use consistent units, for example SI for a gradient in Pa/m.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument, `alpha`, `g`, then `sin_angle`;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::separated::hydrostatic_gradient;
/// let p = Phases::new(8.0_f64, 2.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(hydrostatic_gradient(0.5, p, 10.0, -1.0), Ok(-50.0));
/// ```
pub fn hydrostatic_gradient<T: Float>(
    alpha: T,
    phases: Phases<T>,
    g: T,
    sin_angle: T,
) -> Result<T, Error> {
    check_fraction("alpha", alpha, false)?;
    check_positive("g", g)?;
    check_between("sin_angle", sin_angle, -1.0, 1.0)?;
    let density = alpha * phases.rho_gas() + (T::ONE - alpha) * phases.rho_liquid();
    value(density * g * sin_angle)
}

/// The true gas velocity: `mass_flux * x / (rho_g * alpha)`.
///
/// Quality `x` must be finite and in `[0, 1]`; void fraction `alpha` must be finite and
/// strictly between 0 and 1; total `mass_flux` must be finite and nonnegative.
/// Use consistent units, for example SI for a velocity in m/s.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument, `x`, `alpha`, then `mass_flux`;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::separated::gas_velocity;
/// let p = Phases::new(8.0_f64, 2.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(gas_velocity(0.5, 0.5, p, 16.0), Ok(8.0));
/// ```
pub fn gas_velocity<T: Float>(x: T, alpha: T, phases: Phases<T>, mass_flux: T) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_fraction("alpha", alpha, true)?;
    check_non_negative("mass_flux", mass_flux)?;
    value(mass_flux * x / (phases.rho_gas() * alpha))
}

/// The true liquid velocity: `mass_flux * (1 - x) / (rho_l * (1 - alpha))`.
///
/// Quality `x` must be finite and in `[0, 1]`; void fraction `alpha` must be finite and
/// strictly between 0 and 1; total `mass_flux` must be finite and nonnegative.
/// Use consistent units, for example SI for a velocity in m/s.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument, `x`, `alpha`, then `mass_flux`;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::separated::liquid_velocity;
/// let p = Phases::new(8.0_f64, 2.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(liquid_velocity(0.5, 0.5, p, 16.0), Ok(2.0));
/// ```
pub fn liquid_velocity<T: Float>(
    x: T,
    alpha: T,
    phases: Phases<T>,
    mass_flux: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_fraction("alpha", alpha, true)?;
    check_non_negative("mass_flux", mass_flux)?;
    value(mass_flux * (T::ONE - x) / (phases.rho_liquid() * (T::ONE - alpha)))
}
