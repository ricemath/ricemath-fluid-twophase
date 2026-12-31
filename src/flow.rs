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
    Error, check_between, check_finite, check_fraction, check_non_negative, check_positive, value,
};
use crate::float::Float;
use crate::phases::Phases;

/// Computes the gas share of mass flow from its area share.
/// Use it to invert the drift-flux model with known distribution and drift parameters.
///
/// Returns the quality from a drift-flux void fraction.
///
/// The fraction must lie in `[0, 1]`; `mass_flux` and `c0` must be positive,
/// with `c0 >= 1`, and `drift_velocity` must be non-negative. If the inverse
/// has no quality in `[0, 1]`, returns [`Error::NoValue`].
///
/// # Usage
///
/// Use this when a drift-flux void fraction is known and the mass quality is needed.
/// Densities and flux must use consistent units.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `alpha`, `mass_flux`, `c0` or
/// `drift_velocity`, checked in that order. Returns [`Error::NoValue`] if the
/// inverse denominator is non-positive or the result is outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{flow::drift_flux_quality, Phases};
/// let phases = Phases::new(1000.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(drift_flux_quality(0.5, phases, 300.0, 1.0, 0.0)?, 0.5 * 0.002 / (1.0 - 0.5 * 0.998));
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
///
/// # See also
///
/// - [`crate::void_drift::drift_flux_void_fraction`]: the forward drift-flux relation.
/// - [`slip_quality`]: quality from void fraction and slip.
/// - Reading: [Vapor quality](https://en.wikipedia.org/wiki/Vapor_quality), background on the method.
/// # References
/// - Kind: derived. Method: `docs/methods/flow.md#drift_flux_quality`.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/flow_2.yaml`; shared relations for [drift_flux_quality, total_superficial_velocity].
///
/// Formula: x = alpha (c0 q + d) / (1 - alpha c0 p), q = rho_g / rho_l, p = (rho_l - rho_g) /
/// rho_l, d = rho_g drift_velocity / G; j = G x / rho_g + G (1 - x) / rho_l
///
/// Domain: alpha and x finite in [0, 1]; mass_flux finite > 0 for drift_flux_quality and >= 0 for
/// total_superficial_velocity; c0 finite >= 1; drift_velocity finite >= 0; a non-positive inverse
/// denominator or x > 1 gives NoValue; phases follow Phases::new
///
/// Spec citations (not read; no new source claim):
/// - source: "drift-flux relation (commonly quoted form; inverse derived algebraically)"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn drift_flux_quality<T: Float>(
    alpha: T,
    phases: Phases<T>,
    mass_flux: T,
    c0: T,
    drift_velocity: T,
) -> Result<T, Error> {
    check_fraction("alpha", alpha, false)?;
    check_positive("mass_flux", mass_flux)?;
    check_between("c0", c0, 1.0, f64::MAX)?;
    check_non_negative("drift_velocity", drift_velocity)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let q = rho_gas / rho_liquid;
    let p = (rho_liquid - rho_gas) / rho_liquid;
    let d = rho_gas * drift_velocity / mass_flux;
    let denominator = T::ONE - alpha * c0 * p;
    if denominator <= T::ZERO {
        return Err(Error::NoValue {
            reason: "no quality gives this drift-flux void fraction",
        });
    }
    let x = alpha * (c0 * q + d) / denominator;
    if !x.is_finite() {
        return Err(Error::NoValue {
            reason: "no quality gives this drift-flux void fraction",
        });
    }
    if x > T::ONE {
        return Err(Error::NoValue {
            reason: "no quality gives this drift-flux void fraction",
        });
    }
    value(x)
}

/// Computes the combined volume flow per unit pipe area.
/// Use it as the total superficial velocity in flow calculations.
///
/// Returns total superficial velocity `G * x / rho_gas + G * (1 - x) / rho_liquid`.
///
/// # Usage
///
/// Use this for the sum of the phase superficial velocities. Quality must be in
/// `[0, 1]`, and mass flux must be finite and non-negative.
///
/// Units: with SI inputs (kg/m^3 densities, kg/(m^2 s) mass flux) the result is in m/s.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x` or `mass_flux`, checked in that
/// order. Returns [`Error::NoValue`] if the computed velocity is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{flow::total_superficial_velocity, Phases};
/// let phases = Phases::new(1000.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(total_superficial_velocity(0.5, phases, 100.0)?, 25.05);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
///
/// # See also
///
/// - [`superficial_gas_velocity`]: gas phase contribution.
/// - [`superficial_liquid_velocity`]: liquid phase contribution.
/// - Reading: [Superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity), background on the method.
/// # References
/// - Kind: definition. Method: `docs/methods/flow.md#total_superficial_velocity`.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/flow_2.yaml`; shared relations for [drift_flux_quality, total_superficial_velocity].
///
/// Formula: x = alpha (c0 q + d) / (1 - alpha c0 p), q = rho_g / rho_l, p = (rho_l - rho_g) /
/// rho_l, d = rho_g drift_velocity / G; j = G x / rho_g + G (1 - x) / rho_l
///
/// Domain: alpha and x finite in [0, 1]; mass_flux finite > 0 for drift_flux_quality and >= 0 for
/// total_superficial_velocity; c0 finite >= 1; drift_velocity finite >= 0; a non-positive inverse
/// denominator or x > 1 gives NoValue; phases follow Phases::new
///
/// Spec citations (not read; no new source claim):
/// - source: "drift-flux relation (commonly quoted form; inverse derived algebraically)"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn total_superficial_velocity<T: Float>(
    x: T,
    phases: Phases<T>,
    mass_flux: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_non_negative("mass_flux", mass_flux)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    value(mass_flux * x / rho_gas + mass_flux * (T::ONE - x) / rho_liquid)
}

