//! Void fraction by the slip ratios of Zivi, Chisholm and Smith, by Armand's factor and by
//! the Lockhart-Martinelli parameter.
//!
//! Row: `VOID-SLIP-CORRELATIONS`. Spec: `spec/void_slip.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), the functions of the same names.
//!
//! `x` is the flow quality, finite and in `[0, 1]`. `r = rho_liquid / rho_gas` comes from a
//! [`Phases`] value. The first three return [`slip_void_fraction`] of the slip ratio `S`:
//!
//! ```text
//! Zivi:     S = r.cbrt()
//! Chisholm: S = (1 + x (r - 1)).sqrt()
//! Smith:    K = SMITH_K; q = K (1 - x); S = K + (1 - K) ((x r + q) / (x + q)).sqrt()
//! Armand:   alpha = 0.833 * homogeneous void fraction
//! Lockhart-Martinelli: alpha = 1 / (1 + 0.28 t^0.71)
//!     t = ((1 - x) / x)^0.9 (rho_gas / rho_liquid)^0.5 (mu_liquid / mu_gas)^0.1
//! ```
//!
//! Smith's form is the published ratio with the numerator and the denominator multiplied by
//! `x`, so `S = 1` and the void fraction is 0 at `x = 0` (the published form is `NaN` there).
//! In the Lockhart-Martinelli form `t` is infinite at `x = 0` and the void fraction is 0.
//! `t` is computed in the same operation order as
//! [`lockhart_martinelli_xtt`](crate::lockhart_martinelli_xtt); that function is not called
//! (it has no finite value at `x = 0`). Every coefficient is `T::from_f64` of the decimal.
//! No correlation range is checked.

use crate::basic::{homogeneous_void_fraction, slip_void_fraction};
use crate::error::{Error, check_fraction, value};
use crate::float::Float;
use crate::phases::Phases;

/// Smith's entrainment ratio `K` (the fraction of the liquid traveling with the gas).
pub const SMITH_K: f64 = 0.4;

/// Estimates the share of pipe area occupied by gas with the Zivi model.
/// Use it when slip is to be estimated from phase densities.
///
/// The void fraction by Zivi's slip ratio `S = (rho_liquid / rho_gas).cbrt()`.
///
/// # Usage
///
/// Use Zivi for a slip ratio determined by the density ratio alone; use
/// [`chisholm_void_fraction`] for a slip ratio that also depends on quality.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities (e.g. kg/m^3) and dynamic viscosities
/// (e.g. Pa s), with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`.
/// Use one consistent set of units; the returned gas area fraction is dimensionless.
/// No published correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
/// [`Error::NoValue`] if the computed slip is nonfinite (e.g. the density ratio overflows).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, zivi_void_fraction};
/// let phases = Phases::new(8.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// // Density ratio 8 gives slip 2 at this quality.
/// assert_eq!(zivi_void_fraction(0.5, phases), Ok(0.8));
/// ```
///
/// # See also
///
/// - [`chisholm_void_fraction`]: quality-dependent slip.
/// - [`slip_void_fraction`]: supply a known slip ratio.
/// - [`homogeneous_void_fraction`]: assume equal phase velocities.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// # References
/// - Kind: derived. Method: `docs/methods/void_slip.md#zivi_void_fraction`.
/// - see-also: Zivi (1964), Estimation of steady-state steam void-fraction by means of the principle of minimum entropy production (the title as the spec of `void_slip` names it); locator missing; not read by anyone here.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/void_slip.yaml`; shared relations for [zivi_void_fraction, chisholm_void_fraction,
/// smith_void_fraction, armand_void_fraction, lockhart_martinelli_void_fraction].
///
/// Formula: slip form with S = (rho_l / rho_g)^(1/3) (Zivi), S = sqrt(1 - x (1 - rho_l / rho_g))
/// (Chisholm), S = K + (1 - K) sqrt((rho_l / rho_g + K (1 - x) / x) / (1 + K (1 - x) / x)), K = 0.4
/// (Smith); alpha = 0.833 alpha_h (Armand); alpha = 1 / (1 + 0.28 Xtt^0.71) (Lockhart-Martinelli)
///
/// Domain: x finite in [0, 1] (else InvalidInput x); Phases rules; no correlation range is checked
/// (the published ranges were not read)
///
/// Spec citations (not read; no new source claim):
/// - source: "Zivi, S. M., the void fraction from the principle of minimum entropy production
/// (paper, 1964 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Chisholm, D., the slip ratio of two-phase flow (paper, 1973 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Smith, S. L., the void fractions in two-phase flow (paper, 1969 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Armand, A. A., the resistance during the movement of a two-phase system in horizontal
/// pipes (paper, 1946 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Butterworth, D., a comparison of some void-fraction relationships (paper, 1975 as
/// commonly cited; the form 1 / (1 + 0.28 Xtt^0.71))"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn zivi_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let slip = value((rho_liquid / rho_gas).cbrt())?;
    slip_void_fraction(x, phases, slip)
}

