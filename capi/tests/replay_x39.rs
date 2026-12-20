//! Replays the boiling, condensation, critical flow and fitting fixtures through the C boundary.
//! Each row calls the C export and the Rust function; value bits and error codes must agree.
#[cfg(test)]
mod tests {
    use core::ptr;
    use ricemath_fluid_twophase::Float;
    use ricemath_fluid_twophase_capi as capi;

    mod wide {
        use super::*;
        macro_rules! row {
            ($m:ident, $f:ident, $v:ident, $suffixed:path, [$($i:expr),*]) => {{
                let mut out: f64 = -123.0;
                // SAFETY: out is live and aligned; detail is null.
                let code = unsafe { $suffixed($($v[$i],)* &raw mut out, ptr::null_mut()) };
                (code, out, ricemath_fluid_twophase::$m::$f($($v[$i]),*))
            }};
        }
        pub(super) fn call(
            function: &str,
            v: &[f64],
        ) -> Option<(i32, f64, Result<f64, ricemath_fluid_twophase::Error>)> {
            Some(match function {
                "thom_void_fraction" => row!(
                    boiling_condensation,
                    thom_void_fraction,
                    v,
                    capi::rm_fluidtwophase_thom_void_fraction,
                    [0, 1]
                ),
                "thom_boiling_superheat" => row!(
                    boiling_condensation,
                    thom_boiling_superheat,
                    v,
                    capi::rm_fluidtwophase_thom_boiling_superheat,
                    [0, 1]
                ),
                "cooper_pool_boiling_htc" => row!(
                    boiling_condensation,
                    cooper_pool_boiling_htc,
                    v,
                    capi::rm_fluidtwophase_cooper_pool_boiling_htc,
                    [0, 1, 2, 3]
                ),
                "chen_enhancement_factor" => row!(
                    boiling_condensation,
                    chen_enhancement_factor,
                    v,
                    capi::rm_fluidtwophase_chen_enhancement_factor,
                    [0]
                ),
                "chen_suppression_factor" => row!(
                    boiling_condensation,
                    chen_suppression_factor,
                    v,
                    capi::rm_fluidtwophase_chen_suppression_factor,
                    [0]
                ),
                "nusselt_vertical_condensation_htc" => row!(
                    boiling_condensation,
                    nusselt_vertical_condensation_htc,
                    v,
                    capi::rm_fluidtwophase_nusselt_vertical_condensation_htc,
                    [0, 1, 2, 3, 4, 5, 6, 7]
                ),
                "shah_condensation_htc" => row!(
                    boiling_condensation,
                    shah_condensation_htc,
                    v,
                    capi::rm_fluidtwophase_shah_condensation_htc,
                    [0, 1, 2]
                ),
                "critical_pressure_ratio_leung" => row!(
                    critical_fittings,
                    critical_pressure_ratio_leung,
                    v,
                    capi::rm_fluidtwophase_critical_pressure_ratio_leung,
                    [0]
                ),
                "critical_mass_flux_leung" => row!(
                    critical_fittings,
                    critical_mass_flux_leung,
                    v,
                    capi::rm_fluidtwophase_critical_mass_flux_leung,
                    [0, 1, 2]
                ),
                "critical_slip_ratio_fauske" => row!(
                    critical_fittings,
                    critical_slip_ratio_fauske,
                    v,
                    capi::rm_fluidtwophase_critical_slip_ratio_fauske,
                    [0, 1]
                ),
                "critical_slip_ratio_moody" => row!(
                    critical_fittings,
                    critical_slip_ratio_moody,
                    v,
                    capi::rm_fluidtwophase_critical_slip_ratio_moody,
                    [0, 1]
                ),
                "fitting_multiplier_homogeneous" => row!(
                    critical_fittings,
                    fitting_multiplier_homogeneous,
                    v,
                    capi::rm_fluidtwophase_fitting_multiplier_homogeneous,
                    [0, 1, 2]
                ),
                "fitting_multiplier_chisholm" => row!(
                    critical_fittings,
                    fitting_multiplier_chisholm,
                    v,
                    capi::rm_fluidtwophase_fitting_multiplier_chisholm,
                    [0, 1, 2, 3]
                ),
                _ => return None,
            })
        }
    }
    mod small {
        use super::*;
        macro_rules! row {
            ($m:ident, $f:ident, $v:ident, $suffixed:path, [$($i:expr),*]) => {{
                let mut out: f32 = -123.0;
                // SAFETY: out is live and aligned; detail is null.
                let code = unsafe { $suffixed($($v[$i],)* &raw mut out, ptr::null_mut()) };
                (code, out, ricemath_fluid_twophase::$m::$f($($v[$i]),*))
            }};
        }
        pub(super) fn call(
            function: &str,
            v: &[f32],
        ) -> Option<(i32, f32, Result<f32, ricemath_fluid_twophase::Error>)> {
            Some(match function {
                "thom_void_fraction" => row!(
                    boiling_condensation,
                    thom_void_fraction,
                    v,
                    capi::rm_fluidtwophase_thom_void_fraction_f32,
                    [0, 1]
                ),
                "thom_boiling_superheat" => row!(
                    boiling_condensation,
                    thom_boiling_superheat,
                    v,
                    capi::rm_fluidtwophase_thom_boiling_superheat_f32,
                    [0, 1]
                ),
                "cooper_pool_boiling_htc" => row!(
                    boiling_condensation,
                    cooper_pool_boiling_htc,
                    v,
                    capi::rm_fluidtwophase_cooper_pool_boiling_htc_f32,
                    [0, 1, 2, 3]
                ),
                "chen_enhancement_factor" => row!(
                    boiling_condensation,
                    chen_enhancement_factor,
                    v,
                    capi::rm_fluidtwophase_chen_enhancement_factor_f32,
                    [0]
                ),
                "chen_suppression_factor" => row!(
                    boiling_condensation,
                    chen_suppression_factor,
                    v,
                    capi::rm_fluidtwophase_chen_suppression_factor_f32,
                    [0]
                ),
                "nusselt_vertical_condensation_htc" => row!(
                    boiling_condensation,
                    nusselt_vertical_condensation_htc,
                    v,
                    capi::rm_fluidtwophase_nusselt_vertical_condensation_htc_f32,
                    [0, 1, 2, 3, 4, 5, 6, 7]
                ),
                "shah_condensation_htc" => row!(
                    boiling_condensation,
                    shah_condensation_htc,
                    v,
                    capi::rm_fluidtwophase_shah_condensation_htc_f32,
                    [0, 1, 2]
                ),
                "critical_pressure_ratio_leung" => row!(
                    critical_fittings,
                    critical_pressure_ratio_leung,
                    v,
                    capi::rm_fluidtwophase_critical_pressure_ratio_leung_f32,
                    [0]
                ),
                "critical_mass_flux_leung" => row!(
                    critical_fittings,
                    critical_mass_flux_leung,
                    v,
                    capi::rm_fluidtwophase_critical_mass_flux_leung_f32,
                    [0, 1, 2]
                ),
                "critical_slip_ratio_fauske" => row!(
                    critical_fittings,
                    critical_slip_ratio_fauske,
                    v,
                    capi::rm_fluidtwophase_critical_slip_ratio_fauske_f32,
                    [0, 1]
                ),
                "critical_slip_ratio_moody" => row!(
                    critical_fittings,
                    critical_slip_ratio_moody,
                    v,
                    capi::rm_fluidtwophase_critical_slip_ratio_moody_f32,
                    [0, 1]
                ),
                "fitting_multiplier_homogeneous" => row!(
                    critical_fittings,
                    fitting_multiplier_homogeneous,
                    v,
                    capi::rm_fluidtwophase_fitting_multiplier_homogeneous_f32,
                    [0, 1, 2]
                ),
                "fitting_multiplier_chisholm" => row!(
                    critical_fittings,
                    fitting_multiplier_chisholm,
                    v,
                    capi::rm_fluidtwophase_fitting_multiplier_chisholm_f32,
                    [0, 1, 2, 3]
                ),
                _ => return None,
            })
        }
    }

