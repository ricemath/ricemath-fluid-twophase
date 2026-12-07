//! Dual replay of the independent basic derivative oracle, plus compatibility checks.

use num_core::{Dual, Real};
use ricemath_fluid_twophase::{
    Error, Float, Phases, homogeneous_density, homogeneous_void_fraction, lockhart_martinelli_xtt,
    mcadams_viscosity, slip_void_fraction,
};

const INPUTS: [&str; 6] = ["x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "slip"];
const PARTS: [&str; 6] = [
    "d_x",
    "d_rho_liquid",
    "d_rho_gas",
    "d_mu_liquid",
    "d_mu_gas",
    "d_slip",
];
const FUNCTIONS: [&str; 5] = [
    "slip_void_fraction",
    "homogeneous_void_fraction",
    "homogeneous_density",
    "mcadams_viscosity",
    "lockhart_martinelli_xtt",
];

struct Row<'a> {
    columns: Vec<&'a str>,
    fields: Vec<&'a str>,
}

impl Row<'_> {
    fn get(&self, name: &str) -> &str {
        let index = self.columns.iter().position(|&c| c == name).unwrap();
        self.fields[index]
    }

    fn number<T: Float>(&self, name: &str) -> T {
        T::from_f64(self.get(name).parse().unwrap())
    }

    fn inputs<T: Float>(&self) -> [T; 6] {
        INPUTS.map(|name| {
            if self.get(name) == "-" {
                T::ONE
            } else {
                self.number(name)
            }
        })
    }
}

fn rows() -> Vec<Row<'static>> {
    let mut lines = include_str!("fixtures/basic_derivatives.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    lines
        .map(|line| Row {
            columns: columns.clone(),
            fields: line.split('\t').collect(),
        })
        .collect()
}

fn evaluate<T: Real>(function: &str, args: [T; 6]) -> Result<T, Error> {
    let [x, rho_liquid, rho_gas, mu_liquid, mu_gas, slip] = args;
    let phases = Phases::new(rho_liquid, rho_gas, mu_liquid, mu_gas)?;
    match function {
        "slip_void_fraction" => slip_void_fraction(x, phases, slip),
        "homogeneous_void_fraction" => homogeneous_void_fraction(x, phases),
        "homogeneous_density" => homogeneous_density(x, phases),
        "mcadams_viscosity" => mcadams_viscosity(x, phases),
        "lockhart_martinelli_xtt" => lockhart_martinelli_xtt(x, phases),
        _ => panic!("unknown fixture function"),
    }
}

fn seed<T: Float>(args: [T; 6]) -> [Dual<T, 6>; 6] {
    core::array::from_fn(|i| Dual::variable(args[i], i).unwrap())
}

fn oracle<T: Float>(ty: &str)
where
    Dual<T, 6>: Real,
{
    for row in rows()
        .iter()
        .filter(|r| r.get("type") == ty && r.get("error") == "-")
    {
        let args = row.inputs::<T>();
        let function = row.get("function");
        let actual = evaluate(function, seed(args)).unwrap();
        let value = row.number::<T>("value").to_f64();
        for (i, &column) in PARTS.iter().enumerate() {
            let expected = row.number::<T>(column).to_f64();
            let found = actual.parts()[i].to_f64();
            if expected.is_nan() {
                assert!(found.is_nan(), "{function} {ty} {column}: {found}");
            } else {
                // Roundoff in the expression and chain rule, scaled by the input.
                // The saved bound concerns the oracle's 50-digit difference check.
                let scale = args[i].to_f64().abs().max(1e-30);
                let tolerance = 64.0 * T::EPSILON.to_f64() * (value.abs() / scale + expected.abs());
                assert!(
                    (found - expected).abs() <= tolerance,
                    "{function} {ty} x={} {column}: {found} vs {expected}, bound {tolerance}",
                    args[0]
                );
            }
        }
    }
}

#[test]
fn basic_derivatives_match_the_independent_oracle() {
    oracle::<f32>("f32");
    oracle::<f64>("f64");
}

fn bits<T: Float>(ty: &str)
where
    Dual<T, 6>: Real,
{
    for row in rows().iter().filter(|r| r.get("type") == ty) {
        let args = row.inputs::<T>();
        let plain = evaluate(row.get("function"), args);
        let dual = evaluate(row.get("function"), seed(args));
        match (plain, dual) {
            (Ok(p), Ok(d)) => assert_eq!(p.to_f64().to_bits(), d.value().to_f64().to_bits()),
            (Err(p), Err(d)) => assert_eq!(p, d),
            pair => panic!("plain/dual mismatch: {pair:?}"),
        }
    }
}

#[test]
fn dual_value_bits_equal_plain_function_bits() {
    bits::<f32>("f32");
    bits::<f64>("f64");
}

