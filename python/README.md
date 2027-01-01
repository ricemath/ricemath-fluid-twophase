# pyrmathfluidtwophase

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/vb/README.md)

This library does calculations for a gas and a liquid that flow together in a pipe. Steam and water in a boiler tube are one example. Air and water in a pipe are another. Engineers must know how much of the pipe the gas fills, how fast each part moves, and how much pressure the flow loses. These numbers decide the size of pumps and pipes. You give the library the density and viscosity of each part and a few facts about the flow. It gives you a number, or an error that names the input that is wrong. For example: 1 percent of the mass of a flow of water and air is air. You ask how much of the pipe cross-section the air fills. The library answers 0.91. So the air fills 91 percent of the pipe, although it is only 1 percent of the mass. This package is for people who write Python. You do not need to know Rust.

## Install

```sh
pip install pyrmathfluidtwophase
```

- Python 3.11 and later. One wheel works with every CPython from 3.11.
- Wheel platforms: Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).
- A wheel has no runtime dependency.

| Platform | Package | State |
|---|---|---|
| Linux, macOS and Windows (CPython 3.11 and later) | Wheel | On PyPI |
| Any system that has Rust (for example FreeBSD, riscv64 or ppc64le) | Source package | Install with `pip install pyrmathfluidtwophase`; if the registry does not have this version, build from source |
| Free-threaded Python 3.14t (Linux, macOS and Windows) | Wheel for 3.14t | Install with `pip install pyrmathfluidtwophase`; if the registry does not have this version, build from source |
- The release on PyPI is 0.1.1 (2026-12-13).

Import the package in your program:

```python
import pyrmathfluidtwophase as fluid
```

Read the [install guide](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/python-notes.md).

## Quick start

This program makes a `Phases` object and prints three results. It uses SI units: kg/m³ for density and Pa s for viscosity.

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

This program gives a wrong quality. The quality must be from 0 to 1. The package raises `InvalidInputError`, and the program prints the details.

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
try:
    fluid.homogeneous_void_fraction(1.5, phases)
except fluid.InvalidInputError as error:
    print(type(error).__name__, error.kind_name, error.name, error.position)
    print(error.reason)
```

```text
InvalidInputError invalid_input x 0
outside its interval
```

## Functions

Each function has an f64 version and an `_f32` version. Use one consistent unit system. The [function guide](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/functions.md) explains the technical words, such as quality and void fraction.

- [`Phases`](#phases)
- [`slip_void_fraction`](#slip_void_fraction)
- [`homogeneous_void_fraction`](#homogeneous_void_fraction)
- [`homogeneous_density`](#homogeneous_density)
- [`mcadams_viscosity`](#mcadams_viscosity)
- [`lockhart_martinelli_xtt`](#lockhart_martinelli_xtt)
- [`martinelli_parameter`](#martinelli_parameter)
- [`chisholm_liquid_multiplier`](#chisholm_liquid_multiplier)
- [`chisholm_gas_multiplier`](#chisholm_gas_multiplier)
- [`lockhart_martinelli_gradient`](#lockhart_martinelli_gradient)
- [`chisholm_b_coefficient`](#chisholm_b_coefficient)
- [`chisholm_b_multiplier`](#chisholm_b_multiplier)
- [`chisholm_b_gradient`](#chisholm_b_gradient)
- [`drift_flux_quality`](#drift_flux_quality)
- [`total_superficial_velocity`](#total_superficial_velocity)
- [`superficial_gas_velocity`](#superficial_gas_velocity)
- [`superficial_liquid_velocity`](#superficial_liquid_velocity)
- [`equilibrium_quality`](#equilibrium_quality)
- [`slip_quality`](#slip_quality)
- [`slip_ratio`](#slip_ratio)
- [`friedel_multiplier`](#friedel_multiplier)
- [`two_phase_froude_number`](#two_phase_froude_number)
- [`two_phase_weber_number`](#two_phase_weber_number)
- [`friction_gradient`](#friction_gradient)
- [`muller_steinhagen_heck_gradient`](#muller_steinhagen_heck_gradient)
- [`gronnerud_multiplier`](#gronnerud_multiplier)
- [`gronnerud_gradient`](#gronnerud_gradient)
- [`void_weighted_density`](#void_weighted_density)
- [`momentum_density`](#momentum_density)
- [`acceleration_pressure_change`](#acceleration_pressure_change)
- [`homogeneous_acceleration_pressure_change`](#homogeneous_acceleration_pressure_change)
- [`hydrostatic_gradient`](#hydrostatic_gradient)
- [`gas_velocity`](#gas_velocity)
- [`liquid_velocity`](#liquid_velocity)
- [`drift_flux_void_fraction`](#drift_flux_void_fraction)
- [`rouhani_axelsson_void_fraction`](#rouhani_axelsson_void_fraction)
- [`gregory_scott_void_fraction`](#gregory_scott_void_fraction)
- [`nicklin_wilkes_davidson_void_fraction`](#nicklin_wilkes_davidson_void_fraction)
- [`dix_void_fraction`](#dix_void_fraction)
- [`rouhani_axelsson_2_void_fraction`](#rouhani_axelsson_2_void_fraction)
- [`zivi_void_fraction`](#zivi_void_fraction)
- [`chisholm_void_fraction`](#chisholm_void_fraction)
- [`smith_void_fraction`](#smith_void_fraction)
- [`armand_void_fraction`](#armand_void_fraction)
- [`lockhart_martinelli_void_fraction`](#lockhart_martinelli_void_fraction)
- [`fauske_void_fraction`](#fauske_void_fraction)
- [`huq_loth_void_fraction`](#huq_loth_void_fraction)
- [`baroczy_void_fraction`](#baroczy_void_fraction)

### `Phases`

- **In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.

- **Call:** `Phases(rho_liquid: float, rho_gas: float, mu_liquid: float, mu_gas: float)`. Both the f64 and the f32 functions use it.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho_liquid` | `float` | kg/m³ | the density of the liquid | More than 0 |
| `rho_gas` | `float` | kg/m³ | the density of the gas | More than 0 and less than `rho_liquid` |
| `mu_liquid` | `float` | Pa s | the dynamic viscosity of the liquid | More than 0 |
| `mu_gas` | `float` | Pa s | the dynamic viscosity of the gas | More than 0 and not more than `mu_liquid` |

