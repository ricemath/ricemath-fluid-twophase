//! The homogeneous model and the shared two-phase quantities: the homogeneous void fraction,
//! density and viscosity (`McAdams`), the Lockhart-Martinelli parameter `Xtt`, and the void
//! fraction from a slip ratio.
//!
//! Row: seed. Spec: `spec/basic.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), the functions of the same names.
//!
//! `x` is the flow quality (the mass fraction of the gas in the flow), in `[0, 1]`. With
//! `rho_l`, `rho_g`, `mu_l`, `mu_g` the properties of a [`Phases`] value and `S` the slip
//! ratio (the gas velocity over the liquid velocity):
//!
//! ```text
//! void fraction from S:   alpha = x rho_l / (x rho_l + S (1 - x) rho_g)
//! homogeneous (S = 1):    alpha = x rho_l / (x rho_l + (1 - x) rho_g)
//! homogeneous density:    rho_h = 1 / (x / rho_g + (1 - x) / rho_l)
//!                               = rho_g / (x + (1 - x) (rho_g / rho_l))
//! McAdams viscosity:      mu_h  = 1 / (x / mu_g + (1 - x) / mu_l)
//!                               = mu_g / (x + (1 - x) (mu_g / mu_l))
//! Lockhart-Martinelli:    Xtt   = ((1 - x) / x)^0.9 (rho_g / rho_l)^0.5 (mu_l / mu_g)^0.1
//! ```
//!
//! The second forms are the methods: they have no overflow for any valid input (the ratios
//! are at most 1). `Xtt` is infinite at `x = 0`: [`Error::NoValue`].

use crate::error::{Error, check_fraction, check_positive};
use crate::float::Float;
use crate::phases::Phases;
use crate::uncertain::{
    Measured, MeasuredPhases, Meta, Propagated, Uncertain, UncertainError, no_slope, run_p, run_u,
};
use num_core::{BaseFloat, Dual, Real};

/// Computes the share of pipe area occupied by gas.
/// Use it when you know the gas-to-liquid speed ratio.
///
/// The void fraction (the area fraction of the gas) from the quality `x` and a slip ratio
/// `slip` (the gas velocity over the liquid velocity):
/// `alpha = x rho_l / (x rho_l + S (1 - x) rho_g)`.
///
/// `x` is finite and in `[0, 1]`; `slip` is finite and greater than 0. Computed as
/// `a = x * rho_l; a / (a + slip * (1 - x) * rho_g)`.
///
/// Calculates in the caller's type. Dual numbers give first derivatives.
///
/// # Usage
///
/// Use it when you know the slip ratio. For `S = 1` use `homogeneous_void_fraction`;
/// with no known slip ratio, use a correlation such as `smith_void_fraction`.
/// Inputs: `x` (mass fraction, no unit) in `[0, 1]`; `slip` (gas over liquid velocity,
/// no unit) `> 0`; densities in `phases` in one unit (for example kg/m^3).
/// Common mistakes: `x` in percent, or `slip` given as liquid over gas velocity.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or is outside `[0, 1]`;
/// [`Error::InvalidInput`] `"slip"` when `slip` is not finite or is not greater than 0.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, slip_void_fraction};
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
/// // x = 0.5, S = 1000: alpha = 500 / (500 + 500) = 0.5.
/// assert_eq!(slip_void_fraction(0.5, p, 1000.0), Ok(0.5));
/// ```
///
/// # See also
///
/// - [`homogeneous_void_fraction`]: the case `S = 1`.
/// - [`slip_quality`](crate::slip_quality): the inverse: `x` from `alpha`.
/// - [`slip_ratio`](crate::slip_ratio): `S` from `x` and `alpha`.
/// - [`smith_void_fraction`](crate::smith_void_fraction): a correlation that needs no slip ratio.
/// - Reading: [Slip ratio](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/basic.yaml`; shared relations for [homogeneous_void_fraction, homogeneous_density,
/// mcadams_viscosity, lockhart_martinelli_xtt, slip_void_fraction].
///
/// Formula: alpha = x rho_l / (x rho_l + S (1 - x) rho_g) (S = 1: homogeneous); rho_h = 1 / (x /
/// rho_g + (1 - x) / rho_l); mu_h = 1 / (x / mu_g + (1 - x) / mu_l); Xtt = ((1 - x) / x)^0.9 (rho_g
/// / rho_l)^0.5 (mu_l / mu_g)^0.1
///
/// Domain: x finite in [0, 1] (else InvalidInput x); slip finite > 0; Phases rules (Phases::new);
/// Xtt NoValue at x = 0; no correlation range is checked (PLAN.md design point C4)
///
/// Spec citations (not read; no new source claim):
/// - source: "Lockhart, R. W. and Martinelli, R. C., the proposed correlation of data for
/// isothermal two-phase two-component flow in pipes (paper, 1949 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: lockhart1949
/// - source: "McAdams, W. H. and others, the vaporization inside horizontal tubes (paper, 1942 as
/// commonly cited; the mixture viscosity)"
/// locator: "missing"
/// read: none
/// work: mcadams1942
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: derived. Method: `docs/methods/basic.md#slip_void_fraction`.
/// - see-also: Collier (n.d.), Convective Boiling and Condensation; locator missing; not read by anyone here.
pub fn slip_void_fraction<T: Real>(x: T, phases: Phases<T>, slip: T) -> Result<T, Error> {
    check_fraction("x", x.value(), false)?;
    check_positive("slip", slip.value())?;
    let a = x * phases.rho_liquid();
    Ok(a / (a + slip * (T::ONE - x) * phases.rho_gas()))
}

