//! Replays value fixtures through the exported C boundary and the Rust core.

#[cfg(test)]
mod tests {

    use core::ptr;
    use ricemath_fluid_twophase::{Error, Float, Phases};
    use ricemath_fluid_twophase_capi::{self as capi, RmFluidtwophaseErrorDetail as Detail};
    use std::collections::BTreeSet;
    use std::io::Write;
    use std::time::Instant;

    fn detail(fill: u8) -> Detail {
        Detail {
            code: i32::from(fill),
            set: u32::from(fill),
            expected: u64::from(fill),
            found: u64::from(fill),
            index: u64::from(fill),
            expected_value: f64::from(fill),
            found_value: f64::from(fill),
            field: [core::ffi::c_char::from_ne_bytes([fill]); 32],
            reason: [core::ffi::c_char::from_ne_bytes([fill]); 128],
        }
    }

    #[derive(Debug)]
    struct Check {
        differences: Vec<&'static str>,
        error: bool,
        phase_error: bool,
    }

    trait ReplayValue: Float {
        fn same_bits(self, other: Self) -> bool;
    }

    fn check<T: ReplayValue>(
        expected: Result<T, Error>,
        inputs: &[&str],
        fixture_error: &str,
        mut call: impl FnMut(&mut T, *mut Detail) -> i32,
    ) -> Check {
        let marker = T::from_f64(-123.0);
        let mut out = marker;
        let mut actual_detail = detail(85);
        let code = call(&mut out, &raw mut actual_detail);
        let mut result = Check {
            differences: Vec::new(),
            error: expected.is_err(),
            phase_error: false,
        };
        let (expected_code, expected_out, expected_detail) = match expected {
            Ok(value) => (0, value, detail(0)),
            Err(error) => (
                capi::error_code(&error, inputs),
                marker,
                capi::fault_of(&error, inputs).detail(),
            ),
        };
        if code != expected_code {
            result.differences.push("core error code");
        }
        if !out.same_bits(expected_out) {
            result.differences.push("output bits or error marker");
        }
        if actual_detail != expected_detail {
            result
                .differences
                .push("core error detail or zero success detail");
        }
        let (fixture_code, field) = if let Some(field) = fixture_error.strip_prefix("InvalidInput:")
        {
            let argument = match field {
                "rho_liquid" | "rho_gas" | "mu_liquid" | "mu_gas" => "phases",
                other => other,
            };
            let position = inputs
                .iter()
                .position(|name| *name == argument)
                .unwrap_or_else(|| panic!("missing fixture argument or column"));
            let expected = 1 + 256
                * i32::try_from(position + 1).unwrap_or_else(|e| panic!("argument position: {e}"));
            result.phase_error = argument == "phases" && code == expected;
            (expected, field)
        } else {
            (if fixture_error == "NoValue" { 2 } else { 0 }, "")
        };
        if code != fixture_code {
            result.differences.push("fixture error code");
        }
        let mut expected_field = [0; 32];
        for (slot, byte) in expected_field.iter_mut().zip(field.bytes()) {
            *slot = core::ffi::c_char::from_ne_bytes([byte]);
        }
        if actual_detail.field != expected_field {
            result.differences.push("fixture detail field");
        }
        if result.error {
            out = marker;
            let null_code = call(&mut out, ptr::null_mut());
            if null_code != expected_code || !out.same_bits(marker) {
                result.differences.push("null detail code or marker");
            }
        }
        result
    }

    fn input_code(kind: i32, position: usize) -> i32 {
        kind + 256 * i32::try_from(position + 1).unwrap_or_default()
    }

    fn null_detail(position: usize, field: &str) -> Detail {
        let mut expected = detail(0);
        expected.code = input_code(3, position);
        for (slot, byte) in expected.field.iter_mut().zip(field.bytes()) {
            *slot = core::ffi::c_char::from_ne_bytes([byte]);
        }
        for (slot, byte) in expected
            .reason
            .iter_mut()
            .zip("the pointer is null".bytes())
        {
            *slot = core::ffi::c_char::from_ne_bytes([byte]);
        }
        expected
    }

