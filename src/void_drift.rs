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

/// Estimates the share of pipe area occupied by gas.
/// Use it when the drift-flux distribution parameter and drift velocity are known.
///
/// The drift-flux void fraction with distribution parameter `c0` and drift velocity:
///
/// ```text
/// alpha = x / (c0 * (x + (1 - x) * (rho_gas / rho_liquid))
///              + rho_gas * drift_velocity / mass_flux)
/// ```
///
/// # Usage
///
/// Use when `c0` and drift velocity are known; use
/// [`rouhani_axelsson_void_fraction`] to estimate them from fluid properties.
/// All inputs must be finite: dimensionless mass quality `x` in `[0, 1]`,
/// `mass_flux > 0` (kg/(m² s)), dimensionless `c0 >= 1`, and `drift_velocity >= 0`
/// (m/s). With [`Phases::new`] densities in kg/m³, the result is dimensionless.
/// Use total mass flux, not mass flow rate; zero flux is rejected even at `x = 0`.
/// At `x = 1`, arbitrary drift parameters need not give a void fraction of 1.
///
/// No range is checked: the function gives a value outside the range of the source data.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `x`, `mass_flux`, `c0`, then `drift_velocity` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{drift_flux_void_fraction, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let alpha = drift_flux_void_fraction(1.0, phases, 300.0, 2.0, 0.0)?;
///     assert_eq!(alpha, 0.5);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`rouhani_axelsson_void_fraction`]: estimates distribution and drift parameters.
/// - [`crate::homogeneous_void_fraction`]: the `c0 = 1`, zero-drift limit.
/// - [`crate::slip_void_fraction`]: uses a supplied gas-to-liquid velocity ratio.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/void_drift.yaml`; shared relations for [drift_flux_void_fraction,
/// rouhani_axelsson_void_fraction].
///
/// Formula: alpha = (x / rho_g) / (C0 (x / rho_g + (1 - x) / rho_l) + v_gj / G); Rouhani-Axelsson:
/// C0 = 1 + 0.12 (1 - x), v_gj = 1.18 (1 - x) (g sigma (rho_l - rho_g))^0.25 / rho_l^0.5
///
/// Domain: x finite in [0, 1]; mass_flux, sigma, g finite > 0; c0 finite >= 1; drift_velocity
/// finite >= 0 (else InvalidInput with the name); Phases rules
///
/// Spec citations (not read; no new source claim):
/// - source: "Zuber, N. and Findlay, J. A., the average volumetric concentration in two-phase flow
/// systems (paper, 1965 as commonly cited; the drift-flux model)"
/// locator: "missing"
/// read: none
/// - source: "Rouhani, S. Z. and Axelsson, E., the calculation of the void volume fraction in the
/// subcooled and quality boiling regions (paper, 1970 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Steiner, D., the form of the Rouhani-Axelsson correlation for horizontal tubes (VDI
/// Heat Atlas, 1993 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: derived. Method: `docs/methods/void_drift.md#drift_flux_void_fraction`.
/// - see-also: Zuber (1965), Average volumetric concentration in two-phase flow systems (the title as the spec of `void_drift` names it); locator missing; not read by anyone here.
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

/// Estimates the share of pipe area occupied by gas with the Rouhani-Axelsson model in Steiner’s form.
/// Use it when mass flux, surface tension and phase properties are known.
///
/// The Rouhani-Axelsson void fraction in Steiner's form: the drift-flux relation with
/// `w = 1 - x`, `c0 = 1 + 0.12 * w` and the drift velocity:
///
/// ```text
/// vgj = 1.18 * w * (g * sigma * ((rho_liquid - rho_gas) / rho_liquid)
///                  / rho_liquid).sqrt().sqrt()
/// ```
///
/// # Usage
///
/// Use to estimate void fraction from properties and total mass flux; use
/// [`drift_flux_void_fraction`] when distribution and drift parameters are known.
/// All inputs must be finite: dimensionless mass quality `x` in `[0, 1]`,
/// `sigma > 0` (surface tension, N/m), `mass_flux > 0` (kg/(m² s)), and
/// `g > 0` (m/s²). With [`Phases::new`] densities in kg/m³, the result is dimensionless.
/// Use total mass flux, not mass flow rate; zero flux is rejected at both endpoints.
/// Qualities 0 and 1 give void fractions 0 and 1; no correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `x`, `sigma`, `mass_flux`, then `g` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{rouhani_axelsson_void_fraction, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?;
///     let alpha = rouhani_axelsson_void_fraction(1.0, phases, 0.0589, 300.0, 9.80665)?;
///     assert_eq!(alpha, 1.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`drift_flux_void_fraction`]: accepts distribution and drift parameters directly.
/// - [`crate::homogeneous_void_fraction`]: assumes no slip between phases.
/// - [`crate::zivi_void_fraction`]: estimates void fraction using densities without mass flux.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/void_drift.yaml`; shared relations for [drift_flux_void_fraction,
/// rouhani_axelsson_void_fraction].
///
/// Formula: alpha = (x / rho_g) / (C0 (x / rho_g + (1 - x) / rho_l) + v_gj / G); Rouhani-Axelsson:
/// C0 = 1 + 0.12 (1 - x), v_gj = 1.18 (1 - x) (g sigma (rho_l - rho_g))^0.25 / rho_l^0.5
///
/// Domain: x finite in [0, 1]; mass_flux, sigma, g finite > 0; c0 finite >= 1; drift_velocity
/// finite >= 0 (else InvalidInput with the name); Phases rules
///
/// Spec citations (not read; no new source claim):
/// - source: "Zuber, N. and Findlay, J. A., the average volumetric concentration in two-phase flow
/// systems (paper, 1965 as commonly cited; the drift-flux model)"
/// locator: "missing"
/// read: none
/// - source: "Rouhani, S. Z. and Axelsson, E., the calculation of the void volume fraction in the
/// subcooled and quality boiling regions (paper, 1970 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Steiner, D., the form of the Rouhani-Axelsson correlation for horizontal tubes (VDI
/// Heat Atlas, 1993 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: published. Method: `docs/methods/void_drift.md#rouhani_axelsson_void_fraction`.
/// - formula: Rouhani (1970), Calculation of void volume fraction in the subcooled and quality boiling regions (the title as the spec of `void_drift` names it); locator missing; not read by anyone here.
/// - formula: Steiner (1993), VDI Heat Atlas, the form of the Rouhani-Axelsson correlation for horizontal tubes (the title as the spec of `void_drift` names it); locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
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