- **Result:** a `Phases` object. It has four fields that you can read: `rho_liquid`, `rho_gas`, `mu_liquid` and `mu_gas`. Each field is a `float` with the unit of its input.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: a number is not finite or is 0 or less, the gas density is not less than the liquid density, or the gas viscosity is more than the liquid viscosity. Correct it: give values inside the limits of the Inputs table.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(phases.rho_liquid, phases.mu_gas)
```

```text
958.35 1.227e-05
```

- **Method:** It checks each number and stores it without change.

### `slip_void_fraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

- **Call:** `slip_void_fraction(x: float, phases: Phases, slip: float) -> float`. The f32 form is `slip_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `slip` | `float` | none | the slip ratio | More than 0 |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above (`Error::InvalidInput`, with the name of the first bad input). The result is too big for the number type (`Error::NoValue`). Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.slip_void_fraction(0.1, phases, 2.0):.6g}")
```

```text
0.988902
```

- **Method:** It balances the mass flow of each phase with the area that each phase fills.

### `homogeneous_void_fraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

- **Call:** `homogeneous_void_fraction(x: float, phases: Phases) -> float`. The f32 form is `homogeneous_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.homogeneous_void_fraction(0.1, phases):.6g}")
```

```text
0.99442
```

- **Method:** It is the slip formula with a slip ratio of 1.

### `homogeneous_density`

- **In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

- **Call:** `homogeneous_density(x: float, phases: Phases) -> float`. The f32 form is `homogeneous_density_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The mixture density, in the density unit of `phases` (for example kg/m³).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.homogeneous_density(0.1, phases):.6g}")
```

```text
5.94166
```

- **Method:** It adds the volume of the gas and the volume of the liquid for one kilogram of mixture.

### `mcadams_viscosity`

- **In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

- **Call:** `mcadams_viscosity(x: float, phases: Phases) -> float`. The f32 form is `mcadams_viscosity_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.mcadams_viscosity(0.1, phases):.6g}")
```

```text
8.81722e-05
```

- **Method:** It uses the average of McAdams, which weights the viscosities by the mass shares.

### `lockhart_martinelli_xtt`

- **In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

- **Call:** `lockhart_martinelli_xtt(x: float, phases: Phases) -> float`. The f32 form is `lockhart_martinelli_xtt_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | More than 0 and not more than 1 |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The Lockhart-Martinelli parameter `Xtt`, no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.lockhart_martinelli_xtt(0.1, phases):.6g}")
```

```text
0.246812
```

- **Method:** It uses the power-law form of Lockhart and Martinelli for turbulent liquid and turbulent gas.

### `zivi_void_fraction`

- **In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

- **Call:** `zivi_void_fraction(x: _r, phases: Phases) -> float`. The f32 form is `zivi_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.zivi_void_fraction(0.1, phases):.6g}")
```

```text
0.938366
```

- **Method:** It uses the slip ratio of Zivi, the cube root of the density ratio.

### `chisholm_void_fraction`

- **In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

- **Call:** `chisholm_void_fraction(x: _r, phases: Phases) -> float`. The f32 form is `chisholm_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.chisholm_void_fraction(0.1, phases):.6g}")
```

```text
0.933478
```

- **Method:** It uses the slip ratio of Chisholm, which depends on the quality and the density ratio.

### `smith_void_fraction`

- **In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

- **Call:** `smith_void_fraction(x: _r, phases: Phases) -> float`. The f32 form is `smith_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.smith_void_fraction(0.1, phases):.6g}")
```

```text
0.938807
```

- **Method:** It uses the slip ratio of Smith, with the constant `SMITH_K` (0.4).

### `armand_void_fraction`

- **In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

- **Call:** `armand_void_fraction(x: _r, phases: Phases) -> float`. The f32 form is `armand_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.armand_void_fraction(0.1, phases):.6g}")
```

```text
0.828352
```

- **Method:** It multiplies the homogeneous void fraction by 0.833.

### `lockhart_martinelli_void_fraction`

- **In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

- **Call:** `lockhart_martinelli_void_fraction(x: _r, phases: Phases) -> float`. The f32 form is `lockhart_martinelli_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.lockhart_martinelli_void_fraction(0.1, phases):.6g}")
```

```text
0.906051
```

- **Method:** It uses a power-law fit of the Lockhart-Martinelli parameter.

### `fauske_void_fraction`

- **In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

- **Call:** `fauske_void_fraction(x: _r, phases: Phases) -> float`. The f32 form is `fauske_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.fauske_void_fraction(0.1, phases):.6g}")
```

```text
0.816511
```

- **Method:** It uses the slip ratio of Fauske, the square root of the density ratio.

### `huq_loth_void_fraction`

- **In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

- **Call:** `huq_loth_void_fraction(x: _r, phases: Phases) -> float`. The f32 form is `huq_loth_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.huq_loth_void_fraction(0.1, phases):.6g}")
```

```text
0.93479
```

- **Method:** It uses the formula of Huq and Loth.

### `baroczy_void_fraction`

- **In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

- **Call:** `baroczy_void_fraction(x: _r, phases: Phases) -> float`. The f32 form is `baroczy_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.baroczy_void_fraction(0.1, phases):.6g}")
```

```text
0.940681
```

- **Method:** It uses the power-law formula of Baroczy.

### `drift_flux_void_fraction`

- **In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

- **Call:** `drift_flux_void_fraction(x: _r, phases: Phases, mass_flux: _r, c0: _r, drift_velocity: _r) -> float`. The f32 form is `drift_flux_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `c0` | `float` | — | the distribution parameter | It tells how the gas spreads over the cross-section. No unit. 1 or more |
| `drift_velocity` | `float` | m/s | the speed at which the gas rises through the liquid | 0 or more |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.drift_flux_void_fraction(0.1, phases, 300.0, 1.2, 0.2):.6g}")
```

```text
0.825957
```

- **Method:** It uses the drift-flux relation of Zuber and Findlay.

### `rouhani_axelsson_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

- **Call:** `rouhani_axelsson_void_fraction(x: _r, phases: Phases, sigma: _r, mass_flux: _r, g: _r) -> float`. The f32 form is `rouhani_axelsson_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `sigma` | `float` | N/m | the surface tension of the liquid | More than 0 |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `g` | `float` | m/s² | the acceleration of gravity | More than 0 (9.81 on Earth) |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.rouhani_axelsson_void_fraction(0.1, phases, 0.059, 300.0, 9.81):.6g}")
```