/// Computes the gas volume flow per unit pipe area.
/// Use it when a model needs gas superficial velocity rather than the actual gas speed.
///
/// Returns the superficial gas velocity `mass_flux * x / rho_gas`.
///
/// Quality `x` must be finite in `[0, 1]`, and `mass_flux` finite and non-negative.
/// Properties in `phases` are already checked.
///
/// # Usage
///
/// Use it for the gas velocity as if the gas filled the whole pipe section.
/// For the actual gas velocity (needs a void fraction) use `gas_velocity`.
/// Inputs: `x` (mass fraction) in `[0, 1]`; `mass_flux >= 0` (total, for example
/// kg/(m^2 s)); densities in `phases` in matching units (kg/m^3 gives m/s).
/// Common mistakes: mass flow rate (kg/s) instead of mass flux, or `x` in percent.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or is outside `[0, 1]`;
/// [`Error::InvalidInput`] `"mass_flux"` when it is not finite or is negative;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{superficial_gas_velocity, Phases};
/// let p = Phases::new(1000.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(superficial_gas_velocity(0.5, p, 100.0)?, 25.0);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
///
/// # See also
///
/// - [`superficial_liquid_velocity`]: the same quantity of the other phase.
/// - [`gas_velocity`](crate::gas_velocity): the actual velocity in the phase area.
/// - Reading: [Superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity), background on the method.
/// # References
/// - Kind: definition. Method: `docs/methods/flow.md#superficial_gas_velocity`.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/flow.yaml`; shared relations for [superficial_gas_velocity,
/// superficial_liquid_velocity, equilibrium_quality, slip_quality, slip_ratio].
///
/// Formula: j_g = G x / rho_g; j_l = G (1 - x) / rho_l; x_e = (h - h_l) / (h_g - h_l); x = alpha S
/// rho_g / (alpha S rho_g + (1 - alpha) rho_l); S = x (1 - alpha) rho_l / ((1 - x) alpha rho_g)
///
/// Domain: x finite in [0, 1] (in (0, 1) for slip_ratio); alpha finite in [0, 1] (in (0, 1) for
/// slip_ratio); mass_flux finite >= 0; slip finite > 0; enthalpies finite and h_gas > h_liquid
/// (else InvalidInput h_gas); x_e is not clamped
///
/// Spec citations (not read; no new source claim):
/// - source: "Collier, J. G. and Thome, J. R., Convective Boiling and Condensation (book; the
/// definitions of the flow quantities)"
/// locator: "missing"
/// read: none
/// work: collier-thome
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn superficial_gas_velocity<T: Float>(
    x: T,
    phases: Phases<T>,
    mass_flux: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_non_negative("mass_flux", mass_flux)?;
    value(mass_flux * x / phases.rho_gas())
}

/// Computes the liquid volume flow per unit pipe area.
/// Use it when a model needs liquid superficial velocity rather than the actual liquid speed.
///
/// Returns the superficial liquid velocity `mass_flux * (1 - x) / rho_liquid`.
///
/// Quality `x` must be finite in `[0, 1]`, and `mass_flux` finite and non-negative.
/// Properties in `phases` are already checked.
///
/// # Usage
///
/// Use it for the liquid velocity as if the liquid filled the whole pipe section.
/// For the actual liquid velocity (needs a void fraction) use `liquid_velocity`.
/// Inputs: `x` (mass fraction) in `[0, 1]`; `mass_flux >= 0` (total, for example
/// kg/(m^2 s)); densities in `phases` in matching units (kg/m^3 gives m/s).
/// Common mistakes: mass flow rate (kg/s) instead of mass flux, or `x` in percent.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or is outside `[0, 1]`;
/// [`Error::InvalidInput`] `"mass_flux"` when it is not finite or is negative;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{superficial_liquid_velocity, Phases};
/// let p = Phases::new(1000.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(superficial_liquid_velocity(0.5, p, 1000.0)?, 0.5);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
///
/// # See also
///
/// - [`superficial_gas_velocity`]: the same quantity of the other phase.
/// - [`liquid_velocity`](crate::liquid_velocity): the actual velocity in the phase area.
/// - Reading: [Superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity), background on the method.
/// # References
/// - Kind: definition. Method: `docs/methods/flow.md#superficial_liquid_velocity`.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/flow.yaml`; shared relations for [superficial_gas_velocity,
/// superficial_liquid_velocity, equilibrium_quality, slip_quality, slip_ratio].
///
/// Formula: j_g = G x / rho_g; j_l = G (1 - x) / rho_l; x_e = (h - h_l) / (h_g - h_l); x = alpha S
/// rho_g / (alpha S rho_g + (1 - alpha) rho_l); S = x (1 - alpha) rho_l / ((1 - x) alpha rho_g)
///
/// Domain: x finite in [0, 1] (in (0, 1) for slip_ratio); alpha finite in [0, 1] (in (0, 1) for
/// slip_ratio); mass_flux finite >= 0; slip finite > 0; enthalpies finite and h_gas > h_liquid
/// (else InvalidInput h_gas); x_e is not clamped
///
/// Spec citations (not read; no new source claim):
/// - source: "Collier, J. G. and Thome, J. R., Convective Boiling and Condensation (book; the
/// definitions of the flow quantities)"
/// locator: "missing"
/// read: none
/// work: collier-thome
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn superficial_liquid_velocity<T: Float>(
    x: T,
    phases: Phases<T>,
    mass_flux: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_non_negative("mass_flux", mass_flux)?;
    value(mass_flux * (T::ONE - x) / phases.rho_liquid())
}

