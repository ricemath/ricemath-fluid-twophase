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

use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;

/// Chisholm's `C = 20` for turbulent liquid and turbulent gas flow.
pub const CHISHOLM_C_TT: f64 = 20.0;

/// Chisholm's `C = 12` for viscous liquid and turbulent gas flow.
pub const CHISHOLM_C_VT: f64 = 12.0;

/// Chisholm's `C = 10` for turbulent liquid and viscous gas flow.
pub const CHISHOLM_C_TV: f64 = 10.0;

/// Chisholm's `C = 5` for viscous liquid and viscous gas flow.
pub const CHISHOLM_C_VV: f64 = 5.0;

/// The Martinelli parameter `X = sqrt(dp_liquid) / sqrt(dp_gas)`.
///
/// Both gradients must be finite; `dp_liquid >= 0` and `dp_gas > 0`.
/// Taking the square roots separately avoids overflow of their ratio.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument outside its domain.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::chisholm::martinelli_parameter;
/// assert_eq!(martinelli_parameter(100.0_f64, 400.0), Ok(0.5));
/// ```
pub fn martinelli_parameter<T: Float>(dp_liquid: T, dp_gas: T) -> Result<T, Error> {
    check_non_negative("dp_liquid", dp_liquid)?;
    check_positive("dp_gas", dp_gas)?;
    Ok(dp_liquid.sqrt() / dp_gas.sqrt())
}

/// The liquid two-phase multiplier `phi_l^2 = 1 + C / X + 1 / X^2`.
///
/// `martinelli` (`X`) must be finite and positive; `c` must be finite and
/// nonnegative. Computed as `r = 1 / X; 1 + r * (c + r)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument outside its domain.
/// [`Error::NoValue`] means the result is not finite in the chosen type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::chisholm::chisholm_liquid_multiplier;
/// assert_eq!(chisholm_liquid_multiplier(1.0_f64, 20.0), Ok(22.0));
/// ```
pub fn chisholm_liquid_multiplier<T: Float>(martinelli: T, c: T) -> Result<T, Error> {
    check_positive("martinelli", martinelli)?;
    check_non_negative("c", c)?;
    let r = T::ONE / martinelli;
    value(T::ONE + r * (c + r))
}

/// The gas two-phase multiplier `phi_g^2 = 1 + C X + X^2`.
///
/// `martinelli` (`X`) and `c` must be finite and nonnegative.
/// Computed as `1 + X * (c + X)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument outside its domain.
/// [`Error::NoValue`] means the result is not finite in the chosen type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::chisholm::chisholm_gas_multiplier;
/// assert_eq!(chisholm_gas_multiplier(0.0_f64, 20.0), Ok(1.0));
/// ```
pub fn chisholm_gas_multiplier<T: Float>(martinelli: T, c: T) -> Result<T, Error> {
    check_non_negative("martinelli", martinelli)?;
    check_non_negative("c", c)?;
    value(T::ONE + martinelli * (c + martinelli))
}

/// The Lockhart-Martinelli frictional gradient:
/// `dp_liquid + c * sqrt(dp_liquid) * sqrt(dp_gas) + dp_gas`.
///
/// All arguments must be finite and nonnegative, in consistent units.
/// Separate square roots avoid forming the product of the gradients;
/// zero gradients are valid single-phase limits.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument outside its domain.
/// [`Error::NoValue`] means the result is not finite in the chosen type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_twophase::chisholm::lockhart_martinelli_gradient;
/// assert_eq!(lockhart_martinelli_gradient(1.0_f64, 4.0, 20.0), Ok(45.0));
/// ```
pub fn lockhart_martinelli_gradient<T: Float>(dp_liquid: T, dp_gas: T, c: T) -> Result<T, Error> {
    check_non_negative("dp_liquid", dp_liquid)?;
    check_non_negative("dp_gas", dp_gas)?;
    check_non_negative("c", c)?;
    value(dp_liquid + c * dp_liquid.sqrt() * dp_gas.sqrt() + dp_gas)
}
