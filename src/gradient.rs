//! The frictional pressure gradient of a single-phase flow, and the two-phase gradient of
//! Muller-Steinhagen and Heck.
//!
//! Status: planned. Row `FRICTION-GRADIENT-MSH` writes this module and its test file `tests/gradient.rs`, and
//! sets `status: implemented` in `spec/gradient.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes; `Phases` is `crate::phases::Phases`):
//!
//! ```text
//! pub fn friction_gradient<T: Float>(darcy_f: T, mass_flux: T, diameter: T, density: T) -> Result<T, Error>
//! pub fn muller_steinhagen_heck_gradient<T: Float>(x: T, dp_liquid_only: T, dp_gas_only: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! `friction_gradient` gives `dp/dz = f G^2 / (2 D rho)` with the Darcy friction factor
//! `darcy_f`; with the whole mass flux and the liquid (gas) density it is the liquid-only
//! (gas-only) gradient `dp_liquid_only` (`dp_gas_only`).
//!
//! Inputs, in the order of the arguments (`crate::error`): `friction_gradient`:
//! `check_positive("darcy_f", ..)`, `check_non_negative("mass_flux", ..)`,
//! `check_positive` of `"diameter"` and `"density"`; `muller_steinhagen_heck_gradient`:
//! `check_fraction("x", x, false)`, `check_non_negative` of `"dp_liquid_only"` and `"dp_gas_only"`. Each
//! result goes through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`):
//!
//! ```text
//! friction:  darcy_f * mass_flux * (mass_flux / density) / (2 * diameter)
//! MSH:       a = dp_liquid_only;  b = dp_gas_only;
//!            (a + 2 * (b - a) * x) * (1 - x).cbrt() + b * (x * x * x)
//! ```
//!
//! `cbrt` is `Float::cbrt` (libm). `mass_flux * mass_flux` is not formed first (overflow in
//! `f32` above about 1.8e19).