/// Computes the equilibrium gas mass share from heat content.
/// Use it when mixture and saturated-phase enthalpies are known.
///
/// Returns the equilibrium quality `(enthalpy - h_liquid) / (h_gas - h_liquid)`.
///
/// All enthalpies must be finite, with `h_gas > h_liquid`. The result is not clamped:
/// subcooled liquid gives a negative quality and superheated gas a quality above one.
///
/// # Usage
///
/// Use it for the thermodynamic quality from enthalpies. For the quality from a
/// void fraction use `slip_quality`.
/// Inputs: finite specific enthalpies in one unit (for example J/kg), `h_gas > h_liquid`
/// (saturated values). Outside saturation the result is below 0 or above 1 (no clamp).
/// Common mistakes: to mix J/kg and kJ/kg, or to pass a result outside `[0, 1]` to a
/// function that needs `x` in that range.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"enthalpy"`, `"h_liquid"` or `"h_gas"` when it is not finite;
/// [`Error::InvalidInput`] `"h_gas"` when `h_gas <= h_liquid`;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::equilibrium_quality;
/// assert_eq!(equilibrium_quality(3.0_f64, 2.0, 4.0)?, 0.5);
/// assert_eq!(equilibrium_quality(1.0_f64, 2.0, 4.0)?, -0.5);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
///
/// # See also
///
/// - [`slip_quality`]: flow quality from a void fraction.
/// - [`homogeneous_void_fraction`](crate::homogeneous_void_fraction): void fraction from a quality in `[0, 1]`.
/// - [`superficial_gas_velocity`]: takes a quality in `[0, 1]`.
/// - Reading: [Vapor quality](https://en.wikipedia.org/wiki/Vapor_quality), background on the method.
/// # References
/// - Kind: definition. Method: `docs/methods/flow.md#equilibrium_quality`.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/flow.yaml`; shared relations for [superficial_gas_velocity,
/// superficial_liquid_velocity, equilibrium_quality, slip_quality, slip_ratio].
///
/// Formula: j_g = G x / rho_g; j_l = G (1 - x) / rho_l; x_e = (h - h_l) / (h_g - h_l); x = alpha S
/// rho_g / (alpha S rho_g + (1 - alpha) rho_l); S = x (1 - alpha) rho_l / ((1 - x) alpha rho_g)
///
/// Domain: x finite in [0, 1] (in (0, 1) for slip_ratio); alpha finite in [0, 1] (in (0, 1) for
/// slip_ratio); mass_flux finite >= 0; slip finite > 0; enthalpies finite and h_gas > h_liquid
/// (else InvalidInput h_gas); x_e is not clamped
///
/// Spec citations (not read; no new source claim):
/// - source: "Collier, J. G. and Thome, J. R., Convective Boiling and Condensation (book; the
/// definitions of the flow quantities)"
/// locator: "missing"
/// read: none
/// work: collier-thome
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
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

/// Computes the gas share of mass flow from its area share.
/// Use it when the gas-to-liquid speed ratio is known.
///
/// Returns quality `a / (a + (1 - alpha) * rho_liquid)`, where
/// `a = alpha * slip * rho_gas`, the inverse of [`crate::basic::slip_void_fraction`].
///
/// Void fraction `alpha` must be finite in `[0, 1]`, and `slip` finite and positive.
/// Properties in `phases` are already checked.
///
/// # Usage
///
/// Use it for the quality from a void fraction and a known slip ratio. For the slip
/// ratio from `x` and `alpha` use `slip_ratio`; from enthalpies, `equilibrium_quality`.
/// Inputs: `alpha` (area fraction) in `[0, 1]`; `slip` (gas over liquid velocity) `> 0`;
/// both without unit; densities in `phases` in one unit.
/// Common mistakes: to give the quality as `alpha`, or `slip` as liquid over gas.
///
/// Units: `alpha`, `slip` and the result are dimensionless.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"alpha"` when it is not finite or is outside `[0, 1]`;
/// [`Error::InvalidInput`] `"slip"` when it is not finite or is not greater than 0;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{slip_quality, Phases};
/// let p = Phases::new(4.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(slip_quality(0.5, p, 2.0)?, 0.5);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
///
/// # See also
///
/// - [`slip_void_fraction`](crate::slip_void_fraction): the inverse: `alpha` from `x`.
/// - [`slip_ratio`]: `S` from `x` and `alpha`.
/// - [`equilibrium_quality`]: quality from enthalpies.
/// - Reading: [Vapor quality](https://en.wikipedia.org/wiki/Vapor_quality), background on the method.
/// # References
/// - Kind: derived. Method: `docs/methods/flow.md#slip_quality`.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/flow.yaml`; shared relations for [superficial_gas_velocity,
/// superficial_liquid_velocity, equilibrium_quality, slip_quality, slip_ratio].
///
/// Formula: j_g = G x / rho_g; j_l = G (1 - x) / rho_l; x_e = (h - h_l) / (h_g - h_l); x = alpha S
/// rho_g / (alpha S rho_g + (1 - alpha) rho_l); S = x (1 - alpha) rho_l / ((1 - x) alpha rho_g)
///
/// Domain: x finite in [0, 1] (in (0, 1) for slip_ratio); alpha finite in [0, 1] (in (0, 1) for
/// slip_ratio); mass_flux finite >= 0; slip finite > 0; enthalpies finite and h_gas > h_liquid
/// (else InvalidInput h_gas); x_e is not clamped
///
/// Spec citations (not read; no new source claim):
/// - source: "Collier, J. G. and Thome, J. R., Convective Boiling and Condensation (book; the
/// definitions of the flow quantities)"
/// locator: "missing"
/// read: none
/// work: collier-thome
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn slip_quality<T: Float>(alpha: T, phases: Phases<T>, slip: T) -> Result<T, Error> {
    check_fraction("alpha", alpha, false)?;
    check_positive("slip", slip)?;
    let a = alpha * slip * phases.rho_gas();
    value(a / (a + (T::ONE - alpha) * phases.rho_liquid()))
}

