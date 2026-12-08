# ricemath-fluid-twophase

This crate calculates gas-liquid two-phase flow in pipes.
It gives void fraction, mixture properties, velocities (m/s) and pressure gradients (Pa/m).
It is for engineers and scientists who write Rust.
It uses the homogeneous, slip, drift-flux, Lockhart-Martinelli, Chisholm, Friedel and Muller-Steinhagen-Heck methods.

- `no_std`: set `default-features = false` to remove the `std` feature.
- No allocation. The crate uses `libm` for transcendental math.
- No unsafe code in the Rust crate.
- `f32` and `f64` through one sealed `Float` trait.
- The same result bits on every platform for each precision.
- Licence: MIT OR Apache-2.0.

## Install

```sh
cargo add ricemath-fluid-twophase
```

Or add this line to the `[dependencies]` table of your `Cargo.toml`:

```toml
ricemath-fluid-twophase = "0.1"
```

For `no_std`, use `ricemath-fluid-twophase = { version = "0.1", default-features = false }`.

## Example

This example uses illustrative phase properties. Supply the properties of your fluid and conditions.

```rust
use ricemath_fluid_twophase::{Error, Phases, homogeneous_density, homogeneous_void_fraction};

// Supply phase properties in one consistent unit system.
let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
let x = 0.01; // Gas mass fraction; phase densities in kg/m^3, viscosities in Pa s.
let alpha = homogeneous_void_fraction(x, phases)?; // Gas volume fraction, unitless.
let density = homogeneous_density(x, phases)?; // Mixture density in kg/m^3.
assert!((0.0..=1.0).contains(&alpha));
assert!((phases.rho_gas()..=phases.rho_liquid()).contains(&density));
Ok::<(), Error>(())
```

Run the block in a function that returns `Result<(), Error>`.
The test `readme_quick_start_block_1` in [tests/doc_examples.rs](tests/doc_examples.rs) runs the same body.

## What you can calculate

