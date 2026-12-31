# ricemath-fluid-twophase

See the [worked examples](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/examples.md) for complete engineering calculations.

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/vb/README.md)

This library does calculations for a gas and a liquid that flow together in a pipe. Steam and water in a boiler tube are one example. Air and water in a pipe are another. Engineers must know how much of the pipe the gas fills, how fast each part moves, and how much pressure the flow loses. These numbers decide the size of pumps and pipes. You give the library the density and viscosity of each part and a few facts about the flow. It gives you a number, or an error that names the input that is wrong. For example: 1 percent of the mass of a flow of water and air is air. You ask how much of the pipe cross-section the air fills. The library answers 0.91. So the air fills 91 percent of the pipe, although it is only 1 percent of the mass.

- The crate is `no_std`.
- It does not allocate memory.
- With default features, it has no unsafe code.
- It works with `f32` and `f64`.
- It gives the same bits on every platform.
- A native Ada 2022 port is in `ada/`. Read [the Ada page](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md); the Ada page for its Alire install command and source build steps. Its forms with measured inputs (package `Ricemath_Fluid_Twophase.Measured`) need the C library `ricemath-fluid-twophase-capi`, and so does any program that links them. Link line: `-largs -L target/release -lricemath_fluid_twophase_capi -lm -ldl -lpthread`.

## Install