/// Estimates the share of pipe area occupied by gas with the Gregory-Scott model.
/// Use it for a drift-flux estimate with a fixed distribution parameter and no drift velocity.
///
/// The Gregory-Scott void fraction: the drift-flux relation with `c0 = 1.19` and no drift:
///
/// ```text
/// alpha = x / (1.19 * (x + (1 - x) * (rho_gas / rho_liquid)))
/// ```
///
/// # Usage
///
/// Use for a quick estimate of void fraction from quality and densities. The result has
/// the value of [`drift_flux_void_fraction`] with `c0 = 1.19` and drift velocity 0.
/// Dimensionless mass quality `x` is finite in `[0, 1]`; the densities follow [`Phases::new`].
/// No correlation validity range is checked.
///
/// Units: `x` and the result are dimensionless.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `x` when it is outside `[0, 1]` or not finite.
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{void_drift::gregory_scott_void_fraction, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let alpha = gregory_scott_void_fraction(0.0, phases)?;
///     assert_eq!(alpha, 0.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`drift_flux_void_fraction`]: accepts distribution and drift parameters directly.
/// - [`nicklin_wilkes_davidson_void_fraction`]: adds a drift velocity.
/// - [`crate::homogeneous_void_fraction`]: the `c0 = 1`, zero-drift limit.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/drift_2.yaml`; shared relations for [gregory_scott_void_fraction,
/// nicklin_wilkes_davidson_void_fraction, dix_void_fraction, rouhani_axelsson_2_void_fraction].
///
/// Formula: alpha = x / (C0 (x + (1 - x) rho_g / rho_l) + rho_g v_gj / G); Gregory-Scott: C0 =
/// 1.19, v_gj = 0; NWD: C0 = 1.2, v_gj = 0.35 sqrt(g D); Dix: C0 = beta + beta^(1 - b) (1 -
/// beta)^b, beta homogeneous void fraction, b = (rho_g / rho_l)^0.1, v_gj = 2.9 (g sigma (rho_l -
/// rho_g) / rho_l^2)^0.25; Rouhani II: C0 = 1 + 0.2 (1 - x) (g D)^0.25 (rho_l / G)^0.5, v_gj = 1.18
/// (1 - x) (g sigma (rho_l - rho_g) / rho_l^2)^0.25
///
/// Domain: x finite in [0, 1]; sigma, mass_flux, diameter, g finite > 0 (else InvalidInput with the
/// name, in argument order); Phases rules
///
/// Spec citations (not read; no new source claim):
/// - source: "Gregory, G. A. and Scott, D. S.; Nicklin, D. J., Wilkes, J. O. and Davidson, J. F.;
/// Dix, G. E.; Rouhani, S. Z. and Axelsson, E. (papers, as commonly cited; the quoted forms)"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: published. Method: `docs/methods/void_drift.md#gregory_scott_void_fraction`.
/// - formula: Gregory (n.d.), Gregory and Scott, void fraction with C0 = 1.19 (the year and title are not recorded in this repository); locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
pub fn gregory_scott_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    // The drift term is zero, so the mass flux is any positive number.
    drift_fraction(x, phases, T::ONE, T::from_f64(1.19), T::ZERO)
}

