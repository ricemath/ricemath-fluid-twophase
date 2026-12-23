//! Dependency-free time per call of the three most used plain scalar functions.
//! Run the ignored test in release mode (see `docs/benchmarks.md`).

use core::hint::black_box;
use ricemath_fluid_twophase::{
    Phases, homogeneous_density, homogeneous_void_fraction, mcadams_viscosity,
};
use std::time::Instant;

const CALLS: u32 = 2_000_000;
const SAMPLES: usize = 5;

fn median_ns(mut run: impl FnMut() -> f64) -> f64 {
    black_box(run());
    let mut times: Vec<f64> = (0..SAMPLES)
        .map(|_| {
            let start = Instant::now();
            black_box(run());
            start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS)
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times.get(SAMPLES / 2).copied().unwrap_or(0.0)
}

fn loop_sum<T: ricemath_fluid_twophase::Float>(
    f: impl Fn(T, Phases<T>) -> Result<T, ricemath_fluid_twophase::Error>,
    phases: Phases<T>,
) -> f64 {
    let mut acc = 0.0;
    for i in 0..CALLS {
        let x = T::from_f64((f64::from(i % 997) + 0.5) / 997.0);
        if let Ok(v) = f(black_box(x), black_box(phases)) {
            acc += v.to_f64();
        }
    }
    acc
}

#[test]
fn calls_are_finite() {
    // Given one call of each timed function, when run, then each returns Ok.
    let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
    assert!(homogeneous_void_fraction(0.5, p).is_ok());
    assert!(homogeneous_density(0.5, p).is_ok());
    assert!(mcadams_viscosity(0.5, p).is_ok());
}

#[test]
#[ignore = "timing run, use --release --ignored --nocapture"]
fn plain_call_timings() {
    let p64 = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
    let p32 = Phases::new(1000.0_f32, 1.0, 1e-3, 1.8e-5).unwrap();
    println!("| Function | Type | ns per call |\n|---|---|---|");
    let t = median_ns(|| loop_sum(homogeneous_void_fraction::<f64>, p64));
    println!("| `homogeneous_void_fraction` | f64 | {t:.3} |");
    let t = median_ns(|| loop_sum(homogeneous_void_fraction::<f32>, p32));
    println!("| `homogeneous_void_fraction` | f32 | {t:.3} |");
    let t = median_ns(|| loop_sum(homogeneous_density::<f64>, p64));
    println!("| `homogeneous_density` | f64 | {t:.3} |");
    let t = median_ns(|| loop_sum(homogeneous_density::<f32>, p32));
    println!("| `homogeneous_density` | f32 | {t:.3} |");
    let t = median_ns(|| loop_sum(mcadams_viscosity::<f64>, p64));
    println!("| `mcadams_viscosity` | f64 | {t:.3} |");
    let t = median_ns(|| loop_sum(mcadams_viscosity::<f32>, p32));
    println!("| `mcadams_viscosity` | f32 | {t:.3} |");
}
