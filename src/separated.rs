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

/// Computes the mass per mixture volume from the gas area share.
/// Use it for the weight of a separated gas-liquid flow.
///
/// The void-weighted density: `alpha * rho_g + (1 - alpha) * rho_l`.
///
/// # Usage
///
/// Use for mixture mass per total volume at a known void fraction; use
/// [`crate::homogeneous_density`] when only mass quality and no slip are assumed.
/// Dimensionless `alpha` must be finite in `[0, 1]`; `phases` comes from [`Phases::new`].
/// Phase densities in kg/m³ give a density in kg/m³; keep property units consistent.
/// Do not substitute mass quality for void fraction. Endpoints give pure-phase densities.
///
/// f32 rule: all arithmetic is in the caller's type `T` (`f32` or `f64`); no step widens to `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `alpha` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{void_weighted_density, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let density = void_weighted_density(0.5, phases)?;
///     assert_eq!(density, 500.5);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`momentum_density`]: effective density for momentum transport.
/// - [`crate::homogeneous_density`]: density from mass quality with no slip.
/// - Reading: [Density](https://en.wikipedia.org/wiki/Density), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/separated.yaml`; shared relations for [void_weighted_density, momentum_density,
/// hydrostatic_gradient, gas_velocity, liquid_velocity].
///
/// Formula: rho = alpha rho_g + (1 - alpha) rho_l; rho' = 1 / (x^2 / (alpha rho_g) + (1 - x)^2 /
/// ((1 - alpha) rho_l)); dp/dz = rho g sin(theta); u_g = G x / (rho_g alpha); u_l = G (1 - x) /
/// (rho_l (1 - alpha))
///
/// Domain: alpha finite in [0, 1] (density, hydrostatic) or in (0, 1) (the others); x finite in [0,
/// 1]; g finite > 0; sin_angle finite in [-1, 1]; mass_flux finite >= 0; Phases rules
///
/// Spec citations (not read; no new source claim):
/// - source: "Collier, J. G. and Thome, J. R., Convective Boiling and Condensation (book; the
/// separated-flow model)"
/// locator: "missing"
/// read: none
/// work: collier-thome
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: definition. Method: `docs/methods/separated.md#void_weighted_density`.
pub fn void_weighted_density<T: Float>(alpha: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("alpha", alpha, false)?;
    value(alpha * phases.rho_gas() + (T::ONE - alpha) * phases.rho_liquid())
}

/// Computes an effective mixture density for momentum calculations.
/// Use it when gas and liquid occupy different area shares and can move at different speeds.
///
/// The momentum density:
/// `1 / (x * x / (alpha * rho_g) + (1 - x) * (1 - x) / ((1 - alpha) * rho_l))`.
///
/// # Usage
///
/// Use for momentum transport or the accelerational pressure change described in
/// this module; use [`void_weighted_density`] for mixture mass per volume.
/// Dimensionless mass quality `x` must be finite in `[0, 1]`; dimensionless void
/// fraction `alpha` must be finite in `(0, 1)`. Use [`Phases::new`] for properties.
/// Densities in kg/m³ give a momentum density in kg/m³.
/// Do not confuse `x` with `alpha`; pure-phase void fractions are rejected.
///
/// f32 rule: all arithmetic is in the caller's type `T` (`f32` or `f64`); no step widens to `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `x`, then `alpha` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{momentum_density, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let density = momentum_density(1.0, 0.5, phases)?;
///     assert_eq!(density, 0.5);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`void_weighted_density`]: mixture mass per volume.
/// - [`crate::homogeneous_void_fraction`]: no-slip void fraction for a known quality.
/// - Reading: [Momentum](https://en.wikipedia.org/wiki/Momentum), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/separated.yaml`; shared relations for [void_weighted_density, momentum_density,
/// hydrostatic_gradient, gas_velocity, liquid_velocity].
///
/// Formula: rho = alpha rho_g + (1 - alpha) rho_l; rho' = 1 / (x^2 / (alpha rho_g) + (1 - x)^2 /
/// ((1 - alpha) rho_l)); dp/dz = rho g sin(theta); u_g = G x / (rho_g alpha); u_l = G (1 - x) /
/// (rho_l (1 - alpha))
///
/// Domain: alpha finite in [0, 1] (density, hydrostatic) or in (0, 1) (the others); x finite in [0,
/// 1]; g finite > 0; sin_angle finite in [-1, 1]; mass_flux finite >= 0; Phases rules
///
/// Spec citations (not read; no new source claim):
/// - source: "Collier, J. G. and Thome, J. R., Convective Boiling and Condensation (book; the
/// separated-flow model)"
/// locator: "missing"
/// read: none
/// work: collier-thome
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: derived. Method: `docs/methods/separated.md#momentum_density`.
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