/// Estimates the share of pipe area occupied by gas with the Chisholm model.
/// Use it when slip is to vary with mass quality and phase densities.
///
/// The void fraction by Chisholm's slip ratio `S = (1 + x (rho_liquid / rho_gas - 1)).sqrt()`.
///
/// # Usage
///
/// Use Chisholm for slip that depends on quality and the density ratio; use
/// [`zivi_void_fraction`] for slip determined by the density ratio alone.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities (e.g. kg/m^3) and dynamic viscosities
/// (e.g. Pa s), with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`.
/// Use one consistent set of units; the returned gas area fraction is dimensionless.
/// No published correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
/// [`Error::NoValue`] if the computed slip is nonfinite (e.g. the density ratio overflows).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, chisholm_void_fraction};
/// let phases = Phases::new(7.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// // At x = 0.5 the slip is sqrt(1 + 0.5 * 6) = 2.
/// assert_eq!(chisholm_void_fraction(0.5, phases), Ok(3.5 / 4.5));
/// ```
///
/// # See also
///
/// - [`zivi_void_fraction`]: density-only slip.
/// - [`smith_void_fraction`]: slip with liquid entrainment.
/// - [`slip_void_fraction`]: supply a known slip ratio.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// # References
/// - Kind: published. Method: `docs/methods/void_slip.md#chisholm_void_fraction`.
/// - formula: Chisholm (1973), The slip ratio of two-phase flow (the title as the spec of `void_slip` names it; the year 1973 is as commonly cited); locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/void_slip.yaml`; shared relations for [zivi_void_fraction, chisholm_void_fraction,
/// smith_void_fraction, armand_void_fraction, lockhart_martinelli_void_fraction].
///
/// Formula: slip form with S = (rho_l / rho_g)^(1/3) (Zivi), S = sqrt(1 - x (1 - rho_l / rho_g))
/// (Chisholm), S = K + (1 - K) sqrt((rho_l / rho_g + K (1 - x) / x) / (1 + K (1 - x) / x)), K = 0.4
/// (Smith); alpha = 0.833 alpha_h (Armand); alpha = 1 / (1 + 0.28 Xtt^0.71) (Lockhart-Martinelli)
///
/// Domain: x finite in [0, 1] (else InvalidInput x); Phases rules; no correlation range is checked
/// (the published ranges were not read)
///
/// Spec citations (not read; no new source claim):
/// - source: "Zivi, S. M., the void fraction from the principle of minimum entropy production
/// (paper, 1964 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Chisholm, D., the slip ratio of two-phase flow (paper, 1973 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Smith, S. L., the void fractions in two-phase flow (paper, 1969 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Armand, A. A., the resistance during the movement of a two-phase system in horizontal
/// pipes (paper, 1946 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Butterworth, D., a comparison of some void-fraction relationships (paper, 1975 as
/// commonly cited; the form 1 / (1 + 0.28 Xtt^0.71))"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn chisholm_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let slip = value((T::ONE + x * (rho_liquid / rho_gas - T::ONE)).sqrt())?;
    slip_void_fraction(x, phases, slip)
}

/// Estimates the share of pipe area occupied by gas with the Smith model.
/// Use it when the slip estimate should include liquid entrainment.
///
/// The void fraction by Smith's slip ratio with [`SMITH_K`]:
/// `q = K (1 - x)`, `S = K + (1 - K) ((x r + q) / (x + q)).sqrt()`, `r = rho_liquid / rho_gas`.
///
/// # Usage
///
/// Use Smith for slip with liquid entrainment fixed by [`SMITH_K`]; use
/// [`slip_void_fraction`] for a known slip ratio. The stable form accepts `x = 0`.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities (e.g. kg/m^3) and dynamic viscosities
/// (e.g. Pa s), with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`.
/// Use one consistent set of units; the returned gas area fraction is dimensionless.
/// No published correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
/// [`Error::NoValue`] if the computed slip is nonfinite (e.g. the density ratio overflows).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, smith_void_fraction};
/// let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(smith_void_fraction(0.0, phases), Ok(0.0));
/// assert_eq!(smith_void_fraction(1.0, phases), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`chisholm_void_fraction`]: quality-dependent slip without Smith's entrainment term.
/// - [`zivi_void_fraction`]: density-only slip.
/// - [`slip_void_fraction`]: supply a known slip ratio.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// # References
/// - Kind: derived. Method: `docs/methods/void_slip.md#smith_void_fraction`.
/// - see-also: Smith (1969), Void fractions in two-phase flow (the title as the spec of `void_slip` names it); locator missing; not read by anyone here.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/void_slip.yaml`; shared relations for [zivi_void_fraction, chisholm_void_fraction,
/// smith_void_fraction, armand_void_fraction, lockhart_martinelli_void_fraction].
///
/// Formula: slip form with S = (rho_l / rho_g)^(1/3) (Zivi), S = sqrt(1 - x (1 - rho_l / rho_g))
/// (Chisholm), S = K + (1 - K) sqrt((rho_l / rho_g + K (1 - x) / x) / (1 + K (1 - x) / x)), K = 0.4
/// (Smith); alpha = 0.833 alpha_h (Armand); alpha = 1 / (1 + 0.28 Xtt^0.71) (Lockhart-Martinelli)
///
/// Domain: x finite in [0, 1] (else InvalidInput x); Phases rules; no correlation range is checked
/// (the published ranges were not read)
///
/// Spec citations (not read; no new source claim):
/// - source: "Zivi, S. M., the void fraction from the principle of minimum entropy production
/// (paper, 1964 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Chisholm, D., the slip ratio of two-phase flow (paper, 1973 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Smith, S. L., the void fractions in two-phase flow (paper, 1969 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Armand, A. A., the resistance during the movement of a two-phase system in horizontal
/// pipes (paper, 1946 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Butterworth, D., a comparison of some void-fraction relationships (paper, 1975 as
/// commonly cited; the form 1 / (1 + 0.28 Xtt^0.71))"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn smith_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let r = rho_liquid / rho_gas;
    let k = T::from_f64(SMITH_K);
    let q = k * (T::ONE - x);
    let slip = value(k + (T::ONE - k) * ((x * r + q) / (x + q)).sqrt())?;
    slip_void_fraction(x, phases, slip)
}