```text
0.894829
```

- **Method:** It uses the drift-flux relation with the spread and the drift speed of Rouhani and Axelsson, in the form of Steiner.

### `gregory_scott_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

- **Call:** `gregory_scott_void_fraction(x: _r, phases: Phases) -> float`. The f32 form is `gregory_scott_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.gregory_scott_void_fraction(0.1, phases):.6g}")
```

```text
0.835647
```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.19 and no drift.

### `nicklin_wilkes_davidson_void_fraction`

- **In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

- **Call:** `nicklin_wilkes_davidson_void_fraction(x: _r, phases: Phases, mass_flux: _r, diameter: _r, g: _r) -> float`. The f32 form is `nicklin_wilkes_davidson_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `diameter` | `float` | m | the inside diameter of the pipe | More than 0 |
| `g` | `float` | m/s² | the acceleration of gravity | More than 0 |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.nicklin_wilkes_davidson_void_fraction(0.1, phases, 300.0, 0.05, 9.81):.6g}")
```

```text
0.825344
```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.2 and a drift speed that comes from the pipe diameter.

### `dix_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

- **Call:** `dix_void_fraction(x: _r, phases: Phases, sigma: _r, mass_flux: _r, g: _r) -> float`. The f32 form is `dix_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `sigma` | `float` | N/m | the surface tension of the liquid | More than 0 |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `g` | `float` | m/s² | the acceleration of gravity | More than 0 |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.dix_void_fraction(0.1, phases, 0.059, 300.0, 9.81):.6g}")
```

```text
0.914927
```

- **Method:** It uses the drift-flux relation of Dix.

### `rouhani_axelsson_2_void_fraction`

- **In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

- **Call:** `rouhani_axelsson_2_void_fraction(x: _r, phases: Phases, sigma: _r, mass_flux: _r, diameter: _r, g: _r) -> float`. The f32 form is `rouhani_axelsson_2_void_fraction_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `sigma` | `float` | N/m | the surface tension of the liquid | More than 0 |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `diameter` | `float` | m | the inside diameter of the pipe | More than 0 |
| `g` | `float` | m/s² | the acceleration of gravity | More than 0 |

- **Result:** `float`. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.rouhani_axelsson_2_void_fraction(0.1, phases, 0.059, 300.0, 0.05, 9.81):.6g}")
```

```text
0.781449
```

- **Method:** It uses the drift-flux relation of Rouhani and Axelsson, form II.

### `drift_flux_quality`

- **In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

- **Call:** `drift_flux_quality(alpha: float, phases: Phases, mass_flux: float, c0: float, drift_velocity: float) -> float`. The f32 form is `drift_flux_quality_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `float` | none | the void fraction | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `c0` | `float` | none | the distribution parameter | 1 or more |
| `drift_velocity` | `float` | m/s | the speed at which the gas rises through the liquid | 0 or more |

- **Result:** `float`. The quality, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.drift_flux_quality(0.5, phases, 300.0, 1.2, 0.2):.6g}")
```

```text
0.00143178
```

- **Method:** It solves the drift-flux relation for the quality.

### `total_superficial_velocity`

- **In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

- **Call:** `total_superficial_velocity(x: float, phases: Phases, mass_flux: float) -> float`. The f32 form is `total_superficial_velocity_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** `float`. The total superficial velocity, in m/s.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.total_superficial_velocity(0.1, phases, 300.0):.6g}")
```

```text
50.4909
```

- **Method:** It adds the two superficial velocities.

### `superficial_gas_velocity`

- **In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `superficial_gas_velocity(x: float, phases: Phases, mass_flux: float) -> float`. The f32 form is `superficial_gas_velocity_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** `float`. The superficial gas velocity, in m/s.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.superficial_gas_velocity(0.1, phases, 300.0):.6g}")
```

```text
50.2092
```

- **Method:** It divides the gas mass flux by the gas density.

### `superficial_liquid_velocity`

- **In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `superficial_liquid_velocity(x: float, phases: Phases, mass_flux: float) -> float`. The f32 form is `superficial_liquid_velocity_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** `float`. The superficial liquid velocity, in m/s.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.superficial_liquid_velocity(0.1, phases, 300.0):.6g}")
```

```text
0.281734
```

- **Method:** It divides the liquid mass flux by the liquid density.

### `equilibrium_quality`

- **In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

- **Call:** `equilibrium_quality(enthalpy: float, h_liquid: float, h_gas: float) -> float`. The f32 form is `equilibrium_quality_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | `float` | J/kg | the enthalpy of the mixture | Any finite number |
| `h_liquid` | `float` | J/kg | the enthalpy of the liquid | Any finite number |
| `h_gas` | `float` | J/kg | the enthalpy of the gas | It must be more than `h_liquid` |

- **Result:** `float`. The quality, no unit. It is not limited to the range 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.equilibrium_quality(1.2e6, 1.0e6, 2.8e6):.6g}")
```

```text
0.111111
```

- **Method:** It places the enthalpy between the liquid value and the gas value.

### `slip_quality`

- **In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

- **Call:** `slip_quality(alpha: float, phases: Phases, slip: float) -> float`. The f32 form is `slip_quality_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `float` | none | the void fraction | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `slip` | `float` | none | the slip ratio | More than 0 |

- **Result:** `float`. The quality, no unit, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.slip_quality(0.5, phases, 2.0):.6g}")
```

```text
0.00124538
```

- **Method:** It solves the slip formula for the quality.

### `slip_ratio`

- **In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

- **Call:** `slip_ratio(x: float, alpha: float, phases: Phases) -> float`. The f32 form is `slip_ratio_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | More than 0 and less than 1 |
| `alpha` | `float` | none | the void fraction | More than 0 and less than 1 |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The slip ratio, no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.slip_ratio(0.1, 0.5, phases):.6g}")
```

```text
178.215
```

- **Method:** It compares the mass flows and the areas of the two phases.

### `friction_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