/// Computes the gas speed divided by the liquid speed.
/// Use it when gas mass share and area share are known.
///
/// Returns slip ratio `(x * (1 - alpha)) / ((1 - x) * alpha) * (rho_liquid / rho_gas)`.
///
/// Quality `x` and void fraction `alpha` must both be finite and strictly between zero
/// and one. Properties in `phases` are already checked.
///
/// # Usage
///
/// Use it for the slip ratio from a quality and a known void fraction. For `alpha`
/// from a known slip ratio use `slip_void_fraction`.
/// Inputs: `x` and `alpha` strictly between 0 and 1, no unit; densities in `phases` in
/// one unit.
/// Common mistakes: to swap `x` and `alpha`, or to pass the end values 0 or 1.
///
/// Units: `x`, `alpha` and the result are dimensionless.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` or `"alpha"` when it is not finite or is not strictly between
/// 0 and 1;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{slip_ratio, Phases};
/// let p = Phases::new(4.0_f64, 2.0, 1e-3, 1e-5)?;
/// assert_eq!(slip_ratio(0.5, 0.5, p)?, 2.0);
/// # Ok::<(), ricemath_fluid_twophase::Error>(())
/// ```
///
/// # See also
///
/// - [`slip_void_fraction`](crate::slip_void_fraction): `alpha` from `x` and `S`.
/// - [`slip_quality`]: `x` from `alpha` and `S`.
/// - [`gas_velocity`](crate::gas_velocity): the actual gas velocity.
/// - [`liquid_velocity`](crate::liquid_velocity): the actual liquid velocity.
/// - Reading: [Slip ratio](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)), background on the method.
/// # References
/// - Kind: derived. Method: `docs/methods/flow.md#slip_ratio`.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/flow.yaml`; shared relations for [superficial_gas_velocity,
/// superficial_liquid_velocity, equilibrium_quality, slip_quality, slip_ratio].
///
/// Formula: j_g = G x / rho_g; j_l = G (1 - x) / rho_l; x_e = (h - h_l) / (h_g - h_l); x = alpha S
/// rho_g / (alpha S rho_g + (1 - alpha) rho_l); S = x (1 - alpha) rho_l / ((1 - x) alpha rho_g)
///
/// Domain: x finite in [0, 1] (in (0, 1) for slip_ratio); alpha finite in [0, 1] (in (0, 1) for
/// slip_ratio); mass_flux finite >= 0; slip finite > 0; enthalpies finite and h_gas > h_liquid
/// (else InvalidInput h_gas); x_e is not clamped
///
/// Spec citations (not read; no new source claim):
/// - source: "Collier, J. G. and Thome, J. R., Convective Boiling and Condensation (book; the
/// definitions of the flow quantities)"
/// locator: "missing"
/// read: none
/// work: collier-thome
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn slip_ratio<T: Float>(x: T, alpha: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, true)?;
    check_fraction("alpha", alpha, true)?;
    value(
        (x * (T::ONE - alpha)) / ((T::ONE - x) * alpha) * (phases.rho_liquid() / phases.rho_gas()),
    )
}

// ---- uncertain forms (module `crate::uncertain`) ----

use crate::uncertain::{
    Measured, MeasuredPhases, Meta, Propagated, Uncertain, UncertainError, no_slope, run_p, run_u,
};

const DRIFT_FLUX_QUALITY_NAMES: [&str; 8] = [
    "alpha",
    "rho_liquid",
    "rho_gas",
    "mu_liquid",
    "mu_gas",
    "mass_flux",
    "c0",
    "drift_velocity",
];

const DRIFT_FLUX_QUALITY_REASONS: [&str; 8] = no_slope!(
    "alpha",
    "rho_liquid",
    "rho_gas",
    "mu_liquid",
    "mu_gas",
    "mass_flux",
    "c0",
    "drift_velocity"
);

fn drift_flux_quality_meta(a: &[f64; 8]) -> Meta<8> {
    let _ = a;
    Meta {
        names: DRIFT_FLUX_QUALITY_NAMES,
        reasons: DRIFT_FLUX_QUALITY_REASONS,
        lo: [0.0, a[2], 0.0, a[4], 0.0, 0.0, 1.0, 0.0],
        hi: [
            1.0,
            f64::INFINITY,
            a[1],
            f64::INFINITY,
            a[3],
            f64::INFINITY,
            f64::INFINITY,
            f64::INFINITY,
        ],
    }
}

fn drift_flux_quality_gradient(a: &[f64; 8]) -> [f64; 8] {
    let [
        alpha,
        rho_liquid,
        rho_gas,
        _mu_liquid,
        _mu_gas,
        mass_flux,
        c0,
        drift_velocity,
    ] = *a;
    let q = rho_gas / rho_liquid;
    let p = 1.0 - q;
    let d = rho_gas * drift_velocity / mass_flux;
    let den = 1.0 - alpha * c0 * p;
    let x = alpha * (c0 * q + d) / den;
    let dq_liquid = -rho_gas / (rho_liquid * rho_liquid);
    let dq_gas = 1.0 / rho_liquid;
    [
        (c0 * q + d) / (den * den),
        alpha * c0 * dq_liquid / den - x * alpha * c0 * dq_liquid / den,
        alpha * (c0 * dq_gas + drift_velocity / mass_flux) / den - x * alpha * c0 * dq_gas / den,
        0.0,
        0.0,
        -alpha * d / (mass_flux * den),
        alpha * q / den + x * alpha * p / den,
        alpha * rho_gas / (mass_flux * den),
    ]
}

