//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! published forms that give NaN, overflow or cancel fail the fixture rows of the hard cases.
//! The accept tests feed the helper the fixture values themselves (no function of the crate),
//! so they prove that the bounds and the properties of the fixtures hold for exact data, for
//! every function of the plan.

mod common;

use std::collections::HashMap;

use common::{Table, opt};
use ricemath_fluid_twophase::basic::{homogeneous_density, homogeneous_void_fraction};
use ricemath_fluid_twophase::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("homogeneous_void_fraction", |a| {
        homogeneous_void_fraction(a[0], common::phases(a, 1)?).map(|v| v * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("homogeneous_density", |a| {
        homogeneous_density(a[0], common::phases(a, 1)?).map(|v| v * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "expected InvalidInput:x")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("homogeneous_density", |a| {
        let p = common::phases(a, 1)?;
        Ok(p.rho_gas() / (a[0] + (1.0 - a[0]) * (p.rho_gas() / p.rho_liquid())))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("homogeneous_void_fraction", |a| {
        homogeneous_void_fraction(a[0], common::phases(a, 1)?).map_err(|_| Error::InvalidInput {
            name: "alpha",
            reason: "",
        })
    });
}

/// The quality check of the replacement forms below.
fn quality(x: f64) -> Result<(), Error> {
    if (0.0..=1.0).contains(&x) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "x",
            reason: "",
        })
    }
}

/// Smith's published form `K + (1 - K) sqrt((r + K (1 - x) / x) / (1 + K (1 - x) / x))` is
/// NaN at `x = 0`.
#[test]
#[should_panic(expected = "route O")]
fn replay_rejects_the_published_smith_form() {
    common::replay::<f64, _>("smith_void_fraction", |a| {
        let p = common::phases(a, 1)?;
        let x = a[0];
        quality(x)?;
        let (rho_l, rho_g) = (p.rho_liquid(), p.rho_gas());
        let q = 0.4 * (1.0 - x) / x;
        let s = 0.4 + 0.6 * ((rho_l / rho_g + q) / (1.0 + q)).sqrt();
        Ok(x * rho_l / (x * rho_l + s * (1.0 - x) * rho_g))
    });
}

/// `c * sqrt(dp_l * dp_g)` overflows (and underflows) in f32.
#[test]
#[should_panic(expected = "route O")]
fn replay_rejects_the_product_form_of_the_gradient_in_f32() {
    common::replay::<f32, _>("lockhart_martinelli_gradient", |a| {
        let names = ["dp_liquid", "dp_gas", "c"];
        if let Some(i) = (0..3).find(|&i| !a[i].is_finite() || a[i] < 0.0) {
            return Err(Error::InvalidInput {
                name: names[i],
                reason: "",
            });
        }
        Ok(a[0] + a[2] * (a[0] * a[1]).sqrt() + a[1])
    });
}

/// Friedel with the published factor `1 - mu_g / mu_l` cancels when the viscosities are near.
#[test]
#[should_panic(expected = "route O")]
fn replay_rejects_the_published_friedel_viscosity_factor() {
    common::replay::<f64, _>("friedel_multiplier", |a| {
        let p = common::phases(a, 1)?;
        let x = a[0];
        quality(x)?;
        let names = [
            "sigma",
            "mass_flux",
            "diameter",
            "f_liquid_only",
            "f_gas_only",
            "g",
        ];
        if let Some(i) = (5..11).find(|&i| !a[i].is_finite() || a[i] <= 0.0) {
            return Err(Error::InvalidInput {
                name: names[i - 5],
                reason: "",
            });
        }
        let (sigma, g_flux, d, fric_liquid, fric_gas, g) = (a[5], a[6], a[7], a[8], a[9], a[10]);
        let (rl, rg, ml, mg) = (p.rho_liquid(), p.rho_gas(), p.mu_liquid(), p.mu_gas());
        let w = 1.0 - x;
        let rho_h = homogeneous_density(x, p)?;
        let e = w * w + x * x * ((rl / rg) * (fric_gas / fric_liquid));
        let f = x.powf(0.78) * w.powf(0.224);
        let h = (rl / rg).powf(0.91) * (mg / ml).powf(0.19) * (1.0 - mg / ml).powf(0.7);
        let v = g_flux / rho_h;
        let fr = v * v / (g * d);
        let we = g_flux * v * d / sigma;
        Ok(e + 3.24 * f * h / (fr.powf(0.045) * we.powf(0.035)))
    });
}

/// The fixture values of each row, keyed by function and the bits of the arguments as
/// `f64`: the oracle as a function.
struct Oracle {
    rows: HashMap<(String, Vec<u64>), Result<f64, Error>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, e, o) = (t.col("function"), t.col("error"), t.col("o"));
        let mut rows = HashMap::new();
        for r in &t.rows {
            let bits = common::args::<T>(&t, r)
                .iter()
                .map(|x| x.to_f64().to_bits())
                .collect();
            let value = match r[e].as_str() {
                "-" => Ok(opt(&r[o]).unwrap()),
                "NoValue" => Err(Error::NoValue { reason: "" }),
                text => {
                    let name: &'static str =
                        String::leak(text.split(':').nth(1).unwrap().to_string());
                    Err(Error::InvalidInput { name, reason: "" })
                }
            };
            rows.insert((r[f].clone(), bits), value);
        }
        Self { rows }
    }

    fn get<T: Float>(&self, function: &str, args: &[T]) -> Result<T, Error> {
        let bits = args.iter().map(|x| x.to_f64().to_bits()).collect();
        self.rows[&(function.to_string(), bits)].map(T::from_f64)
    }
}

fn helpers_accept_the_oracle<T: Float>() -> usize {
    let oracle = Oracle::new::<T>();
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    names.sort();
    names.dedup();
    for name in &names {
        let r = common::replay::<T, _>(name, |a| oracle.get(name, a));
        assert!(r.worst <= 1.0, "{name}: {r:?}");
    }
    names.len()
}

#[test]
fn helpers_accept_the_f64_oracle() {
    assert_eq!(helpers_accept_the_oracle::<f64>(), 31);
}

#[test]
fn helpers_accept_the_f32_oracle() {
    assert_eq!(helpers_accept_the_oracle::<f32>(), 31);
}
