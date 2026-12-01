//! Gas-liquid two-phase flow in pipes for `f32` and `f64`: void fraction, two-phase
//! multipliers and pressure gradients.
//!
//! The homogeneous model (void fraction, density, `McAdams` viscosity); the void fraction from a
//! slip ratio and by the correlations of Zivi, Chisholm, Smith, Armand and
//! Lockhart-Martinelli; the drift-flux model and the correlation of Rouhani and Axelsson; the
//! Lockhart-Martinelli method with Chisholm's constant; Friedel's multiplier; the gradient of
//! Muller-Steinhagen and Heck; and the quantities of the separated-flow model. Every function
//! returns a value or an [`Error`]. The functions are generic over the sealed trait
//! [`Float`]. The properties of the two phases are inputs: a [`Phases`] value, checked once.
//!
//! The crate is unit-neutral: give the inputs of one call in one consistent set of units
//! (for example SI: kg/m^3, Pa s, kg/(m^2 s), m, N/m, m/s^2, Pa/m, J/kg). Qualities, void
//! fractions, slip ratios, multipliers and the Martinelli parameter have no unit.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the module [`basic`] is written. Each other function module holds the description
//! of the functions that a row writes; functions are called by their module path, for
//! example `ricemath_fluid_twophase::basic::homogeneous_void_fraction`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_fluid_twophase::{Phases, homogeneous_density, homogeneous_void_fraction};
//! // Water and air: the gas is 1000 times lighter.
//! let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
//! let alpha = homogeneous_void_fraction(0.01, p).unwrap();
//! assert!((alpha - 10.0 / 10.99).abs() < 1e-15);
//! assert_eq!(homogeneous_density(1.0, p), Ok(1.0));
//! ```
//! Public functions and correlation constants are also available at the crate root:
//!
//! ```
//! use ricemath_fluid_twophase::{
//!     smith_void_fraction, rouhani_axelsson_void_fraction, lockhart_martinelli_gradient,
//!     CHISHOLM_C_TT, friedel_multiplier, muller_steinhagen_heck_gradient,
//!     momentum_density, slip_ratio, equilibrium_quality, Phases,
//! };
//! let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
//! assert_eq!(smith_void_fraction(0.0, phases), Ok(0.0));
//! assert_eq!(rouhani_axelsson_void_fraction(0.0, phases, 0.07, 300.0, 9.81), Ok(0.0));
//! assert_eq!(lockhart_martinelli_gradient(1.0, 1.0, CHISHOLM_C_TT), Ok(22.0));
//! assert_eq!(friedel_multiplier(0.0, phases, 0.07, 300.0, 0.05, 0.02, 0.02, 9.81), Ok(1.0));
//! assert_eq!(muller_steinhagen_heck_gradient(0.0, 100.0, 200.0), Ok(100.0));
//! assert_eq!(momentum_density(0.0, 0.0, phases), Ok(1000.0));
//! assert_eq!(slip_ratio(0.5, 0.5, phases), Ok(1000.0));
//! assert_eq!(equilibrium_quality(200.0, 100.0, 300.0), Ok(0.5));
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;
mod phases;

pub mod basic;
pub mod chisholm;
pub mod flow;
pub mod friedel;
pub mod gradient;
pub mod separated;
pub mod void_drift;
pub mod void_slip;

pub use error::Error;
pub use float::Float;
pub use phases::Phases;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the items that the other rows wrote.
pub use basic::{
    homogeneous_density, homogeneous_void_fraction, lockhart_martinelli_xtt, mcadams_viscosity,
    slip_void_fraction,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
