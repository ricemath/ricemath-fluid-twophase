//! Critical flow and two-phase fitting methods.
//!
//! Six functions, each named for its author, generic over the sealed [`crate::Float`] trait
//! (`f32` and `f64`), `no_std`, no allocation, transcendental math through `libm`:
//! - [`critical_pressure_ratio_leung`] and [`critical_mass_flux_leung`]: Leung omega method,
//! - [`critical_slip_ratio_fauske`] and [`critical_slip_ratio_moody`]: critical slip ratios,
//! - [`fitting_multiplier_homogeneous`] and [`fitting_multiplier_chisholm`]: fitting multipliers.
//!
//! Fauske and Moody are both provided because they differ significantly: the exponent of the
//! density ratio is 1/2 for Fauske and 1/3 for Moody. The Chisholm `b` is an argument; no table
//! of `b` values is held. The functions are checked against the reference values in
//! `tests/fixtures/critical_fittings.tsv`, made by `tools/oracle/gen_critical_fittings.py`
//! (mpmath at 50 digits). Citations are `read: none` and the locator is missing.

use crate::error::{Error, check_between, check_fraction, check_positive, value};
use crate::float::Float;

/// Checks the density pair: both finite, positive and `rho_liquid >= rho_gas`.
fn check_densities<T: Float>(rho_liquid: T, rho_gas: T) -> Result<(), Error> {
    check_positive("rho_liquid", rho_liquid)?;
    check_positive("rho_gas", rho_gas)?;
    if rho_liquid < rho_gas {
        return Err(Error::InvalidInput {
            name: "rho_gas",
            reason: "must not exceed rho_liquid",
        });
    }
    Ok(())
}

