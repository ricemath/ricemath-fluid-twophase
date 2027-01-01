# @ricemath/fluid-twophase, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/vb/README.md)

This library does calculations for a gas and a liquid that flow together in a pipe. Steam and water in a boiler tube are one example. Air and water in a pipe are another. Engineers must know how much of the pipe the gas fills, how fast each part moves, and how much pressure the flow loses. These numbers decide the size of pumps and pipes. You give the library the density and viscosity of each part and a few facts about the flow. It gives you a number, or an error that names the input that is wrong.

This package is the JavaScript and TypeScript form of the library. A WebAssembly module (a small program that runs in Node and in browsers) does all the work. The JavaScript wrapper computes nothing. The package has no dependencies and has TypeScript types.

## Install

```sh
npm install @ricemath/fluid-twophase
```

- Version 0.1.1 is on npm (released 2026-12-10).
- Use Node 22 or later, or a browser that supports WebAssembly. Any platform that runs one of these works.
- The package is an ES module only. Use `import`, not `require`.
- The import line is:

```js
import { load, FluidTwophaseError } from '@ricemath/fluid-twophase';
```

## Quick start

Run this program in Node. `load()` with no argument reads the .wasm file that is packaged with the wrapper. All numbers are in SI units: kg/m^3 for density and Pa s for viscosity.

```js
import { load } from '@ricemath/fluid-twophase';

const module = await load();
const phases = [1000, 1.2, 1e-3, 1e-5];
console.log(module.f64.homogeneousVoidFraction(0.3, phases));
// prints: 0.997207818109294
console.log(module.f64.lockhartMartinelliGradient(100, 10, 20));
// prints: 742.4555320336759
```

This program shows an error. The quality `x` must be from 0 to 1, so the value 2 is refused:

```js
import { load, FluidTwophaseError } from '@ricemath/fluid-twophase';

const module = await load();
const phases = [1000, 1.2, 1e-3, 1e-5];
try {
  module.f64.homogeneousVoidFraction(2, phases);
} catch (error) {
  if (error instanceof FluidTwophaseError) console.log(error.status, error.code, error.input);
}
// prints: 257 invalid_input x
```

In a browser, `load()` with no argument finds `fluid-twophase.wasm` next to `fluid-twophase.js`.
When a bundler moves the .wasm file, pass the bytes or a compiled `WebAssembly.Module`:

```js
import { load } from '@ricemath/fluid-twophase';

const bytes = await (await fetch('/assets/fluid-twophase.wasm')).arrayBuffer();
const module = await load(bytes);
```

`load(source)` accepts an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. It returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. Use `f64` for double precision and `f32` for single precision.

## Functions

`f64` and `f32` each have `call(name, args)` and one camelCase member for each function. The file `fluid-twophase.d.ts` holds the TypeScript type of each member. Each function gives one JavaScript number.

Each example below runs after these lines. It prints the result for double precision (`f64`), then for single precision (`f32`):

```js
import { load } from '@ricemath/fluid-twophase';

const { f64, f32 } = await load();
```

The first words to know:

- **Quality (`x`):** the share of the mass flow that is gas. It goes from 0 (all liquid) to 1 (all gas).
- **Void fraction (`alpha`):** the share of the pipe cross-section that the gas fills.
- **Slip ratio:** the gas speed divided by the liquid speed. A value of 1 means that both move at the same speed.
- **Mass flux:** the mass that flows each second through one square metre of the pipe cross-section. The unit is kg/(m² s).
- **Pressure gradient:** the pressure loss for each metre of pipe. The unit is Pa/m.
- **Multiplier:** a number that says how many times the pressure loss of the two-phase flow is bigger than the loss of one phase alone.

All functions use one set of units that you choose. The examples use SI units.

This table is the index. Each name links to its section.

