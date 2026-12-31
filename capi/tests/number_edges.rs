//! Boundary behavior of C integer, ratio and single precision forms.
use core::ptr::{null, null_mut};
use ricemath_fluid_twophase_capi::*;

const BIG: i64 = 9_007_199_254_740_993;

fn ratio(num: i64, den: i64) -> RmRatio {
    RmRatio { num, den }
}

#[test]
fn rounded_forms_refuse_inexact_integers_and_zero_denominators() {
    let mut out = 17.0_f64;
    let mut detail = core::mem::MaybeUninit::<RmFluidtwophaseErrorDetail>::uninit();
    // SAFETY: outputs and details are aligned, writable and disjoint.
    {
        let status =
            // SAFETY: pointers refer to aligned disjoint local storage, or checked null.
            unsafe { rm_fluidtwophase_martinelli_parameter_i64(BIG, 1, &raw mut out, detail.as_mut_ptr()) };
        assert_eq!(
            rm_fluidtwophase_error_kind(status),
            RM_FLUIDTWOPHASE_INVALID_INPUT
        );
        assert_eq!(out.to_bits(), 17.0_f64.to_bits());
        assert_eq!(
            /* SAFETY: pointers refer to aligned disjoint local storage, or checked null. */
            // SAFETY: pointers refer to aligned disjoint local storage, or checked null.
            unsafe { detail.assume_init() }.code,
            status
        );
        for invalid in [ratio(BIG, 1), ratio(1, 0), ratio(-BIG, 1)] {
            // SAFETY: pointers refer to aligned disjoint local storage, or checked null.
            let status = unsafe {
                rm_fluidtwophase_martinelli_parameter_ratio(
                    invalid,
                    ratio(1, 1),
                    &raw mut out,
                    null_mut(),
                )
            };
            assert_eq!(
                rm_fluidtwophase_error_kind(status),
                RM_FLUIDTWOPHASE_INVALID_INPUT
            );
            assert_eq!(out.to_bits(), 17.0_f64.to_bits());
        }
    }
}

#[test]
fn exact_form_keeps_large_integers_and_checks_result_width() {
    let sentinel = ratio(17, 1);
    let mut out = sentinel;
    // SAFETY: out points to aligned writable storage and detail is null.
    {
        assert_eq!(
            /* SAFETY: pointers refer to aligned disjoint local storage, or checked null. */
            // SAFETY: pointers refer to aligned disjoint local storage, or checked null.
            unsafe {
                rm_fluidtwophase_equilibrium_quality_i64(BIG, 0, BIG, &raw mut out, null_mut())
            },
            0
        );
        assert_eq!(out, ratio(1, 1));
        assert_eq!(
            /* SAFETY: pointers refer to aligned disjoint local storage, or checked null. */
            // SAFETY: pointers refer to aligned disjoint local storage, or checked null.
            unsafe {
                rm_fluidtwophase_equilibrium_quality_ratio(
                    ratio(1, 3),
                    ratio(0, 1),
                    ratio(1, 1),
                    &raw mut out,
                    null_mut(),
                )
            },
            0
        );
        assert_eq!(out, ratio(1, 3));
        out = sentinel;
        // (2 - (-MAX)) / (MAX - (-MAX)) has coprime fields above i64::MAX.
        // SAFETY: pointers refer to aligned disjoint local storage, or checked null.
        let status = unsafe {
            rm_fluidtwophase_equilibrium_quality_i64(
                2,
                -i64::MAX,
                i64::MAX,
                &raw mut out,
                null_mut(),
            )
        };
        assert_eq!(
            rm_fluidtwophase_error_kind(status),
            RM_FLUIDTWOPHASE_NO_VALUE
        );
        assert_eq!(out, sentinel);
        // SAFETY: pointers refer to aligned disjoint local storage, or checked null.
        let status = unsafe {
            rm_fluidtwophase_equilibrium_quality_ratio(
                ratio(1, 0),
                ratio(0, 1),
                ratio(1, 1),
                &raw mut out,
                null_mut(),
            )
        };
        assert_eq!(
            rm_fluidtwophase_error_kind(status),
            RM_FLUIDTWOPHASE_INVALID_INPUT
        );
        assert_eq!(out, sentinel);
    }
}

#[test]
fn pointer_checks_precede_conversion_and_float_overflow_preserves_output() {
    let mut out = 17.0_f32;
    // SAFETY: out is aligned and writable; null inputs are checked without access.
    {
        let status =
            // SAFETY: pointers refer to aligned disjoint local storage, or checked null.
            unsafe { rm_fluidtwophase_homogeneous_density_ratio(ratio(1, 0), null(), null_mut(), null_mut()) };
        assert_eq!(
            rm_fluidtwophase_error_kind(status),
            RM_FLUIDTWOPHASE_NULL_POINTER
        );
        // SAFETY: pointers refer to aligned disjoint local storage, or checked null.
        let status = unsafe {
            rm_fluidtwophase_friction_gradient_f32(
                1.0,
                f32::MAX,
                1.0,
                1.0,
                &raw mut out,
                null_mut(),
            )
        };
        assert_eq!(
            rm_fluidtwophase_error_kind(status),
            RM_FLUIDTWOPHASE_NO_VALUE
        );
        assert_eq!(out.to_bits(), 17.0_f32.to_bits());
        let status =
            // SAFETY: pointers refer to aligned disjoint local storage, or checked null.
            unsafe { rm_fluidtwophase_martinelli_parameter_f32(f32::INFINITY, 1.0, &raw mut out, null_mut()) };
        assert_eq!(
            rm_fluidtwophase_error_kind(status),
            RM_FLUIDTWOPHASE_INVALID_INPUT
        );
    }
}

#[test]
fn exact_result_uses_a_negative_denominator_when_needed_to_fit() {
    let mut out = ratio(17, 1);
    // SAFETY: out points to aligned writable storage and detail is null.
    let status = unsafe {
        rm_fluidtwophase_equilibrium_quality_ratio(
            ratio(1, 1),
            ratio(0, 1),
            ratio(i64::MIN, -1),
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(out, ratio(-1, i64::MIN));
}
