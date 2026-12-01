//! Flow quantities of a two-phase flow: the superficial velocities, the equilibrium quality from
//! the enthalpy, the quality from a void fraction and a slip ratio (the inverse of
//! `basic::slip_void_fraction`), and the slip ratio from the quality and the void fraction.
//!
//! Status: planned. Row `FLOW-QUANTITIES` writes this module and its test file `tests/flow.rs`, and
//! sets `status: implemented` in `spec/flow.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes; `Phases` is `crate::phases::Phases`):
//!
//! ```text
//! pub fn superficial_gas_velocity<T: Float>(x: T, phases: Phases<T>, mass_flux: T) -> Result<T, Error>
//! pub fn superficial_liquid_velocity<T: Float>(x: T, phases: Phases<T>, mass_flux: T) -> Result<T, Error>
//! pub fn equilibrium_quality<T: Float>(enthalpy: T, h_liquid: T, h_gas: T) -> Result<T, Error>
//! pub fn slip_quality<T: Float>(alpha: T, phases: Phases<T>, slip: T) -> Result<T, Error>
//! pub fn slip_ratio<T: Float>(x: T, alpha: T, phases: Phases<T>) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! `enthalpy` is the specific enthalpy of the flow, `h_liquid` and `h_gas` those of the
//! saturated liquid and gas; the equilibrium quality is below 0 for a subcooled liquid and
//! above 1 for a superheated gas (no clamp).
//!
//! Inputs, in the order of the arguments (`crate::error`): the superficial velocities:
//! `check_fraction("x", x, false)`, `check_non_negative("mass_flux", ..)`;
//! `equilibrium_quality`: `check_finite` of the three, then `InvalidInput` `"h_gas"` (reason
//! `"must be greater than h_liquid"`) when `h_gas <= h_liquid`; `slip_quality`:
//! `check_fraction("alpha", alpha, false)`, `check_positive("slip", ..)`; `slip_ratio`:
//! `check_fraction("x", x, true)`, `check_fraction("alpha", alpha, true)`. Each result goes
//! through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`):
//!
//! ```text
//! j_g = mass_flux * x / rho_g
//! j_l = mass_flux * (1 - x) / rho_l
//! x_e = (enthalpy - h_liquid) / (h_gas - h_liquid)
//! x   = a / (a + (1 - alpha) * rho_l)        with a = alpha * slip * rho_g
//! S   = (x * (1 - alpha)) / ((1 - x) * alpha) * (rho_l / rho_g)
//! ```
//!
//! The scale of an `equilibrium_quality` fixture row holds the rounding of the two
//! differences (`(|h| + |h_l| + |x_e| (|h_g| + |h_l|)) / (h_g - h_l)` added to `|x_e|`).
