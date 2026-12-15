//! Tests of the batch functions: each lane has the bits or the error of the scalar function,
//! in f64 and f32; lane counts at the chunk edges; bad lanes; length errors.

mod common;

use ricemath_fluid_twophase::{
    BatchError, Error, Float, Phases, batch_kernel, homogeneous_density, homogeneous_density_batch,
    homogeneous_void_fraction, homogeneous_void_fraction_batch, mcadams_viscosity,
    mcadams_viscosity_batch, slip_void_fraction, slip_void_fraction_batch,
};

type Out<T> = Vec<Result<T, Error>>;
type Scalar<T> = fn(T, Phases<T>, T) -> Result<T, Error>;
type Batch<T> = fn(&[T], Phases<T>, &[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

/// The bits of a lane (f32 widens exactly), or its error.
fn bits<T: Float>(r: &Result<T, Error>) -> Result<u64, Error> {
    r.map(|v| v.to_f64().to_bits())
}

/// The four functions as (name, scalar, batch); the slip argument is ignored by three.
fn functions<T: Float>() -> [(&'static str, Scalar<T>, Batch<T>); 4] {
    [
        (
            "homogeneous_void_fraction",
            |x, p, _| homogeneous_void_fraction(x, p),
            |x, p, _, o| homogeneous_void_fraction_batch(x, p, o),
        ),
        (
            "homogeneous_density",
            |x, p, _| homogeneous_density(x, p),
            |x, p, _, o| homogeneous_density_batch(x, p, o),
        ),
        (
            "mcadams_viscosity",
            |x, p, _| mcadams_viscosity(x, p),
            |x, p, _, o| mcadams_viscosity_batch(x, p, o),
        ),
        (
            "slip_void_fraction",
            |x, p, s| slip_void_fraction(x, p, s),
            slip_void_fraction_batch,
        ),
    ]
}

fn phases<T: Float>() -> Phases<T> {
    Phases::new(
        T::from_f64(958.35),
        T::from_f64(0.5975),
        T::from_f64(2.82e-4),
        T::from_f64(1.227e-5),
    )
    .unwrap()
}

/// Runs the batch on `x` and `slip` and checks each lane against the scalar function.
fn check_lanes<T: Float>(x: &[T], slip: &[T]) {
    for (name, scalar, batch) in functions::<T>() {
        let p = phases::<T>();
        let mut out: Out<T> = vec![Ok(T::ZERO); x.len()];
        batch(x, p, slip, &mut out).unwrap();
        for i in 0..x.len() {
            assert_eq!(
                bits(&out[i]),
                bits(&scalar(x[i], p, slip[i])),
                "{name} lane {i}"
            );
        }
    }
}

fn lanes<T: Float>(n: usize) -> (Vec<T>, Vec<T>) {
    let f = |i: usize| f64::from(u32::try_from(i).unwrap());
    let d = f(n.max(1));
    let x = (0..n).map(|i| T::from_f64((f(i) + 0.5) / d)).collect();
    let s = (0..n).map(|i| T::from_f64(1.0 + f(i) * 0.37)).collect();
    (x, s)
}

fn fixture_rows<T: Float>() {
    let t = common::Table::read::<T>();
    let (cf, ce) = (t.col("function"), t.col("error"));
    let mut rows = 0;
    for (name, scalar, batch) in functions::<T>() {
        for r in t.rows.iter().filter(|r| r[cf] == name) {
            let a = common::args::<T>(&t, r);
            let Ok(p) = common::phases(&a, 1) else {
                continue;
            };
            let slip = a.get(5).copied().unwrap_or(T::ONE);
            let mut out: Out<T> = vec![Ok(T::ZERO); 9];
            batch(&[a[0]; 9], p, &[slip; 9], &mut out).unwrap();
            for result in &out {
                assert_eq!(
                    bits(result),
                    bits(&scalar(a[0], p, slip)),
                    "{name} {:?}",
                    r[ce]
                );
            }
            rows += 1;
        }
    }
    assert!(rows > 300);
}

#[test]
fn fixture_rows_f64() {
    fixture_rows::<f64>();
}

#[test]
fn fixture_rows_f32() {
    fixture_rows::<f32>();
}

#[test]
fn lane_counts() {
    for n in [0, 1, 2, 3, 4, 5, 7, 8, 9, 63, 64, 65, 200] {
        let (x, s) = lanes::<f64>(n);
        check_lanes(&x, &s);
        let (x, s) = lanes::<f32>(n);
        check_lanes(&x, &s);
    }
}

#[test]
fn one_bad_lane() {
    for bad in [f64::NAN, f64::INFINITY, -0.5, 1.5] {
        for n in [1, 65, 200] {
            let (mut x, mut s) = lanes::<f64>(n);
            x[n - 1] = bad;
            s[n / 2] = f64::NAN;
            check_lanes(&x, &s);
            let (mut x, s) = lanes::<f32>(n);
            x[n / 2] = conv::<f32>(bad);
            check_lanes(&x, &s);
            let p = phases::<f64>();
            let mut out: Out<f64> = vec![Ok(0.0); n];
            homogeneous_density_batch(
                &x.iter().map(|v| f64::from(*v)).collect::<Vec<_>>(),
                p,
                &mut out,
            )
            .unwrap();
            let errors = out.iter().filter(|r| r.is_err()).count();
            assert_eq!(errors, 1, "only the bad lane fails");
        }
    }
}

#[test]
fn length_errors_write_nothing() {
    let p = phases::<f64>();
    let x = [0.1, 0.2, 0.3];
    let mark = Err(Error::NoValue { reason: "mark" });
    let mut short = [mark; 2];
    let want = Err(BatchError::LengthMismatch {
        expected: 3,
        got: 2,
    });
    assert_eq!(homogeneous_void_fraction_batch(&x, p, &mut short), want);
    assert_eq!(homogeneous_density_batch(&x, p, &mut short), want);
    assert_eq!(mcadams_viscosity_batch(&x, p, &mut short), want);
    assert_eq!(slip_void_fraction_batch(&x, p, &[1.0; 3], &mut short), want);
    assert_eq!(short, [mark; 2]);
    let mut long = [mark; 4];
    let want = Err(BatchError::LengthMismatch {
        expected: 3,
        got: 4,
    });
    assert_eq!(homogeneous_density_batch(&x, p, &mut long), want);
    assert_eq!(long, [mark; 4]);
    let mut out = [mark; 3];
    let want = Err(BatchError::LengthMismatch {
        expected: 3,
        got: 1,
    });
    assert_eq!(slip_void_fraction_batch(&x, p, &[1.0], &mut out), want);
    assert_eq!(out, [mark; 3]);
    assert!(
        BatchError::LengthMismatch {
            expected: 3,
            got: 1,
        }
        .to_string()
        .contains("length mismatch")
    );
}

#[test]
fn kernel_matches_cpu() {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    let avx2 =
        option_env!("RICEMATH_FORCE_SCALAR").is_none() && std::is_x86_feature_detected!("avx2");
    #[cfg(not(all(feature = "simd", feature = "std", target_arch = "x86_64")))]
    let avx2 = false;
    let expected = if avx2 { "avx2" } else { "scalar" };
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    let expected = if option_env!("RICEMATH_FORCE_SCALAR").is_none() {
        "neon"
    } else {
        expected
    };
    assert_eq!(batch_kernel(), expected);
}

#[test]
fn vector_edge_lanes_and_unaligned_slices() {
    for n in [9, 65] {
        let (mut x, mut slip) = lanes::<f64>(n + 1);
        for (lane, value) in x.iter_mut().skip(1).zip([
            -0.0,
            0.0,
            1.0,
            f64::from_bits(1),
            f64::MIN_POSITIVE,
            f64::NAN,
            -1.0,
        ]) {
            *lane = value;
        }
        for (lane, value) in slip.iter_mut().skip(1).zip([
            0.0,
            -0.0,
            f64::INFINITY,
            f64::NAN,
            -1.0,
            f64::MIN_POSITIVE,
        ]) {
            *lane = value;
        }
        check_lanes(&x[1..], &slip[1..]);
        let mut x: Vec<f32> = x.into_iter().map(conv).collect();
        let mut slip: Vec<f32> = slip.into_iter().map(conv).collect();
        // Narrow values must remain nonzero to exercise subnormal f32 arithmetic.
        x[n - 1] = f32::MIN_POSITIVE;
        x[n] = f32::from_bits(1);
        slip[n - 1] = f32::from_bits(1);
        slip[n] = f32::MIN_POSITIVE;
        check_lanes(&x[1..], &slip[1..]);
    }
}

fn conv<T: Float>(v: f64) -> T {
    T::from_f64(v)
}