/// Estimates the share of pipe area occupied by gas with the Nicklin-Wilkes-Davidson model.
/// Use it for a drift-flux estimate that includes pipe diameter and gravity.
///
/// The Nicklin-Wilkes-Davidson void fraction: the drift-flux relation with `c0 = 1.2` and
/// `vgj = 0.35 * sqrt(g * diameter)`.
///
/// # Usage
///
/// Use for vertical flow in a tube of known diameter. All inputs must be finite:
/// dimensionless mass quality `x` in `[0, 1]`, `mass_flux > 0` (kg/(m² s)),
/// `diameter > 0` (m) and `g > 0` (m/s²). Use total mass flux, not mass flow rate.
/// No correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked as
/// `x`, `mass_flux`, `diameter`, then `g`.
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{void_drift::nicklin_wilkes_davidson_void_fraction, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let alpha = nicklin_wilkes_davidson_void_fraction(0.0, phases, 300.0, 0.05, 9.80665)?;
///     assert_eq!(alpha, 0.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`drift_flux_void_fraction`]: accepts distribution and drift parameters directly.
/// - [`gregory_scott_void_fraction`]: the same form with no drift.
/// - [`rouhani_axelsson_2_void_fraction`]: a distribution parameter that depends on `x`.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/drift_2.yaml`; shared relations for [gregory_scott_void_fraction,
/// nicklin_wilkes_davidson_void_fraction, dix_void_fraction, rouhani_axelsson_2_void_fraction].
///
/// Formula: alpha = x / (C0 (x + (1 - x) rho_g / rho_l) + rho_g v_gj / G); Gregory-Scott: C0 =
/// 1.19, v_gj = 0; NWD: C0 = 1.2, v_gj = 0.35 sqrt(g D); Dix: C0 = beta + beta^(1 - b) (1 -
/// beta)^b, beta homogeneous void fraction, b = (rho_g / rho_l)^0.1, v_gj = 2.9 (g sigma (rho_l -
/// rho_g) / rho_l^2)^0.25; Rouhani II: C0 = 1 + 0.2 (1 - x) (g D)^0.25 (rho_l / G)^0.5, v_gj = 1.18
/// (1 - x) (g sigma (rho_l - rho_g) / rho_l^2)^0.25
///
/// Domain: x finite in [0, 1]; sigma, mass_flux, diameter, g finite > 0 (else InvalidInput with the
/// name, in argument order); Phases rules
///
/// Spec citations (not read; no new source claim):
/// - source: "Gregory, G. A. and Scott, D. S.; Nicklin, D. J., Wilkes, J. O. and Davidson, J. F.;
/// Dix, G. E.; Rouhani, S. Z. and Axelsson, E. (papers, as commonly cited; the quoted forms)"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: published. Method: `docs/methods/void_drift.md#nicklin_wilkes_davidson_void_fraction`.
/// - formula: Nicklin and others (n.d.), Nicklin, Wilkes and Davidson, drift velocity of a bubble (the year and title are not recorded in this repository); locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
pub fn nicklin_wilkes_davidson_void_fraction<T: Float>(
    x: T,
    phases: Phases<T>,
    mass_flux: T,
    diameter: T,
    g: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_positive("mass_flux", mass_flux)?;
    check_positive("diameter", diameter)?;
    check_positive("g", g)?;
    let vgj = T::from_f64(0.35) * (g * diameter).sqrt();
    drift_fraction(x, phases, mass_flux, T::from_f64(1.2), vgj)
}

/// Estimates the share of pipe area occupied by gas with the Dix model.
/// Use it for a drift-flux estimate whose distribution parameter varies with quality and density.
///
/// The Dix void fraction: the drift-flux relation with the distribution parameter
///
/// ```text
/// beta = x / (x + (1 - x) * (rho_gas / rho_liquid))        (homogeneous void fraction)
/// b    = (rho_gas / rho_liquid)^0.1
/// c0   = beta + beta^(1 - b) * (1 - beta)^b
/// vgj  = 2.9 * (g * sigma * ((rho_liquid - rho_gas) / rho_liquid) / rho_liquid).sqrt().sqrt()
/// ```
///
/// # Usage
///
/// Use to estimate void fraction from properties and total mass flux. All inputs must be
/// finite: dimensionless mass quality `x` in `[0, 1]`, `sigma > 0` (N/m),
/// `mass_flux > 0` (kg/(m² s)) and `g > 0` (m/s²). The distribution parameter `c0` may
/// be below 1. No correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked as
/// `x`, `sigma`, `mass_flux`, then `g`.
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{void_drift::dix_void_fraction, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let alpha = dix_void_fraction(0.0, phases, 0.072, 300.0, 9.80665)?;
///     assert_eq!(alpha, 0.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`drift_flux_void_fraction`]: accepts distribution and drift parameters directly.
/// - [`rouhani_axelsson_void_fraction`]: the same drift velocity form with another `c0`.
/// - [`crate::homogeneous_void_fraction`]: the homogeneous void fraction `beta`.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/drift_2.yaml`; shared relations for [gregory_scott_void_fraction,
/// nicklin_wilkes_davidson_void_fraction, dix_void_fraction, rouhani_axelsson_2_void_fraction].
///
/// Formula: alpha = x / (C0 (x + (1 - x) rho_g / rho_l) + rho_g v_gj / G); Gregory-Scott: C0 =
/// 1.19, v_gj = 0; NWD: C0 = 1.2, v_gj = 0.35 sqrt(g D); Dix: C0 = beta + beta^(1 - b) (1 -
/// beta)^b, beta homogeneous void fraction, b = (rho_g / rho_l)^0.1, v_gj = 2.9 (g sigma (rho_l -
/// rho_g) / rho_l^2)^0.25; Rouhani II: C0 = 1 + 0.2 (1 - x) (g D)^0.25 (rho_l / G)^0.5, v_gj = 1.18
/// (1 - x) (g sigma (rho_l - rho_g) / rho_l^2)^0.25
///
/// Domain: x finite in [0, 1]; sigma, mass_flux, diameter, g finite > 0 (else InvalidInput with the
/// name, in argument order); Phases rules
///
/// Spec citations (not read; no new source claim):
/// - source: "Gregory, G. A. and Scott, D. S.; Nicklin, D. J., Wilkes, J. O. and Davidson, J. F.;
/// Dix, G. E.; Rouhani, S. Z. and Axelsson, E. (papers, as commonly cited; the quoted forms)"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: published. Method: `docs/methods/void_drift.md#dix_void_fraction`.
/// - formula: Dix (n.d.), Dix, distribution parameter (the year and title are not recorded in this repository); locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
pub fn dix_void_fraction<T: Float>(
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
    let ratio = rho_gas / rho_liquid;
    let denominator = x + w * ratio;
    let beta = x / denominator;
    // 1 - beta without the cancellation near beta = 1.
    let one_minus_beta = w * ratio / denominator;
    let b = ratio.powf(T::from_f64(0.1));
    let c0 = beta + beta.powf(T::ONE - b) * one_minus_beta.powf(b);
    let vgj = T::from_f64(2.9) * drift_scale(phases, sigma, g);
    drift_fraction(x, phases, mass_flux, c0, vgj)
}

/// Estimates the share of pipe area occupied by gas with the second Rouhani-Axelsson form.
/// Use it for a drift-flux estimate with a quality-dependent distribution parameter.
///
/// The Rouhani-Axelsson II void fraction: the drift-flux relation with
///
/// ```text
/// c0  = 1 + 0.2 * (1 - x) * (g * diameter)^0.25 * (rho_liquid / mass_flux)^0.5
/// vgj = 1.18 * (1 - x) * (g * sigma * ((rho_liquid - rho_gas) / rho_liquid) / rho_liquid).sqrt().sqrt()
/// ```
///
/// # Usage
///
/// Use for flow in a tube of known diameter. All inputs must be finite: dimensionless
/// mass quality `x` in `[0, 1]`, `sigma > 0` (N/m), `mass_flux > 0` (kg/(m² s)),
/// `diameter > 0` (m) and `g > 0` (m/s²). No correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked as
/// `x`, `sigma`, `mass_flux`, `diameter`, then `g`.
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{void_drift::rouhani_axelsson_2_void_fraction, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let alpha = rouhani_axelsson_2_void_fraction(0.0, phases, 0.072, 300.0, 0.05, 9.80665)?;
///     assert_eq!(alpha, 0.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`rouhani_axelsson_void_fraction`]: the form with `c0 = 1 + 0.12 * (1 - x)`.
/// - [`drift_flux_void_fraction`]: accepts distribution and drift parameters directly.
/// - [`dix_void_fraction`]: another correlation from properties and mass flux.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/drift_2.yaml`; shared relations for [gregory_scott_void_fraction,
/// nicklin_wilkes_davidson_void_fraction, dix_void_fraction, rouhani_axelsson_2_void_fraction].
///
/// Formula: alpha = x / (C0 (x + (1 - x) rho_g / rho_l) + rho_g v_gj / G); Gregory-Scott: C0 =
/// 1.19, v_gj = 0; NWD: C0 = 1.2, v_gj = 0.35 sqrt(g D); Dix: C0 = beta + beta^(1 - b) (1 -
/// beta)^b, beta homogeneous void fraction, b = (rho_g / rho_l)^0.1, v_gj = 2.9 (g sigma (rho_l -
/// rho_g) / rho_l^2)^0.25; Rouhani II: C0 = 1 + 0.2 (1 - x) (g D)^0.25 (rho_l / G)^0.5, v_gj = 1.18
/// (1 - x) (g sigma (rho_l - rho_g) / rho_l^2)^0.25
///
/// Domain: x finite in [0, 1]; sigma, mass_flux, diameter, g finite > 0 (else InvalidInput with the
/// name, in argument order); Phases rules
///
/// Spec citations (not read; no new source claim):
/// - source: "Gregory, G. A. and Scott, D. S.; Nicklin, D. J., Wilkes, J. O. and Davidson, J. F.;
/// Dix, G. E.; Rouhani, S. Z. and Axelsson, E. (papers, as commonly cited; the quoted forms)"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: published. Method: `docs/methods/void_drift.md#rouhani_axelsson_2_void_fraction`.
/// - formula: Rouhani (1970), Calculation of void volume fraction in the subcooled and quality boiling regions (the title as the spec of `void_drift` names it); locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
pub fn rouhani_axelsson_2_void_fraction<T: Float>(
    x: T,
    phases: Phases<T>,
    sigma: T,
    mass_flux: T,
    diameter: T,
    g: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_positive("sigma", sigma)?;
    check_positive("mass_flux", mass_flux)?;
    check_positive("diameter", diameter)?;
    check_positive("g", g)?;
    let w = T::ONE - x;
    let c0 = T::ONE
        + T::from_f64(0.2)
            * w
            * (g * diameter).sqrt().sqrt()
            * (phases.rho_liquid() / mass_flux).sqrt();
    let vgj = T::from_f64(1.18) * w * drift_scale(phases, sigma, g);
    drift_fraction(x, phases, mass_flux, c0, vgj)
}

/// `(g sigma (rho_liquid - rho_gas) / rho_liquid^2)^0.25` in the stable order.
fn drift_scale<T: Float>(phases: Phases<T>, sigma: T, g: T) -> T {
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    (g * sigma * ((rho_liquid - rho_gas) / rho_liquid) / rho_liquid)
        .sqrt()
        .sqrt()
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

// ---- uncertain form (module `crate::uncertain`) ----

use crate::uncertain::{
    Measured, MeasuredPhases, Meta, Propagated, Uncertain, UncertainError, flat, meta_of, no_slope,
    run_p, run_u,
};

/// Exact partial derivatives of `alpha = x / D`, `D = c0 (x + (1 - x) rho_gas / rho_liquid) +
/// rho_gas v / G`. Inputs: `x, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux, c0, drift_velocity`.
fn drift_flux_void_fraction_partials(a: &[f64; 8]) -> [f64; 8] {
    let [x, rl, rg, _, _, g, c0, v] = *a;
    let w = 1.0 - x;
    let d = c0 * (x + w * rg / rl) + rg * v / g;
    let dd = [
        c0 * (1.0 - rg / rl),
        -c0 * w * rg / (rl * rl),
        c0 * w / rl + v / g,
        0.0,
        0.0,
        -rg * v / (g * g),
        x + w * rg / rl,
        rg / g,
    ];
    let mut out = dd.map(|k| -x * k / (d * d));
    out[0] += 1.0 / d;
    out
}

fn drift_flux_void_fraction_meta(a: &[f64; 8]) -> Meta<8> {
    meta_of(
        [
            "x",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "mass_flux",
            "c0",
            "drift_velocity",
        ],
        no_slope!(
            "x",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "mass_flux",
            "c0",
            "drift_velocity"
        ),
        a,
        &[1],
        &[0],
        &[(6, 1.0)],
    )
}

/// `drift_flux_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the
/// plain function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of
/// the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to the void fraction. The plain call is unchanged. A
/// nominal value within 2 standard deviations of a limit of its range (`x` from 0 to 1, `c0` at least 1,
/// `drift_velocity` at least 0) gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::void_drift::drift_flux_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = drift_flux_void_fraction_u(m(0.3), ph, m(300.0), m(1.2), m(0.2)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`drift_flux_void_fraction`]: the plain call.
/// # References
/// - Same method as `drift_flux_void_fraction`; see its References.
pub fn drift_flux_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
    mass_flux: Measured<T>,
    c0: Measured<T>,
    drift_velocity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 8] = flat(&[&[x], &phases.parts(), &[mass_flux, c0, drift_velocity]]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &drift_flux_void_fraction_meta(&a),
        drift_flux_void_fraction::<T>(
            x.value(),
            phases.phases(),
            mass_flux.value(),
            c0.value(),
            drift_velocity.value(),
        ),
        drift_flux_void_fraction_partials,
    )
}

/// `drift_flux_void_fraction` with arrays of values and standard deviations and an optional correlation
/// matrix. It gives the output and the full gradient, also of an exact input. The phases are four
/// consecutive entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Usage
///
/// Use it when the inputs are in arrays, in the order of the plain function. The matrix must be
/// symmetric, with a diagonal of 1, and positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::void_drift::drift_flux_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 300.0, 1.2, 0.2];
/// let p = drift_flux_void_fraction_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`drift_flux_void_fraction`]: the plain call.
/// # References
/// - Same method as `drift_flux_void_fraction`; see its References.
pub fn drift_flux_void_fraction_propagate(
    values: &[f64; 8],
    std_devs: &[f64; 8],
    correlation: Option<&[[f64; 8]; 8]>,
) -> Result<Propagated<f64, 8>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4]).and_then(|ph| {
        drift_flux_void_fraction::<f64>(values[0], ph, values[5], values[6], values[7])
    });
    run_p(
        values,
        std_devs,
        correlation,
        &drift_flux_void_fraction_meta(values),
        plain,
        drift_flux_void_fraction_partials,
    )
}