/// Estimates the critical pressure divided by the upstream pressure with the Leung omega model.
/// Use it to locate the pressure ratio for choked flow.
///
/// Leung omega critical pressure ratio `r = p_critical / p0`.
///
/// # Usage
///
/// `r` is the root in `(0, 1)` of `r^2 + (w^2 - 2 w)(1 - r)^2 + 2 w^2 ln r + 2 w^2 (1 - r) = 0`,
/// found by bisection (libm only, no allocation, at most 200 steps). Input: the omega
/// parameter `w`, dimensionless, finite and `> 0`. Result: dimensionless, in `(0, 1)`;
/// `w = 1` gives `exp(-1/2)`. Valid range: the domain above; the published range of the
/// method was not read. Citation: Leung (1986), locator missing, read: none.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `w` when it is not finite or not greater than 0.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::critical_fittings::critical_pressure_ratio_leung;
///
/// let r = critical_pressure_ratio_leung(1.0_f64).unwrap();
/// assert!((r - (-0.5_f64).exp()).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`critical_mass_flux_leung`]: the mass flux from this ratio.
/// - Reading: [Choked flow](https://en.wikipedia.org/wiki/Choked_flow), background on the method.
///
/// # References
///
/// - Kind: algorithm. Method: `docs/methods/critical_fittings.md#critical_pressure_ratio_leung`.
/// - formula: Leung (1986), A generalized correlation for one-component homogeneous equilibrium flashing choked flow, doi:10.1002/aic.690321019; locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
pub fn critical_pressure_ratio_leung<T: Float>(w: T) -> Result<T, Error> {
    check_positive("w", w)?;
    let two = T::TWO;
    let w2 = w * w;
    let a = w2 - two * w;
    let residual = |r: T| {
        let s = T::ONE - r;
        r * r + a * s * s + two * w2 * r.ln() + two * w2 * s
    };
    let (mut lo, mut hi) = (T::ZERO, T::ONE);
    for _ in 0..200 {
        let mid = T::HALF * (lo + hi);
        if mid <= lo || mid >= hi {
            break;
        }
        if residual(mid) < T::ZERO {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    value(T::HALF * (lo + hi))
}

/// Estimates the mass flow per unit area at choking with the Leung omega model.
/// Use it with upstream pressure, density and the omega parameter.
///
/// Leung omega critical mass flux `G = r sqrt(p0 rho0 / w)`.
///
/// # Usage
///
/// Inputs: omega parameter `w` (dimensionless, `> 0`), stagnation pressure `p0` (Pa, `> 0`)
/// and stagnation density `rho0` (kg/m^3, `> 0`); `r` is [`critical_pressure_ratio_leung`].
/// Result: `G` in kg/(m^2 s). Valid range: the domain above; the published range was not
/// read. Citation: Leung (1986), locator missing, read: none.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the domain, checked as `w`, `p0`,
/// `rho0`. [`Error::NoValue`] means the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::critical_fittings::critical_mass_flux_leung;
///
/// let g = critical_mass_flux_leung(1.0_f64, 1.0e6, 800.0).unwrap();
/// assert!((g - 17155.277699214137).abs() < 1e-8 * g);
/// ```
///
/// # See also
///
/// - [`critical_pressure_ratio_leung`]: the critical pressure ratio.
/// - Reading: [Mass flux](https://en.wikipedia.org/wiki/Mass_flux), background on the method.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/critical_fittings.md#critical_mass_flux_leung`.
/// - formula: Leung (1986), A generalized correlation for one-component homogeneous equilibrium flashing choked flow, doi:10.1002/aic.690321019; locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
pub fn critical_mass_flux_leung<T: Float>(w: T, p0: T, rho0: T) -> Result<T, Error> {
    check_positive("w", w)?;
    check_positive("p0", p0)?;
    check_positive("rho0", rho0)?;
    let r = critical_pressure_ratio_leung(w)?;
    value(r * (p0 * rho0 / w).sqrt())
}

/// Estimates the gas-to-liquid speed ratio at choking with the Fauske model.
/// Use it when the two phase densities are known.
///
/// Fauske critical slip ratio `S = (rho_liquid / rho_gas)^(1/2)`.
///
/// # Usage
///
/// Inputs: liquid and gas density in one consistent unit (kg/m^3), both finite and `> 0`,
/// with `rho_liquid / rho_gas >= 1`. Result: slip ratio, dimensionless, `>= 1`. It differs
/// much from [`critical_slip_ratio_moody`] (exponent 1/3). Valid range: the domain above;
/// the published range was not read. Citation: Fauske (1962), locator missing, read: none.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `rho_liquid` or `rho_gas`, checked in that order.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::critical_fittings::critical_slip_ratio_fauske;
///
/// assert_eq!(critical_slip_ratio_fauske(1000.0_f64, 10.0).unwrap(), 100.0_f64.sqrt());
/// ```
///
/// # See also
///
/// - [`critical_slip_ratio_moody`]: the exponent 1/3 form.
/// - Reading: [Slip ratio](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)), background on the method.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/critical_fittings.md#critical_slip_ratio_fauske`.
/// - formula: Fauske (1962), CONTRIBUTION TO THE THEORY OF TWO-PHASE, ONE-COMPONENT CRITICAL FLOW, doi:10.2172/4749073; locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
pub fn critical_slip_ratio_fauske<T: Float>(rho_liquid: T, rho_gas: T) -> Result<T, Error> {
    check_densities(rho_liquid, rho_gas)?;
    value((rho_liquid / rho_gas).sqrt())
}

/// Estimates the gas-to-liquid speed ratio at choking with the Moody model.
/// Use it when the two phase densities are known.
///
/// Moody critical slip ratio `S = (rho_liquid / rho_gas)^(1/3)`.
///
/// # Usage
///
/// Inputs: liquid and gas density in one consistent unit (kg/m^3), both finite and `> 0`,
/// with `rho_liquid / rho_gas >= 1`. Result: slip ratio, dimensionless, `>= 1`. It differs
/// much from [`critical_slip_ratio_fauske`] (exponent 1/2). Valid range: the domain above;
/// the published range was not read. Citation: Moody (1965), locator missing, read: none.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `rho_liquid` or `rho_gas`, checked in that order.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::critical_fittings::critical_slip_ratio_moody;
///
/// let s = critical_slip_ratio_moody(1000.0_f64, 1.0).unwrap();
/// assert!((s - 10.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`critical_slip_ratio_fauske`]: the exponent 1/2 form.
/// - Reading: [Slip ratio](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)), background on the method.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/critical_fittings.md#critical_slip_ratio_moody`.
/// - formula: Moody (1965), Maximum Flow Rate of a Single Component, Two-Phase Mixture, doi:10.1115/1.3689029; locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
pub fn critical_slip_ratio_moody<T: Float>(rho_liquid: T, rho_gas: T) -> Result<T, Error> {
    check_densities(rho_liquid, rho_gas)?;
    value((rho_liquid / rho_gas).powf(T::ONE / T::from_f64(3.0)))
}

/// Estimates a factor for two-phase pressure loss through a fitting.
/// Use it with a liquid-only loss when both phases are assumed to move at one speed.
///
/// Homogeneous two-phase fitting multiplier `1 + x (rho_liquid / rho_gas - 1)`.
///
/// # Usage
///
/// Inputs: mass quality `x` in `[0, 1]` (dimensionless) and the densities of
/// [`critical_slip_ratio_fauske`]. Result: dimensionless; `x = 0` gives 1 and `x = 1` gives
/// `rho_liquid / rho_gas`. Valid range: the domain above; the published range was not read.
/// Citation: homogeneous model, commonly quoted form, locator missing, read: none.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the domain, checked as `x`,
/// `rho_liquid`, `rho_gas`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::critical_fittings::fitting_multiplier_homogeneous;
///
/// assert_eq!(fitting_multiplier_homogeneous(0.0_f64, 1000.0, 1.0).unwrap(), 1.0);
/// ```
///
/// # See also
///
/// - [`fitting_multiplier_chisholm`]: the same with a `b` term.
/// - Reading: [Pressure drop](https://en.wikipedia.org/wiki/Pressure_drop), background on the method.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/critical_fittings.md#fitting_multiplier_homogeneous`.
pub fn fitting_multiplier_homogeneous<T: Float>(
    x: T,
    rho_liquid: T,
    rho_gas: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_densities(rho_liquid, rho_gas)?;
    value(T::ONE + x * (rho_liquid / rho_gas - T::ONE))
}

/// Estimates a factor for two-phase pressure loss through a fitting.
/// Use it with a liquid-only loss and a supplied Chisholm B coefficient.
///
/// Chisholm B-form fitting multiplier `1 + (rho_liquid / rho_gas - 1)(b x (1 - x) + x^2)`.
///
/// # Usage
///
/// Inputs: mass quality `x` in `[0, 1]`, the densities of [`critical_slip_ratio_fauske`], and
/// `b` (dimensionless, finite and `>= 0`, given by the caller; no table of `b` is held).
/// Result: dimensionless; `b = 1` equals [`fitting_multiplier_homogeneous`]. Valid range: the
/// domain above; the published range was not read. Citation: Chisholm B-form, commonly quoted
/// form, locator missing, read: none.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first input outside the domain, checked as `x`,
/// `rho_liquid`, `rho_gas`, `b`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::critical_fittings::fitting_multiplier_chisholm;
///
/// assert_eq!(fitting_multiplier_chisholm(1.0_f64, 1000.0, 1.0, 5.0).unwrap(), 1000.0);
/// ```
///
/// # See also
///
/// - [`fitting_multiplier_homogeneous`]: the case `b = 1`.
/// - Reading: [Pressure drop](https://en.wikipedia.org/wiki/Pressure_drop), background on the method.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/critical_fittings.md#fitting_multiplier_chisholm`.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
pub fn fitting_multiplier_chisholm<T: Float>(
    x: T,
    rho_liquid: T,
    rho_gas: T,
    b: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_densities(rho_liquid, rho_gas)?;
    check_between("b", b, 0.0, f64::MAX)?;
    value(T::ONE + (rho_liquid / rho_gas - T::ONE) * (b * x * (T::ONE - x) + x * x))
}

// ---- uncertain forms (module `crate::uncertain`) ----

use crate::uncertain::{
    Measured, Meta, Propagated, Uncertain, UncertainError, no_slope, run_p, run_u,
};

/// Slope `dr/dw` of the Leung ratio by the implicit function rule on
/// `F(r, w) = r^2 + (w^2 - 2 w)(1 - r)^2 + 2 w^2 ln r + 2 w^2 (1 - r) = 0`: `-F_w / F_r`.
fn leung_ratio_slope(w: f64, r: f64) -> f64 {
    let s = 1.0 - r;
    let f_r = 2.0 * r - 2.0 * (w * w - 2.0 * w) * s + 2.0 * w * w / r - 2.0 * w * w;
    let f_w = (2.0 * w - 2.0) * s * s + 4.0 * w * libm::log(r) + 4.0 * w * s;
    -f_w / f_r
}

const CRITICAL_PRESSURE_RATIO_LEUNG_NAMES: [&str; 1] = ["w"];

const CRITICAL_PRESSURE_RATIO_LEUNG_REASONS: [&str; 1] = no_slope!("w");

fn critical_pressure_ratio_leung_meta() -> Meta<1> {
    Meta {
        names: CRITICAL_PRESSURE_RATIO_LEUNG_NAMES,
        reasons: CRITICAL_PRESSURE_RATIO_LEUNG_REASONS,
        lo: [0.0],
        hi: [f64::INFINITY],
    }
}

fn critical_pressure_ratio_leung_gradient(a: [f64; 1]) -> [f64; 1] {
    let [w] = a;
    let r = critical_pressure_ratio_leung::<f64>(w).unwrap_or(f64::NAN);
    [leung_ratio_slope(w, r)]
}

/// `critical_pressure_ratio_leung` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`](crate::uncertain::MeasuredPhases), made with `Phases::new_u`). The value has the bits of the plain result.
/// Leung omega critical pressure ratio; the slope is the implicit derivative of the equation that `r` solves.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `critical_pressure_ratio_leung`. The plain call is unchanged;
/// give one `Measured` for each input: `w`. A standard deviation has the unit of its input.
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
/// use ricemath_fluid_twophase::critical_fittings::critical_pressure_ratio_leung_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = critical_pressure_ratio_leung_u(
///     m(1.0)
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`critical_pressure_ratio_leung`]: the plain call.
///
/// # References
///
/// - Same method as `critical_pressure_ratio_leung`; see its References.
pub fn critical_pressure_ratio_leung_u<T: Float>(
    w: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [w];
    run_u(
        m,
        &critical_pressure_ratio_leung_meta(),
        critical_pressure_ratio_leung::<T>(w.value()),
        |a| critical_pressure_ratio_leung_gradient(*a),
    )
}

/// `critical_pressure_ratio_leung` with arrays of values and standard deviations and an optional correlation matrix.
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
/// use ricemath_fluid_twophase::critical_fittings::critical_pressure_ratio_leung_propagate;
/// let v = [1.0];
/// let s = [1.0 * 0.01];
/// let p = critical_pressure_ratio_leung_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`critical_pressure_ratio_leung`]: the plain call.
///
/// # References
///
/// - Same method as `critical_pressure_ratio_leung`; see its References.
pub fn critical_pressure_ratio_leung_propagate(
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    let plain = critical_pressure_ratio_leung::<f64>(values[0]);
    run_p(
        values,
        std_devs,
        correlation,
        &critical_pressure_ratio_leung_meta(),
        plain,
        |a| critical_pressure_ratio_leung_gradient(*a),
    )
}

const CRITICAL_MASS_FLUX_LEUNG_NAMES: [&str; 3] = ["w", "p0", "rho0"];

const CRITICAL_MASS_FLUX_LEUNG_REASONS: [&str; 3] = no_slope!("w", "p0", "rho0");

fn critical_mass_flux_leung_meta(a: &[f64; 3]) -> Meta<3> {
    let _ = a;
    Meta {
        names: CRITICAL_MASS_FLUX_LEUNG_NAMES,
        reasons: CRITICAL_MASS_FLUX_LEUNG_REASONS,
        lo: [0.0, 0.0, 0.0],
        hi: [f64::INFINITY, f64::INFINITY, f64::INFINITY],
    }
}

fn critical_mass_flux_leung_gradient(a: &[f64; 3]) -> [f64; 3] {
    let [w, p0, rho0] = *a;
    let r = critical_pressure_ratio_leung::<f64>(w).unwrap_or(f64::NAN);
    let s = libm::sqrt(p0 * rho0 / w);
    [
        leung_ratio_slope(w, r) * s - r * s / (2.0 * w),
        r * s / (2.0 * p0),
        r * s / (2.0 * rho0),
    ]
}

/// `critical_mass_flux_leung` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`](crate::uncertain::MeasuredPhases), made with `Phases::new_u`). The value has the bits of the plain result.
/// Leung omega critical mass flux; the slope for `w` uses the implicit derivative of the ratio.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `critical_mass_flux_leung`. The plain call is unchanged;
/// give one `Measured` for each input: `w`, `p0`, `rho0`. A standard deviation has the unit of its input.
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
/// use ricemath_fluid_twophase::critical_fittings::critical_mass_flux_leung_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = critical_mass_flux_leung_u(
///     m(1.0),
///     m(1.0e6),
///     m(800.0)
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`critical_mass_flux_leung`]: the plain call.
///
/// # References
///
/// - Same method as `critical_mass_flux_leung`; see its References.
pub fn critical_mass_flux_leung_u<T: Float>(
    w: Measured<T>,
    p0: Measured<T>,
    rho0: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [w, p0, rho0];
    let a: [f64; 3] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &critical_mass_flux_leung_meta(&a),
        critical_mass_flux_leung::<T>(w.value(), p0.value(), rho0.value()),
        critical_mass_flux_leung_gradient,
    )
}

