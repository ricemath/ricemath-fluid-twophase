//! The void fraction by the drift-flux model: the general form with a distribution parameter
//! `C0` and a drift velocity, and the correlation of Rouhani and Axelsson (Steiner's form).
//!
//! Status: planned. Row `VOID-DRIFT-FLUX` writes this module and its test file `tests/void_drift.rs`, and
//! sets `status: implemented` in `spec/void_drift.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes; `Phases` is `crate::phases::Phases`):
//!
//! ```text
//! pub fn drift_flux_void_fraction<T: Float>(x: T, phases: Phases<T>, mass_flux: T, c0: T, drift_velocity: T) -> Result<T, Error>
//! pub fn rouhani_axelsson_void_fraction<T: Float>(x: T, phases: Phases<T>, sigma: T, mass_flux: T, g: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! Inputs, in the order of the arguments: `check_fraction("x", x, false)`;
//! `drift_flux_void_fraction`: `check_positive("mass_flux", ..)`,
//! `check_between("c0", c0, 1.0, f64::MAX)` (`C0` at least 1),
//! `check_non_negative("drift_velocity", ..)`; `rouhani_axelsson_void_fraction`:
//! `check_positive` of `"sigma"`, `"mass_flux"`, `"g"` (all from `crate::error`). `mass_flux`
//! is the total mass flux `G` (mass flow over the flow area), `sigma` the surface tension and
//! `g` the gravity acceleration. With `C0 >= 1` and a drift velocity of at least 0 the result
//! is in `[0, 1]`.
//!
//! Method (design point C7 of `PLAN.md`), with `w = 1 - x`:
//!
//! ```text
//! drift flux:  alpha = x / (c0 * (x + w * (rho_g / rho_l)) + rho_g * drift_velocity / mass_flux)
//! Rouhani-Axelsson:
//!              c0  = 1 + 0.12 * w
//!              vgj = 1.18 * w * (g * sigma * ((rho_l - rho_g) / rho_l) / rho_l).sqrt().sqrt()
//!              alpha = the drift-flux form with c0 and vgj
//! ```
//!
//! The published drift-flux form is
//! `alpha = (x / rho_g) / (C0 (x / rho_g + (1 - x) / rho_l) + v_gj / G)`; the form above is
//! the same value multiplied through by `rho_g`. The drift
//! velocity of Rouhani and Axelsson is
//! `1.18 (1 - x) (g sigma (rho_l - rho_g))^0.25 / rho_l^0.5`; the form above is the same
//! value with no overflow of the product in `f32`.
