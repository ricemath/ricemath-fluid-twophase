//! Gronnerud routes O, X and P for both floating point types.
use ricemath_fluid_twophase::gradient::{gronnerud_gradient, gronnerud_multiplier};
use ricemath_fluid_twophase::{Error, Float, Phases};

fn properties<T: Float>() {
    let p = Phases::new(T::from_f64(958.35), T::from_f64(0.5975), T::from_f64(2.82e-4), T::from_f64(1.227e-5)).unwrap();
    let (g, d) = (T::from_f64(9.80665), T::from_f64(0.05));
    for flux in [50.0, 300.0, 2000.0].map(T::from_f64) {
        assert_eq!(gronnerud_multiplier(T::ZERO, p, flux, d, g).unwrap().to_f64(), 1.0);
        for x in [0.0, 0.01, 0.5, 0.99, 1.0].map(T::from_f64) {
            let phi = gronnerud_multiplier(x, p, flux, d, g).unwrap();
            let dp = T::from_f64(123.0);
            assert_eq!(gronnerud_gradient(x, p, dp, flux, d, g).unwrap().to_f64(), (phi * dp).to_f64());
            assert_eq!(gronnerud_gradient(x, p, T::ZERO, flux, d, g).unwrap().to_f64(), 0.0);
        }
    }
}

#[test]
fn route_p() {
    properties::<f64>();
    properties::<f32>();
}
