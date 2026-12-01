//! Friedel's two-phase multiplier of the liquid-only frictional gradient, and the Froude and
//! Weber numbers of the homogeneous mixture that it uses.
//!
//! Status: planned. Row `FRIEDEL-MULTIPLIER` writes this module and its test file `tests/friedel.rs`, and
//! sets `status: implemented` in `spec/friedel.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes; `Phases` is `crate::phases::Phases`):
//!
//! ```text
//! pub fn friedel_multiplier<T: Float>(x: T, phases: Phases<T>, sigma: T, mass_flux: T, diameter: T, f_liquid_only: T, f_gas_only: T, g: T) -> Result<T, Error>
//! pub fn two_phase_froude_number<T: Float>(mass_flux: T, density: T, diameter: T, g: T) -> Result<T, Error>
//! pub fn two_phase_weber_number<T: Float>(mass_flux: T, density: T, diameter: T, sigma: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names.
//!
//! `f_liquid_only` and `f_gas_only` are the friction factors of the whole flow as liquid and as gas (both
//! Darcy or both Fanning: only their ratio is used; the caller computes them, for example
//! with a friction factor crate). The two-phase gradient is `phi_lo^2 * dp_liquid_only`.
//!
//! Inputs, in the order of the arguments (`crate::error`): `friedel_multiplier`:
//! `check_fraction("x", x, false)`, then `check_positive` of `"sigma"`, `"mass_flux"`,
//! `"diameter"`, `"f_liquid_only"`, `"f_gas_only"`, `"g"`; the Froude and Weber numbers:
//! `check_non_negative("mass_flux", ..)`, then `check_positive` of the other three. Each
//! result goes through `crate::error::value`.
//!
//! Method (design point C7 of `PLAN.md`), with `w = 1 - x`, `r = rho_l / rho_g` and
//! `rho_h = crate::basic::homogeneous_density(x, phases)?`:
//!
//! ```text
//! E   = w * w + x * x * (r * (f_gas_only / f_liquid_only))
//! F   = x.powf(0.78) * w.powf(0.224)
//! H   = r.powf(0.91) * (mu_g / mu_l).powf(0.19) * ((mu_l - mu_g) / mu_l).powf(0.7)
//! Fr  = v * v / (g * diameter)        with v = mass_flux / density   (density = rho_h)
//! We  = mass_flux * (mass_flux / density) * diameter / sigma         (density = rho_h)
//! phi_lo^2 = E + 3.24 * F * H / (Fr.powf(0.045) * We.powf(0.035))
//! ```
//!
//! The factor `1 - mu_g / mu_l` of the published form is computed as `(mu_l - mu_g) / mu_l`
//! (exact subtraction when the viscosities are near; `tests/replay_guard.rs` proves that the
//! fixture rows reject the published form). `Phases` has `mu_g <= mu_l`, so `H >= 0`. The
//! coefficients are the commonly quoted ones; `fluids` 1.3.1 gives values about 0.3 % away
//! for its `Friedel` function (its source was not read; `PLAN.md` design point C8): route X of
//! this module is numpy of the form above.