Perl users can run `cpanm Math::RiceMath::FluidTwophase`. See [docs/perl.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md#install).

Go users can run `go get ricemath.com/fluid-twophase@latest`. See https://pkg.go.dev/ricemath.com/fluid-twophase for the package page.

Run this command in your project:

```sh
cargo add ricemath-fluid-twophase
```

Or add this line to `Cargo.toml`:

```toml
ricemath-fluid-twophase = "0.1"
```

- The crate needs Rust 1.85 or newer (edition 2024).
- It works on every platform that Rust supports. It also works on targets without the standard library.
- For `no_std`, set `default-features = false` on the dependency. The crate then needs no allocator and no operating system.
- The crate has two dependencies. `libm` supplies the transcendental functions (for example `exp` and `ln`). `ricemath-core` (imported as `num_core`) supplies the shared `Float` trait for the real-number arithmetic and the shared measured-value types.

Import what you need at the top of your file:

```rust
use ricemath_fluid_twophase::{Error, Phases, homogeneous_void_fraction};
```

## SIMD batches

The `simd` feature is off by default. Turn it on in `Cargo.toml`:

```toml
ricemath-fluid-twophase = { version = "0.1", features = ["simd"] }
```

It adds AVX2 kernels on x86-64 with CPU support and NEON kernels on ARM64.
They serve `homogeneous_void_fraction_batch`, `homogeneous_density_batch`,
`mcadams_viscosity_batch`, and `slip_void_fraction_batch`, for `f32` and `f64`.
Other targets use scalar kernels. On x86-64, AVX2 detection needs the `std` feature.
Call `batch_kernel()` to check the active kernel: it returns `scalar` without available SIMD, `avx2` on supported x86-64, or `neon` on supported ARM64.
Each batch result has the same bits as its scalar function. Errors also stay the same.
The SIMD kernels use unsafe intrinsics. Without `simd`, the crate forbids unsafe code.
Speed depends on the workload. See the [measured benchmarks](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/benchmarks.md).

## Quick start

This program gets a result. It uses sample phase properties (water and air). Use the properties of your fluid.

```rust
use ricemath_fluid_twophase::{
    Error, Phases, homogeneous_density, homogeneous_void_fraction,
};

fn main() -> Result<(), Error> {
    // Phase properties in SI units: kg/m^3 and Pa s.
    let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
    let x = 0.01; // Gas mass fraction, no unit.
    // Gas volume fraction, no unit.
    let alpha = homogeneous_void_fraction(x, phases)?;
    // Mixture density in kg/m^3.
    let density = homogeneous_density(x, phases)?;
    println!("void fraction {alpha:.4}");
    println!("density {density:.3} kg/m^3");
    Ok(())
}
```

It prints:

```text
void fraction 0.9099
density 90.992 kg/m^3
```

This program shows an error. The quality `x` must be from 0 to 1, and the program gives 1.5.

```rust
use ricemath_fluid_twophase::{Phases, homogeneous_void_fraction};

fn main() {
    let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
    // The quality must be from 0 to 1. This value is wrong.
    match homogeneous_void_fraction(1.5, phases) {
        Ok(alpha) => println!("void fraction {alpha}"),
        Err(error) => println!("error: {error}"),
    }
}
```

It prints:

```text
error: invalid input x: outside its interval
```

## Numbers with an uncertainty

Read this section after the plain calls above. The plain calls do not change. If an input is measured, give it as a value and a standard deviation, in the order of the plain function:

```rust
use ricemath_fluid_twophase::{Phases, homogeneous_void_fraction};
use ricemath_fluid_twophase::basic::homogeneous_void_fraction_u;
use ricemath_fluid_twophase::uncertain::Measured;
let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
let plain = homogeneous_void_fraction(0.01, phases).unwrap();
let exact = Measured::exact;
let phases_u = Phases::new_u(
    exact(1000.0_f64), exact(1.0), exact(1e-3), exact(1.8e-5),
).unwrap();
let x = Measured::new(0.01, 0.002).unwrap();
let measured = homogeneous_void_fraction_u(x, phases_u).unwrap();
// measured.value has the bits of plain; measured.std_dev is 0.0166
```

Read the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

## Functions

The table is the index of all free functions of the crate. Each name links to its section below.
All return `Result<T, Error>`. Units below are SI examples; the crate accepts any consistent unit system.
`x` is gas mass quality, `alpha` is gas volume fraction, and slip is gas velocity / liquid velocity.
These quantities, friction factors, `c`, `c0`, and all multipliers are unitless.
`phases` supplies liquid and gas densities (kg/m³) and dynamic viscosities (Pa s) through `Phases::new`.
`G` denotes `mass_flux` (kg/(m² s)), `D` denotes `diameter` (m), `sigma` is surface tension (N/m),
and `g` is gravitational acceleration (m/s²). Every `dp_*` input is a gradient (Pa/m).

- [`homogeneous_void_fraction`](#homogeneous_void_fraction): returns Gas void fraction (unitless); inputs x, phases. Equal phase velocities.
- [`homogeneous_density`](#homogeneous_density): returns Mixture density (kg/m³); inputs x, phases. Homogeneous model.
- [`mcadams_viscosity`](#mcadams_viscosity): returns Mixture dynamic viscosity (Pa s); inputs x, phases. McAdams harmonic mixture.
- [`lockhart_martinelli_xtt`](#lockhart_martinelli_xtt): returns Xtt (unitless); inputs x, phases. Turbulent-turbulent parameter; `NoValue` at x = 0.
- [`slip_void_fraction`](#slip_void_fraction): returns Gas void fraction (unitless); inputs x, phases, slip. Converts mass quality using a specified velocity ratio.
- [`zivi_void_fraction`](#zivi_void_fraction): returns Gas void fraction (unitless); inputs x, phases. Zivi slip correlation.
- [`chisholm_void_fraction`](#chisholm_void_fraction): returns Gas void fraction (unitless); inputs x, phases. Chisholm slip correlation.
- [`smith_void_fraction`](#smith_void_fraction): returns Gas void fraction (unitless); inputs x, phases. Smith with `SMITH_K = 0.4`.
- [`armand_void_fraction`](#armand_void_fraction): returns Gas void fraction (unitless); inputs x, phases. Armand factor; single-phase endpoints are handled explicitly.
- [`lockhart_martinelli_void_fraction`](#lockhart_martinelli_void_fraction): returns Gas void fraction (unitless); inputs x, phases. Uses Xtt with the Butterworth-cited void relation.
- [`drift_flux_void_fraction`](#drift_flux_void_fraction): returns Gas void fraction (unitless); inputs x, phases, G, c0, drift_velocity (m/s). Zuber-Findlay form with supplied distribution and drift.
- [`rouhani_axelsson_void_fraction`](#rouhani_axelsson_void_fraction): returns Gas void fraction (unitless); inputs x, phases, sigma, G, g. Rouhani-Axelsson in Steiner's form.
- [`martinelli_parameter`](#martinelli_parameter): returns X (unitless); inputs dp_liquid, dp_gas. Square root of the phase gradient ratio.
- [`chisholm_liquid_multiplier`](#chisholm_liquid_multiplier): returns Liquid multiplier phi_l² (unitless); inputs martinelli, c. Multiply the liquid-phase gradient.
- [`chisholm_gas_multiplier`](#chisholm_gas_multiplier): returns Gas multiplier phi_g² (unitless); inputs martinelli, c. Multiply the gas-phase gradient.
- [`lockhart_martinelli_gradient`](#lockhart_martinelli_gradient): returns Frictional gradient (Pa/m); inputs dp_liquid, dp_gas, c. Phase gradients use each phase's own mass flux.
- [`friedel_multiplier`](#friedel_multiplier): returns Liquid-only multiplier phi_lo² (unitless); inputs x, phases, sigma, G, D, f_liquid_only, f_gas_only, g. Multiply the liquid-only gradient at total mass flux; use one friction-factor convention.
- [`two_phase_froude_number`](#two_phase_froude_number): returns Froude number (unitless); inputs G, density (kg/m³), D, g. Supply homogeneous mixture density.
- [`homogeneous_void_fraction_batch`](#homogeneous_void_fraction_batch): returns Gas void fractions (unitless); inputs x slice, phases, out. Batch form; same bits as the single call.
- [`homogeneous_density_batch`](#homogeneous_density_batch): returns Mixture densities (kg/m³); inputs x slice, phases, out. Batch form; same bits as the single call.
- [`mcadams_viscosity_batch`](#mcadams_viscosity_batch): returns Mixture viscosities (Pa s); inputs x slice, phases, out. Batch form; same bits as the single call.
- [`slip_void_fraction_batch`](#slip_void_fraction_batch): returns Gas void fractions (unitless); inputs x slice, phases, slip slice, out. Batch form; same bits as the single call.
- [`batch_kernel`](#batch_kernel): returns `scalar`, `avx2` or `neon`; inputs none. `scalar` is used without SIMD support; `avx2` or `neon` is used when the `simd` feature and processor support it.
- [`two_phase_weber_number`](#two_phase_weber_number): returns Weber number (unitless); inputs G, density (kg/m³), D, sigma. Supply homogeneous mixture density.
- [`friction_gradient`](#friction_gradient): returns Single-phase frictional gradient (Pa/m); inputs darcy_f, G, D, density (kg/m³). Uses a Darcy friction factor.
- [`muller_steinhagen_heck_gradient`](#muller_steinhagen_heck_gradient): returns Frictional gradient (Pa/m); inputs x, dp_liquid_only, dp_gas_only. Both input gradients use total mass flux.
- [`void_weighted_density`](#void_weighted_density): returns Mixture density (kg/m³); inputs alpha, phases. Volume-weighted phase densities.
- [`momentum_density`](#momentum_density): returns Momentum density (kg/m³); inputs x, alpha, phases. Separated-flow momentum definition.
- [`hydrostatic_gradient`](#hydrostatic_gradient): returns Signed hydrostatic gradient (Pa/m); inputs alpha, phases, g, sin_angle (unitless). Sign follows the inclination sine.
- [`gas_velocity`](#gas_velocity): returns True gas velocity (m/s); inputs x, alpha, phases, G. Uses the gas area fraction.
- [`liquid_velocity`](#liquid_velocity): returns True liquid velocity (m/s); inputs x, alpha, phases, G. Uses the liquid area fraction.
- [`superficial_gas_velocity`](#superficial_gas_velocity): returns Superficial gas velocity (m/s); inputs x, phases, G. Gas flow divided by full pipe area.
- [`superficial_liquid_velocity`](#superficial_liquid_velocity): returns Superficial liquid velocity (m/s); inputs x, phases, G. Liquid flow divided by full pipe area.
- [`equilibrium_quality`](#equilibrium_quality): returns Equilibrium quality (unitless); inputs enthalpy, h_liquid, h_gas (J/kg). Result is not clamped to [0, 1].
- [`slip_quality`](#slip_quality): returns Gas mass quality (unitless); inputs alpha, phases, slip. Inverts `slip_void_fraction`.
- [`slip_ratio`](#slip_ratio): returns Gas/liquid velocity ratio (unitless); inputs x, alpha, phases. Requires both fractions strictly between 0 and 1.
- [`fauske_void_fraction`](#fauske_void_fraction): returns Gas void fraction (unitless); inputs x, phases. Slip ratio sqrt(rho_l / rho_g).
- [`huq_loth_void_fraction`](#huq_loth_void_fraction): returns Gas void fraction (unitless); inputs x, phases. Huq-Loth form; 1 at x = 1.
- [`baroczy_void_fraction`](#baroczy_void_fraction): returns Gas void fraction (unitless); inputs x, phases. Baroczy form with density and viscosity ratios.
- [`gregory_scott_void_fraction`](#gregory_scott_void_fraction): returns Gas void fraction (unitless); inputs x, phases. Drift-flux form with c0 = 1.19 and no drift velocity.
- [`nicklin_wilkes_davidson_void_fraction`](#nicklin_wilkes_davidson_void_fraction): returns Gas void fraction (unitless); inputs x, phases, G, D, g. Drift-flux form with c0 = 1.2.
- [`dix_void_fraction`](#dix_void_fraction): returns Gas void fraction (unitless); inputs x, phases, sigma, G, g. Drift-flux form with Dix's c0.
- [`rouhani_axelsson_2_void_fraction`](#rouhani_axelsson_2_void_fraction): returns Gas void fraction (unitless); inputs x, phases, sigma, G, D, g. Rouhani-Axelsson second form.
- [`chisholm_b_coefficient`](#chisholm_b_coefficient): returns Chisholm B (unitless); inputs gamma (unitless), G. Banded in gamma and G.
- [`chisholm_b_multiplier`](#chisholm_b_multiplier): returns Liquid-only multiplier phi_lo² (unitless); inputs x, dp_liquid_only, dp_gas_only, G. Chisholm B-coefficient method.
- [`chisholm_b_gradient`](#chisholm_b_gradient): returns Frictional gradient (Pa/m); inputs x, dp_liquid_only, dp_gas_only, G. Multiplier times the liquid-only gradient.
- [`gronnerud_multiplier`](#gronnerud_multiplier): returns Liquid-only multiplier phi_lo² (unitless); inputs x, phases, G, D, g. Gronnerud correlation.
- [`gronnerud_gradient`](#gronnerud_gradient): returns Frictional gradient (Pa/m); inputs x, phases, dp_liquid_only, G, D, g. Multiplier times the liquid-only gradient.
- [`acceleration_pressure_change`](#acceleration_pressure_change): returns Accelerational pressure change (Pa); inputs G, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out. Separated-flow momentum densities at inlet and outlet.
- [`homogeneous_acceleration_pressure_change`](#homogeneous_acceleration_pressure_change): returns Accelerational pressure change (Pa); inputs G, x_in, phases_in, x_out, phases_out. Homogeneous densities at inlet and outlet.
- [`total_superficial_velocity`](#total_superficial_velocity): returns Total superficial velocity (m/s); inputs x, phases, G. Sum of the gas and liquid superficial velocities.
- [`drift_flux_quality`](#drift_flux_quality): returns Gas mass quality (unitless); inputs alpha, phases, G, c0, drift_velocity (m/s). Inverts `drift_flux_void_fraction`.

The root also exposes `Phases`, `Float`, `Error`, `VERSION`, `SMITH_K`, and the Chisholm constants:
`CHISHOLM_C_TT = 20`, `CHISHOLM_C_VT = 12`, `CHISHOLM_C_TV = 10`, `CHISHOLM_C_VV = 5`.
The first suffix character describes liquid flow, the second gas flow: T means turbulent, V viscous.
`Phases::new` validates properties; its `rho_liquid`, `rho_gas`, `mu_liquid`, and `mu_gas` methods return them.

In each section below, `T` is `f32` or `f64`. Each function works with both types, and the example uses `f64`.
`Phases<T>` is the checked value that `Phases::new` makes. It holds the four numbers of the two phases.

Guides with more detail:

- [Compute void fraction and mixture properties](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/guide/void-fraction-and-mixture-properties.md)
- [Compute frictional pressure gradients](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/guide/two-phase-frictional-pressure-gradient.md)
- [Compute separated-flow density and phase velocities](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/guide/separated-flow-density-and-phase-velocities.md)
- [Compute quality and slip ratio](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/guide/quality-and-slip-ratio.md)
- [Guide index](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/guide/index.md)

#### Phases and the homogeneous model

### `Phases::new`

- **In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.

- **Call:**

  ```rust
  impl<T: Float> Phases<T> {
      pub fn new(
          rho_liquid: T,
          rho_gas: T,
          mu_liquid: T,
          mu_gas: T,
      ) -> Result<Self, Error>
  }
  ```

- **Inputs:**

  - `rho_liquid` (`T`, unit kg/m³): The density of the liquid. Limits: More than 0.
  - `rho_gas` (`T`, unit kg/m³): The density of the gas. Limits: More than 0 and less than `rho_liquid`.
  - `mu_liquid` (`T`, unit Pa s): The dynamic viscosity of the liquid. Limits: More than 0.
  - `mu_gas` (`T`, unit Pa s): The dynamic viscosity of the gas. Limits: More than 0 and not more than `mu_liquid`.

- **Result:** `Result<Phases<T>, Error>`. On success: A `Phases` value. The methods `rho_liquid()`, `rho_gas()`, `mu_liquid()` and `mu_gas()` give the four numbers back.

- **Errors:** A number is not finite or is 0 or less (`Error::InvalidInput`). The gas density is not less than the liquid density. The gas viscosity is more than the liquid viscosity. To correct it: change the input that the error names, so that it is in the limits of the table above.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  println!("{} {}", phases.rho_liquid(), phases.rho_gas());
  println!("{} {}", phases.mu_liquid(), phases.mu_gas());
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  1000 1
  0.001 0.000018
  ```

- **Method:** It checks each number and stores it without change.

### `slip_void_fraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

- **Call:**

  ```rust
  pub fn slip_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
      slip: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `slip` (`T`, no unit): The slip ratio. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`, with the name of the first bad input). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, slip_void_fraction};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = slip_void_fraction(0.1, phases, 2.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.9823182711198428
  ```

- **Method:** It balances the mass flow of each phase with the area that each phase fills.

### `homogeneous_void_fraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

- **Call:**

  ```rust
  pub fn homogeneous_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{
      Error, Phases, homogeneous_void_fraction,
  };

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = homogeneous_void_fraction(0.1, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.9910802775024776
  ```

- **Method:** It is the slip formula with a slip ratio of 1.

### `homogeneous_density`

- **In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

- **Call:**

  ```rust
  pub fn homogeneous_density<T: Float>(
      x: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The mixture density, in the density unit of `phases` (for example kg/m³).

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, homogeneous_density};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = homogeneous_density(0.1, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  9.910802775024777
  ```

- **Method:** It adds the volume of the gas and the volume of the liquid for one kilogram of mixture.

### `mcadams_viscosity`

- **In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

- **Call:**

  ```rust
  pub fn mcadams_viscosity<T: Float>(
      x: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, mcadams_viscosity};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = mcadams_viscosity(0.1, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.0001549053356282272
  ```

- **Method:** It uses the average of McAdams, which weights the viscosities by the mass shares.

### `lockhart_martinelli_xtt`

- **In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

- **Call:**

  ```rust
  pub fn lockhart_martinelli_xtt<T: Float>(
      x: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: More than 0 and not more than 1.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The Lockhart-Martinelli parameter `Xtt`, no unit.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The quality is 0, or the result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, lockhart_martinelli_xtt};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = lockhart_martinelli_xtt(0.1, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.34142161159144124
  ```

- **Method:** It uses the power-law form of Lockhart and Martinelli for turbulent liquid and turbulent gas.

#### Void fraction from a slip correlation

### `zivi_void_fraction`

- **In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

- **Call:**

  ```rust
  pub fn zivi_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, zivi_void_fraction};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = zivi_void_fraction(0.1, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.9174311926605505
  ```

- **Method:** It uses the slip ratio of Zivi, the cube root of the density ratio.

### `chisholm_void_fraction`

- **In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

- **Call:**

  ```rust
  pub fn chisholm_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, chisholm_void_fraction};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = chisholm_void_fraction(0.1, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.9170912018559452
  ```

- **Method:** It uses the slip ratio of Chisholm, which depends on the quality and the density ratio.

### `smith_void_fraction`

- **In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

- **Call:**

  ```rust
  pub fn smith_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, smith_void_fraction};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = smith_void_fraction(0.1, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.9230526330282977
  ```

- **Method:** It uses the slip ratio of Smith, with the constant `SMITH_K` (0.4).

### `armand_void_fraction`

- **In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

- **Call:**

  ```rust
  pub fn armand_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, armand_void_fraction};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = armand_void_fraction(0.1, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.8255698711595638
  ```

- **Method:** It multiplies the homogeneous void fraction by 0.833.

### `lockhart_martinelli_void_fraction`

- **In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

- **Call:**

  ```rust
  pub fn lockhart_martinelli_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type, for example at quality 0 (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{
      Error, Phases, lockhart_martinelli_void_fraction,
  };

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = lockhart_martinelli_void_fraction(0.1, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.884521051545783
  ```

- **Method:** It uses a power-law fit of the Lockhart-Martinelli parameter.

### `fauske_void_fraction`

- **In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

- **Call:**

  ```rust
  pub fn fauske_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, fauske_void_fraction};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = fauske_void_fraction(0.1, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.7784494130411815
  ```

- **Method:** It uses the slip ratio of Fauske, the square root of the density ratio.

### `huq_loth_void_fraction`

- **In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

- **Call:**

  ```rust
  pub fn huq_loth_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, huq_loth_void_fraction};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = huq_loth_void_fraction(0.1, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.9181426422126217
  ```

- **Method:** It uses the formula of Huq and Loth.

### `baroczy_void_fraction`

- **In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

- **Call:**

  ```rust
  pub fn baroczy_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type, for example at quality 0 (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, baroczy_void_fraction};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = baroczy_void_fraction(0.1, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.9122830288602135
  ```

- **Method:** It uses the power-law formula of Baroczy.

#### Void fraction from the drift-flux model

### `drift_flux_void_fraction`

- **In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

- **Call:**

  ```rust
  pub fn drift_flux_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
      mass_flux: T,
      c0: T,
      drift_velocity: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: More than 0.
  - `c0` (`T`, no unit): The distribution parameter. Limits: It tells how the gas spreads over the cross-section. No unit. 1 or more.
  - `drift_velocity` (`T`, unit m/s): The speed at which the gas rises through the liquid. Limits: 0 or more.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{
      Error, Phases, drift_flux_void_fraction,
  };

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = drift_flux_void_fraction(0.1, phases, 500.0, 1.2, 0.2)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.8231807704972013
  ```

- **Method:** It uses the drift-flux relation of Zuber and Findlay.

### `rouhani_axelsson_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

- **Call:**

  ```rust
  pub fn rouhani_axelsson_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
      sigma: T,
      mass_flux: T,
      g: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `sigma` (`T`, unit N/m): The surface tension of the liquid. Limits: More than 0.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: More than 0.
  - `g` (`T`, unit m/s²): The acceleration of gravity. Limits: More than 0 (9.81 on Earth).

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{
      Error, Phases, rouhani_axelsson_void_fraction,
  };

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = rouhani_axelsson_void_fraction(
      0.1,
      phases,
      0.07,
      500.0,
      9.81,
  )?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.8917349422472337
  ```

- **Method:** It uses the drift-flux relation with the spread and the drift speed of Rouhani and Axelsson, in the form of Steiner.

### `gregory_scott_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

- **Call:**

  ```rust
  pub fn gregory_scott_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{
      Error, Phases, gregory_scott_void_fraction,
  };

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = gregory_scott_void_fraction(0.1, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.8328405693298132
  ```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.19 and no drift.

### `nicklin_wilkes_davidson_void_fraction`

- **In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

- **Call:**

  ```rust
  pub fn nicklin_wilkes_davidson_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
      mass_flux: T,
      diameter: T,
      g: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: More than 0.
  - `diameter` (`T`, unit m): The inside diameter of the pipe. Limits: More than 0.
  - `g` (`T`, unit m/s²): The acceleration of gravity. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{
      Error, Phases, nicklin_wilkes_davidson_void_fraction,
  };

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = nicklin_wilkes_davidson_void_fraction(
      0.1,
      phases,
      500.0,
      0.05,
      9.81,
  )?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.8225696669409914
  ```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.2 and a drift speed that comes from the pipe diameter.

### `dix_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

- **Call:**

  ```rust
  pub fn dix_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
      sigma: T,
      mass_flux: T,
      g: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `sigma` (`T`, unit N/m): The surface tension of the liquid. Limits: More than 0.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: More than 0.
  - `g` (`T`, unit m/s²): The acceleration of gravity. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, dix_void_fraction};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = dix_void_fraction(0.1, phases, 0.07, 500.0, 9.81)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.9060220310301556
  ```

- **Method:** It uses the drift-flux relation of Dix.

### `rouhani_axelsson_2_void_fraction`

- **In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

- **Call:**

  ```rust
  pub fn rouhani_axelsson_2_void_fraction<T: Float>(
      x: T,
      phases: Phases<T>,
      sigma: T,
      mass_flux: T,
      diameter: T,
      g: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `sigma` (`T`, unit N/m): The surface tension of the liquid. Limits: More than 0.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: More than 0.
  - `diameter` (`T`, unit m): The inside diameter of the pipe. Limits: More than 0.
  - `g` (`T`, unit m/s²): The acceleration of gravity. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{
      Error, Phases, rouhani_axelsson_2_void_fraction,
  };

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = rouhani_axelsson_2_void_fraction(
      0.1,
      phases,
      0.07,
      500.0,
      0.05,
      9.81,
  )?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.8147383286988942
  ```

- **Method:** It uses the drift-flux relation of Rouhani and Axelsson, form II.

### `drift_flux_quality`

- **In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

- **Call:**

  ```rust
  pub fn drift_flux_quality<T: Float>(
      alpha: T,
      phases: Phases<T>,
      mass_flux: T,
      c0: T,
      drift_velocity: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `alpha` (`T`, no unit): The void fraction. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: More than 0.
  - `c0` (`T`, no unit): The distribution parameter. Limits: 1 or more.
  - `drift_velocity` (`T`, unit m/s): The speed at which the gas rises through the liquid. Limits: 0 or more.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The quality, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). No quality gives that void fraction, or the quality would be more than 1 (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, drift_flux_quality};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = drift_flux_quality(0.5, phases, 500.0, 1.2, 0.2)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.001997004493260109
  ```

- **Method:** It solves the drift-flux relation for the quality.

#### Flow quantities

### `total_superficial_velocity`

- **In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

- **Call:**

  ```rust
  pub fn total_superficial_velocity<T: Float>(
      x: T,
      phases: Phases<T>,
      mass_flux: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: 0 or more.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The total superficial velocity, in m/s.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{
      Error, Phases, total_superficial_velocity,
  };

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = total_superficial_velocity(0.1, phases, 500.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  50.45
  ```

- **Method:** It adds the two superficial velocities.

### `superficial_gas_velocity`

- **In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:**

  ```rust
  pub fn superficial_gas_velocity<T: Float>(
      x: T,
      phases: Phases<T>,
      mass_flux: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: 0 or more.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The superficial gas velocity, in m/s.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{
      Error, Phases, superficial_gas_velocity,
  };

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = superficial_gas_velocity(0.1, phases, 500.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  50
  ```

- **Method:** It divides the gas mass flux by the gas density.

### `superficial_liquid_velocity`

- **In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:**

  ```rust
  pub fn superficial_liquid_velocity<T: Float>(
      x: T,
      phases: Phases<T>,
      mass_flux: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: 0 or more.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The superficial liquid velocity, in m/s.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{
      Error, Phases, superficial_liquid_velocity,
  };

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = superficial_liquid_velocity(0.1, phases, 500.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.45
  ```

- **Method:** It divides the liquid mass flux by the liquid density.

### `equilibrium_quality`

- **In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

- **Call:**

  ```rust
  pub fn equilibrium_quality<T: Float>(
      enthalpy: T,
      h_liquid: T,
      h_gas: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `enthalpy` (`T`, unit J/kg): The enthalpy of the mixture. Limits: Any finite number.
  - `h_liquid` (`T`, unit J/kg): The enthalpy of the liquid. Limits: Any finite number.
  - `h_gas` (`T`, unit J/kg): The enthalpy of the gas. Limits: It must be more than `h_liquid`.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The quality, no unit. It is not limited to the range 0 to 1.

- **Errors:** An input is not finite (`Error::InvalidInput`). `h_gas` is not more than `h_liquid`, or the result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, equilibrium_quality};

  let result = equilibrium_quality(1.0e6_f64, 4.0e5, 2.7e6)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.2608695652173913
  ```

- **Method:** It places the enthalpy between the liquid value and the gas value.

### `slip_quality`

- **In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

- **Call:**

  ```rust
  pub fn slip_quality<T: Float>(
      alpha: T,
      phases: Phases<T>,
      slip: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `alpha` (`T`, no unit): The void fraction. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `slip` (`T`, no unit): The slip ratio. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The quality, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, slip_quality};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = slip_quality(0.5, phases, 2.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.001996007984031936
  ```

- **Method:** It solves the slip formula for the quality.

### `slip_ratio`

- **In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

- **Call:**

  ```rust
  pub fn slip_ratio<T: Float>(
      x: T,
      alpha: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: More than 0 and less than 1.
  - `alpha` (`T`, no unit): The void fraction. Limits: More than 0 and less than 1.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The slip ratio, no unit.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, slip_ratio};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = slip_ratio(0.1, 0.5, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  111.11111111111111
  ```

- **Method:** It compares the mass flows and the areas of the two phases.

#### Pressure loss from friction

### `friction_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

- **Call:**

  ```rust
  pub fn friction_gradient<T: Float>(
      darcy_f: T,
      mass_flux: T,
      diameter: T,
      density: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `darcy_f` (`T`, no unit): The Darcy friction factor. Limits: More than 0.
  - `mass_flux` (`T`, unit kg/(m² s)): The mass flow for each unit of pipe cross-section. Limits: 0 or more.
  - `diameter` (`T`, unit m): The inside diameter of the pipe. Limits: More than 0.
  - `density` (`T`, unit kg/m³): The density of the fluid. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The friction pressure gradient, in Pa/m.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, friction_gradient};

  let result = friction_gradient(0.02_f64, 500.0, 0.05, 50.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  1000
  ```

- **Method:** It uses the Darcy-Weisbach equation.

### `martinelli_parameter`

- **In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

- **Call:**

  ```rust
  pub fn martinelli_parameter<T: Float>(
      dp_liquid: T,
      dp_gas: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `dp_liquid` (`T`, unit Pa/m): The friction pressure gradient of the liquid alone. Limits: 0 or more.
  - `dp_gas` (`T`, unit the same unit): The friction pressure gradient of the gas alone. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The Martinelli parameter, no unit.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, martinelli_parameter};

  let result = martinelli_parameter(1000.0_f64, 400.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  1.5811388300841895
  ```

- **Method:** It divides the square root of the liquid gradient by the square root of the gas gradient.

### `chisholm_liquid_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

- **Call:**

  ```rust
  pub fn chisholm_liquid_multiplier<T: Float>(
      martinelli: T,
      c: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `martinelli` (`T`, no unit): The Martinelli parameter. Limits: More than 0.
  - `c` (`T`, no unit): The Chisholm constant. Limits: 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5).

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The liquid multiplier, no unit.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, chisholm_liquid_multiplier};

  let result = chisholm_liquid_multiplier(1.5_f64, 20.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  14.777777777777779
  ```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `chisholm_gas_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

- **Call:**

  ```rust
  pub fn chisholm_gas_multiplier<T: Float>(
      martinelli: T,
      c: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `martinelli` (`T`, no unit): The Martinelli parameter. Limits: 0 or more.
  - `c` (`T`, no unit): The Chisholm constant. Limits: 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The gas multiplier, no unit.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, chisholm_gas_multiplier};

  let result = chisholm_gas_multiplier(1.5_f64, 20.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  33.25
  ```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `lockhart_martinelli_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

- **Call:**

  ```rust
  pub fn lockhart_martinelli_gradient<T: Float>(
      dp_liquid: T,
      dp_gas: T,
      c: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `dp_liquid` (`T`, unit Pa/m): The friction pressure gradient of the liquid alone. Limits: 0 or more.
  - `dp_gas` (`T`, unit the same unit): The friction pressure gradient of the gas alone. Limits: 0 or more.
  - `c` (`T`, no unit): The Chisholm constant. Limits: 0 or more.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The two-phase friction pressure gradient, in the unit of the inputs.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, lockhart_martinelli_gradient};

  let result = lockhart_martinelli_gradient(1000.0_f64, 400.0, 20.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  14049.110640673516
  ```

- **Method:** It uses the Lockhart-Martinelli method with the constant of Chisholm.

### `chisholm_b_coefficient`

- **In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

- **Call:**

  ```rust
  pub fn chisholm_b_coefficient<T: Float>(
      gamma: T,
      mass_flux: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `gamma` (`T`, no unit): The square root of the gas-only gradient divided by the square root of the liquid-only gradient. Limits: More than 0.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The coefficient B, no unit.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, chisholm_b_coefficient};

  let result = chisholm_b_coefficient(5.0_f64, 500.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  4.8
  ```

- **Method:** It picks a formula from ranges of `gamma` and of the mass flux.

### `chisholm_b_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

- **Call:**

  ```rust
  pub fn chisholm_b_multiplier<T: Float>(
      x: T,
      dp_liquid_only: T,
      dp_gas_only: T,
      mass_flux: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `dp_liquid_only` (`T`, unit Pa/m): The friction pressure gradient when all the flow is liquid. Limits: More than 0.
  - `dp_gas_only` (`T`, unit the same unit): The friction pressure gradient when all the flow is gas. Limits: More than 0.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The multiplier, no unit.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, chisholm_b_multiplier};

  let result = chisholm_b_multiplier(0.1_f64, 2000.0, 800.0, 500.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.6390992434137832
  ```

- **Method:** It uses the B method of Chisholm with an exponent of 0.25.

### `chisholm_b_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

- **Call:**

  ```rust
  pub fn chisholm_b_gradient<T: Float>(
      x: T,
      dp_liquid_only: T,
      dp_gas_only: T,
      mass_flux: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `dp_liquid_only` (`T`, unit Pa/m): The friction pressure gradient when all the flow is liquid. Limits: More than 0.
  - `dp_gas_only` (`T`, unit the same unit): The friction pressure gradient when all the flow is gas. Limits: More than 0.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The two-phase friction pressure gradient, in the unit of the inputs.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, chisholm_b_gradient};

  let result = chisholm_b_gradient(0.1_f64, 2000.0, 800.0, 500.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  1278.1984868275665
  ```

- **Method:** It multiplies the liquid-only gradient by the Chisholm B multiplier.

### `friedel_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

- **Call:**

  ```rust
  pub fn friedel_multiplier<T: Float>(
      x: T,
      phases: Phases<T>,
      sigma: T,
      mass_flux: T,
      diameter: T,
      f_liquid_only: T,
      f_gas_only: T,
      g: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `sigma` (`T`, unit N/m): The surface tension of the liquid. Limits: More than 0.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: More than 0.
  - `diameter` (`T`, unit m): The inside diameter of the pipe. Limits: More than 0.
  - `f_liquid_only` (`T`, no unit): The friction factor when all the flow is liquid. Limits: More than 0.
  - `f_gas_only` (`T`, no unit): The friction factor when all the flow is gas. Limits: More than 0. Use the same type of factor (Darcy or Fanning) as for the liquid.
  - `g` (`T`, unit m/s²): The acceleration of gravity. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The multiplier, no unit.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, friedel_multiplier};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = friedel_multiplier(
      0.1,
      phases,
      0.07,
      500.0,
      0.05,
      0.02,
      0.03,
      9.81,
  )?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  78.49256938043796
  ```

- **Method:** It uses the correlation of Friedel.

### `two_phase_froude_number`

- **In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

- **Call:**

  ```rust
  pub fn two_phase_froude_number<T: Float>(
      mass_flux: T,
      density: T,
      diameter: T,
      g: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: 0 or more.
  - `density` (`T`, unit kg/m³): The density of the mixture. Limits: More than 0.
  - `diameter` (`T`, unit m): The inside diameter of the pipe. Limits: More than 0.
  - `g` (`T`, unit m/s²): The acceleration of gravity. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The Froude number, no unit.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, two_phase_froude_number};

  let result = two_phase_froude_number(500.0_f64, 50.0, 0.05, 9.81)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  203.8735983690112
  ```

- **Method:** It divides the square of the mass flux by gravity, diameter and the square of the density.

### `two_phase_weber_number`

- **In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

- **Call:**

  ```rust
  pub fn two_phase_weber_number<T: Float>(
      mass_flux: T,
      density: T,
      diameter: T,
      sigma: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: 0 or more.
  - `density` (`T`, unit kg/m³): The density of the mixture. Limits: More than 0.
  - `diameter` (`T`, unit m): The inside diameter of the pipe. Limits: More than 0.
  - `sigma` (`T`, unit N/m): The surface tension of the liquid. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The Weber number, no unit.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, two_phase_weber_number};

  let result = two_phase_weber_number(500.0_f64, 50.0, 0.05, 0.07)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  3571.428571428571
  ```

- **Method:** It divides the square of the mass flux times the diameter by surface tension and density.

### `muller_steinhagen_heck_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

- **Call:**

  ```rust
  pub fn muller_steinhagen_heck_gradient<T: Float>(
      x: T,
      dp_liquid_only: T,
      dp_gas_only: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `dp_liquid_only` (`T`, unit Pa/m): The friction pressure gradient when all the flow is liquid. Limits: 0 or more.
  - `dp_gas_only` (`T`, unit the same unit): The friction pressure gradient when all the flow is gas. Limits: 0 or more.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The two-phase friction pressure gradient, in the unit of the inputs.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, muller_steinhagen_heck_gradient};

  let result = muller_steinhagen_heck_gradient(0.1_f64, 2000.0, 800.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  1700.0613169059084
  ```

- **Method:** It uses the interpolation of Muller-Steinhagen and Heck.

### `gronnerud_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

- **Call:**

  ```rust
  pub fn gronnerud_multiplier<T: Float>(
      x: T,
      phases: crate::Phases<T>,
      mass_flux: T,
      diameter: T,
      g: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`crate::Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: More than 0.
  - `diameter` (`T`, unit m): The inside diameter of the pipe. Limits: More than 0.
  - `g` (`T`, unit m/s²): The acceleration of gravity. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The multiplier, no unit.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, gronnerud_multiplier};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = gronnerud_multiplier(0.1, phases, 500.0, 0.05, 9.81)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  49.90890009500063
  ```

- **Method:** It uses the correlation of Gronnerud. The function does not check the range of the source data.

### `gronnerud_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

- **Call:**

  ```rust
  pub fn gronnerud_gradient<T: Float>(
      x: T,
      phases: crate::Phases<T>,
      dp_liquid_only: T,
      mass_flux: T,
      diameter: T,
      g: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `phases` (`crate::Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `dp_liquid_only` (`T`, unit Pa/m): The friction pressure gradient when all the flow is liquid. Limits: 0 or more.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: More than 0.
  - `diameter` (`T`, unit m): The inside diameter of the pipe. Limits: More than 0.
  - `g` (`T`, unit m/s²): The acceleration of gravity. Limits: More than 0.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The two-phase friction pressure gradient, in the unit of `dp_liquid_only`.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, gronnerud_gradient};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = gronnerud_gradient(
      0.1,
      phases,
      2000.0,
      500.0,
      0.05,
      9.81,
  )?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  99817.80019000126
  ```

- **Method:** It multiplies the liquid-only gradient by the Gronnerud multiplier.

#### Separated-flow quantities

### `void_weighted_density`

- **In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

- **Call:**

  ```rust
  pub fn void_weighted_density<T: Float>(
      alpha: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `alpha` (`T`, no unit): The void fraction. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The density, in the density unit of `phases`.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, void_weighted_density};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = void_weighted_density(0.5, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  500.5
  ```

- **Method:** It weights the two densities by the area share of each phase.

### `momentum_density`

- **In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

- **Call:**

  ```rust
  pub fn momentum_density<T: Float>(
      x: T,
      alpha: T,
      phases: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `alpha` (`T`, no unit): The void fraction. Limits: More than 0 and less than 1.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The density, in the density unit of `phases`.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, momentum_density};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = momentum_density(0.1, 0.5, phases)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  46.253469010175756
  ```

- **Method:** It uses the momentum balance of the separated-flow model.

### `acceleration_pressure_change`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

- **Call:**

  ```rust
  pub fn acceleration_pressure_change<T: Float>(
      mass_flux: T,
      x_in: T,
      alpha_in: T,
      phases_in: Phases<T>,
      x_out: T,
      alpha_out: T,
      phases_out: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: More than 0.
  - `x_in` (`T`, no unit): The quality at the inlet. Limits: From 0 to 1, both included.
  - `alpha_in` (`T`, no unit): The void fraction at the inlet. Limits: More than 0 and less than 1.
  - `phases_in` (`Phases<T>`, no unit): The phase properties at the inlet. Limits: none.
  - `x_out` (`T`, no unit): The quality at the outlet. Limits: From 0 to 1, both included.
  - `alpha_out` (`T`, no unit): The void fraction at the outlet. Limits: More than 0 and less than 1.
  - `phases_out` (`Phases<T>`, no unit): The phase properties at the outlet. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The pressure change, in Pa.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{
      Error, Phases, acceleration_pressure_change,
  };

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = acceleration_pressure_change(
      500.0,
      0.05,
      0.4,
      phases,
      0.2,
      0.7,
      phases,
  )?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  12880.505952380958
  ```

- **Method:** It takes the change of the momentum flux between the outlet and the inlet.

### `homogeneous_acceleration_pressure_change`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

- **Call:**

  ```rust
  pub fn homogeneous_acceleration_pressure_change<T: Float>(
      mass_flux: T,
      x_in: T,
      phases_in: Phases<T>,
      x_out: T,
      phases_out: Phases<T>,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: More than 0.
  - `x_in` (`T`, no unit): The quality at the inlet. Limits: From 0 to 1, both included.
  - `phases_in` (`Phases<T>`, no unit): The phase properties at the inlet. Limits: none.
  - `x_out` (`T`, no unit): The quality at the outlet. Limits: From 0 to 1, both included.
  - `phases_out` (`Phases<T>`, no unit): The phase properties at the outlet. Limits: none.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The pressure change, in Pa.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{
      Error, Phases, homogeneous_acceleration_pressure_change,
  };

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = homogeneous_acceleration_pressure_change(
      500.0,
      0.05,
      phases,
      0.2,
      phases,
  )?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  37462.5
  ```

- **Method:** It takes the change of the momentum flux with the homogeneous density.

### `hydrostatic_gradient`

- **In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

- **Call:**

  ```rust
  pub fn hydrostatic_gradient<T: Float>(
      alpha: T,
      phases: Phases<T>,
      g: T,
      sin_angle: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `alpha` (`T`, no unit): The void fraction. Limits: From 0 to 1, both included.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `g` (`T`, unit m/s²): The acceleration of gravity. Limits: More than 0.
  - `sin_angle` (`T`, no unit): The sine of the angle of the pipe above horizontal. Limits: From -1 (straight down) to 1 (straight up).

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The pressure gradient, in Pa/m.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, hydrostatic_gradient};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = hydrostatic_gradient(0.5, phases, 9.81, 0.5)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  2454.9525000000003
  ```

- **Method:** It multiplies the mixture density by gravity and by the sine of the angle.

### `gas_velocity`

- **In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

- **Call:**

  ```rust
  pub fn gas_velocity<T: Float>(
      x: T,
      alpha: T,
      phases: Phases<T>,
      mass_flux: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `alpha` (`T`, no unit): The void fraction. Limits: More than 0 and less than 1.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: 0 or more.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The gas speed, in m/s.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, gas_velocity};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = gas_velocity(0.1, 0.5, phases, 500.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  100
  ```

- **Method:** It divides the gas mass flux by the gas density and by the area share of the gas.

### `liquid_velocity`

- **In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

- **Call:**

  ```rust
  pub fn liquid_velocity<T: Float>(
      x: T,
      alpha: T,
      phases: Phases<T>,
      mass_flux: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `x` (`T`, no unit): The quality. Limits: From 0 to 1, both included.
  - `alpha` (`T`, no unit): The void fraction. Limits: More than 0 and less than 1.
  - `phases` (`Phases<T>`, no unit): The densities and viscosities of the two phases. Limits: none.
  - `mass_flux` (`T`, unit kg/(m² s)): The total mass flow for each unit of pipe cross-section. Limits: 0 or more.

- **Result:** `Result<T, Error>`. On success, a `T` (`f32` or `f64`). The liquid speed, in m/s.

- **Errors:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`). To correct it: change the input that the error names, so that it is in the limits of the table above. For `NoValue`, use inputs that give a smaller result.

- **Example:**

  ```rust
  use ricemath_fluid_twophase::{Error, Phases, liquid_velocity};

  let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
  let result = liquid_velocity(0.1, 0.5, phases, 500.0)?;
  println!("{result}");
  Ok::<(), Error>(())
  ```

  It prints:

  ```text
  0.9
  ```

- **Method:** It divides the liquid mass flux by the liquid density and by the area share of the liquid.

#### `homogeneous_void_fraction_batch`

**In plain words:** Does `homogeneous_void_fraction` for a whole slice of qualities in one call. Each result has the same bits as the single call.

**Inputs:** a slice `x` of qualities, `phases`, and an output slice of the same length. A wrong length gives `BatchError`, and nothing is written.

#### `homogeneous_density_batch`

**In plain words:** Does `homogeneous_density` for a whole slice of qualities in one call. Each result has the same bits as the single call.

**Inputs:** a slice `x` of qualities, `phases`, and an output slice of the same length. A wrong length gives `BatchError`, and nothing is written.

#### `mcadams_viscosity_batch`

**In plain words:** Does `mcadams_viscosity` for a whole slice of qualities in one call. Each result has the same bits as the single call.

**Inputs:** a slice `x` of qualities, `phases`, and an output slice of the same length. A wrong length gives `BatchError`, and nothing is written.

#### `slip_void_fraction_batch`

**In plain words:** Does `slip_void_fraction` for a whole slice of qualities and slip ratios in one call. Each result has the same bits as the single call.

**Inputs:** slices `x` and `slip` of the same length, `phases`, and an output slice of that length. A wrong length gives `BatchError`, and nothing is written.

#### `batch_kernel`

**In plain words:** Tells you which kernel the batch functions use: `scalar` without the `simd` feature or when SIMD is unavailable, `neon` on AArch64 with available SIMD, or `avx2` on other supported processors with available SIMD.

## Errors

`Error` is non-exhaustive and implements `Display` and `core::error::Error`. It has two cases:

- `InvalidInput { name, reason }`: an input is not finite, or it breaks a rule of its domain. `name` is the first input that is wrong.
- `NoValue { reason }`: the quantity has no finite result. Examples are Xtt at x = 0 and an overflow.

Checks come before the handling of endpoints, and they follow the order of the arguments. Details are in the spec files, such as [spec/basic.yaml](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/spec/basic.yaml).

- `Phases::new` requires positive finite densities and viscosities, `rho_gas < rho_liquid`, and `mu_gas <= mu_liquid`.
- Quality and void fraction inputs accept [0, 1], except `slip_ratio` requires both in (0, 1), and `momentum_density`, `gas_velocity`, and `liquid_velocity` require alpha in (0, 1).
- Slip must be positive; `c` must be nonnegative. Drift-flux requires positive G, c0 >= 1, and nonnegative drift velocity. Rouhani-Axelsson requires positive sigma, G, and g.
- Friedel requires positive sigma, G, D, both friction factors, and g. Froude and Weber accept nonnegative G with all other inputs positive. `friction_gradient` requires positive darcy_f, D, and density, and nonnegative G.
- `martinelli_parameter` requires nonnegative dp_liquid and positive dp_gas. The liquid Chisholm multiplier requires positive X; the gas multiplier accepts zero X. Lockhart-Martinelli and Muller-Steinhagen-Heck gradients accept nonnegative gradient inputs.
- `hydrostatic_gradient` requires positive g and sin_angle in [-1, 1]. Phase velocities and superficial velocities accept nonnegative G. Equilibrium quality requires finite enthalpies and h_gas > h_liquid; its output can lie outside [0, 1].

## Number types

Each plain `name` function takes `f64`; `name_f32` takes `f32` and rounds each input once; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. Ratio results are exact when the function has a formula made only from addition, subtraction, multiplication, division, and whole powers. A 64-bit integer that `f64` cannot hold is an error. The complete list is in `docs/number-forms.tsv`.

For example, with the same phases, `homogeneous_void_fraction(0.5, phases)`, `homogeneous_void_fraction_f32(0.5_f32, phases_f32)`, `homogeneous_void_fraction_u(x, phases_u)`, and `homogeneous_void_fraction_ratio((1, 2), phases)` return approximately `0.999001`; the measured form also reports its uncertainty.

Functions use the sealed `Float` trait for `f32` and `f64`. Choose the type with a literal suffix
such as `1000.0_f32` or `1000.0_f64`. The accuracy report below checks both types.
The crate allocates nothing and uses `libm` for transcendental math.
No published correlation validity range is checked; inputs outside those ranges are extrapolated.
The Sources section and [PROVENANCE.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/PROVENANCE.md) explain the limits of the coefficients.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/validation-report.json) records each function that has reference rows, in `f64` and, where there are `f32` reference rows, in `f32`.
Each function is replayed on 3,578 recorded cases per type. 644 cases for `f64` and 658 for `f32` expect an error.
These checks were made:

- The results were compared with reference values from mpmath at 70 digits. A second calculation at 120 digits checked these reference values.
- The results were also compared with the Python package `fluids` and with numpy: 2,892 comparisons for `f64` and 2,878 for `f32`. For Friedel, numpy is the reference, because `fluids` gives a value that is about 0.3 % different ([PROVENANCE.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/PROVENANCE.md)).
- Other checks look at properties: endpoints, monotonic change and inverse relations. The report does not count them.

The report gives the error in units of machine epsilon times the scale of the case. It is not a percentage.
The largest error is 13.0 for `f64` and 26.3 for `f32` (both `drift_flux_quality`).
These numbers measure the error of the arithmetic against the reference values of the same formulas.
They do not say how well a formula agrees with an experiment. No comparison with measured void fractions or pressure drops is recorded.

## Sources

The code is new. It is written from the commonly quoted mathematical forms of these methods: the homogeneous model, slip and drift-flux void fraction, Lockhart and Martinelli with Chisholm, Friedel, and Muller-Steinhagen and Heck.
The methods come from these authors and years: Lockhart and Martinelli (1949), McAdams and others (1942), Zivi (1964), Chisholm (1967 and 1973), Smith (1969), Armand (1946), Butterworth (1975), Zuber and Findlay (1965), Rouhani and Axelsson (1970), Steiner (1993), Friedel (1979), Muller-Steinhagen and Heck (1986), and Collier and Thome.
The coefficients are the commonly quoted forms. They were not checked against the original papers.
No code of another library was copied.
[PROVENANCE.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/PROVENANCE.md) has the table of the sources with the status of each one, and the rules for the sources.

The [bibliography](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/bibliography.md) names the source of each function.

## Release notes

Newest first. [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/CHANGELOG.md) has the full list, with the other languages.

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions `homogeneous_density_batch`, `homogeneous_void_fraction_batch`, `mcadams_viscosity_batch` and `slip_void_fraction_batch`: one call for many inputs. Each result has the same bits as the function for one input, or its error. `batch_kernel` gives the name of the code that they use.
- No change to the other functions or their results.

### 0.1.1 (2026-12-12)

- Release 0.1.1 on crates.io.
- More functions than in 0.1.0: the correlations of Fauske, Huq and Loth, Baroczy, Gregory and Scott, Nicklin, Wilkes and Davidson, Dix, Rouhani and Axelsson II, the Chisholm B method, Gronnerud, and the acceleration pressure change.

### 0.1.0 (2026-12-08)

- First release of the crate, for `f32` and `f64`.
- Homogeneous model: `homogeneous_void_fraction`, `homogeneous_density`, `mcadams_viscosity`, `lockhart_martinelli_xtt`, `slip_void_fraction`.
- Void fraction: `zivi_void_fraction`, `chisholm_void_fraction`, `smith_void_fraction`, `armand_void_fraction`, `lockhart_martinelli_void_fraction`, `drift_flux_void_fraction`, `rouhani_axelsson_void_fraction`.
- Friction: `martinelli_parameter`, `chisholm_liquid_multiplier`, `chisholm_gas_multiplier`, `lockhart_martinelli_gradient`, `friedel_multiplier`, `two_phase_froude_number`, `two_phase_weber_number`, `friction_gradient`, `muller_steinhagen_heck_gradient`.
- Separated flow: `void_weighted_density`, `momentum_density`, `hydrostatic_gradient`, `gas_velocity`, `liquid_velocity`.
- Flow quantities: `superficial_gas_velocity`, `superficial_liquid_velocity`, `equilibrium_quality`, `slip_quality`, `slip_ratio`.
- The `Float` trait, the `Error` type with checks of the inputs, and the `Phases` type.
- All functions and the correlation constants are available at the crate root.
- A validation report, `docs/validation-report.json`, that replays every function in both precisions.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-twophase/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