/// Computes the share of pipe area occupied by gas.
/// Use it when both phases are assumed to move at the same speed.
///
/// The homogeneous void fraction (equal phase velocities, `S = 1`):
/// `alpha = x rho_l / (x rho_l + (1 - x) rho_g)`. It is also the volumetric quality.
///
/// `x` is finite and in `[0, 1]`. Computed as `a = x * rho_l; a / (a + (1 - x) * rho_g)`.
///
/// Calculates in the caller's type. Dual numbers give first derivatives.
///
/// # Usage
///
/// Use it when both phases move at one velocity (`S = 1`), or for the volumetric
/// quality. If you know a slip ratio, use `slip_void_fraction` instead.
/// Inputs: `x` (mass fraction, no unit) in `[0, 1]`; densities in `phases` in one unit
/// (for example kg/m^3).
/// Common mistakes: to read `x` as the void fraction, or to give `x` in percent.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or is outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, homogeneous_void_fraction};
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
/// let alpha = homogeneous_void_fraction(0.5, p).unwrap();
/// assert!((alpha - 1000.0 / 1001.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`slip_void_fraction`]: the same with a slip ratio.
/// - [`armand_void_fraction`](crate::armand_void_fraction): a correlation below this value.
/// - [`drift_flux_void_fraction`](crate::drift_flux_void_fraction): the drift-flux model.
/// - [`homogeneous_density`]: the density of the same model.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/basic.yaml`; shared relations for [homogeneous_void_fraction, homogeneous_density,
/// mcadams_viscosity, lockhart_martinelli_xtt, slip_void_fraction].
///
/// Formula: alpha = x rho_l / (x rho_l + S (1 - x) rho_g) (S = 1: homogeneous); rho_h = 1 / (x /
/// rho_g + (1 - x) / rho_l); mu_h = 1 / (x / mu_g + (1 - x) / mu_l); Xtt = ((1 - x) / x)^0.9 (rho_g
/// / rho_l)^0.5 (mu_l / mu_g)^0.1
///
/// Domain: x finite in [0, 1] (else InvalidInput x); slip finite > 0; Phases rules (Phases::new);
/// Xtt NoValue at x = 0; no correlation range is checked (PLAN.md design point C4)
///
/// Spec citations (not read; no new source claim):
/// - source: "Lockhart, R. W. and Martinelli, R. C., the proposed correlation of data for
/// isothermal two-phase two-component flow in pipes (paper, 1949 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: lockhart1949
/// - source: "McAdams, W. H. and others, the vaporization inside horizontal tubes (paper, 1942 as
/// commonly cited; the mixture viscosity)"
/// locator: "missing"
/// read: none
/// work: mcadams1942
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: derived. Method: `docs/methods/basic.md#homogeneous_void_fraction`.
/// - see-also: Collier (n.d.), Convective Boiling and Condensation; locator missing; not read by anyone here.
pub fn homogeneous_void_fraction<T: Real>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x.value(), false)?;
    let a = x * phases.rho_liquid();
    Ok(a / (a + (T::ONE - x) * phases.rho_gas()))
}

