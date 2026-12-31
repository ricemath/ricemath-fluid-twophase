//! The Lockhart-Martinelli method with Chisholm's constant `C`: the Martinelli parameter from
//! the two single-phase gradients, the two-phase multipliers of the liquid and of the gas, and
//! the two-phase frictional gradient.
//!
//! Row `LOCKHART-MARTINELLI-CHISHOLM`. Spec: `spec/chisholm.yaml`.
//! Tests: `tests/chisholm.rs`.
//!
//! Public items (the spec file holds the formula, the input
//! rules, the citations and the routes; `Phases` is `crate::phases::Phases`):
//!
//! ```text
//! pub const CHISHOLM_C_TT: f64 = 20.0;
//! pub const CHISHOLM_C_VT: f64 = 12.0;
//! pub const CHISHOLM_C_TV: f64 = 10.0;
//! pub const CHISHOLM_C_VV: f64 = 5.0;
//! pub fn martinelli_parameter<T: Float>(dp_liquid: T, dp_gas: T) -> Result<T, Error>
//! pub fn chisholm_liquid_multiplier<T: Float>(martinelli: T, c: T) -> Result<T, Error>
//! pub fn chisholm_gas_multiplier<T: Float>(martinelli: T, c: T) -> Result<T, Error>
//! pub fn lockhart_martinelli_gradient<T: Float>(dp_liquid: T, dp_gas: T, c: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! `dp_liquid` and `dp_gas` are the frictional pressure gradients of the liquid and of the gas
//! flowing alone in the pipe (each at its own mass flux, `G (1 - x)` and `G x`). The suffixes
//! of the constants are liquid then gas: `t` turbulent, `v` viscous (laminar); `C_TT = 20`
//! (both turbulent), `C_VT = 12`, `C_TV = 10`, `C_VV = 5`.
//!
//! Inputs, in the order of the arguments (`crate::error`): `martinelli_parameter`:
//! `check_non_negative("dp_liquid", ..)`, `check_positive("dp_gas", ..)`;
//! `chisholm_liquid_multiplier`: `check_positive("martinelli", ..)`,
//! `check_non_negative("c", ..)`; `chisholm_gas_multiplier`: `check_non_negative` of
//! `"martinelli"` and `"c"`; `lockhart_martinelli_gradient`: `check_non_negative` of
//! `"dp_liquid"`, `"dp_gas"`, `"c"`. Each result except the Martinelli parameter goes through
//! `crate::error::value` (`NoValue` above the largest value of the type).
//!
//! Method (design point C7 of `PLAN.md`):
//!
//! ```text
//! X        = dp_liquid.sqrt() / dp_gas.sqrt()
//! phi_l^2  = 1 + C / X + 1 / X^2:  r = 1 / X;  1 + r * (c + r)
//! phi_g^2  = 1 + C X + X^2:        1 + X * (c + X)
//! gradient = dp_liquid phi_l^2 = dp_liquid + c * dp_liquid.sqrt() * dp_gas.sqrt() + dp_gas
//! ```
//!
//! The gradient form needs no `X` (it is also valid at `dp_liquid = 0` or `dp_gas = 0`) and
//! has no overflow or underflow of the product `dp_liquid * dp_gas` in `f32`;
//! `tests/replay_guard.rs` proves that the fixture rows reject `c * (dp_liquid *
//! dp_gas).sqrt()`.