/// Computes the pressure change caused by changing phase speeds between two states.
/// Use it when inlet and outlet qualities and gas area shares are known.
///
/// Accelerational pressure change between two separated-flow states.
/// Checks mass flux, then inlet quality and void fraction, then outlet values.
///
/// # Usage
///
/// Use for the acceleration contribution between two known separated-flow states.
/// Inputs use consistent units: mass flux in kg/(m² s), densities from `phases` in kg/m³.
/// A positive result means momentum density falls from inlet to outlet. Void fractions
/// must be in `(0, 1)` and qualities in `[0, 1]`.
///
/// f32 rule: all arithmetic is in the caller's type `T` (`f32` or `f64`); no step widens to `f64`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid input in the stated order and
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::separated::acceleration_pressure_change;
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// let dp = acceleration_pressure_change(100.0, 0.2, 0.4, p, 0.7, 0.8, p).unwrap();
/// assert!(dp > 0.0);
/// ```
///
/// # See also
///
/// - [`homogeneous_acceleration_pressure_change`]: no-slip model form.
/// - [`momentum_density`]: separated-flow state density.
/// - Reading: [Acceleration](https://en.wikipedia.org/wiki/Acceleration), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/acceleration.yaml`; shared relations for [acceleration_pressure_change,
/// homogeneous_acceleration_pressure_change].
///
/// Formula: G * (G / rho_out) - G * (G / rho_in); rho is momentum_density for separated states and
/// homogeneous_density for homogeneous states
///
/// Domain: mass_flux finite and positive; qualities finite in [0, 1]; separated void fractions
/// finite in (0, 1); Phases rules
///
/// Spec citations (not read; no new source claim):
/// - source: "Collier and Thome, separated-flow model"
/// locator: missing
/// read: none
/// work: collier-thome
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: derived. Method: `docs/methods/separated.md#acceleration_pressure_change`.
pub fn acceleration_pressure_change<T: Float>(
    mass_flux: T,
    x_in: T,
    alpha_in: T,
    phases_in: Phases<T>,
    x_out: T,
    alpha_out: T,
    phases_out: Phases<T>,
) -> Result<T, Error> {
    check_positive("mass_flux", mass_flux)?;
    check_fraction("x_in", x_in, false)?;
    check_fraction("alpha_in", alpha_in, true)?;
    check_fraction("x_out", x_out, false)?;
    check_fraction("alpha_out", alpha_out, true)?;
    let rho_in = momentum_density(x_in, alpha_in, phases_in)?;
    let rho_out = momentum_density(x_out, alpha_out, phases_out)?;
    value(mass_flux * (mass_flux / rho_out) - mass_flux * (mass_flux / rho_in))
}

/// Computes the pressure change caused by acceleration between equal-speed mixture states.
/// Use it when inlet and outlet qualities and phase properties are known.
///
/// Accelerational pressure change for homogeneous states.
///
/// # Usage
///
/// Use for acceleration between homogeneous states with equal phase velocities.
/// Inputs use consistent units: mass flux in kg/(m² s), densities from `phases` in kg/m³.
/// Qualities must be finite in `[0, 1]`.
///
/// f32 rule: all arithmetic is in the caller's type `T` (`f32` or `f64`); no step widens to `f64`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid input in argument order and
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::Phases;
/// use ricemath_fluid_twophase::separated::homogeneous_acceleration_pressure_change;
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// let dp = homogeneous_acceleration_pressure_change(100.0, 0.2, p, 0.7, p).unwrap();
/// assert!(dp > 0.0);
/// ```
///
/// # See also
///
/// - [`acceleration_pressure_change`]: separated-flow form.
/// - [`crate::basic::homogeneous_density`]: density used for each state.
/// - Reading: [Acceleration](https://en.wikipedia.org/wiki/Acceleration), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/acceleration.yaml`; shared relations for [acceleration_pressure_change,
/// homogeneous_acceleration_pressure_change].
///
/// Formula: G * (G / rho_out) - G * (G / rho_in); rho is momentum_density for separated states and
/// homogeneous_density for homogeneous states
///
/// Domain: mass_flux finite and positive; qualities finite in [0, 1]; separated void fractions
/// finite in (0, 1); Phases rules
///
/// Spec citations (not read; no new source claim):
/// - source: "Collier and Thome, separated-flow model"
/// locator: missing
/// read: none
/// work: collier-thome
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: derived. Method: `docs/methods/separated.md#homogeneous_acceleration_pressure_change`.
pub fn homogeneous_acceleration_pressure_change<T: Float>(
    mass_flux: T,
    x_in: T,
    phases_in: Phases<T>,
    x_out: T,
    phases_out: Phases<T>,
) -> Result<T, Error> {
    check_positive("mass_flux", mass_flux)?;
    check_fraction("x_in", x_in, false)?;
    check_fraction("x_out", x_out, false)?;
    let rho_in = crate::basic::homogeneous_density(x_in, phases_in)?;
    let rho_out = crate::basic::homogeneous_density(x_out, phases_out)?;
    value(mass_flux * (mass_flux / rho_out) - mass_flux * (mass_flux / rho_in))
}