/// Computes the density of an equal-speed gas-liquid mixture.
/// Use it in calculations that treat both phases as one flowing fluid.
///
/// The density of the homogeneous mixture: `rho_h = 1 / (x / rho_g + (1 - x) / rho_l)`.
///
/// `x` is finite and in `[0, 1]`. Computed as `rho_g / (x + (1 - x) * (rho_g / rho_l))`.
///
/// Calculates in the caller's type. Dual numbers give first derivatives.
///
/// # Usage
///
/// Use it for the mixture density of the homogeneous model (`S = 1`). For a measured
/// or correlated void fraction, use `void_weighted_density`.
/// Inputs: `x` (mass fraction, no unit) in `[0, 1]`; densities in `phases` in one unit;
/// the result has that unit.
/// Common mistake: to pass a void fraction as `x`.
///
/// Units: the result has the density unit of `phases` (for example kg/m^3).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or is outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, homogeneous_density};
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
/// assert_eq!(homogeneous_density(0.0, p), Ok(1000.0));
/// assert_eq!(homogeneous_density(1.0, p), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`void_weighted_density`](crate::void_weighted_density): density from a void fraction.
/// - [`momentum_density`](crate::momentum_density): density for the momentum balance.
/// - [`homogeneous_void_fraction`]: the void fraction of the same model.
/// - [`mcadams_viscosity`]: the viscosity of the mixture.
/// - Reading: [Density](https://en.wikipedia.org/wiki/Density), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/basic.yaml`; shared relations for [homogeneous_void_fraction, homogeneous_density,
/// mcadams_viscosity, lockhart_martinelli_xtt, slip_void_fraction].
///
/// Formula: alpha = x rho_l / (x rho_l + S (1 - x) rho_g) (S = 1: homogeneous); rho_h = 1 / (x /
/// rho_g + (1 - x) / rho_l); mu_h = 1 / (x / mu_g + (1 - x) / mu_l); Xtt = ((1 - x) / x)^0.9 (rho_g
/// / rho_l)^0.5 (mu_l / mu_g)^0.1
///
/// Domain: x finite in [0, 1] (else InvalidInput x); slip finite > 0; Phases rules (Phases::new);
/// Xtt NoValue at x = 0; no correlation range is checked (PLAN.md design point C4)
///
/// Spec citations (not read; no new source claim):
/// - source: "Lockhart, R. W. and Martinelli, R. C., the proposed correlation of data for
/// isothermal two-phase two-component flow in pipes (paper, 1949 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: lockhart1949
/// - source: "McAdams, W. H. and others, the vaporization inside horizontal tubes (paper, 1942 as
/// commonly cited; the mixture viscosity)"
/// locator: "missing"
/// read: none
/// work: mcadams1942
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: derived. Method: `docs/methods/basic.md#homogeneous_density`.
/// - see-also: Collier (n.d.), Convective Boiling and Condensation; locator missing; not read by anyone here.
pub fn homogeneous_density<T: Real>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x.value(), false)?;
    let rho_gas = phases.rho_gas();
    Ok(rho_gas / (x + (T::ONE - x) * (rho_gas / phases.rho_liquid())))
}