// ---- uncertain forms of the correlations (part 4) ----

/// The slopes of the drift-flux form for `x`, `rho_liquid`, `rho_gas`, `mass_flux`, `c0` and the drift
/// velocity (in this order).
fn drift_core(x: f64, rl: f64, rg: f64, mass_flux: f64, c0: f64, v: f64) -> [f64; 6] {
    let p = drift_flux_void_fraction_partials(&[x, rl, rg, 0.0, 0.0, mass_flux, c0, v]);
    [p[0], p[1], p[2], p[5], p[6], p[7]]
}

/// Slope of `ln` of `g sigma (rho_liquid - rho_gas) / rho_liquid^2` for `rho_liquid` and `rho_gas`.
fn dln_scale(rl: f64, rg: f64) -> [f64; 2] {
    [1.0 / (rl - rg) - 2.0 / rl, -1.0 / (rl - rg)]
}

fn rouhani_axelsson_void_fraction_partials(a: &[f64; 8]) -> [f64; 8] {
    let [x, rl, rg, _, _, sigma, mass_flux, g] = *a;
    let w = 1.0 - x;
    let q4 = libm::pow(g * sigma * (rl - rg) / rl / rl, 0.25);
    let v = 1.18 * w * q4;
    let p = drift_core(x, rl, rg, mass_flux, 1.0 + 0.12 * w, v);
    let dq = dln_scale(rl, rg);
    [
        p[0] - 0.12 * p[4] - 1.18 * q4 * p[5],
        p[1] + p[5] * v * 0.25 * dq[0],
        p[2] + p[5] * v * 0.25 * dq[1],
        0.0,
        0.0,
        p[5] * v * 0.25 / sigma,
        p[3],
        p[5] * v * 0.25 / g,
    ]
}

