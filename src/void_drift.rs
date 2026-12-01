//! The void fraction by the drift-flux model: the general form with a distribution parameter
//! `C0` and a drift velocity, and the correlation of Rouhani and Axelsson (Steiner's form).
//!
//! Row `VOID-DRIFT-FLUX`. Spec: `spec/void_drift.yaml`. Tests: `tests/void_drift.rs`.
//!
//! Public signatures (the spec file holds the formula, the input
//! rules, the citations and the routes; `Phases` is `crate::phases::Phases`):
//!
//! ```text
//! pub fn drift_flux_void_fraction<T: Float>(x: T, phases: Phases<T>, mass_flux: T, c0: T, drift_velocity: T) -> Result<T, Error>
//! pub fn rouhani_axelsson_void_fraction<T: Float>(x: T, phases: Phases<T>, sigma: T, mass_flux: T, g: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs, in the order of the arguments: `check_fraction("x", x, false)`;
//! `drift_flux_void_fraction`: `check_positive("mass_flux", ..)`,
//! `check_between("c0", c0, 1.0, f64::MAX)` (`C0` at least 1),
//! `check_non_negative("drift_velocity", ..)`; `rouhani_axelsson_void_fraction`:
//! `check_positive` of `"sigma"`, `"mass_flux"`, `"g"` (all from `crate::error`). `mass_flux`
//! is the total mass flux `G` (mass flow over the flow area), `sigma` the surface tension and
//! `g` the gravity acceleration. With `C0 >= 1` and a drift velocity of at least 0 the result
//! is in `[0, 1]`.
//!
//! Method (design point C7 of `PLAN.md`), with `w = 1 - x`:
//!
//! ```text
//! drift flux:  alpha = x / (c0 * (x + w * (rho_g / rho_l)) + rho_g * drift_velocity / mass_flux)
//! Rouhani-Axelsson:
//!              c0  = 1 + 0.12 * w
//!              vgj = 1.18 * w * (g * sigma * ((rho_l - rho_g) / rho_l) / rho_l).sqrt().sqrt()
//!              alpha = the drift-flux form with c0 and vgj
//! ```
//!
//! The published drift-flux form is
//! `alpha = (x / rho_g) / (C0 (x / rho_g + (1 - x) / rho_l) + v_gj / G)`; the form above is
//! the same value multiplied through by `rho_g`. The drift
//! velocity of Rouhani and Axelsson is
//! `1.18 (1 - x) (g sigma (rho_l - rho_g))^0.25 / rho_l^0.5`; the form above is the same
//! value with no overflow of the product in `f32`.

use crate::error::{
    Error, check_between, check_fraction, check_non_negative, check_positive, value,
};
use crate::float::Float;
use crate::phases::Phases;

/// The drift-flux void fraction with distribution parameter `c0` and drift velocity:
///
/// ```text
/// alpha = x / (c0 * (x + (1 - x) * (rho_gas / rho_liquid))
///              + rho_gas * drift_velocity / mass_flux)
/// ```
///
/// All inputs must be finite: `x` in `[0, 1]`, `mass_flux > 0`, `c0 >= 1`,
/// and `drift_velocity >= 0`. Use one consistent set of units for the phase properties,
/// total mass flux and drift velocity. Phase properties are checked by [`Phases::new`].
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input, checked in argument order.
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::void_drift::drift_flux_void_fraction;
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(drift_flux_void_fraction(1.0, p, 300.0, 2.0, 0.0), Ok(0.5));
/// ```
pub fn drift_flux_void_fraction<T: Float>(
    x: T,
    phases: Phases<T>,
    mass_flux: T,
    c0: T,
    drift_velocity: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_positive("mass_flux", mass_flux)?;
    check_between("c0", c0, 1.0, f64::MAX)?;
    check_non_negative("drift_velocity", drift_velocity)?;
    drift_fraction(x, phases, mass_flux, c0, drift_velocity)
}

/// The Rouhani-Axelsson void fraction in Steiner's form: the drift-flux relation with
/// `w = 1 - x`, `c0 = 1 + 0.12 * w` and the drift velocity:
///
/// ```text
/// vgj = 1.18 * w * (g * sigma * ((rho_liquid - rho_gas) / rho_liquid)
///                  / rho_liquid).sqrt().sqrt()
/// ```
///
/// All inputs must be finite: `x` in `[0, 1]`; surface tension `sigma`, total
/// `mass_flux` and gravity acceleration `g` strictly positive. Use one consistent
/// set of units. Phase properties are checked by [`Phases::new`].
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid input, checked in argument order.
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::void_drift::rouhani_axelsson_void_fraction;
/// let p = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5).unwrap();
/// assert_eq!(rouhani_axelsson_void_fraction(1.0, p, 0.0589, 300.0, 9.80665), Ok(1.0));
/// ```
pub fn rouhani_axelsson_void_fraction<T: Float>(
    x: T,
    phases: Phases<T>,
    sigma: T,
    mass_flux: T,
    g: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_positive("sigma", sigma)?;
    check_positive("mass_flux", mass_flux)?;
    check_positive("g", g)?;
    let w = T::ONE - x;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let c0 = T::ONE + T::from_f64(0.12) * w;
    let vgj = T::from_f64(1.18)
        * w
        * (g * sigma * ((rho_liquid - rho_gas) / rho_liquid) / rho_liquid)
            .sqrt()
            .sqrt();
    drift_fraction(x, phases, mass_flux, c0, vgj)
}

#[inline]
fn drift_fraction<T: Float>(
    x: T,
    phases: Phases<T>,
    mass_flux: T,
    c0: T,
    drift_velocity: T,
) -> Result<T, Error> {
    let w = T::ONE - x;
    let rho_gas = phases.rho_gas();
    let rho_liquid = phases.rho_liquid();
    value(x / (c0 * (x + w * (rho_gas / rho_liquid)) + rho_gas * drift_velocity / mass_flux))
}