/// Computes the pressure change per unit length caused by gravity.
/// Use it for a pipe whose inclination and gas area share are known.
///
/// The hydrostatic pressure gradient: `(alpha * rho_g + (1 - alpha) * rho_l) * g * sin_angle`.
///
/// # Usage
///
/// Use for the gravity contribution; use [`crate::friction_gradient`] for friction.
/// Dimensionless `alpha` must be finite in `[0, 1]`, `g` finite and positive (m/s²),
/// and dimensionless `sin_angle` finite in `[-1, 1]`. With [`Phases::new`] densities
/// in kg/m³, the result is Pa/m. Positive angles describe upward flow.
/// Pass the sine, not an angle in degrees or radians. Horizontal flow gives zero;
/// `alpha = 0` and `alpha = 1` are valid pure-phase limits.
///
/// f32 rule: all arithmetic is in the caller's type `T` (`f32` or `f64`); no step widens to `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `alpha`, `g`, then `sin_angle` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{hydrostatic_gradient, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let gradient = hydrostatic_gradient(0.5, phases, 10.0, -1.0)?;
///     assert_eq!(gradient, -5005.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`void_weighted_density`]: density used in the gravity term.
/// - [`crate::friction_gradient`]: single-phase friction contribution.
/// - Reading: [Hydrostatics](https://en.wikipedia.org/wiki/Hydrostatics), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/separated.yaml`; shared relations for [void_weighted_density, momentum_density,
/// hydrostatic_gradient, gas_velocity, liquid_velocity].
///
/// Formula: rho = alpha rho_g + (1 - alpha) rho_l; rho' = 1 / (x^2 / (alpha rho_g) + (1 - x)^2 /
/// ((1 - alpha) rho_l)); dp/dz = rho g sin(theta); u_g = G x / (rho_g alpha); u_l = G (1 - x) /
/// (rho_l (1 - alpha))
///
/// Domain: alpha finite in [0, 1] (density, hydrostatic) or in (0, 1) (the others); x finite in [0,
/// 1]; g finite > 0; sin_angle finite in [-1, 1]; mass_flux finite >= 0; Phases rules
///
/// Spec citations (not read; no new source claim):
/// - source: "Collier, J. G. and Thome, J. R., Convective Boiling and Condensation (book; the
/// separated-flow model)"
/// locator: "missing"
/// read: none
/// work: collier-thome
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: derived. Method: `docs/methods/separated.md#hydrostatic_gradient`.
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

/// Computes the actual gas speed.
/// Use it when the gas mass share and occupied area share are known.
///
/// The true gas velocity: `mass_flux * x / (rho_g * alpha)`.
///
/// # Usage
///
/// Use for gas speed within its occupied area; use
/// [`crate::superficial_gas_velocity`] for speed based on the full pipe area.
/// Dimensionless mass quality `x` must be finite in `[0, 1]`, dimensionless void
/// fraction `alpha` finite in `(0, 1)`, and total `mass_flux` finite and nonnegative.
/// With flux in kg/(m² s) and [`Phases::new`] densities in kg/m³, the result is m/s.
/// Do not pass mass flow rate as flux; `alpha = 0` or `alpha = 1` is rejected,
/// even when quality or flux is zero.
///
/// f32 rule: all arithmetic is in the caller's type `T` (`f32` or `f64`); no step widens to `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `x`, `alpha`, then `mass_flux` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{gas_velocity, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let velocity = gas_velocity(0.5, 0.5, phases, 1000.0)?;
///     assert_eq!(velocity, 1000.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`crate::superficial_gas_velocity`]: uses the full pipe area.
/// - [`liquid_velocity`]: true liquid speed.
/// - [`crate::slip_ratio`]: gas-to-liquid speed ratio from quality and void fraction.
/// - Reading: [Superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/separated.yaml`; shared relations for [void_weighted_density, momentum_density,
/// hydrostatic_gradient, gas_velocity, liquid_velocity].
///
/// Formula: rho = alpha rho_g + (1 - alpha) rho_l; rho' = 1 / (x^2 / (alpha rho_g) + (1 - x)^2 /
/// ((1 - alpha) rho_l)); dp/dz = rho g sin(theta); u_g = G x / (rho_g alpha); u_l = G (1 - x) /
/// (rho_l (1 - alpha))
///
/// Domain: alpha finite in [0, 1] (density, hydrostatic) or in (0, 1) (the others); x finite in [0,
/// 1]; g finite > 0; sin_angle finite in [-1, 1]; mass_flux finite >= 0; Phases rules
///
/// Spec citations (not read; no new source claim):
/// - source: "Collier, J. G. and Thome, J. R., Convective Boiling and Condensation (book; the
/// separated-flow model)"
/// locator: "missing"
/// read: none
/// work: collier-thome
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: derived. Method: `docs/methods/separated.md#gas_velocity`.
pub fn gas_velocity<T: Float>(x: T, alpha: T, phases: Phases<T>, mass_flux: T) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_fraction("alpha", alpha, true)?;
    check_non_negative("mass_flux", mass_flux)?;
    value(mass_flux * x / (phases.rho_gas() * alpha))
}