/// Estimates the share of pipe area occupied by gas with the Armand model.
/// Use it for a fixed scaling of the equal-speed estimate.
///
/// The void fraction by Armand's factor: `0.833` times the homogeneous void fraction.
///
/// # Usage
///
/// Use Armand for a fixed correction to [`homogeneous_void_fraction`]; use that
/// function for equal phase velocities. At `x = 1` Armand returns `0.833`, not 1.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities (e.g. kg/m^3) and dynamic viscosities
/// (e.g. Pa s), with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`.
/// Use one consistent set of units; the returned gas area fraction is dimensionless.
/// No published correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, armand_void_fraction};
/// let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(armand_void_fraction(0.0, phases), Ok(0.0));
/// assert_eq!(armand_void_fraction(1.0, phases), Ok(0.833));
/// ```
///
/// # See also
///
/// - [`homogeneous_void_fraction`]: the unscaled equal-velocity model.
/// - [`zivi_void_fraction`]: density-dependent slip instead of a fixed factor.
/// - [`smith_void_fraction`]: quality-dependent slip with liquid entrainment.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// # References
/// - Kind: published. Method: `docs/methods/void_slip.md#armand_void_fraction`.
/// - formula: Armand (1946), The resistance during the movement of a two-phase system in horizontal pipes (the title as the spec of `void_slip` names it); locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/void_slip.yaml`; shared relations for [zivi_void_fraction, chisholm_void_fraction,
/// smith_void_fraction, armand_void_fraction, lockhart_martinelli_void_fraction].
///
/// Formula: slip form with S = (rho_l / rho_g)^(1/3) (Zivi), S = sqrt(1 - x (1 - rho_l / rho_g))
/// (Chisholm), S = K + (1 - K) sqrt((rho_l / rho_g + K (1 - x) / x) / (1 + K (1 - x) / x)), K = 0.4
/// (Smith); alpha = 0.833 alpha_h (Armand); alpha = 1 / (1 + 0.28 Xtt^0.71) (Lockhart-Martinelli)
///
/// Domain: x finite in [0, 1] (else InvalidInput x); Phases rules; no correlation range is checked
/// (the published ranges were not read)
///
/// Spec citations (not read; no new source claim):
/// - source: "Zivi, S. M., the void fraction from the principle of minimum entropy production
/// (paper, 1964 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Chisholm, D., the slip ratio of two-phase flow (paper, 1973 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Smith, S. L., the void fractions in two-phase flow (paper, 1969 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Armand, A. A., the resistance during the movement of a two-phase system in horizontal
/// pipes (paper, 1946 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Butterworth, D., a comparison of some void-fraction relationships (paper, 1975 as
/// commonly cited; the form 1 / (1 + 0.28 Xtt^0.71))"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn armand_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let alpha = homogeneous_void_fraction(x, phases)?;
    Ok(T::from_f64(0.833) * alpha)
}

/// Estimates the share of pipe area occupied by gas from the Lockhart-Martinelli parameter.
/// Use it when both phase densities and viscosities are known.
///
/// The void fraction from the Lockhart-Martinelli parameter:
/// `alpha = 1 / (1 + 0.28 t.powf(0.71))`, with
/// `t = ((1 - x) / x).powf(0.9) (rho_gas / rho_liquid).sqrt() (mu_liquid / mu_gas).powf(0.1)`.
///
/// # Usage
///
/// Use this for void fraction from turbulent-turbulent `Xtt`; use
/// [`crate::lockhart_martinelli_xtt`] for the parameter itself, which fails at `x = 0`.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities (e.g. kg/m^3) and dynamic viscosities
/// (e.g. Pa s), with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`.
/// Use one consistent set of units; the returned gas area fraction is dimensionless.
/// No published correlation validity range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
/// Unlike [`crate::lockhart_martinelli_xtt`], this function does not return
/// [`Error::NoValue`] at `x = 0`: an infinite `t` gives a void fraction of 0.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, lockhart_martinelli_void_fraction};
/// let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(lockhart_martinelli_void_fraction(0.0, phases), Ok(0.0));
/// assert_eq!(lockhart_martinelli_void_fraction(1.0, phases), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`lockhart_martinelli_xtt`](crate::lockhart_martinelli_xtt): the parameter itself.
/// - [`zivi_void_fraction`]: density-only slip, without a viscosity dependence.
/// - [`homogeneous_void_fraction`]: assume equal phase velocities.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// # References
/// - Kind: published. Method: `docs/methods/void_slip.md#lockhart_martinelli_void_fraction`.
/// - formula: Butterworth (1975), A comparison of some void-fraction relationships for co-current gas-liquid flow (the title as the spec of `void_slip` names it); locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/void_slip.yaml`; shared relations for [zivi_void_fraction, chisholm_void_fraction,
/// smith_void_fraction, armand_void_fraction, lockhart_martinelli_void_fraction].
///
/// Formula: slip form with S = (rho_l / rho_g)^(1/3) (Zivi), S = sqrt(1 - x (1 - rho_l / rho_g))
/// (Chisholm), S = K + (1 - K) sqrt((rho_l / rho_g + K (1 - x) / x) / (1 + K (1 - x) / x)), K = 0.4
/// (Smith); alpha = 0.833 alpha_h (Armand); alpha = 1 / (1 + 0.28 Xtt^0.71) (Lockhart-Martinelli)
///
/// Domain: x finite in [0, 1] (else InvalidInput x); Phases rules; no correlation range is checked
/// (the published ranges were not read)
///
/// Spec citations (not read; no new source claim):
/// - source: "Zivi, S. M., the void fraction from the principle of minimum entropy production
/// (paper, 1964 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Chisholm, D., the slip ratio of two-phase flow (paper, 1973 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Smith, S. L., the void fractions in two-phase flow (paper, 1969 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Armand, A. A., the resistance during the movement of a two-phase system in horizontal
/// pipes (paper, 1946 as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Butterworth, D., a comparison of some void-fraction relationships (paper, 1975 as
/// commonly cited; the form 1 / (1 + 0.28 Xtt^0.71))"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn lockhart_martinelli_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let rho_liquid = phases.rho_liquid();
    let rho_gas = phases.rho_gas();
    let mu_liquid = phases.mu_liquid();
    let mu_gas = phases.mu_gas();
    let t = ((T::ONE - x) / x).powf(T::from_f64(0.9))
        * (rho_gas / rho_liquid).sqrt()
        * (mu_liquid / mu_gas).powf(T::from_f64(0.1));
    value(T::ONE / (T::ONE + T::from_f64(0.28) * (t).powf(T::from_f64(0.71))))
}