fn errors<T: Float>(ty: &str)
where
    Dual<T, 6>: Real,
{
    for row in rows()
        .iter()
        .filter(|r| r.get("type") == ty && r.get("error") != "-")
    {
        let args = row.inputs::<T>();
        let plain = evaluate(row.get("function"), args).unwrap_err();
        assert_eq!(
            evaluate(row.get("function"), seed(args)).unwrap_err(),
            plain
        );
        match plain {
            Error::InvalidInput { name, .. } => {
                assert_eq!(format!("InvalidInput:{name}"), row.get("error"));
            }
            Error::NoValue { .. } => assert_eq!(row.get("error"), "NoValue"),
            _ => panic!("unexpected error"),
        }
    }
    let good = [
        T::HALF,
        T::from_f64(1000.0),
        T::ONE,
        T::from_f64(0.001),
        T::from_f64(0.00001),
        T::ONE,
    ];
    for function in FUNCTIONS {
        // Include simultaneous failures to verify the first failing input and reason.
        for index in 0..6 {
            for bad in [
                T::NAN,
                T::INFINITY,
                T::NEG_INFINITY,
                -T::ONE,
                T::ZERO,
                -T::ZERO,
                T::TWO,
            ] {
                let mut args = good;
                args[index] = bad;
                let plain = evaluate(function, args).map(|v| v.to_f64().to_bits());
                let dual = evaluate(function, seed(args)).map(|v| v.value().to_f64().to_bits());
                assert_eq!(plain, dual, "{function} input {index}");
            }
        }
        let mut args = good;
        args[0] = T::NAN;
        args[5] = T::ZERO;
        assert_eq!(
            evaluate(function, args).unwrap_err(),
            evaluate(function, seed(args)).unwrap_err()
        );
    }
    for i in 1..5 {
        let mut args = good;
        args[i] = T::NAN;
        for later in args.iter_mut().take(5).skip(i + 1) {
            *later = T::ZERO;
        }
        assert_eq!(
            evaluate(FUNCTIONS[0], args).unwrap_err(),
            evaluate(FUNCTIONS[0], seed(args)).unwrap_err()
        );
    }
}

#[test]
fn dual_inputs_keep_error_order_and_names() {
    errors::<f32>("f32");
    errors::<f64>("f64");
}

#[test]
fn undefined_xtt_derivative_is_not_zero() {
    for row in rows().iter().filter(|r| r.get("kind") == "end_undefined") {
        if row.get("type") == "f32" {
            let result = evaluate(row.get("function"), seed(row.inputs::<f32>())).unwrap();
            assert_eq!(result.value().to_bits(), 0);
            assert!(result.parts()[0].is_nan());
        } else {
            let result = evaluate(row.get("function"), seed(row.inputs::<f64>())).unwrap();
            assert_eq!(result.value().to_bits(), 0);
            assert!(result.parts()[0].is_nan());
        }
    }
}

fn float_caller<T: Float>() {
    let args = [
        T::HALF,
        T::from_f64(1000.0),
        T::ONE,
        T::from_f64(0.001),
        T::from_f64(0.00001),
        T::ONE,
    ];
    for function in FUNCTIONS {
        assert!(evaluate(function, args).is_ok());
    }
}

#[test]
fn float_bounded_callers_still_compile() {
    float_caller::<f32>();
    float_caller::<f64>();
}

fn nonfinite_parts<T: Float>()
where
    Dual<T, 6>: Real,
{
    let args = [
        T::HALF,
        T::from_f64(1000.0),
        T::ONE,
        T::from_f64(0.001),
        T::from_f64(0.00001),
        T::ONE,
    ];
    for part in [T::NAN, T::INFINITY] {
        let dual = args.map(|v| Dual::new(v, [part; 6]));
        let phases = Phases::new(dual[1], dual[2], dual[3], dual[4]).unwrap();
        for (actual, expected) in [
            phases.rho_liquid(),
            phases.rho_gas(),
            phases.mu_liquid(),
            phases.mu_gas(),
        ]
        .iter()
        .zip(&dual[1..5])
        {
            assert_eq!(
                actual.value().to_f64().to_bits(),
                expected.value().to_f64().to_bits()
            );
            for &d in actual.parts() {
                assert_eq!(d.to_f64().to_bits(), part.to_f64().to_bits());
            }
        }
        for function in FUNCTIONS {
            let result = evaluate(function, dual).unwrap();
            let plain = evaluate(function, args).unwrap();
            assert_eq!(result.value().to_f64().to_bits(), plain.to_f64().to_bits());
            assert!(result.parts().iter().all(|d| !d.is_finite()));
        }
    }
    // Density and viscosity relations are checked after all positivity checks.
    for (index, replacement) in [
        (2, args[1]),
        (2, args[1] * T::TWO),
        (4, args[3]),
        (4, args[3] * T::TWO),
    ] {
        let mut values = args;
        values[index] = replacement;
        let plain = evaluate(FUNCTIONS[0], values).map(|v| v.to_f64().to_bits());
        let dual = evaluate(FUNCTIONS[0], seed(values)).map(|v| v.value().to_f64().to_bits());
        assert_eq!(plain, dual);
    }
}

#[test]
fn nonfinite_derivatives_preserve_finite_values_and_phase_fields() {
    nonfinite_parts::<f32>();
    nonfinite_parts::<f64>();
}