/// Computes the actual liquid speed.
/// Use it when the gas mass share and occupied area share are known.
///
/// The true liquid velocity: `mass_flux * (1 - x) / (rho_l * (1 - alpha))`.
///
/// # Usage
///
/// Use for liquid speed within its occupied area; use
/// [`crate::superficial_liquid_velocity`] for speed based on the full pipe area.
/// Dimensionless mass quality `x` must be finite in `[0, 1]`, dimensionless void
/// fraction `alpha` finite in `(0, 1)`, and total `mass_flux` finite and nonnegative.
/// With flux in kg/(m² s) and [`Phases::new`] densities in kg/m³, the result is m/s.
/// Do not pass mass flow rate as flux; `alpha = 0` or `alpha = 1` is rejected,
/// even when quality or flux is zero.
///
/// f32 rule: all arithmetic is in the caller's type `T` (`f32` or `f64`); no step widens to `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the Usage domain, checked
/// as `x`, `alpha`, then `mass_flux` (including NaN or infinity).
/// [`Error::NoValue`] means the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{liquid_velocity, Phases, Error};
///
/// fn main() -> Result<(), Error> {
///     let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5)?;
///     let velocity = liquid_velocity(0.5, 0.5, phases, 1000.0)?;
///     assert_eq!(velocity, 1.0);
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// - [`crate::superficial_liquid_velocity`]: uses the full pipe area.
/// - [`gas_velocity`]: true gas speed.
/// - [`crate::slip_ratio`]: gas-to-liquid speed ratio from quality and void fraction.
/// - Reading: [Superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/separated.yaml`; shared relations for [void_weighted_density, momentum_density,
/// hydrostatic_gradient, gas_velocity, liquid_velocity].
///
/// Formula: rho = alpha rho_g + (1 - alpha) rho_l; rho' = 1 / (x^2 / (alpha rho_g) + (1 - x)^2 /
/// ((1 - alpha) rho_l)); dp/dz = rho g sin(theta); u_g = G x / (rho_g alpha); u_l = G (1 - x) /
/// (rho_l (1 - alpha))
///
/// Domain: alpha finite in [0, 1] (density, hydrostatic) or in (0, 1) (the others); x finite in [0,
/// 1]; g finite > 0; sin_angle finite in [-1, 1]; mass_flux finite >= 0; Phases rules
///
/// Spec citations (not read; no new source claim):
/// - source: "Collier, J. G. and Thome, J. R., Convective Boiling and Condensation (book; the
/// separated-flow model)"
/// locator: "missing"
/// read: none
/// work: collier-thome
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: derived. Method: `docs/methods/separated.md#liquid_velocity`.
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

// ---- uncertain forms (module `crate::uncertain`) ----

use crate::uncertain::{
    Measured, MeasuredPhases, Meta, Propagated, Uncertain, UncertainError, flat, meta_of, no_slope,
    run_p, run_u,
};

/// `S = x^2 / (alpha rho_gas) + (1 - x)^2 / ((1 - alpha) rho_liquid)` (the inverse of the momentum
/// density) and its partial derivatives in `x`, `alpha`, `rho_liquid` and `rho_gas`.
fn inverse_momentum_density(x: f64, alpha: f64, rl: f64, rg: f64) -> (f64, [f64; 4]) {
    let w = 1.0 - x;
    let s = x * x / (alpha * rg) + w * w / ((1.0 - alpha) * rl);
    (
        s,
        [
            2.0 * x / (alpha * rg) - 2.0 * w / ((1.0 - alpha) * rl),
            -x * x / (alpha * alpha * rg) + w * w / ((1.0 - alpha) * (1.0 - alpha) * rl),
            -w * w / ((1.0 - alpha) * rl * rl),
            -x * x / (alpha * rg * rg),
        ],
    )
}

/// `S = x / rho_gas + (1 - x) / rho_liquid` (the inverse of the homogeneous density) and its partial
/// derivatives in `x`, `rho_liquid` and `rho_gas`.
fn inverse_homogeneous_density(x: f64, rl: f64, rg: f64) -> (f64, [f64; 3]) {
    (
        x / rg + (1.0 - x) / rl,
        [1.0 / rg - 1.0 / rl, -(1.0 - x) / (rl * rl), -x / (rg * rg)],
    )
}

fn void_weighted_density_partials(a: &[f64; 5]) -> [f64; 5] {
    let [alpha, rl, rg, _, _] = *a;
    [rg - rl, 1.0 - alpha, alpha, 0.0, 0.0]
}

fn momentum_density_partials(a: &[f64; 6]) -> [f64; 6] {
    let [x, alpha, rl, rg, _, _] = *a;
    let (s, d) = inverse_momentum_density(x, alpha, rl, rg);
    let k = -1.0 / (s * s);
    [k * d[0], k * d[1], k * d[2], k * d[3], 0.0, 0.0]
}