| Function | Module name |
|----------|-------------|
| [`homogeneousVoidFraction`](#homogeneousvoidfraction) | `homogeneous_void_fraction` |
| [`homogeneousDensity`](#homogeneousdensity) | `homogeneous_density` |
| [`mcadamsViscosity`](#mcadamsviscosity) | `mcadams_viscosity` |
| [`lockhartMartinelliXtt`](#lockhartmartinellixtt) | `lockhart_martinelli_xtt` |
| [`slipVoidFraction`](#slipvoidfraction) | `slip_void_fraction` |
| [`ziviVoidFraction`](#zivivoidfraction) | `zivi_void_fraction` |
| [`chisholmVoidFraction`](#chisholmvoidfraction) | `chisholm_void_fraction` |
| [`smithVoidFraction`](#smithvoidfraction) | `smith_void_fraction` |
| [`armandVoidFraction`](#armandvoidfraction) | `armand_void_fraction` |
| [`lockhartMartinelliVoidFraction`](#lockhartmartinellivoidfraction) | `lockhart_martinelli_void_fraction` |
| [`martinelliParameter`](#martinelliparameter) | `martinelli_parameter` |
| [`chisholmLiquidMultiplier`](#chisholmliquidmultiplier) | `chisholm_liquid_multiplier` |
| [`chisholmGasMultiplier`](#chisholmgasmultiplier) | `chisholm_gas_multiplier` |
| [`lockhartMartinelliGradient`](#lockhartmartinelligradient) | `lockhart_martinelli_gradient` |
| [`equilibriumQuality`](#equilibriumquality) | `equilibrium_quality` |
| [`twoPhaseFroudeNumber`](#twophasefroudenumber) | `two_phase_froude_number` |
| [`twoPhaseWeberNumber`](#twophasewebernumber) | `two_phase_weber_number` |
| [`frictionGradient`](#frictiongradient) | `friction_gradient` |
| [`mullerSteinhagenHeckGradient`](#mullersteinhagenheckgradient) | `muller_steinhagen_heck_gradient` |
| [`superficialGasVelocity`](#superficialgasvelocity) | `superficial_gas_velocity` |
| [`superficialLiquidVelocity`](#superficialliquidvelocity) | `superficial_liquid_velocity` |
| [`slipQuality`](#slipquality) | `slip_quality` |
| [`slipRatio`](#slipratio) | `slip_ratio` |
| [`friedelMultiplier`](#friedelmultiplier) | `friedel_multiplier` |
| [`voidWeightedDensity`](#voidweighteddensity) | `void_weighted_density` |
| [`momentumDensity`](#momentumdensity) | `momentum_density` |
| [`hydrostaticGradient`](#hydrostaticgradient) | `hydrostatic_gradient` |
| [`gasVelocity`](#gasvelocity) | `gas_velocity` |
| [`liquidVelocity`](#liquidvelocity) | `liquid_velocity` |
| [`driftFluxVoidFraction`](#driftfluxvoidfraction) | `drift_flux_void_fraction` |
| [`rouhaniAxelssonVoidFraction`](#rouhaniaxelssonvoidfraction) | `rouhani_axelsson_void_fraction` |
| [`chisholmBCoefficient`](#chisholmbcoefficient) | `chisholm_b_coefficient` |
| [`chisholmBMultiplier`](#chisholmbmultiplier) | `chisholm_b_multiplier` |
| [`chisholmBGradient`](#chisholmbgradient) | `chisholm_b_gradient` |
| [`driftFluxQuality`](#driftfluxquality) | `drift_flux_quality` |
| [`totalSuperficialVelocity`](#totalsuperficialvelocity) | `total_superficial_velocity` |
| [`fauskeVoidFraction`](#fauskevoidfraction) | `fauske_void_fraction` |
| [`huqLothVoidFraction`](#huqlothvoidfraction) | `huq_loth_void_fraction` |
| [`baroczyVoidFraction`](#baroczyvoidfraction) | `baroczy_void_fraction` |
| [`gronnerudMultiplier`](#gronnerudmultiplier) | `gronnerud_multiplier` |
| [`gronnerudGradient`](#gronnerudgradient) | `gronnerud_gradient` |
| [`gregoryScottVoidFraction`](#gregoryscottvoidfraction) | `gregory_scott_void_fraction` |
| [`nicklinWilkesDavidsonVoidFraction`](#nicklinwilkesdavidsonvoidfraction) | `nicklin_wilkes_davidson_void_fraction` |
| [`dixVoidFraction`](#dixvoidfraction) | `dix_void_fraction` |
| [`rouhaniAxelsson2VoidFraction`](#rouhaniaxelsson2voidfraction) | `rouhani_axelsson_2_void_fraction` |
| [`accelerationPressureChange`](#accelerationpressurechange) | `acceleration_pressure_change` |
| [`homogeneousAccelerationPressureChange`](#homogeneousaccelerationpressurechange) | `homogeneous_acceleration_pressure_change` |

The `phases` argument holds the density and viscosity of the liquid and of the gas. It is a list of four values (`rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`) or an object with these names. For example, `[1000, 1.2, 1e-3, 1e-5]` is the same as `{ rho_liquid: 1000, rho_gas: 1.2, mu_liquid: 1e-3, mu_gas: 1e-5 }`.

## Number types

The plain function takes JavaScript numbers. The same name ending in `F32` rounds
all inputs with `Math.fround`, uses the single precision calculation, and gives a
single precision result as a JavaScript number. For example,
`f64.equilibriumQualityF32(3, 2, 4)` gives `0.5`.

The ending `Ratio` accepts `bigint` integers and `{ num, den }` records with bigint
parts, mixed in one call. For example,
`f64.equilibriumQualityRatio(3n, { num: 2n, den: 1n }, 4n)` gives
`{ num: 1n, den: 2n }`. Integer inputs use this same form; there is no separate
integer member. `f64.martinelliParameterRatio(4n, 1n)` gives `2`.
These names are also available on `f32`; a Ratio call always uses the table's
exact or double precision result, regardless of the namespace.

Each input part must fit a signed 64-bit integer, and denominators must be
nonzero. Exact formulas return a reduced ratio with bigint parts. Other formulas
round ratios once to double precision and return a number. They reject an integer
that double precision cannot hold, including `2n ** 53n + 1n`. Exact results use
the core's checked 128-bit fraction arithmetic and report overflow.
Phase records keep their current shape, with bigint or ratio values for each
field; their properties are converted once to double precision, as in the core.
Finite inputs above the single precision range are errors in the F32 form.

The [form omission list](../../docs/wasm-number-form-omissions.md) names functions
whose list, structure or result has no adapter in the current WebAssembly API.
Functions with `-` in the number-form table have no such form here.

### `homogeneousVoidFraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

- **Call:** `f64.homogeneousVoidFraction(x, phases)` and `f32.homogeneousVoidFraction(x, phases)`. Both give a `number`. The function name of the module is `homogeneous_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.homogeneousVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.homogeneousVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
```

```text
0.997207818109294
0.9972078204154968
```

- **Method:** It is the slip formula with a slip ratio of 1.

### `homogeneousDensity`

- **In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

- **Call:** `f64.homogeneousDensity(x, phases)` and `f32.homogeneousDensity(x, phases)`. Both give a `number`. The function name of the module is `homogeneous_density`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The mixture density, in the density unit of `phases` (for example kg/m³). The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.homogeneousDensity(0.3, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.homogeneousDensity(0.3, [1000, 1.2, 0.001, 0.00001]));
```

```text
3.9888312724371757
3.9888312816619873
```

- **Method:** It adds the volume of the gas and the volume of the liquid for one kilogram of mixture.

### `mcadamsViscosity`

- **In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

- **Call:** `f64.mcadamsViscosity(x, phases)` and `f32.mcadamsViscosity(x, phases)`. Both give a `number`. The function name of the module is `mcadams_viscosity`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The mixture viscosity, in the viscosity unit of `phases` (for example Pa s). The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.mcadamsViscosity(0.3, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.mcadamsViscosity(0.3, [1000, 1.2, 0.001, 0.00001]));
```

```text
0.000032573289902280134
0.00003257328717154451
```

- **Method:** It uses the average of McAdams, which weights the viscosities by the mass shares.

### `lockhartMartinelliXtt`

- **In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

- **Call:** `f64.lockhartMartinelliXtt(x, phases)` and `f32.lockhartMartinelliXtt(x, phases)`. Both give a `number`. The function name of the module is `lockhart_martinelli_xtt`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | More than 0 and not more than 1. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The Lockhart-Martinelli parameter `Xtt`, no unit. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The quality is 0, or the result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.lockhartMartinelliXtt(0.3, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.lockhartMartinelliXtt(0.3, [1000, 1.2, 0.001, 0.00001]));
```

```text
0.11769817526032883
0.11769817769527435
```

- **Method:** It uses the power-law form of Lockhart and Martinelli for turbulent liquid and turbulent gas.

### `slipVoidFraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

- **Call:** `f64.slipVoidFraction(x, phases, slip)` and `f32.slipVoidFraction(x, phases, slip)`. Both give a `number`. The function name of the module is `slip_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `slip` | `number` | no unit | The slip ratio. | More than 0. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`, with the name of the first bad input). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.slipVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001], 2));
console.log(f32.slipVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001], 2));
```

```text
0.994431185361973
0.99443119764328
```

- **Method:** It balances the mass flow of each phase with the area that each phase fills.

### `ziviVoidFraction`

- **In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

- **Call:** `f64.ziviVoidFraction(x, phases)` and `f32.ziviVoidFraction(x, phases)`. Both give a `number`. The function name of the module is `zivi_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.ziviVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.ziviVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
```

```text
0.9743274377599358
0.9743274450302124
```

- **Method:** It uses the slip ratio of Zivi, the cube root of the density ratio.

### `chisholmVoidFraction`

- **In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

- **Call:** `f64.chisholmVoidFraction(x, phases)` and `f32.chisholmVoidFraction(x, phases)`. Both give a `number`. The function name of the module is `chisholm_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.chisholmVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.chisholmVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
```

```text
0.9575482249869511
0.9575482606887817
```

- **Method:** It uses the slip ratio of Chisholm, which depends on the quality and the density ratio.

### `smithVoidFraction`

- **In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

- **Call:** `f64.smithVoidFraction(x, phases)` and `f32.smithVoidFraction(x, phases)`. Both give a `number`. The function name of the module is `smith_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.smithVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.smithVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
```

```text
0.9652336093356371
0.965233564376831
```

- **Method:** It uses the slip ratio of Smith, with the constant `SMITH_K` (0.4).

### `armandVoidFraction`

- **In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

- **Call:** `f64.armandVoidFraction(x, phases)` and `f32.armandVoidFraction(x, phases)`. Both give a `number`. The function name of the module is `armand_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.armandVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.armandVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
```

```text
0.8306741124850419
0.8306741118431091
```

- **Method:** It multiplies the homogeneous void fraction by 0.833.

### `lockhartMartinelliVoidFraction`

- **In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

- **Call:** `f64.lockhartMartinelliVoidFraction(x, phases)` and `f32.lockhartMartinelliVoidFraction(x, phases)`. Both give a `number`. The function name of the module is `lockhart_martinelli_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type, for example at quality 0 (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.lockhartMartinelliVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.lockhartMartinelliVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
```

```text
0.9422476573080906
0.9422476887702942
```

- **Method:** It uses a power-law fit of the Lockhart-Martinelli parameter.

### `martinelliParameter`

- **In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

- **Call:** `f64.martinelliParameter(dpLiquid, dpGas)` and `f32.martinelliParameter(dpLiquid, dpGas)`. Both give a `number`. The function name of the module is `martinelli_parameter`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `dpLiquid` | `number` | Pa/m | The friction pressure gradient of the liquid alone. | 0 or more. |
| `dpGas` | `number` | the same unit | The friction pressure gradient of the gas alone. | More than 0. |

- **Result:** The Martinelli parameter, no unit. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.martinelliParameter(100, 10));
console.log(f32.martinelliParameter(100, 10));
```

```text
3.162277660168379
3.1622776985168457
```

- **Method:** It divides the square root of the liquid gradient by the square root of the gas gradient.

### `chisholmLiquidMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

- **Call:** `f64.chisholmLiquidMultiplier(martinelli, c)` and `f32.chisholmLiquidMultiplier(martinelli, c)`. Both give a `number`. The function name of the module is `chisholm_liquid_multiplier`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `martinelli` | `number` | no unit | The Martinelli parameter. | More than 0. |
| `c` | `number` | no unit | The Chisholm constant. | 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5). |

- **Result:** The liquid multiplier, no unit. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.chisholmLiquidMultiplier(1.5, 20));
console.log(f32.chisholmLiquidMultiplier(1.5, 20));
```

```text
14.777777777777779
14.777777671813965
```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `chisholmGasMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

- **Call:** `f64.chisholmGasMultiplier(martinelli, c)` and `f32.chisholmGasMultiplier(martinelli, c)`. Both give a `number`. The function name of the module is `chisholm_gas_multiplier`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `martinelli` | `number` | no unit | The Martinelli parameter. | 0 or more. |
| `c` | `number` | no unit | The Chisholm constant. | 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`. |

- **Result:** The gas multiplier, no unit. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.chisholmGasMultiplier(1.5, 20));
console.log(f32.chisholmGasMultiplier(1.5, 20));
```

```text
33.25
33.25
```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `lockhartMartinelliGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

- **Call:** `f64.lockhartMartinelliGradient(dpLiquid, dpGas, c)` and `f32.lockhartMartinelliGradient(dpLiquid, dpGas, c)`. Both give a `number`. The function name of the module is `lockhart_martinelli_gradient`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `dpLiquid` | `number` | Pa/m | The friction pressure gradient of the liquid alone. | 0 or more. |
| `dpGas` | `number` | the same unit | The friction pressure gradient of the gas alone. | 0 or more. |
| `c` | `number` | no unit | The Chisholm constant. | 0 or more. |

- **Result:** The two-phase friction pressure gradient, in the unit of the inputs. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.lockhartMartinelliGradient(100, 10, 20));
console.log(f32.lockhartMartinelliGradient(100, 10, 20));
```

```text
742.4555320336759
742.45556640625
```

- **Method:** It uses the Lockhart-Martinelli method with the constant of Chisholm.

### `equilibriumQuality`

- **In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

- **Call:** `f64.equilibriumQuality(enthalpy, hLiquid, hGas)` and `f32.equilibriumQuality(enthalpy, hLiquid, hGas)`. Both give a `number`. The function name of the module is `equilibrium_quality`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `enthalpy` | `number` | J/kg | The enthalpy of the mixture. | Any finite number. |
| `hLiquid` | `number` | J/kg | The enthalpy of the liquid. | Any finite number. |
| `hGas` | `number` | J/kg | The enthalpy of the gas. | It must be more than `h_liquid`. |

- **Result:** The quality, no unit. It is not limited to the range 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite (`FluidTwophaseError` with code `invalid_input`). `h_gas` is not more than `h_liquid`, or the result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.equilibriumQuality(1500000, 1000000, 2700000));
console.log(f32.equilibriumQuality(1500000, 1000000, 2700000));
```

```text
0.29411764705882354
0.29411765933036804
```

- **Method:** It places the enthalpy between the liquid value and the gas value.

### `twoPhaseFroudeNumber`

- **In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

- **Call:** `f64.twoPhaseFroudeNumber(massFlux, density, diameter, g)` and `f32.twoPhaseFroudeNumber(massFlux, density, diameter, g)`. Both give a `number`. The function name of the module is `two_phase_froude_number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | 0 or more. |
| `density` | `number` | kg/m³ | The density of the mixture. | More than 0. |
| `diameter` | `number` | m | The inside diameter of the pipe. | More than 0. |
| `g` | `number` | m/s² | The acceleration of gravity. | More than 0. |

- **Result:** The Froude number, no unit. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.twoPhaseFroudeNumber(300, 500, 0.05, 9.81));
console.log(f32.twoPhaseFroudeNumber(300, 500, 0.05, 9.81));
```

```text
0.7339449541284403
0.7339449524879456
```

- **Method:** It divides the square of the mass flux by gravity, diameter and the square of the density.

### `twoPhaseWeberNumber`

- **In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

- **Call:** `f64.twoPhaseWeberNumber(massFlux, density, diameter, sigma)` and `f32.twoPhaseWeberNumber(massFlux, density, diameter, sigma)`. Both give a `number`. The function name of the module is `two_phase_weber_number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | 0 or more. |
| `density` | `number` | kg/m³ | The density of the mixture. | More than 0. |
| `diameter` | `number` | m | The inside diameter of the pipe. | More than 0. |
| `sigma` | `number` | N/m | The surface tension of the liquid. | More than 0. |

- **Result:** The Weber number, no unit. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.twoPhaseWeberNumber(300, 500, 0.05, 0.07));
console.log(f32.twoPhaseWeberNumber(300, 500, 0.05, 0.07));
```

```text
128.57142857142856
128.57142639160156
```

- **Method:** It divides the square of the mass flux times the diameter by surface tension and density.

### `frictionGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

- **Call:** `f64.frictionGradient(darcyF, massFlux, diameter, density)` and `f32.frictionGradient(darcyF, massFlux, diameter, density)`. Both give a `number`. The function name of the module is `friction_gradient`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `darcyF` | `number` | no unit | The Darcy friction factor. | More than 0. |
| `massFlux` | `number` | kg/(m² s) | The mass flow for each unit of pipe cross-section. | 0 or more. |
| `diameter` | `number` | m | The inside diameter of the pipe. | More than 0. |
| `density` | `number` | kg/m³ | The density of the fluid. | More than 0. |

- **Result:** The friction pressure gradient, in Pa/m. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.frictionGradient(0.02, 300, 0.05, 500));
console.log(f32.frictionGradient(0.02, 300, 0.05, 500));
```

```text
35.99999999999999
36
```

- **Method:** It uses the Darcy-Weisbach equation.

### `mullerSteinhagenHeckGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

- **Call:** `f64.mullerSteinhagenHeckGradient(x, dpLiquidOnly, dpGasOnly)` and `f32.mullerSteinhagenHeckGradient(x, dpLiquidOnly, dpGasOnly)`. Both give a `number`. The function name of the module is `muller_steinhagen_heck_gradient`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `dpLiquidOnly` | `number` | Pa/m | The friction pressure gradient when all the flow is liquid. | 0 or more. |
| `dpGasOnly` | `number` | the same unit | The friction pressure gradient when all the flow is gas. | 0 or more. |

- **Result:** The two-phase friction pressure gradient, in the unit of the inputs. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.mullerSteinhagenHeckGradient(0.3, 200, 50));
console.log(f32.mullerSteinhagenHeckGradient(0.3, 200, 50));
```

```text
99.01944019168606
99.01943969726562
```

- **Method:** It uses the interpolation of Muller-Steinhagen and Heck.

### `superficialGasVelocity`

- **In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `f64.superficialGasVelocity(x, phases, massFlux)` and `f32.superficialGasVelocity(x, phases, massFlux)`. Both give a `number`. The function name of the module is `superficial_gas_velocity`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | 0 or more. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The superficial gas velocity, in m/s. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.superficialGasVelocity(0.3, [1000, 1.2, 0.001, 0.00001], 300));
console.log(f32.superficialGasVelocity(0.3, [1000, 1.2, 0.001, 0.00001], 300));
```

```text
75
75
```

- **Method:** It divides the gas mass flux by the gas density.

### `superficialLiquidVelocity`

- **In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `f64.superficialLiquidVelocity(x, phases, massFlux)` and `f32.superficialLiquidVelocity(x, phases, massFlux)`. Both give a `number`. The function name of the module is `superficial_liquid_velocity`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | 0 or more. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The superficial liquid velocity, in m/s. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.superficialLiquidVelocity(0.3, [1000, 1.2, 0.001, 0.00001], 300));
console.log(f32.superficialLiquidVelocity(0.3, [1000, 1.2, 0.001, 0.00001], 300));
```

```text
0.21
0.20999999344348907
```

- **Method:** It divides the liquid mass flux by the liquid density.

### `slipQuality`

- **In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

- **Call:** `f64.slipQuality(alpha, phases, slip)` and `f32.slipQuality(alpha, phases, slip)`. Both give a `number`. The function name of the module is `slip_quality`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `alpha` | `number` | no unit | The void fraction. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `slip` | `number` | no unit | The slip ratio. | More than 0. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The quality, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.slipQuality(0.5, [1000, 1.2, 0.001, 0.00001], 2));
console.log(f32.slipQuality(0.5, [1000, 1.2, 0.001, 0.00001], 2));
```

```text
0.0023942537909018356
0.0023942538537085056
```

- **Method:** It solves the slip formula for the quality.

### `slipRatio`

- **In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

- **Call:** `f64.slipRatio(x, alpha, phases)` and `f32.slipRatio(x, alpha, phases)`. Both give a `number`. The function name of the module is `slip_ratio`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | More than 0 and less than 1. |
| `alpha` | `number` | no unit | The void fraction. | More than 0 and less than 1. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The slip ratio, no unit. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.slipRatio(0.3, 0.5, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.slipRatio(0.3, 0.5, [1000, 1.2, 0.001, 0.00001]));
```

```text
357.14285714285717
357.14288330078125
```

- **Method:** It compares the mass flows and the areas of the two phases.

### `friedelMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

- **Call:** `f64.friedelMultiplier(x, phases, sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g)` and `f32.friedelMultiplier(x, phases, sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g)`. Both give a `number`. The function name of the module is `friedel_multiplier`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `sigma` | `number` | N/m | The surface tension of the liquid. | More than 0. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | More than 0. |
| `diameter` | `number` | m | The inside diameter of the pipe. | More than 0. |
| `fLiquidOnly` | `number` | no unit | The friction factor when all the flow is liquid. | More than 0. |
| `fGasOnly` | `number` | no unit | The friction factor when all the flow is gas. | More than 0. Use the same type of factor (Darcy or Fanning) as for the liquid. |
| `g` | `number` | m/s² | The acceleration of gravity. | More than 0. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The multiplier, no unit. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.friedelMultiplier(0.3, [1000, 1.2, 0.001, 0.00001], 0.07, 300, 0.05, 0.03, 0.02, 9.81));
console.log(f32.friedelMultiplier(0.3, [1000, 1.2, 0.001, 0.00001], 0.07, 300, 0.05, 0.03, 0.02, 9.81));
```

```text
153.49321880845014
153.4932403564453
```

- **Method:** It uses the correlation of Friedel.

### `voidWeightedDensity`

- **In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

- **Call:** `f64.voidWeightedDensity(alpha, phases)` and `f32.voidWeightedDensity(alpha, phases)`. Both give a `number`. The function name of the module is `void_weighted_density`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `alpha` | `number` | no unit | The void fraction. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The density, in the density unit of `phases`. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.voidWeightedDensity(0.5, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.voidWeightedDensity(0.5, [1000, 1.2, 0.001, 0.00001]));
```

```text
500.6
500.6000061035156
```

- **Method:** It weights the two densities by the area share of each phase.

### `momentumDensity`

- **In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

- **Call:** `f64.momentumDensity(x, alpha, phases)` and `f32.momentumDensity(x, alpha, phases)`. Both give a `number`. The function name of the module is `momentum_density`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `alpha` | `number` | no unit | The void fraction. | More than 0 and less than 1. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The density, in the density unit of `phases`. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.momentumDensity(0.3, 0.5, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.momentumDensity(0.3, 0.5, [1000, 1.2, 0.001, 0.00001]));
```

```text
6.623393826996953
6.623393535614014
```

- **Method:** It uses the momentum balance of the separated-flow model.

### `hydrostaticGradient`

- **In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

- **Call:** `f64.hydrostaticGradient(alpha, phases, g, sinAngle)` and `f32.hydrostaticGradient(alpha, phases, g, sinAngle)`. Both give a `number`. The function name of the module is `hydrostatic_gradient`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `alpha` | `number` | no unit | The void fraction. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `g` | `number` | m/s² | The acceleration of gravity. | More than 0. |
| `sinAngle` | `number` | no unit | The sine of the angle of the pipe above horizontal. | From -1 (straight down) to 1 (straight up). |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The pressure gradient, in Pa/m. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.hydrostaticGradient(0.5, [1000, 1.2, 0.001, 0.00001], 9.81, 0.5));
console.log(f32.hydrostaticGradient(0.5, [1000, 1.2, 0.001, 0.00001], 9.81, 0.5));
```

```text
2455.443
2455.443115234375
```

- **Method:** It multiplies the mixture density by gravity and by the sine of the angle.

### `gasVelocity`

- **In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

- **Call:** `f64.gasVelocity(x, alpha, phases, massFlux)` and `f32.gasVelocity(x, alpha, phases, massFlux)`. Both give a `number`. The function name of the module is `gas_velocity`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `alpha` | `number` | no unit | The void fraction. | More than 0 and less than 1. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | 0 or more. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The gas speed, in m/s. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.gasVelocity(0.3, 0.5, [1000, 1.2, 0.001, 0.00001], 300));
console.log(f32.gasVelocity(0.3, 0.5, [1000, 1.2, 0.001, 0.00001], 300));
```

```text
150
150
```

- **Method:** It divides the gas mass flux by the gas density and by the area share of the gas.

### `liquidVelocity`

- **In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

- **Call:** `f64.liquidVelocity(x, alpha, phases, massFlux)` and `f32.liquidVelocity(x, alpha, phases, massFlux)`. Both give a `number`. The function name of the module is `liquid_velocity`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `alpha` | `number` | no unit | The void fraction. | More than 0 and less than 1. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | 0 or more. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The liquid speed, in m/s. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.liquidVelocity(0.3, 0.5, [1000, 1.2, 0.001, 0.00001], 300));
console.log(f32.liquidVelocity(0.3, 0.5, [1000, 1.2, 0.001, 0.00001], 300));
```

```text
0.42
0.41999998688697815
```

- **Method:** It divides the liquid mass flux by the liquid density and by the area share of the liquid.

### `driftFluxVoidFraction`

- **In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

- **Call:** `f64.driftFluxVoidFraction(x, phases, massFlux, c0, driftVelocity)` and `f32.driftFluxVoidFraction(x, phases, massFlux, c0, driftVelocity)`. Both give a `number`. The function name of the module is `drift_flux_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | More than 0. |
| `c0` | `number` | — | The distribution parameter. | It tells how the gas spreads over the cross-section. No unit. 1 or more. |
| `driftVelocity` | `number` | m/s | The speed at which the gas rises through the liquid. | 0 or more. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.driftFluxVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001], 300, 1.2, 0.2));
console.log(f32.driftFluxVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001], 300, 1.2, 0.2));
```

```text
0.8291690620439569
0.829168975353241
```

- **Method:** It uses the drift-flux relation of Zuber and Findlay.

### `rouhaniAxelssonVoidFraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

- **Call:** `f64.rouhaniAxelssonVoidFraction(x, phases, sigma, massFlux, g)` and `f32.rouhaniAxelssonVoidFraction(x, phases, sigma, massFlux, g)`. Both give a `number`. The function name of the module is `rouhani_axelsson_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `sigma` | `number` | N/m | The surface tension of the liquid. | More than 0. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | More than 0. |
| `g` | `number` | m/s² | The acceleration of gravity. | More than 0 (9.81 on Earth). |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.rouhaniAxelssonVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001], 0.07, 300, 9.81));
console.log(f32.rouhaniAxelssonVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001], 0.07, 300, 9.81));
```

```text
0.9184275623478075
0.918427586555481
```

- **Method:** It uses the drift-flux relation with the spread and the drift speed of Rouhani and Axelsson, in the form of Steiner.

### `chisholmBCoefficient`

- **In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

- **Call:** `f64.chisholmBCoefficient(gamma, massFlux)` and `f32.chisholmBCoefficient(gamma, massFlux)`. Both give a `number`. The function name of the module is `chisholm_b_coefficient`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `gamma` | `number` | no unit | The square root of the gas-only gradient divided by the square root of the liquid-only gradient. | More than 0. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | More than 0. |

- **Result:** The coefficient B, no unit. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.chisholmBCoefficient(10, 300));
console.log(f32.chisholmBCoefficient(10, 300));
```

```text
3.0022213997860536
3.0022213459014893
```

- **Method:** It picks a formula from ranges of `gamma` and of the mass flux.

### `chisholmBMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

- **Call:** `f64.chisholmBMultiplier(x, dpLiquidOnly, dpGasOnly, massFlux)` and `f32.chisholmBMultiplier(x, dpLiquidOnly, dpGasOnly, massFlux)`. Both give a `number`. The function name of the module is `chisholm_b_multiplier`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `dpLiquidOnly` | `number` | Pa/m | The friction pressure gradient when all the flow is liquid. | More than 0. |
| `dpGasOnly` | `number` | the same unit | The friction pressure gradient when all the flow is gas. | More than 0. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | More than 0. |

- **Result:** The multiplier, no unit. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.chisholmBMultiplier(0.3, 200, 50, 300));
console.log(f32.chisholmBMultiplier(0.3, 200, 50, 300));
```

```text
-0.010055511120042215
-0.0100555419921875
```

- **Method:** It uses the B method of Chisholm with an exponent of 0.25.

### `chisholmBGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

- **Call:** `f64.chisholmBGradient(x, dpLiquidOnly, dpGasOnly, massFlux)` and `f32.chisholmBGradient(x, dpLiquidOnly, dpGasOnly, massFlux)`. Both give a `number`. The function name of the module is `chisholm_b_gradient`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `dpLiquidOnly` | `number` | Pa/m | The friction pressure gradient when all the flow is liquid. | More than 0. |
| `dpGasOnly` | `number` | the same unit | The friction pressure gradient when all the flow is gas. | More than 0. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | More than 0. |

- **Result:** The two-phase friction pressure gradient, in the unit of the inputs. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.chisholmBGradient(0.3, 200, 50, 300));
console.log(f32.chisholmBGradient(0.3, 200, 50, 300));
```

```text
-2.011102224008443
-2.0111083984375
```

- **Method:** It multiplies the liquid-only gradient by the Chisholm B multiplier.

### `driftFluxQuality`

- **In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

- **Call:** `f64.driftFluxQuality(alpha, phases, massFlux, c0, driftVelocity)` and `f32.driftFluxQuality(alpha, phases, massFlux, c0, driftVelocity)`. Both give a `number`. The function name of the module is `drift_flux_quality`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `alpha` | `number` | no unit | The void fraction. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | More than 0. |
| `c0` | `number` | no unit | The distribution parameter. | 1 or more. |
| `driftVelocity` | `number` | m/s | The speed at which the gas rises through the liquid. | 0 or more. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The quality, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). No quality gives that void fraction, or the quality would be more than 1 (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.driftFluxQuality(0.5, [1000, 1.2, 0.001, 0.00001], 300, 1.2, 0.2));
console.log(f32.driftFluxQuality(0.5, [1000, 1.2, 0.001, 0.00001], 300, 1.2, 0.2));
```

```text
0.0027949690556997395
0.0027949693612754345
```

- **Method:** It solves the drift-flux relation for the quality.

### `totalSuperficialVelocity`

- **In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

- **Call:** `f64.totalSuperficialVelocity(x, phases, massFlux)` and `f32.totalSuperficialVelocity(x, phases, massFlux)`. Both give a `number`. The function name of the module is `total_superficial_velocity`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | 0 or more. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The total superficial velocity, in m/s. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.totalSuperficialVelocity(0.3, [1000, 1.2, 0.001, 0.00001], 300));
console.log(f32.totalSuperficialVelocity(0.3, [1000, 1.2, 0.001, 0.00001], 300));
```

```text
75.21
75.20999908447266
```

- **Method:** It adds the two superficial velocities.

### `fauskeVoidFraction`

- **In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

- **Call:** `f64.fauskeVoidFraction(x, phases)` and `f32.fauskeVoidFraction(x, phases)`. Both give a `number`. The function name of the module is `fauske_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.fauskeVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.fauskeVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
```

```text
0.9252157049189227
0.9252156615257263
```

- **Method:** It uses the slip ratio of Fauske, the square root of the density ratio.

### `huqLothVoidFraction`

- **In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

- **Call:** `f64.huqLothVoidFraction(x, phases)` and `f32.huqLothVoidFraction(x, phases)`. Both give a `number`. The function name of the module is `huq_loth_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.huqLothVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.huqLothVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
```

```text
0.9635152486848676
0.9635152816772461
```

- **Method:** It uses the formula of Huq and Loth.

### `baroczyVoidFraction`

- **In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

- **Call:** `f64.baroczyVoidFraction(x, phases)` and `f32.baroczyVoidFraction(x, phases)`. Both give a `number`. The function name of the module is `baroczy_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type, for example at quality 0 (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.baroczyVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.baroczyVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
```

```text
0.958745259410488
0.9587453007698059
```

- **Method:** It uses the power-law formula of Baroczy.

### `gronnerudMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

- **Call:** `f64.gronnerudMultiplier(x, phases, massFlux, diameter, g)` and `f32.gronnerudMultiplier(x, phases, massFlux, diameter, g)`. Both give a `number`. The function name of the module is `gronnerud_multiplier`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | More than 0. |
| `diameter` | `number` | m | The inside diameter of the pipe. | More than 0. |
| `g` | `number` | m/s² | The acceleration of gravity. | More than 0. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The multiplier, no unit. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.gronnerudMultiplier(0.3, [1000, 1.2, 0.001, 0.00001], 300, 0.05, 9.81));
console.log(f32.gronnerudMultiplier(0.3, [1000, 1.2, 0.001, 0.00001], 300, 0.05, 9.81));
```

```text
123.79728451382668
123.79729461669922
```

- **Method:** It uses the correlation of Gronnerud. The function does not check the range of the source data.

### `gronnerudGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

- **Call:** `f64.gronnerudGradient(x, phases, dpLiquidOnly, massFlux, diameter, g)` and `f32.gronnerudGradient(x, phases, dpLiquidOnly, massFlux, diameter, g)`. Both give a `number`. The function name of the module is `gronnerud_gradient`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `dpLiquidOnly` | `number` | Pa/m | The friction pressure gradient when all the flow is liquid. | 0 or more. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | More than 0. |
| `diameter` | `number` | m | The inside diameter of the pipe. | More than 0. |
| `g` | `number` | m/s² | The acceleration of gravity. | More than 0. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The two-phase friction pressure gradient, in the unit of `dp_liquid_only`. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.gronnerudGradient(0.3, [1000, 1.2, 0.001, 0.00001], 200, 300, 0.05, 9.81));
console.log(f32.gronnerudGradient(0.3, [1000, 1.2, 0.001, 0.00001], 200, 300, 0.05, 9.81));
```

```text
24759.456902765338
24759.458984375
```

- **Method:** It multiplies the liquid-only gradient by the Gronnerud multiplier.

### `gregoryScottVoidFraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

- **Call:** `f64.gregoryScottVoidFraction(x, phases)` and `f32.gregoryScottVoidFraction(x, phases)`. Both give a `number`. The function name of the module is `gregory_scott_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.gregoryScottVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.gregoryScottVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001]));
```

```text
0.8379897631170538
0.8379896879196167
```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.19 and no drift.

### `nicklinWilkesDavidsonVoidFraction`

- **In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

- **Call:** `f64.nicklinWilkesDavidsonVoidFraction(x, phases, massFlux, diameter, g)` and `f32.nicklinWilkesDavidsonVoidFraction(x, phases, massFlux, diameter, g)`. Both give a `number`. The function name of the module is `nicklin_wilkes_davidson_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | More than 0. |
| `diameter` | `number` | m | The inside diameter of the pipe. | More than 0. |
| `g` | `number` | m/s² | The acceleration of gravity. | More than 0. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.nicklinWilkesDavidsonVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001], 300, 0.05, 9.81));
console.log(f32.nicklinWilkesDavidsonVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001], 300, 0.05, 9.81));
```

```text
0.8287556099314058
0.8287555575370789
```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.2 and a drift speed that comes from the pipe diameter.

### `dixVoidFraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

- **Call:** `f64.dixVoidFraction(x, phases, sigma, massFlux, g)` and `f32.dixVoidFraction(x, phases, sigma, massFlux, g)`. Both give a `number`. The function name of the module is `dix_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `sigma` | `number` | N/m | The surface tension of the liquid. | More than 0. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | More than 0. |
| `g` | `number` | m/s² | The acceleration of gravity. | More than 0. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.dixVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001], 0.07, 300, 9.81));
console.log(f32.dixVoidFraction(0.3, [1000, 1.2, 0.001, 0.00001], 0.07, 300, 9.81));
```

```text
0.946941019082587
0.9469408988952637
```

- **Method:** It uses the drift-flux relation of Dix.

### `rouhaniAxelsson2VoidFraction`

- **In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

- **Call:** `f64.rouhaniAxelsson2VoidFraction(x, phases, sigma, massFlux, diameter, g)` and `f32.rouhaniAxelsson2VoidFraction(x, phases, sigma, massFlux, diameter, g)`. Both give a `number`. The function name of the module is `rouhani_axelsson_2_void_fraction`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `x` | `number` | no unit | The quality. | From 0 to 1, both included. |
| `phases` | `Phases` | kg/m³ and Pa s | The densities and viscosities of the two phases. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `sigma` | `number` | N/m | The surface tension of the liquid. | More than 0. |
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | More than 0. |
| `diameter` | `number` | m | The inside diameter of the pipe. | More than 0. |
| `g` | `number` | m/s² | The acceleration of gravity. | More than 0. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The void fraction, no unit, from 0 to 1. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.rouhaniAxelsson2VoidFraction(0.3, [1000, 1.2, 0.001, 0.00001], 0.07, 300, 0.05, 9.81));
console.log(f32.rouhaniAxelsson2VoidFraction(0.3, [1000, 1.2, 0.001, 0.00001], 0.07, 300, 0.05, 9.81));
```

```text
0.8202844492509169
0.8202844858169556
```

- **Method:** It uses the drift-flux relation of Rouhani and Axelsson, form II.

### `accelerationPressureChange`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

- **Call:** `f64.accelerationPressureChange(massFlux, xIn, alphaIn, phasesIn, xOut, alphaOut, phasesOut)` and `f32.accelerationPressureChange(massFlux, xIn, alphaIn, phasesIn, xOut, alphaOut, phasesOut)`. Both give a `number`. The function name of the module is `acceleration_pressure_change`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | More than 0. |
| `xIn` | `number` | no unit | The quality at the inlet. | From 0 to 1, both included. |
| `alphaIn` | `number` | no unit | The void fraction at the inlet. | More than 0 and less than 1. |
| `phasesIn` | `Phases` | kg/m³ and Pa s | The phase properties at the inlet. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `xOut` | `number` | no unit | The quality at the outlet. | From 0 to 1, both included. |
| `alphaOut` | `number` | no unit | The void fraction at the outlet. | More than 0 and less than 1. |
| `phasesOut` | `Phases` | kg/m³ and Pa s | The phase properties at the outlet. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The pressure change, in Pa. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.accelerationPressureChange(300, 0.1, 0.5, [1000, 1.2, 0.001, 0.00001], 0.3, 0.7, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.accelerationPressureChange(300, 0.1, 0.5, [1000, 1.2, 0.001, 0.00001], 0.3, 0.7, [1000, 1.2, 0.001, 0.00001]));
```

```text
8144.057142857143
8144.056640625
```

- **Method:** It takes the change of the momentum flux between the outlet and the inlet.

### `homogeneousAccelerationPressureChange`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

- **Call:** `f64.homogeneousAccelerationPressureChange(massFlux, xIn, phasesIn, xOut, phasesOut)` and `f32.homogeneousAccelerationPressureChange(massFlux, xIn, phasesIn, xOut, phasesOut)`. Both give a `number`. The function name of the module is `homogeneous_acceleration_pressure_change`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|------|------|------|---------|--------|
| `massFlux` | `number` | kg/(m² s) | The total mass flow for each unit of pipe cross-section. | More than 0. |
| `xIn` | `number` | no unit | The quality at the inlet. | From 0 to 1, both included. |
| `phasesIn` | `Phases` | kg/m³ and Pa s | The phase properties at the inlet. A list of four numbers or an object, as the note below the table says. | See the note below the table. |
| `xOut` | `number` | no unit | The quality at the outlet. | From 0 to 1, both included. |
| `phasesOut` | `Phases` | kg/m³ and Pa s | The phase properties at the outlet. A list of four numbers or an object, as the note below the table says. | See the note below the table. |

  Note on `phases`: give four numbers in this order: liquid density, gas density, liquid viscosity, gas viscosity. Each is more than 0. The gas density is less than the liquid density. The gas viscosity is not more than the liquid viscosity.

- **Result:** The pressure change, in Pa. The type is `number`. The `f32` member rounds the inputs to single precision and widens the f32 result to a JavaScript number.
- **Errors:** An input is not finite or is outside the range above (`FluidTwophaseError` with code `invalid_input`). The result is too big for the number type (`FluidTwophaseError` with code `no_value`). The call throws `FluidTwophaseError`. Its `input` field names the first bad input. Correct that input and call again.
- **Example:**

```js
console.log(f64.homogeneousAccelerationPressureChange(300, 0.1, [1000, 1.2, 0.001, 0.00001], 0.3, [1000, 1.2, 0.001, 0.00001]));
console.log(f32.homogeneousAccelerationPressureChange(300, 0.1, [1000, 1.2, 0.001, 0.00001], 0.3, [1000, 1.2, 0.001, 0.00001]));
```

```text
14982.000000000004
14982
```

- **Method:** It takes the change of the momentum flux with the homogeneous density.

### `thomVoidFraction`

`module.f64.thomVoidFraction(x, gamma)` calls `thom_void_fraction`; `module.f32` selects f32. Scalar SI inputs, results and errors match Rust.

### `thomBoilingSuperheat`

`module.f64.thomBoilingSuperheat(heatFlux, pressure)` calls `thom_boiling_superheat`; `module.f32` selects f32. Scalar SI inputs, results and errors match Rust.

### `cooperPoolBoilingHtc`

`module.f64.cooperPoolBoilingHtc(pR, roughnessUm, molarMass, heatFlux)` calls `cooper_pool_boiling_htc`; `module.f32` selects f32. Scalar SI inputs, results and errors match Rust.

### `chenEnhancementFactor`

`module.f64.chenEnhancementFactor(xTt)` calls `chen_enhancement_factor`; `module.f32` selects f32. Scalar SI inputs, results and errors match Rust.

### `chenSuppressionFactor`

`module.f64.chenSuppressionFactor(reTp)` calls `chen_suppression_factor`; `module.f32` selects f32. Scalar SI inputs, results and errors match Rust.

### `nusseltVerticalCondensationHtc`

`module.f64.nusseltVerticalCondensationHtc(rhoLiquid, rhoGas, muLiquid, kLiquid, hFg, g, length, deltaT)` calls `nusselt_vertical_condensation_htc`; `module.f32` selects f32. Scalar SI inputs, results and errors match Rust.

### `shahCondensationHtc`

`module.f64.shahCondensationHtc(hLiquid, x, pR)` calls `shah_condensation_htc`; `module.f32` selects f32. Scalar SI inputs, results and errors match Rust.

### `criticalPressureRatioLeung`

`module.f64.criticalPressureRatioLeung(w)` calls `critical_pressure_ratio_leung`; `module.f32` selects f32. Scalar SI inputs, results and errors match Rust.

### `criticalMassFluxLeung`

`module.f64.criticalMassFluxLeung(w, p0, rho0)` calls `critical_mass_flux_leung`; `module.f32` selects f32. Scalar SI inputs, results and errors match Rust.

### `criticalSlipRatioFauske`

`module.f64.criticalSlipRatioFauske(rhoLiquid, rhoGas)` calls `critical_slip_ratio_fauske`; `module.f32` selects f32. Scalar SI inputs, results and errors match Rust.

### `criticalSlipRatioMoody`

`module.f64.criticalSlipRatioMoody(rhoLiquid, rhoGas)` calls `critical_slip_ratio_moody`; `module.f32` selects f32. Scalar SI inputs, results and errors match Rust.

### `fittingMultiplierHomogeneous`

`module.f64.fittingMultiplierHomogeneous(x, rhoLiquid, rhoGas)` calls `fitting_multiplier_homogeneous`; `module.f32` selects f32. Scalar SI inputs, results and errors match Rust.

### `fittingMultiplierChisholm`

`module.f64.fittingMultiplierChisholm(x, rhoLiquid, rhoGas, b)` calls `fitting_multiplier_chisholm`; `module.f32` selects f32. Scalar SI inputs, results and errors match Rust.

## Uncertain inputs

Plain calls do not change. A call with numbers returns a number, as before. The same member also accepts
a measured input: a record `{ value, stdDev }`. You can mix numbers and records in argument order. A
number is exact (its deviation is 0). A `phases` list or object may hold records too.

Plain call and call with an uncertainty, side by side:

```js
const phases = [1000, 1.2, 1e-3, 1e-5];

// Plain call: returns a number.
f64.ziviVoidFraction(0.3, phases);
// 0.9743274377599358

// Same call with an uncertainty: returns an object.
const r = f64.ziviVoidFraction(
  { value: 0.3, stdDev: 0.01 },
  [{ value: 1000, stdDev: 5 }, { value: 1.2, stdDev: 0.06 }, 1e-3, 1e-5],
);
// r.value     0.9743274377599358 (the bits of the plain call)
// r.stdDev    0.0014563337840676845
// r.gradient  [0.11911181803854418, 0.00001667565452539618, -0.013896378771163485, 0, 0]
```

The result has `value`, `stdDev`, `gradient`, `warnings` and `unavailable`. `gradient` has one partial
derivative for each input in the order of the plain call (the four `phases` values count as four), also
for an exact input. `stdDev` keeps the unit of the value. A temperature deviation is a difference.

**The inputs are independent.** The module treats each record as its own, unrelated measurement:
the variance is the sum of the squares of each gradient entry times its deviation. The module takes no
correlation. A RiceMath `Uncertain` object is refused with an error, because its correlations would be
lost. If two inputs are correlated, use the gradient `g`, the deviations `s` and your correlation
matrix `C`: the variance is the sum over all `i` and `j` of `g[i] * g[j] * s[i] * s[j] * C[i][j]`.

```js
// rho_liquid and rho_gas (entries 1 and 2) have a correlation of 0.5.
const s = [0.01, 5, 0.06, 0, 0];
const c = (i, j) => (i === j ? 1 : (i + j === 3 && i * j === 2 ? 0.5 : 0));
let variance = 0;
r.gradient.forEach((gi, i) => r.gradient.forEach((gj, j) => { variance += gi * gj * s[i] * s[j] * c(i, j); }));
Math.sqrt(variance);
// 0.0014322669887818782
```

Errors and notes:

- A negative, infinite or NaN `stdDev` throws `FluidTwophaseError` with the reason `std_dev of input ... is negative, infinite or NaN`.
- A nominal value out of range throws the same error as the plain call.
- If the nominal value is valid but its interval of two standard deviations leaves the range, or the
  value is near a formula seam, the full result comes back with `warnings: [{ kind: 'near_limit', input }]`,
  and `console.warn` prints `near_limit: input`.
- Near a formula seam with a small step (at most 0.01 times the largest deviation of the output),
  the module compares all side combinations and widens `stdDev`. Near a seam with a larger step,
  `stdDev` and `gradient` are `null` and `unavailable` holds the reason; `value` stays normal.

## Errors

An input error or a computation error throws `FluidTwophaseError`. It extends `Error` and has these fields:

- `status`: the number of the error.
- `code`: the name of the error kind. It is `invalid_input`, `no_value`, `null_pointer`, `panic` or `unknown_error` for a function error, and `bad_call` for a refused call.
- `input`: the name of the first bad input, or an empty string.
- `reason`: a short text that says what is wrong.

`STATUS` lists the base status values: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100. Test `code` and not `status` to find the kind of error.

- **`invalid_input`:** an input is not finite or is outside its limits. Read `input` and `reason`, correct that input and call again.
- **`no_value`:** the inputs are good, but the result has no finite value. Change the inputs.
- **`bad_call`:** the module refused the call, because the argument count is wrong or the function name is unknown. This error comes from `call(name, args)`. The members of `f64` and `f32` give the right count.
- A panic traps as `WebAssembly.RuntimeError`. It is not converted into a status.

## Number types

- Every number is a JavaScript number, which is an f64 value.
- The `f64` members compute in double precision.
- The `f32` members round every input to single precision before they check and compute. They then widen the f32 result to a JavaScript number. The rounding can change whether an input is valid. For example, a very small positive input can round to 0.
- `Phases` is a list of four numbers or an object with the four names. In TypeScript, `Phases` is exported by `fluid-twophase.d.ts`. The same file exports `ResultList`, `Functions`, `Precision` and `Loaded`.
- The module takes at most 16,777,216 values in one call. Each `phases` argument counts as four values.
- The module has no imports. Use one instance for each thread.

## Accuracy

The checks compare the module with an independent calculation at high precision, with the results of the Python package `fluids`, and with the native Rust build. The module gives the same bits as the native Rust build for every recorded check row.

The validation report records the error for each function that has reference rows, in `f64` and, where there are `f32` reference rows, in `f32`. The largest error in it is 26.33 units of the machine epsilon, times a scale that each row sets. This is a check of the arithmetic, not a claim about experiments: no comparison with measured void fractions or pressure drops is recorded.

No published validity range of a correlation is checked. Inputs outside those ranges are extrapolated.

Not in this language: homogeneous_void_fraction_batch, homogeneous_density_batch, mcadams_viscosity_batch, slip_void_fraction_batch, batch_kernel (the batch functions are in the Rust library only).

## Release notes

Newest first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/CHANGELOG.md).

- **Unreleased:** plain-language pages for the library and for every function.
- **0.1.1 (2026-12-10):** the first npm release of `@ricemath/fluid-twophase`. It is a WebAssembly module with `f64` and `f32` members, error details in `FluidTwophaseError`, TypeScript types and a checked Node example. It has more functions than the first Rust release: the correlations of Fauske, Huq and Loth, Baroczy, Gregory and Scott, Nicklin, Wilkes and Davidson, Dix, Rouhani and Axelsson II, the Chisholm B method, Gronnerud, and the acceleration pressure change.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-twophase/issues).

## Technical notes

This section is for maintainers.

- The crate `wasm/` builds a module with a plain C ABI and no import. The file `wasm/js/fluid-twophase.js` loads it. The file `wasm/js/fluid-twophase.d.ts` is written by hand.
- Build the package files with `wasm/build-npm.sh`. It copies the module and the licence files to `wasm/js/`.
- Use one instance per thread. Its argument, result and error buffers belong to that instance.
- `wasm/tests/replay.mjs` runs every recorded row through `call` and compares status, result bits and detail field. `wasm/tests/check-types.mjs` compares the runtime exports with the declarations. `wasm/tests/readme.mjs` runs the examples of this page and compares each printed result with the block after it.
- The [WebAssembly document](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/wasm.md) holds the ABI table, the build steps and the details of the gate.
- Licence: MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