use crate::error::{Error, check_fraction, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::uncertain::{
    Measured, Meta, Propagated, Uncertain, UncertainError, eval, measure_all, no_slope,
};
#[path = "chisholm_b_u.rs"]
mod b_uncertain;
pub use b_uncertain::{
    chisholm_b_coefficient_propagate, chisholm_b_coefficient_u, chisholm_b_gradient_propagate,
    chisholm_b_gradient_u, chisholm_b_multiplier_propagate, chisholm_b_multiplier_u,
};

/// Chisholm's `C = 20` for turbulent liquid and turbulent gas flow.
pub const CHISHOLM_C_TT: f64 = 20.0;

/// Chisholm's `C = 12` for viscous liquid and turbulent gas flow.
pub const CHISHOLM_C_VT: f64 = 12.0;

/// Chisholm's `C = 10` for turbulent liquid and viscous gas flow.
pub const CHISHOLM_C_TV: f64 = 10.0;

/// Chisholm's `C = 5` for viscous liquid and viscous gas flow.
pub const CHISHOLM_C_VV: f64 = 5.0;

/// Computes a comparison parameter from the separate liquid and gas pressure gradients.
/// Use it to supply the Chisholm multipliers.
///
/// The Martinelli parameter `X = sqrt(dp_liquid) / sqrt(dp_gas)`.
///
/// Both gradients must be finite; `dp_liquid >= 0` and `dp_gas > 0`.
/// Taking the square roots separately avoids overflow of their ratio.
///
/// # Usage
///
/// Use it when you have the frictional gradients of each phase flowing alone (at mass
/// fluxes `G (1 - x)` and `G x`). From `x` and properties, use `lockhart_martinelli_xtt`.
/// Inputs: `dp_liquid >= 0` and `dp_gas > 0`, finite, in one unit (for example Pa/m).
/// The result is not checked for overflow: an extreme ratio in `f32` can give infinity.
/// Common mistakes: liquid-only or gas-only gradients (whole flow as one phase), or
/// swapped arguments.
///
/// No range is checked: the function gives a value outside the range of the source data.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"dp_liquid"` when `dp_liquid` is not finite or is negative;
/// [`Error::InvalidInput`] `"dp_gas"` when `dp_gas` is not finite or is not greater than 0.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::martinelli_parameter;
/// assert_eq!(martinelli_parameter(100.0_f64, 400.0), Ok(0.5));
/// ```
///
/// # See also
///
/// - [`lockhart_martinelli_xtt`](crate::lockhart_martinelli_xtt): from the quality, turbulent-turbulent.
/// - [`chisholm_liquid_multiplier`]: liquid multiplier from this parameter.
/// - [`chisholm_gas_multiplier`]: gas multiplier from this parameter.
/// - Reading: [Lockhart–Martinelli parameter](https://en.wikipedia.org/wiki/Lockhart%E2%80%93Martinelli_parameter), background on the method.
/// # References
/// - Kind: definition. Method: `docs/methods/chisholm.md#martinelli_parameter`.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/chisholm.yaml`; shared relations for [martinelli_parameter,
/// chisholm_liquid_multiplier, chisholm_gas_multiplier, lockhart_martinelli_gradient].
///
/// Formula: X = sqrt(dp_l / dp_g); phi_l^2 = 1 + C / X + 1 / X^2; phi_g^2 = 1 + C X + X^2; dp =
/// phi_l^2 dp_l = dp_l + C sqrt(dp_l dp_g) + dp_g; C = 20, 12, 10, 5 (tt, vt, tv, vv)
///
/// Domain: dp_liquid finite >= 0, dp_gas finite > 0 (martinelli_parameter) or >= 0 (gradient);
/// martinelli finite > 0 (liquid) or >= 0 (gas); c finite >= 0; NoValue above the largest value of
/// the type
///
/// Spec citations (not read; no new source claim):
/// - source: "Lockhart, R. W. and Martinelli, R. C., the proposed correlation of data for
/// isothermal two-phase two-component flow in pipes (paper, 1949 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: lockhart1949
/// - source: "Chisholm, D., a theoretical basis for the Lockhart-Martinelli correlation for two-
/// phase flow (paper, 1967 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: chisholm1967
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn martinelli_parameter<T: Float>(dp_liquid: T, dp_gas: T) -> Result<T, Error> {
    check_non_negative("dp_liquid", dp_liquid)?;
    check_positive("dp_gas", dp_gas)?;
    Ok(dp_liquid.sqrt() / dp_gas.sqrt())
}

/// Computes a factor for two-phase frictional pressure loss.
/// Use it to scale the gradient for the liquid flowing alone at its own flow rate.
///
/// The liquid two-phase multiplier `phi_l^2 = 1 + C / X + 1 / X^2`.
///
/// `martinelli` (`X`) must be finite and positive; `c` must be finite and
/// nonnegative. Computed as `r = 1 / X; 1 + r * (c + r)`.
///
/// # Usage
///
/// Use it to scale the liquid-alone gradient: `dp = phi_l^2 * dp_liquid`. For the
/// gas-alone gradient use `chisholm_gas_multiplier`.
/// Inputs: `martinelli > 0` and `c >= 0`, finite, no unit; `c` is usually `CHISHOLM_C_TT`,
/// `_VT`, `_TV` or `_VV` (liquid regime first, then gas).
/// In `f32`, a very small `martinelli` (for example `1e-30`) gives `NoValue`; use `f64`.
/// Common mistakes: `martinelli = 0`, or to multiply the liquid-only gradient.
///
/// Units: `martinelli`, `c` and the result are dimensionless.
/// No range is checked: the function gives a value outside the range of the source data.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"martinelli"` when it is not finite or is not greater than 0;
/// [`Error::InvalidInput`] `"c"` when it is not finite or is negative;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::chisholm_liquid_multiplier;
/// assert_eq!(chisholm_liquid_multiplier(1.0_f64, 20.0), Ok(22.0));
/// ```
///
/// # See also
///
/// - [`chisholm_gas_multiplier`]: multiplies the gas-alone gradient.
/// - [`lockhart_martinelli_gradient`]: the gradient in one call.
/// - [`martinelli_parameter`]: gives the `martinelli` input.
/// - [`friedel_multiplier`](crate::friedel_multiplier): multiplies the liquid-only gradient.
/// - Reading: [Pressure drop](https://en.wikipedia.org/wiki/Pressure_drop), background on the method.
/// # References
/// - Kind: definition. Method: `docs/methods/chisholm.md#chisholm_liquid_multiplier`.
/// - see-also: Chisholm (1967), A theoretical basis for the Lockhart-Martinelli correlation for two-phase flow; locator missing; not read by anyone here.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/chisholm.yaml`; shared relations for [martinelli_parameter,
/// chisholm_liquid_multiplier, chisholm_gas_multiplier, lockhart_martinelli_gradient].
///
/// Formula: X = sqrt(dp_l / dp_g); phi_l^2 = 1 + C / X + 1 / X^2; phi_g^2 = 1 + C X + X^2; dp =
/// phi_l^2 dp_l = dp_l + C sqrt(dp_l dp_g) + dp_g; C = 20, 12, 10, 5 (tt, vt, tv, vv)
///
/// Domain: dp_liquid finite >= 0, dp_gas finite > 0 (martinelli_parameter) or >= 0 (gradient);
/// martinelli finite > 0 (liquid) or >= 0 (gas); c finite >= 0; NoValue above the largest value of
/// the type
///
/// Spec citations (not read; no new source claim):
/// - source: "Lockhart, R. W. and Martinelli, R. C., the proposed correlation of data for
/// isothermal two-phase two-component flow in pipes (paper, 1949 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: lockhart1949
/// - source: "Chisholm, D., a theoretical basis for the Lockhart-Martinelli correlation for two-
/// phase flow (paper, 1967 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: chisholm1967
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn chisholm_liquid_multiplier<T: Float>(martinelli: T, c: T) -> Result<T, Error> {
    check_positive("martinelli", martinelli)?;
    check_non_negative("c", c)?;
    let r = T::ONE / martinelli;
    value(T::ONE + r * (c + r))
}

/// Computes a factor for two-phase frictional pressure loss.
/// Use it to scale the gradient for the gas flowing alone at its own flow rate.
///
/// The gas two-phase multiplier `phi_g^2 = 1 + C X + X^2`.
///
/// `martinelli` (`X`) and `c` must be finite and nonnegative.
/// Computed as `1 + X * (c + X)`.
///
/// # Usage
///
/// Use it to scale the gas-alone gradient: `dp = phi_g^2 * dp_gas`. For the
/// liquid-alone gradient use `chisholm_liquid_multiplier`.
/// Inputs: `martinelli >= 0` and `c >= 0`, finite, no unit; `c` is usually `CHISHOLM_C_TT`,
/// `_VT`, `_TV` or `_VV` (liquid regime first, then gas).
/// In `f32`, a very large `martinelli` can give `NoValue`; use `f64`.
/// Common mistake: to multiply the liquid-alone or the gas-only gradient.
///
/// Units: `martinelli`, `c` and the result are dimensionless.
/// No range is checked: the function gives a value outside the range of the source data.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"martinelli"` or `"c"` when it is not finite or is negative;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::chisholm_gas_multiplier;
/// assert_eq!(chisholm_gas_multiplier(0.0_f64, 20.0), Ok(1.0));
/// ```
///
/// # See also
///
/// - [`chisholm_liquid_multiplier`]: multiplies the liquid-alone gradient.
/// - [`lockhart_martinelli_gradient`]: the gradient in one call.
/// - [`martinelli_parameter`]: gives the `martinelli` input.
/// - Reading: [Pressure drop](https://en.wikipedia.org/wiki/Pressure_drop), background on the method.
/// # References
/// - Kind: definition. Method: `docs/methods/chisholm.md#chisholm_gas_multiplier`.
/// - see-also: Chisholm (1967), A theoretical basis for the Lockhart-Martinelli correlation for two-phase flow; locator missing; not read by anyone here.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/chisholm.yaml`; shared relations for [martinelli_parameter,
/// chisholm_liquid_multiplier, chisholm_gas_multiplier, lockhart_martinelli_gradient].
///
/// Formula: X = sqrt(dp_l / dp_g); phi_l^2 = 1 + C / X + 1 / X^2; phi_g^2 = 1 + C X + X^2; dp =
/// phi_l^2 dp_l = dp_l + C sqrt(dp_l dp_g) + dp_g; C = 20, 12, 10, 5 (tt, vt, tv, vv)
///
/// Domain: dp_liquid finite >= 0, dp_gas finite > 0 (martinelli_parameter) or >= 0 (gradient);
/// martinelli finite > 0 (liquid) or >= 0 (gas); c finite >= 0; NoValue above the largest value of
/// the type
///
/// Spec citations (not read; no new source claim):
/// - source: "Lockhart, R. W. and Martinelli, R. C., the proposed correlation of data for
/// isothermal two-phase two-component flow in pipes (paper, 1949 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: lockhart1949
/// - source: "Chisholm, D., a theoretical basis for the Lockhart-Martinelli correlation for two-
/// phase flow (paper, 1967 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: chisholm1967
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn chisholm_gas_multiplier<T: Float>(martinelli: T, c: T) -> Result<T, Error> {
    check_non_negative("martinelli", martinelli)?;
    check_non_negative("c", c)?;
    value(T::ONE + martinelli * (c + martinelli))
}

/// Estimates frictional pressure loss per unit pipe length.
/// Use it when the separate liquid and gas gradients and a Chisholm coefficient are known.
///
/// The Lockhart-Martinelli frictional gradient:
/// `dp_liquid + c * sqrt(dp_liquid) * sqrt(dp_gas) + dp_gas`.
///
/// All arguments must be finite and nonnegative, in consistent units.
/// Separate square roots avoid forming the product of the gradients;
/// zero gradients are valid single-phase limits.
///
/// # Usage
///
/// Use it for the two-phase frictional gradient from the two phase-alone gradients.
/// With liquid-only and gas-only gradients, use `muller_steinhagen_heck_gradient`.
/// Inputs: `dp_liquid`, `dp_gas` (each phase alone, for example Pa/m) `>= 0`, one unit;
/// `c >= 0` (no unit), usually `CHISHOLM_C_TT`, `_VT`, `_TV` or `_VV`. All finite.
/// In `f32`, a result above the largest `f32` gives `NoValue`.
/// Common mistakes: negative gradients (give magnitudes), or `c` for the wrong regime.
///
/// No range is checked: the function gives a value outside the range of the source data.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"dp_liquid"`, `"dp_gas"` or `"c"` (the first in this order) when it is
/// not finite or is negative;
/// [`Error::NoValue`] when the result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::lockhart_martinelli_gradient;
/// assert_eq!(lockhart_martinelli_gradient(1.0_f64, 4.0, 20.0), Ok(45.0));
/// ```
///
/// # See also
///
/// - [`martinelli_parameter`]: the parameter from the same gradients.
/// - [`chisholm_liquid_multiplier`]: the multiplier only.
/// - [`muller_steinhagen_heck_gradient`](crate::muller_steinhagen_heck_gradient): from liquid-only and gas-only gradients.
/// - [`friedel_multiplier`](crate::friedel_multiplier): a multiplier of the liquid-only gradient.
/// - Reading: [Lockhart–Martinelli parameter](https://en.wikipedia.org/wiki/Lockhart%E2%80%93Martinelli_parameter), background on the method.
/// # References
/// - Kind: definition. Method: `docs/methods/chisholm.md#lockhart_martinelli_gradient`.
/// - see-also: Chisholm (1967), A theoretical basis for the Lockhart-Martinelli correlation for two-phase flow; locator missing; not read by anyone here.
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/chisholm.yaml`; shared relations for [martinelli_parameter,
/// chisholm_liquid_multiplier, chisholm_gas_multiplier, lockhart_martinelli_gradient].
///
/// Formula: X = sqrt(dp_l / dp_g); phi_l^2 = 1 + C / X + 1 / X^2; phi_g^2 = 1 + C X + X^2; dp =
/// phi_l^2 dp_l = dp_l + C sqrt(dp_l dp_g) + dp_g; C = 20, 12, 10, 5 (tt, vt, tv, vv)
///
/// Domain: dp_liquid finite >= 0, dp_gas finite > 0 (martinelli_parameter) or >= 0 (gradient);
/// martinelli finite > 0 (liquid) or >= 0 (gas); c finite >= 0; NoValue above the largest value of
/// the type
///
/// Spec citations (not read; no new source claim):
/// - source: "Lockhart, R. W. and Martinelli, R. C., the proposed correlation of data for
/// isothermal two-phase two-component flow in pipes (paper, 1949 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: lockhart1949
/// - source: "Chisholm, D., a theoretical basis for the Lockhart-Martinelli correlation for two-
/// phase flow (paper, 1967 as commonly cited)"
/// locator: "missing"
/// read: none
/// work: chisholm1967
/// - source: "fluids (MIT), fluids 1.3.1"
/// locator: "route X values only (called for values; its source was not read)"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn lockhart_martinelli_gradient<T: Float>(dp_liquid: T, dp_gas: T, c: T) -> Result<T, Error> {
    check_non_negative("dp_liquid", dp_liquid)?;
    check_non_negative("dp_gas", dp_gas)?;
    check_non_negative("c", c)?;
    value(dp_liquid + c * dp_liquid.sqrt() * dp_gas.sqrt() + dp_gas)
}

/// Computes the coefficient used by the Chisholm B method.
/// Use it to build that method’s two-phase pressure-loss multiplier.
///
/// Chisholm's piecewise B coefficient for `gamma = sqrt(dp_go) / sqrt(dp_lo)`.
///
/// # Usage
/// `mass_flux` must be in kg/(m^2 s): the dimensional breakpoints are 500, 600
/// and 1900 (an exception to unit neutrality). Gamma = 9.5 belongs to the first
/// band; Gamma = 28 belongs to the middle band, matching fluids 1.3.1. The
/// commonly quoted Chisholm (1973) form leaves Gamma = 28 open; B jumps there
/// with either boundary choice. No paper text was read.
///
/// Units: `gamma` and the result are dimensionless; `mass_flux` is in kg/(m^2 s).
/// No range is checked: the function gives a value outside the range of the source data.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite or nonpositive arguments, in
/// argument order, or [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_twophase::chisholm::chisholm_b_coefficient;
/// assert_eq!(chisholm_b_coefficient(2.0_f64, 100.0), Ok(4.8));
/// ```
///
/// # See also
/// [`chisholm_b_multiplier`], [`chisholm_b_gradient`].
/// - Reading: [Coefficient](https://en.wikipedia.org/wiki/Coefficient), background on the method.
/// # References
/// - Kind: constants. Method: `docs/methods/chisholm.md#chisholm_b_coefficient`.
/// - constants: Chisholm (1973), Pressure gradients due to friction during the flow of evaporating two-phase mixtures in smooth tubes and channels, doi:10.1016/0017-9310(73)90063-x; locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/chisholm_b.yaml`; shared relations for [chisholm_b_coefficient,
/// chisholm_b_multiplier, chisholm_b_gradient].
///
/// Formula: Gamma = sqrt(dp_go)/sqrt(dp_lo); Gamma <= 9.5: B = 4.8 (G <= 500), 2400/G (500 < G <
/// 1900), 55/sqrt(G) (G >= 1900); 9.5 < Gamma <= 28: B = 520/(Gamma sqrt(G)) (G <= 600), 21/Gamma
/// (G > 600); Gamma > 28: B = 15000/(Gamma^2 sqrt(G)); phi_lo^2 = 1 + (Gamma^2 - 1) (B (x
/// (1-x))^0.875 + x^1.75); gradient = phi_lo^2 dp_lo
///
/// Domain: Published validity ranges not read; extrapolated. x finite in [0,1]; other inputs finite
/// positive, checked in argument order. mass_flux in kg/(m^2 s), exception to C2. Gamma = 28
/// belongs to the middle band, matching fluids 1.3.1; the quoted form leaves that point open.
/// Nonfinite results give NoValue.
///
/// Spec citations (not read; no new source claim):
/// - source: "Chisholm (1973), commonly quoted B-coefficient form"
/// locator: missing
/// read: none
/// work: chisholm1973
/// - source: "fluids 1.3.1 (MIT), Chisholm and one_phase_dP called for values only"
/// locator: "route X values; no source read"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn chisholm_b_coefficient<T: Float>(gamma: T, mass_flux: T) -> Result<T, Error> {
    check_positive("gamma", gamma)?;
    check_positive("mass_flux", mass_flux)?;
    let coefficient = if gamma <= T::from_f64(9.5) {
        if mass_flux <= T::from_f64(500.0) {
            T::from_f64(4.8)
        } else if mass_flux < T::from_f64(1900.0) {
            T::from_f64(2400.0) / mass_flux
        } else {
            T::from_f64(55.0) / mass_flux.sqrt()
        }
    } else if gamma <= T::from_f64(28.0) {
        if mass_flux <= T::from_f64(600.0) {
            T::from_f64(520.0) / gamma / mass_flux.sqrt()
        } else {
            T::from_f64(21.0) / gamma
        }
    } else {
        T::from_f64(15000.0) / gamma / gamma / mass_flux.sqrt()
    };
    value(coefficient)
}

