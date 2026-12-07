//! Given/When/Then tests for the switch to the checked core number traits.

use std::fs;
use std::path::Path;
use std::process::Command;

use ricemath_fluid_twophase::Float;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

// Private copies of the old operations (libm for every non-exact function).
trait Old: Copy {
    fn o_abs(self) -> Self;
    fn o_min(self, o: Self) -> Self;
    fn o_max(self, o: Self) -> Self;
    fn o_sqrt(self) -> Self;
    fn o_cbrt(self) -> Self;
    fn o_powf(self, p: Self) -> Self;
    fn bits(self) -> u64;
    fn from_f64_old(v: f64) -> Self;
}

impl Old for f32 {
    fn o_abs(self) -> Self {
        f32::from_bits(self.to_bits() & 0x7fff_ffff)
    }
    fn o_min(self, o: Self) -> Self {
        if self < o { self } else { o }
    }
    fn o_max(self, o: Self) -> Self {
        if self > o { self } else { o }
    }
    fn o_sqrt(self) -> Self {
        libm::sqrtf(self)
    }
    fn o_cbrt(self) -> Self {
        libm::cbrtf(self)
    }
    fn o_powf(self, p: Self) -> Self {
        libm::powf(self, p)
    }
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
    #[expect(clippy::cast_possible_truncation, reason = "nearest f32 is the purpose")]
    fn from_f64_old(v: f64) -> Self {
        v as f32
    }
}

impl Old for f64 {
    fn o_abs(self) -> Self {
        f64::from_bits(self.to_bits() & 0x7fff_ffff_ffff_ffff)
    }
    fn o_min(self, o: Self) -> Self {
        if self < o { self } else { o }
    }
    fn o_max(self, o: Self) -> Self {
        if self > o { self } else { o }
    }
    fn o_sqrt(self) -> Self {
        libm::sqrt(self)
    }
    fn o_cbrt(self) -> Self {
        libm::cbrt(self)
    }
    fn o_powf(self, p: Self) -> Self {
        libm::pow(self, p)
    }
    fn bits(self) -> u64 {
        self.to_bits()
    }
    fn from_f64_old(v: f64) -> Self {
        v
    }
}

/// Edge values plus every number of the unchanged f64 fixture file (read, never typed).
fn samples() -> Vec<f64> {
    let mut v = vec![
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -0.0,
        f64::MIN_POSITIVE,
        f64::MIN_POSITIVE / 4.0,
        -f64::MIN_POSITIVE / 4.0,
        f64::from(f32::MIN_POSITIVE) / 8.0,
        f64::MAX,
        -f64::MAX,
        f64::EPSILON,
        1.0,
        -1.0,
        0.5,
        2.0,
    ];
    let text = fs::read_to_string(root().join("tests/fixtures/values.tsv")).unwrap();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        for tok in line.split_whitespace() {
            if let Ok(x) = tok.parse::<f64>() {
                v.push(x);
                v.push(-x);
            }
        }
    }
    v
}

fn compare<T: Float + Old>() {
    let xs: Vec<T> = samples().into_iter().map(T::from_f64_old).collect();
    assert!(xs.len() > 100, "fixture values were not read");
    for &x in &xs {
        assert_eq!(x.abs().bits(), x.o_abs().bits());
        assert_eq!(x.sqrt().bits(), x.o_sqrt().bits());
        assert_eq!(x.cbrt().bits(), x.o_cbrt().bits());
        assert_eq!(x.is_nan(), x.o_abs().bits() > T::INFINITY_BITS_HINT.bits());
    }
    for (i, &x) in xs.iter().enumerate() {
        for &y in xs.iter().skip(i % 7).step_by(5).take(40) {
            assert_eq!(x.min(y).bits(), x.o_min(y).bits());
            assert_eq!(x.max(y).bits(), x.o_max(y).bits());
            assert_eq!(x.powf(y).bits(), x.o_powf(y).bits());
        }
    }
    for s in samples() {
        assert_eq!(T::from_f64(s).bits(), T::from_f64_old(s).bits());
        assert_eq!(T::from_f64(s).to_f64().to_bits(), T::from_f64_old(s).to_f64().to_bits());
    }
}