/// Estimates the viscosity of a gas-liquid mixture.
/// Use it when your flow model calls for the `McAdams` mixture viscosity.
///
/// The viscosity of the homogeneous mixture by `McAdams`:
/// `mu_h = 1 / (x / mu_g + (1 - x) / mu_l)`.
///
/// `x` is finite and in `[0, 1]`. Computed as `mu_g / (x + (1 - x) * (mu_g / mu_l))`.
///
/// Calculates in the caller's type. Dual numbers give first derivatives.
///
/// # Usage
///
/// Use it for the mixture viscosity of the homogeneous model, for example for a
/// Reynolds number. For the mixture density use `homogeneous_density`.
/// Inputs: `x` (mass fraction, no unit) in `[0, 1]`; dynamic viscosities in `phases` in
/// one unit (for example Pa s), with `mu_gas <= mu_liquid`.
/// Common mistakes: kinematic viscosity (m^2/s), or a void fraction as `x`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or is outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, mcadams_viscosity};
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// // x = 0.5: 1 / (50000 + 500) = 1.980...e-5.
/// let mu = mcadams_viscosity(0.5, p).unwrap();
/// assert!((mu - 1.0 / 50_500.0).abs() < 1e-19);
/// ```
///
/// # See also
///
/// - [`homogeneous_density`]: the density of the same model.
/// - [`homogeneous_void_fraction`]: the void fraction of the same model.
/// - Reading: [Viscosity](https://en.wikipedia.org/wiki/Viscosity), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/basic.yaml`; shared relations for [homogeneous_void_fraction, homogeneous_density,
/// mcadams_viscosity, lockhart_martinelli_xtt, slip_void_fraction].
///
/// Formula: alpha = x rho_l / (x rho_l + S (1 - x) rho_g) (S = 1: homogeneous); rho_h = 1 / (x /
/// rho_g + (1 - x) / rho_l); mu_h = 1 / (x / mu_g + (1 - x) / mu_l); Xtt = ((1 - x) / x)^0.9 (rho_g
/// / rho_l)^0.5 (mu_l / mu_g)^0.1
///
/// Domain: x finite in [0, 1] (else InvalidInput x); slip finite > 0; Phases rules (Phases::new);
/// Xtt NoValue at x = 0; no correlation range is checked (PLAN.md design point C4)
///
/// Spec citations (not read; no new source claim):
/// - source: "Lockhart, R. W. and Martinelli, R. C., the proposed correlation of data for
/// isothermal two-phase two-component flow in pipes (paper, 1949 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: lockhart1949
/// - source: "McAdams, W. H. and others, the vaporization inside horizontal tubes (paper, 1942 as
/// commonly cited; the mixture viscosity)"
/// locator: "missing"
/// read: none
/// work: mcadams1942
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: definition. Method: `docs/methods/basic.md#mcadams_viscosity`.
/// - see-also: `McAdams` (1942), Vaporization inside horizontal tubes; locator missing; not read by anyone here.
pub fn mcadams_viscosity<T: Real>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x.value(), false)?;
    let mu_gas = phases.mu_gas();
    Ok(mu_gas / (x + (T::ONE - x) * (mu_gas / phases.mu_liquid())))
}

