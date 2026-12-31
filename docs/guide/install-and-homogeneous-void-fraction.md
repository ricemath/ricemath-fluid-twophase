# Install the Rust crate and compute homogeneous void fraction

Add `ricemath-fluid-twophase` to a Rust project and compute the homogeneous void fraction (gas volume fraction, unitless) and mixture density (kg/m³) of gas-liquid flow. The homogeneous model assumes equal phase velocities (slip ratio 1, no slip).

## Add the dependency from a local checkout

Add version 0.1.2 with `cargo add ricemath-fluid-twophase@0.1.2`. If the registry does not have this version, build it from the source:

```toml
[dependencies]
ricemath-fluid-twophase = { path = "../ricemath-fluid-twophase" }
```

## Compute void fraction and density from mass quality

```rust
use ricemath_fluid_twophase::{Error, Phases, homogeneous_density, homogeneous_void_fraction};

// Illustrative densities in kg/m^3 and viscosities in Pa s.
let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
let x = 0.01; // Gas mass quality.
println!("void fraction {:.4}", homogeneous_void_fraction(x, phases)?);
println!("density {:.2} kg/m^3", homogeneous_density(x, phases)?);
Ok::<(), Error>(())
```

Run it in a function returning `Result<(), Error>`. It prints: void fraction 0.9099, density 90.99 kg/m^3.

## Check the inputs and their ranges

| Input | Unit | Valid range |
|---|---|---|
| `x` | unitless | [0, 1] |
| `rho_liquid`, `rho_gas` | kg/m³ | > 0, `rho_gas < rho_liquid` |
| `mu_liquid`, `mu_gas` | Pa s | > 0, `mu_gas <= mu_liquid` |

## Handle errors

Both functions and `Phases::new` return `Result`. See [error handling](handle-errors-inputs-and-precision.md).

## Check the accuracy

Worst error in [the validation report](../validation-report.json), f64 / f32, in machine epsilon times the fixture row's scale (not a percentage): void fraction 0.63 / 0.83, density 0.89 / 0.81.

## Avoid pitfalls

- A mass quality of 0.01 can give a void fraction above 0.9: do not swap mass and volume fractions.
- The crate has no fluid property tables: supply the properties at your conditions.

## Related

[Void fraction correlations](void-fraction-and-mixture-properties.md), [guide index](index.md). Spec: [basic](../../spec/basic.yaml).