/// Estimates the share of pipe area occupied by gas with the Fauske slip model.
/// Use it when slip is to be estimated from the square root of the density ratio.
///
/// The void fraction by Fauske's slip ratio `S = (rho_liquid / rho_gas).sqrt()`.
///
/// # Usage
///
/// Use Fauske for a slip ratio set by the square root of the density ratio; use
/// [`zivi_void_fraction`] for the cube root.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities (e.g. kg/m^3) and dynamic viscosities
/// (e.g. Pa s), with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`.
/// The returned gas area fraction is dimensionless. No correlation range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
/// [`Error::NoValue`] if the computed slip is nonfinite (e.g. the density ratio overflows).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, void_slip::fauske_void_fraction};
/// let phases = Phases::new(4.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// // Density ratio 4 gives slip 2: alpha = 0.5 / (0.5 + 2 * 0.5 / 4) = 2 / 3.
/// assert_eq!(fauske_void_fraction(0.5, phases), Ok(0.5 * 4.0 / (0.5 * 4.0 + 2.0 * 0.5)));
/// ```
///
/// # See also
///
/// - [`zivi_void_fraction`]: cube-root slip.
/// - [`slip_void_fraction`]: supply a known slip ratio.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// # References
/// - Kind: derived. Method: `docs/methods/void_slip.md#fauske_void_fraction`.
/// - see-also: Fauske (n.d.), Fauske, slip ratio sqrt(`rho_l` / `rho_g`) (the year and title are not recorded in this repository); locator missing; not read by anyone here.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/void_slip_2.yaml`; shared relations for [fauske_void_fraction,
/// huq_loth_void_fraction, baroczy_void_fraction].
///
/// Formula: slip form with S = sqrt(rho_l / rho_g) (Fauske); alpha = 1 - 2 (1 - x)^2 / (1 - 2 x +
/// sqrt(1 + 4 x (1 - x) (rho_l / rho_g - 1))) (Huq-Loth); alpha = 1 / (1 + ((1 - x) / x)^0.74
/// (rho_g / rho_l)^0.65 (mu_l / mu_g)^0.13) (Baroczy)
///
/// Domain: x finite in [0, 1] (else InvalidInput x); Phases rules; no correlation range is checked
///
/// Spec citations (not read; no new source claim):
/// - source: "Fauske, H., critical two-phase, steam-water flows (paper, as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Huq, R., Loth, J. L., analytical two-phase flow void prediction method (paper, as
/// commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Baroczy, C. J., a systematic correlation for two-phase pressure drop (paper, as
/// commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn fauske_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let slip = value((phases.rho_liquid() / phases.rho_gas()).sqrt())?;
    slip_void_fraction(x, phases, slip)
}

/// Estimates the share of pipe area occupied by gas with the Huq-Loth model.
/// Use it for an estimate based on mass quality and phase densities.
///
/// The void fraction of Huq and Loth:
/// `alpha = 1 - 2 (1 - x)^2 / (1 - 2 x + (1 + 4 x (1 - x) (r - 1)).sqrt())`, `r = rho_liquid / rho_gas`.
///
/// # Usage
///
/// Use this for a void fraction from quality and the density ratio only.
/// The quoted form is `0 / 0` at `x = 1` and loses all digits for a small `x`, so the code
/// evaluates the equal form with `s = (1 + 4 x (1 - x) (r - 1)).sqrt()`:
/// `alpha = (2 r - 1 + s) x (4 (1 - x) (r - 1) / (s + 1) + 2) / (2 r (s + 1))`. It is 0 at `x = 0` and 1 at `x = 1`.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities and viscosities (the viscosities are not used),
/// with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`. No correlation range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
/// [`Error::NoValue`] (from `value`) if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, void_slip::huq_loth_void_fraction};
/// let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(huq_loth_void_fraction(0.0, phases), Ok(0.0));
/// assert_eq!(huq_loth_void_fraction(1.0, phases), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`fauske_void_fraction`]: slip form from the density ratio.
/// - [`baroczy_void_fraction`]: a form that uses the viscosities.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// # References
/// - Kind: published. Method: `docs/methods/void_slip.md#huq_loth_void_fraction`.
/// - formula: Huq (n.d.), Huq and Loth, void fraction (the year and title are not recorded in this repository); locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/void_slip_2.yaml`; shared relations for [fauske_void_fraction,
/// huq_loth_void_fraction, baroczy_void_fraction].
///
/// Formula: slip form with S = sqrt(rho_l / rho_g) (Fauske); alpha = 1 - 2 (1 - x)^2 / (1 - 2 x +
/// sqrt(1 + 4 x (1 - x) (rho_l / rho_g - 1))) (Huq-Loth); alpha = 1 / (1 + ((1 - x) / x)^0.74
/// (rho_g / rho_l)^0.65 (mu_l / mu_g)^0.13) (Baroczy)
///
/// Domain: x finite in [0, 1] (else InvalidInput x); Phases rules; no correlation range is checked
///
/// Spec citations (not read; no new source claim):
/// - source: "Fauske, H., critical two-phase, steam-water flows (paper, as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Huq, R., Loth, J. L., analytical two-phase flow void prediction method (paper, as
/// commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Baroczy, C. J., a systematic correlation for two-phase pressure drop (paper, as
/// commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn huq_loth_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let r = phases.rho_liquid() / phases.rho_gas();
    let two = T::from_f64(2.0);
    let s = (T::ONE + T::from_f64(4.0) * x * (T::ONE - x) * (r - T::ONE)).sqrt();
    let lift = T::from_f64(4.0) * (T::ONE - x) * (r - T::ONE) / (s + T::ONE) + two;
    let alpha = (two * r - T::ONE + s) * x * lift / (two * r * (s + T::ONE));
    value(alpha)
}