/// Computes a comparison parameter for liquid and gas flow resistance.
/// Use it in correlations that assume both phases are turbulent.
///
/// The Lockhart-Martinelli parameter of turbulent liquid and turbulent gas flow:
/// `Xtt = ((1 - x) / x)^0.9 (rho_g / rho_l)^0.5 (mu_l / mu_g)^0.1`.
///
/// `x` is finite and in `[0, 1]`; `Xtt` is 0 at `x = 1`. Computed as
/// `((1 - x) / x).powf(0.9) * (rho_g / rho_l).sqrt() * (mu_l / mu_g).powf(0.1)`, each
/// coefficient by `T::from_f64`.
///
/// Calculates in the caller's type with the existing f64 constants rounded to that
/// type; it does not widen f32 calculations. Dual numbers give first derivatives;
/// at `x = 1` the derivative with respect to `x` can be undefined (NaN).
///
/// # Usage
///
/// Use it for the parameter from the quality, with turbulent liquid and turbulent gas.
/// If you have the two single-phase gradients, use `martinelli_parameter`.
/// Inputs: `x` (mass fraction, no unit) in `(0, 1]` for a value; densities and
/// viscosities in `phases`, each pair in one unit.
/// In `f32`, a value above the largest `f32` gives `NoValue`; the powers also amplify
/// rounding, so prefer `f64` when accuracy matters.
/// Common mistakes: `x = 0` (no finite value), or use for laminar flow.
///
/// Units: the result is dimensionless.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` when `x` is not finite or is outside `[0, 1]`;
/// [`Error::NoValue`] at `x = 0` (the parameter is infinite) and when the value is above the
/// largest value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, lockhart_martinelli_xtt};
/// let p = Phases::new(1000.0_f64, 10.0, 1e-3, 1e-3).unwrap();
/// // x = 0.5: 1 * 0.1 * 1.
/// let xtt = lockhart_martinelli_xtt(0.5, p).unwrap();
/// assert!((xtt - 0.1).abs() < 1e-16);
/// assert!(lockhart_martinelli_xtt(0.0, p).is_err());
/// ```
///
/// # See also
///
/// - [`martinelli_parameter`](crate::martinelli_parameter): from the two single-phase gradients.
/// - [`lockhart_martinelli_void_fraction`](crate::lockhart_martinelli_void_fraction): the void fraction of this method.
/// - [`lockhart_martinelli_gradient`](crate::lockhart_martinelli_gradient): the two-phase frictional gradient.
/// - Reading: [Lockhart–Martinelli parameter](https://en.wikipedia.org/wiki/Lockhart%E2%80%93Martinelli_parameter), background on the method.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/basic.yaml`; shared relations for [homogeneous_void_fraction, homogeneous_density,
/// mcadams_viscosity, lockhart_martinelli_xtt, slip_void_fraction].
///
/// Formula: alpha = x rho_l / (x rho_l + S (1 - x) rho_g) (S = 1: homogeneous); rho_h = 1 / (x /
/// rho_g + (1 - x) / rho_l); mu_h = 1 / (x / mu_g + (1 - x) / mu_l); Xtt = ((1 - x) / x)^0.9 (rho_g
/// / rho_l)^0.5 (mu_l / mu_g)^0.1
///
/// Domain: x finite in [0, 1] (else InvalidInput x); slip finite > 0; Phases rules (Phases::new);
/// Xtt NoValue at x = 0; no correlation range is checked (PLAN.md design point C4)
///
/// Spec citations (not read; no new source claim):
/// - source: "Lockhart, R. W. and Martinelli, R. C., the proposed correlation of data for
/// isothermal two-phase two-component flow in pipes (paper, 1949 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: lockhart1949
/// - source: "McAdams, W. H. and others, the vaporization inside horizontal tubes (paper, 1942 as
/// commonly cited; the mixture viscosity)"
/// locator: "missing"
/// read: none
/// work: mcadams1942
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
/// # References
/// - Kind: derived. Method: `docs/methods/basic.md#lockhart_martinelli_xtt`.
/// - see-also: Lockhart (1949), Proposed correlation of data for isothermal two-phase, two-component flow in pipes; locator missing; not read by anyone here.
pub fn lockhart_martinelli_xtt<T: Real>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x.value(), false)?;
    let q = ((T::ONE - x) / x).powf(T::from_f64(0.9));
    let d = (phases.rho_gas() / phases.rho_liquid()).sqrt();
    let v = (phases.mu_liquid() / phases.mu_gas()).powf(T::from_f64(0.1));
    real_value(q * d * v)
}

// ---- uncertain forms (module `crate::uncertain`) ----

