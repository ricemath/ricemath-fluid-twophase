# @ricemath/fluid-twophase

This package calculates gas-liquid two-phase flow quantities: void fraction, mixture density and viscosity, and two-phase pressure gradient. Every number comes from the packaged .wasm file. The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/fluid-twophase
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load, FluidTwophaseError } from '@ricemath/fluid-twophase';

// With no argument, load() reads the .wasm file packaged with the wrapper.
const module = await load();
// Illustrative SI properties: kg/m^3 for density and Pa s for viscosity.
const phases = [1000, 1.2, 1e-3, 1e-5];
console.log(module.f64.homogeneousVoidFraction(0.3, phases));
// prints: 0.997207818109294
console.log(module.f64.lockhartMartinelliGradient(100, 10, 20));
// prints: 742.4555320336759
try {
  module.f64.homogeneousVoidFraction(2, phases);
} catch (error) {
  if (error instanceof FluidTwophaseError) console.log(error.status, error.code, error.input);
}
// prints: 257 invalid_input x
```

## Example (browser)

`load()` with no argument finds `fluid-twophase.wasm` next to `fluid-twophase.js`.
When a bundler moves the .wasm file, pass the bytes or a compiled `WebAssembly.Module`:

```js
import { load } from '@ricemath/fluid-twophase';

const bytes = await (await fetch('/assets/fluid-twophase.wasm')).arrayBuffer();
const module = await load(bytes);
```

`load(source)` accepts an `ArrayBuffer`, a typed array or a `WebAssembly.Module`.
It returns `version`, `exports`, `functionNames`, `f64` and `f32`.

## Functions

`f64` and `f32` each have `call(name, args)` and one camelCase member for each function.
A `phases` argument is a list of four values (`rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`) or an object with these names.

| Group | Members | What they give |
|-------|---------|----------------|
| Void fraction | `homogeneousVoidFraction`, `slipVoidFraction`, `ziviVoidFraction`, `chisholmVoidFraction`, `smithVoidFraction`, `armandVoidFraction`, `lockhartMartinelliVoidFraction`, `fauskeVoidFraction`, `huqLothVoidFraction`, `baroczyVoidFraction`, `gregoryScottVoidFraction`, `driftFluxVoidFraction`, `rouhaniAxelssonVoidFraction`, `rouhaniAxelsson2VoidFraction`, `nicklinWilkesDavidsonVoidFraction`, `dixVoidFraction` | Void fraction from the quality and the phase properties |
| Mixture properties | `homogeneousDensity`, `mcadamsViscosity`, `voidWeightedDensity`, `momentumDensity` | Density and viscosity of the mixture |
| Quality and slip | `equilibriumQuality`, `slipQuality`, `slipRatio`, `driftFluxQuality` | Quality and slip ratio |
| Velocity | `superficialGasVelocity`, `superficialLiquidVelocity`, `totalSuperficialVelocity`, `gasVelocity`, `liquidVelocity` | Superficial and actual velocities |
| Dimensionless numbers | `twoPhaseFroudeNumber`, `twoPhaseWeberNumber`, `lockhartMartinelliXtt`, `martinelliParameter` | Froude, Weber and Martinelli numbers |
| Multipliers and gradients | `chisholmLiquidMultiplier`, `chisholmGasMultiplier`, `chisholmBCoefficient`, `chisholmBMultiplier`, `chisholmBGradient`, `lockhartMartinelliGradient`, `friedelMultiplier`, `gronnerudMultiplier`, `gronnerudGradient`, `mullerSteinhagenHeckGradient`, `frictionGradient`, `hydrostaticGradient` | Two-phase multipliers and pressure gradients |
| Pressure change | `accelerationPressureChange`, `homogeneousAccelerationPressureChange` | Acceleration pressure change |

The file `fluid-twophase.d.ts` gives the arguments of each member.

## Errors

An input or computation error throws `FluidTwophaseError`. It has `status`, `code`, `input` and `reason`.
`STATUS` lists the status values: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.
`BAD_CALL` means the module refused the call: wrong argument count or unknown function name.
A panic traps as `WebAssembly.RuntimeError`. It is not converted into a status.

## Numbers and accuracy

JavaScript transports numbers as f64. The `f32` calls round every input to f32 before validation and computation. They then widen the f32 result to a JavaScript number.
Rounding can change whether an input is valid.
Use SI units: kg/m^3 for density and Pa s for viscosity.
The module gives the same bits as the native Rust build for the recorded fixture rows.
The import list of the module is empty. Use one instance for each thread.
No published correlation validity range is checked. Inputs outside those ranges are extrapolated.

## Documentation

See the [WebAssembly documentation](https://github.com/ricemath/ricemath-fluid-twophase/blob/HEAD/docs/wasm.md) for the functions, the status codes and the errors.

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