- [Void fraction and mixture properties](docs/guide/void-fraction-and-mixture-properties.md): homogeneous density, McAdams viscosity, Zivi, Chisholm, Smith, Armand, Lockhart-Martinelli, and Rouhani-Axelsson (Steiner's form).
- [Frictional pressure gradients](docs/guide/two-phase-frictional-pressure-gradient.md): Lockhart-Martinelli with Chisholm's constants, Friedel's multiplier, Froude and Weber numbers, and Muller-Steinhagen-Heck.
- [Separated-flow density and phase velocities](docs/guide/separated-flow-density-and-phase-velocities.md): momentum density, hydrostatic gradient, true velocities and superficial velocities.
- [Quality and slip ratio](docs/guide/quality-and-slip-ratio.md): equilibrium quality from enthalpy, and conversions between mass quality, void fraction and slip ratio.

The [guide index](docs/guide/index.md) lists all pages. It also maps common questions to the pages.

## Functions

The table lists every free function that [src/lib.rs](src/lib.rs) re-exports.
All functions return `Result<T, Error>`.
The units are SI examples. The crate accepts any consistent unit system.
`x` is gas mass quality. `alpha` is gas volume fraction. Slip is gas velocity / liquid velocity.
These quantities, friction factors, `c`, `c0` and all multipliers are unitless.
`phases` gives liquid and gas densities (kg/m³) and dynamic viscosities (Pa s). Make it with `Phases::new`.
`G` is `mass_flux` (kg/(m² s)). `D` is `diameter` (m). `sigma` is surface tension (N/m).
`g` is gravitational acceleration (m/s²). Every `dp_*` input is a gradient (Pa/m).

| Function | Returns (SI units) | Main inputs (SI units as above) | Note |
|---|---|---|---|
| `homogeneous_void_fraction` | Gas void fraction (unitless) | x, phases | Equal phase velocities. |
| `homogeneous_density` | Mixture density (kg/m³) | x, phases | Homogeneous model. |
| `mcadams_viscosity` | Mixture dynamic viscosity (Pa s) | x, phases | McAdams harmonic mixture. |
| `lockhart_martinelli_xtt` | Xtt (unitless) | x, phases | Turbulent-turbulent parameter; `NoValue` at x = 0. |
| `slip_void_fraction` | Gas void fraction (unitless) | x, phases, slip | Converts mass quality with a given velocity ratio. |
| `zivi_void_fraction` | Gas void fraction (unitless) | x, phases | Zivi slip correlation. |
| `chisholm_void_fraction` | Gas void fraction (unitless) | x, phases | Chisholm slip correlation. |
| `smith_void_fraction` | Gas void fraction (unitless) | x, phases | Smith with `SMITH_K = 0.4`. |
| `armand_void_fraction` | Gas void fraction (unitless) | x, phases | Armand factor; explicit single-phase endpoints. |
| `lockhart_martinelli_void_fraction` | Gas void fraction (unitless) | x, phases | Xtt with the Butterworth-cited void relation. |
| `drift_flux_void_fraction` | Gas void fraction (unitless) | x, phases, G, c0, drift_velocity (m/s) | Zuber-Findlay form with given distribution and drift. |
| `rouhani_axelsson_void_fraction` | Gas void fraction (unitless) | x, phases, sigma, G, g | Rouhani-Axelsson in Steiner's form. |
| `martinelli_parameter` | X (unitless) | dp_liquid, dp_gas | Square root of the phase gradient ratio. |
| `chisholm_liquid_multiplier` | Liquid multiplier phi_l² (unitless) | martinelli, c | Multiply the liquid-phase gradient. |
| `chisholm_gas_multiplier` | Gas multiplier phi_g² (unitless) | martinelli, c | Multiply the gas-phase gradient. |
| `lockhart_martinelli_gradient` | Frictional gradient (Pa/m) | dp_liquid, dp_gas, c | Each phase gradient uses the mass flux of that phase. |
| `friedel_multiplier` | Liquid-only multiplier phi_lo² (unitless) | x, phases, sigma, G, D, f_liquid_only, f_gas_only, g | Multiply the liquid-only gradient at total mass flux; use one friction-factor convention. |
| `two_phase_froude_number` | Froude number (unitless) | G, density (kg/m³), D, g | Give the homogeneous mixture density. |
| `two_phase_weber_number` | Weber number (unitless) | G, density (kg/m³), D, sigma | Give the homogeneous mixture density. |
| `friction_gradient` | Single-phase frictional gradient (Pa/m) | darcy_f, G, D, density (kg/m³) | Uses a Darcy friction factor. |
| `muller_steinhagen_heck_gradient` | Frictional gradient (Pa/m) | x, dp_liquid_only, dp_gas_only | Both input gradients use total mass flux. |
| `void_weighted_density` | Mixture density (kg/m³) | alpha, phases | Volume-weighted phase densities. |
| `momentum_density` | Momentum density (kg/m³) | x, alpha, phases | Separated-flow momentum definition. |
| `hydrostatic_gradient` | Signed hydrostatic gradient (Pa/m) | alpha, phases, g, sin_angle (unitless) | The sign follows the inclination sine. |
| `gas_velocity` | True gas velocity (m/s) | x, alpha, phases, G | Uses the gas area fraction. |
| `liquid_velocity` | True liquid velocity (m/s) | x, alpha, phases, G | Uses the liquid area fraction. |
| `superficial_gas_velocity` | Superficial gas velocity (m/s) | x, phases, G | Gas flow divided by full pipe area. |
| `superficial_liquid_velocity` | Superficial liquid velocity (m/s) | x, phases, G | Liquid flow divided by full pipe area. |
| `equilibrium_quality` | Equilibrium quality (unitless) | enthalpy, h_liquid, h_gas (J/kg) | The result is not clamped to [0, 1]. |
| `slip_quality` | Gas mass quality (unitless) | alpha, phases, slip | Inverts `slip_void_fraction`. |
| `slip_ratio` | Gas/liquid velocity ratio (unitless) | x, alpha, phases | Both fractions must be strictly between 0 and 1. |
| `fauske_void_fraction` | Gas void fraction (unitless) | x, phases | Slip ratio sqrt(rho_l / rho_g). |
| `huq_loth_void_fraction` | Gas void fraction (unitless) | x, phases | Huq-Loth form; 1 at x = 1. |
| `baroczy_void_fraction` | Gas void fraction (unitless) | x, phases | Baroczy form with density and viscosity ratios. |
| `gregory_scott_void_fraction` | Gas void fraction (unitless) | x, phases | Drift-flux form with c0 = 1.19 and no drift velocity. |
| `nicklin_wilkes_davidson_void_fraction` | Gas void fraction (unitless) | x, phases, G, D, g | Drift-flux form with c0 = 1.2. |
| `dix_void_fraction` | Gas void fraction (unitless) | x, phases, sigma, G, g | Drift-flux form with Dix's c0. |
| `rouhani_axelsson_2_void_fraction` | Gas void fraction (unitless) | x, phases, sigma, G, D, g | Rouhani-Axelsson second form. |
| `chisholm_b_coefficient` | Chisholm B (unitless) | gamma (unitless), G | Banded in gamma and G. |
| `chisholm_b_multiplier` | Liquid-only multiplier phi_lo² (unitless) | x, dp_liquid_only, dp_gas_only, G | Chisholm B-coefficient method. |
| `chisholm_b_gradient` | Frictional gradient (Pa/m) | x, dp_liquid_only, dp_gas_only, G | Multiplier times the liquid-only gradient. |
| `gronnerud_multiplier` | Liquid-only multiplier phi_lo² (unitless) | x, phases, G, D, g | Gronnerud correlation. |
| `gronnerud_gradient` | Frictional gradient (Pa/m) | x, phases, dp_liquid_only, G, D, g | Multiplier times the liquid-only gradient. |
| `acceleration_pressure_change` | Accelerational pressure change (Pa) | G, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out | Separated-flow momentum densities at inlet and outlet. |
| `homogeneous_acceleration_pressure_change` | Accelerational pressure change (Pa) | G, x_in, phases_in, x_out, phases_out | Homogeneous densities at inlet and outlet. |
| `total_superficial_velocity` | Total superficial velocity (m/s) | x, phases, G | Sum of the gas and liquid superficial velocities. |
| `drift_flux_quality` | Gas mass quality (unitless) | alpha, phases, G, c0, drift_velocity (m/s) | Inverts `drift_flux_void_fraction`. |

The root also exports `Phases`, `Float`, `Error`, `VERSION`, `SMITH_K` and the Chisholm constants:
`CHISHOLM_C_TT = 20`, `CHISHOLM_C_VT = 12`, `CHISHOLM_C_TV = 10`, `CHISHOLM_C_VV = 5`.
The first suffix letter is for the liquid flow. The second is for the gas flow. T is turbulent and V is viscous.
`Phases::new` checks the properties. The methods `rho_liquid`, `rho_gas`, `mu_liquid` and `mu_gas` return them.

## Errors, inputs and precision

`Error` is non-exhaustive. It implements `Display` and `core::error::Error`.
`InvalidInput { name, reason }` names a non-finite input or a broken domain rule.
`NoValue { reason }` shows that a quantity has no finite result, for example Xtt at x = 0 or an overflow.
The checks come before the endpoint handling and follow the argument order.
The spec files, for example [spec/basic.yaml](spec/basic.yaml), give the details.

- `Phases::new` requires positive finite densities and viscosities, `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`.
- Quality and void fraction inputs accept [0, 1]. Exceptions: `slip_ratio` requires both in (0, 1). `momentum_density`, `gas_velocity` and `liquid_velocity` require alpha in (0, 1).
- Slip must be positive. `c` must be nonnegative. Drift-flux requires positive G, c0 >= 1 and nonnegative drift velocity. Rouhani-Axelsson requires positive sigma, G and g.
- Friedel requires positive sigma, G, D, both friction factors and g. Froude and Weber accept nonnegative G; all other inputs must be positive. `friction_gradient` requires positive darcy_f, D and density, and nonnegative G.
- `martinelli_parameter` requires nonnegative dp_liquid and positive dp_gas. The liquid Chisholm multiplier requires positive X. The gas multiplier accepts zero X. The Lockhart-Martinelli and Muller-Steinhagen-Heck gradients accept nonnegative gradient inputs.
- `hydrostatic_gradient` requires positive g and sin_angle in [-1, 1]. Phase velocities and superficial velocities accept nonnegative G. Equilibrium quality requires finite enthalpies and h_gas > h_liquid. Its output can be outside [0, 1].

The functions use the sealed `Float` trait for `f32` and `f64`.
Select the type with a literal suffix, for example `1000.0_f32` or `1000.0_f64`. The report below checks both types.
The crate does not check the validity ranges of the published correlations. It extrapolates outside those ranges.
[PLAN.md](PLAN.md) design points C4 and C8 give the range and coefficient limits.

## Accuracy and validation

[docs/validation-report.json](docs/validation-report.json) records 31 functions in both precisions.
It has 3,578 fixture replays for each type: 644 expected errors for f64 and 658 for f32.
Route O compares with mpmath at 70 digits. The independent route S at 120 digits checks the oracle during generation.
Route X uses called `fluids` values or numpy forms: 2,892 comparisons for f64 and 2,878 for f32.
Friedel uses numpy because its `fluids` result is different (see [PROVENANCE.md](PROVENANCE.md)).
Route P checks properties, endpoints, monotonicity and inverse relations. The report does not count these checks.
The `worst` value of the report is the error in units of epsilon times the scale of the row.
The test compares it with the bound of each fixture. It is not a percentage and not a claim of experimental accuracy.
[PLAN.md](PLAN.md) records no comparison with measured void fractions or pressure drops.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmfluidtwophase`).
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the C library for C (`capi/`, no `std`, `unsafe` only at the C boundary).
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a complete port for WebAssembly and JavaScript (`wasm/`, f64 and f32).
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `fluidtwophase`, standard library only).
Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::FluidTwophase`).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a complete port for Excel as an Office.js add-in over the WebAssembly module.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