/// Estimates a factor for two-phase frictional pressure loss.
/// Use it with a liquid-only gradient for the whole mass flow in the Chisholm B method.
///
/// Chisholm's liquid-only multiplier with the B coefficient and n = 0.25.
///
/// # Usage
/// Computes `1 + (gamma^2 - 1) (B (x (1-x))^0.875 + x^1.75)`.
/// Supply positive liquid-only and gas-only gradients in consistent units;
/// `mass_flux` is in kg/(m^2 s). See [`chisholm_b_coefficient`] for boundaries.
///
/// No range is checked: the function gives a value outside the range of the source data.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for x outside [0, 1], nonfinite inputs or
/// nonpositive gradients or mass flux, in argument order. Returns
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_twophase::chisholm::chisholm_b_multiplier;
/// assert_eq!(chisholm_b_multiplier(0.0_f64, 100.0, 400.0, 500.0), Ok(1.0));
/// ```
///
/// # See also
/// [`chisholm_b_coefficient`], [`chisholm_b_gradient`].
/// - Reading: [Pressure drop](https://en.wikipedia.org/wiki/Pressure_drop), background on the method.
/// # References
/// - Kind: published. Method: `docs/methods/chisholm.md#chisholm_b_multiplier`.
/// - formula: Chisholm (1973), Pressure gradients due to friction during the flow of evaporating two-phase mixtures in smooth tubes and channels, doi:10.1016/0017-9310(73)90063-x; locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/chisholm_b.yaml`; shared relations for [chisholm_b_coefficient,
/// chisholm_b_multiplier, chisholm_b_gradient].
///
/// Formula: Gamma = sqrt(dp_go)/sqrt(dp_lo); Gamma <= 9.5: B = 4.8 (G <= 500), 2400/G (500 < G <
/// 1900), 55/sqrt(G) (G >= 1900); 9.5 < Gamma <= 28: B = 520/(Gamma sqrt(G)) (G <= 600), 21/Gamma
/// (G > 600); Gamma > 28: B = 15000/(Gamma^2 sqrt(G)); phi_lo^2 = 1 + (Gamma^2 - 1) (B (x
/// (1-x))^0.875 + x^1.75); gradient = phi_lo^2 dp_lo
///
/// Domain: Published validity ranges not read; extrapolated. x finite in [0,1]; other inputs finite
/// positive, checked in argument order. mass_flux in kg/(m^2 s), exception to C2. Gamma = 28
/// belongs to the middle band, matching fluids 1.3.1; the quoted form leaves that point open.
/// Nonfinite results give NoValue.
///
/// Spec citations (not read; no new source claim):
/// - source: "Chisholm (1973), commonly quoted B-coefficient form"
/// locator: missing
/// read: none
/// work: chisholm1973
/// - source: "fluids 1.3.1 (MIT), Chisholm and one_phase_dP called for values only"
/// locator: "route X values; no source read"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn chisholm_b_multiplier<T: Float>(
    x: T,
    dp_liquid_only: T,
    dp_gas_only: T,
    mass_flux: T,
) -> Result<T, Error> {
    check_fraction("x", x, false)?;
    check_positive("dp_liquid_only", dp_liquid_only)?;
    check_positive("dp_gas_only", dp_gas_only)?;
    check_positive("mass_flux", mass_flux)?;
    if x == T::ZERO || dp_liquid_only == dp_gas_only {
        return Ok(T::ONE);
    }
    let gamma = dp_gas_only.sqrt() / dp_liquid_only.sqrt();
    let b = chisholm_b_coefficient(value(gamma)?, mass_flux)?;
    value(
        T::ONE
            + (gamma * gamma - T::ONE)
                * (b * (x * (T::ONE - x)).powf(T::from_f64(0.875)) + x.powf(T::from_f64(1.75))),
    )
}