fn acceleration_partials(a: &[f64; 13]) -> [f64; 13] {
    let g = a[0];
    let (s_in, d_in) = inverse_momentum_density(a[1], a[2], a[3], a[4]);
    let (s_out, d_out) = inverse_momentum_density(a[7], a[8], a[9], a[10]);
    let [xi, ai, rli, rgi] = d_in.map(|d| -g * g * d);
    let [xo, ao, rlo, rgo] = d_out.map(|d| g * g * d);
    [
        2.0 * g * (s_out - s_in),
        xi,
        ai,
        rli,
        rgi,
        0.0,
        0.0,
        xo,
        ao,
        rlo,
        rgo,
        0.0,
        0.0,
    ]
}

fn homogeneous_acceleration_partials(a: &[f64; 11]) -> [f64; 11] {
    let g = a[0];
    let (s_in, d_in) = inverse_homogeneous_density(a[1], a[2], a[3]);
    let (s_out, d_out) = inverse_homogeneous_density(a[6], a[7], a[8]);
    let mut out = [0.0; 11];
    out[0] = 2.0 * g * (s_out - s_in);
    out[1] = -g * g * d_in[0];
    out[2] = -g * g * d_in[1];
    out[3] = -g * g * d_in[2];
    out[6] = g * g * d_out[0];
    out[7] = g * g * d_out[1];
    out[8] = g * g * d_out[2];
    out
}

fn hydrostatic_partials(a: &[f64; 7]) -> [f64; 7] {
    let [alpha, rl, rg, _, _, g, s] = *a;
    let density = alpha * rg + (1.0 - alpha) * rl;
    [
        (rg - rl) * g * s,
        (1.0 - alpha) * g * s,
        alpha * g * s,
        0.0,
        0.0,
        density * s,
        density * g,
    ]
}

fn gas_velocity_partials(a: &[f64; 7]) -> [f64; 7] {
    let [x, alpha, _, rg, _, _, g] = *a;
    let v = g * x / (rg * alpha);
    [
        g / (rg * alpha),
        -v / alpha,
        0.0,
        -v / rg,
        0.0,
        0.0,
        x / (rg * alpha),
    ]
}

fn liquid_velocity_partials(a: &[f64; 7]) -> [f64; 7] {
    let [x, alpha, rl, _, _, _, g] = *a;
    let v = g * (1.0 - x) / (rl * (1.0 - alpha));
    [
        -g / (rl * (1.0 - alpha)),
        v / (1.0 - alpha),
        -v / rl,
        0.0,
        0.0,
        0.0,
        (1.0 - x) / (rl * (1.0 - alpha)),
    ]
}

fn void_weighted_density_meta(a: &[f64; 5]) -> Meta<5> {
    meta_of(
        ["alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        no_slope!("alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"),
        a,
        &[1],
        &[0],
        &[],
    )
}

fn momentum_density_meta(a: &[f64; 6]) -> Meta<6> {
    meta_of(
        ["x", "alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        no_slope!("x", "alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"),
        a,
        &[2],
        &[0, 1],
        &[],
    )
}

fn acceleration_meta(a: &[f64; 13]) -> Meta<13> {
    meta_of(
        [
            "mass_flux",
            "x_in",
            "alpha_in",
            "rho_liquid_in",
            "rho_gas_in",
            "mu_liquid_in",
            "mu_gas_in",
            "x_out",
            "alpha_out",
            "rho_liquid_out",
            "rho_gas_out",
            "mu_liquid_out",
            "mu_gas_out",
        ],
        no_slope!(
            "mass_flux",
            "x_in",
            "alpha_in",
            "rho_liquid_in",
            "rho_gas_in",
            "mu_liquid_in",
            "mu_gas_in",
            "x_out",
            "alpha_out",
            "rho_liquid_out",
            "rho_gas_out",
            "mu_liquid_out",
            "mu_gas_out"
        ),
        a,
        &[3, 9],
        &[1, 2, 7, 8],
        &[],
    )
}

fn homogeneous_acceleration_meta(a: &[f64; 11]) -> Meta<11> {
    meta_of(
        [
            "mass_flux",
            "x_in",
            "rho_liquid_in",
            "rho_gas_in",
            "mu_liquid_in",
            "mu_gas_in",
            "x_out",
            "rho_liquid_out",
            "rho_gas_out",
            "mu_liquid_out",
            "mu_gas_out",
        ],
        no_slope!(
            "mass_flux",
            "x_in",
            "rho_liquid_in",
            "rho_gas_in",
            "mu_liquid_in",
            "mu_gas_in",
            "x_out",
            "rho_liquid_out",
            "rho_gas_out",
            "mu_liquid_out",
            "mu_gas_out"
        ),
        a,
        &[2, 7],
        &[1, 6],
        &[],
    )
}

fn hydrostatic_meta(a: &[f64; 7]) -> Meta<7> {
    meta_of(
        [
            "alpha",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "g",
            "sin_angle",
        ],
        no_slope!(
            "alpha",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "g",
            "sin_angle"
        ),
        a,
        &[1],
        &[0, 6],
        &[(6, -1.0)],
    )
}

fn gas_velocity_meta(a: &[f64; 7]) -> Meta<7> {
    meta_of(
        [
            "x",
            "alpha",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "mass_flux",
        ],
        no_slope!(
            "x",
            "alpha",
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "mu_gas",
            "mass_flux"
        ),
        a,
        &[2],
        &[0, 1],
        &[],
    )
}

/// `void_weighted_density` with an uncertainty: one [`Measured`] for each real input, in the order of the
/// plain function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of
/// the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of `alpha` and of the phase properties to the density. The plain call is
/// unchanged. A nominal value within 2 standard deviations of a limit of its range gives the `near_limit`
/// warning.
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
/// use ricemath_fluid_twophase::separated::void_weighted_density_u;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = void_weighted_density_u(m(0.4), ph).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`void_weighted_density`]: the plain call.
/// # References
/// - Same method as `void_weighted_density`; see its References.
pub fn void_weighted_density_u<T: Float>(
    alpha: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 5] = flat(&[&[alpha], &phases.parts()]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &void_weighted_density_meta(&a),
        void_weighted_density::<T>(alpha.value(), phases.phases()),
        void_weighted_density_partials,
    )
}

/// `void_weighted_density` with arrays of values and standard deviations and an optional correlation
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
/// use ricemath_fluid_twophase::separated::void_weighted_density_propagate;
/// let v = [0.4, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let p = void_weighted_density_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`void_weighted_density`]: the plain call.
/// # References
/// - Same method as `void_weighted_density`; see its References.
pub fn void_weighted_density_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| void_weighted_density::<f64>(values[0], ph));
    run_p(
        values,
        std_devs,
        correlation,
        &void_weighted_density_meta(values),
        plain,
        void_weighted_density_partials,
    )
}