/// `drift_flux_quality` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the plain result.
/// Quality from a drift-flux void fraction.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `drift_flux_quality`. The plain call is unchanged;
/// give one `Measured` for each input: `alpha`, `phases`, `mass_flux`, `c0`, `drift_velocity`. A standard deviation has the unit of its input.
/// A nominal value within 2 standard deviations of a limit of its range gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::flow::drift_flux_quality_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = drift_flux_quality_u(
///     m(0.5),
///     Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap(),
///     m(300.0),
///     m(1.2),
///     m(0.2)
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`drift_flux_quality`]: the plain call.
/// # References
/// - Same method as `drift_flux_quality`; see its References.
pub fn drift_flux_quality_u<T: Float>(
    alpha: Measured<T>,
    phases: MeasuredPhases<T>,
    mass_flux: Measured<T>,
    c0: Measured<T>,
    drift_velocity: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let ph = phases.parts();
    let m = [
        alpha,
        ph[0],
        ph[1],
        ph[2],
        ph[3],
        mass_flux,
        c0,
        drift_velocity,
    ];
    let a: [f64; 8] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &drift_flux_quality_meta(&a),
        drift_flux_quality::<T>(
            alpha.value(),
            phases.phases(),
            mass_flux.value(),
            c0.value(),
            drift_velocity.value(),
        ),
        drift_flux_quality_gradient,
    )
}

/// `drift_flux_quality` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input. The phases are four
/// consecutive entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Usage
///
/// Use it when the inputs are in arrays. The order is that of the plain function. The matrix must be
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
/// use ricemath_fluid_twophase::flow::drift_flux_quality_propagate;
/// let v = [0.5, 1000.0, 1.0, 1e-3, 1.8e-5, 300.0, 1.2, 0.2];
/// let s = [0.5 * 0.01, 1000.0 * 0.01, 1.0 * 0.01, 1e-3 * 0.01, 1.8e-5 * 0.01, 300.0 * 0.01, 1.2 * 0.01, 0.2 * 0.01];
/// let p = drift_flux_quality_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`drift_flux_quality`]: the plain call.
/// # References
/// - Same method as `drift_flux_quality`; see its References.
pub fn drift_flux_quality_propagate(
    values: &[f64; 8],
    std_devs: &[f64; 8],
    correlation: Option<&[[f64; 8]; 8]>,
) -> Result<Propagated<f64, 8>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| drift_flux_quality::<f64>(values[0], ph, values[5], values[6], values[7]));
    run_p(
        values,
        std_devs,
        correlation,
        &drift_flux_quality_meta(values),
        plain,
        drift_flux_quality_gradient,
    )
}

const TOTAL_SUPERFICIAL_VELOCITY_NAMES: [&str; 6] = [
    "x",
    "rho_liquid",
    "rho_gas",
    "mu_liquid",
    "mu_gas",
    "mass_flux",
];

const TOTAL_SUPERFICIAL_VELOCITY_REASONS: [&str; 6] = no_slope!(
    "x",
    "rho_liquid",
    "rho_gas",
    "mu_liquid",
    "mu_gas",
    "mass_flux"
);

fn total_superficial_velocity_meta(a: &[f64; 6]) -> Meta<6> {
    let _ = a;
    Meta {
        names: TOTAL_SUPERFICIAL_VELOCITY_NAMES,
        reasons: TOTAL_SUPERFICIAL_VELOCITY_REASONS,
        lo: [0.0, a[2], 0.0, a[4], 0.0, 0.0],
        hi: [1.0, f64::INFINITY, a[1], f64::INFINITY, a[3], f64::INFINITY],
    }
}

fn total_superficial_velocity_gradient(a: &[f64; 6]) -> [f64; 6] {
    let [x, rho_liquid, rho_gas, _mu_liquid, _mu_gas, mass_flux] = *a;
    [
        mass_flux / rho_gas - mass_flux / rho_liquid,
        -mass_flux * (1.0 - x) / (rho_liquid * rho_liquid),
        -mass_flux * x / (rho_gas * rho_gas),
        0.0,
        0.0,
        x / rho_gas + (1.0 - x) / rho_liquid,
    ]
}

/// `total_superficial_velocity` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the plain result.
/// Total superficial velocity.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `total_superficial_velocity`. The plain call is unchanged;
/// give one `Measured` for each input: `x`, `phases`, `mass_flux`. A standard deviation has the unit of its input.
/// A nominal value within 2 standard deviations of a limit of its range gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::flow::total_superficial_velocity_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = total_superficial_velocity_u(
///     m(0.3),
///     Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap(),
///     m(300.0)
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`total_superficial_velocity`]: the plain call.
/// # References
/// - Same method as `total_superficial_velocity`; see its References.
pub fn total_superficial_velocity_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
    mass_flux: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let ph = phases.parts();
    let m = [x, ph[0], ph[1], ph[2], ph[3], mass_flux];
    let a: [f64; 6] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &total_superficial_velocity_meta(&a),
        total_superficial_velocity::<T>(x.value(), phases.phases(), mass_flux.value()),
        total_superficial_velocity_gradient,
    )
}

/// `total_superficial_velocity` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input. The phases are four
/// consecutive entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Usage
///
/// Use it when the inputs are in arrays. The order is that of the plain function. The matrix must be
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
/// use ricemath_fluid_twophase::flow::total_superficial_velocity_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 300.0];
/// let s = [0.3 * 0.01, 1000.0 * 0.01, 1.0 * 0.01, 1e-3 * 0.01, 1.8e-5 * 0.01, 300.0 * 0.01];
/// let p = total_superficial_velocity_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`total_superficial_velocity`]: the plain call.
/// # References
/// - Same method as `total_superficial_velocity`; see its References.
pub fn total_superficial_velocity_propagate(
    values: &[f64; 6],
    std_devs: &[f64; 6],
    correlation: Option<&[[f64; 6]; 6]>,
) -> Result<Propagated<f64, 6>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| total_superficial_velocity::<f64>(values[0], ph, values[5]));
    run_p(
        values,
        std_devs,
        correlation,
        &total_superficial_velocity_meta(values),
        plain,
        total_superficial_velocity_gradient,
    )
}