- **Call:** `friction_gradient(darcy_f: _r, mass_flux: _r, diameter: _r, density: _r) -> float`. The f32 form is `friction_gradient_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `darcy_f` | `float` | none | the Darcy friction factor | More than 0 |
| `mass_flux` | `float` | kg/(m² s) | the mass flow for each unit of pipe cross-section | 0 or more |
| `diameter` | `float` | m | the inside diameter of the pipe | More than 0 |
| `density` | `float` | kg/m³ | the density of the fluid | More than 0 |

- **Result:** `float`. The friction pressure gradient, in Pa/m.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.friction_gradient(0.02, 300.0, 0.05, 500.0):.6g}")
```

```text
36
```

- **Method:** It uses the Darcy-Weisbach equation.

### `martinelli_parameter`

- **In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

- **Call:** `martinelli_parameter(dp_liquid: float, dp_gas: float) -> float`. The f32 form is `martinelli_parameter_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp_liquid` | `float` | Pa/m | the friction pressure gradient of the liquid alone | 0 or more |
| `dp_gas` | `float` | the same unit | the friction pressure gradient of the gas alone | More than 0 |

- **Result:** `float`. The Martinelli parameter, no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.martinelli_parameter(1000.0, 500.0):.6g}")
```

```text
1.41421
```

- **Method:** It divides the square root of the liquid gradient by the square root of the gas gradient.

### `chisholm_liquid_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

- **Call:** `chisholm_liquid_multiplier(martinelli: float, c: float) -> float`. The f32 form is `chisholm_liquid_multiplier_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `martinelli` | `float` | none | the Martinelli parameter | More than 0 |
| `c` | `float` | none | the Chisholm constant | 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5) |

- **Result:** `float`. The liquid multiplier, no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.chisholm_liquid_multiplier(1.5, 20.0):.6g}")
```

```text
14.7778
```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `chisholm_gas_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

- **Call:** `chisholm_gas_multiplier(martinelli: float, c: float) -> float`. The f32 form is `chisholm_gas_multiplier_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `martinelli` | `float` | none | the Martinelli parameter | 0 or more |
| `c` | `float` | none | the Chisholm constant | 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV` |

- **Result:** `float`. The gas multiplier, no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.chisholm_gas_multiplier(1.5, 20.0):.6g}")
```

```text
33.25
```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `lockhart_martinelli_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

- **Call:** `lockhart_martinelli_gradient(dp_liquid: float, dp_gas: float, c: float) -> float`. The f32 form is `lockhart_martinelli_gradient_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp_liquid` | `float` | Pa/m | the friction pressure gradient of the liquid alone | 0 or more |
| `dp_gas` | `float` | the same unit | the friction pressure gradient of the gas alone | 0 or more |
| `c` | `float` | none | the Chisholm constant | 0 or more |

- **Result:** `float`. The two-phase friction pressure gradient, in the unit of the inputs.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.lockhart_martinelli_gradient(1000.0, 500.0, 20.0):.6g}")
```

```text
15642.1
```

- **Method:** It uses the Lockhart-Martinelli method with the constant of Chisholm.

### `chisholm_b_coefficient`

- **In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

- **Call:** `chisholm_b_coefficient(gamma: float, mass_flux: float) -> float`. The f32 form is `chisholm_b_coefficient_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `float` | none | the square root of the gas-only gradient divided by the square root of the liquid-only gradient | More than 0 |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |

- **Result:** `float`. The coefficient B, no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.chisholm_b_coefficient(5.0, 300.0):.6g}")
```

```text
4.8
```

- **Method:** It picks a formula from ranges of `gamma` and of the mass flux.

### `chisholm_b_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

- **Call:** `chisholm_b_multiplier(x: float, dp_liquid_only: float, dp_gas_only: float, mass_flux: float) -> float`. The f32 form is `chisholm_b_multiplier_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `dp_liquid_only` | `float` | Pa/m | the friction pressure gradient when all the flow is liquid | More than 0 |
| `dp_gas_only` | `float` | the same unit | the friction pressure gradient when all the flow is gas | More than 0 |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |

- **Result:** `float`. The multiplier, no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.chisholm_b_multiplier(0.1, 1000.0, 500.0, 300.0):.6g}")
```

```text
0.699249
```

- **Method:** It uses the B method of Chisholm with an exponent of 0.25.

### `chisholm_b_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

- **Call:** `chisholm_b_gradient(x: float, dp_liquid_only: float, dp_gas_only: float, mass_flux: float) -> float`. The f32 form is `chisholm_b_gradient_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `dp_liquid_only` | `float` | Pa/m | the friction pressure gradient when all the flow is liquid | More than 0 |
| `dp_gas_only` | `float` | the same unit | the friction pressure gradient when all the flow is gas | More than 0 |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |

- **Result:** `float`. The two-phase friction pressure gradient, in the unit of the inputs.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.chisholm_b_gradient(0.1, 1000.0, 500.0, 300.0):.6g}")
```

```text
699.249
```

- **Method:** It multiplies the liquid-only gradient by the Chisholm B multiplier.

### `friedel_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

- **Call:** `friedel_multiplier(x: float, phases: Phases, sigma: float, mass_flux: float, diameter: float, f_liquid_only: float, f_gas_only: float, g: float) -> float`. The f32 form is `friedel_multiplier_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `sigma` | `float` | N/m | the surface tension of the liquid | More than 0 |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `diameter` | `float` | m | the inside diameter of the pipe | More than 0 |
| `f_liquid_only` | `float` | none | the friction factor when all the flow is liquid | More than 0 |
| `f_gas_only` | `float` | none | the friction factor when all the flow is gas | More than 0. Use the same type of factor (Darcy or Fanning) as for the liquid |
| `g` | `float` | m/s² | the acceleration of gravity | More than 0 |

- **Result:** `float`. The multiplier, no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.friedel_multiplier(0.1, phases, 0.059, 300.0, 0.05, 0.02, 0.02, 9.81):.6g}")
```

```text
130.042
```

- **Method:** It uses the correlation of Friedel.

### `two_phase_froude_number`

- **In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

- **Call:** `two_phase_froude_number(mass_flux: float, density: float, diameter: float, g: float) -> float`. The f32 form is `two_phase_froude_number_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |
| `density` | `float` | kg/m³ | the density of the mixture | More than 0 |
| `diameter` | `float` | m | the inside diameter of the pipe | More than 0 |
| `g` | `float` | m/s² | the acceleration of gravity | More than 0 |

- **Result:** `float`. The Froude number, no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.two_phase_froude_number(300.0, 500.0, 0.05, 9.81):.6g}")
```