/// `momentum_density` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the
/// plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of `x`, `alpha` and of the phase properties to the density. The plain
/// call is unchanged. A nominal value within 2 standard deviations of a limit of its range gives the
/// `near_limit` warning.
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
/// use ricemath_fluid_twophase::separated::momentum_density_u;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = momentum_density_u(m(0.3), m(0.9), ph).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`momentum_density`]: the plain call.
/// # References
/// - Same method as `momentum_density`; see its References.
pub fn momentum_density_u<T: Float>(
    x: Measured<T>,
    alpha: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 6] = flat(&[&[x, alpha], &phases.parts()]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &momentum_density_meta(&a),
        momentum_density::<T>(x.value(), alpha.value(), phases.phases()),
        momentum_density_partials,
    )
}

/// `momentum_density` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input. The phases are four consecutive
/// entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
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
/// use ricemath_fluid_twophase::separated::momentum_density_propagate;
/// let v = [0.3, 0.9, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let p = momentum_density_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`momentum_density`]: the plain call.
/// # References
/// - Same method as `momentum_density`; see its References.
pub fn momentum_density_propagate(
    values: &[f64; 6],
    std_devs: &[f64; 6],
    correlation: Option<&[[f64; 6]; 6]>,
) -> Result<Propagated<f64, 6>, UncertainError> {
    let plain = Phases::new(values[2], values[3], values[4], values[5])
        .and_then(|ph| momentum_density::<f64>(values[0], values[1], ph));
    run_p(
        values,
        std_devs,
        correlation,
        &momentum_density_meta(values),
        plain,
        momentum_density_partials,
    )
}

/// `acceleration_pressure_change` with an uncertainty: one [`Measured`] for each real input, in the order of
/// the plain function (each set of phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has
/// the bits of the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inlet and outlet states to the pressure change. The plain call is
/// unchanged. A nominal value within 2 standard deviations of a limit of its range gives the `near_limit`
/// warning.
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
/// use ricemath_fluid_twophase::separated::acceleration_pressure_change_u;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = acceleration_pressure_change_u(m(300.0), m(0.1), m(0.5), ph, m(0.3), m(0.7), ph).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`acceleration_pressure_change`]: the plain call.
/// # References
/// - Same method as `acceleration_pressure_change`; see its References.
pub fn acceleration_pressure_change_u<T: Float>(
    mass_flux: Measured<T>,
    x_in: Measured<T>,
    alpha_in: Measured<T>,
    phases_in: MeasuredPhases<T>,
    x_out: Measured<T>,
    alpha_out: Measured<T>,
    phases_out: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 13] = flat(&[
        &[mass_flux, x_in, alpha_in],
        &phases_in.parts(),
        &[x_out, alpha_out],
        &phases_out.parts(),
    ]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &acceleration_meta(&a),
        acceleration_pressure_change::<T>(
            mass_flux.value(),
            x_in.value(),
            alpha_in.value(),
            phases_in.phases(),
            x_out.value(),
            alpha_out.value(),
            phases_out.phases(),
        ),
        acceleration_partials,
    )
}