const SUPERFICIAL_GAS_VELOCITY_NAMES: [&str; 6] = [
    "x",
    "rho_liquid",
    "rho_gas",
    "mu_liquid",
    "mu_gas",
    "mass_flux",
];

const SUPERFICIAL_GAS_VELOCITY_REASONS: [&str; 6] = no_slope!(
    "x",
    "rho_liquid",
    "rho_gas",
    "mu_liquid",
    "mu_gas",
    "mass_flux"
);

fn superficial_gas_velocity_meta(a: &[f64; 6]) -> Meta<6> {
    let _ = a;
    Meta {
        names: SUPERFICIAL_GAS_VELOCITY_NAMES,
        reasons: SUPERFICIAL_GAS_VELOCITY_REASONS,
        lo: [0.0, a[2], 0.0, a[4], 0.0, 0.0],
        hi: [1.0, f64::INFINITY, a[1], f64::INFINITY, a[3], f64::INFINITY],
    }
}

fn superficial_gas_velocity_gradient(a: &[f64; 6]) -> [f64; 6] {
    let [x, _rho_liquid, rho_gas, _mu_liquid, _mu_gas, mass_flux] = *a;
    [
        mass_flux / rho_gas,
        0.0,
        -mass_flux * x / (rho_gas * rho_gas),
        0.0,
        0.0,
        x / rho_gas,
    ]
}

/// `superficial_gas_velocity` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the plain result.
/// Superficial gas velocity.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `superficial_gas_velocity`. The plain call is unchanged;
/// give one `Measured` for each input: `x`, `phases`, `mass_flux`. A standard deviation has the unit of its input.
/// A nominal value within 2 standard deviations of a limit of its range gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::flow::superficial_gas_velocity_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = superficial_gas_velocity_u(
///     m(0.3),
///     Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap(),
///     m(300.0)
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`superficial_gas_velocity`]: the plain call.
/// # References
/// - Same method as `superficial_gas_velocity`; see its References.
pub fn superficial_gas_velocity_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
    mass_flux: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let ph = phases.parts();
    let m = [x, ph[0], ph[1], ph[2], ph[3], mass_flux];
    let a: [f64; 6] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &superficial_gas_velocity_meta(&a),
        superficial_gas_velocity::<T>(x.value(), phases.phases(), mass_flux.value()),
        superficial_gas_velocity_gradient,
    )
}

/// `superficial_gas_velocity` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input. The phases are four
/// consecutive entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Usage
///
/// Use it when the inputs are in arrays. The order is that of the plain function. The matrix must be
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
/// use ricemath_fluid_twophase::flow::superficial_gas_velocity_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 300.0];
/// let s = [0.3 * 0.01, 1000.0 * 0.01, 1.0 * 0.01, 1e-3 * 0.01, 1.8e-5 * 0.01, 300.0 * 0.01];
/// let p = superficial_gas_velocity_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`superficial_gas_velocity`]: the plain call.
/// # References
/// - Same method as `superficial_gas_velocity`; see its References.
pub fn superficial_gas_velocity_propagate(
    values: &[f64; 6],
    std_devs: &[f64; 6],
    correlation: Option<&[[f64; 6]; 6]>,
) -> Result<Propagated<f64, 6>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| superficial_gas_velocity::<f64>(values[0], ph, values[5]));
    run_p(
        values,
        std_devs,
        correlation,
        &superficial_gas_velocity_meta(values),
        plain,
        superficial_gas_velocity_gradient,
    )
}

const SUPERFICIAL_LIQUID_VELOCITY_NAMES: [&str; 6] = [
    "x",
    "rho_liquid",
    "rho_gas",
    "mu_liquid",
    "mu_gas",
    "mass_flux",
];

const SUPERFICIAL_LIQUID_VELOCITY_REASONS: [&str; 6] = no_slope!(
    "x",
    "rho_liquid",
    "rho_gas",
    "mu_liquid",
    "mu_gas",
    "mass_flux"
);

fn superficial_liquid_velocity_meta(a: &[f64; 6]) -> Meta<6> {
    let _ = a;
    Meta {
        names: SUPERFICIAL_LIQUID_VELOCITY_NAMES,
        reasons: SUPERFICIAL_LIQUID_VELOCITY_REASONS,
        lo: [0.0, a[2], 0.0, a[4], 0.0, 0.0],
        hi: [1.0, f64::INFINITY, a[1], f64::INFINITY, a[3], f64::INFINITY],
    }
}

fn superficial_liquid_velocity_gradient(a: &[f64; 6]) -> [f64; 6] {
    let [x, rho_liquid, _rho_gas, _mu_liquid, _mu_gas, mass_flux] = *a;
    [
        -mass_flux / rho_liquid,
        -mass_flux * (1.0 - x) / (rho_liquid * rho_liquid),
        0.0,
        0.0,
        0.0,
        (1.0 - x) / rho_liquid,
    ]
}

/// `superficial_liquid_velocity` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the plain result.
/// Superficial liquid velocity.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `superficial_liquid_velocity`. The plain call is unchanged;
/// give one `Measured` for each input: `x`, `phases`, `mass_flux`. A standard deviation has the unit of its input.
/// A nominal value within 2 standard deviations of a limit of its range gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::flow::superficial_liquid_velocity_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = superficial_liquid_velocity_u(
///     m(0.3),
///     Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap(),
///     m(300.0)
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`superficial_liquid_velocity`]: the plain call.
/// # References
/// - Same method as `superficial_liquid_velocity`; see its References.
pub fn superficial_liquid_velocity_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
    mass_flux: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let ph = phases.parts();
    let m = [x, ph[0], ph[1], ph[2], ph[3], mass_flux];
    let a: [f64; 6] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &superficial_liquid_velocity_meta(&a),
        superficial_liquid_velocity::<T>(x.value(), phases.phases(), mass_flux.value()),
        superficial_liquid_velocity_gradient,
    )
}