fn gregory_scott_void_fraction_partials(a: &[f64; 5]) -> [f64; 5] {
    let p = drift_core(a[0], a[1], a[2], 1.0, 1.19, 0.0);
    [p[0], p[1], p[2], 0.0, 0.0]
}

fn nicklin_wilkes_davidson_void_fraction_partials(a: &[f64; 8]) -> [f64; 8] {
    let [x, rl, rg, _, _, mass_flux, diameter, g] = *a;
    let v = 0.35 * libm::sqrt(g * diameter);
    let p = drift_core(x, rl, rg, mass_flux, 1.2, v);
    [
        p[0],
        p[1],
        p[2],
        0.0,
        0.0,
        p[3],
        p[5] * v / (2.0 * diameter),
        p[5] * v / (2.0 * g),
    ]
}

/// Slopes of the distribution parameter of Dix for `x`, `rho_liquid` and `rho_gas`. At `x = 0` the
/// parameter is 0 and the slopes are taken as 0: the factor `x` of the void fraction makes the product
/// 0 (the slope of the parameter grows as `x^(-b)` with `b < 1`). At `x = 1` the slope in `x` is `-inf`.
fn dix_c0_partials(x: f64, rl: f64, rg: f64) -> [f64; 3] {
    if x == 0.0 {
        return [0.0; 3];
    }
    if x >= 1.0 {
        return [f64::NEG_INFINITY, 0.0, 0.0];
    }
    let w = 1.0 - x;
    let rho = rg / rl;
    let den = x + w * rho;
    let beta = x / den;
    let gamma = w * rho / den;
    let b = libm::pow(rho, 0.1);
    let main = libm::pow(beta, 1.0 - b) * libm::pow(gamma, b);
    let c_beta = 1.0 + (1.0 - b) * libm::pow(beta, -b) * libm::pow(gamma, b)
        - b * libm::pow(beta, 1.0 - b) * libm::pow(gamma, b - 1.0);
    let c_b = main * (libm::log(gamma) - libm::log(beta));
    let c_rho = c_beta * (-x * w / (den * den)) + c_b * 0.1 * b / rho;
    [c_beta * rho / (den * den), -c_rho * rho / rl, c_rho / rl]
}