    fn assert_input<T: ReplayValue>(
        function: &str,
        expected: Detail,
        mut call: impl FnMut(*mut T, *mut Detail) -> i32,
    ) {
        let marker = T::from_f64(-123.0);
        let mut out = marker;
        let mut actual = detail(85);
        assert_eq!(
            call(&raw mut out, &raw mut actual),
            expected.code,
            "{function}"
        );
        assert_eq!(actual, expected, "{function}");
        assert!(out.same_bits(marker), "{function}: output changed");
        assert_eq!(
            capi::rm_fluidtwophase_error_kind(actual.code),
            actual.code % 256,
            "{function}"
        );
        assert_eq!(
            call(&raw mut out, ptr::null_mut()),
            expected.code,
            "{function}: null detail"
        );
        assert!(
            out.same_bits(marker),
            "{function}: null detail output changed"
        );
    }

    fn valid(name: &str) -> f64 {
        match name {
            "x" | "alpha" | "sin_angle" => 0.5,
            "h_gas" => 2.0,
            "h_liquid" => 0.0,
            _ => 1.0,
        }
    }

    fn input_cases<T: ReplayValue>(
        inputs: &[&str],
        mut run: impl FnMut(&[T], Option<&str>, &str, usize),
    ) -> usize {
        let fields = ["rho_liquid", "rho_gas", "mu_liquid", "mu_gas"];
        let mut baseline = Vec::new();
        for name in inputs {
            if *name == "phases" {
                baseline.extend([958.35, 0.5975, 2.82e-4, 1.227e-5].map(T::from_f64));
            } else {
                baseline.push(T::from_f64(valid(name)));
            }
        }
        let mut offset = 0;
        let mut calls = 0;
        for (position, name) in inputs.iter().enumerate() {
            let cases: Vec<_> = if *name == "phases" {
                let mut cases = Vec::new();
                for (index, field) in fields.iter().enumerate() {
                    for bad in [f64::NAN, 0.0, -1.0] {
                        cases.push((index, *field, bad));
                    }
                }
                cases.extend([(1, "rho_gas", 958.35), (3, "mu_gas", 2.82e-3)]);
                run(&baseline, Some("phases"), "phases", position);
                calls += 2;
                cases
            } else {
                [f64::NAN, f64::INFINITY, f64::NEG_INFINITY]
                    .map(|bad| (0, *name, bad))
                    .to_vec()
            };
            for (index, field, bad) in cases {
                let mut args = baseline.clone();
                *args
                    .get_mut(offset + index)
                    .unwrap_or_else(|| panic!("argument offset")) = T::from_f64(bad);
                run(&args, None, field, position);
                calls += 2;
            }
            offset += if *name == "phases" { 4 } else { 1 };
        }
        run(&baseline, Some("out"), "out", inputs.len());
        calls + 2
    }