    fn replay<T: Float>(
        text: &str,
        call: impl Fn(&str, &[T]) -> Option<(i32, T, Result<T, ricemath_fluid_twophase::Error>)>,
        bits: impl Fn(T) -> u64,
    ) -> usize {
        let mut rows = 0;
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        {
            let c: Vec<_> = line.split('\t').collect();
            let v: Vec<T> = c[1]
                .split(' ')
                .map(|s| T::from_f64(s.parse().unwrap()))
                .collect();
            let Some((code, got, core)) = call(c[0], &v) else {
                continue;
            };
            match core {
                Ok(y) => {
                    assert_eq!(code, 0, "{line}");
                    assert_eq!(bits(got), bits(y), "{line}");
                }
                Err(e) => {
                    assert!(
                        matches!(e, ricemath_fluid_twophase::Error::InvalidInput { .. }),
                        "{line}"
                    );
                    assert_eq!(code & 255, 1, "{line}");
                    assert_eq!(bits(got), bits(T::from_f64(-123.0)), "{line}");
                }
            }
            rows += 1;
        }
        rows
    }

    #[test]
    fn replay_f64() {
        let a = replay::<f64>(
            include_str!("../../tests/fixtures/boiling_condensation.tsv"),
            wide::call,
            f64::to_bits,
        );
        let b = replay::<f64>(
            include_str!("../../tests/fixtures/critical_fittings.tsv"),
            wide::call,
            f64::to_bits,
        );
        assert!(a >= 58 && b >= 6, "{a} {b}");
    }

    #[test]
    fn replay_f32() {
        let a = replay::<f32>(
            include_str!("../../tests/fixtures/boiling_condensation_f32.tsv"),
            small::call,
            |y| u64::from(y.to_bits()),
        );
        assert!(a >= 58, "{a}");
    }

    #[test]
    fn null_out_is_refused_without_access() {
        // SAFETY: a null out pointer is checked before any write.
        let code = unsafe {
            capi::rm_fluidtwophase_chen_enhancement_factor(2.0, ptr::null_mut(), ptr::null_mut())
        };
        assert_eq!(code, 3 + 256 * 2);
    }
}