/// Estimates frictional pressure loss per unit pipe length with the Chisholm B method.
/// Use it when the whole-flow liquid-only and gas-only gradients are available.
///
/// Chisholm's B-method frictional gradient, `phi_lo^2 dp_liquid_only`.
///
/// # Usage
/// Supply quality x in [0, 1], positive single-phase gradients in consistent
/// units, and `mass_flux` in kg/(m^2 s).
///
/// No range is checked: the function gives a value outside the range of the source data.
///
/// # Errors
/// The checks and errors are those of [`chisholm_b_multiplier`], in argument
/// order, with [`Error::NoValue`] also returned for a nonfinite product.
///
/// # Examples
/// ```
/// use ricemath_fluid_twophase::chisholm::chisholm_b_gradient;
/// assert_eq!(chisholm_b_gradient(0.0_f64, 100.0, 400.0, 500.0), Ok(100.0));
/// ```
///
/// # See also
/// [`chisholm_b_multiplier`], [`chisholm_b_coefficient`].
/// - Reading: [Pressure gradient](https://en.wikipedia.org/wiki/Pressure_gradient), background on the method.
/// # References
/// - Kind: published. Method: `docs/methods/chisholm.md#chisholm_b_gradient`.
/// - formula: Chisholm (1973), Pressure gradients due to friction during the flow of evaporating two-phase mixtures in smooth tubes and channels, doi:10.1016/0017-9310(73)90063-x; locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
/// <!-- sverif-spec:start -->
/// # Specification
///
/// ```text
/// From `spec/chisholm_b.yaml`; shared relations for [chisholm_b_coefficient,
/// chisholm_b_multiplier, chisholm_b_gradient].
///
/// Formula: Gamma = sqrt(dp_go)/sqrt(dp_lo); Gamma <= 9.5: B = 4.8 (G <= 500), 2400/G (500 < G <
/// 1900), 55/sqrt(G) (G >= 1900); 9.5 < Gamma <= 28: B = 520/(Gamma sqrt(G)) (G <= 600), 21/Gamma
/// (G > 600); Gamma > 28: B = 15000/(Gamma^2 sqrt(G)); phi_lo^2 = 1 + (Gamma^2 - 1) (B (x
/// (1-x))^0.875 + x^1.75); gradient = phi_lo^2 dp_lo
///
/// Domain: Published validity ranges not read; extrapolated. x finite in [0,1]; other inputs finite
/// positive, checked in argument order. mass_flux in kg/(m^2 s), exception to C2. Gamma = 28
/// belongs to the middle band, matching fluids 1.3.1; the quoted form leaves that point open.
/// Nonfinite results give NoValue.
///
/// Spec citations (not read; no new source claim):
/// - source: "Chisholm (1973), commonly quoted B-coefficient form"
/// locator: missing
/// read: none
/// work: chisholm1973
/// - source: "fluids 1.3.1 (MIT), Chisholm and one_phase_dP called for values only"
/// locator: "route X values; no source read"
/// read: none
/// ```
/// <!-- sverif-spec:end -->
pub fn chisholm_b_gradient<T: Float>(
    x: T,
    dp_liquid_only: T,
    dp_gas_only: T,
    mass_flux: T,
) -> Result<T, Error> {
    value(chisholm_b_multiplier(x, dp_liquid_only, dp_gas_only, mass_flux)? * dp_liquid_only)
}