/// Estimates the share of pipe area occupied by gas with the Baroczy model.
/// Use it when both density and viscosity ratios should affect the estimate.
///
/// The void fraction of Baroczy:
/// `alpha = 1 / (1 + ((1 - x) / x)^0.74 (rho_gas / rho_liquid)^0.65 (mu_liquid / mu_gas)^0.13)`.
///
/// # Usage
///
/// Use this for a void fraction from quality, densities and viscosities.
/// At `x = 0` the base is infinite and the void fraction is 0; at `x = 1` it is 1.
/// `x` is the dimensionless gas mass fraction, finite and in `[0, 1]`, not a percentage.
/// `phases` holds finite positive densities and dynamic viscosities, with
/// `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`. No correlation range is checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"x"` if `x` is nonfinite or outside `[0, 1]`.
/// [`Error::NoValue`] (from `value`) if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, void_slip::baroczy_void_fraction};
/// let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// assert_eq!(baroczy_void_fraction(0.0, phases), Ok(0.0));
/// assert_eq!(baroczy_void_fraction(1.0, phases), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`lockhart_martinelli_void_fraction`]: the same layout with other exponents.
/// - [`huq_loth_void_fraction`]: density ratio only.
/// - Reading: [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow), background on the method.
/// # References
/// - Kind: published. Method: `docs/methods/void_slip.md#baroczy_void_fraction`.
/// - formula: Baroczy (n.d.), Baroczy, void fraction (the year and title are not recorded in this repository); locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/void_slip_2.yaml`; shared relations for [fauske_void_fraction,
/// huq_loth_void_fraction, baroczy_void_fraction].
///
/// Formula: slip form with S = sqrt(rho_l / rho_g) (Fauske); alpha = 1 - 2 (1 - x)^2 / (1 - 2 x +
/// sqrt(1 + 4 x (1 - x) (rho_l / rho_g - 1))) (Huq-Loth); alpha = 1 / (1 + ((1 - x) / x)^0.74
/// (rho_g / rho_l)^0.65 (mu_l / mu_g)^0.13) (Baroczy)
///
/// Domain: x finite in [0, 1] (else InvalidInput x); Phases rules; no correlation range is checked
///
/// Spec citations (not read; no new source claim):
/// - source: "Fauske, H., critical two-phase, steam-water flows (paper, as commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Huq, R., Loth, J. L., analytical two-phase flow void prediction method (paper, as
/// commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "Baroczy, C. J., a systematic correlation for two-phase pressure drop (paper, as
/// commonly cited)"
/// locator: "missing"
/// read: none
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn baroczy_void_fraction<T: Float>(x: T, phases: Phases<T>) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    let t = ((T::ONE - x) / x).powf(T::from_f64(0.74))
        * (phases.rho_gas() / phases.rho_liquid()).powf(T::from_f64(0.65))
        * (phases.mu_liquid() / phases.mu_gas()).powf(T::from_f64(0.13));
    value(T::ONE / (T::ONE + t))
}

// ---- uncertain forms (module `crate::uncertain`) ----

use crate::uncertain::{
    Measured, MeasuredPhases, Meta, Propagated, Uncertain, UncertainError, flat, meta_of, no_slope,
    run_p, run_u,
};

/// Partial derivatives of the void fraction of a slip ratio `s` with the slopes `ds` of `s` for
/// `x`, `rho_liquid` and `rho_gas`. Order: `x`, `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
fn slip_chain(a: &[f64; 5], s: f64, ds: [f64; 3]) -> [f64; 5] {
    let [x, rl, rg, _, _] = *a;
    let w = 1.0 - x;
    let top = rl * x;
    let d = top + s * w * rg;
    let d2 = d * d;
    let k = -top * w * rg / d2;
    [
        rl * rg * s / d2 + k * ds[0],
        x * s * w * rg / d2 + k * ds[1],
        -top * s * w / d2 + k * ds[2],
        0.0,
        0.0,
    ]
}

fn zivi_void_fraction_partials(a: &[f64; 5]) -> [f64; 5] {
    let s = libm::cbrt(a[1] / a[2]);
    slip_chain(a, s, [0.0, s / (3.0 * a[1]), -s / (3.0 * a[2])])
}

fn chisholm_void_fraction_partials(a: &[f64; 5]) -> [f64; 5] {
    let [x, rl, rg, _, _] = *a;
    let s = libm::sqrt(1.0 + x * (rl / rg - 1.0));
    slip_chain(
        a,
        s,
        [
            (rl / rg - 1.0) / (2.0 * s),
            x / (2.0 * s * rg),
            -x * rl / (2.0 * s * rg * rg),
        ],
    )
}

