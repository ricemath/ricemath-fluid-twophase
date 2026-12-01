//! The Lockhart-Martinelli method with Chisholm's constant `C`: the Martinelli parameter from
//! the two single-phase gradients, the two-phase multipliers of the liquid and of the gas, and
//! the two-phase frictional gradient.
//!
//! Status: planned. Row `LOCKHART-MARTINELLI-CHISHOLM` writes this module and its test file `tests/chisholm.rs`, and
//! sets `status: implemented` in `spec/chisholm.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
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