/// `superficial_liquid_velocity` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input. The phases are four
/// consecutive entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Usage
///
/// Use it when the inputs are in arrays. The order is that of the plain function. The matrix must be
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
/// use ricemath_fluid_twophase::flow::superficial_liquid_velocity_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 300.0];
/// let s = [0.3 * 0.01, 1000.0 * 0.01, 1.0 * 0.01, 1e-3 * 0.01, 1.8e-5 * 0.01, 300.0 * 0.01];
/// let p = superficial_liquid_velocity_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`superficial_liquid_velocity`]: the plain call.
/// # References
/// - Same method as `superficial_liquid_velocity`; see its References.
pub fn superficial_liquid_velocity_propagate(
    values: &[f64; 6],
    std_devs: &[f64; 6],
    correlation: Option<&[[f64; 6]; 6]>,
) -> Result<Propagated<f64, 6>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| superficial_liquid_velocity::<f64>(values[0], ph, values[5]));
    run_p(
        values,
        std_devs,
        correlation,
        &superficial_liquid_velocity_meta(values),
        plain,
        superficial_liquid_velocity_gradient,
    )
}

const EQUILIBRIUM_QUALITY_NAMES: [&str; 3] = ["enthalpy", "h_liquid", "h_gas"];

const EQUILIBRIUM_QUALITY_REASONS: [&str; 3] = no_slope!("enthalpy", "h_liquid", "h_gas");

fn equilibrium_quality_meta(a: &[f64; 3]) -> Meta<3> {
    let _ = a;
    Meta {
        names: EQUILIBRIUM_QUALITY_NAMES,
        reasons: EQUILIBRIUM_QUALITY_REASONS,
        lo: [f64::NEG_INFINITY, f64::NEG_INFINITY, a[1]],
        hi: [f64::INFINITY, a[2], f64::INFINITY],
    }
}

fn equilibrium_quality_gradient(a: &[f64; 3]) -> [f64; 3] {
    let [enthalpy, h_liquid, h_gas] = *a;
    let span = h_gas - h_liquid;
    let x = (enthalpy - h_liquid) / span;
    [1.0 / span, (x - 1.0) / span, -x / span]
}

/// `equilibrium_quality` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the plain result.
/// Equilibrium quality from the enthalpy.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `equilibrium_quality`. The plain call is unchanged;
/// give one `Measured` for each input: `enthalpy`, `h_liquid`, `h_gas`. A standard deviation has the unit of its input.
/// A nominal value within 2 standard deviations of a limit of its range gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::flow::equilibrium_quality_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = equilibrium_quality_u(
///     m(2.0e5),
///     m(1.0e5),
///     m(2.7e6)
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`equilibrium_quality`]: the plain call.
/// # References
/// - Same method as `equilibrium_quality`; see its References.
pub fn equilibrium_quality_u<T: Float>(
    enthalpy: Measured<T>,
    h_liquid: Measured<T>,
    h_gas: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [enthalpy, h_liquid, h_gas];
    let a: [f64; 3] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &equilibrium_quality_meta(&a),
        equilibrium_quality::<T>(enthalpy.value(), h_liquid.value(), h_gas.value()),
        equilibrium_quality_gradient,
    )
}

/// `equilibrium_quality` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input. The phases are four
/// consecutive entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Usage
///
/// Use it when the inputs are in arrays. The order is that of the plain function. The matrix must be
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
/// use ricemath_fluid_twophase::flow::equilibrium_quality_propagate;
/// let v = [2.0e5, 1.0e5, 2.7e6];
/// let s = [2.0e5 * 0.01, 1.0e5 * 0.01, 2.7e6 * 0.01];
/// let p = equilibrium_quality_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`equilibrium_quality`]: the plain call.
/// # References
/// - Same method as `equilibrium_quality`; see its References.
pub fn equilibrium_quality_propagate(
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    let plain = equilibrium_quality::<f64>(values[0], values[1], values[2]);
    run_p(
        values,
        std_devs,
        correlation,
        &equilibrium_quality_meta(values),
        plain,
        equilibrium_quality_gradient,
    )
}

const SLIP_QUALITY_NAMES: [&str; 6] = [
    "alpha",
    "rho_liquid",
    "rho_gas",
    "mu_liquid",
    "mu_gas",
    "slip",
];

const SLIP_QUALITY_REASONS: [&str; 6] = no_slope!(
    "alpha",
    "rho_liquid",
    "rho_gas",
    "mu_liquid",
    "mu_gas",
    "slip"
);

fn slip_quality_meta(a: &[f64; 6]) -> Meta<6> {
    let _ = a;
    Meta {
        names: SLIP_QUALITY_NAMES,
        reasons: SLIP_QUALITY_REASONS,
        lo: [0.0, a[2], 0.0, a[4], 0.0, 0.0],
        hi: [1.0, f64::INFINITY, a[1], f64::INFINITY, a[3], f64::INFINITY],
    }
}

fn slip_quality_gradient(a: &[f64; 6]) -> [f64; 6] {
    let [alpha, rho_liquid, rho_gas, _mu_liquid, _mu_gas, slip] = *a;
    let a_gas = alpha * slip * rho_gas;
    let b_liquid = (1.0 - alpha) * rho_liquid;
    let sum = a_gas + b_liquid;
    let s2 = sum * sum;
    [
        (slip * rho_gas * b_liquid + a_gas * rho_liquid) / s2,
        -a_gas * (1.0 - alpha) / s2,
        alpha * slip * b_liquid / s2,
        0.0,
        0.0,
        alpha * rho_gas * b_liquid / s2,
    ]
}