fn smith_void_fraction_partials(a: &[f64; 5]) -> [f64; 5] {
    let [x, rl, rg, _, _] = *a;
    let k = SMITH_K;
    let r = rl / rg;
    let q = k * (1.0 - x);
    let num = x * r + q;
    let den = x + q;
    let root = libm::sqrt(num / den);
    let s = k + (1.0 - k) * root;
    let half = (1.0 - k) / (2.0 * root);
    slip_chain(
        a,
        s,
        [
            half * ((r - k) * den - num * (1.0 - k)) / (den * den),
            half * x / (rg * den),
            -half * x * rl / (rg * rg * den),
        ],
    )
}

fn armand_void_fraction_partials(a: &[f64; 5]) -> [f64; 5] {
    slip_chain(a, 1.0, [0.0; 3]).map(|g| 0.833 * g)
}

fn fauske_void_fraction_partials(a: &[f64; 5]) -> [f64; 5] {
    let s = libm::sqrt(a[1] / a[2]);
    slip_chain(a, s, [0.0, s / (2.0 * a[1]), -s / (2.0 * a[2])])
}

/// Slopes of `1 / (1 + c t^e)` with `t` a product of powers: `dln` holds the slopes of `ln t`
/// for the five inputs, `x_edge` is true where `ln t` has an infinite slope in `x` (`x` is 0 or 1).
fn power_form_partials(x: f64, u: f64, e: f64, dln: [f64; 5]) -> [f64; 5] {
    if x <= 0.0 || x >= 1.0 || !u.is_finite() {
        // The slope in `x` is infinite at both ends; the other slopes are 0 (u is 0 or infinite).
        return [f64::INFINITY, 0.0, 0.0, 0.0, 0.0];
    }
    let alpha = 1.0 / (1.0 + u);
    let c = -alpha * alpha * e * u;
    dln.map(|d| c * d)
}

fn lockhart_martinelli_void_fraction_partials(a: &[f64; 5]) -> [f64; 5] {
    let [x, rl, rg, ml, mg] = *a;
    let w = 1.0 - x;
    let t = libm::pow(w / x, 0.9) * libm::sqrt(rg / rl) * libm::pow(ml / mg, 0.1);
    let u = 0.28 * libm::pow(t, 0.71);
    power_form_partials(
        x,
        u,
        0.71,
        [-0.9 / (x * w), -0.5 / rl, 0.5 / rg, 0.1 / ml, -0.1 / mg],
    )
}

fn huq_loth_void_fraction_partials(a: &[f64; 5]) -> [f64; 5] {
    let [x, rl, rg, _, _] = *a;
    let w = 1.0 - x;
    let r = rl / rg;
    let s = libm::sqrt(1.0 + 4.0 * x * w * (r - 1.0));
    let s_x = 2.0 * (1.0 - 2.0 * x) * (r - 1.0) / s;
    let s_r = 2.0 * x * w / s;
    let p = s + 1.0;
    let lift = 4.0 * w * (r - 1.0) / p + 2.0;
    let lift_x = (-4.0 * (r - 1.0) * p - 4.0 * w * (r - 1.0) * s_x) / (p * p);
    let lift_r = (4.0 * w * p - 4.0 * w * (r - 1.0) * s_r) / (p * p);
    let big = 2.0 * r - 1.0 + s;
    let num = big * x * lift;
    let den = 2.0 * r * p;
    let alpha = num / den;
    let num_x = s_x * x * lift + big * lift + big * x * lift_x;
    let num_r = (2.0 + s_r) * x * lift + big * x * lift_r;
    let den_x = 2.0 * r * s_x;
    let den_r = 2.0 * p + 2.0 * r * s_r;
    let g_x = (num_x - alpha * den_x) / den;
    let g_r = (num_r - alpha * den_r) / den;
    [g_x, g_r / rg, -g_r * rl / (rg * rg), 0.0, 0.0]
}

fn baroczy_void_fraction_partials(a: &[f64; 5]) -> [f64; 5] {
    let [x, rl, rg, ml, mg] = *a;
    let w = 1.0 - x;
    let t = libm::pow(w / x, 0.74) * libm::pow(rg / rl, 0.65) * libm::pow(ml / mg, 0.13);
    power_form_partials(
        x,
        t,
        1.0,
        [
            -0.74 / (x * w),
            -0.65 / rl,
            0.65 / rg,
            0.13 / ml,
            -0.13 / mg,
        ],
    )
}

fn zivi_void_fraction_meta(a: &[f64; 5]) -> Meta<5> {
    meta_of(
        ["x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        no_slope!("x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"),
        a,
        &[1],
        &[0],
        &[],
    )
}

/// `zivi_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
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
/// use ricemath_fluid_twophase::void_slip::zivi_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = zivi_void_fraction_u(m(0.3), ph).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`zivi_void_fraction`]: the plain call.
/// # References
/// - Same method as `zivi_void_fraction`; see its References.
pub fn zivi_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 5] = flat(&[&[x], &phases.parts()]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &zivi_void_fraction_meta(&a),
        zivi_void_fraction::<T>(x.value(), phases.phases()),
        zivi_void_fraction_partials,
    )
}

/// `zivi_void_fraction` with arrays of values and standard deviations and an optional correlation matrix. It gives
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
/// use ricemath_fluid_twophase::void_slip::zivi_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let p = zivi_void_fraction_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`zivi_void_fraction`]: the plain call.
/// # References
/// - Same method as `zivi_void_fraction`; see its References.
pub fn zivi_void_fraction_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| zivi_void_fraction::<f64>(values[0], ph));
    run_p(
        values,
        std_devs,
        correlation,
        &zivi_void_fraction_meta(values),
        plain,
        zivi_void_fraction_partials,
    )
}