```text
0.733945
```

- **Method:** It divides the square of the mass flux by gravity, diameter and the square of the density.

### `two_phase_weber_number`

- **In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

- **Call:** `two_phase_weber_number(mass_flux: float, density: float, diameter: float, sigma: float) -> float`. The f32 form is `two_phase_weber_number_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |
| `density` | `float` | kg/m³ | the density of the mixture | More than 0 |
| `diameter` | `float` | m | the inside diameter of the pipe | More than 0 |
| `sigma` | `float` | N/m | the surface tension of the liquid | More than 0 |

- **Result:** `float`. The Weber number, no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.two_phase_weber_number(300.0, 500.0, 0.05, 0.059):.6g}")
```

```text
152.542
```

- **Method:** It divides the square of the mass flux times the diameter by surface tension and density.

### `muller_steinhagen_heck_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

- **Call:** `muller_steinhagen_heck_gradient(x: _r, dp_liquid_only: _r, dp_gas_only: _r) -> float`. The f32 form is `muller_steinhagen_heck_gradient_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `dp_liquid_only` | `float` | Pa/m | the friction pressure gradient when all the flow is liquid | 0 or more |
| `dp_gas_only` | `float` | the same unit | the friction pressure gradient when all the flow is gas | 0 or more |

- **Result:** `float`. The two-phase friction pressure gradient, in the unit of the inputs.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.muller_steinhagen_heck_gradient(0.1, 1000.0, 500.0):.6g}")
```

```text
869.44
```

- **Method:** It uses the interpolation of Muller-Steinhagen and Heck.

### `gronnerud_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

- **Call:** `gronnerud_multiplier(x: _r, phases: Phases, mass_flux: _r, diameter: _r, g: _r) -> float`. The f32 form is `gronnerud_multiplier_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `diameter` | `float` | m | the inside diameter of the pipe | More than 0 |
| `g` | `float` | m/s² | the acceleration of gravity | More than 0 |

- **Result:** `float`. The multiplier, no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.gronnerud_multiplier(0.1, phases, 300.0, 0.05, 9.81):.6g}")
```

```text
76.4361
```

- **Method:** It uses the correlation of Gronnerud. The function does not check the range of the source data.

### `gronnerud_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

- **Call:** `gronnerud_gradient(x: _r, phases: Phases, dp_liquid_only: _r, mass_flux: _r, diameter: _r, g: _r) -> float`. The f32 form is `gronnerud_gradient_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `dp_liquid_only` | `float` | Pa/m | the friction pressure gradient when all the flow is liquid | 0 or more |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `diameter` | `float` | m | the inside diameter of the pipe | More than 0 |
| `g` | `float` | m/s² | the acceleration of gravity | More than 0 |

- **Result:** `float`. The two-phase friction pressure gradient, in the unit of `dp_liquid_only`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.gronnerud_gradient(0.1, phases, 1000.0, 300.0, 0.05, 9.81):.6g}")
```

```text
76436.1
```

- **Method:** It multiplies the liquid-only gradient by the Gronnerud multiplier.

### `void_weighted_density`

- **In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

- **Call:** `void_weighted_density(alpha: _r, phases: Phases) -> float`. The f32 form is `void_weighted_density_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `float` | none | the void fraction | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The density, in the density unit of `phases`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.void_weighted_density(0.5, phases):.6g}")
```

```text
479.474
```

- **Method:** It weights the two densities by the area share of each phase.

### `momentum_density`

- **In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

- **Call:** `momentum_density(x: _r, alpha: _r, phases: Phases) -> float`. The f32 form is `momentum_density_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `alpha` | `float` | none | the void fraction | More than 0 and less than 1 |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |

- **Result:** `float`. The density, in the density unit of `phases`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.momentum_density(0.1, 0.5, phases):.6g}")
```

```text
28.4388
```

- **Method:** It uses the momentum balance of the separated-flow model.

### `acceleration_pressure_change`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

- **Call:** `acceleration_pressure_change(mass_flux: _r, x_in: _r, alpha_in: _r, phases_in: Phases, x_out: _r, alpha_out: _r, phases_out: Phases) -> float`. The f32 form is `acceleration_pressure_change_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `x_in` | `float` | none | the quality at the inlet | From 0 to 1, both included |
| `alpha_in` | `float` | none | the void fraction at the inlet | More than 0 and less than 1 |
| `phases_in` | `Phases` | — | the phase properties at the inlet | — |
| `x_out` | `float` | none | the quality at the outlet | From 0 to 1, both included |
| `alpha_out` | `float` | none | the void fraction at the outlet | More than 0 and less than 1 |
| `phases_out` | `Phases` | — | the phase properties at the outlet | — |

- **Result:** `float`. The pressure change, in Pa.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.acceleration_pressure_change(300.0, 0.1, 0.5, phases, 0.3, 0.7, phases):.6g}")
```

```text
16355.1
```

- **Method:** It takes the change of the momentum flux between the outlet and the inlet.

### `homogeneous_acceleration_pressure_change`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

- **Call:** `homogeneous_acceleration_pressure_change(mass_flux: _r, x_in: _r, phases_in: Phases, x_out: _r, phases_out: Phases) -> float`. The f32 form is `homogeneous_acceleration_pressure_change_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `x_in` | `float` | none | the quality at the inlet | From 0 to 1, both included |
| `phases_in` | `Phases` | — | the phase properties at the inlet | — |
| `x_out` | `float` | none | the quality at the outlet | From 0 to 1, both included |
| `phases_out` | `Phases` | — | the phase properties at the outlet | — |

- **Result:** `float`. The pressure change, in Pa.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.homogeneous_acceleration_pressure_change(300.0, 0.1, phases, 0.3, phases):.6g}")
```

```text
30106.7
```

- **Method:** It takes the change of the momentum flux with the homogeneous density.

### `hydrostatic_gradient`

- **In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

- **Call:** `hydrostatic_gradient(alpha: _r, phases: Phases, g: _r, sin_angle: _r) -> float`. The f32 form is `hydrostatic_gradient_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `float` | none | the void fraction | From 0 to 1, both included |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `g` | `float` | m/s² | the acceleration of gravity | More than 0 |
| `sin_angle` | `float` | none | the sine of the angle of the pipe above horizontal | From -1 (straight down) to 1 (straight up) |

- **Result:** `float`. The pressure gradient, in Pa/m.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.hydrostatic_gradient(0.5, phases, 9.81, 1.0):.6g}")
```