// ---- uncertain forms (module `crate::uncertain`) ----

const MARTINELLI_PARAMETER_META: Meta<2> = Meta {
    names: ["dp_liquid", "dp_gas"],
    reasons: no_slope!("dp_liquid", "dp_gas"),
    lo: [0.0; 2],
    hi: [f64::INFINITY; 2],
};

fn martinelli_parameter_gradient(a: &[f64; 2]) -> [f64; 2] {
    let r = libm::sqrt(a[0]) / libm::sqrt(a[1]);
    [0.5 / (libm::sqrt(a[0]) * libm::sqrt(a[1])), -0.5 * r / a[1]]
}

/// `martinelli_parameter` with an uncertainty: one [`Measured`] for each input, in the order of the plain
/// function. The value has the bits of the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `martinelli_parameter`. The plain call is unchanged;
/// give one `Measured` for each input, in the order of the plain function.
/// Inputs have the units of the plain function; the standard deviation has the unit of its input.
///
/// # Errors
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope (a square root at 0).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::chisholm::martinelli_parameter_u;
/// let r = martinelli_parameter_u(
///     Measured::new(4.0_f64, 0.04).unwrap(),
///     Measured::new(1.0_f64, 0.01).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`martinelli_parameter`]: the plain call.
/// # References
/// - Same method as `martinelli_parameter`; see its References.
pub fn martinelli_parameter_u<T: Float>(
    dp_liquid: Measured<T>,
    dp_gas: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let a: [f64; 2] = [dp_liquid.value().to_f64(), dp_gas.value().to_f64()];
    let plain = martinelli_parameter::<T>(dp_liquid.value(), dp_gas.value());
    eval(
        [dp_liquid, dp_gas],
        None,
        &MARTINELLI_PARAMETER_META,
        plain,
        martinelli_parameter_gradient(&a),
        None,
        false,
    )
    .map(|p| p.output)
}