/// `critical_mass_flux_leung` with arrays of values and standard deviations and an optional correlation matrix.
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
/// use ricemath_fluid_twophase::critical_fittings::critical_mass_flux_leung_propagate;
/// let v = [1.0, 1.0e6, 800.0];
/// let s = [1.0 * 0.01, 1.0e6 * 0.01, 800.0 * 0.01];
/// let p = critical_mass_flux_leung_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`critical_mass_flux_leung`]: the plain call.
///
/// # References
///
/// - Same method as `critical_mass_flux_leung`; see its References.
pub fn critical_mass_flux_leung_propagate(
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    let plain = critical_mass_flux_leung::<f64>(values[0], values[1], values[2]);
    run_p(
        values,
        std_devs,
        correlation,
        &critical_mass_flux_leung_meta(values),
        plain,
        critical_mass_flux_leung_gradient,
    )
}

const CRITICAL_SLIP_RATIO_FAUSKE_NAMES: [&str; 2] = ["rho_liquid", "rho_gas"];

const CRITICAL_SLIP_RATIO_FAUSKE_REASONS: [&str; 2] = no_slope!("rho_liquid", "rho_gas");

fn critical_slip_ratio_fauske_meta(a: &[f64; 2]) -> Meta<2> {
    let _ = a;
    Meta {
        names: CRITICAL_SLIP_RATIO_FAUSKE_NAMES,
        reasons: CRITICAL_SLIP_RATIO_FAUSKE_REASONS,
        lo: [a[1], 0.0],
        hi: [f64::INFINITY, a[0]],
    }
}