```text
4703.64
```

- **Method:** It multiplies the mixture density by gravity and by the sine of the angle.

### `gas_velocity`

- **In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

- **Call:** `gas_velocity(x: _r, alpha: _r, phases: Phases, mass_flux: _r) -> float`. The f32 form is `gas_velocity_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `alpha` | `float` | none | the void fraction | More than 0 and less than 1 |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** `float`. The gas speed, in m/s.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.gas_velocity(0.1, 0.5, phases, 300.0):.6g}")
```

```text
100.418
```

- **Method:** It divides the gas mass flux by the gas density and by the area share of the gas.

### `liquid_velocity`

- **In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

- **Call:** `liquid_velocity(x: _r, alpha: _r, phases: Phases, mass_flux: _r) -> float`. The f32 form is `liquid_velocity_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `float` | none | the quality | From 0 to 1, both included |
| `alpha` | `float` | none | the void fraction | More than 0 and less than 1 |
| `phases` | `Phases` | — | the densities and viscosities of the two phases | — |
| `mass_flux` | `float` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** `float`. The liquid speed, in m/s.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside the range above. Correct it: give a finite value inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result is too big for the number type. Correct it: use inputs of a smaller size.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.liquid_velocity(0.1, 0.5, phases, 300.0):.6g}")
```

```text
0.563468
```

- **Method:** It divides the liquid mass flux by the liquid density and by the area share of the liquid.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->


### `thom_void_fraction`

- **In plain words:** Estimate void fraction from quality and a supplied Thom factor.
- **Call:** `thom_void_fraction(x: _r, gamma: _r) -> float`. The f32 form is `thom_void_fraction_f32`, with the same arguments and arithmetic rounded to f32.
- **Inputs:** x in [0, 1]; gamma > 0; both dimensionless. All inputs must be finite.
- **Result:** A `float`: void fraction, dimensionless.
- **Errors:** `InvalidInputError` for the first input outside its domain; `NoValueError` if the result is not finite.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

print(fluid.thom_void_fraction(0.5, 1.0))
```

```text
0.5
```

- **Method:** Thom analytical form; no pressure table is supplied. Published validity ranges are not checked.

### `thom_boiling_superheat`

- **In plain words:** Estimate wall superheat for nucleate boiling of water.
- **Call:** `thom_boiling_superheat(heat_flux: _r, pressure: _r) -> float`. The f32 form is `thom_boiling_superheat_f32`, with the same arguments and arithmetic rounded to f32.
- **Inputs:** heat_flux >= 0 in W/m²; pressure >= 0 in Pa. All inputs must be finite.
- **Result:** A `float`: wall superheat in K.
- **Errors:** `InvalidInputError` for the first input outside its domain; `NoValueError` if the result is not finite.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

print(fluid.thom_boiling_superheat(0.0, 1e6))
```

```text
0.0
```

- **Method:** Thom water boiling correlation. Published validity ranges are not checked.

### `cooper_pool_boiling_htc`

- **In plain words:** Estimate the pool boiling heat transfer coefficient.
- **Call:** `cooper_pool_boiling_htc(p_r: _r, roughness_um: _r, molar_mass: _r, heat_flux: _r) -> float`. The f32 form is `cooper_pool_boiling_htc_f32`, with the same arguments and arithmetic rounded to f32.
- **Inputs:** 0 < p_r < 1; roughness_um > 0 in micrometres; molar_mass > 0 in g/mol; heat_flux > 0 in W/m². All inputs must be finite.
- **Result:** A `float`: heat transfer coefficient in W/(m² K).
- **Errors:** `InvalidInputError` for the first input outside its domain; `NoValueError` if the result is not finite.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

assert fluid.cooper_pool_boiling_htc(0.1, 1.0, 18.015, 5e4) > 0.0
```

- **Method:** Cooper pool boiling correlation. Published validity ranges are not checked.

### `chen_enhancement_factor`

- **In plain words:** Find the convective enhancement factor for Chen boiling.
- **Call:** `chen_enhancement_factor(x_tt: _r) -> float`. The f32 form is `chen_enhancement_factor_f32`, with the same arguments and arithmetic rounded to f32.
- **Inputs:** x_tt > 0, dimensionless Martinelli parameter. All inputs must be finite.
- **Result:** A `float`: enhancement factor, dimensionless.
- **Errors:** `InvalidInputError` for the first input outside its domain; `NoValueError` if the result is not finite.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

print(fluid.chen_enhancement_factor(25.0))
```

```text
1.0
```

- **Method:** Chen enhancement factor, equal to one when 1/x_tt <= 0.1. Published validity ranges are not checked.

### `chen_suppression_factor`

- **In plain words:** Find the suppression factor for Chen boiling.
- **Call:** `chen_suppression_factor(re_tp: _r) -> float`. The f32 form is `chen_suppression_factor_f32`, with the same arguments and arithmetic rounded to f32.
- **Inputs:** re_tp >= 0, dimensionless two-phase Reynolds number already scaled by the caller. All inputs must be finite.
- **Result:** A `float`: suppression factor, dimensionless.
- **Errors:** `InvalidInputError` for the first input outside its domain; `NoValueError` if the result is not finite.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

print(fluid.chen_suppression_factor(0.0))
```

```text
1.0
```

- **Method:** Chen suppression correlation. Published validity ranges are not checked.

### `nusselt_vertical_condensation_htc`

- **In plain words:** Estimate heat transfer through a laminar condensate film on a vertical plate.
- **Call:** `nusselt_vertical_condensation_htc(rho_liquid: _r, rho_gas: _r, mu_liquid: _r, k_liquid: _r, h_fg: _r, g: _r, length: _r, delta_t: _r) -> float`. The f32 form is `nusselt_vertical_condensation_htc_f32`, with the same arguments and arithmetic rounded to f32.
- **Inputs:** rho_liquid > rho_gas > 0 in kg/m³; mu_liquid > 0 in Pa s; k_liquid > 0 in W/(m K); h_fg > 0 in J/kg; g > 0 in m/s²; length > 0 in m; delta_t > 0 in K. All inputs must be finite.
- **Result:** A `float`: heat transfer coefficient in W/(m² K).
- **Errors:** `InvalidInputError` for the first input outside its domain; `NoValueError` if the result is not finite.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

assert (
    fluid.nusselt_vertical_condensation_htc(
        958.35, 0.5975, 2.82e-4, 0.679, 2.257e6, 9.80665, 1.0, 10.0
    )
    > 0.0
)
```

