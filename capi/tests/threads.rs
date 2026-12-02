//! Concurrent fixture replay compares caller-owned results and details.
#[cfg(test)]
mod tests {
    use ricemath_fluid_twophase::Float;
    use ricemath_fluid_twophase_capi::{self as capi, RmFluidtwophaseErrorDetail as Detail};
    use std::{io::Write, thread};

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

    trait ThreadValue: Float + Sync {
        fn call(function: &str, args: &[Self]) -> (i32, u64, Detail);
    }

    macro_rules! calls {
    ($t:ty; $($name:literal, $export:ident, [$($after:ident),*];)+) => {
        impl ThreadValue for $t {
            fn call(function: &str, args: &[Self]) -> (i32, u64, Detail) {
                let &[first, rho_liquid, rho_gas, mu_liquid, mu_gas, ref rest @ ..] = args
                    else { panic!("missing thread arguments") };
                let phases = capi::RmFluidtwophasePhases { rho_liquid, rho_gas, mu_liquid, mu_gas };
                let mut out: Self = -123.0;
                let mut actual = detail(85);
                let code = match (function, rest) {
                    $(($name, &[$($after),*]) => {
                        // SAFETY: pointers refer to aligned, live, disjoint local storage.
                        unsafe { capi::$export(first, &phases, $($after,)* &raw mut out, &raw mut actual) }
                    })+
                    _ => panic!("unknown thread row: {function}"),
                };
                (code, u64::from(out.to_bits()), actual)
            }
        }
    };
}
    calls! { f64;
        "zivi_void_fraction", rm_fluidtwophase_zivi_void_fraction, [];
        "friedel_multiplier", rm_fluidtwophase_friedel_multiplier, [sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g];
        "lockhart_martinelli_xtt", rm_fluidtwophase_lockhart_martinelli_xtt, [];
        "hydrostatic_gradient", rm_fluidtwophase_hydrostatic_gradient, [g, sin_angle];
    }
    calls! { f32;
        "zivi_void_fraction", rm_fluidtwophase_zivi_void_fraction_f32, [];
        "friedel_multiplier", rm_fluidtwophase_friedel_multiplier_f32, [sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g];
        "lockhart_martinelli_xtt", rm_fluidtwophase_lockhart_martinelli_xtt_f32, [];
        "hydrostatic_gradient", rm_fluidtwophase_hydrostatic_gradient_f32, [g, sin_angle];
    }

    fn replay<T: ThreadValue>(text: &str) -> usize {
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap_or_default().split('\t').collect();
        let column = |name| {
            columns
                .iter()
                .position(|value| *value == name)
                .unwrap_or_else(|| panic!("missing thread column {name}"))
        };
        let mut rows = Vec::new();
        let mut phase_errors = 0;
        let mut no_values = 0;
        for line in lines {
            let cells: Vec<_> = line.split('\t').collect();
            let get = |name| {
                *cells
                    .get(column(name))
                    .unwrap_or_else(|| panic!("missing thread cell"))
            };
            let function = get("function");
            if !matches!(
                function,
                "zivi_void_fraction"
                    | "friedel_multiplier"
                    | "lockhart_martinelli_xtt"
                    | "hydrostatic_gradient"
            ) {
                continue;
            }
            let args: Vec<_> = get("args")
                .split_whitespace()
                .map(|value| {
                    T::from_f64(
                        value
                            .parse()
                            .unwrap_or_else(|e| panic!("thread argument: {e}")),
                    )
                })
                .collect();
            let expected = T::call(function, &args);
            if expected.0 == 0 {
                assert_eq!(expected.2, detail(0), "{function}: success detail");
            }
            phase_errors += usize::from(matches!(
                get("error"),
                "InvalidInput:rho_liquid"
                    | "InvalidInput:rho_gas"
                    | "InvalidInput:mu_liquid"
                    | "InvalidInput:mu_gas"
            ));
            no_values +=
                usize::from(function == "lockhart_martinelli_xtt" && get("error") == "NoValue");
            rows.push((function, args, expected));
        }
        assert!(
            phase_errors > 0 && no_values > 0,
            "missing thread error rows"
        );
        thread::scope(|scope| {
            for worker in 0..4 {
                let rows = &rows;
                scope.spawn(move || {
                    let start = worker * rows.len() / 4;
                    for round in 0..3 {
                        for (function, args, expected) in
                            rows.iter().cycle().skip(start).take(rows.len())
                        {
                            assert_eq!(
                                T::call(function, args),
                                *expected,
                                "{function}: worker {worker}, round {round}"
                            );
                        }
                    }
                });
            }
        });
        assert_eq!(rows.len(), 915);
        rows.len()
    }

    #[test]
    fn independent_threads() {
        let wide = replay::<f64>(include_str!("../../tests/fixtures/values.tsv"));
        let small = replay::<f32>(include_str!("../../tests/fixtures/values_f32.tsv"));
        writeln!(
            std::io::stdout(),
            "threads: {wide} f64 rows, {small} f32 rows, {} calls",
            (wide + small) * 13
        )
        .unwrap_or_else(|e| panic!("writing thread counts: {e}"));
    }
}
