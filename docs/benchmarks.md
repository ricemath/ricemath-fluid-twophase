# Batch benchmarks

Measured on 2026-12-15 with an Intel Xeon E5-2699 v4 (Broadwell) processor.
Compiler: `rustc 1.100.1 (20ddd0171 2026-11-25)`.
Target: `x86_64-unknown-linux-gnu`. The SIMD run reported `avx2`.
No ARM64 performance measurement was made.

Repeat from the repository root:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench batch batch_timings -- --ignored --nocapture
nice -n 10 cargo test --offline --locked -j 2 --release --features simd --bench batch batch_timings -- --ignored --nocapture
```

Leave `RICEMATH_FORCE_SCALAR` unset. Use the default compiler target settings.
The first command prints the scalar loop and scalar batch times.
The second prints the scalar loop and the active batch kernel times.
Check the Kernel column. A `scalar` entry means that SIMD was not used.

The table uses nanoseconds per element. Lower is faster.
The scalar loop and scalar batch columns come from the first command.
The SIMD batch column comes from the second command.
Each time is the median of five samples of at least 20 ms each.
Each sample repeats the full call. A warm-up call runs before each set.
The timer excludes allocation and the check for equal result bits.
The input repeats 997 interior qualities, from 0.5/997 to 996.5/997.
Slip is 1 plus quality. Both paths write a Result for each element.
Phase properties are shared: densities 1000 and 1, viscosities 0.001 and 0.000018.
The benchmark uses black_box on inputs and outputs to retain the work.

| Function | Type | Elements | Scalar loop | Scalar batch | SIMD batch |
|---|---|---|---|---|---|
| `homogeneous_void_fraction` | f32 | 64 | 14.594 | 5.203 | 6.500 |
| `homogeneous_void_fraction` | f32 | 1000 | 10.715 | 6.615 | 4.805 |
| `homogeneous_void_fraction` | f32 | 100000 | 14.760 | 6.717 | 7.992 |
| `homogeneous_density` | f32 | 64 | 12.641 | 7.297 | 9.047 |
| `homogeneous_density` | f32 | 1000 | 16.537 | 7.312 | 7.962 |
| `homogeneous_density` | f32 | 100000 | 14.720 | 5.725 | 6.650 |
| `mcadams_viscosity` | f32 | 64 | 11.312 | 4.062 | 4.125 |
| `mcadams_viscosity` | f32 | 1000 | 15.225 | 5.054 | 4.851 |
| `mcadams_viscosity` | f32 | 100000 | 17.362 | 5.227 | 5.997 |
| `slip_void_fraction` | f32 | 64 | 12.219 | 8.438 | 11.141 |
| `slip_void_fraction` | f32 | 1000 | 11.837 | 6.506 | 10.462 |
| `slip_void_fraction` | f32 | 100000 | 12.677 | 7.395 | 13.882 |
| `homogeneous_void_fraction` | f64 | 64 | 12.578 | 8.531 | 9.484 |
| `homogeneous_void_fraction` | f64 | 1000 | 11.571 | 5.919 | 8.468 |
| `homogeneous_void_fraction` | f64 | 100000 | 14.302 | 6.505 | 6.704 |
| `homogeneous_density` | f64 | 64 | 13.094 | 6.656 | 6.031 |
| `homogeneous_density` | f64 | 1000 | 9.437 | 6.084 | 6.614 |
| `homogeneous_density` | f64 | 100000 | 12.867 | 5.729 | 7.933 |
| `mcadams_viscosity` | f64 | 64 | 12.609 | 7.234 | 7.969 |
| `mcadams_viscosity` | f64 | 1000 | 16.757 | 6.353 | 8.082 |
| `mcadams_viscosity` | f64 | 100000 | 12.482 | 8.730 | 6.996 |
| `slip_void_fraction` | f64 | 64 | 13.234 | 9.047 | 5.969 |
| `slip_void_fraction` | f64 | 1000 | 14.675 | 6.967 | 7.123 |
| `slip_void_fraction` | f64 | 100000 | 12.981 | 6.989 | 8.369 |

SIMD gave less gain than expected. It was slower than the scalar batch in many rows.
There is no consistent SIMD speed gain in this run.
Batch calls include lane checks, dispatch, and Result writes.
Vector arithmetic speeds up only part of that work.
Processor load and clock changes can affect these short samples.
Repeat the commands for the target workload before you select a path.
The scalar function defines each result. Batch results have the same bits.

Run the table and README regression with:

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch benchmark_document_has_complete_table
```

## Plain scalar calls

This table gives the time of one plain call (no uncertainty) at the head of the row
`TWOPH-UNCERTAIN-01`. It is the reference for later work that adds uncertain numbers.
A caller who does not want uncertainty must see no change in these times.

Method: `cargo test --offline --locked --release --bench plain_calls plain_call_timings -- --ignored --nocapture`.
Each sample runs 2,000,000 calls in a loop. The quality cycles through 997 interior values,
(i + 0.5) / 997. Phase properties: densities 1000 and 1, viscosities 0.001 and 0.000018.
The loop passes inputs and outputs through black_box and sums the results.
The time is the median of five samples after one warm-up run, in nanoseconds per call,
and includes the loop and the sum. Default compiler target settings, no SIMD feature.
Processor: Intel Xeon E5-2699 v4 (Broadwell). Short samples vary by several nanoseconds
from run to run; compare only runs on the same processor.

| Plain function | Type | ns per call |
|---|---|---|
| homogeneous_void_fraction | f64 | 12.526 |
| homogeneous_void_fraction | f32 | 8.222 |
| homogeneous_density | f64 | 7.107 |
| homogeneous_density | f32 | 8.321 |
| mcadams_viscosity | f64 | 7.140 |
| mcadams_viscosity | f32 | 8.477 |
