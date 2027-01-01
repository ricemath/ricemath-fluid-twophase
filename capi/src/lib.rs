//! Thin C boundary: no formulas of its own, allocation, or persistent state.
//! Status is kind + 256 * (argument position + 1), or kind without a named input.
//! Pointers are checked in argument order; output is written once only on success.
//! With std, a caught panic returns the panic status.
#![cfg_attr(not(feature = "std"), no_std)]
// Hosted C artifacts need a panic runtime even when core calculations use no_std.
#[cfg(all(not(feature = "std"), not(target_os = "none")))]
extern crate std;
use core::ffi::c_char;
use ricemath_fluid_twophase::{Error, Float, Phases};
pub mod measured;
mod number;
mod number_forms;
pub use number::RmRatio;
pub use number_forms::*;
pub mod uncertain;
// Core functions return errors and do not panic; the last Rust artifact in firmware holds the handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_FLUIDTWOPHASE_OK: i32 = 0;
/// Core `Error::InvalidInput`.
pub const RM_FLUIDTWOPHASE_INVALID_INPUT: i32 = 1;
/// Core `Error::NoValue`.
pub const RM_FLUIDTWOPHASE_NO_VALUE: i32 = 2;
/// A required pointer is null.
pub const RM_FLUIDTWOPHASE_NULL_POINTER: i32 = 3;
/// A panic was caught.
pub const RM_FLUIDTWOPHASE_PANIC: i32 = 4;
/// An unrecognized core error variant.
pub const RM_FLUIDTWOPHASE_UNKNOWN_ERROR: i32 = 5;
/// Core coefficient `CHISHOLM_C_TT`.
pub const RM_FLUIDTWOPHASE_CHISHOLM_C_TT: f64 = ricemath_fluid_twophase::CHISHOLM_C_TT;
/// Core coefficient `CHISHOLM_C_VT`.
pub const RM_FLUIDTWOPHASE_CHISHOLM_C_VT: f64 = ricemath_fluid_twophase::CHISHOLM_C_VT;
/// Core coefficient `CHISHOLM_C_TV`.
pub const RM_FLUIDTWOPHASE_CHISHOLM_C_TV: f64 = ricemath_fluid_twophase::CHISHOLM_C_TV;
/// Core coefficient `CHISHOLM_C_VV`.
pub const RM_FLUIDTWOPHASE_CHISHOLM_C_VV: f64 = ricemath_fluid_twophase::CHISHOLM_C_VV;
/// Core coefficient `SMITH_K`.
pub const RM_FLUIDTWOPHASE_SMITH_K: f64 = ricemath_fluid_twophase::SMITH_K;
/// Marks `expected` as valid.
pub const RM_FLUIDTWOPHASE_DETAIL_EXPECTED: u32 = 1;
/// Marks `found` as valid.
pub const RM_FLUIDTWOPHASE_DETAIL_FOUND: u32 = 2;
/// Marks `index` as valid.
pub const RM_FLUIDTWOPHASE_DETAIL_INDEX: u32 = 4;
/// Marks `expected_value` as valid.
pub const RM_FLUIDTWOPHASE_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Marks `found_value` as valid.
pub const RM_FLUIDTWOPHASE_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error details shared by both floating point precisions.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFluidtwophaseErrorDetail {
    /// Encoded status, or zero on success.
    pub code: i32,
    /// Validity bits for numeric fields; currently always zero.
    pub set: u32,
    /// Expected count, valid only with its bit set; otherwise zero.
    pub expected: u64,
    /// Found count, valid only with its bit set; otherwise zero.
    pub found: u64,
    /// Failing index, valid only with its bit set; otherwise zero.
    pub index: u64,
    /// Expected value, valid only with its bit set; otherwise zero.
    pub expected_value: f64,
    /// Found value, valid only with its bit set; otherwise zero.
    pub found_value: f64,
    /// Core field name as NUL-terminated UTF-8, zero padded.
    pub field: [c_char; 32],
    /// Reason as NUL-terminated UTF-8, zero padded.
    pub reason: [c_char; 128],
}
const EMPTY_DETAIL: RmFluidtwophaseErrorDetail = RmFluidtwophaseErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};
/// Compact error carried between computation and the C boundary.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
/// Preserves the core field name while encoding the C argument position.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}
fn text_of<const N: usize>(text: &str) -> [c_char; N] {
    let mut bytes = [0; N];
    let mut end = text.len().min(N.saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (slot, byte) in bytes
        .iter_mut()
        .zip(text.get(..end).unwrap_or_default().bytes())
    {
        *slot = c_char::from_ne_bytes([byte]);
    }
    bytes
}
impl Fault {
    /// Builds zero-padded details, truncating text only at UTF-8 boundaries.
    #[must_use]
    pub fn detail(&self) -> RmFluidtwophaseErrorDetail {
        RmFluidtwophaseErrorDetail {
            code: self.code,
            field: text_of(self.field),
            reason: text_of(self.reason),
            ..EMPTY_DETAIL
        }
    }
}
// Called only at the C boundary with the export's caller-guaranteed detail pointer.
fn finish(result: Result<(), Fault>, detail: *mut RmFluidtwophaseErrorDetail) -> i32 {
    let value = result.err().map_or(EMPTY_DETAIL, |fault| fault.detail());
    if !detail.is_null() {
        // SAFETY: the caller guarantees aligned writable storage disjoint from other arguments.
        unsafe {
            detail.write(value);
        }
    }
    value.code
}
/// Plain phase properties in a consistent unit system (SI: kg/m³ and Pa s).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFluidtwophasePhases<T> {
    /// Liquid density.
    pub rho_liquid: T,
    /// Gas density.
    pub rho_gas: T,
    /// Liquid dynamic viscosity.
    pub mu_liquid: T,
    /// Gas dynamic viscosity.
    pub mu_gas: T,
}
/// Validates plain phase properties.
/// # Errors
/// Returns the first error from `Phases::new`.
pub fn build_phases<T: Float>(p: &RmFluidtwophasePhases<T>) -> Result<Phases<T>, Error> {
    Phases::new(p.rho_liquid, p.rho_gas, p.mu_liquid, p.mu_gas)
}
/// Copies checked properties into their C representation.
#[must_use]
pub fn phases_of<T: Float>(p: Phases<T>) -> RmFluidtwophasePhases<T> {
    RmFluidtwophasePhases {
        rho_liquid: p.rho_liquid(),
        rho_gas: p.rho_gas(),
        mu_liquid: p.mu_liquid(),
        mu_gas: p.mu_gas(),
    }
}
/// Encodes a core error with its argument position, grouping phase field names.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let mut position = 256;
            for input in inputs {
                if input == name
                    || (*input == "phases"
                        && matches!(*name, "rho_liquid" | "rho_gas" | "mu_liquid" | "mu_gas"))
                {
                    return RM_FLUIDTWOPHASE_INVALID_INPUT + position;
                }
                position += 256;
            }
            RM_FLUIDTWOPHASE_INVALID_INPUT
        }
        Error::NoValue { .. } => RM_FLUIDTWOPHASE_NO_VALUE,
        _ => RM_FLUIDTWOPHASE_UNKNOWN_ERROR,
    }
}
fn run<R>(
    pointers: &[(bool, i32, &'static str)],
    inputs: &[&str],
    compute: impl FnOnce() -> Result<R, Error>,
    write: impl FnOnce(R),
) -> Result<(), Fault> {
    for &(null, position, field) in pointers {
        if null {
            return Err(Fault {
                code: RM_FLUIDTWOPHASE_NULL_POINTER + 256 * (position + 1),
                field,
                reason: "the pointer is null",
            });
        }
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(compute)) else {
        return Err(Fault {
            code: RM_FLUIDTWOPHASE_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = compute();
    match result {
        Ok(value) => {
            write(value);
            Ok(())
        }
        Err(e) => Err(fault_of(&e, inputs)),
    }
}
macro_rules! scalars {
    (@count $($a:ident),*) => { 0 $(+ { let _ = stringify!($a); 1 })* };
    ($doc:literal, $wide:ident, $small:ident, $core:path, $($a:ident),* ) => {
        scalars!(@emit $doc, $wide, f64, ($($a: f64,)*), [$($a),*], [], || $core($($a),*));
        scalars!(@emit $doc, $small, f32, ($($a: f32,)*), [$($a),*], [], || $core($($a),*));
    };
    (@emit $doc:literal, $name:ident, $t:ty, ($($args:tt)*), [$($input:ident),*], [$($pointer:expr),*], $compute:expr) => {
        #[doc = $doc]
        /// # Safety
        /// Nonnull pointers must be aligned and valid for their types for this call.
        /// Output must be writable. Null pointers return a status without access.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does
        /// not overlap another argument. Overlap is not checked. One struct per call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($args)* out: *mut $t, detail: *mut RmFluidtwophaseErrorDetail) -> i32 {
            let inputs = &[$(stringify!($input)),*];
            let result = run(&[$($pointer,)* (out.is_null(), scalars!(@count $($input),*), "out")], inputs, $compute, |value| {
                // SAFETY: run checked out for null; the caller guarantees writable alignment.
                unsafe { *out = value; }
            });
            finish(result, detail)
        }
    };
}
macro_rules! with_phases {
    ($doc:literal, $wide:ident, $small:ident, $core:path, [$($before:ident),*], [$($after:ident),*]) => {
        with_phases!(@one $doc, $wide, f64, $core, [$($before),*], [$($after),*]);
        with_phases!(@one $doc, $small, f32, $core, [$($before),*], [$($after),*]);
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path, [$($before:ident),*], [$($after:ident),*]) => {
        scalars!(@emit $doc, $name, $t, ($($before: $t,)* phases: *const RmFluidtwophasePhases<$t>, $($after: $t,)*),
            [$($before,)* phases $(,$after)*], [(phases.is_null(), scalars!(@count $($before),*), "phases")], || {
                // SAFETY: run checked phases for null; caller guarantees readable alignment.
                let p = unsafe { *phases };
                $core($($before,)* build_phases(&p)? $(,$after)*)
            });
    };
}
/// Validates phase properties (SI: kg/m³, Pa s).
/// # Safety
/// Nonnull out must be aligned and writable for one phase struct.
/// `detail` is null, or aligned and valid for a write of one struct, and it does
/// not overlap another argument. Overlap is not checked. One struct per call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fluidtwophase_phases_new(
    rho_liquid: f64,
    rho_gas: f64,
    mu_liquid: f64,
    mu_gas: f64,
    out: *mut RmFluidtwophasePhases<f64>,
    detail: *mut RmFluidtwophaseErrorDetail,
) -> i32 {
    let result = run(
        &[(out.is_null(), 4, "out")],
        &["rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        || Phases::new(rho_liquid, rho_gas, mu_liquid, mu_gas).map(phases_of),
        |value| {
            // SAFETY: run checked out for null; caller guarantees writable alignment.
            unsafe {
                *out = value;
            }
        },
    );
    finish(result, detail)
}
/// Validates phase properties (SI: kg/m³, Pa s).
/// # Safety
/// Nonnull out must be aligned and writable for one phase struct.
/// `detail` is null, or aligned and valid for a write of one struct, and it does
/// not overlap another argument. Overlap is not checked. One struct per call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fluidtwophase_phases_new_f32(
    rho_liquid: f32,
    rho_gas: f32,
    mu_liquid: f32,
    mu_gas: f32,
    out: *mut RmFluidtwophasePhases<f32>,
    detail: *mut RmFluidtwophaseErrorDetail,
) -> i32 {
    let result = run(
        &[(out.is_null(), 4, "out")],
        &["rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        || Phases::new(rho_liquid, rho_gas, mu_liquid, mu_gas).map(phases_of),
        |value| {
            // SAFETY: run checked out for null; caller guarantees writable alignment.
            unsafe {
                *out = value;
            }
        },
    );
    finish(result, detail)
}
#[rustfmt::skip]
with_phases!("Void fraction (dimensionless).", rm_fluidtwophase_homogeneous_void_fraction, rm_fluidtwophase_homogeneous_void_fraction_f32, ricemath_fluid_twophase::homogeneous_void_fraction, [x], []);
#[rustfmt::skip]
with_phases!("Mixture density (SI: kg/m³).", rm_fluidtwophase_homogeneous_density, rm_fluidtwophase_homogeneous_density_f32, ricemath_fluid_twophase::homogeneous_density, [x], []);
#[rustfmt::skip]
with_phases!("Mixture dynamic viscosity (SI: Pa s).", rm_fluidtwophase_mcadams_viscosity, rm_fluidtwophase_mcadams_viscosity_f32, ricemath_fluid_twophase::mcadams_viscosity, [x], []);
#[rustfmt::skip]
with_phases!("Martinelli parameter (dimensionless).", rm_fluidtwophase_lockhart_martinelli_xtt, rm_fluidtwophase_lockhart_martinelli_xtt_f32, ricemath_fluid_twophase::lockhart_martinelli_xtt, [x], []);
#[rustfmt::skip]
with_phases!("Void fraction for a slip ratio (dimensionless).", rm_fluidtwophase_slip_void_fraction, rm_fluidtwophase_slip_void_fraction_f32, ricemath_fluid_twophase::slip_void_fraction, [x], [slip]);
#[rustfmt::skip]
with_phases!("Zivi void fraction (dimensionless).", rm_fluidtwophase_zivi_void_fraction, rm_fluidtwophase_zivi_void_fraction_f32, ricemath_fluid_twophase::zivi_void_fraction, [x], []);
#[rustfmt::skip]
with_phases!("Chisholm void fraction (dimensionless).", rm_fluidtwophase_chisholm_void_fraction, rm_fluidtwophase_chisholm_void_fraction_f32, ricemath_fluid_twophase::chisholm_void_fraction, [x], []);
#[rustfmt::skip]
with_phases!("Smith void fraction (dimensionless).", rm_fluidtwophase_smith_void_fraction, rm_fluidtwophase_smith_void_fraction_f32, ricemath_fluid_twophase::smith_void_fraction, [x], []);
#[rustfmt::skip]
with_phases!("Armand void fraction (dimensionless).", rm_fluidtwophase_armand_void_fraction, rm_fluidtwophase_armand_void_fraction_f32, ricemath_fluid_twophase::armand_void_fraction, [x], []);
#[rustfmt::skip]
with_phases!("Lockhart-Martinelli void fraction (dimensionless).", rm_fluidtwophase_lockhart_martinelli_void_fraction, rm_fluidtwophase_lockhart_martinelli_void_fraction_f32, ricemath_fluid_twophase::lockhart_martinelli_void_fraction, [x], []);
#[rustfmt::skip]
scalars!("Martinelli parameter (dimensionless).", rm_fluidtwophase_martinelli_parameter, rm_fluidtwophase_martinelli_parameter_f32, ricemath_fluid_twophase::chisholm::martinelli_parameter, dp_liquid, dp_gas);
#[rustfmt::skip]
scalars!("Liquid two-phase multiplier (dimensionless).", rm_fluidtwophase_chisholm_liquid_multiplier, rm_fluidtwophase_chisholm_liquid_multiplier_f32, ricemath_fluid_twophase::chisholm::chisholm_liquid_multiplier, martinelli, c);
#[rustfmt::skip]
scalars!("Gas two-phase multiplier (dimensionless).", rm_fluidtwophase_chisholm_gas_multiplier, rm_fluidtwophase_chisholm_gas_multiplier_f32, ricemath_fluid_twophase::chisholm::chisholm_gas_multiplier, martinelli, c);
#[rustfmt::skip]
scalars!("Lockhart-Martinelli frictional gradient (SI: Pa/m).", rm_fluidtwophase_lockhart_martinelli_gradient, rm_fluidtwophase_lockhart_martinelli_gradient_f32, ricemath_fluid_twophase::chisholm::lockhart_martinelli_gradient, dp_liquid, dp_gas, c);
#[rustfmt::skip]
scalars!("Equilibrium quality (dimensionless).", rm_fluidtwophase_equilibrium_quality, rm_fluidtwophase_equilibrium_quality_f32, ricemath_fluid_twophase::flow::equilibrium_quality, enthalpy, h_liquid, h_gas);
#[rustfmt::skip]
scalars!("Mixture Froude number (dimensionless).", rm_fluidtwophase_two_phase_froude_number, rm_fluidtwophase_two_phase_froude_number_f32, ricemath_fluid_twophase::friedel::two_phase_froude_number, mass_flux, density, diameter, g);
#[rustfmt::skip]
scalars!("Mixture Weber number (dimensionless).", rm_fluidtwophase_two_phase_weber_number, rm_fluidtwophase_two_phase_weber_number_f32, ricemath_fluid_twophase::friedel::two_phase_weber_number, mass_flux, density, diameter, sigma);
#[rustfmt::skip]
scalars!("Single-phase frictional gradient (SI: Pa/m).", rm_fluidtwophase_friction_gradient, rm_fluidtwophase_friction_gradient_f32, ricemath_fluid_twophase::gradient::friction_gradient, darcy_f, mass_flux, diameter, density);
#[rustfmt::skip]
scalars!("Muller-Steinhagen-Heck frictional gradient (SI: Pa/m).", rm_fluidtwophase_muller_steinhagen_heck_gradient, rm_fluidtwophase_muller_steinhagen_heck_gradient_f32, ricemath_fluid_twophase::gradient::muller_steinhagen_heck_gradient, x, dp_liquid_only, dp_gas_only);
#[rustfmt::skip]
with_phases!("Superficial gas velocity (SI: m/s).", rm_fluidtwophase_superficial_gas_velocity, rm_fluidtwophase_superficial_gas_velocity_f32, ricemath_fluid_twophase::flow::superficial_gas_velocity, [x], [mass_flux]);
#[rustfmt::skip]
with_phases!("Superficial liquid velocity (SI: m/s).", rm_fluidtwophase_superficial_liquid_velocity, rm_fluidtwophase_superficial_liquid_velocity_f32, ricemath_fluid_twophase::flow::superficial_liquid_velocity, [x], [mass_flux]);
#[rustfmt::skip]
with_phases!("Quality from void fraction and slip (dimensionless).", rm_fluidtwophase_slip_quality, rm_fluidtwophase_slip_quality_f32, ricemath_fluid_twophase::flow::slip_quality, [alpha], [slip]);
#[rustfmt::skip]
with_phases!("Slip ratio (dimensionless).", rm_fluidtwophase_slip_ratio, rm_fluidtwophase_slip_ratio_f32, ricemath_fluid_twophase::flow::slip_ratio, [x, alpha], []);
#[rustfmt::skip]
with_phases!("Friedel liquid-only multiplier (dimensionless).", rm_fluidtwophase_friedel_multiplier, rm_fluidtwophase_friedel_multiplier_f32, ricemath_fluid_twophase::friedel::friedel_multiplier, [x], [sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g]);
#[rustfmt::skip]
with_phases!("Void-weighted density (SI: kg/m³).", rm_fluidtwophase_void_weighted_density, rm_fluidtwophase_void_weighted_density_f32, ricemath_fluid_twophase::separated::void_weighted_density, [alpha], []);
#[rustfmt::skip]
with_phases!("Momentum density (SI: kg/m³).", rm_fluidtwophase_momentum_density, rm_fluidtwophase_momentum_density_f32, ricemath_fluid_twophase::separated::momentum_density, [x, alpha], []);
#[rustfmt::skip]
with_phases!("Hydrostatic pressure gradient (SI: Pa/m).", rm_fluidtwophase_hydrostatic_gradient, rm_fluidtwophase_hydrostatic_gradient_f32, ricemath_fluid_twophase::separated::hydrostatic_gradient, [alpha], [g, sin_angle]);
#[rustfmt::skip]
with_phases!("True gas velocity (SI: m/s).", rm_fluidtwophase_gas_velocity, rm_fluidtwophase_gas_velocity_f32, ricemath_fluid_twophase::separated::gas_velocity, [x, alpha], [mass_flux]);
#[rustfmt::skip]
with_phases!("True liquid velocity (SI: m/s).", rm_fluidtwophase_liquid_velocity, rm_fluidtwophase_liquid_velocity_f32, ricemath_fluid_twophase::separated::liquid_velocity, [x, alpha], [mass_flux]);
#[rustfmt::skip]
with_phases!("Drift-flux void fraction (dimensionless).", rm_fluidtwophase_drift_flux_void_fraction, rm_fluidtwophase_drift_flux_void_fraction_f32, ricemath_fluid_twophase::void_drift::drift_flux_void_fraction, [x], [mass_flux, c0, drift_velocity]);
#[rustfmt::skip]
with_phases!("Rouhani-Axelsson void fraction (dimensionless).", rm_fluidtwophase_rouhani_axelsson_void_fraction, rm_fluidtwophase_rouhani_axelsson_void_fraction_f32, ricemath_fluid_twophase::void_drift::rouhani_axelsson_void_fraction, [x], [sigma, mass_flux, g]);
#[rustfmt::skip]
scalars!("Chisholm B coefficient (dimensionless).", rm_fluidtwophase_chisholm_b_coefficient, rm_fluidtwophase_chisholm_b_coefficient_f32, ricemath_fluid_twophase::chisholm::chisholm_b_coefficient, gamma, mass_flux);
#[rustfmt::skip]
scalars!("Chisholm B two-phase multiplier (dimensionless).", rm_fluidtwophase_chisholm_b_multiplier, rm_fluidtwophase_chisholm_b_multiplier_f32, ricemath_fluid_twophase::chisholm::chisholm_b_multiplier, x, dp_liquid_only, dp_gas_only, mass_flux);
#[rustfmt::skip]
scalars!("Chisholm B frictional gradient (SI: Pa/m).", rm_fluidtwophase_chisholm_b_gradient, rm_fluidtwophase_chisholm_b_gradient_f32, ricemath_fluid_twophase::chisholm::chisholm_b_gradient, x, dp_liquid_only, dp_gas_only, mass_flux);
#[rustfmt::skip]
with_phases!("Quality from a drift-flux void fraction (dimensionless).", rm_fluidtwophase_drift_flux_quality, rm_fluidtwophase_drift_flux_quality_f32, ricemath_fluid_twophase::flow::drift_flux_quality, [alpha], [mass_flux, c0, drift_velocity]);
#[rustfmt::skip]
with_phases!("Total superficial velocity (SI: m/s).", rm_fluidtwophase_total_superficial_velocity, rm_fluidtwophase_total_superficial_velocity_f32, ricemath_fluid_twophase::flow::total_superficial_velocity, [x], [mass_flux]);
#[rustfmt::skip]
scalars!("Thom void fraction (dimensionless).", rm_fluidtwophase_thom_void_fraction, rm_fluidtwophase_thom_void_fraction_f32, ricemath_fluid_twophase::boiling_condensation::thom_void_fraction, x, gamma);
#[rustfmt::skip]
scalars!("Thom boiling superheat (SI: K).", rm_fluidtwophase_thom_boiling_superheat, rm_fluidtwophase_thom_boiling_superheat_f32, ricemath_fluid_twophase::boiling_condensation::thom_boiling_superheat, heat_flux, pressure);
#[rustfmt::skip]
scalars!("Cooper pool boiling coefficient (SI: W/m²/K).", rm_fluidtwophase_cooper_pool_boiling_htc, rm_fluidtwophase_cooper_pool_boiling_htc_f32, ricemath_fluid_twophase::boiling_condensation::cooper_pool_boiling_htc, p_r, roughness_um, molar_mass, heat_flux);
#[rustfmt::skip]
scalars!("Chen enhancement factor (dimensionless).", rm_fluidtwophase_chen_enhancement_factor, rm_fluidtwophase_chen_enhancement_factor_f32, ricemath_fluid_twophase::boiling_condensation::chen_enhancement_factor, x_tt);
#[rustfmt::skip]
scalars!("Chen suppression factor (dimensionless).", rm_fluidtwophase_chen_suppression_factor, rm_fluidtwophase_chen_suppression_factor_f32, ricemath_fluid_twophase::boiling_condensation::chen_suppression_factor, re_tp);
#[rustfmt::skip]
scalars!("Nusselt vertical condensation coefficient (SI: W/m²/K).", rm_fluidtwophase_nusselt_vertical_condensation_htc, rm_fluidtwophase_nusselt_vertical_condensation_htc_f32, ricemath_fluid_twophase::boiling_condensation::nusselt_vertical_condensation_htc, rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t);
#[rustfmt::skip]
scalars!("Shah condensation coefficient (SI: W/m²/K).", rm_fluidtwophase_shah_condensation_htc, rm_fluidtwophase_shah_condensation_htc_f32, ricemath_fluid_twophase::boiling_condensation::shah_condensation_htc, h_liquid, x, p_r);
#[rustfmt::skip]
scalars!("Leung critical pressure ratio (dimensionless).", rm_fluidtwophase_critical_pressure_ratio_leung, rm_fluidtwophase_critical_pressure_ratio_leung_f32, ricemath_fluid_twophase::critical_fittings::critical_pressure_ratio_leung, w);
#[rustfmt::skip]
scalars!("Leung critical mass flux (SI: kg/m²/s).", rm_fluidtwophase_critical_mass_flux_leung, rm_fluidtwophase_critical_mass_flux_leung_f32, ricemath_fluid_twophase::critical_fittings::critical_mass_flux_leung, w, p0, rho0);
#[rustfmt::skip]
scalars!("Fauske critical slip ratio (dimensionless).", rm_fluidtwophase_critical_slip_ratio_fauske, rm_fluidtwophase_critical_slip_ratio_fauske_f32, ricemath_fluid_twophase::critical_fittings::critical_slip_ratio_fauske, rho_liquid, rho_gas);
#[rustfmt::skip]
scalars!("Moody critical slip ratio (dimensionless).", rm_fluidtwophase_critical_slip_ratio_moody, rm_fluidtwophase_critical_slip_ratio_moody_f32, ricemath_fluid_twophase::critical_fittings::critical_slip_ratio_moody, rho_liquid, rho_gas);
#[rustfmt::skip]
scalars!("Homogeneous fitting multiplier (dimensionless).", rm_fluidtwophase_fitting_multiplier_homogeneous, rm_fluidtwophase_fitting_multiplier_homogeneous_f32, ricemath_fluid_twophase::critical_fittings::fitting_multiplier_homogeneous, x, rho_liquid, rho_gas);
#[rustfmt::skip]
scalars!("Chisholm fitting multiplier (dimensionless).", rm_fluidtwophase_fitting_multiplier_chisholm, rm_fluidtwophase_fitting_multiplier_chisholm_f32, ricemath_fluid_twophase::critical_fittings::fitting_multiplier_chisholm, x, rho_liquid, rho_gas, b);
/// Extracts the error kind from an encoded status.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns a static NUL-terminated name for an error kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_error_kind_name(code: i32) -> *const c_char {
    match rm_fluidtwophase_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"null_pointer",
        4 => c"panic",
        5 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Returns the core version as a static NUL-terminated string.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_version() -> *const c_char {
    static VERSION: [u8; ricemath_fluid_twophase::VERSION.len() + 1] = const {
        let mut result = [0; ricemath_fluid_twophase::VERSION.len() + 1];
        let mut source = ricemath_fluid_twophase::VERSION.as_bytes();
        let mut target: &mut [u8] = &mut result;
        while let (Some((byte, rest)), Some((slot, remaining))) =
            (source.split_first(), target.split_first_mut())
        {
            *slot = *byte;
            source = rest;
            target = remaining;
        }
        result
    };
    VERSION.as_ptr().cast()
}
macro_rules! two_states {
    ($doc:literal, $wide:ident, $small:ident, $core:path, [$($before:ident),*], [$($between:ident),*]) => {
        two_states!(@one $doc, $wide, f64, $core, [$($before),*], [$($between),*]);
        two_states!(@one $doc, $small, f32, $core, [$($before),*], [$($between),*]);
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path, [$($before:ident),*], [$($between:ident),*]) => {
        #[doc = $doc]
        /// # Safety
        /// Nonnull pointers must be aligned and valid for their types; outputs writable.
        /// Detail must not overlap other arguments. Null detail is allowed.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($before: $t,)* phases_in: *const RmFluidtwophasePhases<$t>, $($between: $t,)* phases_out: *const RmFluidtwophasePhases<$t>, out: *mut $t, detail: *mut RmFluidtwophaseErrorDetail) -> i32 {
            let inputs = &[$(stringify!($before),)* "phases_in", $(stringify!($between),)* "phases_out"];
            let first = scalars!(@count $($before),*);
            let second = first + 1 + scalars!(@count $($between),*);
            let result = (|| {
                run(&[(phases_in.is_null(), first, "phases_in"), (phases_out.is_null(), second, "phases_out"), (out.is_null(), second + 1, "out")], inputs, || Ok(()), |()| {})?;
                // SAFETY: run checked both pointers; the caller guarantees readable alignment.
                let (pin, pout) = unsafe { (*phases_in, *phases_out) };
                let mut checked_in = None;
                run(&[], &[$(stringify!($before),)* "phases"], || build_phases(&pin), |p| checked_in = Some(p))?;
                let mut checked_out = None;
                run(&[], &[$(stringify!($before),)* "phases_in", $(stringify!($between),)* "phases"], || build_phases(&pout), |p| checked_out = Some(p))?;
                run(&[], inputs, || $core($($before,)* checked_in.expect("validated inlet"), $($between,)* checked_out.expect("validated outlet")), |value| {
                    // SAFETY: run checked out; the caller guarantees writable alignment.
                    unsafe { *out = value; }
                })
            })();
            finish(result, detail)
        }
    };
}

#[rustfmt::skip]
with_phases!("Gronnerud multiplier (unitless).", rm_fluidtwophase_gronnerud_multiplier, rm_fluidtwophase_gronnerud_multiplier_f32, ricemath_fluid_twophase::gradient::gronnerud_multiplier, [x], [mass_flux, diameter, g]);
#[rustfmt::skip]
with_phases!("Gronnerud gradient (Pa/m).", rm_fluidtwophase_gronnerud_gradient, rm_fluidtwophase_gronnerud_gradient_f32, ricemath_fluid_twophase::gradient::gronnerud_gradient, [x], [dp_liquid_only, mass_flux, diameter, g]);
#[rustfmt::skip]
two_states!("Acceleration pressure change (Pa).", rm_fluidtwophase_acceleration_pressure_change, rm_fluidtwophase_acceleration_pressure_change_f32, ricemath_fluid_twophase::separated::acceleration_pressure_change, [mass_flux, x_in, alpha_in], [x_out, alpha_out]);
#[rustfmt::skip]
two_states!("Homogeneous acceleration pressure change (Pa).", rm_fluidtwophase_homogeneous_acceleration_pressure_change, rm_fluidtwophase_homogeneous_acceleration_pressure_change_f32, ricemath_fluid_twophase::separated::homogeneous_acceleration_pressure_change, [mass_flux, x_in], [x_out]);
#[rustfmt::skip]
with_phases!("Gregory scott void fraction (unitless).", rm_fluidtwophase_gregory_scott_void_fraction, rm_fluidtwophase_gregory_scott_void_fraction_f32, ricemath_fluid_twophase::void_drift::gregory_scott_void_fraction, [x], []);
#[rustfmt::skip]
with_phases!("Nicklin wilkes davidson void fraction (unitless).", rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction, rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_f32, ricemath_fluid_twophase::void_drift::nicklin_wilkes_davidson_void_fraction, [x], [mass_flux, diameter, g]);
#[rustfmt::skip]
with_phases!("Dix void fraction (unitless).", rm_fluidtwophase_dix_void_fraction, rm_fluidtwophase_dix_void_fraction_f32, ricemath_fluid_twophase::void_drift::dix_void_fraction, [x], [sigma, mass_flux, g]);
#[rustfmt::skip]
with_phases!("Rouhani axelsson 2 void fraction (unitless).", rm_fluidtwophase_rouhani_axelsson_2_void_fraction, rm_fluidtwophase_rouhani_axelsson_2_void_fraction_f32, ricemath_fluid_twophase::void_drift::rouhani_axelsson_2_void_fraction, [x], [sigma, mass_flux, diameter, g]);
#[rustfmt::skip]
with_phases!("Fauske void fraction (unitless).", rm_fluidtwophase_fauske_void_fraction, rm_fluidtwophase_fauske_void_fraction_f32, ricemath_fluid_twophase::void_slip::fauske_void_fraction, [x], []);
#[rustfmt::skip]
with_phases!("Huq loth void fraction (unitless).", rm_fluidtwophase_huq_loth_void_fraction, rm_fluidtwophase_huq_loth_void_fraction_f32, ricemath_fluid_twophase::void_slip::huq_loth_void_fraction, [x], []);
#[rustfmt::skip]
with_phases!("Baroczy void fraction (unitless).", rm_fluidtwophase_baroczy_void_fraction, rm_fluidtwophase_baroczy_void_fraction_f32, ricemath_fluid_twophase::void_slip::baroczy_void_fraction, [x], []);

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    macro_rules! remaining_precision {
        ($bits:ident, $errors:ident, $t:ty, $martin:ident, $slip:ident, $hydro:ident, $friedel:ident, $drift:ident, [$p:ident, $phases:ident, $x:ident, $alpha:ident, $mass_flux:ident, $diameter:ident, $sigma:ident, $g:ident, $sin_angle:ident, $dp_liquid:ident, $dp_gas:ident, $martinelli:ident, $c:ident, $enthalpy:ident],
            $(($export:ident, $rust:ident, [$($arg:expr),*], [$($core_arg:expr),*])),+ $(,)?) => {
            #[test]
            fn $bits() -> Result<(), Error> {
                for $p in [
                    RmFluidtwophasePhases::<$t> { rho_liquid: 958.35, rho_gas: 0.5975, mu_liquid: 2.82e-4, mu_gas: 1.227e-5 },
                    RmFluidtwophasePhases::<$t> { rho_liquid: 1000.0, rho_gas: 1.0, mu_liquid: 1e-3, mu_gas: 1e-5 },
                ] {
                    let $phases = build_phases(&$p)?;
                    for ($x, $alpha, $mass_flux, $diameter, $sigma, $g, $sin_angle, $dp_liquid, $dp_gas, $martinelli, $c, $enthalpy) in [
                        (0.3, 0.6, 500.0, 0.05, 0.0589, 9.80665, 1.0, 100.0, 400.0, 0.5, 20.0, 900.0),
                        (0.7, 0.8, 300.0, 0.02, 0.04, 9.8, -0.5, 200.0, 300.0, 2.0, 12.0, 1500.0),
                    ] {
                        let mut out: $t = -99.0;
                        $(
                            let expected: $t = ricemath_fluid_twophase::$rust($($core_arg),*)?;
                            // SAFETY: pointers refer to aligned live disjoint values; null detail is allowed.
                            assert_eq!(unsafe { $export($($arg,)* &raw mut out, ptr::null_mut()) }, 0);
                            assert_eq!(out.to_bits(), expected.to_bits(), stringify!($rust));
                        )+
                    }
                }
                Ok(())
            }
            #[test]
            fn $errors() {
                let $p: RmFluidtwophasePhases<$t> = RmFluidtwophasePhases { rho_liquid: 958.35, rho_gas: 0.5975, mu_liquid: 2.82e-4, mu_gas: 1.227e-5 };
                let q = RmFluidtwophasePhases { rho_liquid: 1000.0, rho_gas: 1.0, mu_liquid: 1e-3, mu_gas: 1e-5 };
                let bad = RmFluidtwophasePhases { rho_liquid: 1.0, rho_gas: 2.0, ..q };
                let marker: $t = -99.0;
                let mut out = marker;
                let mut d = seeded_detail();
                for with_detail in [true, false] {
                    let detail = if with_detail { &raw mut d } else { ptr::null_mut() };
                    d = seeded_detail();
                    // SAFETY: out and detail are valid disjoint values or null.
                    assert_eq!(unsafe { $martin(100.0, -1.0, &raw mut out, detail) }, 513);
                    assert_eq!(out.to_bits(), marker.to_bits());
                    if with_detail { check_detail(&d, 513, "dp_gas", "must be at least 0"); }
                    d = seeded_detail();
                    // SAFETY: p, out and detail are valid disjoint values or null.
                    assert_eq!(unsafe { $hydro(0.6, &raw const $p, 9.80665, 2.0, &raw mut out, detail) }, 1025);
                    assert_eq!(out.to_bits(), marker.to_bits());
                    if with_detail { check_detail(&d, 1025, "sin_angle", "outside its interval"); }
                    d = seeded_detail();
                    // SAFETY: bad, out and detail are valid disjoint values or null.
                    assert_eq!(unsafe { $slip(0.3, 0.6, &raw const bad, &raw mut out, detail) }, 769);
                    assert_eq!(out.to_bits(), marker.to_bits());
                    if with_detail { check_detail(&d, 769, "rho_gas", "must be less than rho_liquid"); }
                    d = seeded_detail();
                    // SAFETY: null output is supported; p and detail are valid and disjoint.
                    assert_eq!(unsafe { $friedel(0.3, &raw const $p, 0.0589, 500.0, 0.05, 0.02, 0.025, 9.80665, ptr::null_mut(), detail) }, 2307);
                    if with_detail { check_detail(&d, 2307, "out", "the pointer is null"); }
                }
                // SAFETY: null pointers are supported and checked before access.
                assert_eq!(unsafe { $slip(0.3, 0.6, ptr::null(), &raw mut out, ptr::null_mut()) }, 771);
                assert_eq!(out.to_bits(), marker.to_bits());
                // SAFETY: null output is supported; p is aligned and readable.
                assert_eq!(unsafe { $slip(0.3, 0.6, &raw const $p, ptr::null_mut(), ptr::null_mut()) }, 1027);
                // SAFETY: both null pointers are supported; phases must be checked first.
                assert_eq!(unsafe { $slip(0.3, 0.6, ptr::null(), ptr::null_mut(), ptr::null_mut()) }, 771);
                // SAFETY: null phases is supported; out is aligned and writable.
                assert_eq!(unsafe { $friedel(0.3, ptr::null(), 0.0589, 500.0, 0.05, 0.02, 0.025, 9.80665, &raw mut out, ptr::null_mut()) }, 515);
                assert_eq!(out.to_bits(), marker.to_bits());
                // SAFETY: null pointers are supported and checked in argument order.
                assert_eq!(unsafe { $friedel(0.3, ptr::null(), 0.0589, 500.0, 0.05, 0.02, 0.025, 9.80665, ptr::null_mut(), ptr::null_mut()) }, 515);
                // SAFETY: null output is supported by the scalar shape.
                assert_eq!(unsafe { $martin(100.0, 400.0, ptr::null_mut(), ptr::null_mut()) }, 771);
                d = seeded_detail();
                // SAFETY: q, out and d are aligned live disjoint values.
                assert_eq!(unsafe { $drift(1.0, &raw const q, 300.0, 2.0, 0.0, &raw mut out, &raw mut d) }, 0);
                let half: $t = 0.5;
                assert_eq!(out.to_bits(), half.to_bits());
                assert_eq!(d, EMPTY_DETAIL);
                // SAFETY: p and out are aligned live disjoint values; null detail is allowed.
                assert_eq!(unsafe { $friedel(0.0, &raw const $p, 0.0589, 500.0, 0.05, 0.02, 0.025, 9.80665, &raw mut out, ptr::null_mut()) }, 0);
                let one: $t = 1.0;
                assert_eq!(out.to_bits(), one.to_bits());
            }
        };
    }
    #[rustfmt::skip]
    remaining_precision!(remaining_bits_f64, remaining_errors_f64, f64, rm_fluidtwophase_martinelli_parameter, rm_fluidtwophase_slip_ratio, rm_fluidtwophase_hydrostatic_gradient, rm_fluidtwophase_friedel_multiplier, rm_fluidtwophase_drift_flux_void_fraction, [p, phases, x, alpha, mass_flux, diameter, sigma, g, sin_angle, dp_liquid, dp_gas, martinelli, c, enthalpy],
        (rm_fluidtwophase_martinelli_parameter, martinelli_parameter, [dp_liquid, dp_gas], [dp_liquid, dp_gas]),
        (rm_fluidtwophase_chisholm_liquid_multiplier, chisholm_liquid_multiplier, [martinelli, c], [martinelli, c]),
        (rm_fluidtwophase_chisholm_gas_multiplier, chisholm_gas_multiplier, [martinelli, c], [martinelli, c]),
        (rm_fluidtwophase_lockhart_martinelli_gradient, lockhart_martinelli_gradient, [dp_liquid, dp_gas, c], [dp_liquid, dp_gas, c]),
        (rm_fluidtwophase_equilibrium_quality, equilibrium_quality, [enthalpy, 100.0, 2000.0], [enthalpy, 100.0, 2000.0]),
        (rm_fluidtwophase_two_phase_froude_number, two_phase_froude_number, [mass_flux, p.rho_liquid, diameter, g], [mass_flux, p.rho_liquid, diameter, g]),
        (rm_fluidtwophase_two_phase_weber_number, two_phase_weber_number, [mass_flux, p.rho_liquid, diameter, sigma], [mass_flux, p.rho_liquid, diameter, sigma]),
        (rm_fluidtwophase_friction_gradient, friction_gradient, [0.02, mass_flux, diameter, p.rho_liquid], [0.02, mass_flux, diameter, p.rho_liquid]),
        (rm_fluidtwophase_muller_steinhagen_heck_gradient, muller_steinhagen_heck_gradient, [x, dp_liquid, dp_gas], [x, dp_liquid, dp_gas]),
        (rm_fluidtwophase_superficial_gas_velocity, superficial_gas_velocity, [x, &raw const p, mass_flux], [x, phases, mass_flux]),
        (rm_fluidtwophase_superficial_liquid_velocity, superficial_liquid_velocity, [x, &raw const p, mass_flux], [x, phases, mass_flux]),
        (rm_fluidtwophase_slip_quality, slip_quality, [alpha, &raw const p, 1.5], [alpha, phases, 1.5]),
        (rm_fluidtwophase_slip_ratio, slip_ratio, [x, alpha, &raw const p], [x, alpha, phases]),
        (rm_fluidtwophase_friedel_multiplier, friedel_multiplier, [x, &raw const p, sigma, mass_flux, diameter, 0.02, 0.025, g], [x, phases, sigma, mass_flux, diameter, 0.02, 0.025, g]),
        (rm_fluidtwophase_void_weighted_density, void_weighted_density, [alpha, &raw const p], [alpha, phases]),
        (rm_fluidtwophase_momentum_density, momentum_density, [x, alpha, &raw const p], [x, alpha, phases]),
        (rm_fluidtwophase_hydrostatic_gradient, hydrostatic_gradient, [alpha, &raw const p, g, sin_angle], [alpha, phases, g, sin_angle]),
        (rm_fluidtwophase_gas_velocity, gas_velocity, [x, alpha, &raw const p, mass_flux], [x, alpha, phases, mass_flux]),
        (rm_fluidtwophase_liquid_velocity, liquid_velocity, [x, alpha, &raw const p, mass_flux], [x, alpha, phases, mass_flux]),
        (rm_fluidtwophase_drift_flux_void_fraction, drift_flux_void_fraction, [x, &raw const p, mass_flux, 1.2, 0.1], [x, phases, mass_flux, 1.2, 0.1]),
        (rm_fluidtwophase_rouhani_axelsson_void_fraction, rouhani_axelsson_void_fraction, [x, &raw const p, sigma, mass_flux, g], [x, phases, sigma, mass_flux, g]),
    );
    #[rustfmt::skip]
    remaining_precision!(remaining_bits_f32, remaining_errors_f32, f32, rm_fluidtwophase_martinelli_parameter_f32, rm_fluidtwophase_slip_ratio_f32, rm_fluidtwophase_hydrostatic_gradient_f32, rm_fluidtwophase_friedel_multiplier_f32, rm_fluidtwophase_drift_flux_void_fraction_f32, [p, phases, x, alpha, mass_flux, diameter, sigma, g, sin_angle, dp_liquid, dp_gas, martinelli, c, enthalpy],
        (rm_fluidtwophase_martinelli_parameter_f32, martinelli_parameter, [dp_liquid, dp_gas], [dp_liquid, dp_gas]),
        (rm_fluidtwophase_chisholm_liquid_multiplier_f32, chisholm_liquid_multiplier, [martinelli, c], [martinelli, c]),
        (rm_fluidtwophase_chisholm_gas_multiplier_f32, chisholm_gas_multiplier, [martinelli, c], [martinelli, c]),
        (rm_fluidtwophase_lockhart_martinelli_gradient_f32, lockhart_martinelli_gradient, [dp_liquid, dp_gas, c], [dp_liquid, dp_gas, c]),
        (rm_fluidtwophase_equilibrium_quality_f32, equilibrium_quality, [enthalpy, 100.0, 2000.0], [enthalpy, 100.0, 2000.0]),
        (rm_fluidtwophase_two_phase_froude_number_f32, two_phase_froude_number, [mass_flux, p.rho_liquid, diameter, g], [mass_flux, p.rho_liquid, diameter, g]),
        (rm_fluidtwophase_two_phase_weber_number_f32, two_phase_weber_number, [mass_flux, p.rho_liquid, diameter, sigma], [mass_flux, p.rho_liquid, diameter, sigma]),
        (rm_fluidtwophase_friction_gradient_f32, friction_gradient, [0.02, mass_flux, diameter, p.rho_liquid], [0.02, mass_flux, diameter, p.rho_liquid]),
        (rm_fluidtwophase_muller_steinhagen_heck_gradient_f32, muller_steinhagen_heck_gradient, [x, dp_liquid, dp_gas], [x, dp_liquid, dp_gas]),
        (rm_fluidtwophase_superficial_gas_velocity_f32, superficial_gas_velocity, [x, &raw const p, mass_flux], [x, phases, mass_flux]),
        (rm_fluidtwophase_superficial_liquid_velocity_f32, superficial_liquid_velocity, [x, &raw const p, mass_flux], [x, phases, mass_flux]),
        (rm_fluidtwophase_slip_quality_f32, slip_quality, [alpha, &raw const p, 1.5], [alpha, phases, 1.5]),
        (rm_fluidtwophase_slip_ratio_f32, slip_ratio, [x, alpha, &raw const p], [x, alpha, phases]),
        (rm_fluidtwophase_friedel_multiplier_f32, friedel_multiplier, [x, &raw const p, sigma, mass_flux, diameter, 0.02, 0.025, g], [x, phases, sigma, mass_flux, diameter, 0.02, 0.025, g]),
        (rm_fluidtwophase_void_weighted_density_f32, void_weighted_density, [alpha, &raw const p], [alpha, phases]),
        (rm_fluidtwophase_momentum_density_f32, momentum_density, [x, alpha, &raw const p], [x, alpha, phases]),
        (rm_fluidtwophase_hydrostatic_gradient_f32, hydrostatic_gradient, [alpha, &raw const p, g, sin_angle], [alpha, phases, g, sin_angle]),
        (rm_fluidtwophase_gas_velocity_f32, gas_velocity, [x, alpha, &raw const p, mass_flux], [x, alpha, phases, mass_flux]),
        (rm_fluidtwophase_liquid_velocity_f32, liquid_velocity, [x, alpha, &raw const p, mass_flux], [x, alpha, phases, mass_flux]),
        (rm_fluidtwophase_drift_flux_void_fraction_f32, drift_flux_void_fraction, [x, &raw const p, mass_flux, 1.2, 0.1], [x, phases, mass_flux, 1.2, 0.1]),
        (rm_fluidtwophase_rouhani_axelsson_void_fraction_f32, rouhani_axelsson_void_fraction, [x, &raw const p, sigma, mass_flux, g], [x, phases, sigma, mass_flux, g]),
    );
    macro_rules! precision {
        ($test:ident, $t:ty, $new:ident, $zivi:ident, $xtt:ident, $(($c:ident, $rust:ident, [$($extra:expr),*])),+ $(,)?) => {
            #[test]
            fn $test() -> Result<(), Error> {
                let p: RmFluidtwophasePhases<$t> = RmFluidtwophasePhases { rho_liquid: 958.35, rho_gas: 0.5975, mu_liquid: 2.82e-4, mu_gas: 1.227e-5 };
                let phases = build_phases(&p)?;
                let marker: $t = -99.0;
                let mut out = marker;
                for x in [0.0, 0.01, 0.5, 1.0] {
                    $(
                        // SAFETY: p and out are live, aligned values of the required types.
                        let code = unsafe { $c(x, &p, $($extra,)* &raw mut out, ptr::null_mut()) };
                        match ricemath_fluid_twophase::$rust(x, phases, $($extra),*) {
                            Ok(value) => { assert_eq!(code, 0); assert_eq!(out.to_bits(), value.to_bits()); }
                            Err(e) => assert_eq!(code, error_code(&e, &["x", "phases", "slip"])),
                        }
                    )+
                }
                let mut made = p;
                // SAFETY: made is writable and aligned.
                assert_eq!(unsafe { $new(p.rho_liquid, p.rho_gas, p.mu_liquid, p.mu_gas, &raw mut made, ptr::null_mut()) }, 0);
                assert_eq!(made, p);
                // SAFETY: made is writable and aligned.
                assert_eq!(unsafe { $new(1.0, 2.0, 1e-3, 1e-5, &raw mut made, ptr::null_mut()) }, 513);
                assert_eq!(made, p);
                // SAFETY: null output is explicitly supported by the boundary contract.
                assert_eq!(unsafe { $new(1.0, 0.1, 1e-3, 1e-5, ptr::null_mut(), ptr::null_mut()) }, 1283);
                let bad = RmFluidtwophasePhases { rho_liquid: 1000.0, rho_gas: 1.0, mu_liquid: 1e-5, mu_gas: 1e-3 };
                let bad_density = RmFluidtwophasePhases { rho_gas: p.rho_liquid, ..p };
                out = -99.0;
                for (x, input, expected) in [(1.5, &p, 257), (0.5, &bad, 513), (0.5, &bad_density, 513)] {
                    // SAFETY: input and out are live and aligned.
                    assert_eq!(unsafe { $zivi(x, input, &raw mut out, ptr::null_mut()) }, expected);
                    assert_eq!(out.to_bits(), marker.to_bits());
                }
                // SAFETY: p and out are live and aligned.
                assert_eq!(unsafe { $xtt(0.0, &p, &raw mut out, ptr::null_mut()) }, 2);
                assert_eq!(out.to_bits(), marker.to_bits());
                // SAFETY: null inputs are explicitly supported by the boundary contract.
                assert_eq!(unsafe { $zivi(0.5, ptr::null(), &raw mut out, ptr::null_mut()) }, 515);
                assert_eq!(out.to_bits(), marker.to_bits());
                // SAFETY: null output is explicitly supported by the boundary contract.
                assert_eq!(unsafe { $zivi(0.5, &p, ptr::null_mut(), ptr::null_mut()) }, 771);
                // SAFETY: both null pointers must return the first pointer's status.
                assert_eq!(unsafe { $zivi(0.5, ptr::null(), ptr::null_mut(), ptr::null_mut()) }, 515);
                assert_eq!(size_of::<RmFluidtwophasePhases<$t>>(), 4 * size_of::<$t>());
                assert_eq!(offset_of!(RmFluidtwophasePhases<$t>, rho_liquid), 0);
                assert_eq!(offset_of!(RmFluidtwophasePhases<$t>, rho_gas), size_of::<$t>());
                assert_eq!(offset_of!(RmFluidtwophasePhases<$t>, mu_liquid), 2 * size_of::<$t>());
                assert_eq!(offset_of!(RmFluidtwophasePhases<$t>, mu_gas), 3 * size_of::<$t>());
                Ok(())
            }
        };
    }
    #[rustfmt::skip]
    precision!(bits_and_errors_f64, f64, rm_fluidtwophase_phases_new, rm_fluidtwophase_zivi_void_fraction, rm_fluidtwophase_lockhart_martinelli_xtt,
        (rm_fluidtwophase_homogeneous_void_fraction, homogeneous_void_fraction, []), (rm_fluidtwophase_homogeneous_density, homogeneous_density, []), (rm_fluidtwophase_mcadams_viscosity, mcadams_viscosity, []),
        (rm_fluidtwophase_lockhart_martinelli_xtt, lockhart_martinelli_xtt, []), (rm_fluidtwophase_slip_void_fraction, slip_void_fraction, [1.5]), (rm_fluidtwophase_zivi_void_fraction, zivi_void_fraction, []),
        (rm_fluidtwophase_chisholm_void_fraction, chisholm_void_fraction, []), (rm_fluidtwophase_smith_void_fraction, smith_void_fraction, []),
        (rm_fluidtwophase_armand_void_fraction, armand_void_fraction, []), (rm_fluidtwophase_lockhart_martinelli_void_fraction, lockhart_martinelli_void_fraction, []), );
    #[rustfmt::skip]
    precision!(bits_and_errors_f32, f32, rm_fluidtwophase_phases_new_f32, rm_fluidtwophase_zivi_void_fraction_f32, rm_fluidtwophase_lockhart_martinelli_xtt_f32,
        (rm_fluidtwophase_homogeneous_void_fraction_f32, homogeneous_void_fraction, []), (rm_fluidtwophase_homogeneous_density_f32, homogeneous_density, []),
        (rm_fluidtwophase_mcadams_viscosity_f32, mcadams_viscosity, []), (rm_fluidtwophase_lockhart_martinelli_xtt_f32, lockhart_martinelli_xtt, []),
        (rm_fluidtwophase_slip_void_fraction_f32, slip_void_fraction, [1.5]), (rm_fluidtwophase_zivi_void_fraction_f32, zivi_void_fraction, []),
        (rm_fluidtwophase_chisholm_void_fraction_f32, chisholm_void_fraction, []), (rm_fluidtwophase_smith_void_fraction_f32, smith_void_fraction, []),
        (rm_fluidtwophase_armand_void_fraction_f32, armand_void_fraction, []), (rm_fluidtwophase_lockhart_martinelli_void_fraction_f32, lockhart_martinelli_void_fraction, []), );
    #[test]
    fn status_and_version() {
        let invalid = |name| Error::InvalidInput {
            name,
            reason: "test",
        };
        assert_eq!(error_code(&invalid("slip"), &["x", "phases", "slip"]), 769);
        assert_eq!(error_code(&invalid("other"), &["x"]), 1);
        assert_eq!(rm_fluidtwophase_error_kind(513), 1);
        for (code, expected) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (99, c"unknown"),
            (513, c"invalid_input"),
        ] {
            assert_eq!(
                // SAFETY: kind names are static NUL-terminated strings.
                unsafe { CStr::from_ptr(rm_fluidtwophase_error_kind_name(code)) },
                expected
            );
        }
        assert_eq!(
            // SAFETY: the version is a static NUL-terminated string.
            unsafe { CStr::from_ptr(rm_fluidtwophase_version()) }.to_bytes(),
            ricemath_fluid_twophase::VERSION.as_bytes()
        );
    }
    fn seeded_detail() -> RmFluidtwophaseErrorDetail {
        RmFluidtwophaseErrorDetail {
            code: -9,
            set: 31,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [7; 32],
            reason: [7; 128],
        }
    }
    fn check_text(bytes: &[c_char], expected: &str) {
        let mut rest = bytes.iter();
        for byte in expected.bytes() {
            assert_eq!(rest.next(), Some(&c_char::from_ne_bytes([byte])));
        }
        assert!(rest.all(|byte| *byte == 0));
    }
    fn check_detail(d: &RmFluidtwophaseErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!(d.expected_value.to_bits(), 0);
        assert_eq!(d.found_value.to_bits(), 0);
        check_text(&d.field, field);
        check_text(&d.reason, reason);
    }
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmFluidtwophaseErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmFluidtwophaseErrorDetail, code),
                offset_of!(RmFluidtwophaseErrorDetail, set),
                offset_of!(RmFluidtwophaseErrorDetail, expected),
                offset_of!(RmFluidtwophaseErrorDetail, found),
                offset_of!(RmFluidtwophaseErrorDetail, index),
                offset_of!(RmFluidtwophaseErrorDetail, expected_value),
                offset_of!(RmFluidtwophaseErrorDetail, found_value),
                offset_of!(RmFluidtwophaseErrorDetail, field),
                offset_of!(RmFluidtwophaseErrorDetail, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        assert_eq!(
            [
                RM_FLUIDTWOPHASE_DETAIL_EXPECTED,
                RM_FLUIDTWOPHASE_DETAIL_FOUND,
                RM_FLUIDTWOPHASE_DETAIL_INDEX,
                RM_FLUIDTWOPHASE_DETAIL_EXPECTED_VALUE,
                RM_FLUIDTWOPHASE_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }
    macro_rules! details_precision {
        ($test:ident, $t:ty, $new:ident, $zivi:ident, $xtt:ident) => {
            #[test]
            fn $test() {
                let p: RmFluidtwophasePhases<$t> = RmFluidtwophasePhases {
                    rho_liquid: 958.35,
                    rho_gas: 0.5975,
                    mu_liquid: 2.82e-4,
                    mu_gas: 1.227e-5,
                };
                let bad = RmFluidtwophasePhases {
                    rho_liquid: 1000.0,
                    rho_gas: 1.0,
                    mu_liquid: 1e-5,
                    mu_gas: 1e-3,
                };
                let marker: $t = -99.0;
                let mut out = marker;
                let mut made = p;
                let mut d = seeded_detail();
                // Each failure is repeated without details and must preserve the output.
                for with_detail in [true, false] {
                    let detail = if with_detail {
                        &raw mut d
                    } else {
                        ptr::null_mut()
                    };
                    for (x, phases, code, field, reason) in [
                        (1.5, &raw const p, 257, "x", "outside its interval"),
                        (
                            0.5,
                            &raw const bad,
                            513,
                            "mu_gas",
                            "must be at most mu_liquid",
                        ),
                        (0.5, ptr::null(), 515, "phases", "the pointer is null"),
                    ] {
                        d = seeded_detail();
                        // SAFETY: pointers are null or live aligned disjoint values.
                        assert_eq!(unsafe { $zivi(x, phases, &raw mut out, detail) }, code);
                        assert_eq!(out.to_bits(), marker.to_bits());
                        if with_detail {
                            check_detail(&d, code, field, reason);
                        }
                    }
                    d = seeded_detail();
                    assert_eq!(
                        // SAFETY: made and detail are live aligned disjoint values or null.
                        unsafe { $new(1.0, 2.0, 1e-3, 1e-5, &raw mut made, detail) },
                        513
                    );
                    assert_eq!(made, p);
                    if with_detail {
                        check_detail(&d, 513, "rho_gas", "must be less than rho_liquid");
                    }
                    d = seeded_detail();
                    // SAFETY: p, out and detail are live aligned disjoint values or null.
                    assert_eq!(unsafe { $xtt(0.0, &p, &raw mut out, detail) }, 2);
                    assert_eq!(out.to_bits(), marker.to_bits());
                    if with_detail {
                        check_detail(&d, 2, "", "the result is not a finite value of the type");
                    }
                    d = seeded_detail();
                    // SAFETY: null output is supported; p and detail are valid and disjoint.
                    assert_eq!(unsafe { $zivi(0.5, &p, ptr::null_mut(), detail) }, 771);
                    if with_detail {
                        check_detail(&d, 771, "out", "the pointer is null");
                    }
                }
                // SAFETY: all values are live, aligned and disjoint.
                assert_eq!(unsafe { $zivi(0.5, &p, &raw mut out, &raw mut d) }, 0);
                check_detail(&d, 0, "", "");
            }
        };
    }
    #[rustfmt::skip]
    details_precision!(details_f64, f64, rm_fluidtwophase_phases_new, rm_fluidtwophase_zivi_void_fraction, rm_fluidtwophase_lockhart_martinelli_xtt);
    #[rustfmt::skip]
    details_precision!(details_f32, f32, rm_fluidtwophase_phases_new_f32, rm_fluidtwophase_zivi_void_fraction_f32, rm_fluidtwophase_lockhart_martinelli_xtt_f32);
    #[test]
    fn faults_and_utf8() {
        const ASCII: &str = "1234567890123456789012345678901234567890";
        let invalid = |name, reason| Error::InvalidInput { name, reason };
        let fault = fault_of(
            &invalid("slip", "must be greater than 0"),
            &["x", "phases", "slip"],
        );
        check_detail(&fault.detail(), 769, "slip", "must be greater than 0");
        let fault = fault_of(&invalid("rho_liquid", "r"), &["x", "phases"]);
        check_detail(&fault.detail(), 513, "rho_liquid", "r");
        let fault = fault_of(&Error::NoValue { reason: "r" }, &[]);
        check_detail(&fault.detail(), 2, "", "r");
        for length in [31, 32, 40] {
            let text = ASCII.get(..length).unwrap();
            let d = Fault {
                code: 1,
                field: text,
                reason: text,
            }
            .detail();
            check_text(&d.field, ASCII.get(..31).unwrap());
            check_text(&d.reason, text);
        }
        let d = Fault {
            code: 1,
            field: "123456789012345678901234567890é",
            reason: "",
        }
        .detail();
        check_text(&d.field, ASCII.get(..30).unwrap());
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_details() {
        let mut d = seeded_detail();
        let result = run::<()>(
            &[],
            &[],
            || panic!("test panic"),
            |()| panic!("unexpected write"),
        );
        assert_eq!(finish(result, &raw mut d), 4);
        check_detail(&d, 4, "", "the library had an internal error");
    }
    #[cfg(feature = "std")]
    #[test]
    fn independent_threads() {
        std::thread::scope(|scope| {
            for (x, field, code) in [
                (1.5, "x", 257),
                (0.5, "mu_gas", 513),
                (0.2, "phases", 515),
                (0.3, "out", 771),
            ] {
                scope.spawn(move || {
                    let p = RmFluidtwophasePhases {
                        rho_liquid: 1000.0,
                        rho_gas: 1.0,
                        mu_liquid: 1e-5,
                        mu_gas: 1e-3,
                    };
                    let mut d = seeded_detail();
                    let mut out = -99.0;
                    let phases = if field == "phases" {
                        ptr::null()
                    } else {
                        &raw const p
                    };
                    let output = if field == "out" {
                        ptr::null_mut()
                    } else {
                        &raw mut out
                    };
                    let good = RmFluidtwophasePhases { mu_gas: 1e-6, ..p };
                    let phases = if field == "x" {
                        &raw const good
                    } else {
                        phases
                    };
                    assert_eq!(
                        // SAFETY: pointers are null or live aligned disjoint values in this thread.
                        unsafe {
                            rm_fluidtwophase_zivi_void_fraction(x, phases, output, &raw mut d)
                        },
                        code
                    );
                    assert_eq!(d.code, code);
                    check_text(&d.field, field);
                });
            }
        });
    }
}