fn dix_void_fraction_partials(a: &[f64; 8]) -> [f64; 8] {
    let [x, rl, rg, _, _, sigma, mass_flux, g] = *a;
    let ratio = rg / rl;
    let den = x + (1.0 - x) * ratio;
    let beta = x / den;
    let b = libm::pow(ratio, 0.1);
    let gamma = (1.0 - x) * ratio / den;
    let c0 = beta + libm::pow(beta, 1.0 - b) * libm::pow(gamma, b);
    let q4 = libm::pow(g * sigma * (rl - rg) / rl / rl, 0.25);
    let v = 2.9 * q4;
    let p = drift_core(x, rl, rg, mass_flux, c0, v);
    let c = dix_c0_partials(x, rl, rg);
    let dq = dln_scale(rl, rg);
    // p[4] is 0 or negative; at x = 1 the product with the infinite slope is infinite.
    [
        p[0] + p[4] * c[0],
        p[1] + p[4] * c[1] + p[5] * v * 0.25 * dq[0],
        p[2] + p[4] * c[2] + p[5] * v * 0.25 * dq[1],
        0.0,
        0.0,
        p[5] * v * 0.25 / sigma,
        p[3],
        p[5] * v * 0.25 / g,
    ]
}

fn rouhani_axelsson_2_void_fraction_partials(a: &[f64; 9]) -> [f64; 9] {
    let [x, rl, rg, _, _, sigma, mass_flux, diameter, g] = *a;
    let w = 1.0 - x;
    let k = 0.2 * libm::pow(g * diameter, 0.25) * libm::sqrt(rl / mass_flux);
    let q4 = libm::pow(g * sigma * (rl - rg) / rl / rl, 0.25);
    let v = 1.18 * w * q4;
    let p = drift_core(x, rl, rg, mass_flux, 1.0 + k * w, v);
    let dq = dln_scale(rl, rg);
    [
        p[0] - k * p[4] - 1.18 * q4 * p[5],
        p[1] + p[4] * k * w / (2.0 * rl) + p[5] * v * 0.25 * dq[0],
        p[2] + p[5] * v * 0.25 * dq[1],
        0.0,
        0.0,
        p[5] * v * 0.25 / sigma,
        p[3] - p[4] * k * w / (2.0 * mass_flux),
        p[4] * k * w / (4.0 * diameter),
        p[4] * k * w / (4.0 * g) + p[5] * v * 0.25 / g,
    ]
}

fn rouhani_axelsson_void_fraction_meta(a: &[f64; 8]) -> Meta<8> {
    meta_of(
        [
            "x",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "sigma",
            "mass_flux",
            "g",
        ],
        no_slope!(
            "x",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "sigma",
            "mass_flux",
            "g"
        ),
        a,
        &[1],
        &[0],
        &[],
    )
}

/// `rouhani_axelsson_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the
/// plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to the void fraction. The plain call is unchanged.
/// A nominal value within 2 standard deviations of a limit of its range (`x` from 0 to 1, the densities
/// and the viscosities ordered as `Phases::new` wants) gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::void_drift::rouhani_axelsson_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = rouhani_axelsson_void_fraction_u(m(0.3), ph, m(0.07), m(300.0), m(9.81)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`rouhani_axelsson_void_fraction`]: the plain call.
/// # References
/// - Same method as `rouhani_axelsson_void_fraction`; see its References.
pub fn rouhani_axelsson_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
    sigma: Measured<T>,
    mass_flux: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 8] = flat(&[&[x], &phases.parts(), &[sigma, mass_flux, g]]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &rouhani_axelsson_void_fraction_meta(&a),
        rouhani_axelsson_void_fraction::<T>(
            x.value(),
            phases.phases(),
            sigma.value(),
            mass_flux.value(),
            g.value(),
        ),
        rouhani_axelsson_void_fraction_partials,
    )
}

