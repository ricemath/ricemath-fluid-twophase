//! Dependency-free batch timings. Run the ignored test in release mode.

use core::hint::black_box;
use ricemath_fluid_twophase::{
    BatchError, Error, Float, Phases, batch_kernel, homogeneous_density, homogeneous_density_batch,
    homogeneous_void_fraction, homogeneous_void_fraction_batch, mcadams_viscosity,
    mcadams_viscosity_batch, slip_void_fraction, slip_void_fraction_batch,
};
use std::io::{self, Write};
use std::time::{Duration, Instant};

const FUNCTIONS: [&str; 4] = [
    "homogeneous_void_fraction",
    "homogeneous_density",
    "mcadams_viscosity",
    "slip_void_fraction",
];
const SIZES: [usize; 3] = [64, 1_000, 100_000];

#[test]
fn benchmark_document_has_complete_table() -> Result<(), Box<dyn std::error::Error>> {
    // Given the document, when parsed, then each function, type and size has three timings.
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(
        doc.contains("| Function | Type | Elements | Scalar loop | Scalar batch | SIMD batch |")
    );
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), FUNCTIONS.len() * 2 * SIZES.len());
    for function in FUNCTIONS {
        for precision in ["f32", "f64"] {
            for size in SIZES {
                let prefix = format!("| `{function}` | {precision} | {size} | ");
                let matching: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matching.len(), 1, "missing or repeated row: {prefix}");
                let Some(row) = matching.first() else {
                    return Err("missing row".into());
                };
                let columns: Vec<_> = row.split('|').map(str::trim).collect();
                assert_eq!(columns.len(), 8);
                for value in columns.iter().skip(4).take(3) {
                    let timing: f64 = value.parse()?;
                    assert!(timing.is_finite() && timing > 0.0);
                }
            }
        }
    }
    assert!(doc.contains("--release --bench batch"));
    assert!(doc.contains("--features simd"));
    assert!(doc.contains("--ignored --nocapture"));
    let readme = std::fs::read_to_string("README.md")?;
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits"));
    Ok(())
}

// Median of five samples. Allocation and correctness checks are outside the timer.
fn time(mut run: impl FnMut()) -> Duration {
    run();
    let mut samples = [Duration::ZERO; 5];
    for sample in &mut samples {
        let start = Instant::now();
        let mut repeats = 0_u32;
        while start.elapsed() < Duration::from_millis(20) {
            run();
            repeats += 1;
        }
        *sample = start.elapsed() / repeats;
    }
    samples.sort_unstable();
    samples.into_iter().nth(2).unwrap_or_default()
}

type Scalar<T> = fn(T, Phases<T>, T) -> Result<T, Error>;
type Batch<T> = fn(&[T], Phases<T>, &[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

fn measure<T: Float>(precision: &str, writer: &mut impl Write) -> io::Result<()> {
    let phases = Phases::new(
        T::from_f64(1000.0),
        T::ONE,
        T::from_f64(0.001),
        T::from_f64(0.000018),
    )
    .map_err(io::Error::other)?;
    let functions: [(Scalar<T>, Batch<T>); 4] = [
        (
            |x, p, _| homogeneous_void_fraction(x, p),
            |x, p, _, out| homogeneous_void_fraction_batch(x, p, out),
        ),
        (
            |x, p, _| homogeneous_density(x, p),
            |x, p, _, out| homogeneous_density_batch(x, p, out),
        ),
        (
            |x, p, _| mcadams_viscosity(x, p),
            |x, p, _, out| mcadams_viscosity_batch(x, p, out),
        ),
        (slip_void_fraction, slip_void_fraction_batch),
    ];
    for (name, (scalar, batch)) in FUNCTIONS.into_iter().zip(functions) {
        for count in SIZES {
            // A repeating set of interior qualities and positive slip ratios.
            let x: Vec<_> = (0..count)
                .map(|i| {
                    let residue = u32::try_from(i % 997).unwrap_or_default();
                    T::from_f64((f64::from(residue) + 0.5) / 997.0)
                })
                .collect();
            let slip: Vec<_> = x.iter().map(|&x| T::ONE + x).collect();
            let mut scalar_out = vec![Ok(T::ZERO); count];
            let mut batch_out = scalar_out.clone();
            let mut scalar_run = || {
                for ((out, &x), &s) in scalar_out
                    .iter_mut()
                    .zip(black_box(&x))
                    .zip(black_box(&slip))
                {
                    *out = scalar(x, black_box(phases), s);
                }
                black_box(&scalar_out);
            };
            scalar_run();
            let scalar_time = time(&mut scalar_run);
            batch(&x, phases, &slip, &mut batch_out).map_err(io::Error::other)?;
            for (expected, actual) in scalar_out.iter().zip(&batch_out) {
                let expected = (*expected)
                    .map_err(io::Error::other)?
                    .to_f64()
                    .to_bits();
                let actual = (*actual)
                    .map_err(io::Error::other)?
                    .to_f64()
                    .to_bits();
                assert_eq!(expected, actual);
            }
            let batch_time = time(|| {
                assert!(
                    batch(
                        black_box(&x),
                        black_box(phases),
                        black_box(&slip),
                        &mut batch_out
                    )
                    .is_ok()
                );
                black_box(&batch_out);
            });
            let lanes = f64::from(u32::try_from(count).map_err(io::Error::other)?);
            writeln!(
                writer,
                "| `{name}` | {precision} | {count} | {} | {:.3} | {:.3} |",
                batch_kernel(),
                scalar_time.as_secs_f64() * 1e9 / lanes,
                batch_time.as_secs_f64() * 1e9 / lanes
            )?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "manual release timing; run once without simd and once with simd"]
fn batch_timings() -> io::Result<()> {
    let mut writer = io::stdout().lock();
    writeln!(
        writer,
        "| Function | Type | Elements | Kernel | Scalar ns/element | Batch ns/element |"
    )?;
    measure::<f32>("f32", &mut writer)?;
    measure::<f64>("f64", &mut writer)
}