- **Method:** Nusselt laminar film model; vapour shear and film Reynolds number are not checked. Published validity ranges are not checked.

### `shah_condensation_htc`

- **In plain words:** Estimate the heat transfer coefficient during in-tube condensation.
- **Call:** `shah_condensation_htc(h_liquid: _r, x: _r, p_r: _r) -> float`. The f32 form is `shah_condensation_htc_f32`, with the same arguments and arithmetic rounded to f32.
- **Inputs:** h_liquid >= 0 in W/(m² K); x in [0, 1]; 0 < p_r < 1, dimensionless reduced pressure. All inputs must be finite.
- **Result:** A `float`: heat transfer coefficient in W/(m² K).
- **Errors:** `InvalidInputError` for the first input outside its domain; `NoValueError` if the result is not finite.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

print(fluid.shah_condensation_htc(500.0, 0.0, 0.2))
```

```text
500.0
```

- **Method:** Shah condensation correlation. Published validity ranges are not checked.

### `critical_pressure_ratio_leung`

- **In plain words:** Find the critical to stagnation pressure ratio.
- **Call:** `critical_pressure_ratio_leung(w: _r) -> float`. The f32 form is `critical_pressure_ratio_leung_f32`, with the same arguments and arithmetic rounded to f32.
- **Inputs:** w > 0, dimensionless omega parameter. All inputs must be finite.
- **Result:** A `float`: pressure ratio, dimensionless.
- **Errors:** `InvalidInputError` for the first input outside its domain; `NoValueError` if the result is not finite.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

assert fluid.critical_pressure_ratio_leung(1.0) > 0.0
```

- **Method:** Leung omega model, solved by bisection. Published validity ranges are not checked.

### `critical_mass_flux_leung`

- **In plain words:** Estimate critical mass flux from the omega model.
- **Call:** `critical_mass_flux_leung(w: _r, p0: _r, rho0: _r) -> float`. The f32 form is `critical_mass_flux_leung_f32`, with the same arguments and arithmetic rounded to f32.
- **Inputs:** w > 0, dimensionless; p0 > 0 in Pa; rho0 > 0 in kg/m³. All inputs must be finite.
- **Result:** A `float`: mass flux in kg/(m² s).
- **Errors:** `InvalidInputError` for the first input outside its domain; `NoValueError` if the result is not finite.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

assert fluid.critical_mass_flux_leung(1.0, 1e6, 800.0) > 0.0
```

- **Method:** Leung omega model using the critical pressure ratio. Published validity ranges are not checked.

### `critical_slip_ratio_fauske`

- **In plain words:** Estimate critical slip using the square root of the density ratio.
- **Call:** `critical_slip_ratio_fauske(rho_liquid: _r, rho_gas: _r) -> float`. The f32 form is `critical_slip_ratio_fauske_f32`, with the same arguments and arithmetic rounded to f32.
- **Inputs:** rho_liquid >= rho_gas > 0, both in kg/m³. All inputs must be finite.
- **Result:** A `float`: slip ratio, dimensionless.
- **Errors:** `InvalidInputError` for the first input outside its domain; `NoValueError` if the result is not finite.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

print(fluid.critical_slip_ratio_fauske(1000.0, 10.0))
```

```text
10.0
```

- **Method:** Fauske density-ratio exponent 1/2. Published validity ranges are not checked.

### `critical_slip_ratio_moody`

- **In plain words:** Estimate critical slip using the cube root of the density ratio.
- **Call:** `critical_slip_ratio_moody(rho_liquid: _r, rho_gas: _r) -> float`. The f32 form is `critical_slip_ratio_moody_f32`, with the same arguments and arithmetic rounded to f32.
- **Inputs:** rho_liquid >= rho_gas > 0, both in kg/m³. All inputs must be finite.
- **Result:** A `float`: slip ratio, dimensionless.
- **Errors:** `InvalidInputError` for the first input outside its domain; `NoValueError` if the result is not finite.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

print(fluid.critical_slip_ratio_moody(1.0, 1.0))
```

```text
1.0
```

- **Method:** Moody density-ratio exponent 1/3. Published validity ranges are not checked.

### `fitting_multiplier_homogeneous`

- **In plain words:** Estimate a two-phase fitting pressure multiplier.
- **Call:** `fitting_multiplier_homogeneous(x: _r, rho_liquid: _r, rho_gas: _r) -> float`. The f32 form is `fitting_multiplier_homogeneous_f32`, with the same arguments and arithmetic rounded to f32.
- **Inputs:** x in [0, 1], dimensionless; rho_liquid >= rho_gas > 0 in kg/m³. All inputs must be finite.
- **Result:** A `float`: pressure multiplier, dimensionless.
- **Errors:** `InvalidInputError` for the first input outside its domain; `NoValueError` if the result is not finite.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

print(fluid.fitting_multiplier_homogeneous(0.0, 1000.0, 1.0))
```

```text
1.0
```

- **Method:** Homogeneous fitting model. Published validity ranges are not checked.

### `fitting_multiplier_chisholm`

- **In plain words:** Estimate a fitting pressure multiplier with a supplied Chisholm coefficient.
- **Call:** `fitting_multiplier_chisholm(x: _r, rho_liquid: _r, rho_gas: _r, b: _r) -> float`. The f32 form is `fitting_multiplier_chisholm_f32`, with the same arguments and arithmetic rounded to f32.
- **Inputs:** x in [0, 1]; rho_liquid >= rho_gas > 0 in kg/m³; b >= 0, dimensionless. All inputs must be finite.
- **Result:** A `float`: pressure multiplier, dimensionless.
- **Errors:** `InvalidInputError` for the first input outside its domain; `NoValueError` if the result is not finite.
- **Example:**

```python
import pyrmathfluidtwophase as fluid

print(fluid.fitting_multiplier_chisholm(1.0, 1000.0, 1.0, 5.0))
```

