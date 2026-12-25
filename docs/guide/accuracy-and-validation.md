# Check the accuracy and validation of the two-phase flow functions

How accurate are the void fraction and pressure gradient functions in `f32` and `f64`? The numbers here measure numerical error against reference values of the same formulas, not agreement with experiments.

## Compare f32 with f64 for one input

```rust
use ricemath_fluid_twophase::{Error, Phases, homogeneous_void_fraction};

let single = Phases::new(1000.0_f32, 1.0, 1e-3, 1.8e-5)?;
let double = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
println!("f32 {:.5}", homogeneous_void_fraction(0.01, single)?);
println!("f64 {:.5}", homogeneous_void_fraction(0.01, double)?);
Ok::<(), Error>(())
```

Run it in a function returning `Result<(), Error>`. It prints: f32 0.90992, f64 0.90992.

## Read the validation report

[docs/validation-report.json](../validation-report.json) covers each function that has reference rows, in `f64` and, where there are `f32` reference rows, in `f32`. The first 31 functions have 3,578 fixture replays per type (644 expected errors for f64, 658 for f32). `worst` is the error in machine epsilon times the fixture row's scale; each fixture row has its own bound.

The largest `worst` values are, in f64, `drift_flux_quality` 13.0 and `lockhart_martinelli_xtt` 7.2; in f32, `drift_flux_quality` 26.3 and `lockhart_martinelli_void_fraction` 20.9.

## Know the validation routes

- O: mpmath at 70 digits. An independent route S at 120 digits checks it during generation.
- X: called `fluids` values or numpy forms (2,892 comparisons in f64, 2,878 in f32). Friedel uses numpy because `fluids` differs by about 0.3 % ([PROVENANCE.md](../../PROVENANCE.md)).
- P: properties such as endpoints, monotonicity and inverse pairs; the report does not count them.

## Avoid pitfalls

- No comparison with measured void fractions or pressure drops is recorded ([PLAN.md](../../PLAN.md)).
- The correlation coefficients are the commonly quoted forms; no paper was read to check them.

## Related

[Citations and licence](citations-and-licence.md), [errors and precision](handle-errors-inputs-and-precision.md), [guide index](index.md).