fn critical_slip_ratio_fauske_gradient(a: &[f64; 2]) -> [f64; 2] {
    let [rho_liquid, rho_gas] = *a;
    let s = libm::sqrt(rho_liquid / rho_gas);
    [s / (2.0 * rho_liquid), -s / (2.0 * rho_gas)]
}

/// `critical_slip_ratio_fauske` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`](crate::uncertain::MeasuredPhases), made with `Phases::new_u`). The value has the bits of the plain result.
/// Fauske critical slip ratio.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `critical_slip_ratio_fauske`. The plain call is unchanged;
/// give one `Measured` for each input: `rho_liquid`, `rho_gas`. A standard deviation has the unit of its input.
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
/// use ricemath_fluid_twophase::critical_fittings::critical_slip_ratio_fauske_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = critical_slip_ratio_fauske_u(
///     m(1000.0),
///     m(10.0)
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`critical_slip_ratio_fauske`]: the plain call.
///
/// # References
///
/// - Same method as `critical_slip_ratio_fauske`; see its References.
pub fn critical_slip_ratio_fauske_u<T: Float>(
    rho_liquid: Measured<T>,
    rho_gas: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [rho_liquid, rho_gas];
    let a: [f64; 2] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &critical_slip_ratio_fauske_meta(&a),
        critical_slip_ratio_fauske::<T>(rho_liquid.value(), rho_gas.value()),
        critical_slip_ratio_fauske_gradient,
    )
}

