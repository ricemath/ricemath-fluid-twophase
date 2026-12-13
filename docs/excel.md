# FLUIDTWOPHASE for Excel (ricemath-fluid-twophase)

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#vb)

This library does calculations for a gas and a liquid that flow together in a pipe. Steam and water in a boiler tube are one example. Air and water in a pipe are another. Engineers must know how much of the pipe the gas fills, how fast each part moves, and how much pressure the flow loses. These numbers decide the size of pumps and pipes. You give the library the density and viscosity of each part and a few facts about the flow. It gives you a number, or an error that names the input that is wrong. For example: 1 percent of the mass of a flow of water and air is air. You ask how much of the pipe cross-section the air fills. The library answers 0.91. So the air fills 91 percent of the pipe, although it is only 1 percent of the mass.

This page is for a person who uses the library in Excel. Each function is a worksheet formula with the name `FLUIDTWOPHASE.<NAME>`. The library has two Excel routes. One is an Office add-in (Office.js). The other is an XLL file for 64-bit Excel for Windows. Both routes give the same names and the same numbers.

## Install

Excel is not in a package registry. You build it from a checkout of this repository. Nothing is published to AppSource or npm.

**Which one to choose:**

- **Office add-in:** works in Excel on the web, on Mac and on Windows, when the host supports custom functions and the shared runtime. It needs a small web server on your own computer.
- **XLL:** works in 64-bit Excel for Windows only. It needs no web server. It is not signed. The steps are in [the XLL page](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel-xll.md).
- Load only one of them. Both use the same function names.

**Supported versions and platforms:** Node 22 or later and a Rust toolchain with the `wasm32-unknown-unknown` target to build the add-in. Excel with custom functions and shared runtime support to run it. The build commands below run from the repository root.

**Add-in build steps** (these are **owner steps**: they need an Excel host):

Run commands from the repository root. Node 22 or later is required for the checked example and tests.
The TypeScript sources use erasable syntax.

1. Prepare the Rust target (`rustup target add wasm32-unknown-unknown`, owner setup) and build:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release \
     -p ricemath-fluid-twophase-wasm --target wasm32-unknown-unknown
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_fluid_twophase_wasm.wasm target/wasm/
   ```

2. With `tsc` on PATH, build the add-in:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The builder checks metadata and the manifest, compiles TypeScript and copies the wrapper,
   HTML, metadata, manifest and available wasm module into the output tree. A missing wasm
   module is reported as `SKIPPED`; provide it before sideloading.

3. Serve `target/excel/dist` over HTTPS on `localhost:3000` using a locally trusted certificate.
   The manifest URLs are sideload placeholders, rooted at
   `https://localhost:3000/excel/`. Keep that directory layout and configure the server
   to serve `.wasm` as `application/wasm`.
4. In a supporting Excel host, choose **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Host versions may present the upload option differently.
   Enter the four phase properties in A1:A4, then enter one of the formulas below.

The add-in has no import line. After you load it, type a formula in a cell. For example: `=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(0.3,A1:A4)`.

## Quick start

Type four phase properties in A1:A4 in this order: liquid density (kg/m³), gas density (kg/m³), liquid viscosity (Pa s), gas viscosity (Pa s). Use for example 1000, 1.2, 0.001, 0.00001 (illustrative SI values). Then type a formula in any cell. The Node program below does the same calls without Excel. The first five calls give a result. The last two calls show an error: an invalid quality, and a phase range with only two cells.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_fluid_twophase_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result
=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(0.3,A1:A4) | 0.997207818109
=FLUIDTWOPHASE.ZIVI_VOID_FRACTION(0.3,A1:A4) | 0.974327437760
=FLUIDTWOPHASE.LOCKHART_MARTINELLI_GRADIENT(100,10,20) | 742.455532034
=FLUIDTWOPHASE.HYDROSTATIC_GRADIENT(0.8,A1:A4,9.81,1) | 1971.41760000
=FLUIDTWOPHASE.SUPERFICIAL_GAS_VELOCITY(0.3,A1:A4,100) | 25.0000000000
=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(2,A1:A4) | #NUM!: x: outside its interval
=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(0.3,A1:A2) | #VALUE!: bad_call: wrong argument count
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/fluid-twophase.js";
import type { Phases } from "../../wasm/js/fluid-twophase.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));
const phases: Phases = [1000, 1.2, 0.001, 0.00001];

function row(formula: string, evaluate: () => number): void {
  let cell: string;
  try {
    cell = evaluate().toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    cell = error.message;
  }
  console.log(`${formula} | ${cell}`);
}

console.log("Formula | Result");
row("=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(0.3,A1:A4)", (): number =>
  functions.homogeneous_void_fraction(0.3, phases),
);
row("=FLUIDTWOPHASE.ZIVI_VOID_FRACTION(0.3,A1:A4)", (): number =>
  functions.zivi_void_fraction(0.3, phases),
);
row("=FLUIDTWOPHASE.LOCKHART_MARTINELLI_GRADIENT(100,10,20)", (): number =>
  functions.lockhart_martinelli_gradient(100, 10, 20),
);
row("=FLUIDTWOPHASE.HYDROSTATIC_GRADIENT(0.8,A1:A4,9.81,1)", (): number =>
  functions.hydrostatic_gradient(0.8, phases, 9.81, 1),
);
row("=FLUIDTWOPHASE.SUPERFICIAL_GAS_VELOCITY(0.3,A1:A4,100)", (): number =>
  functions.superficial_gas_velocity(0.3, phases, 100),
);
row("=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(2,A1:A4)", (): number =>
  functions.homogeneous_void_fraction(2, phases),
);
row("=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(0.3,A1:A2)", (): number =>
  // Deliberately model a range with only two phase cells.
  functions.homogeneous_void_fraction(0.3, [1000, 1.2] as unknown as Phases),
);
```

## Functions

Use the namespace `FLUIDTWOPHASE`. Only double precision (`f64`) is in Excel. Every function returns one number. Use one set of units in a call. All numbers must be finite. The library does not check the published validity range of a correlation. Outside that range the result is an extrapolation.

A `phases` input is a range of four number cells in this order: `rho_liquid`, `rho_gas` (kg/m³), `mu_liquid`, `mu_gas` (Pa s). All four must be more than 0, with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`. A row of 4, a column of 4 or a 2 by 2 range is good. `phases_in` and `phases_out` follow the same rules. Use your own fluid properties.

