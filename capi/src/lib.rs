//! Thin C boundary: no formulas of its own, allocation, or persistent state.
//! Status is kind + 256 * (argument position + 1), or kind without a named input.
//! Pointers are checked in argument order; output is written once only on success.
//! With std, a caught panic returns the panic status.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_fluid_twophase::{Error, Float, Phases};

// Core functions return errors and do not panic. A static library is the last Rust
// artifact of a firmware image, so it holds the panic handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_FLUIDTWOPHASE_OK: i32 = 0;
/// Core Error::InvalidInput.
pub const RM_FLUIDTWOPHASE_INVALID_INPUT: i32 = 1;
/// Core Error::NoValue.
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
    pointers: &[(bool, i32)],
    inputs: &[&str],
    compute: impl FnOnce() -> Result<R, Error>,
    write: impl FnOnce(R),
) -> i32 {
    for &(null, position) in pointers {
        if null {
            return RM_FLUIDTWOPHASE_NULL_POINTER + 256 * (position + 1);
        }
    }
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(compute)) {
        Ok(result) => result,
        Err(_) => return RM_FLUIDTWOPHASE_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let result = compute();
    match result {
        Ok(value) => {
            write(value);
            RM_FLUIDTWOPHASE_OK
        }
        Err(e) => error_code(&e, inputs),
    }
}
macro_rules! scalars {
    ($doc:literal, $wide:ident, $small:ident, $core:path, $($a:ident),* ) => {
        scalars!(@emit $doc, $wide, f64, ($($a: f64,)*), [$($a),*], [], || $core($($a),*));
        scalars!(@emit $doc, $small, f32, ($($a: f32,)*), [$($a),*], [], || $core($($a),*));
    };
    (@emit $doc:literal, $name:ident, $t:ty, ($($args:tt)*), [$($input:ident),*], [$($pointer:expr),*], $compute:expr) => {
        #[doc = $doc]
        /// # Safety
        /// Nonnull pointers must be aligned and valid for their types for this call.
        /// Output must be writable. Null pointers return a status without access.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($args)* out: *mut $t) -> i32 {
            let inputs = &[$(stringify!($input)),*];
            let count = inputs.len();
            let output_position = i32::try_from(count).unwrap_or(i32::MAX / 256 - 1);
            run(&[$($pointer,)* (out.is_null(), output_position)], inputs, $compute, |value| {
                // SAFETY: run checked out for null; the caller guarantees writable alignment.
                unsafe { *out = value; }
            })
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
            [$($before,)* phases $(,$after)*], [(phases.is_null(), with_phases!(@count $($before),*))], || {
                // SAFETY: run checked phases for null; caller guarantees readable alignment.
                let p = unsafe { *phases };
                $core($($before,)* build_phases(&p)? $(,$after)*)
            });
    };
    (@count $($a:ident),*) => { 0 $(+ { let _ = stringify!($a); 1 })* };
}
/// Validates phase properties (SI: kg/m³, Pa s).
/// # Safety
/// Nonnull out must be aligned and writable for one phase struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fluidtwophase_phases_new(
    rho_liquid: f64,
    rho_gas: f64,
    mu_liquid: f64,
    mu_gas: f64,
    out: *mut RmFluidtwophasePhases<f64>,
) -> i32 {
    run(
        &[(out.is_null(), 4)],
        &["rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        || Phases::new(rho_liquid, rho_gas, mu_liquid, mu_gas).map(phases_of),
        |value| {
            // SAFETY: run checked out for null; caller guarantees writable alignment.
            unsafe {
                *out = value;
            }
        },
    )
}
/// Validates phase properties (SI: kg/m³, Pa s).
/// # Safety
/// Nonnull out must be aligned and writable for one phase struct.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fluidtwophase_phases_new_f32(
    rho_liquid: f32,
    rho_gas: f32,
    mu_liquid: f32,
    mu_gas: f32,
    out: *mut RmFluidtwophasePhases<f32>,
) -> i32 {
    run(
        &[(out.is_null(), 4)],
        &["rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
        || Phases::new(rho_liquid, rho_gas, mu_liquid, mu_gas).map(phases_of),
        |value| {
            // SAFETY: run checked out for null; caller guarantees writable alignment.
            unsafe {
                *out = value;
            }
        },
    )
}
with_phases!(
    "Void fraction (dimensionless).",
    rm_fluidtwophase_homogeneous_void_fraction,
    rm_fluidtwophase_homogeneous_void_fraction_f32,
    ricemath_fluid_twophase::homogeneous_void_fraction,
    [x],
    []
);
with_phases!(
    "Mixture density (SI: kg/m³).",
    rm_fluidtwophase_homogeneous_density,
    rm_fluidtwophase_homogeneous_density_f32,
    ricemath_fluid_twophase::homogeneous_density,
    [x],
    []
);
with_phases!(
    "Mixture dynamic viscosity (SI: Pa s).",
    rm_fluidtwophase_mcadams_viscosity,
    rm_fluidtwophase_mcadams_viscosity_f32,
    ricemath_fluid_twophase::mcadams_viscosity,
    [x],
    []
);
with_phases!(
    "Martinelli parameter (dimensionless).",
    rm_fluidtwophase_lockhart_martinelli_xtt,
    rm_fluidtwophase_lockhart_martinelli_xtt_f32,
    ricemath_fluid_twophase::lockhart_martinelli_xtt,
    [x],
    []
);
with_phases!(
    "Void fraction for a slip ratio (dimensionless).",
    rm_fluidtwophase_slip_void_fraction,
    rm_fluidtwophase_slip_void_fraction_f32,
    ricemath_fluid_twophase::slip_void_fraction,
    [x],
    [slip]
);
with_phases!(
    "Zivi void fraction (dimensionless).",
    rm_fluidtwophase_zivi_void_fraction,
    rm_fluidtwophase_zivi_void_fraction_f32,
    ricemath_fluid_twophase::zivi_void_fraction,
    [x],
    []
);
with_phases!(
    "Chisholm void fraction (dimensionless).",
    rm_fluidtwophase_chisholm_void_fraction,
    rm_fluidtwophase_chisholm_void_fraction_f32,
    ricemath_fluid_twophase::chisholm_void_fraction,
    [x],
    []
);
with_phases!(
    "Smith void fraction (dimensionless).",
    rm_fluidtwophase_smith_void_fraction,
    rm_fluidtwophase_smith_void_fraction_f32,
    ricemath_fluid_twophase::smith_void_fraction,
    [x],
    []
);
with_phases!(
    "Armand void fraction (dimensionless).",
    rm_fluidtwophase_armand_void_fraction,
    rm_fluidtwophase_armand_void_fraction_f32,
    ricemath_fluid_twophase::armand_void_fraction,
    [x],
    []
);
with_phases!(
    "Lockhart-Martinelli void fraction (dimensionless).",
    rm_fluidtwophase_lockhart_martinelli_void_fraction,
    rm_fluidtwophase_lockhart_martinelli_void_fraction_f32,
    ricemath_fluid_twophase::lockhart_martinelli_void_fraction,
    [x],
    []
);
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
        let bytes = ricemath_fluid_twophase::VERSION.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            result[i] = bytes[i];
            i += 1;
        }
        result
    };
    VERSION.as_ptr().cast()
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    macro_rules! precision {
        ($test:ident, $t:ty, $new:ident, $zivi:ident, $xtt:ident, $(($c:ident, $rust:ident, [$($extra:expr),*])),+ $(,)?) => {
            #[test]
            fn $test() -> Result<(), Error> {
                let p = RmFluidtwophasePhases { rho_liquid: 958.35 as $t, rho_gas: 0.5975, mu_liquid: 2.82e-4, mu_gas: 1.227e-5 };
                let phases = build_phases(&p)?;
                let mut out: $t = -99.0;
                for x in [0.0, 0.01, 0.5, 1.0] {
                    $(
                        // SAFETY: p and out are live, aligned values of the required types.
                        let code = unsafe { $c(x, &p, $($extra,)* &raw mut out) };
                        match ricemath_fluid_twophase::$rust(x, phases, $($extra),*) {
                            Ok(value) => { assert_eq!(code, 0); assert_eq!(out.to_bits(), value.to_bits()); }
                            Err(e) => assert_eq!(code, error_code(&e, &["x", "phases", "slip"])),
                        }
                    )+
                }
                let mut made = p;
                // SAFETY: made is writable and aligned.
                assert_eq!(unsafe { $new(p.rho_liquid, p.rho_gas, p.mu_liquid, p.mu_gas, &raw mut made) }, 0);
                assert_eq!(made, p);
                // SAFETY: made is writable and aligned.
                assert_eq!(unsafe { $new(1.0, 2.0, 1e-3, 1e-5, &raw mut made) }, 513);
                assert_eq!(made, p);
                // SAFETY: null output is explicitly supported by the boundary contract.
                assert_eq!(unsafe { $new(1.0, 0.1, 1e-3, 1e-5, ptr::null_mut()) }, 1283);
                let bad = RmFluidtwophasePhases { rho_liquid: 1000.0, rho_gas: 1.0, mu_liquid: 1e-5, mu_gas: 1e-3 };
                let bad_density = RmFluidtwophasePhases { rho_gas: p.rho_liquid, ..p };
                out = -99.0;
                for (x, input, expected) in [(1.5, &p, 257), (0.5, &bad, 513), (0.5, &bad_density, 513)] {
                    // SAFETY: input and out are live and aligned.
                    assert_eq!(unsafe { $zivi(x, input, &raw mut out) }, expected);
                    assert_eq!(out.to_bits(), (-99.0 as $t).to_bits());
                }
                // SAFETY: p and out are live and aligned.
                assert_eq!(unsafe { $xtt(0.0, &p, &raw mut out) }, 2);
                assert_eq!(out.to_bits(), (-99.0 as $t).to_bits());
                // SAFETY: null inputs are explicitly supported by the boundary contract.
                assert_eq!(unsafe { $zivi(0.5, ptr::null(), &raw mut out) }, 515);
                assert_eq!(out.to_bits(), (-99.0 as $t).to_bits());
                // SAFETY: null output is explicitly supported by the boundary contract.
                assert_eq!(unsafe { $zivi(0.5, &p, ptr::null_mut()) }, 771);
                // SAFETY: both null pointers must return the first pointer's status.
                assert_eq!(unsafe { $zivi(0.5, ptr::null(), ptr::null_mut()) }, 515);
                assert_eq!(size_of::<RmFluidtwophasePhases<$t>>(), 4 * size_of::<$t>());
                assert_eq!(offset_of!(RmFluidtwophasePhases<$t>, rho_liquid), 0);
                assert_eq!(offset_of!(RmFluidtwophasePhases<$t>, rho_gas), size_of::<$t>());
                assert_eq!(offset_of!(RmFluidtwophasePhases<$t>, mu_liquid), 2 * size_of::<$t>());
                assert_eq!(offset_of!(RmFluidtwophasePhases<$t>, mu_gas), 3 * size_of::<$t>());
                Ok(())
            }
        };
    }
    precision!(
        bits_and_errors_f64,
        f64,
        rm_fluidtwophase_phases_new,
        rm_fluidtwophase_zivi_void_fraction,
        rm_fluidtwophase_lockhart_martinelli_xtt,
        (
            rm_fluidtwophase_homogeneous_void_fraction,
            homogeneous_void_fraction,
            []
        ),
        (
            rm_fluidtwophase_homogeneous_density,
            homogeneous_density,
            []
        ),
        (rm_fluidtwophase_mcadams_viscosity, mcadams_viscosity, []),
        (
            rm_fluidtwophase_lockhart_martinelli_xtt,
            lockhart_martinelli_xtt,
            []
        ),
        (
            rm_fluidtwophase_slip_void_fraction,
            slip_void_fraction,
            [1.5]
        ),
        (rm_fluidtwophase_zivi_void_fraction, zivi_void_fraction, []),
        (
            rm_fluidtwophase_chisholm_void_fraction,
            chisholm_void_fraction,
            []
        ),
        (
            rm_fluidtwophase_smith_void_fraction,
            smith_void_fraction,
            []
        ),
        (
            rm_fluidtwophase_armand_void_fraction,
            armand_void_fraction,
            []
        ),
        (
            rm_fluidtwophase_lockhart_martinelli_void_fraction,
            lockhart_martinelli_void_fraction,
            []
        ),
    );
    precision!(
        bits_and_errors_f32,
        f32,
        rm_fluidtwophase_phases_new_f32,
        rm_fluidtwophase_zivi_void_fraction_f32,
        rm_fluidtwophase_lockhart_martinelli_xtt_f32,
        (
            rm_fluidtwophase_homogeneous_void_fraction_f32,
            homogeneous_void_fraction,
            []
        ),
        (
            rm_fluidtwophase_homogeneous_density_f32,
            homogeneous_density,
            []
        ),
        (
            rm_fluidtwophase_mcadams_viscosity_f32,
            mcadams_viscosity,
            []
        ),
        (
            rm_fluidtwophase_lockhart_martinelli_xtt_f32,
            lockhart_martinelli_xtt,
            []
        ),
        (
            rm_fluidtwophase_slip_void_fraction_f32,
            slip_void_fraction,
            [1.5]
        ),
        (
            rm_fluidtwophase_zivi_void_fraction_f32,
            zivi_void_fraction,
            []
        ),
        (
            rm_fluidtwophase_chisholm_void_fraction_f32,
            chisholm_void_fraction,
            []
        ),
        (
            rm_fluidtwophase_smith_void_fraction_f32,
            smith_void_fraction,
            []
        ),
        (
            rm_fluidtwophase_armand_void_fraction_f32,
            armand_void_fraction,
            []
        ),
        (
            rm_fluidtwophase_lockhart_martinelli_void_fraction_f32,
            lockhart_martinelli_void_fraction,
            []
        ),
    );
    #[test]
    fn status_and_version() {
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "slip",
                    reason: "test"
                },
                &["x", "phases", "slip"]
            ),
            769
        );
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "other",
                    reason: "test"
                },
                &["x"]
            ),
            1
        );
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
            // SAFETY: kind names are static NUL-terminated strings.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_fluidtwophase_error_kind_name(code)) },
                expected
            );
        }
        // SAFETY: the version is a static NUL-terminated string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_fluidtwophase_version()) }.to_bytes(),
            ricemath_fluid_twophase::VERSION.as_bytes()
        );
    }
}