/// `critical_slip_ratio_fauske` with arrays of values and standard deviations and an optional correlation matrix.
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
/// use ricemath_fluid_twophase::critical_fittings::critical_slip_ratio_fauske_propagate;
/// let v = [1000.0, 10.0];
/// let s = [1000.0 * 0.01, 10.0 * 0.01];
/// let p = critical_slip_ratio_fauske_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`critical_slip_ratio_fauske`]: the plain call.
///
/// # References
///
/// - Same method as `critical_slip_ratio_fauske`; see its References.
pub fn critical_slip_ratio_fauske_propagate(
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let plain = critical_slip_ratio_fauske::<f64>(values[0], values[1]);
    run_p(
        values,
        std_devs,
        correlation,
        &critical_slip_ratio_fauske_meta(values),
        plain,
        critical_slip_ratio_fauske_gradient,
    )
}

const CRITICAL_SLIP_RATIO_MOODY_NAMES: [&str; 2] = ["rho_liquid", "rho_gas"];

const CRITICAL_SLIP_RATIO_MOODY_REASONS: [&str; 2] = no_slope!("rho_liquid", "rho_gas");

fn critical_slip_ratio_moody_meta(a: &[f64; 2]) -> Meta<2> {
    let _ = a;
    Meta {
        names: CRITICAL_SLIP_RATIO_MOODY_NAMES,
        reasons: CRITICAL_SLIP_RATIO_MOODY_REASONS,
        lo: [a[1], 0.0],
        hi: [f64::INFINITY, a[0]],
    }
}

