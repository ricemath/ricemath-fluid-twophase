//! Critical flow and fitting functions: fixture replay (route O), identities, error rows.
use ricemath_fluid_twophase::critical_fittings::{
    critical_mass_flux_leung, critical_pressure_ratio_leung, critical_slip_ratio_fauske,
    critical_slip_ratio_moody, fitting_multiplier_chisholm, fitting_multiplier_homogeneous,
};
use ricemath_fluid_twophase::{Error, Float};

fn call<T: Float>(name: &str, a: &[T]) -> Option<Result<T, Error>> {
    Some(match name {
        "leung_omega_critical_pressure_ratio" => critical_pressure_ratio_leung(a[0]),
        "leung_omega_critical_mass_flux" => critical_mass_flux_leung(a[0], a[1], a[2]),
        "fauske_critical_slip_ratio" => critical_slip_ratio_fauske(a[0], a[1]),
        "moody_critical_slip_ratio" => critical_slip_ratio_moody(a[0], a[1]),
        "homogeneous_fitting_multiplier" => fitting_multiplier_homogeneous(a[0], a[1], a[2]),
        "chisholm_b_fitting_multiplier" => fitting_multiplier_chisholm(a[0], a[1], a[2], a[3]),
        _ => return None,
    })
}

/// Relative tolerance per fixture function.
fn tolerance(name: &str) -> f64 {
    if name.starts_with("leung") {
        1e-12
    } else {
        1e-14
    }
}

#[test]
fn fixture_rows_match_and_error_rows_return_the_error() {
    let text = include_str!("fixtures/critical_fittings.tsv");
    let (mut ok, mut bad) = (0, 0);
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        let a: Vec<f64> = c[1].split(' ').map(|v| v.parse().unwrap()).collect();
        let got = call::<f64>(c[0], &a).expect("known function");
        if let Some(want) = c[2].strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}: {got:?}"
            );
            bad += 1;
        } else {
            let want: f64 = c[3].parse().unwrap();
            let y = got.unwrap();
            assert!(
                (y - want).abs() <= tolerance(c[0]) * want.abs(),
                "{line}: {y}"
            );
            ok += 1;
        }
    }
    assert!(ok >= 80 && bad >= 40, "{ok} {bad}");
}

#[test]
fn leung_w_one_gives_exp_minus_half() {
    let r = critical_pressure_ratio_leung(1.0_f64).unwrap();
    assert!((r - (-0.5_f64).exp()).abs() <= 1e-12 * r);
}

#[test]
fn chisholm_b_one_equals_homogeneous() {
    for x in [0.0_f64, 0.2, 0.5, 1.0] {
        let h = fitting_multiplier_homogeneous(x, 800.0, 20.0).unwrap();
        let c = fitting_multiplier_chisholm(x, 800.0, 20.0, 1.0).unwrap();
        assert!((h - c).abs() <= 1e-14 * h);
    }
}

#[test]
fn fauske_and_moody_differ() {
    let f = critical_slip_ratio_fauske(1000.0_f64, 1.0).unwrap();
    let m = critical_slip_ratio_moody(1000.0_f64, 1.0).unwrap();
    assert!(f > 3.0 * m);
}

#[test]
fn bad_inputs_never_panic_f32() {
    let nan = f32::NAN;
    assert!(critical_pressure_ratio_leung(nan).is_err());
    assert!(critical_pressure_ratio_leung(0.0_f32).is_err());
    assert!(critical_mass_flux_leung(1.0_f32, f32::INFINITY, 1.0).is_err());
    assert!(critical_slip_ratio_fauske(1.0_f32, 2.0).is_err());
    assert!(critical_slip_ratio_moody(nan, 2.0).is_err());
    assert!(fitting_multiplier_homogeneous(1.5_f32, 10.0, 1.0).is_err());
    assert!(fitting_multiplier_chisholm(0.5_f32, 10.0, 1.0, -1.0).is_err());
    let r = critical_pressure_ratio_leung(1.0_f32).unwrap();
    assert!((r - 0.606_530_7).abs() < 1e-5);
}