```text
1000.0
```

- **Method:** Chisholm B-form fitting model; the caller supplies b. Published validity ranges are not checked.

## Errors

Every calculation can raise `FluidTwophaseError` or one of its subclasses.

- `FluidTwophaseError`: the base class of all errors from a calculation.
- `InvalidInputError` (also a `ValueError`): an input is outside its limits.
- `NoValueError` (also an `ArithmeticError`): the inputs are good, but no finite result exists.
- `NullPointerError` (also a `ValueError`): a required pointer is null.
- `PanicError`: the core library caught a panic.
- `UnknownError`: the core library gave an error that this package does not know.
- `LibraryNotFoundError` (also an `OSError`): the compiled library file is missing.

An error has these attributes: `status`, `kind`, `kind_name`, `position`, `name` and `reason`. `position` is the number of the wrong argument. `name` is the name of that argument. `reason` is a short text. A wrong type of argument raises `TypeError`.

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
try:
    value = fluid.zivi_void_fraction(0.1, phases)
except fluid.InvalidInputError as error:
    print("Input", error.position, "is wrong:", error.reason)
except fluid.NoValueError as error:
    print("No finite result:", error.reason)
except fluid.FluidTwophaseError as error:
    print("Calculation error", error.status, error.kind_name)
else:
    print(f"{value:.6g}")
```

```text
0.938366
```

The [Python guide](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/python.md) has the technical details.

## Number types

Use the same function name for all number types. Python `float` inputs keep the
same double precision results. An `int` or `fractions.Fraction` selects the ratio
form when the other real arguments are also exact. Exact forms return a reduced
`Fraction`; rounded forms return a `float`. The phase properties are converted to
double precision for rounded forms, as in the ordinary call.

```python
from fractions import Fraction
import pyrmathfluidtwophase as fluid

print(fluid.equilibrium_quality(3.0, 2.0, 4.0))
print(fluid.equilibrium_quality(3, 2, 4))
print(fluid.equilibrium_quality(Fraction(3), Fraction(2), Fraction(4)))
```

```text
0.5
1/2
1/2
```

A `float` beside an exact number selects double precision. Each integer must fit
that precision exactly: `2**53 + 1` raises `ValueError` in a rounded call. Ratio
inputs, phase fields and exact results must fit signed 64-bit numerators and denominators at
the native boundary; an oversized input raises `OverflowError`. A zero denominator
is refused. A `bool` is not a real argument.

When every real argument, including every field of `Phases`, is a
`numpy.float32`, the same name selects single precision. NumPy is optional; the
package does not import it. Existing explicit `_f32` names remain available and
return a Python `float`. Values above the single precision range raise an input
error in those calls.

```python
import numpy as np
import pyrmathfluidtwophase as fluid

print(fluid.equilibrium_quality(np.float32(3), np.float32(2), np.float32(4)))
print(fluid.equilibrium_quality_f32(3.0, 2.0, 4.0))
```

```text
0.5
0.5
```

The ratio and integer forms of `gronnerud_multiplier` and `gronnerud_gradient`
are absent from the shared number-form index because its generator cannot carry
their qualified phase type. Use floats for these two functions. `Phases` itself
is a record, so its fields retain the supplied number types; it has no separate
ratio constructor. The scalar binding has no array or output-buffer interface:
`homogeneous_void_fraction_batch`, `homogeneous_density_batch`,
`mcadams_viscosity_batch` and `slip_void_fraction_batch` have no Python forms.
`batch_kernel` selects an internal batch kernel and is not a Python calculation.

## Uncertain values

A call with plain numbers works as in the sections above and does not change. This section shows the same call with an uncertain value. An uncertain value is any object with numeric `nominal` and `std_dev` attributes. The package does not import an uncertainty package. The result is built with the operators of your own type, so it has the type of your value.

```python
import pyrmathfluidtwophase as fluid


class Measured:
    def __init__(self, nominal, std_dev):
        self.nominal = nominal
        self.std_dev = std_dev

    def __add__(self, other):
        return Measured(self.nominal + getattr(other, "nominal", other), self.std_dev)

    __radd__ = __add__

    def __sub__(self, other):
        return Measured(self.nominal - getattr(other, "nominal", other), self.std_dev)

    def __rmul__(self, other):
        return Measured(other * self.nominal, abs(other) * self.std_dev)


phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
plain = fluid.zivi_void_fraction(0.1, phases)
measured = fluid.zivi_void_fraction(Measured(0.1, 0.01), phases)
print(f"plain: {plain:.6g}")
print(f"measured: {measured.nominal:.6g} +- {measured.std_dev:.3g}")
```

```text
plain: 0.938366
measured: 0.938366 +- 0.00643
```

- Plain calls do not change: their signature, result and errors are the same.
- Any real argument, and any field of `Phases`, can be uncertain; plain numbers can be mixed in.
- If your objects have a method `covariance(other)`, the package gives the correlations to the C library. Without it the inputs are independent.
- A std_dev that is negative or not finite raises `InvalidInputError` that names `std_dev`.
- At a limit of an input the call emits `NearLimitWarning` (a `UserWarning`) and still returns the value.
- If a jump leaves no value, the call returns `Unavailable`: its `value` is `None` and `unavailable` maps the field name to the reason.
- The batch functions are not in this language, so no array input has an uncertain form.

## Accuracy

The results are checked against independent calculations in high precision and against other numerical libraries. The check has 3,578 replays for each number type. The report states the error in units of the machine epsilon times a scale for each case. It is not a percentage. It is not a comparison with measured data. The largest error in the report is 7.183 for f64 and 20.86 for f32 in those units. Read the [validation report](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/validation-report.json).

Not in this language: homogeneous_void_fraction_batch, homogeneous_density_batch, mcadams_viscosity_batch, slip_void_fraction_batch, batch_kernel (the batch functions are in the Rust library only).

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/CHANGELOG.md) has all notes.

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-13)

- First release of the Python package on PyPI. It has f64 and f32 calls and the `Phases` class.
- Error classes with the attributes `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
- More functions than in the first Rust release: the correlations of Fauske, Huq and Loth, Baroczy, Gregory and Scott, Nicklin, Wilkes and Davidson, Dix, Rouhani and Axelsson II, the Chisholm B method, Gronnerud, and the acceleration pressure change.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-twophase/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
