//! Quantities of the separated-flow model at a known void fraction: the void-weighted density,
//! the momentum density, the hydrostatic gradient and the true velocities of the two phases.
//!
//! Status: planned. Row `SEPARATED-FLOW` writes this module and its test file `tests/separated.rs`, and
//! sets `status: implemented` in `spec/separated.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes; `Phases` is `crate::phases::Phases`):
//!
//! ```text
//! pub fn void_weighted_density<T: Float>(alpha: T, phases: Phases<T>) -> Result<T, Error>
//! pub fn momentum_density<T: Float>(x: T, alpha: T, phases: Phases<T>) -> Result<T, Error>
//! pub fn hydrostatic_gradient<T: Float>(alpha: T, phases: Phases<T>, g: T, sin_angle: T) -> Result<T, Error>
//! pub fn gas_velocity<T: Float>(x: T, alpha: T, phases: Phases<T>, mass_flux: T) -> Result<T, Error>
//! pub fn liquid_velocity<T: Float>(x: T, alpha: T, phases: Phases<T>, mass_flux: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! `alpha` is the void fraction (for example from a void fraction module), `x` the quality,
//! `sin_angle` the sine of the angle of the pipe above the horizontal (`1` for upward flow),
//! `mass_flux` the total mass flux `G`.
//!
//! Inputs, in the order of the arguments (`crate::error`): `void_weighted_density` and
//! `hydrostatic_gradient`: `check_fraction("alpha", alpha, false)`; then
//! `check_positive("g", ..)` and `check_between("sin_angle", sin_angle, -1.0, 1.0)`;
//! `momentum_density`, `gas_velocity`, `liquid_velocity`: `check_fraction("x", x, false)`,
//! `check_fraction("alpha", alpha, true)` (`alpha` in `(0, 1)`), then
//! `check_non_negative("mass_flux", ..)`. Each result goes through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`), with `w = 1 - x`:
//!
//! ```text
//! void-weighted density: alpha * rho_g + (1 - alpha) * rho_l
//! momentum density:      1 / (x * x / (alpha * rho_g) + w * w / ((1 - alpha) * rho_l))
//! hydrostatic gradient:  (void-weighted density) * g * sin_angle
//! gas velocity:          mass_flux * x / (rho_g * alpha)
//! liquid velocity:       mass_flux * w / (rho_l * (1 - alpha))
//! ```
//!
//! The momentum density `rho'` gives the accelerational pressure change
//! `G^2 (1 / rho'_out - 1 / rho'_in)` of the separated model.