fn critical_slip_ratio_moody_gradient(a: &[f64; 2]) -> [f64; 2] {
    let [rho_liquid, rho_gas] = *a;
    let s = libm::pow(rho_liquid / rho_gas, 1.0 / 3.0);
    [s / (3.0 * rho_liquid), -s / (3.0 * rho_gas)]
}

/// `critical_slip_ratio_moody` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`](crate::uncertain::MeasuredPhases), made with `Phases::new_u`). The value has the bits of the plain result.
/// Moody critical slip ratio.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `critical_slip_ratio_moody`. The plain call is unchanged;
/// give one `Measured` for each input: `rho_liquid`, `rho_gas`. A standard deviation has the unit of its input.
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
/// use ricemath_fluid_twophase::critical_fittings::critical_slip_ratio_moody_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = critical_slip_ratio_moody_u(
///     m(1000.0),
///     m(1.0)
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`critical_slip_ratio_moody`]: the plain call.
///
/// # References
///
/// - Same method as `critical_slip_ratio_moody`; see its References.
pub fn critical_slip_ratio_moody_u<T: Float>(
    rho_liquid: Measured<T>,
    rho_gas: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [rho_liquid, rho_gas];
    let a: [f64; 2] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &critical_slip_ratio_moody_meta(&a),
        critical_slip_ratio_moody::<T>(rho_liquid.value(), rho_gas.value()),
        critical_slip_ratio_moody_gradient,
    )
}