/// `rouhani_axelsson_void_fraction` with arrays of values and standard deviations and an optional correlation matrix. It gives
/// the output and the full gradient, also of an exact input. The phases are four consecutive entries:
/// `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Usage
///
/// Use it when the inputs are in arrays, in the order of the plain function. The matrix must be
/// symmetric, with a diagonal of 1, and positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::void_drift::rouhani_axelsson_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 0.07, 300.0, 9.81];
/// let p = rouhani_axelsson_void_fraction_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`rouhani_axelsson_void_fraction`]: the plain call.
/// # References
/// - Same method as `rouhani_axelsson_void_fraction`; see its References.
pub fn rouhani_axelsson_void_fraction_propagate(
    values: &[f64; 8],
    std_devs: &[f64; 8],
    correlation: Option<&[[f64; 8]; 8]>,
) -> Result<Propagated<f64, 8>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4]).and_then(|ph| {
        rouhani_axelsson_void_fraction::<f64>(values[0], ph, values[5], values[6], values[7])
    });
    run_p(
        values,
        std_devs,
        correlation,
        &rouhani_axelsson_void_fraction_meta(values),
        plain,
        rouhani_axelsson_void_fraction_partials,
    )
}

fn gregory_scott_void_fraction_meta(a: &[f64; 5]) -> Meta<5> {
    meta_of(
        ["x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        no_slope!("x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"),
        a,
        &[1],
        &[0],
        &[],
    )
}

/// `gregory_scott_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the
/// plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to the void fraction. The plain call is unchanged.
/// A nominal value within 2 standard deviations of a limit of its range (`x` from 0 to 1, the densities
/// and the viscosities ordered as `Phases::new` wants) gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::void_drift::gregory_scott_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = gregory_scott_void_fraction_u(m(0.3), ph).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gregory_scott_void_fraction`]: the plain call.
/// # References
/// - Same method as `gregory_scott_void_fraction`; see its References.
pub fn gregory_scott_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 5] = flat(&[&[x], &phases.parts()]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &gregory_scott_void_fraction_meta(&a),
        gregory_scott_void_fraction::<T>(x.value(), phases.phases()),
        gregory_scott_void_fraction_partials,
    )
}

/// `gregory_scott_void_fraction` with arrays of values and standard deviations and an optional correlation matrix. It gives
/// the output and the full gradient, also of an exact input. The phases are four consecutive entries:
/// `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Usage
///
/// Use it when the inputs are in arrays, in the order of the plain function. The matrix must be
/// symmetric, with a diagonal of 1, and positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::void_drift::gregory_scott_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let p = gregory_scott_void_fraction_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gregory_scott_void_fraction`]: the plain call.
/// # References
/// - Same method as `gregory_scott_void_fraction`; see its References.
pub fn gregory_scott_void_fraction_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| gregory_scott_void_fraction::<f64>(values[0], ph));
    run_p(
        values,
        std_devs,
        correlation,
        &gregory_scott_void_fraction_meta(values),
        plain,
        gregory_scott_void_fraction_partials,
    )
}

fn nicklin_wilkes_davidson_void_fraction_meta(a: &[f64; 8]) -> Meta<8> {
    meta_of(
        [
            "x",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "mass_flux",
            "diameter",
            "g",
        ],
        no_slope!(
            "x",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "mass_flux",
            "diameter",
            "g"
        ),
        a,
        &[1],
        &[0],
        &[],
    )
}

/// `nicklin_wilkes_davidson_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the
/// plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to the void fraction. The plain call is unchanged.
/// A nominal value within 2 standard deviations of a limit of its range (`x` from 0 to 1, the densities
/// and the viscosities ordered as `Phases::new` wants) gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::void_drift::nicklin_wilkes_davidson_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = nicklin_wilkes_davidson_void_fraction_u(m(0.3), ph, m(300.0), m(0.05), m(9.81)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`nicklin_wilkes_davidson_void_fraction`]: the plain call.
/// # References
/// - Same method as `nicklin_wilkes_davidson_void_fraction`; see its References.
pub fn nicklin_wilkes_davidson_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
    mass_flux: Measured<T>,
    diameter: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 8] = flat(&[&[x], &phases.parts(), &[mass_flux, diameter, g]]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &nicklin_wilkes_davidson_void_fraction_meta(&a),
        nicklin_wilkes_davidson_void_fraction::<T>(
            x.value(),
            phases.phases(),
            mass_flux.value(),
            diameter.value(),
            g.value(),
        ),
        nicklin_wilkes_davidson_void_fraction_partials,
    )
}

/// `nicklin_wilkes_davidson_void_fraction` with arrays of values and standard deviations and an optional correlation matrix. It gives
/// the output and the full gradient, also of an exact input. The phases are four consecutive entries:
/// `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Usage
///
/// Use it when the inputs are in arrays, in the order of the plain function. The matrix must be
/// symmetric, with a diagonal of 1, and positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::void_drift::nicklin_wilkes_davidson_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 300.0, 0.05, 9.81];
/// let p = nicklin_wilkes_davidson_void_fraction_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`nicklin_wilkes_davidson_void_fraction`]: the plain call.
/// # References
/// - Same method as `nicklin_wilkes_davidson_void_fraction`; see its References.
pub fn nicklin_wilkes_davidson_void_fraction_propagate(
    values: &[f64; 8],
    std_devs: &[f64; 8],
    correlation: Option<&[[f64; 8]; 8]>,
) -> Result<Propagated<f64, 8>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4]).and_then(|ph| {
        nicklin_wilkes_davidson_void_fraction::<f64>(values[0], ph, values[5], values[6], values[7])
    });
    run_p(
        values,
        std_devs,
        correlation,
        &nicklin_wilkes_davidson_void_fraction_meta(values),
        plain,
        nicklin_wilkes_davidson_void_fraction_partials,
    )
}