    macro_rules! functions {
    ($($core:path, $wide:ident, $small:ident, [$($before:ident),*], [$($phase:ident)?], [$($after:ident),*];)+) => {
        functions!(@inputs input_f64, f64; $($core, $wide, [$($before),*], [$($phase)?], [$($after),*];)+);
        functions!(@inputs input_f32, f32; $($core, $small, [$($before),*], [$($phase)?], [$($after),*];)+);
        functions!(@emit dispatch_f64, f64; $($core, $wide, [$($before),*], [$($phase)?], [$($after),*];)+);
        functions!(@emit dispatch_f32, f32; $($core, $small, [$($before),*], [$($phase)?], [$($after),*];)+);
        const FUNCTIONS: &[&str] = &[$(stringify!($wide)),+];
    };
    (@inputs $test:ident, $t:ty; $($core:path, $export:ident, [$($before:ident),*], [$($phase:ident)?], [$($after:ident),*];)+) => {
        fn $test() -> usize {
            let mut calls = 0;
            $(calls += input_cases::<$t>(
                &[$(stringify!($before),)* $(stringify!($phase),)? $(stringify!($after)),*],
                |args, null, field, position| {
                    let mut values = args.iter().copied();
                    $(let $before = values.next().unwrap_or_default();)*
                    $(let $phase = capi::RmFluidtwophasePhases {
                        rho_liquid: values.next().unwrap_or_default(),
                        rho_gas: values.next().unwrap_or_default(),
                        mu_liquid: values.next().unwrap_or_default(),
                        mu_gas: values.next().unwrap_or_default(),
                    };)?
                    $(let $after = values.next().unwrap_or_default();)*
                    let inputs = &[$(stringify!($before),)* $(stringify!($phase),)? $(stringify!($after)),*];
                    let expected = if null.is_some() {
                        null_detail(position, field)
                    } else {
                        let compute = || -> Result<$t, Error> {
                            $core($($before,)* $(capi::build_phases(&$phase)?,)? $($after),*)
                        };
                        let error = compute().err().unwrap_or_else(|| panic!("expected core error"));
                        assert!(matches!(error, Error::InvalidInput { name, .. } if name == field), "{}: {error:?}", stringify!($export));
                        let expected = capi::fault_of(&error, inputs).detail();
                        assert_eq!(expected.code, input_code(1, position), "{}: {field}", stringify!($export));
                        expected
                    };
                    assert_input(stringify!($export), expected, |out, detail| {
                        let out = if null == Some("out") { ptr::null_mut() } else { out };
                        $(let $phase = if null == Some("phases") { ptr::null() } else { &$phase };)?
                        // SAFETY: pointers are null or aligned live disjoint storage for this call.
                        unsafe { capi::$export($($before,)* $($phase,)? $($after,)* out, detail) }
                    });
                });)+
            calls
        }
    };
    (@emit $dispatch:ident, $t:ty; $($core:path, $export:ident, [$($before:ident),*], [$($phase:ident)?], [$($after:ident),*];)+) => {
        impl ReplayValue for $t {
            fn same_bits(self, other: Self) -> bool { self.to_bits() == other.to_bits() }
        }
        fn $dispatch(function: &str, args: &[$t], error: &str) -> Check {
            $(if function == stringify!($export).trim_start_matches("rm_fluidtwophase_").trim_end_matches("_f32") {
                let mut values = args.iter().copied();
                $(let $before = values.next().unwrap_or_else(|| panic!("missing fixture argument or column"));)*
                $(let $phase = capi::RmFluidtwophasePhases {
                    rho_liquid: values.next().unwrap_or_else(|| panic!("missing fixture argument or column")),
                    rho_gas: values.next().unwrap_or_else(|| panic!("missing fixture argument or column")),
                    mu_liquid: values.next().unwrap_or_else(|| panic!("missing fixture argument or column")),
                    mu_gas: values.next().unwrap_or_else(|| panic!("missing fixture argument or column")),
                };)?
                $(let $after = values.next().unwrap_or_else(|| panic!("missing fixture argument or column"));)*
                assert!(values.next().is_none(), "extra arguments for {function}");
                let compute = || -> Result<$t, Error> {
                    $core($($before,)* $(Phases::new($phase.rho_liquid, $phase.rho_gas, $phase.mu_liquid, $phase.mu_gas)?,)? $($after),*)
                };
                return check(compute(), &[$(stringify!($before),)* $(stringify!($phase),)? $(stringify!($after)),*], error, |out, detail| {
                    // SAFETY: references are aligned, live and disjoint; detail is live or null.
                    unsafe { capi::$export($($before,)* $(&$phase,)? $($after,)* out, detail) }
                });
            })+
            panic!("unknown fixture function {function}");
        }
    };
}