const BASIC_NAMES_5: [&str; 5] = ["x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"];
const BASIC_NAMES_6: [&str; 6] = ["x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "slip"];

fn meta5(a: &[f64; 5]) -> Meta<5> {
    Meta {
        names: BASIC_NAMES_5,
        reasons: no_slope!("x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"),
        lo: [0.0, a[2], 0.0, a[4], 0.0],
        hi: [1.0, f64::INFINITY, a[1], f64::INFINITY, a[3]],
    }
}

fn meta6(a: &[f64; 6]) -> Meta<6> {
    Meta {
        names: BASIC_NAMES_6,
        reasons: no_slope!("x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "slip"),
        lo: [0.0, a[2], 0.0, a[4], 0.0, 0.0],
        hi: [1.0, f64::INFINITY, a[1], f64::INFINITY, a[3], f64::INFINITY],
    }
}

type D5 = Dual<f64, 5>;
type Fn5 = fn(D5, Phases<D5>) -> Result<D5, Error>;

/// Exact slopes of a five-input function by dual numbers; NaN when the plain call fails.
fn grad5(a: &[f64; 5], f: Fn5) -> [f64; 5] {
    let [a0, a1, a2, a3, a4] = *a;
    let (Some(d0), Some(d1), Some(d2), Some(d3), Some(d4)) = (
        Dual::variable(a0, 0),
        Dual::variable(a1, 1),
        Dual::variable(a2, 2),
        Dual::variable(a3, 3),
        Dual::variable(a4, 4),
    ) else {
        return [f64::NAN; 5];
    };
    Phases::new(d1, d2, d3, d4)
        .and_then(|ph| f(d0, ph))
        .map_or([f64::NAN; 5], |r| *r.parts())
}

fn slip_grad(a: &[f64; 6]) -> [f64; 6] {
    let [a0, a1, a2, a3, a4, a5] = *a;
    let (Some(d0), Some(d1), Some(d2), Some(d3), Some(d4), Some(d5)) = (
        Dual::variable(a0, 0),
        Dual::variable(a1, 1),
        Dual::variable(a2, 2),
        Dual::variable(a3, 3),
        Dual::variable(a4, 4),
        Dual::variable(a5, 5),
    ) else {
        return [f64::NAN; 6];
    };
    Phases::new(d1, d2, d3, d4)
        .and_then(|ph| slip_void_fraction(d0, ph, d5))
        .map_or([f64::NAN; 6], |r| *r.parts())
}

/// `slip_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of
/// the plain function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the
/// bits of the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `slip_void_fraction`. The plain call is unchanged;
/// give one `Measured` for each input: `x`, `phases`, `slip`. A nominal value within 2 standard
/// deviations of a limit of its range gives the `near_limit` warning.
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
/// use ricemath_fluid_twophase::basic::slip_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = slip_void_fraction_u(
///     m(0.3),
///     Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap(),
///     m(2.0)
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`slip_void_fraction`]: the plain call.
/// # References
/// - Same method as `slip_void_fraction`; see its References.
pub fn slip_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
    slip: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let ph = phases.parts();
    let m = [x, ph[0], ph[1], ph[2], ph[3], slip];
    let a: [f64; 6] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &meta6(&a),
        slip_void_fraction::<T>(x.value(), phases.phases(), slip.value()),
        slip_grad,
    )
}

/// `slip_void_fraction` with arrays of values and standard deviations and an optional correlation
/// matrix. It gives the output and the full gradient, also of an exact input. The phases are four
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
/// use ricemath_fluid_twophase::basic::slip_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 2.0];
/// let s = [0.003, 10.0, 0.01, 1e-5, 1.8e-7, 0.02];
/// let p = slip_void_fraction_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`slip_void_fraction`]: the plain call.
/// # References
/// - Same method as `slip_void_fraction`; see its References.
pub fn slip_void_fraction_propagate(
    values: &[f64; 6],
    std_devs: &[f64; 6],
    correlation: Option<&[[f64; 6]; 6]>,
) -> Result<Propagated<f64, 6>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| slip_void_fraction::<f64>(values[0], ph, values[5]));
    run_p(
        values,
        std_devs,
        correlation,
        &meta6(values),
        plain,
        slip_grad,
    )
}