/// `acceleration_pressure_change` with arrays of values and standard deviations and an optional correlation
/// matrix. It gives the output and the full gradient, also of an exact input. Each set of phases is four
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
/// use ricemath_fluid_twophase::separated::acceleration_pressure_change_propagate;
/// let v = [300.0, 0.1, 0.5, 1000.0, 1.0, 1e-3, 1.8e-5, 0.3, 0.7, 900.0, 1.1, 1e-3, 1.8e-5];
/// let p = acceleration_pressure_change_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`acceleration_pressure_change`]: the plain call.
/// # References
/// - Same method as `acceleration_pressure_change`; see its References.
pub fn acceleration_pressure_change_propagate(
    values: &[f64; 13],
    std_devs: &[f64; 13],
    correlation: Option<&[[f64; 13]; 13]>,
) -> Result<Propagated<f64, 13>, UncertainError> {
    let plain = Phases::new(values[3], values[4], values[5], values[6]).and_then(|pi| {
        Phases::new(values[9], values[10], values[11], values[12]).and_then(|po| {
            acceleration_pressure_change::<f64>(
                values[0], values[1], values[2], pi, values[7], values[8], po,
            )
        })
    });
    run_p(
        values,
        std_devs,
        correlation,
        &acceleration_meta(values),
        plain,
        acceleration_partials,
    )
}

/// `homogeneous_acceleration_pressure_change` with an uncertainty: one [`Measured`] for each real input, in
/// the order of the plain function (each set of phases as [`MeasuredPhases`], made with `Phases::new_u`).
/// The value has the bits of the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inlet and outlet states to the pressure change. The plain call is
/// unchanged. A nominal value within 2 standard deviations of a limit of its range gives the `near_limit`
/// warning.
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
/// use ricemath_fluid_twophase::separated::homogeneous_acceleration_pressure_change_u;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = homogeneous_acceleration_pressure_change_u(m(300.0), m(0.1), ph, m(0.3), ph).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`homogeneous_acceleration_pressure_change`]: the plain call.
/// # References
/// - Same method as `homogeneous_acceleration_pressure_change`; see its References.
pub fn homogeneous_acceleration_pressure_change_u<T: Float>(
    mass_flux: Measured<T>,
    x_in: Measured<T>,
    phases_in: MeasuredPhases<T>,
    x_out: Measured<T>,
    phases_out: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 11] = flat(&[
        &[mass_flux, x_in],
        &phases_in.parts(),
        &[x_out],
        &phases_out.parts(),
    ]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &homogeneous_acceleration_meta(&a),
        homogeneous_acceleration_pressure_change::<T>(
            mass_flux.value(),
            x_in.value(),
            phases_in.phases(),
            x_out.value(),
            phases_out.phases(),
        ),
        homogeneous_acceleration_partials,
    )
}

/// `homogeneous_acceleration_pressure_change` with arrays of values and standard deviations and an optional
/// correlation matrix. It gives the output and the full gradient, also of an exact input. Each set of
/// phases is four consecutive entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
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
/// use ricemath_fluid_twophase::separated::homogeneous_acceleration_pressure_change_propagate;
/// let v = [300.0, 0.1, 1000.0, 1.0, 1e-3, 1.8e-5, 0.3, 900.0, 1.1, 1e-3, 1.8e-5];
/// let p = homogeneous_acceleration_pressure_change_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`homogeneous_acceleration_pressure_change`]: the plain call.
/// # References
/// - Same method as `homogeneous_acceleration_pressure_change`; see its References.
pub fn homogeneous_acceleration_pressure_change_propagate(
    values: &[f64; 11],
    std_devs: &[f64; 11],
    correlation: Option<&[[f64; 11]; 11]>,
) -> Result<Propagated<f64, 11>, UncertainError> {
    let plain = Phases::new(values[2], values[3], values[4], values[5]).and_then(|pi| {
        Phases::new(values[7], values[8], values[9], values[10]).and_then(|po| {
            homogeneous_acceleration_pressure_change::<f64>(values[0], values[1], pi, values[6], po)
        })
    });
    run_p(
        values,
        std_devs,
        correlation,
        &homogeneous_acceleration_meta(values),
        plain,
        homogeneous_acceleration_partials,
    )
}

/// `hydrostatic_gradient` with an uncertainty: one [`Measured`] for each real input, in the order of the
/// plain function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of
/// the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of `alpha`, the phase densities, `g` and `sin_angle` to the gradient. The
/// plain call is unchanged. A nominal value within 2 standard deviations of a limit of its range gives the
/// `near_limit` warning.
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
/// use ricemath_fluid_twophase::separated::hydrostatic_gradient_u;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = hydrostatic_gradient_u(m(0.4), ph, m(9.81), m(0.5)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`hydrostatic_gradient`]: the plain call.
/// # References
/// - Same method as `hydrostatic_gradient`; see its References.
pub fn hydrostatic_gradient_u<T: Float>(
    alpha: Measured<T>,
    phases: MeasuredPhases<T>,
    g: Measured<T>,
    sin_angle: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 7] = flat(&[&[alpha], &phases.parts(), &[g, sin_angle]]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &hydrostatic_meta(&a),
        hydrostatic_gradient::<T>(alpha.value(), phases.phases(), g.value(), sin_angle.value()),
        hydrostatic_partials,
    )
}