/// `martinelli_parameter` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `martinelli_parameter`. The plain call is unchanged;
/// give one `Measured` for each input, in the order of the plain function.
/// Inputs have the units of the plain function; the standard deviation has the unit of its input.
///
/// # Errors
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::chisholm::martinelli_parameter_propagate;
/// let v = [4.0_f64, 1.0_f64];
/// let s = [0.04_f64, 0.01_f64];
/// let p = martinelli_parameter_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`martinelli_parameter`]: the plain call.
/// # References
/// - Same method as `martinelli_parameter`; see its References.
pub fn martinelli_parameter_propagate(
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let m = measure_all(values, std_devs, &MARTINELLI_PARAMETER_META.names)?;
    let plain = martinelli_parameter::<f64>(values[0], values[1]);
    eval(
        m,
        correlation,
        &MARTINELLI_PARAMETER_META,
        plain,
        martinelli_parameter_gradient(values),
        None,
        true,
    )
}

const CHISHOLM_LIQUID_MULTIPLIER_META: Meta<2> = Meta {
    names: ["martinelli", "c"],
    reasons: no_slope!("martinelli", "c"),
    lo: [0.0; 2],
    hi: [f64::INFINITY; 2],
};

fn chisholm_liquid_multiplier_gradient(a: &[f64; 2]) -> [f64; 2] {
    let r = 1.0 / a[0];
    [-(a[1] + 2.0 * r) * r * r, r]
}

