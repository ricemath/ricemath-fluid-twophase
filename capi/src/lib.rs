#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};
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
    precision!(bits_and_errors_f64, f64, rm_fluidtwophase_phases_new, rm_fluidtwophase_zivi_void_fraction, rm_fluidtwophase_lockhart_martinelli_xtt,
        (rm_fluidtwophase_homogeneous_void_fraction, homogeneous_void_fraction, []),
        (rm_fluidtwophase_homogeneous_density, homogeneous_density, []),
        (rm_fluidtwophase_mcadams_viscosity, mcadams_viscosity, []),
        (rm_fluidtwophase_lockhart_martinelli_xtt, lockhart_martinelli_xtt, []),
        (rm_fluidtwophase_slip_void_fraction, slip_void_fraction, [1.5]),
        (rm_fluidtwophase_zivi_void_fraction, zivi_void_fraction, []),
        (rm_fluidtwophase_chisholm_void_fraction, chisholm_void_fraction, []),
        (rm_fluidtwophase_smith_void_fraction, smith_void_fraction, []),
        (rm_fluidtwophase_armand_void_fraction, armand_void_fraction, []),
        (rm_fluidtwophase_lockhart_martinelli_void_fraction, lockhart_martinelli_void_fraction, []),
    );
    precision!(bits_and_errors_f32, f32, rm_fluidtwophase_phases_new_f32, rm_fluidtwophase_zivi_void_fraction_f32, rm_fluidtwophase_lockhart_martinelli_xtt_f32,
        (rm_fluidtwophase_homogeneous_void_fraction_f32, homogeneous_void_fraction, []),
        (rm_fluidtwophase_homogeneous_density_f32, homogeneous_density, []),
        (rm_fluidtwophase_mcadams_viscosity_f32, mcadams_viscosity, []),
        (rm_fluidtwophase_lockhart_martinelli_xtt_f32, lockhart_martinelli_xtt, []),
        (rm_fluidtwophase_slip_void_fraction_f32, slip_void_fraction, [1.5]),
        (rm_fluidtwophase_zivi_void_fraction_f32, zivi_void_fraction, []),
        (rm_fluidtwophase_chisholm_void_fraction_f32, chisholm_void_fraction, []),
        (rm_fluidtwophase_smith_void_fraction_f32, smith_void_fraction, []),
        (rm_fluidtwophase_armand_void_fraction_f32, armand_void_fraction, []),
        (rm_fluidtwophase_lockhart_martinelli_void_fraction_f32, lockhart_martinelli_void_fraction, []),
    );
    #[test]
    fn status_and_version() {
        assert_eq!(error_code(&Error::InvalidInput { name: "slip", reason: "test" }, &["x", "phases", "slip"]), 769);
        assert_eq!(error_code(&Error::InvalidInput { name: "other", reason: "test" }, &["x"]), 1);
        assert_eq!(rm_fluidtwophase_error_kind(513), 1);
        for (code, expected) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"null_pointer"), (4, c"panic"), (5, c"unknown_error"), (99, c"unknown"), (513, c"invalid_input")] {
            // SAFETY: kind names are static NUL-terminated strings.
            assert_eq!(unsafe { CStr::from_ptr(rm_fluidtwophase_error_kind_name(code)) }, expected);
        }
        // SAFETY: the version is a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_fluidtwophase_version()) }.to_bytes(), ricemath_fluid_twophase::VERSION.as_bytes());
    }
}
