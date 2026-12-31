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
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios
//! ([`ExactNumber`]).
//!
//! All 47 functions and the correlation constants are available both at the crate root and in
//! their public modules. The validation report in `docs/validation-report.json` records fixture
//! replay results for every function in both precisions.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//! The crate has two dependencies: `libm` (elementary functions) and `ricemath-core` (the shared
//! `Float` trait and measured-value types).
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
//! assert!(momentum_density(0.5, 0.5, phases).unwrap() > 1.0);
//! assert_eq!(slip_ratio(0.5, 0.5, phases), Ok(1000.0));
//! assert_eq!(equilibrium_quality(200.0, 100.0, 300.0), Ok(0.5));
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

mod error;
mod float;
mod number;
mod phases;

pub mod basic;
pub mod batch;
pub mod boiling_condensation;
pub mod chisholm;
pub mod critical_fittings;
pub mod flow;
pub mod friedel;
pub mod gradient;
pub mod separated;
pub mod uncertain;
pub mod void_drift;
pub mod void_slip;

pub use batch::{
    BatchError, batch_kernel, homogeneous_density_batch, homogeneous_void_fraction_batch,
    mcadams_viscosity_batch, slip_void_fraction_batch,
};
pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use phases::Phases;

// Root-level re-exports of the functions and correlation constants.
pub use basic::{
    homogeneous_density, homogeneous_void_fraction, lockhart_martinelli_xtt, mcadams_viscosity,
    slip_void_fraction,
};

pub use chisholm::{
    CHISHOLM_C_TT, CHISHOLM_C_TV, CHISHOLM_C_VT, CHISHOLM_C_VV, chisholm_b_coefficient,
    chisholm_b_gradient, chisholm_b_multiplier, chisholm_gas_multiplier,
    chisholm_liquid_multiplier, lockhart_martinelli_gradient, martinelli_parameter,
};
pub use flow::{
    drift_flux_quality, equilibrium_quality, slip_quality, slip_ratio, superficial_gas_velocity,
    superficial_liquid_velocity, total_superficial_velocity,
};
pub use friedel::{friedel_multiplier, two_phase_froude_number, two_phase_weber_number};
pub use gradient::{
    friction_gradient, gronnerud_gradient, gronnerud_multiplier, muller_steinhagen_heck_gradient,
};
pub use separated::{
    acceleration_pressure_change, gas_velocity, homogeneous_acceleration_pressure_change,
    hydrostatic_gradient, liquid_velocity, momentum_density, void_weighted_density,
};
pub use void_drift::{
    dix_void_fraction, drift_flux_void_fraction, gregory_scott_void_fraction,
    nicklin_wilkes_davidson_void_fraction, rouhani_axelsson_2_void_fraction,
    rouhani_axelsson_void_fraction,
};
pub use void_slip::{
    SMITH_K, armand_void_fraction, baroczy_void_fraction, chisholm_void_fraction,
    fauske_void_fraction, huq_loth_void_fraction, lockhart_martinelli_void_fraction,
    smith_void_fraction, zivi_void_fraction,
};

// Generated number forms follow the exports of their plain functions.
pub use basic::{
    homogeneous_density_ratio, homogeneous_void_fraction_ratio, lockhart_martinelli_xtt_ratio,
    mcadams_viscosity_ratio, slip_void_fraction_ratio,
};
pub use boiling_condensation::{
    chen_enhancement_factor_ratio, chen_suppression_factor_ratio, cooper_pool_boiling_htc_ratio,
    nusselt_vertical_condensation_htc_ratio, shah_condensation_htc_ratio,
    thom_boiling_superheat_ratio, thom_void_fraction_ratio,
};
pub use chisholm::{
    chisholm_b_coefficient_ratio, chisholm_b_gradient_ratio, chisholm_b_multiplier_ratio,
    chisholm_gas_multiplier_ratio, chisholm_liquid_multiplier_ratio,
    lockhart_martinelli_gradient_ratio, martinelli_parameter_ratio,
};
pub use critical_fittings::{
    critical_mass_flux_leung_ratio, critical_pressure_ratio_leung_ratio,
    critical_slip_ratio_fauske_ratio, critical_slip_ratio_moody_ratio,
    fitting_multiplier_chisholm_ratio, fitting_multiplier_homogeneous_ratio,
};
pub use flow::{
    drift_flux_quality_ratio, equilibrium_quality_ratio, slip_quality_ratio, slip_ratio_ratio,
    superficial_gas_velocity_ratio, superficial_liquid_velocity_ratio,
    total_superficial_velocity_ratio,
};
pub use friedel::{
    friedel_multiplier_ratio, two_phase_froude_number_ratio, two_phase_weber_number_ratio,
};
pub use gradient::{friction_gradient_ratio, muller_steinhagen_heck_gradient_ratio};
pub use separated::{
    acceleration_pressure_change_ratio, gas_velocity_ratio,
    homogeneous_acceleration_pressure_change_ratio, hydrostatic_gradient_ratio,
    liquid_velocity_ratio, momentum_density_ratio, void_weighted_density_ratio,
};
pub use void_drift::{
    dix_void_fraction_ratio, drift_flux_void_fraction_ratio, gregory_scott_void_fraction_ratio,
    nicklin_wilkes_davidson_void_fraction_ratio, rouhani_axelsson_2_void_fraction_ratio,
    rouhani_axelsson_void_fraction_ratio,
};
pub use void_slip::{
    armand_void_fraction_ratio, baroczy_void_fraction_ratio, chisholm_void_fraction_ratio,
    fauske_void_fraction_ratio, huq_loth_void_fraction_ratio,
    lockhart_martinelli_void_fraction_ratio, smith_void_fraction_ratio, zivi_void_fraction_ratio,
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
