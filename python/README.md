# pyrmathfluidtwophase

This package calculates two-phase flow of a gas and a liquid in a pipe.
It is for engineers and scientists who write Python code.
It has void fraction, slip, quality, friction pressure gradient and pressure change functions.
The correlations are those of Lockhart and Martinelli, Chisholm, Friedel, Zivi and others.
You give the phase properties as inputs. No property package is necessary.

## Install

```sh
pip install pyrmathfluidtwophase
```

- Python 3.11 and later. One wheel works with every CPython from 3.11.
- Wheel platforms: Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).
- A wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.homogeneous_void_fraction(0.1, phases):.6g}")
print(f"{fluid.zivi_void_fraction(0.1, phases):.6g}")
print(f"{fluid.lockhart_martinelli_xtt(0.1, phases):.6g}")
```

```text
0.99442
0.938366
0.246812
```

## What you can calculate

Each function has an f64 version and an `_f32` version. Use one consistent unit system.

- Void fraction: `slip_void_fraction`, `homogeneous_void_fraction`, `drift_flux_void_fraction`,
  `rouhani_axelsson_void_fraction`, `gregory_scott_void_fraction`,
  `nicklin_wilkes_davidson_void_fraction`, `dix_void_fraction`, `rouhani_axelsson_2_void_fraction`,
  `zivi_void_fraction`, `chisholm_void_fraction`, `smith_void_fraction`, `armand_void_fraction`,
  `lockhart_martinelli_void_fraction`, `fauske_void_fraction`, `huq_loth_void_fraction`,
  `baroczy_void_fraction`.
- Density and viscosity: `homogeneous_density`, `mcadams_viscosity`, `void_weighted_density`,
  `momentum_density`.
- Quality and slip: `drift_flux_quality`, `equilibrium_quality`, `slip_quality`, `slip_ratio`.
- Velocity: `total_superficial_velocity`, `superficial_gas_velocity`,
  `superficial_liquid_velocity`, `gas_velocity`, `liquid_velocity`.
- Friction multipliers and gradients: `lockhart_martinelli_xtt`, `martinelli_parameter`,
  `chisholm_liquid_multiplier`, `chisholm_gas_multiplier`, `lockhart_martinelli_gradient`,
  `chisholm_b_coefficient`, `chisholm_b_multiplier`, `chisholm_b_gradient`, `friedel_multiplier`,
  `friction_gradient`, `muller_steinhagen_heck_gradient`, `gronnerud_multiplier`,
  `gronnerud_gradient`.
- Dimensionless numbers: `two_phase_froude_number`, `two_phase_weber_number`.
- Pressure change: `acceleration_pressure_change`, `homogeneous_acceleration_pressure_change`,
  `hydrostatic_gradient`.

## Errors and number types

Every function returns a Python `float`. The `Phases` class holds `rho_liquid`, `rho_gas`,
`mu_liquid` and `mu_gas` as floats.

- `FluidTwophaseError` is the base class of all errors from a calculation.
- `InvalidInputError` (also a `ValueError`): an input is outside its domain.
- `NoValueError` (also an `ArithmeticError`): no finite result exists.
- `NullPointerError` (also a `ValueError`): a required pointer is null.
- `PanicError`: the core library caught a panic.
- `UnknownError`: the core library gave an unknown error variant.
- `LibraryNotFoundError` (an `OSError`): the C library file is missing. This applies to the fallback layer only.

An error has the fields `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
A wrong argument binding raises `TypeError`. The `_f32` functions round all real inputs to f32,
calculate in f32 and return the result as a Python `float`.
See the [Python guide](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/python.md).

## Accuracy

The results are checked against mpmath at 70 digits and against independent numpy and `fluids`
calculations, with 3,578 replays for each number type. The report states the error in units of
epsilon times a row scale. It is not a percentage and not an accuracy claim against measured data.
Read the [validation report](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/validation-report.json).

## Rust core

The package calls the Rust crate `ricemath-fluid-twophase`
(<https://crates.io/crates/ricemath-fluid-twophase>).

## Licence

`MIT OR Apache-2.0`