fn dix_void_fraction_meta(a: &[f64; 8]) -> Meta<8> {
    meta_of(
        [
            "x",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "sigma",
            "mass_flux",
            "g",
        ],
        no_slope!(
            "x",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "sigma",
            "mass_flux",
            "g"
        ),
        a,
        &[1],
        &[0],
        &[],
    )
}

/// `dix_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the
/// plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to the void fraction. The plain call is unchanged.
/// A nominal value within 2 standard deviations of a limit of its range (`x` from 0 to 1, the densities
/// and the viscosities ordered as `Phases::new` wants) gives the `near_limit` warning. The slope in `x` is infinite at `x = 1`, the edge of the range: an input `x` with a standard deviation there gives an unavailable output.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::void_drift::dix_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = dix_void_fraction_u(m(0.3), ph, m(0.07), m(300.0), m(9.81)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`dix_void_fraction`]: the plain call.
/// # References
/// - Same method as `dix_void_fraction`; see its References.
pub fn dix_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
    sigma: Measured<T>,
    mass_flux: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 8] = flat(&[&[x], &phases.parts(), &[sigma, mass_flux, g]]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &dix_void_fraction_meta(&a),
        dix_void_fraction::<T>(
            x.value(),
            phases.phases(),
            sigma.value(),
            mass_flux.value(),
            g.value(),
        ),
        dix_void_fraction_partials,
    )
}

/// `dix_void_fraction` with arrays of values and standard deviations and an optional correlation matrix. It gives
/// the output and the full gradient, also of an exact input. The phases are four consecutive entries:
/// `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Usage
///
/// Use it when the inputs are in arrays, in the order of the plain function. The matrix must be
/// symmetric, with a diagonal of 1, and positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::void_drift::dix_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 0.07, 300.0, 9.81];
/// let p = dix_void_fraction_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`dix_void_fraction`]: the plain call.
/// # References
/// - Same method as `dix_void_fraction`; see its References.
pub fn dix_void_fraction_propagate(
    values: &[f64; 8],
    std_devs: &[f64; 8],
    correlation: Option<&[[f64; 8]; 8]>,
) -> Result<Propagated<f64, 8>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| dix_void_fraction::<f64>(values[0], ph, values[5], values[6], values[7]));
    run_p(
        values,
        std_devs,
        correlation,
        &dix_void_fraction_meta(values),
        plain,
        dix_void_fraction_partials,
    )
}

fn rouhani_axelsson_2_void_fraction_meta(a: &[f64; 9]) -> Meta<9> {
    meta_of(
        [
            "x",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "sigma",
            "mass_flux",
            "diameter",
            "g",
        ],
        no_slope!(
            "x",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "sigma",
            "mass_flux",
            "diameter",
            "g"
        ),
        a,
        &[1],
        &[0],
        &[],
    )
}

/// `rouhani_axelsson_2_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the
/// plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to the void fraction. The plain call is unchanged.
/// A nominal value within 2 standard deviations of a limit of its range (`x` from 0 to 1, the densities
/// and the viscosities ordered as `Phases::new` wants) gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::void_drift::rouhani_axelsson_2_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = rouhani_axelsson_2_void_fraction_u(m(0.3), ph, m(0.07), m(300.0), m(0.05), m(9.81)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`rouhani_axelsson_2_void_fraction`]: the plain call.
/// # References
/// - Same method as `rouhani_axelsson_2_void_fraction`; see its References.
pub fn rouhani_axelsson_2_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
    sigma: Measured<T>,
    mass_flux: Measured<T>,
    diameter: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 9] = flat(&[&[x], &phases.parts(), &[sigma, mass_flux, diameter, g]]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &rouhani_axelsson_2_void_fraction_meta(&a),
        rouhani_axelsson_2_void_fraction::<T>(
            x.value(),
            phases.phases(),
            sigma.value(),
            mass_flux.value(),
            diameter.value(),
            g.value(),
        ),
        rouhani_axelsson_2_void_fraction_partials,
    )
}

/// `rouhani_axelsson_2_void_fraction` with arrays of values and standard deviations and an optional correlation matrix. It gives
/// the output and the full gradient, also of an exact input. The phases are four consecutive entries:
/// `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Usage
///
/// Use it when the inputs are in arrays, in the order of the plain function. The matrix must be
/// symmetric, with a diagonal of 1, and positive semidefinite.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::void_drift::rouhani_axelsson_2_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 0.07, 300.0, 0.05, 9.81];
/// let p = rouhani_axelsson_2_void_fraction_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`rouhani_axelsson_2_void_fraction`]: the plain call.
/// # References
/// - Same method as `rouhani_axelsson_2_void_fraction`; see its References.
pub fn rouhani_axelsson_2_void_fraction_propagate(
    values: &[f64; 9],
    std_devs: &[f64; 9],
    correlation: Option<&[[f64; 9]; 9]>,
) -> Result<Propagated<f64, 9>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4]).and_then(|ph| {
        rouhani_axelsson_2_void_fraction::<f64>(
            values[0], ph, values[5], values[6], values[7], values[8],
        )
    });
    run_p(
        values,
        std_devs,
        correlation,
        &rouhani_axelsson_2_void_fraction_meta(values),
        plain,
        rouhani_axelsson_2_void_fraction_partials,
    )
}

#[rustfmt::skip]
#[path = "generated/void_drift.rs"]
mod forms;
pub use forms::*;