/// `chisholm_liquid_multiplier` with an uncertainty: one [`Measured`] for each input, in the order of the plain
/// function. The value has the bits of the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `chisholm_liquid_multiplier`. The plain call is unchanged;
/// give one `Measured` for each input, in the order of the plain function.
/// Inputs have the units of the plain function; the standard deviation has the unit of its input.
///
/// # Errors
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope (a square root at 0).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::chisholm::chisholm_liquid_multiplier_u;
/// let r = chisholm_liquid_multiplier_u(
///     Measured::new(0.5_f64, 0.005).unwrap(),
///     Measured::new(20.0_f64, 0.2).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chisholm_liquid_multiplier`]: the plain call.
/// # References
/// - Same method as `chisholm_liquid_multiplier`; see its References.
pub fn chisholm_liquid_multiplier_u<T: Float>(
    martinelli: Measured<T>,
    c: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let a: [f64; 2] = [martinelli.value().to_f64(), c.value().to_f64()];
    let plain = chisholm_liquid_multiplier::<T>(martinelli.value(), c.value());
    eval(
        [martinelli, c],
        None,
        &CHISHOLM_LIQUID_MULTIPLIER_META,
        plain,
        chisholm_liquid_multiplier_gradient(&a),
        None,
        false,
    )
    .map(|p| p.output)
}

/// `chisholm_liquid_multiplier` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `chisholm_liquid_multiplier`. The plain call is unchanged;
/// give one `Measured` for each input, in the order of the plain function.
/// Inputs have the units of the plain function; the standard deviation has the unit of its input.
///
/// # Errors
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::chisholm::chisholm_liquid_multiplier_propagate;
/// let v = [0.5_f64, 20.0_f64];
/// let s = [0.005_f64, 0.2_f64];
/// let p = chisholm_liquid_multiplier_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chisholm_liquid_multiplier`]: the plain call.
/// # References
/// - Same method as `chisholm_liquid_multiplier`; see its References.
pub fn chisholm_liquid_multiplier_propagate(
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let m = measure_all(values, std_devs, &CHISHOLM_LIQUID_MULTIPLIER_META.names)?;
    let plain = chisholm_liquid_multiplier::<f64>(values[0], values[1]);
    eval(
        m,
        correlation,
        &CHISHOLM_LIQUID_MULTIPLIER_META,
        plain,
        chisholm_liquid_multiplier_gradient(values),
        None,
        true,
    )
}

const CHISHOLM_GAS_MULTIPLIER_META: Meta<2> = Meta {
    names: ["martinelli", "c"],
    reasons: no_slope!("martinelli", "c"),
    lo: [0.0; 2],
    hi: [f64::INFINITY; 2],
};

fn chisholm_gas_multiplier_gradient(a: &[f64; 2]) -> [f64; 2] {
    [a[1] + 2.0 * a[0], a[0]]
}

/// `chisholm_gas_multiplier` with an uncertainty: one [`Measured`] for each input, in the order of the plain
/// function. The value has the bits of the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `chisholm_gas_multiplier`. The plain call is unchanged;
/// give one `Measured` for each input, in the order of the plain function.
/// Inputs have the units of the plain function; the standard deviation has the unit of its input.
///
/// # Errors
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope (a square root at 0).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::chisholm::chisholm_gas_multiplier_u;
/// let r = chisholm_gas_multiplier_u(
///     Measured::new(0.5_f64, 0.005).unwrap(),
///     Measured::new(20.0_f64, 0.2).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chisholm_gas_multiplier`]: the plain call.
/// # References
/// - Same method as `chisholm_gas_multiplier`; see its References.
pub fn chisholm_gas_multiplier_u<T: Float>(
    martinelli: Measured<T>,
    c: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let a: [f64; 2] = [martinelli.value().to_f64(), c.value().to_f64()];
    let plain = chisholm_gas_multiplier::<T>(martinelli.value(), c.value());
    eval(
        [martinelli, c],
        None,
        &CHISHOLM_GAS_MULTIPLIER_META,
        plain,
        chisholm_gas_multiplier_gradient(&a),
        None,
        false,
    )
    .map(|p| p.output)
}