    functions! {
        ricemath_fluid_twophase::homogeneous_void_fraction, rm_fluidtwophase_homogeneous_void_fraction, rm_fluidtwophase_homogeneous_void_fraction_f32, [x], [phases], [];
        ricemath_fluid_twophase::homogeneous_density, rm_fluidtwophase_homogeneous_density, rm_fluidtwophase_homogeneous_density_f32, [x], [phases], [];
        ricemath_fluid_twophase::mcadams_viscosity, rm_fluidtwophase_mcadams_viscosity, rm_fluidtwophase_mcadams_viscosity_f32, [x], [phases], [];
        ricemath_fluid_twophase::lockhart_martinelli_xtt, rm_fluidtwophase_lockhart_martinelli_xtt, rm_fluidtwophase_lockhart_martinelli_xtt_f32, [x], [phases], [];
        ricemath_fluid_twophase::slip_void_fraction, rm_fluidtwophase_slip_void_fraction, rm_fluidtwophase_slip_void_fraction_f32, [x], [phases], [slip];
        ricemath_fluid_twophase::zivi_void_fraction, rm_fluidtwophase_zivi_void_fraction, rm_fluidtwophase_zivi_void_fraction_f32, [x], [phases], [];
        ricemath_fluid_twophase::chisholm_void_fraction, rm_fluidtwophase_chisholm_void_fraction, rm_fluidtwophase_chisholm_void_fraction_f32, [x], [phases], [];
        ricemath_fluid_twophase::smith_void_fraction, rm_fluidtwophase_smith_void_fraction, rm_fluidtwophase_smith_void_fraction_f32, [x], [phases], [];
        ricemath_fluid_twophase::armand_void_fraction, rm_fluidtwophase_armand_void_fraction, rm_fluidtwophase_armand_void_fraction_f32, [x], [phases], [];
        ricemath_fluid_twophase::lockhart_martinelli_void_fraction, rm_fluidtwophase_lockhart_martinelli_void_fraction, rm_fluidtwophase_lockhart_martinelli_void_fraction_f32, [x], [phases], [];
        ricemath_fluid_twophase::martinelli_parameter, rm_fluidtwophase_martinelli_parameter, rm_fluidtwophase_martinelli_parameter_f32, [dp_liquid, dp_gas], [], [];
        ricemath_fluid_twophase::chisholm_liquid_multiplier, rm_fluidtwophase_chisholm_liquid_multiplier, rm_fluidtwophase_chisholm_liquid_multiplier_f32, [martinelli, c], [], [];
        ricemath_fluid_twophase::chisholm_gas_multiplier, rm_fluidtwophase_chisholm_gas_multiplier, rm_fluidtwophase_chisholm_gas_multiplier_f32, [martinelli, c], [], [];
        ricemath_fluid_twophase::lockhart_martinelli_gradient, rm_fluidtwophase_lockhart_martinelli_gradient, rm_fluidtwophase_lockhart_martinelli_gradient_f32, [dp_liquid, dp_gas, c], [], [];
        ricemath_fluid_twophase::equilibrium_quality, rm_fluidtwophase_equilibrium_quality, rm_fluidtwophase_equilibrium_quality_f32, [enthalpy, h_liquid, h_gas], [], [];
        ricemath_fluid_twophase::two_phase_froude_number, rm_fluidtwophase_two_phase_froude_number, rm_fluidtwophase_two_phase_froude_number_f32, [mass_flux, density, diameter, g], [], [];
        ricemath_fluid_twophase::two_phase_weber_number, rm_fluidtwophase_two_phase_weber_number, rm_fluidtwophase_two_phase_weber_number_f32, [mass_flux, density, diameter, sigma], [], [];
        ricemath_fluid_twophase::friction_gradient, rm_fluidtwophase_friction_gradient, rm_fluidtwophase_friction_gradient_f32, [darcy_f, mass_flux, diameter, density], [], [];
        ricemath_fluid_twophase::muller_steinhagen_heck_gradient, rm_fluidtwophase_muller_steinhagen_heck_gradient, rm_fluidtwophase_muller_steinhagen_heck_gradient_f32, [x, dp_liquid_only, dp_gas_only], [], [];
        ricemath_fluid_twophase::superficial_gas_velocity, rm_fluidtwophase_superficial_gas_velocity, rm_fluidtwophase_superficial_gas_velocity_f32, [x], [phases], [mass_flux];
        ricemath_fluid_twophase::superficial_liquid_velocity, rm_fluidtwophase_superficial_liquid_velocity, rm_fluidtwophase_superficial_liquid_velocity_f32, [x], [phases], [mass_flux];
        ricemath_fluid_twophase::slip_quality, rm_fluidtwophase_slip_quality, rm_fluidtwophase_slip_quality_f32, [alpha], [phases], [slip];
        ricemath_fluid_twophase::slip_ratio, rm_fluidtwophase_slip_ratio, rm_fluidtwophase_slip_ratio_f32, [x, alpha], [phases], [];
        ricemath_fluid_twophase::friedel_multiplier, rm_fluidtwophase_friedel_multiplier, rm_fluidtwophase_friedel_multiplier_f32, [x], [phases], [sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g];
        ricemath_fluid_twophase::void_weighted_density, rm_fluidtwophase_void_weighted_density, rm_fluidtwophase_void_weighted_density_f32, [alpha], [phases], [];
        ricemath_fluid_twophase::momentum_density, rm_fluidtwophase_momentum_density, rm_fluidtwophase_momentum_density_f32, [x, alpha], [phases], [];
        ricemath_fluid_twophase::hydrostatic_gradient, rm_fluidtwophase_hydrostatic_gradient, rm_fluidtwophase_hydrostatic_gradient_f32, [alpha], [phases], [g, sin_angle];
        ricemath_fluid_twophase::gas_velocity, rm_fluidtwophase_gas_velocity, rm_fluidtwophase_gas_velocity_f32, [x, alpha], [phases], [mass_flux];
        ricemath_fluid_twophase::liquid_velocity, rm_fluidtwophase_liquid_velocity, rm_fluidtwophase_liquid_velocity_f32, [x, alpha], [phases], [mass_flux];
        ricemath_fluid_twophase::drift_flux_void_fraction, rm_fluidtwophase_drift_flux_void_fraction, rm_fluidtwophase_drift_flux_void_fraction_f32, [x], [phases], [mass_flux, c0, drift_velocity];
        ricemath_fluid_twophase::rouhani_axelsson_void_fraction, rm_fluidtwophase_rouhani_axelsson_void_fraction, rm_fluidtwophase_rouhani_axelsson_void_fraction_f32, [x], [phases], [sigma, mass_flux, g];
    }