/// `hydrostatic_gradient` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input. The phases are four consecutive
/// entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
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
/// use ricemath_fluid_twophase::separated::hydrostatic_gradient_propagate;
/// let v = [0.4, 1000.0, 1.0, 1e-3, 1.8e-5, 9.81, 0.5];
/// let p = hydrostatic_gradient_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`hydrostatic_gradient`]: the plain call.
/// # References
/// - Same method as `hydrostatic_gradient`; see its References.
pub fn hydrostatic_gradient_propagate(
    values: &[f64; 7],
    std_devs: &[f64; 7],
    correlation: Option<&[[f64; 7]; 7]>,
) -> Result<Propagated<f64, 7>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| hydrostatic_gradient::<f64>(values[0], ph, values[5], values[6]));
    run_p(
        values,
        std_devs,
        correlation,
        &hydrostatic_meta(values),
        plain,
        hydrostatic_partials,
    )
}

/// `gas_velocity` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the
/// plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of `x`, `alpha`, `rho_gas` and `mass_flux` to the velocity. The plain
/// call is unchanged. A nominal value within 2 standard deviations of a limit of its range gives the
/// `near_limit` warning.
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
/// use ricemath_fluid_twophase::separated::gas_velocity_u;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = gas_velocity_u(m(0.3), m(0.9), ph, m(300.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gas_velocity`]: the plain call.
/// # References
/// - Same method as `gas_velocity`; see its References.
pub fn gas_velocity_u<T: Float>(
    x: Measured<T>,
    alpha: Measured<T>,
    phases: MeasuredPhases<T>,
    mass_flux: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 7] = flat(&[&[x, alpha], &phases.parts(), &[mass_flux]]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &gas_velocity_meta(&a),
        gas_velocity::<T>(x.value(), alpha.value(), phases.phases(), mass_flux.value()),
        gas_velocity_partials,
    )
}

/// `gas_velocity` with arrays of values and standard deviations and an optional correlation matrix. It
/// gives the output and the full gradient, also of an exact input. The phases are four consecutive
/// entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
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
/// use ricemath_fluid_twophase::separated::gas_velocity_propagate;
/// let v = [0.3, 0.9, 1000.0, 1.0, 1e-3, 1.8e-5, 300.0];
/// let p = gas_velocity_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gas_velocity`]: the plain call.
/// # References
/// - Same method as `gas_velocity`; see its References.
pub fn gas_velocity_propagate(
    values: &[f64; 7],
    std_devs: &[f64; 7],
    correlation: Option<&[[f64; 7]; 7]>,
) -> Result<Propagated<f64, 7>, UncertainError> {
    let plain = Phases::new(values[2], values[3], values[4], values[5])
        .and_then(|ph| gas_velocity::<f64>(values[0], values[1], ph, values[6]));
    run_p(
        values,
        std_devs,
        correlation,
        &gas_velocity_meta(values),
        plain,
        gas_velocity_partials,
    )
}

/// `liquid_velocity` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the
/// plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of `x`, `alpha`, `rho_liquid` and `mass_flux` to the velocity. The plain
/// call is unchanged. A nominal value within 2 standard deviations of a limit of its range gives the
/// `near_limit` warning.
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
/// use ricemath_fluid_twophase::separated::liquid_velocity_u;
/// use ricemath_fluid_twophase::uncertain::Measured;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = liquid_velocity_u(m(0.3), m(0.9), ph, m(300.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`liquid_velocity`]: the plain call.
/// # References
/// - Same method as `liquid_velocity`; see its References.
pub fn liquid_velocity_u<T: Float>(
    x: Measured<T>,
    alpha: Measured<T>,
    phases: MeasuredPhases<T>,
    mass_flux: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 7] = flat(&[&[x, alpha], &phases.parts(), &[mass_flux]]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &gas_velocity_meta(&a),
        liquid_velocity::<T>(x.value(), alpha.value(), phases.phases(), mass_flux.value()),
        liquid_velocity_partials,
    )
}

/// `liquid_velocity` with arrays of values and standard deviations and an optional correlation matrix. It
/// gives the output and the full gradient, also of an exact input. The phases are four consecutive
/// entries: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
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
/// use ricemath_fluid_twophase::separated::liquid_velocity_propagate;
/// let v = [0.3, 0.9, 1000.0, 1.0, 1e-3, 1.8e-5, 300.0];
/// let p = liquid_velocity_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`liquid_velocity`]: the plain call.
/// # References
/// - Same method as `liquid_velocity`; see its References.
pub fn liquid_velocity_propagate(
    values: &[f64; 7],
    std_devs: &[f64; 7],
    correlation: Option<&[[f64; 7]; 7]>,
) -> Result<Propagated<f64, 7>, UncertainError> {
    let plain = Phases::new(values[2], values[3], values[4], values[5])
        .and_then(|ph| liquid_velocity::<f64>(values[0], values[1], ph, values[6]));
    run_p(
        values,
        std_devs,
        correlation,
        &gas_velocity_meta(values),
        plain,
        liquid_velocity_partials,
    )
}

#[rustfmt::skip]
#[path = "generated/separated.rs"]
mod forms;
pub use forms::*;