`LOCKHART_MARTINELLI_XTT` has no finite value at x = 0. A function that needs a void fraction strictly inside the range rejects 0 and 1. `EQUILIBRIUM_QUALITY` can give a value outside 0 to 1; it does not clamp the result.

| Excel name | Arguments, units and ranges |
|---|---|
| [`FLUIDTWOPHASE.SLIP_VOID_FRACTION`](#slipvoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`slip`: Gas velocity over liquid velocity (unitless), finite and greater than zero. |
| [`FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION`](#homogeneousvoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.HOMOGENEOUS_DENSITY`](#homogeneousdensity) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.MCADAMS_VISCOSITY`](#mcadamsviscosity) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.LOCKHART_MARTINELLI_XTT`](#lockhartmartinellixtt) | `x`: Mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.MARTINELLI_PARAMETER`](#martinelliparameter) | `dp_liquid`: Liquid phase gradient (Pa/m), finite >= 0.<br>`dp_gas`: Gas phase gradient (Pa/m), finite > 0. |
| [`FLUIDTWOPHASE.CHISHOLM_LIQUID_MULTIPLIER`](#chisholmliquidmultiplier) | `martinelli`: Martinelli parameter (unitless), finite > 0.<br>`c`: Chisholm coefficient (unitless), finite >= 0. |
| [`FLUIDTWOPHASE.CHISHOLM_GAS_MULTIPLIER`](#chisholmgasmultiplier) | `martinelli`: Martinelli parameter (unitless), finite >= 0.<br>`c`: Chisholm coefficient (unitless), finite >= 0. |
| [`FLUIDTWOPHASE.LOCKHART_MARTINELLI_GRADIENT`](#lockhartmartinelligradient) | `dp_liquid`: Liquid phase gradient (Pa/m), finite >= 0.<br>`dp_gas`: Gas phase gradient (Pa/m), finite >= 0.<br>`c`: Chisholm coefficient (unitless), finite >= 0. |
| [`FLUIDTWOPHASE.CHISHOLM_B_COEFFICIENT`](#chisholmbcoefficient) | `gamma`: Square-root gas-only/liquid-only gradient ratio (unitless), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0. |
| [`FLUIDTWOPHASE.CHISHOLM_B_MULTIPLIER`](#chisholmbmultiplier) | `x`: Mass fraction (unitless), finite in [0, 1].<br>`dp_liquid_only`: Whole-flow liquid-only gradient (Pa/m), finite > 0.<br>`dp_gas_only`: Whole-flow gas-only gradient (Pa/m), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0. |
| [`FLUIDTWOPHASE.CHISHOLM_B_GRADIENT`](#chisholmbgradient) | `x`: Mass fraction (unitless), finite in [0, 1].<br>`dp_liquid_only`: Whole-flow liquid-only gradient (Pa/m), finite > 0.<br>`dp_gas_only`: Whole-flow gas-only gradient (Pa/m), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0. |
| [`FLUIDTWOPHASE.DRIFT_FLUX_QUALITY`](#driftfluxquality) | `alpha`: Void fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`c0`: Distribution parameter (unitless), finite >= 1.<br>`drift_velocity`: Drift velocity (m/s), finite >= 0. |
| [`FLUIDTWOPHASE.TOTAL_SUPERFICIAL_VELOCITY`](#totalsuperficialvelocity) | `x`: Mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0. |
| [`FLUIDTWOPHASE.SUPERFICIAL_GAS_VELOCITY`](#superficialgasvelocity) | `x`: Mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0. |
| [`FLUIDTWOPHASE.SUPERFICIAL_LIQUID_VELOCITY`](#superficialliquidvelocity) | `x`: Mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0. |
| [`FLUIDTWOPHASE.EQUILIBRIUM_QUALITY`](#equilibriumquality) | `enthalpy`: Mixture specific enthalpy (J/kg), finite.<br>`h_liquid`: Saturated liquid specific enthalpy (J/kg), finite.<br>`h_gas`: Saturated gas specific enthalpy (J/kg), finite > h_liquid. |
| [`FLUIDTWOPHASE.SLIP_QUALITY`](#slipquality) | `alpha`: Void fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`slip`: Gas/liquid velocity ratio (unitless), finite > 0. |
| [`FLUIDTWOPHASE.SLIP_RATIO`](#slipratio) | `x`: Mass fraction (unitless), finite in (0, 1).<br>`alpha`: Void fraction (unitless), finite in (0, 1).<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.FRIEDEL_MULTIPLIER`](#friedelmultiplier) | `x`: Mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`sigma`: Surface tension (N/m), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`f_liquid_only`: Whole-flow liquid friction factor (unitless), finite > 0; same convention as gas.<br>`f_gas_only`: Whole-flow gas friction factor (unitless), finite > 0; same convention as liquid.<br>`g`: Gravity acceleration (m/s^2), finite > 0. |
| [`FLUIDTWOPHASE.TWO_PHASE_FROUDE_NUMBER`](#twophasefroudenumber) | `mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0.<br>`density`: Density (kg/m^3), finite > 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`g`: Gravity acceleration (m/s^2), finite > 0. |
| [`FLUIDTWOPHASE.TWO_PHASE_WEBER_NUMBER`](#twophasewebernumber) | `mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0.<br>`density`: Density (kg/m^3), finite > 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`sigma`: Surface tension (N/m), finite > 0. |
| [`FLUIDTWOPHASE.FRICTION_GRADIENT`](#frictiongradient) | `darcy_f`: Darcy friction factor (unitless), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`density`: Density (kg/m^3), finite > 0. |
| [`FLUIDTWOPHASE.MULLER_STEINHAGEN_HECK_GRADIENT`](#mullersteinhagenheckgradient) | `x`: Mass fraction (unitless), finite in [0, 1].<br>`dp_liquid_only`: Whole-flow liquid-only gradient (Pa/m), finite >= 0.<br>`dp_gas_only`: Whole-flow gas-only gradient (Pa/m), finite >= 0. |
| [`FLUIDTWOPHASE.GRONNERUD_MULTIPLIER`](#gronnerudmultiplier) | `x`: Mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`g`: Gravity acceleration (m/s^2), finite > 0. |
| [`FLUIDTWOPHASE.GRONNERUD_GRADIENT`](#gronnerudgradient) | `x`: Mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`dp_liquid_only`: Whole-flow liquid-only gradient (Pa/m), finite >= 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`g`: Gravity acceleration (m/s^2), finite > 0. |
| [`FLUIDTWOPHASE.VOID_WEIGHTED_DENSITY`](#voidweighteddensity) | `alpha`: Void fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.MOMENTUM_DENSITY`](#momentumdensity) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`alpha`: Void fraction (unitless), finite in (0, 1).<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.ACCELERATION_PRESSURE_CHANGE`](#accelerationpressurechange) | `mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`x_in`: Gas mass fraction (unitless), finite in [0, 1].<br>`alpha_in`: Void fraction (unitless), finite in (0, 1).<br>`phases_in`: Four-cell phase range; units and constraints as above.<br>`x_out`: Gas mass fraction (unitless), finite in [0, 1].<br>`alpha_out`: Void fraction (unitless), finite in (0, 1).<br>`phases_out`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE`](#homogeneousaccelerationpressurechange) | `mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`x_in`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases_in`: Four-cell phase range; units and constraints as above.<br>`x_out`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases_out`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.HYDROSTATIC_GRADIENT`](#hydrostaticgradient) | `alpha`: Void fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`g`: Gravity acceleration (m/s^2), finite > 0.<br>`sin_angle`: Sine of upward inclination (unitless), finite in [-1, 1]. |
| [`FLUIDTWOPHASE.GAS_VELOCITY`](#gasvelocity) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`alpha`: Void fraction (unitless), finite in (0, 1).<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0. |
| [`FLUIDTWOPHASE.LIQUID_VELOCITY`](#liquidvelocity) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`alpha`: Void fraction (unitless), finite in (0, 1).<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0. |
| [`FLUIDTWOPHASE.DRIFT_FLUX_VOID_FRACTION`](#driftfluxvoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`c0`: Distribution parameter (unitless), finite >= 1.<br>`drift_velocity`: Drift velocity (m/s), finite >= 0. |
| [`FLUIDTWOPHASE.ROUHANI_AXELSSON_VOID_FRACTION`](#rouhaniaxelssonvoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`sigma`: Surface tension (N/m), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`g`: Gravity acceleration (m/s^2), finite > 0. |
| [`FLUIDTWOPHASE.GREGORY_SCOTT_VOID_FRACTION`](#gregoryscottvoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.NICKLIN_WILKES_DAVIDSON_VOID_FRACTION`](#nicklinwilkesdavidsonvoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`g`: Gravity acceleration (m/s^2), finite > 0. |
| [`FLUIDTWOPHASE.DIX_VOID_FRACTION`](#dixvoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`sigma`: Surface tension (N/m), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`g`: Gravity acceleration (m/s^2), finite > 0. |
| [`FLUIDTWOPHASE.ROUHANI_AXELSSON_2_VOID_FRACTION`](#rouhaniaxelsson2voidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`sigma`: Surface tension (N/m), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`g`: Gravity acceleration (m/s^2), finite > 0. |
| [`FLUIDTWOPHASE.ZIVI_VOID_FRACTION`](#zivivoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.CHISHOLM_VOID_FRACTION`](#chisholmvoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.SMITH_VOID_FRACTION`](#smithvoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.ARMAND_VOID_FRACTION`](#armandvoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.LOCKHART_MARTINELLI_VOID_FRACTION`](#lockhartmartinellivoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.FAUSKE_VOID_FRACTION`](#fauskevoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.HUQ_LOTH_VOID_FRACTION`](#huqlothvoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. |
| [`FLUIDTWOPHASE.BAROCZY_VOID_FRACTION`](#baroczyvoidfraction) | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. |

Each name above links to its section below.

### `SLIP_VOID_FRACTION`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

- **Call:** `=FLUIDTWOPHASE.SLIP_VOID_FRACTION(x,phases,slip)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `slip` | number | unitless | Gas velocity over liquid velocity | finite and greater than zero |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.SLIP_VOID_FRACTION(0.3,A1:A4,2)
0.994431185362
```

- **Method:** It balances the mass flow of each phase with the area that each phase fills.

### `HOMOGENEOUS_VOID_FRACTION`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

- **Call:** `=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(x,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(0.3,A1:A4)
0.997207818109
```

- **Method:** It is the slip formula with a slip ratio of 1.

### `HOMOGENEOUS_DENSITY`

- **In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

- **Call:** `=FLUIDTWOPHASE.HOMOGENEOUS_DENSITY(x,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The mixture density, in the density unit of `phases` (for example kg/m³). It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.HOMOGENEOUS_DENSITY(0.3,A1:A4)
3.98883127244
```

- **Method:** It adds the volume of the gas and the volume of the liquid for one kilogram of mixture.

### `MCADAMS_VISCOSITY`

- **In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

- **Call:** `=FLUIDTWOPHASE.MCADAMS_VISCOSITY(x,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The mixture viscosity, in the viscosity unit of `phases` (for example Pa s). It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.MCADAMS_VISCOSITY(0.3,A1:A4)
0.0000325732899023
```

- **Method:** It uses the average of McAdams, which weights the viscosities by the mass shares.

### `LOCKHART_MARTINELLI_XTT`

- **In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

- **Call:** `=FLUIDTWOPHASE.LOCKHART_MARTINELLI_XTT(x,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The Lockhart-Martinelli parameter `Xtt`, no unit. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The quality is 0, or the result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.LOCKHART_MARTINELLI_XTT(0.3,A1:A4)
0.117698175260
```

- **Method:** It uses the power-law form of Lockhart and Martinelli for turbulent liquid and turbulent gas.

### `MARTINELLI_PARAMETER`

- **In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

- **Call:** `=FLUIDTWOPHASE.MARTINELLI_PARAMETER(dp_liquid,dp_gas)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp_liquid` | number | Pa/m | Liquid phase gradient | finite >= 0 |
  | `dp_gas` | number | Pa/m | Gas phase gradient | finite > 0 |

- **Result:** The Martinelli parameter, no unit. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.MARTINELLI_PARAMETER(100,10)
3.16227766017
```

- **Method:** It divides the square root of the liquid gradient by the square root of the gas gradient.

### `CHISHOLM_LIQUID_MULTIPLIER`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

- **Call:** `=FLUIDTWOPHASE.CHISHOLM_LIQUID_MULTIPLIER(martinelli,c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `martinelli` | number | unitless | Martinelli parameter | finite > 0 |
  | `c` | number | unitless | Chisholm coefficient | finite >= 0 |

- **Result:** The liquid multiplier, no unit. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.CHISHOLM_LIQUID_MULTIPLIER(1.5,20)
14.7777777778
```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `CHISHOLM_GAS_MULTIPLIER`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

- **Call:** `=FLUIDTWOPHASE.CHISHOLM_GAS_MULTIPLIER(martinelli,c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `martinelli` | number | unitless | Martinelli parameter | finite >= 0 |
  | `c` | number | unitless | Chisholm coefficient | finite >= 0 |

- **Result:** The gas multiplier, no unit. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.CHISHOLM_GAS_MULTIPLIER(1.5,20)
33.2500000000
```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `LOCKHART_MARTINELLI_GRADIENT`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

- **Call:** `=FLUIDTWOPHASE.LOCKHART_MARTINELLI_GRADIENT(dp_liquid,dp_gas,c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp_liquid` | number | Pa/m | Liquid phase gradient | finite >= 0 |
  | `dp_gas` | number | Pa/m | Gas phase gradient | finite >= 0 |
  | `c` | number | unitless | Chisholm coefficient | finite >= 0 |

- **Result:** The two-phase friction pressure gradient, in the unit of the inputs. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.LOCKHART_MARTINELLI_GRADIENT(100,10,20)
742.455532034
```

- **Method:** It uses the Lockhart-Martinelli method with the constant of Chisholm.

### `CHISHOLM_B_COEFFICIENT`

- **In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

- **Call:** `=FLUIDTWOPHASE.CHISHOLM_B_COEFFICIENT(gamma,mass_flux)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | unitless | Square-root gas-only/liquid-only gradient ratio | finite > 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite > 0 |

- **Result:** The coefficient B, no unit. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.CHISHOLM_B_COEFFICIENT(2,100)
4.80000000000
```

- **Method:** It picks a formula from ranges of `gamma` and of the mass flux.

### `CHISHOLM_B_MULTIPLIER`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

- **Call:** `=FLUIDTWOPHASE.CHISHOLM_B_MULTIPLIER(x,dp_liquid_only,dp_gas_only,mass_flux)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Mass fraction | finite in [0, 1] |
  | `dp_liquid_only` | number | Pa/m | Whole-flow liquid-only gradient | finite > 0 |
  | `dp_gas_only` | number | Pa/m | Whole-flow gas-only gradient | finite > 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite > 0 |

- **Result:** The multiplier, no unit. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.CHISHOLM_B_MULTIPLIER(0.3,2000,500,100)
-0.0100555111200
```

- **Method:** It uses the B method of Chisholm with an exponent of 0.25.

### `CHISHOLM_B_GRADIENT`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

- **Call:** `=FLUIDTWOPHASE.CHISHOLM_B_GRADIENT(x,dp_liquid_only,dp_gas_only,mass_flux)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Mass fraction | finite in [0, 1] |
  | `dp_liquid_only` | number | Pa/m | Whole-flow liquid-only gradient | finite > 0 |
  | `dp_gas_only` | number | Pa/m | Whole-flow gas-only gradient | finite > 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite > 0 |

- **Result:** The two-phase friction pressure gradient, in the unit of the inputs. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.CHISHOLM_B_GRADIENT(0.3,2000,500,100)
-20.1110222401
```

- **Method:** It multiplies the liquid-only gradient by the Chisholm B multiplier.

### `DRIFT_FLUX_QUALITY`

- **In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

- **Call:** `=FLUIDTWOPHASE.DRIFT_FLUX_QUALITY(alpha,phases,mass_flux,c0,drift_velocity)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | unitless | Void fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite > 0 |
  | `c0` | number | unitless | Distribution parameter | finite >= 1 |
  | `drift_velocity` | number | m/s | Drift velocity | finite >= 0 |

- **Result:** The quality, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). No quality gives that void fraction, or the quality would be more than 1 (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.DRIFT_FLUX_QUALITY(0.8,A1:A4,100,1.2,0.2)
0.0746500777605
```

- **Method:** It solves the drift-flux relation for the quality.

### `TOTAL_SUPERFICIAL_VELOCITY`

- **In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

- **Call:** `=FLUIDTWOPHASE.TOTAL_SUPERFICIAL_VELOCITY(x,phases,mass_flux)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite >= 0 |

- **Result:** The total superficial velocity, in m/s. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.TOTAL_SUPERFICIAL_VELOCITY(0.3,A1:A4,100)
25.0700000000
```

- **Method:** It adds the two superficial velocities.

### `SUPERFICIAL_GAS_VELOCITY`

- **In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `=FLUIDTWOPHASE.SUPERFICIAL_GAS_VELOCITY(x,phases,mass_flux)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite >= 0 |

- **Result:** The superficial gas velocity, in m/s. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.SUPERFICIAL_GAS_VELOCITY(0.3,A1:A4,100)
25.0000000000
```

- **Method:** It divides the gas mass flux by the gas density.

### `SUPERFICIAL_LIQUID_VELOCITY`

- **In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `=FLUIDTWOPHASE.SUPERFICIAL_LIQUID_VELOCITY(x,phases,mass_flux)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite >= 0 |

- **Result:** The superficial liquid velocity, in m/s. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.SUPERFICIAL_LIQUID_VELOCITY(0.3,A1:A4,100)
0.0700000000000
```

- **Method:** It divides the liquid mass flux by the liquid density.

### `EQUILIBRIUM_QUALITY`

- **In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

- **Call:** `=FLUIDTWOPHASE.EQUILIBRIUM_QUALITY(enthalpy,h_liquid,h_gas)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `enthalpy` | number | J/kg | Mixture specific enthalpy | finite |
  | `h_liquid` | number | J/kg | Saturated liquid specific enthalpy | finite |
  | `h_gas` | number | J/kg | Saturated gas specific enthalpy | finite > h_liquid |

- **Result:** The quality, no unit. It is not limited to the range 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite (`#NUM!`; the hover message names the first bad input). `h_gas` is not more than `h_liquid`, or the result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.EQUILIBRIUM_QUALITY(1000000,500000,2700000)
0.227272727273
```

- **Method:** It places the enthalpy between the liquid value and the gas value.

### `SLIP_QUALITY`

- **In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

- **Call:** `=FLUIDTWOPHASE.SLIP_QUALITY(alpha,phases,slip)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | unitless | Void fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `slip` | number | unitless | Gas/liquid velocity ratio | finite > 0 |

- **Result:** The quality, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.SLIP_QUALITY(0.8,A1:A4,2)
0.00950871632330
```

- **Method:** It solves the slip formula for the quality.

### `SLIP_RATIO`

- **In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

- **Call:** `=FLUIDTWOPHASE.SLIP_RATIO(x,alpha,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Mass fraction | finite in (0, 1) |
  | `alpha` | number | unitless | Void fraction | finite in (0, 1) |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The slip ratio, no unit. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.SLIP_RATIO(0.3,0.8,A1:A4)
89.2857142857
```

- **Method:** It compares the mass flows and the areas of the two phases.

### `FRIEDEL_MULTIPLIER`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

- **Call:** `=FLUIDTWOPHASE.FRIEDEL_MULTIPLIER(x,phases,sigma,mass_flux,diameter,f_liquid_only,f_gas_only,g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `sigma` | number | N/m | Surface tension | finite > 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite > 0 |
  | `diameter` | number | m | Pipe diameter | finite > 0 |
  | `f_liquid_only` | number | unitless | Whole-flow liquid friction factor | finite > 0; same convention as gas |
  | `f_gas_only` | number | unitless | Whole-flow gas friction factor | finite > 0; same convention as liquid |
  | `g` | number | m/s^2 | Gravity acceleration | finite > 0 |

- **Result:** The multiplier, no unit. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.FRIEDEL_MULTIPLIER(0.3,A1:A4,0.07,100,0.05,0.02,0.02,9.81)
198.287690004
```

- **Method:** It uses the correlation of Friedel.

### `TWO_PHASE_FROUDE_NUMBER`

- **In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

- **Call:** `=FLUIDTWOPHASE.TWO_PHASE_FROUDE_NUMBER(mass_flux,density,diameter,g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite >= 0 |
  | `density` | number | kg/m^3 | Density | finite > 0 |
  | `diameter` | number | m | Pipe diameter | finite > 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite > 0 |

- **Result:** The Froude number, no unit. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.TWO_PHASE_FROUDE_NUMBER(100,50,0.05,9.81)
8.15494393476
```

- **Method:** It divides the square of the mass flux by gravity, diameter and the square of the density.

### `TWO_PHASE_WEBER_NUMBER`

- **In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

- **Call:** `=FLUIDTWOPHASE.TWO_PHASE_WEBER_NUMBER(mass_flux,density,diameter,sigma)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite >= 0 |
  | `density` | number | kg/m^3 | Density | finite > 0 |
  | `diameter` | number | m | Pipe diameter | finite > 0 |
  | `sigma` | number | N/m | Surface tension | finite > 0 |

- **Result:** The Weber number, no unit. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.TWO_PHASE_WEBER_NUMBER(100,50,0.05,0.07)
142.857142857
```

- **Method:** It divides the square of the mass flux times the diameter by surface tension and density.

### `FRICTION_GRADIENT`

- **In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

- **Call:** `=FLUIDTWOPHASE.FRICTION_GRADIENT(darcy_f,mass_flux,diameter,density)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `darcy_f` | number | unitless | Darcy friction factor | finite > 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite >= 0 |
  | `diameter` | number | m | Pipe diameter | finite > 0 |
  | `density` | number | kg/m^3 | Density | finite > 0 |

- **Result:** The friction pressure gradient, in Pa/m. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.FRICTION_GRADIENT(0.02,100,0.05,50)
40.0000000000
```

- **Method:** It uses the Darcy-Weisbach equation.

### `MULLER_STEINHAGEN_HECK_GRADIENT`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

- **Call:** `=FLUIDTWOPHASE.MULLER_STEINHAGEN_HECK_GRADIENT(x,dp_liquid_only,dp_gas_only)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Mass fraction | finite in [0, 1] |
  | `dp_liquid_only` | number | Pa/m | Whole-flow liquid-only gradient | finite >= 0 |
  | `dp_gas_only` | number | Pa/m | Whole-flow gas-only gradient | finite >= 0 |

- **Result:** The two-phase friction pressure gradient, in the unit of the inputs. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.MULLER_STEINHAGEN_HECK_GRADIENT(0.3,2000,500)
990.194401917
```

- **Method:** It uses the interpolation of Muller-Steinhagen and Heck.

### `GRONNERUD_MULTIPLIER`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

- **Call:** `=FLUIDTWOPHASE.GRONNERUD_MULTIPLIER(x,phases,mass_flux,diameter,g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite > 0 |
  | `diameter` | number | m | Pipe diameter | finite > 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite > 0 |

- **Result:** The multiplier, no unit. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.GRONNERUD_MULTIPLIER(0.3,A1:A4,100,0.05,9.81)
79.4790207203
```

- **Method:** It uses the correlation of Gronnerud. The function does not check the range of the source data.

### `GRONNERUD_GRADIENT`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

- **Call:** `=FLUIDTWOPHASE.GRONNERUD_GRADIENT(x,phases,dp_liquid_only,mass_flux,diameter,g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `dp_liquid_only` | number | Pa/m | Whole-flow liquid-only gradient | finite >= 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite > 0 |
  | `diameter` | number | m | Pipe diameter | finite > 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite > 0 |

- **Result:** The two-phase friction pressure gradient, in the unit of `dp_liquid_only`. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.GRONNERUD_GRADIENT(0.3,A1:A4,2000,100,0.05,9.81)
158958.041441
```

- **Method:** It multiplies the liquid-only gradient by the Gronnerud multiplier.

### `VOID_WEIGHTED_DENSITY`

- **In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

- **Call:** `=FLUIDTWOPHASE.VOID_WEIGHTED_DENSITY(alpha,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | unitless | Void fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The density, in the density unit of `phases`. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.VOID_WEIGHTED_DENSITY(0.8,A1:A4)
200.960000000
```

- **Method:** It weights the two densities by the area share of each phase.

### `MOMENTUM_DENSITY`

- **In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

- **Call:** `=FLUIDTWOPHASE.MOMENTUM_DENSITY(x,alpha,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `alpha` | number | unitless | Void fraction | finite in (0, 1) |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The density, in the density unit of `phases`. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.MOMENTUM_DENSITY(0.3,0.8,A1:A4)
10.3950103950
```

- **Method:** It uses the momentum balance of the separated-flow model.

### `ACCELERATION_PRESSURE_CHANGE`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

- **Call:** `=FLUIDTWOPHASE.ACCELERATION_PRESSURE_CHANGE(mass_flux,x_in,alpha_in,phases_in,x_out,alpha_out,phases_out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite > 0 |
  | `x_in` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `alpha_in` | number | unitless | Void fraction | finite in (0, 1) |
  | `phases_in` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `x_out` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `alpha_out` | number | unitless | Void fraction | finite in (0, 1) |
  | `phases_out` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The pressure change, in Pa. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.ACCELERATION_PRESSURE_CHANGE(100,0.1,0.5,A1:A4,0.4,0.8,A1:A4)
1501.80000000
```

- **Method:** It takes the change of the momentum flux between the outlet and the inlet.

### `HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

- **Call:** `=FLUIDTWOPHASE.HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE(mass_flux,x_in,phases_in,x_out,phases_out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite > 0 |
  | `x_in` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases_in` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `x_out` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases_out` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The pressure change, in Pa. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE(100,0.1,A1:A4,0.4,A1:A4)
2497.00000000
```

- **Method:** It takes the change of the momentum flux with the homogeneous density.

### `HYDROSTATIC_GRADIENT`

- **In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

- **Call:** `=FLUIDTWOPHASE.HYDROSTATIC_GRADIENT(alpha,phases,g,sin_angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | unitless | Void fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite > 0 |
  | `sin_angle` | number | unitless | Sine of upward inclination | finite in [-1, 1] |

- **Result:** The pressure gradient, in Pa/m. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.HYDROSTATIC_GRADIENT(0.8,A1:A4,9.81,1)
1971.41760000
```

- **Method:** It multiplies the mixture density by gravity and by the sine of the angle.

### `GAS_VELOCITY`

- **In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

- **Call:** `=FLUIDTWOPHASE.GAS_VELOCITY(x,alpha,phases,mass_flux)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `alpha` | number | unitless | Void fraction | finite in (0, 1) |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite >= 0 |

- **Result:** The gas speed, in m/s. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.GAS_VELOCITY(0.3,0.8,A1:A4,100)
31.2500000000
```

- **Method:** It divides the gas mass flux by the gas density and by the area share of the gas.

### `LIQUID_VELOCITY`

- **In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

- **Call:** `=FLUIDTWOPHASE.LIQUID_VELOCITY(x,alpha,phases,mass_flux)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `alpha` | number | unitless | Void fraction | finite in (0, 1) |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite >= 0 |

- **Result:** The liquid speed, in m/s. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.LIQUID_VELOCITY(0.3,0.8,A1:A4,100)
0.350000000000
```

- **Method:** It divides the liquid mass flux by the liquid density and by the area share of the liquid.

### `DRIFT_FLUX_VOID_FRACTION`

- **In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

- **Call:** `=FLUIDTWOPHASE.DRIFT_FLUX_VOID_FRACTION(x,phases,mass_flux,c0,drift_velocity)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite > 0 |
  | `c0` | number | unitless | Distribution parameter | finite >= 1 |
  | `drift_velocity` | number | m/s | Drift velocity | finite >= 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.DRIFT_FLUX_VOID_FRACTION(0.3,A1:A4,100,1.2,0.2)
0.825518425571
```

- **Method:** It uses the drift-flux relation of Zuber and Findlay.

### `ROUHANI_AXELSSON_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

- **Call:** `=FLUIDTWOPHASE.ROUHANI_AXELSSON_VOID_FRACTION(x,phases,sigma,mass_flux,g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `sigma` | number | N/m | Surface tension | finite > 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite > 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite > 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.ROUHANI_AXELSSON_VOID_FRACTION(0.3,A1:A4,0.07,100,9.81)
0.915430605350
```

- **Method:** It uses the drift-flux relation with the spread and the drift speed of Rouhani and Axelsson, in the form of Steiner.

### `GREGORY_SCOTT_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

- **Call:** `=FLUIDTWOPHASE.GREGORY_SCOTT_VOID_FRACTION(x,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.GREGORY_SCOTT_VOID_FRACTION(0.3,A1:A4)
0.837989763117
```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.19 and no drift.

### `NICKLIN_WILKES_DAVIDSON_VOID_FRACTION`

- **In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

- **Call:** `=FLUIDTWOPHASE.NICKLIN_WILKES_DAVIDSON_VOID_FRACTION(x,phases,mass_flux,diameter,g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite > 0 |
  | `diameter` | number | m | Pipe diameter | finite > 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite > 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.NICKLIN_WILKES_DAVIDSON_VOID_FRACTION(0.3,A1:A4,100,0.05,9.81)
0.824290183982
```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.2 and a drift speed that comes from the pipe diameter.

### `DIX_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

- **Call:** `=FLUIDTWOPHASE.DIX_VOID_FRACTION(x,phases,sigma,mass_flux,g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `sigma` | number | N/m | Surface tension | finite > 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite > 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite > 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.DIX_VOID_FRACTION(0.3,A1:A4,0.07,100,9.81)
0.935850357198
```

- **Method:** It uses the drift-flux relation of Dix.

### `ROUHANI_AXELSSON_2_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

- **Call:** `=FLUIDTWOPHASE.ROUHANI_AXELSSON_2_VOID_FRACTION(x,phases,sigma,mass_flux,diameter,g)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |
  | `sigma` | number | N/m | Surface tension | finite > 0 |
  | `mass_flux` | number |  | Mass flux (kg/(m^2 s)) | finite > 0 |
  | `diameter` | number | m | Pipe diameter | finite > 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite > 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.ROUHANI_AXELSSON_2_VOID_FRACTION(0.3,A1:A4,0.07,100,0.05,9.81)
0.724803687576
```

- **Method:** It uses the drift-flux relation of Rouhani and Axelsson, form II.

### `ZIVI_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

- **Call:** `=FLUIDTWOPHASE.ZIVI_VOID_FRACTION(x,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.ZIVI_VOID_FRACTION(0.3,A1:A4)
0.974327437760
```

- **Method:** It uses the slip ratio of Zivi, the cube root of the density ratio.

### `CHISHOLM_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

- **Call:** `=FLUIDTWOPHASE.CHISHOLM_VOID_FRACTION(x,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.CHISHOLM_VOID_FRACTION(0.3,A1:A4)
0.957548224987
```

- **Method:** It uses the slip ratio of Chisholm, which depends on the quality and the density ratio.

### `SMITH_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

- **Call:** `=FLUIDTWOPHASE.SMITH_VOID_FRACTION(x,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.SMITH_VOID_FRACTION(0.3,A1:A4)
0.965233609336
```

- **Method:** It uses the slip ratio of Smith, with the constant `SMITH_K` (0.4).

### `ARMAND_VOID_FRACTION`

- **In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

- **Call:** `=FLUIDTWOPHASE.ARMAND_VOID_FRACTION(x,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.ARMAND_VOID_FRACTION(0.3,A1:A4)
0.830674112485
```

- **Method:** It multiplies the homogeneous void fraction by 0.833.

### `LOCKHART_MARTINELLI_VOID_FRACTION`

- **In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

- **Call:** `=FLUIDTWOPHASE.LOCKHART_MARTINELLI_VOID_FRACTION(x,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type, for example at quality 0 (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.LOCKHART_MARTINELLI_VOID_FRACTION(0.3,A1:A4)
0.942247657308
```

- **Method:** It uses a power-law fit of the Lockhart-Martinelli parameter.

### `FAUSKE_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

- **Call:** `=FLUIDTWOPHASE.FAUSKE_VOID_FRACTION(x,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.FAUSKE_VOID_FRACTION(0.3,A1:A4)
0.925215704919
```

- **Method:** It uses the slip ratio of Fauske, the square root of the density ratio.

### `HUQ_LOTH_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

- **Call:** `=FLUIDTWOPHASE.HUQ_LOTH_VOID_FRACTION(x,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.HUQ_LOTH_VOID_FRACTION(0.3,A1:A4)
0.963515248685
```

- **Method:** It uses the formula of Huq and Loth.

### `BAROCZY_VOID_FRACTION`

- **In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

- **Call:** `=FLUIDTWOPHASE.BAROCZY_VOID_FRACTION(x,phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | unitless | Gas mass fraction | finite in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | The two densities and the two viscosities | `rho_gas < rho_liquid`, `mu_gas <= mu_liquid`, all more than 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is one number in the cell.
- **Errors:** An input is not finite or is outside the range above (`#NUM!`; the hover message names the first bad input). The result is too big for the number type, for example at quality 0 (`#NUM!`). If an input is wrong, the cell shows `#NUM!`. If a range does not hold four cells, the cell shows `#VALUE!`. Correct the input that the hover message names.
- **Example:**

```text
=FLUIDTWOPHASE.BAROCZY_VOID_FRACTION(0.3,A1:A4)
0.958745259410
```

- **Method:** It uses the power-law formula of Baroczy.

## Errors

| Wrapper error kind | Excel cell |
|---|---|
| `INVALID_INPUT` (1), including non-finite inputs or violated domains | `#NUM!` |
| `NO_VALUE` (2), including overflow or an undefined finite result | `#NUM!` |
| Other `FluidTwophaseError` kinds, including `BAD_CALL` (100) | `#VALUE!` |

The custom error hover message is `<input>: <reason>`; when there is no input name,
it uses `<code>: <reason>`. For example, quality 2 gives `x: outside its interval`.
The Quick start prints that message next to the error cell. Excel displays the error code in the cell
and the message on hover. The registration layer also provides the Office `#N/A` constructor mapping,
but the current engine does not select it. Unrelated JavaScript exceptions are rethrown;
module loading failures and WebAssembly traps do not become a returned Rust error.

To fix an error, read the hover message. It names the input that is wrong. Then check this page for the limits of that input.

## Number types

Excel gives only double precision (`f64`, 64 bits, about 15 to 16 decimal digits). The library also has single precision (`f32`) in other languages. Excel does not use it, so no section above has a single-precision form.

## Accuracy

The library results were compared with a 70-digit calculation (mpmath) and with independent numpy and `fluids` calculations, 3,578 replays for each number type. The Excel functions give the same result bits as the library. The largest error is 7.183 in units of epsilon (the size of one rounding step) times a row scale. It is not a percentage. No comparison with measured void fractions or pressure drops is made. Read the [validation report](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/validation-report.json).

## Release notes

Only what an Excel user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/CHANGELOG.md).

- **Unreleased:** plain-language page with a section for every function.
- **0.1.1 (2026-12-12):** Excel bindings in this repository: an Office add-in and an XLL, with 47 functions in double precision. Build them from a checkout. More functions than in 0.1.0 (for example Gronnerud, the Chisholm B method and the acceleration pressure change).
- **0.1.0 (2026-12-08):** first release of the Rust library. Excel was not part of it.

## Help

Report a problem on [the issues page](https://github.com/ricemath/ricemath-fluid-twophase/issues). The XLL steps and technical text are in [docs/excel-xll.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel-xll.md).


## Technical notes

### Status

The Office.js add-in is private. Nothing is published to AppSource or npm.
This document completes the Office.js chain; the native XLL chain follows.
The package has no runtime dependency; it loads the local WebAssembly wrapper.

### How it works

The manifest `excel/manifest.xml` points to the shared runtime page
`excel/src/functions.html`, the registration script and the generated
`excel/generated/functions.json`. The page loads Office.js and `register.js`.
After Office is ready, the script fetches the adjacent wasm module, calls `load` and
`setEngine`, installs the Office error factory and associates all 47 ids.

`excel/src/functions.ts` provides the typed functions and their JSDoc metadata.
`node excel/tools/addin.mjs functions-json` generates the JSON; the gate uses
`functions-json --check` to detect stale metadata without rewriting it.
Each function calls the wrapper's `f64` member through `engine.ts`.
The Rust computation runs through `wasm/` and `capi/`; the core uses `libm`.
Excel adapters pass the same double precision result bits as the wrapper.
See [the WebAssembly document](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/wasm.md) for ABI and fixture validation details.

### Sideload check

The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` is a separate owner check. The gate does not run it. No publishing step is part of this build.

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. Its final line must be `GATE GREEN`.
The Excel steps check generated metadata, run `tsc --strict --noEmit`, run ESLint with
`typescript-eslint` strict rules and `prettier --check excel`, check lint exception syntax,
check the manifest, run every `excel/tests/*.test.ts` with Node, then build the add-in.
Optional missing tools produce `SKIPPED` messages; install them to exercise those checks.

Owner setup for the host tools (outside this private package):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host tool prefix. There is no `npm install` in the gate.
Lint exceptions use `// eslint-disable-next-line <rule> -- <reason>` with a named rule and reason.
Tests are awaited `node:test` cases with typed callbacks; no Excel host is needed.
They check dispatch, errors, all-function fixture replay against native bits, metadata and manifest
validation. `excel/tests/docs.test.ts` checks this document's function coverage, required sections,
example output and exact embedded source, and verifies that an output difference names its line.

After the gate has built the module and native replay stream, run the Excel tests directly:

```sh
RICEMATH_FLUID_TWOPHASE_WASM="$PWD/target/wasm/ricemath_fluid_twophase_wasm.wasm" \
RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
node --experimental-strip-types --test excel/tests/*.test.ts
```

The page example blocks are tested too: `excel/tests/docs.test.ts` reads the formula and the result of every function section, replays the formula through the add-in code and compares the printed result.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