/// `slip_quality` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the plain result.
/// Quality from a void fraction and a slip ratio.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `slip_quality`. The plain call is unchanged;
/// give one `Measured` for each input: `alpha`, `phases`, `slip`. A standard deviation has the unit of its input.
/// A nominal value within 2 standard deviations of a limit of its range gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::flow::slip_quality_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = slip_quality_u(
///     m(0.6),
///     Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap(),
///     m(2.0)
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`slip_quality`]: the plain call.
/// # References
/// - Same method as `slip_quality`; see its References.
pub fn slip_quality_u<T: Float>(
    alpha: Measured<T>,
    phases: MeasuredPhases<T>,
    slip: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let ph = phases.parts();
    let m = [alpha, ph[0], ph[1], ph[2], ph[3], slip];
    let a: [f64; 6] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &slip_quality_meta(&a),
        slip_quality::<T>(alpha.value(), phases.phases(), slip.value()),
        slip_quality_gradient,
    )
}

/// `slip_quality` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input. The phases are four
/// consecutive entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Usage
///
/// Use it when the inputs are in arrays. The order is that of the plain function. The matrix must be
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
/// use ricemath_fluid_twophase::flow::slip_quality_propagate;
/// let v = [0.6, 1000.0, 1.0, 1e-3, 1.8e-5, 2.0];
/// let s = [0.6 * 0.01, 1000.0 * 0.01, 1.0 * 0.01, 1e-3 * 0.01, 1.8e-5 * 0.01, 2.0 * 0.01];
/// let p = slip_quality_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`slip_quality`]: the plain call.
/// # References
/// - Same method as `slip_quality`; see its References.
pub fn slip_quality_propagate(
    values: &[f64; 6],
    std_devs: &[f64; 6],
    correlation: Option<&[[f64; 6]; 6]>,
) -> Result<Propagated<f64, 6>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| slip_quality::<f64>(values[0], ph, values[5]));
    run_p(
        values,
        std_devs,
        correlation,
        &slip_quality_meta(values),
        plain,
        slip_quality_gradient,
    )
}

const SLIP_RATIO_NAMES: [&str; 6] = ["x", "alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"];

const SLIP_RATIO_REASONS: [&str; 6] =
    no_slope!("x", "alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas");

fn slip_ratio_meta(a: &[f64; 6]) -> Meta<6> {
    let _ = a;
    Meta {
        names: SLIP_RATIO_NAMES,
        reasons: SLIP_RATIO_REASONS,
        lo: [0.0, 0.0, a[3], 0.0, a[5], 0.0],
        hi: [1.0, 1.0, f64::INFINITY, a[2], f64::INFINITY, a[4]],
    }
}

fn slip_ratio_gradient(a: &[f64; 6]) -> [f64; 6] {
    let [x, alpha, rho_liquid, rho_gas, _mu_liquid, _mu_gas] = *a;
    let s = x * (1.0 - alpha) / ((1.0 - x) * alpha) * (rho_liquid / rho_gas);
    [
        s / (x * (1.0 - x)),
        -s / (alpha * (1.0 - alpha)),
        s / rho_liquid,
        -s / rho_gas,
        0.0,
        0.0,
    ]
}

/// `slip_ratio` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the plain result.
/// Slip ratio from the quality and the void fraction.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `slip_ratio`. The plain call is unchanged;
/// give one `Measured` for each input: `x`, `alpha`, `phases`. A standard deviation has the unit of its input.
/// A nominal value within 2 standard deviations of a limit of its range gives the `near_limit` warning.
///
/// # Errors
///
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::flow::slip_ratio_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = slip_ratio_u(
///     m(0.2),
///     m(0.7),
///     Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap()
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`slip_ratio`]: the plain call.
/// # References
/// - Same method as `slip_ratio`; see its References.
pub fn slip_ratio_u<T: Float>(
    x: Measured<T>,
    alpha: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let ph = phases.parts();
    let m = [x, alpha, ph[0], ph[1], ph[2], ph[3]];
    let a: [f64; 6] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &slip_ratio_meta(&a),
        slip_ratio::<T>(x.value(), alpha.value(), phases.phases()),
        slip_ratio_gradient,
    )
}

/// `slip_ratio` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input. The phases are four
/// consecutive entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Usage
///
/// Use it when the inputs are in arrays. The order is that of the plain function. The matrix must be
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
/// use ricemath_fluid_twophase::flow::slip_ratio_propagate;
/// let v = [0.2, 0.7, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let s = [0.2 * 0.01, 0.7 * 0.01, 1000.0 * 0.01, 1.0 * 0.01, 1e-3 * 0.01, 1.8e-5 * 0.01];
/// let p = slip_ratio_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`slip_ratio`]: the plain call.
/// # References
/// - Same method as `slip_ratio`; see its References.
pub fn slip_ratio_propagate(
    values: &[f64; 6],
    std_devs: &[f64; 6],
    correlation: Option<&[[f64; 6]; 6]>,
) -> Result<Propagated<f64, 6>, UncertainError> {
    let plain = Phases::new(values[2], values[3], values[4], values[5])
        .and_then(|ph| slip_ratio::<f64>(values[0], values[1], ph));
    run_p(
        values,
        std_devs,
        correlation,
        &slip_ratio_meta(values),
        plain,
        slip_ratio_gradient,
    )
}

#[rustfmt::skip]
#[path = "generated/flow.rs"]
mod forms;
pub use forms::*;
