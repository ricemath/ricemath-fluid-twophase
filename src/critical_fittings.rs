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