/// `homogeneous_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of
/// the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `homogeneous_void_fraction` (the void fraction of the homogeneous model). The plain call is
/// unchanged; give one `Measured` for each input: `x`, `phases`. A nominal value within 2 standard
/// deviations of a limit of its range gives the `near_limit` warning.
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
/// use ricemath_fluid_twophase::basic::homogeneous_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = homogeneous_void_fraction_u(
///     m(0.3),
///     Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`homogeneous_void_fraction`]: the plain call.
/// # References
/// - Same method as `homogeneous_void_fraction`; see its References.
pub fn homogeneous_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let ph = phases.parts();
    let m = [x, ph[0], ph[1], ph[2], ph[3]];
    let a: [f64; 5] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &meta5(&a),
        homogeneous_void_fraction::<T>(x.value(), phases.phases()),
        |a| grad5(a, homogeneous_void_fraction::<Dual<f64, 5>>),
    )
}

/// `homogeneous_void_fraction` with arrays of values and standard deviations and an optional correlation matrix.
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
/// use ricemath_fluid_twophase::basic::homogeneous_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let s = [0.003, 10.0, 0.01, 1e-5, 1.8e-7];
/// let p = homogeneous_void_fraction_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`homogeneous_void_fraction`]: the plain call.
/// # References
/// - Same method as `homogeneous_void_fraction`; see its References.
pub fn homogeneous_void_fraction_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| homogeneous_void_fraction::<f64>(values[0], ph));
    run_p(values, std_devs, correlation, &meta5(values), plain, |a| {
        grad5(a, homogeneous_void_fraction::<Dual<f64, 5>>)
    })
}

/// `homogeneous_density` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of
/// the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `homogeneous_density` (the density of the homogeneous mixture). The plain call is
/// unchanged; give one `Measured` for each input: `x`, `phases`. A nominal value within 2 standard
/// deviations of a limit of its range gives the `near_limit` warning.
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
/// use ricemath_fluid_twophase::basic::homogeneous_density_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = homogeneous_density_u(
///     m(0.3),
///     Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`homogeneous_density`]: the plain call.
/// # References
/// - Same method as `homogeneous_density`; see its References.
pub fn homogeneous_density_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let ph = phases.parts();
    let m = [x, ph[0], ph[1], ph[2], ph[3]];
    let a: [f64; 5] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &meta5(&a),
        homogeneous_density::<T>(x.value(), phases.phases()),
        |a| grad5(a, homogeneous_density::<Dual<f64, 5>>),
    )
}

/// `homogeneous_density` with arrays of values and standard deviations and an optional correlation matrix.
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
/// use ricemath_fluid_twophase::basic::homogeneous_density_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let s = [0.003, 10.0, 0.01, 1e-5, 1.8e-7];
/// let p = homogeneous_density_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`homogeneous_density`]: the plain call.
/// # References
/// - Same method as `homogeneous_density`; see its References.
pub fn homogeneous_density_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| homogeneous_density::<f64>(values[0], ph));
    run_p(values, std_devs, correlation, &meta5(values), plain, |a| {
        grad5(a, homogeneous_density::<Dual<f64, 5>>)
    })
}

/// `mcadams_viscosity` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of
/// the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `mcadams_viscosity` (the `McAdams` mixture viscosity). The plain call is
/// unchanged; give one `Measured` for each input: `x`, `phases`. A nominal value within 2 standard
/// deviations of a limit of its range gives the `near_limit` warning.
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
/// use ricemath_fluid_twophase::basic::mcadams_viscosity_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = mcadams_viscosity_u(
///     m(0.3),
///     Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`mcadams_viscosity`]: the plain call.
/// # References
/// - Same method as `mcadams_viscosity`; see its References.
pub fn mcadams_viscosity_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let ph = phases.parts();
    let m = [x, ph[0], ph[1], ph[2], ph[3]];
    let a: [f64; 5] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &meta5(&a),
        mcadams_viscosity::<T>(x.value(), phases.phases()),
        |a| grad5(a, mcadams_viscosity::<Dual<f64, 5>>),
    )
}

