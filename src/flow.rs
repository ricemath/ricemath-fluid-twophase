//! Flow quantities of a two-phase flow: the superficial velocities, the equilibrium quality from
//! the enthalpy, the quality from a void fraction and a slip ratio (the inverse of
//! `basic::slip_void_fraction`), and the slip ratio from the quality and the void fraction.
//!
//! Row `FLOW-QUANTITIES` implements this module, with replay and property tests in
//! `tests/flow.rs` and its specification in `spec/flow.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes; `Phases` is `crate::phases::Phases`):
//!
//! ```text
//! pub fn superficial_gas_velocity<T: Float>(x: T, phases: Phases<T>, mass_flux: T) -> Result<T, Error>
//! pub fn superficial_liquid_velocity<T: Float>(x: T, phases: Phases<T>, mass_flux: T) -> Result<T, Error>
//! pub fn equilibrium_quality<T: Float>(enthalpy: T, h_liquid: T, h_gas: T) -> Result<T, Error>
//! pub fn slip_quality<T: Float>(alpha: T, phases: Phases<T>, slip: T) -> Result<T, Error>
//! pub fn slip_ratio<T: Float>(x: T, alpha: T, phases: Phases<T>) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! `enthalpy` is the specific enthalpy of the flow, `h_liquid` and `h_gas` those of the
//! saturated liquid and gas; the equilibrium quality is below 0 for a subcooled liquid and
//! above 1 for a superheated gas (no clamp).
//!
//! Inputs, in the order of the arguments (`crate::error`): the superficial velocities:
//! `check_fraction("x", x, false)`, `check_non_negative("mass_flux", ..)`;
//! `equilibrium_quality`: `check_finite` of the three, then `InvalidInput` `"h_gas"` (reason
//! `"must be greater than h_liquid"`) when `h_gas <= h_liquid`; `slip_quality`:
//! `check_fraction("alpha", alpha, false)`, `check_positive("slip", ..)`; `slip_ratio`:
//! `check_fraction("x", x, true)`, `check_fraction("alpha", alpha, true)`. Each result goes
//! through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`):
//!
//! ```text
//! j_g = mass_flux * x / rho_g
//! j_l = mass_flux * (1 - x) / rho_l
//! x_e = (enthalpy - h_liquid) / (h_gas - h_liquid)
//! x   = a / (a + (1 - alpha) * rho_l)        with a = alpha * slip * rho_g
//! S   = (x * (1 - alpha)) / ((1 - x) * alpha) * (rho_l / rho_g)
//! ```
//!
//! The scale of an `equilibrium_quality` fixture row holds the rounding of the two
//! differences (`(|h| + |h_l| + |x_e| (|h_g| + |h_l|)) / (h_g - h_l)` added to `|x_e|`).

use crate::error::{
    Error, check_finite, check_fraction, check_non_negative, check_positive, value,
};
use crate::float::Float;
use crate::phases::Phases;

/// Returns the superficial gas velocity `mass_flux * x / rho_gas`.
///
/// Quality `x` must be finite in `[0, 1]`, and `mass_flux` finite and non-negative.
/// Properties in `phases` are already checked.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid input, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::{flow::superficial_gas_velocity, Phases};
/// let p = Phases::new(1000.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(superficial_gas_velocity(0.5, p, 100.0)?, 25.0);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
pub fn superficial_gas_velocity<T: Float>(
    x: T,
    phases: Phases<T>,
    mass_flux: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_non_negative("mass_flux", mass_flux)?;
    value(mass_flux * x / phases.rho_gas())
}

/// Returns the superficial liquid velocity `mass_flux * (1 - x) / rho_liquid`.
///
/// Quality `x` must be finite in `[0, 1]`, and `mass_flux` finite and non-negative.
/// Properties in `phases` are already checked.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid input, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::{flow::superficial_liquid_velocity, Phases};
/// let p = Phases::new(1000.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(superficial_liquid_velocity(0.5, p, 1000.0)?, 0.5);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
pub fn superficial_liquid_velocity<T: Float>(
    x: T,
    phases: Phases<T>,
    mass_flux: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_non_negative("mass_flux", mass_flux)?;
    value(mass_flux * (T::ONE - x) / phases.rho_liquid())
}

/// Returns the equilibrium quality `(enthalpy - h_liquid) / (h_gas - h_liquid)`.
///
/// All enthalpies must be finite, with `h_gas > h_liquid`. The result is not clamped:
/// subcooled liquid gives a negative quality and superheated gas a quality above one.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first non-finite enthalpy, then for
/// `h_gas <= h_liquid` (name `"h_gas"`), or [`Error::NoValue`] for a non-finite result.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::flow::equilibrium_quality;
/// assert_eq!(equilibrium_quality(3.0_f64, 2.0, 4.0)?, 0.5);
/// assert_eq!(equilibrium_quality(1.0_f64, 2.0, 4.0)?, -0.5);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
pub fn equilibrium_quality<T: Float>(enthalpy: T, h_liquid: T, h_gas: T) -> Result<T, Error> {
    check_finite("enthalpy", enthalpy)?;
    check_finite("h_liquid", h_liquid)?;
    check_finite("h_gas", h_gas)?;
    if h_gas <= h_liquid {
        return Err(Error::InvalidInput {
            name: "h_gas",
            reason: "must be greater than h_liquid",
        });
    }
    value((enthalpy - h_liquid) / (h_gas - h_liquid))
}

/// Returns quality `a / (a + (1 - alpha) * rho_liquid)`, where
/// `a = alpha * slip * rho_gas`, the inverse of [`crate::basic::slip_void_fraction`].
///
/// Void fraction `alpha` must be finite in `[0, 1]`, and `slip` finite and positive.
/// Properties in `phases` are already checked.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid input, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::{flow::slip_quality, Phases};
/// let p = Phases::new(4.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(slip_quality(0.5, p, 2.0)?, 0.5);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
pub fn slip_quality<T: Float>(alpha: T, phases: Phases<T>, slip: T) -> Result<T, Error> {
    check_fraction("alpha", alpha, false)?;
    check_positive("slip", slip)?;
    let a = alpha * slip * phases.rho_gas();
    value(a / (a + (T::ONE - alpha) * phases.rho_liquid()))
}

/// Returns slip ratio `(x * (1 - alpha)) / ((1 - x) * alpha) * (rho_liquid / rho_gas)`.
///
/// Quality `x` and void fraction `alpha` must both be finite and strictly between zero
/// and one. Properties in `phases` are already checked.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid fraction, or [`Error::NoValue`]
/// if the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::{flow::slip_ratio, Phases};
/// let p = Phases::new(4.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(slip_ratio(0.5, 0.5, p)?, 2.0);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
pub fn slip_ratio<T: Float>(x: T, alpha: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, true)?;
    check_fraction("alpha", alpha, true)?;
    value(
        (x * (T::ONE - alpha)) / ((T::ONE - x) * alpha) * (phases.rho_liquid() / phases.rho_gas()),
    )
}
