//! Root exports and invalid exact inputs for the first group of number forms.
use ricemath_fluid_twophase::{
    ExactNumber, Phases, equilibrium_quality_ratio, fitting_multiplier_homogeneous_ratio,
    homogeneous_density_ratio, thom_void_fraction_ratio,
};

#[test]
fn exact_scalar_forms_agree_with_plain_functions() {
    for (numerator, denominator) in [(0_i64, 1_i64), (1, 2), (1, 1)] {
        let exact = thom_void_fraction_ratio((numerator, denominator), 2_i64).unwrap();
        let plain = ricemath_fluid_twophase::boiling_condensation::thom_void_fraction(
            (numerator, denominator).to_f64().unwrap(),
            2.0,
        )
        .unwrap();
        assert_eq!(exact.to_f64().unwrap(), plain);
    }
}

#[test]
fn exact_forms_preserve_input_errors() {
    assert!(equilibrium_quality_ratio(3_i32, 2_i64, 2_i32).is_err());
    assert!(thom_void_fraction_ratio((1_i64, 0_i64), 2_i64).is_err());
    assert!(fitting_multiplier_homogeneous_ratio(2_i64, 1000_i32, 1_i32).is_err());
    let phases = Phases::new(1000.0, 1.0, 0.001, 0.00001).unwrap();
    assert!(homogeneous_density_ratio(9_007_199_254_740_993_i64, phases).is_err());
}