/// `critical_slip_ratio_moody` with arrays of values and standard deviations and an optional correlation matrix.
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
/// use ricemath_fluid_twophase::critical_fittings::critical_slip_ratio_moody_propagate;
/// let v = [1000.0, 1.0];
/// let s = [1000.0 * 0.01, 1.0 * 0.01];
/// let p = critical_slip_ratio_moody_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`critical_slip_ratio_moody`]: the plain call.
///
/// # References
///
/// - Same method as `critical_slip_ratio_moody`; see its References.
pub fn critical_slip_ratio_moody_propagate(
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let plain = critical_slip_ratio_moody::<f64>(values[0], values[1]);
    run_p(
        values,
        std_devs,
        correlation,
        &critical_slip_ratio_moody_meta(values),
        plain,
        critical_slip_ratio_moody_gradient,
    )
}

const FITTING_MULTIPLIER_HOMOGENEOUS_NAMES: [&str; 3] = ["x", "rho_liquid", "rho_gas"];

const FITTING_MULTIPLIER_HOMOGENEOUS_REASONS: [&str; 3] = no_slope!("x", "rho_liquid", "rho_gas");

fn fitting_multiplier_homogeneous_meta(a: &[f64; 3]) -> Meta<3> {
    let _ = a;
    Meta {
        names: FITTING_MULTIPLIER_HOMOGENEOUS_NAMES,
        reasons: FITTING_MULTIPLIER_HOMOGENEOUS_REASONS,
        lo: [0.0, a[2], 0.0],
        hi: [1.0, f64::INFINITY, a[1]],
    }
}

fn fitting_multiplier_homogeneous_gradient(a: &[f64; 3]) -> [f64; 3] {
    let [x, rho_liquid, rho_gas] = *a;
    [
        rho_liquid / rho_gas - 1.0,
        x / rho_gas,
        -x * rho_liquid / (rho_gas * rho_gas),
    ]
}

/// `fitting_multiplier_homogeneous` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`](crate::uncertain::MeasuredPhases), made with `Phases::new_u`). The value has the bits of the plain result.
/// Homogeneous two-phase fitting multiplier.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `fitting_multiplier_homogeneous`. The plain call is unchanged;
/// give one `Measured` for each input: `x`, `rho_liquid`, `rho_gas`. A standard deviation has the unit of its input.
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
/// use ricemath_fluid_twophase::critical_fittings::fitting_multiplier_homogeneous_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = fitting_multiplier_homogeneous_u(
///     m(0.3),
///     m(1000.0),
///     m(1.0)
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`fitting_multiplier_homogeneous`]: the plain call.
///
/// # References
///
/// - Same method as `fitting_multiplier_homogeneous`; see its References.
pub fn fitting_multiplier_homogeneous_u<T: Float>(
    x: Measured<T>,
    rho_liquid: Measured<T>,
    rho_gas: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [x, rho_liquid, rho_gas];
    let a: [f64; 3] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &fitting_multiplier_homogeneous_meta(&a),
        fitting_multiplier_homogeneous::<T>(x.value(), rho_liquid.value(), rho_gas.value()),
        fitting_multiplier_homogeneous_gradient,
    )
}

/// `fitting_multiplier_homogeneous` with arrays of values and standard deviations and an optional correlation matrix.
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
/// use ricemath_fluid_twophase::critical_fittings::fitting_multiplier_homogeneous_propagate;
/// let v = [0.3, 1000.0, 1.0];
/// let s = [0.3 * 0.01, 1000.0 * 0.01, 1.0 * 0.01];
/// let p = fitting_multiplier_homogeneous_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`fitting_multiplier_homogeneous`]: the plain call.
///
/// # References
///
/// - Same method as `fitting_multiplier_homogeneous`; see its References.
pub fn fitting_multiplier_homogeneous_propagate(
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    let plain = fitting_multiplier_homogeneous::<f64>(values[0], values[1], values[2]);
    run_p(
        values,
        std_devs,
        correlation,
        &fitting_multiplier_homogeneous_meta(values),
        plain,
        fitting_multiplier_homogeneous_gradient,
    )
}

