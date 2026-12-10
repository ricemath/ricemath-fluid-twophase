# ricemath-fluid-twophase

This crate calculates gas-liquid two-phase pipe flow for engineers and scientists.
It gives void fraction, mixture properties, velocities (m/s) and pressure gradients (Pa/m).
The methods are homogeneous, slip, drift-flux, Lockhart-Martinelli, Chisholm, Friedel and Muller-Steinhagen-Heck.

- The crate is `no_std`.
- It does not allocate memory.
- It has no unsafe code.
- It works with `f32` and `f64`.
- It gives the same bits on every platform.

## Install

```sh
cargo add ricemath-fluid-twophase
```

Or add this line to `Cargo.toml`:

```toml
ricemath-fluid-twophase = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.

For JavaScript, install the npm package. It uses the WebAssembly module. See [docs/wasm.md](docs/wasm.md).

```sh
npm install @ricemath/fluid-twophase
```

## Example

This example uses sample phase properties. Use the properties of your fluid.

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
The same body runs in `readme_quick_start_block_1` in [tests/doc_examples.rs](tests/doc_examples.rs).

## What you can calculate


- [Compute void fraction and mixture properties](docs/guide/void-fraction-and-mixture-properties.md): homogeneous density, McAdams viscosity, Zivi, Chisholm, Smith, Armand, Lockhart-Martinelli, and Rouhani-Axelsson (Steiner's form).
- [Compute frictional pressure gradients](docs/guide/two-phase-frictional-pressure-gradient.md): Lockhart-Martinelli with Chisholm's constants, Friedel's multiplier, Froude and Weber numbers, and Muller-Steinhagen-Heck.
- [Compute separated-flow density and phase velocities](docs/guide/separated-flow-density-and-phase-velocities.md): momentum density, hydrostatic gradient, true velocities, and superficial velocities.
- [Compute quality and slip ratio](docs/guide/quality-and-slip-ratio.md): equilibrium quality from enthalpy and conversions between mass quality, void fraction, and slip ratio.

The [guide index](docs/guide/index.md) lists all pages and maps common questions to them.

## Functions by quantity

The table lists every free function re-exported by [src/lib.rs](src/lib.rs).
All return `Result<T, Error>`. Units below are SI examples; the crate accepts any consistent unit system.
`x` is gas mass quality, `alpha` is gas volume fraction, and slip is gas velocity / liquid velocity.
These quantities, friction factors, `c`, `c0`, and all multipliers are unitless.
`phases` supplies liquid and gas densities (kg/m³) and dynamic viscosities (Pa s) through `Phases::new`.
`G` denotes `mass_flux` (kg/(m² s)), `D` denotes `diameter` (m), `sigma` is surface tension (N/m),
and `g` is gravitational acceleration (m/s²). Every `dp_*` input is a gradient (Pa/m).

| Function | Returns (SI units) | Main inputs (SI units as defined above) | Note |
|---|---|---|---|
| `homogeneous_void_fraction` | Gas void fraction (unitless) | x, phases | Equal phase velocities. |
| `homogeneous_density` | Mixture density (kg/m³) | x, phases | Homogeneous model. |
| `mcadams_viscosity` | Mixture dynamic viscosity (Pa s) | x, phases | McAdams harmonic mixture. |
| `lockhart_martinelli_xtt` | Xtt (unitless) | x, phases | Turbulent-turbulent parameter; `NoValue` at x = 0. |
| `slip_void_fraction` | Gas void fraction (unitless) | x, phases, slip | Converts mass quality using a specified velocity ratio. |
| `zivi_void_fraction` | Gas void fraction (unitless) | x, phases | Zivi slip correlation. |
| `chisholm_void_fraction` | Gas void fraction (unitless) | x, phases | Chisholm slip correlation. |
| `smith_void_fraction` | Gas void fraction (unitless) | x, phases | Smith with `SMITH_K = 0.4`. |
| `armand_void_fraction` | Gas void fraction (unitless) | x, phases | Armand factor; single-phase endpoints are handled explicitly. |
| `lockhart_martinelli_void_fraction` | Gas void fraction (unitless) | x, phases | Uses Xtt with the Butterworth-cited void relation. |
| `drift_flux_void_fraction` | Gas void fraction (unitless) | x, phases, G, c0, drift_velocity (m/s) | Zuber-Findlay form with supplied distribution and drift. |
| `rouhani_axelsson_void_fraction` | Gas void fraction (unitless) | x, phases, sigma, G, g | Rouhani-Axelsson in Steiner's form. |
| `martinelli_parameter` | X (unitless) | dp_liquid, dp_gas | Square root of the phase gradient ratio. |
| `chisholm_liquid_multiplier` | Liquid multiplier phi_l² (unitless) | martinelli, c | Multiply the liquid-phase gradient. |
| `chisholm_gas_multiplier` | Gas multiplier phi_g² (unitless) | martinelli, c | Multiply the gas-phase gradient. |
| `lockhart_martinelli_gradient` | Frictional gradient (Pa/m) | dp_liquid, dp_gas, c | Phase gradients use each phase's own mass flux. |
| `friedel_multiplier` | Liquid-only multiplier phi_lo² (unitless) | x, phases, sigma, G, D, f_liquid_only, f_gas_only, g | Multiply the liquid-only gradient at total mass flux; use one friction-factor convention. |
| `two_phase_froude_number` | Froude number (unitless) | G, density (kg/m³), D, g | Supply homogeneous mixture density. |
| `two_phase_weber_number` | Weber number (unitless) | G, density (kg/m³), D, sigma | Supply homogeneous mixture density. |
| `friction_gradient` | Single-phase frictional gradient (Pa/m) | darcy_f, G, D, density (kg/m³) | Uses a Darcy friction factor. |
| `muller_steinhagen_heck_gradient` | Frictional gradient (Pa/m) | x, dp_liquid_only, dp_gas_only | Both input gradients use total mass flux. |
| `void_weighted_density` | Mixture density (kg/m³) | alpha, phases | Volume-weighted phase densities. |
| `momentum_density` | Momentum density (kg/m³) | x, alpha, phases | Separated-flow momentum definition. |
| `hydrostatic_gradient` | Signed hydrostatic gradient (Pa/m) | alpha, phases, g, sin_angle (unitless) | Sign follows the inclination sine. |
| `gas_velocity` | True gas velocity (m/s) | x, alpha, phases, G | Uses the gas area fraction. |
| `liquid_velocity` | True liquid velocity (m/s) | x, alpha, phases, G | Uses the liquid area fraction. |
| `superficial_gas_velocity` | Superficial gas velocity (m/s) | x, phases, G | Gas flow divided by full pipe area. |
| `superficial_liquid_velocity` | Superficial liquid velocity (m/s) | x, phases, G | Liquid flow divided by full pipe area. |
| `equilibrium_quality` | Equilibrium quality (unitless) | enthalpy, h_liquid, h_gas (J/kg) | Result is not clamped to [0, 1]. |
| `slip_quality` | Gas mass quality (unitless) | alpha, phases, slip | Inverts `slip_void_fraction`. |
| `slip_ratio` | Gas/liquid velocity ratio (unitless) | x, alpha, phases | Requires both fractions strictly between 0 and 1. |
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

The root also exposes `Phases`, `Float`, `Error`, `VERSION`, `SMITH_K`, and the Chisholm constants:
`CHISHOLM_C_TT = 20`, `CHISHOLM_C_VT = 12`, `CHISHOLM_C_TV = 10`, `CHISHOLM_C_VV = 5`.
The first suffix character describes liquid flow, the second gas flow: T means turbulent, V viscous.
`Phases::new` validates properties; its `rho_liquid`, `rho_gas`, `mu_liquid`, and `mu_gas` methods return them.

## Errors, inputs and number types

`Error` is non-exhaustive and implements `Display` and `core::error::Error`.
`InvalidInput { name, reason }` identifies a non-finite input or a violated domain rule.
`NoValue { reason }` indicates a quantity without a finite result, such as Xtt at x = 0 or overflow.
Checks precede endpoint handling and follow argument order; details are in the spec files, such as [spec/basic.yaml](spec/basic.yaml).

- `Phases::new` requires positive finite densities and viscosities, `rho_gas < rho_liquid`, and `mu_gas <= mu_liquid`.
- Quality and void fraction inputs accept [0, 1], except `slip_ratio` requires both in (0, 1), and `momentum_density`, `gas_velocity`, and `liquid_velocity` require alpha in (0, 1).
- Slip must be positive; `c` must be nonnegative. Drift-flux requires positive G, c0 >= 1, and nonnegative drift velocity. Rouhani-Axelsson requires positive sigma, G, and g.
- Friedel requires positive sigma, G, D, both friction factors, and g. Froude and Weber accept nonnegative G with all other inputs positive. `friction_gradient` requires positive darcy_f, D, and density, and nonnegative G.
- `martinelli_parameter` requires nonnegative dp_liquid and positive dp_gas. The liquid Chisholm multiplier requires positive X; the gas multiplier accepts zero X. Lockhart-Martinelli and Muller-Steinhagen-Heck gradients accept nonnegative gradient inputs.
- `hydrostatic_gradient` requires positive g and sin_angle in [-1, 1]. Phase velocities and superficial velocities accept nonnegative G. Equilibrium quality requires finite enthalpies and h_gas > h_liquid; its output can lie outside [0, 1].

Functions use the sealed `Float` trait for `f32` and `f64`; choose the type with a literal suffix
such as `1000.0_f32` or `1000.0_f64`. The report below checks both types.
For `no_std`, set `default-features = false` on the dependency.
The crate allocates nothing and uses `libm` for transcendental math.
No published correlation validity range is checked; inputs outside those ranges are extrapolated.
See [PLAN.md](PLAN.md) design points C4 and C8 for range and coefficient limits.

## Accuracy and validation

[docs/validation-report.json](docs/validation-report.json) records 31 functions in both precisions, with 3,578 fixture replays per type: 644 expected errors for f64 and 658 for f32.
Route O compares with mpmath at 70 digits; independent route S at 120 digits checks the oracle during generation.
Route X uses called `fluids` values or numpy forms: 2,892 comparisons for f64 and 2,878 for f32; Friedel uses numpy because its `fluids` result differs (see [PROVENANCE.md](PROVENANCE.md)).
Route P checks properties, endpoints, monotonicity, and inverse relations; its counts are not in the report.
The report's `worst` is error in units of epsilon times the row's scale, checked against each fixture's bound; it is not a percentage or experimental accuracy claim.
No comparison with measured void fractions or pressure drops is recorded in [PLAN.md](PLAN.md).

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python. Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the C library for C. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript. Status: complete. Install with `npm install @ricemath/fluid-twophase`. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go. Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl. Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel (Office add-in). Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

- [Excel add-in](docs/excel.md)

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL add-in). Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave. Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The specifications record these sources with `read: none`; no paper or book text was read,
and their locators are `missing`. These are recorded attributions of commonly quoted forms,
not claims that the original publications were verified.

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
[PROVENANCE.md](PROVENANCE.md) lists mpmath 1.4.1 (BSD-3-Clause), numpy 2.5.5 (BSD-3-Clause),
and `fluids` as permitted documentation sources for validation; it records no upstream code port.