    fn replay<T: ReplayValue>(
        file: &str,
        text: &str,
        dispatch: fn(&str, &[T], &str) -> Check,
        expected_errors: usize,
    ) {
        let start = Instant::now();
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines
            .next()
            .unwrap_or_else(|| panic!("missing fixture argument or column"))
            .split('\t')
            .collect();
        let column = |name| {
            columns
                .iter()
                .position(|column| *column == name)
                .unwrap_or_else(|| panic!("missing fixture argument or column"))
        };
        let (function_column, args_column, error_column) =
            (column("function"), column("args"), column("error"));
        let mut failures = Vec::new();
        let mut functions = BTreeSet::new();
        let (mut rows, mut errors, mut phase_errors) = (0, 0, 0);
        for line in lines {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), columns.len(), "{file}: malformed row");
            let (function, args, error) = (
                *fields
                    .get(function_column)
                    .unwrap_or_else(|| panic!("missing function")),
                *fields
                    .get(args_column)
                    .unwrap_or_else(|| panic!("missing args")),
                *fields
                    .get(error_column)
                    .unwrap_or_else(|| panic!("missing error")),
            );
            let values: Vec<T> = args
                .split(' ')
                .map(|v| {
                    T::from_f64(
                        v.parse::<f64>()
                            .unwrap_or_else(|e| panic!("bad fixture number: {e}")),
                    )
                })
                .collect();
            let checked = dispatch(function, &values, error);
            rows += 1;
            errors += usize::from(checked.error);
            phase_errors += usize::from(checked.phase_error);
            functions.insert(function);
            if !checked.differences.is_empty() {
                failures.push(format!(
                    "{file}: {function}({args}): {}",
                    checked.differences.join(", ")
                ));
            }
        }
        writeln!(std::io::stdout(),
        "{file}: {rows} rows, {errors} errors, {phase_errors} phase errors, {} functions, {:.6} seconds",
        functions.len(),
        start.elapsed().as_secs_f64()
    ).unwrap_or_else(|e| panic!("writing replay counts: {e}"));
        assert!(
            failures.is_empty(),
            "{} differing rows:\n{}",
            failures.len(),
            failures
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
        assert_eq!(
            (rows, errors, phase_errors),
            (3578, expected_errors, 396),
            "{file}"
        );
        assert_eq!(FUNCTIONS.len(), 31);
        let expected: BTreeSet<_> = FUNCTIONS
            .iter()
            .map(|name| name.trim_start_matches("rm_fluidtwophase_"))
            .collect();
        assert_eq!(functions, expected, "{file}: function coverage");
    }

    #[test]
    fn input_checks() {
        let start = Instant::now();
        let calls = input_f64() + input_f32() + constructor_inputs();
        writeln!(
            std::io::stdout(),
            "input checks: {calls} calls, {:.6} seconds",
            start.elapsed().as_secs_f64()
        )
        .unwrap_or_else(|e| panic!("writing input counts: {e}"));
    }

    fn constructor_inputs() -> usize {
        macro_rules! constructor {
            ($t:ty, $export:ident) => {{
                let names = ["rho_liquid", "rho_gas", "mu_liquid", "mu_gas"];
                for position in 0..4 {
                    let mut args: [$t; 4] = [958.35, 0.5975, 2.82e-4, 1.227e-5];
                    *args
                        .get_mut(position)
                        .unwrap_or_else(|| panic!("constructor position")) = <$t>::NAN;
                    let [rho_liquid, rho_gas, mu_liquid, mu_gas] = args;
                    let error = Phases::new(rho_liquid, rho_gas, mu_liquid, mu_gas)
                        .err()
                        .unwrap_or_else(|| panic!("constructor core error"));
                    let expected = capi::fault_of(&error, &names).detail();
                    assert_eq!(expected.code, input_code(1, position));
                    let marker = capi::RmFluidtwophasePhases {
                        rho_liquid: -123.0,
                        rho_gas: -123.0,
                        mu_liquid: -123.0,
                        mu_gas: -123.0,
                    };
                    let mut out = marker;
                    let mut actual = detail(85);
                    for with_detail in [true, false] {
                        let detail = if with_detail {
                            &raw mut actual
                        } else {
                            ptr::null_mut()
                        };
                        // SAFETY: out and detail are aligned, live, disjoint; detail may be null.
                        let code = unsafe {
                            capi::$export(
                                rho_liquid,
                                rho_gas,
                                mu_liquid,
                                mu_gas,
                                &raw mut out,
                                detail,
                            )
                        };
                        assert_eq!(code, expected.code);
                        assert_eq!(actual, expected);
                        assert_eq!(out, marker);
                    }
                }
            }};
        }
        constructor!(f64, rm_fluidtwophase_phases_new);
        constructor!(f32, rm_fluidtwophase_phases_new_f32);
        16
    }

    #[test]
    fn replay_values_f64() {
        replay(
            "values.tsv",
            include_str!("../../tests/fixtures/values.tsv"),
            dispatch_f64,
            644,
        );
    }

    #[test]
    fn replay_values_f32() {
        replay(
            "values_f32.tsv",
            include_str!("../../tests/fixtures/values_f32.tsv"),
            dispatch_f32,
            658,
        );
    }
}