const FITTING_MULTIPLIER_CHISHOLM_NAMES: [&str; 4] = ["x", "rho_liquid", "rho_gas", "b"];

const FITTING_MULTIPLIER_CHISHOLM_REASONS: [&str; 4] = no_slope!("x", "rho_liquid", "rho_gas", "b");

fn fitting_multiplier_chisholm_meta(a: &[f64; 4]) -> Meta<4> {
    let _ = a;
    Meta {
        names: FITTING_MULTIPLIER_CHISHOLM_NAMES,
        reasons: FITTING_MULTIPLIER_CHISHOLM_REASONS,
        lo: [0.0, a[2], 0.0, 0.0],
        hi: [1.0, f64::INFINITY, a[1], f64::INFINITY],
    }
}

fn fitting_multiplier_chisholm_gradient(a: &[f64; 4]) -> [f64; 4] {
    let [x, rho_liquid, rho_gas, b] = *a;
    let q = b * x * (1.0 - x) + x * x;
    let r = rho_liquid / rho_gas;
    [
        (r - 1.0) * (b * (1.0 - 2.0 * x) + 2.0 * x),
        q / rho_gas,
        -q * rho_liquid / (rho_gas * rho_gas),
        (r - 1.0) * x * (1.0 - x),
    ]
}

/// `fitting_multiplier_chisholm` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`](crate::uncertain::MeasuredPhases), made with `Phases::new_u`). The value has the bits of the plain result.
/// Chisholm B-form fitting multiplier.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `fitting_multiplier_chisholm`. The plain call is unchanged;
/// give one `Measured` for each input: `x`, `rho_liquid`, `rho_gas`, `b`. A standard deviation has the unit of its input.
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
/// use ricemath_fluid_twophase::critical_fittings::fitting_multiplier_chisholm_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let r = fitting_multiplier_chisholm_u(
///     m(0.3),
///     m(1000.0),
///     m(1.0),
///     m(5.0)
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`fitting_multiplier_chisholm`]: the plain call.
///
/// # References
///
/// - Same method as `fitting_multiplier_chisholm`; see its References.
pub fn fitting_multiplier_chisholm_u<T: Float>(
    x: Measured<T>,
    rho_liquid: Measured<T>,
    rho_gas: Measured<T>,
    b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [x, rho_liquid, rho_gas, b];
    let a: [f64; 4] = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &fitting_multiplier_chisholm_meta(&a),
        fitting_multiplier_chisholm::<T>(x.value(), rho_liquid.value(), rho_gas.value(), b.value()),
        fitting_multiplier_chisholm_gradient,
    )
}

/// `fitting_multiplier_chisholm` with arrays of values and standard deviations and an optional correlation matrix.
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
/// use ricemath_fluid_twophase::critical_fittings::fitting_multiplier_chisholm_propagate;
/// let v = [0.3, 1000.0, 1.0, 5.0];
/// let s = [0.3 * 0.01, 1000.0 * 0.01, 1.0 * 0.01, 5.0 * 0.01];
/// let p = fitting_multiplier_chisholm_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`fitting_multiplier_chisholm`]: the plain call.
///
/// # References
///
/// - Same method as `fitting_multiplier_chisholm`; see its References.
pub fn fitting_multiplier_chisholm_propagate(
    values: &[f64; 4],
    std_devs: &[f64; 4],
    correlation: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<f64, 4>, UncertainError> {
    let plain = fitting_multiplier_chisholm::<f64>(values[0], values[1], values[2], values[3]);
    run_p(
        values,
        std_devs,
        correlation,
        &fitting_multiplier_chisholm_meta(values),
        plain,
        fitting_multiplier_chisholm_gradient,
    )
}