fn chisholm_void_fraction_meta(a: &[f64; 5]) -> Meta<5> {
    meta_of(
        ["x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        no_slope!("x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"),
        a,
        &[1],
        &[0],
        &[],
    )
}

/// `chisholm_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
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
/// use ricemath_fluid_twophase::void_slip::chisholm_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = chisholm_void_fraction_u(m(0.3), ph).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chisholm_void_fraction`]: the plain call.
/// # References
/// - Same method as `chisholm_void_fraction`; see its References.
pub fn chisholm_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 5] = flat(&[&[x], &phases.parts()]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &chisholm_void_fraction_meta(&a),
        chisholm_void_fraction::<T>(x.value(), phases.phases()),
        chisholm_void_fraction_partials,
    )
}

/// `chisholm_void_fraction` with arrays of values and standard deviations and an optional correlation matrix. It gives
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
/// use ricemath_fluid_twophase::void_slip::chisholm_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let p = chisholm_void_fraction_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chisholm_void_fraction`]: the plain call.
/// # References
/// - Same method as `chisholm_void_fraction`; see its References.
pub fn chisholm_void_fraction_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| chisholm_void_fraction::<f64>(values[0], ph));
    run_p(
        values,
        std_devs,
        correlation,
        &chisholm_void_fraction_meta(values),
        plain,
        chisholm_void_fraction_partials,
    )
}

fn smith_void_fraction_meta(a: &[f64; 5]) -> Meta<5> {
    meta_of(
        ["x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        no_slope!("x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"),
        a,
        &[1],
        &[0],
        &[],
    )
}

/// `smith_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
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
/// use ricemath_fluid_twophase::void_slip::smith_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = smith_void_fraction_u(m(0.3), ph).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`smith_void_fraction`]: the plain call.
/// # References
/// - Same method as `smith_void_fraction`; see its References.
pub fn smith_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 5] = flat(&[&[x], &phases.parts()]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &smith_void_fraction_meta(&a),
        smith_void_fraction::<T>(x.value(), phases.phases()),
        smith_void_fraction_partials,
    )
}

/// `smith_void_fraction` with arrays of values and standard deviations and an optional correlation matrix. It gives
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
/// use ricemath_fluid_twophase::void_slip::smith_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let p = smith_void_fraction_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`smith_void_fraction`]: the plain call.
/// # References
/// - Same method as `smith_void_fraction`; see its References.
pub fn smith_void_fraction_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| smith_void_fraction::<f64>(values[0], ph));
    run_p(
        values,
        std_devs,
        correlation,
        &smith_void_fraction_meta(values),
        plain,
        smith_void_fraction_partials,
    )
}

fn armand_void_fraction_meta(a: &[f64; 5]) -> Meta<5> {
    meta_of(
        ["x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        no_slope!("x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"),
        a,
        &[1],
        &[0],
        &[],
    )
}

/// `armand_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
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
/// use ricemath_fluid_twophase::void_slip::armand_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = armand_void_fraction_u(m(0.3), ph).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`armand_void_fraction`]: the plain call.
/// # References
/// - Same method as `armand_void_fraction`; see its References.
pub fn armand_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 5] = flat(&[&[x], &phases.parts()]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &armand_void_fraction_meta(&a),
        armand_void_fraction::<T>(x.value(), phases.phases()),
        armand_void_fraction_partials,
    )
}

/// `armand_void_fraction` with arrays of values and standard deviations and an optional correlation matrix. It gives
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
/// use ricemath_fluid_twophase::void_slip::armand_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let p = armand_void_fraction_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`armand_void_fraction`]: the plain call.
/// # References
/// - Same method as `armand_void_fraction`; see its References.
pub fn armand_void_fraction_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| armand_void_fraction::<f64>(values[0], ph));
    run_p(
        values,
        std_devs,
        correlation,
        &armand_void_fraction_meta(values),
        plain,
        armand_void_fraction_partials,
    )
}

fn lockhart_martinelli_void_fraction_meta(a: &[f64; 5]) -> Meta<5> {
    meta_of(
        ["x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        no_slope!("x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"),
        a,
        &[1],
        &[0],
        &[],
    )
}

/// `lockhart_martinelli_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the
/// plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to the void fraction. The plain call is unchanged.
/// A nominal value within 2 standard deviations of a limit of its range (`x` from 0 to 1, the densities
/// and the viscosities ordered as `Phases::new` wants) gives the `near_limit` warning. The slope in `x` is infinite at `x = 0` and `x = 1`, the edges of the range: an input `x` with a standard deviation there gives an unavailable output.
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
/// use ricemath_fluid_twophase::void_slip::lockhart_martinelli_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = lockhart_martinelli_void_fraction_u(m(0.3), ph).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`lockhart_martinelli_void_fraction`]: the plain call.
/// # References
/// - Same method as `lockhart_martinelli_void_fraction`; see its References.
pub fn lockhart_martinelli_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 5] = flat(&[&[x], &phases.parts()]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &lockhart_martinelli_void_fraction_meta(&a),
        lockhart_martinelli_void_fraction::<T>(x.value(), phases.phases()),
        lockhart_martinelli_void_fraction_partials,
    )
}

/// `lockhart_martinelli_void_fraction` with arrays of values and standard deviations and an optional correlation matrix. It gives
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
/// use ricemath_fluid_twophase::void_slip::lockhart_martinelli_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let p = lockhart_martinelli_void_fraction_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`lockhart_martinelli_void_fraction`]: the plain call.
/// # References
/// - Same method as `lockhart_martinelli_void_fraction`; see its References.
pub fn lockhart_martinelli_void_fraction_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| lockhart_martinelli_void_fraction::<f64>(values[0], ph));
    run_p(
        values,
        std_devs,
        correlation,
        &lockhart_martinelli_void_fraction_meta(values),
        plain,
        lockhart_martinelli_void_fraction_partials,
    )
}