/// `chisholm_gas_multiplier` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `chisholm_gas_multiplier`. The plain call is unchanged;
/// give one `Measured` for each input, in the order of the plain function.
/// Inputs have the units of the plain function; the standard deviation has the unit of its input.
///
/// # Errors
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::chisholm::chisholm_gas_multiplier_propagate;
/// let v = [0.5_f64, 20.0_f64];
/// let s = [0.005_f64, 0.2_f64];
/// let p = chisholm_gas_multiplier_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chisholm_gas_multiplier`]: the plain call.
/// # References
/// - Same method as `chisholm_gas_multiplier`; see its References.
pub fn chisholm_gas_multiplier_propagate(
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let m = measure_all(values, std_devs, &CHISHOLM_GAS_MULTIPLIER_META.names)?;
    let plain = chisholm_gas_multiplier::<f64>(values[0], values[1]);
    eval(
        m,
        correlation,
        &CHISHOLM_GAS_MULTIPLIER_META,
        plain,
        chisholm_gas_multiplier_gradient(values),
        None,
        true,
    )
}

const LOCKHART_MARTINELLI_GRADIENT_META: Meta<3> = Meta {
    names: ["dp_liquid", "dp_gas", "c"],
    reasons: no_slope!("dp_liquid", "dp_gas", "c"),
    lo: [0.0; 3],
    hi: [f64::INFINITY; 3],
};

fn lockhart_martinelli_gradient_gradient(a: &[f64; 3]) -> [f64; 3] {
    let (sl, sg) = (libm::sqrt(a[0]), libm::sqrt(a[1]));
    [
        1.0 + a[2] * sg / (2.0 * sl),
        1.0 + a[2] * sl / (2.0 * sg),
        sl * sg,
    ]
}

/// `lockhart_martinelli_gradient` with an uncertainty: one [`Measured`] for each input, in the order of the plain
/// function. The value has the bits of the plain result.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `lockhart_martinelli_gradient`. The plain call is unchanged;
/// give one `Measured` for each input, in the order of the plain function.
/// Inputs have the units of the plain function; the standard deviation has the unit of its input.
///
/// # Errors
/// The error of the plain call, or [`UncertainError::Unavailable`] when an input with a standard
/// deviation has no finite slope (a square root at 0).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::chisholm::lockhart_martinelli_gradient_u;
/// let r = lockhart_martinelli_gradient_u(
///     Measured::new(4000.0_f64, 40.0).unwrap(),
///     Measured::new(1000.0_f64, 10.0).unwrap(),
///     Measured::new(20.0_f64, 0.2).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`lockhart_martinelli_gradient`]: the plain call.
/// # References
/// - Same method as `lockhart_martinelli_gradient`; see its References.
pub fn lockhart_martinelli_gradient_u<T: Float>(
    dp_liquid: Measured<T>,
    dp_gas: Measured<T>,
    c: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let a: [f64; 3] = [
        dp_liquid.value().to_f64(),
        dp_gas.value().to_f64(),
        c.value().to_f64(),
    ];
    let plain = lockhart_martinelli_gradient::<T>(dp_liquid.value(), dp_gas.value(), c.value());
    eval(
        [dp_liquid, dp_gas, c],
        None,
        &LOCKHART_MARTINELLI_GRADIENT_META,
        plain,
        lockhart_martinelli_gradient_gradient(&a),
        None,
        false,
    )
    .map(|p| p.output)
}

/// `lockhart_martinelli_gradient` with arrays of values and standard deviations and an optional correlation matrix.
/// It gives the output and the full gradient, also of an exact input.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `lockhart_martinelli_gradient`. The plain call is unchanged;
/// give one `Measured` for each input, in the order of the plain function.
/// Inputs have the units of the plain function; the standard deviation has the unit of its input.
///
/// # Errors
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::chisholm::lockhart_martinelli_gradient_propagate;
/// let v = [4000.0_f64, 1000.0_f64, 20.0_f64];
/// let s = [40.0_f64, 10.0_f64, 0.2_f64];
/// let p = lockhart_martinelli_gradient_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`lockhart_martinelli_gradient`]: the plain call.
/// # References
/// - Same method as `lockhart_martinelli_gradient`; see its References.
pub fn lockhart_martinelli_gradient_propagate(
    values: &[f64; 3],
    std_devs: &[f64; 3],
    correlation: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<f64, 3>, UncertainError> {
    let m = measure_all(values, std_devs, &LOCKHART_MARTINELLI_GRADIENT_META.names)?;
    let plain = lockhart_martinelli_gradient::<f64>(values[0], values[1], values[2]);
    eval(
        m,
        correlation,
        &LOCKHART_MARTINELLI_GRADIENT_META,
        plain,
        lockhart_martinelli_gradient_gradient(values),
        None,
        true,
    )
}

#[rustfmt::skip]
#[path = "generated/chisholm.rs"]
mod forms;
pub use forms::*;