/// `mcadams_viscosity` with arrays of values and standard deviations and an optional correlation matrix.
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
/// use ricemath_fluid_twophase::basic::mcadams_viscosity_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let s = [0.003, 10.0, 0.01, 1e-5, 1.8e-7];
/// let p = mcadams_viscosity_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`mcadams_viscosity`]: the plain call.
/// # References
/// - Same method as `mcadams_viscosity`; see its References.
pub fn mcadams_viscosity_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| mcadams_viscosity::<f64>(values[0], ph));
    run_p(values, std_devs, correlation, &meta5(values), plain, |a| {
        grad5(a, mcadams_viscosity::<Dual<f64, 5>>)
    })
}

/// `lockhart_martinelli_xtt` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of
/// the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `lockhart_martinelli_xtt` (the Lockhart-Martinelli parameter Xtt). The plain call is
/// unchanged; give one `Measured` for each input: `x`, `phases`. A nominal value within 2 standard
/// deviations of a limit of its range gives the `near_limit` warning.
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
/// use ricemath_fluid_twophase::basic::lockhart_martinelli_xtt_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = lockhart_martinelli_xtt_u(
///     m(0.3),
///     Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`lockhart_martinelli_xtt`]: the plain call.
/// # References
/// - Same method as `lockhart_martinelli_xtt`; see its References.
pub fn lockhart_martinelli_xtt_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let ph = phases.parts();
    let m = [x, ph[0], ph[1], ph[2], ph[3]];
    let a: [f64; 5] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &meta5(&a),
        lockhart_martinelli_xtt::<T>(x.value(), phases.phases()),
        |a| grad5(a, lockhart_martinelli_xtt::<Dual<f64, 5>>),
    )
}

/// `lockhart_martinelli_xtt` with arrays of values and standard deviations and an optional correlation matrix.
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
/// use ricemath_fluid_twophase::basic::lockhart_martinelli_xtt_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let s = [0.003, 10.0, 0.01, 1e-5, 1.8e-7];
/// let p = lockhart_martinelli_xtt_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`lockhart_martinelli_xtt`]: the plain call.
/// # References
/// - Same method as `lockhart_martinelli_xtt`; see its References.
pub fn lockhart_martinelli_xtt_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| lockhart_martinelli_xtt::<f64>(values[0], ph));
    run_p(values, std_devs, correlation, &meta5(values), plain, |a| {
        grad5(a, lockhart_martinelli_xtt::<Dual<f64, 5>>)
    })
}

// Validate only the value: an undefined derivative does not invalidate a finite result.
fn real_value<T: Real>(result: T) -> Result<T, Error> {
    if result.value().is_finite() {
        Ok(result)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[rustfmt::skip]
#[path = "generated/basic.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{
        homogeneous_density, homogeneous_void_fraction, lockhart_martinelli_xtt, mcadams_viscosity,
        slip_void_fraction,
    };
    use crate::error::Error;
    use crate::phases::Phases;

    #[test]
    fn ends_of_the_quality() {
        let p = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5).unwrap();
        assert_eq!(homogeneous_void_fraction(0.0, p).unwrap().to_bits(), 0);
        assert_eq!(
            homogeneous_void_fraction(1.0, p).unwrap().to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            homogeneous_density(0.0, p).unwrap().to_bits(),
            958.35_f64.to_bits()
        );
        assert_eq!(
            mcadams_viscosity(1.0, p).unwrap().to_bits(),
            1.227e-5_f64.to_bits()
        );
        assert_eq!(lockhart_martinelli_xtt(1.0, p).unwrap().to_bits(), 0);
        assert!(matches!(
            lockhart_martinelli_xtt(0.0, p),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            slip_void_fraction(0.5, p, 0.0),
            Err(Error::InvalidInput { name: "slip", .. })
        ));
    }

    #[test]
    fn slip_one_is_homogeneous() {
        let p = Phases::new(1260.0_f32, 20.2, 2.4e-4, 1.1e-5).unwrap();
        for x in [0.0_f32, 1e-6, 0.1, 0.5, 0.9, 1.0] {
            assert_eq!(
                slip_void_fraction(x, p, 1.0).unwrap().to_bits(),
                homogeneous_void_fraction(x, p).unwrap().to_bits()
            );
        }
    }
}