fn fauske_void_fraction_meta(a: &[f64; 5]) -> Meta<5> {
    meta_of(
        ["x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        no_slope!("x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"),
        a,
        &[1],
        &[0],
        &[],
    )
}

/// `fauske_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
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
/// use ricemath_fluid_twophase::void_slip::fauske_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = fauske_void_fraction_u(m(0.3), ph).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`fauske_void_fraction`]: the plain call.
/// # References
/// - Same method as `fauske_void_fraction`; see its References.
pub fn fauske_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 5] = flat(&[&[x], &phases.parts()]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &fauske_void_fraction_meta(&a),
        fauske_void_fraction::<T>(x.value(), phases.phases()),
        fauske_void_fraction_partials,
    )
}

/// `fauske_void_fraction` with arrays of values and standard deviations and an optional correlation matrix. It gives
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
/// use ricemath_fluid_twophase::void_slip::fauske_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let p = fauske_void_fraction_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`fauske_void_fraction`]: the plain call.
/// # References
/// - Same method as `fauske_void_fraction`; see its References.
pub fn fauske_void_fraction_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| fauske_void_fraction::<f64>(values[0], ph));
    run_p(
        values,
        std_devs,
        correlation,
        &fauske_void_fraction_meta(values),
        plain,
        fauske_void_fraction_partials,
    )
}

fn huq_loth_void_fraction_meta(a: &[f64; 5]) -> Meta<5> {
    meta_of(
        ["x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        no_slope!("x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"),
        a,
        &[1],
        &[0],
        &[],
    )
}

/// `huq_loth_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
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
/// use ricemath_fluid_twophase::void_slip::huq_loth_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = huq_loth_void_fraction_u(m(0.3), ph).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`huq_loth_void_fraction`]: the plain call.
/// # References
/// - Same method as `huq_loth_void_fraction`; see its References.
pub fn huq_loth_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 5] = flat(&[&[x], &phases.parts()]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &huq_loth_void_fraction_meta(&a),
        huq_loth_void_fraction::<T>(x.value(), phases.phases()),
        huq_loth_void_fraction_partials,
    )
}

/// `huq_loth_void_fraction` with arrays of values and standard deviations and an optional correlation matrix. It gives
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
/// use ricemath_fluid_twophase::void_slip::huq_loth_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let p = huq_loth_void_fraction_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`huq_loth_void_fraction`]: the plain call.
/// # References
/// - Same method as `huq_loth_void_fraction`; see its References.
pub fn huq_loth_void_fraction_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| huq_loth_void_fraction::<f64>(values[0], ph));
    run_p(
        values,
        std_devs,
        correlation,
        &huq_loth_void_fraction_meta(values),
        plain,
        huq_loth_void_fraction_partials,
    )
}

fn baroczy_void_fraction_meta(a: &[f64; 5]) -> Meta<5> {
    meta_of(
        ["x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        no_slope!("x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"),
        a,
        &[1],
        &[0],
        &[],
    )
}

/// `baroczy_void_fraction` with an uncertainty: one [`Measured`] for each real input, in the order of the plain
/// function (the phases as [`MeasuredPhases`], made with `Phases::new_u`). The value has the bits of the
/// plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to the void fraction. The plain call is unchanged.
/// A nominal value within 2 standard deviations of a limit of its range (`x` from 0 to 1, the densities
/// and the viscosities ordered as `Phases::new` wants) gives the `near_limit` warning. The slope in `x` is infinite at `x = 0` and `x = 1`, the edges of the range: an input `x` with a standard deviation there gives an unavailable output.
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
/// use ricemath_fluid_twophase::void_slip::baroczy_void_fraction_u;
/// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
/// let ph = Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
/// let r = baroczy_void_fraction_u(m(0.3), ph).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`baroczy_void_fraction`]: the plain call.
/// # References
/// - Same method as `baroczy_void_fraction`; see its References.
pub fn baroczy_void_fraction_u<T: Float>(
    x: Measured<T>,
    phases: MeasuredPhases<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m: [Measured<T>; 5] = flat(&[&[x], &phases.parts()]);
    let a = m.map(|v| v.value().to_f64());
    run_u(
        m,
        &baroczy_void_fraction_meta(&a),
        baroczy_void_fraction::<T>(x.value(), phases.phases()),
        baroczy_void_fraction_partials,
    )
}

/// `baroczy_void_fraction` with arrays of values and standard deviations and an optional correlation matrix. It gives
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
/// use ricemath_fluid_twophase::void_slip::baroczy_void_fraction_propagate;
/// let v = [0.3, 1000.0, 1.0, 1e-3, 1.8e-5];
/// let p = baroczy_void_fraction_propagate(&v, &v.map(|x| x * 0.01), None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`baroczy_void_fraction`]: the plain call.
/// # References
/// - Same method as `baroczy_void_fraction`; see its References.
pub fn baroczy_void_fraction_propagate(
    values: &[f64; 5],
    std_devs: &[f64; 5],
    correlation: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError> {
    let plain = Phases::new(values[1], values[2], values[3], values[4])
        .and_then(|ph| baroczy_void_fraction::<f64>(values[0], ph));
    run_p(
        values,
        std_devs,
        correlation,
        &baroczy_void_fraction_meta(values),
        plain,
        baroczy_void_fraction_partials,
    )
}

#[rustfmt::skip]
#[path = "generated/void_slip.rs"]
mod forms;
pub use forms::*;
