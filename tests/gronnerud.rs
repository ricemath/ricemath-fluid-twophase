//! Gronnerud routes O, X and P for both floating point types.
use ricemath_fluid_twophase::gradient::{gronnerud_gradient, gronnerud_multiplier};
use ricemath_fluid_twophase::{Error, Float, Phases};

fn properties<T: Float>() {
    let p = Phases::new(
        T::from_f64(958.35),
        T::from_f64(0.5975),
        T::from_f64(2.82e-4),
        T::from_f64(1.227e-5),
    )
    .unwrap();
    let (g, d) = (T::from_f64(9.80665), T::from_f64(0.05));
    for flux in [50.0, 300.0, 2000.0].map(T::from_f64) {
        assert_eq!(
            gronnerud_multiplier(T::ZERO, p, flux, d, g)
                .unwrap()
                .to_f64(),
            1.0
        );
        for x in [0.0, 0.01, 0.5, 0.99, 1.0].map(T::from_f64) {
            let phi = gronnerud_multiplier(x, p, flux, d, g).unwrap();
            let dp = T::from_f64(123.0);
            assert_eq!(
                gronnerud_gradient(x, p, dp, flux, d, g).unwrap().to_f64(),
                (phi * dp).to_f64()
            );
            assert_eq!(
                gronnerud_gradient(x, p, T::ZERO, flux, d, g)
                    .unwrap()
                    .to_f64(),
                0.0
            );
        }
    }
}

#[test]
fn route_p() {
    properties::<f64>();
    properties::<f32>();
}

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 2];
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let c: Vec<_> = line.split('\t').collect();
        let a: Vec<T> = c[1]
            .split(' ')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let p = Phases::new(a[1], a[2], a[3], a[4]).unwrap();
        let gradient = c[0] == "gronnerud_gradient";
        let got = if gradient {
            gronnerud_gradient(a[0], p, a[5], a[6], a[7], a[8])
        } else {
            gronnerud_multiplier(a[0], p, a[5], a[6], a[7])
        };
        if let Some(want) = c[2].strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}: {got:?}"
            );
            continue;
        }
        counts[usize::from(gradient)] += 1;
        let number = |i: usize| c[i].parse::<f64>().unwrap();
        let y = got.unwrap().to_f64();
        let bound = number(6) * T::EPSILON.to_f64() * number(5);
        assert!((y - number(3)).abs() <= bound, "O: {line}: {y}");
        assert!(
            (y - number(7)).abs() <= bound + (number(7) - number(3)).abs(),
            "X: {line}: {y}"
        );
        let offset = usize::from(gradient);
        let fr = (a[5 + offset] / p.rho_liquid()).to_f64().powi(2)
            / (a[6 + offset] * a[7 + offset]).to_f64();
        if a[0].to_f64() == 1.0 && fr >= 1.0 {
            let ratio = (p.rho_liquid() / p.rho_gas())
                / (p.mu_liquid() / p.mu_gas()).powf(T::from_f64(0.25));
            let expected = if gradient { ratio * a[5] } else { ratio };
            assert!((y - expected.to_f64()).abs() <= bound);
        }
    }
    assert_eq!(counts, [18, 18]);
}

#[test]
fn oracle_and_fluids_rows() {
    replay::<f64>(include_str!("data/gronnerud.tsv"));
    replay::<f32>(include_str!("data/gronnerud_f32.tsv"));
}