- [Excel add-in](docs/excel.md)

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel as a 64-bit Windows XLL add-in.
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (one MEX gateway).
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The specifications record these sources with `read: none`.
No text of a paper or book was read, and the locators are `missing`.
These are recorded attributions of commonly quoted forms.
They do not claim that the original publications were verified.

| Recorded source | Relation | Spec |
|---|---|---|
| Lockhart and Martinelli (1949); McAdams and others (1942) | Xtt, frictional gradient; mixture viscosity | [basic](spec/basic.yaml), [chisholm](spec/chisholm.yaml) |
| Zivi (1964); Chisholm (1973); Smith (1969); Armand (1946); Butterworth (1975) | Slip and void fraction correlations | [void_slip](spec/void_slip.yaml) |
| Zuber and Findlay (1965); Rouhani and Axelsson (1970); Steiner, VDI Heat Atlas (1993) | Drift-flux and Rouhani-Axelsson forms | [void_drift](spec/void_drift.yaml) |
| Chisholm (1967) | Lockhart-Martinelli multipliers | [chisholm](spec/chisholm.yaml) |
| Friedel (1979) | Liquid-only friction multiplier | [friedel](spec/friedel.yaml) |
| Muller-Steinhagen and Heck (1986) | Frictional pressure gradient | [gradient](spec/gradient.yaml) |
| Collier and Thome, Convective Boiling and Condensation | Separated-flow and flow definitions | [separated](spec/separated.yaml), [flow](spec/flow.yaml) |

The specs also record `fluids` 1.3.1 (MIT) as `read: none`, with the locator
"route X values only (called for values; its source was not read)".
[PROVENANCE.md](PROVENANCE.md) lists mpmath 1.4.1 (BSD-3-Clause), numpy 2.5.5 (BSD-3-Clause)
and `fluids` as permitted documentation sources for validation. It records no upstream code port.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE).
