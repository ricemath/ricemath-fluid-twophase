# Excel add-in

## Status

The Office.js add-in is private. Nothing is published to AppSource or npm.
This document completes the Office.js chain; the native XLL chain follows.
The package has no runtime dependency; it loads the local WebAssembly wrapper.

## Functions

Use the namespace `FLUIDTWOPHASE`, for example
`=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(0.3,A1:A4)`.
Only double precision (Rust `f64`) is exposed in Excel. Every function returns one number.
The table gives arguments in formula order, with SI units and checked input ranges.
Use one consistent unit system per call. Every numeric input must be finite.
Published correlation validity ranges are not checked; values outside them are extrapolated.

A `phases` range contains four numeric cells in this order: `rho_liquid`, `rho_gas`
(kg/m^3), `mu_liquid`, `mu_gas` (Pa s). All must be positive, with
`rho_gas < rho_liquid` and `mu_gas <= mu_liquid`. The same rules apply to
`phases_in` and `phases_out`. Supply your own fluid properties.

| Excel name | Arguments, units and ranges | Rust function |
|---|---|---|
| `FLUIDTWOPHASE.SLIP_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`slip`: Gas velocity over liquid velocity (unitless), finite and greater than zero. | `slip_void_fraction` |
| `FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. | `homogeneous_void_fraction` |
| `FLUIDTWOPHASE.HOMOGENEOUS_DENSITY` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. | `homogeneous_density` |
| `FLUIDTWOPHASE.MCADAMS_VISCOSITY` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. | `mcadams_viscosity` |
| `FLUIDTWOPHASE.LOCKHART_MARTINELLI_XTT` | `x`: Mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. | `lockhart_martinelli_xtt` |
| `FLUIDTWOPHASE.MARTINELLI_PARAMETER` | `dp_liquid`: Liquid phase gradient (Pa/m), finite >= 0.<br>`dp_gas`: Gas phase gradient (Pa/m), finite > 0. | `martinelli_parameter` |
| `FLUIDTWOPHASE.CHISHOLM_LIQUID_MULTIPLIER` | `martinelli`: Martinelli parameter (unitless), finite > 0.<br>`c`: Chisholm coefficient (unitless), finite >= 0. | `chisholm_liquid_multiplier` |
| `FLUIDTWOPHASE.CHISHOLM_GAS_MULTIPLIER` | `martinelli`: Martinelli parameter (unitless), finite >= 0.<br>`c`: Chisholm coefficient (unitless), finite >= 0. | `chisholm_gas_multiplier` |
| `FLUIDTWOPHASE.LOCKHART_MARTINELLI_GRADIENT` | `dp_liquid`: Liquid phase gradient (Pa/m), finite >= 0.<br>`dp_gas`: Gas phase gradient (Pa/m), finite >= 0.<br>`c`: Chisholm coefficient (unitless), finite >= 0. | `lockhart_martinelli_gradient` |
| `FLUIDTWOPHASE.CHISHOLM_B_COEFFICIENT` | `gamma`: Square-root gas-only/liquid-only gradient ratio (unitless), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0. | `chisholm_b_coefficient` |
| `FLUIDTWOPHASE.CHISHOLM_B_MULTIPLIER` | `x`: Mass fraction (unitless), finite in [0, 1].<br>`dp_liquid_only`: Whole-flow liquid-only gradient (Pa/m), finite > 0.<br>`dp_gas_only`: Whole-flow gas-only gradient (Pa/m), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0. | `chisholm_b_multiplier` |
| `FLUIDTWOPHASE.CHISHOLM_B_GRADIENT` | `x`: Mass fraction (unitless), finite in [0, 1].<br>`dp_liquid_only`: Whole-flow liquid-only gradient (Pa/m), finite > 0.<br>`dp_gas_only`: Whole-flow gas-only gradient (Pa/m), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0. | `chisholm_b_gradient` |
| `FLUIDTWOPHASE.DRIFT_FLUX_QUALITY` | `alpha`: Void fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`c0`: Distribution parameter (unitless), finite >= 1.<br>`drift_velocity`: Drift velocity (m/s), finite >= 0. | `drift_flux_quality` |
| `FLUIDTWOPHASE.TOTAL_SUPERFICIAL_VELOCITY` | `x`: Mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0. | `total_superficial_velocity` |
| `FLUIDTWOPHASE.SUPERFICIAL_GAS_VELOCITY` | `x`: Mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0. | `superficial_gas_velocity` |
| `FLUIDTWOPHASE.SUPERFICIAL_LIQUID_VELOCITY` | `x`: Mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0. | `superficial_liquid_velocity` |
| `FLUIDTWOPHASE.EQUILIBRIUM_QUALITY` | `enthalpy`: Mixture specific enthalpy (J/kg), finite.<br>`h_liquid`: Saturated liquid specific enthalpy (J/kg), finite.<br>`h_gas`: Saturated gas specific enthalpy (J/kg), finite > h_liquid. | `equilibrium_quality` |
| `FLUIDTWOPHASE.SLIP_QUALITY` | `alpha`: Void fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`slip`: Gas/liquid velocity ratio (unitless), finite > 0. | `slip_quality` |
| `FLUIDTWOPHASE.SLIP_RATIO` | `x`: Mass fraction (unitless), finite in (0, 1).<br>`alpha`: Void fraction (unitless), finite in (0, 1).<br>`phases`: Four-cell phase range; units and constraints as above. | `slip_ratio` |
| `FLUIDTWOPHASE.FRIEDEL_MULTIPLIER` | `x`: Mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`sigma`: Surface tension (N/m), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`f_liquid_only`: Whole-flow liquid friction factor (unitless), finite > 0; same convention as gas.<br>`f_gas_only`: Whole-flow gas friction factor (unitless), finite > 0; same convention as liquid.<br>`g`: Gravity acceleration (m/s^2), finite > 0. | `friedel_multiplier` |
| `FLUIDTWOPHASE.TWO_PHASE_FROUDE_NUMBER` | `mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0.<br>`density`: Density (kg/m^3), finite > 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`g`: Gravity acceleration (m/s^2), finite > 0. | `two_phase_froude_number` |
| `FLUIDTWOPHASE.TWO_PHASE_WEBER_NUMBER` | `mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0.<br>`density`: Density (kg/m^3), finite > 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`sigma`: Surface tension (N/m), finite > 0. | `two_phase_weber_number` |
| `FLUIDTWOPHASE.FRICTION_GRADIENT` | `darcy_f`: Darcy friction factor (unitless), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`density`: Density (kg/m^3), finite > 0. | `friction_gradient` |
| `FLUIDTWOPHASE.MULLER_STEINHAGEN_HECK_GRADIENT` | `x`: Mass fraction (unitless), finite in [0, 1].<br>`dp_liquid_only`: Whole-flow liquid-only gradient (Pa/m), finite >= 0.<br>`dp_gas_only`: Whole-flow gas-only gradient (Pa/m), finite >= 0. | `muller_steinhagen_heck_gradient` |
| `FLUIDTWOPHASE.GRONNERUD_MULTIPLIER` | `x`: Mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`g`: Gravity acceleration (m/s^2), finite > 0. | `gronnerud_multiplier` |
| `FLUIDTWOPHASE.GRONNERUD_GRADIENT` | `x`: Mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`dp_liquid_only`: Whole-flow liquid-only gradient (Pa/m), finite >= 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`g`: Gravity acceleration (m/s^2), finite > 0. | `gronnerud_gradient` |
| `FLUIDTWOPHASE.VOID_WEIGHTED_DENSITY` | `alpha`: Void fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. | `void_weighted_density` |
| `FLUIDTWOPHASE.MOMENTUM_DENSITY` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`alpha`: Void fraction (unitless), finite in (0, 1).<br>`phases`: Four-cell phase range; units and constraints as above. | `momentum_density` |
| `FLUIDTWOPHASE.ACCELERATION_PRESSURE_CHANGE` | `mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`x_in`: Gas mass fraction (unitless), finite in [0, 1].<br>`alpha_in`: Void fraction (unitless), finite in (0, 1).<br>`phases_in`: Four-cell phase range; units and constraints as above.<br>`x_out`: Gas mass fraction (unitless), finite in [0, 1].<br>`alpha_out`: Void fraction (unitless), finite in (0, 1).<br>`phases_out`: Four-cell phase range; units and constraints as above. | `acceleration_pressure_change` |
| `FLUIDTWOPHASE.HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE` | `mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`x_in`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases_in`: Four-cell phase range; units and constraints as above.<br>`x_out`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases_out`: Four-cell phase range; units and constraints as above. | `homogeneous_acceleration_pressure_change` |
| `FLUIDTWOPHASE.HYDROSTATIC_GRADIENT` | `alpha`: Void fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`g`: Gravity acceleration (m/s^2), finite > 0.<br>`sin_angle`: Sine of upward inclination (unitless), finite in [-1, 1]. | `hydrostatic_gradient` |
| `FLUIDTWOPHASE.GAS_VELOCITY` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`alpha`: Void fraction (unitless), finite in (0, 1).<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0. | `gas_velocity` |
| `FLUIDTWOPHASE.LIQUID_VELOCITY` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`alpha`: Void fraction (unitless), finite in (0, 1).<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite >= 0. | `liquid_velocity` |
| `FLUIDTWOPHASE.DRIFT_FLUX_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`c0`: Distribution parameter (unitless), finite >= 1.<br>`drift_velocity`: Drift velocity (m/s), finite >= 0. | `drift_flux_void_fraction` |
| `FLUIDTWOPHASE.ROUHANI_AXELSSON_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`sigma`: Surface tension (N/m), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`g`: Gravity acceleration (m/s^2), finite > 0. | `rouhani_axelsson_void_fraction` |
| `FLUIDTWOPHASE.GREGORY_SCOTT_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. | `gregory_scott_void_fraction` |
| `FLUIDTWOPHASE.NICKLIN_WILKES_DAVIDSON_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`g`: Gravity acceleration (m/s^2), finite > 0. | `nicklin_wilkes_davidson_void_fraction` |
| `FLUIDTWOPHASE.DIX_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`sigma`: Surface tension (N/m), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`g`: Gravity acceleration (m/s^2), finite > 0. | `dix_void_fraction` |
| `FLUIDTWOPHASE.ROUHANI_AXELSSON_2_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above.<br>`sigma`: Surface tension (N/m), finite > 0.<br>`mass_flux`: Mass flux (kg/(m^2 s)), finite > 0.<br>`diameter`: Pipe diameter (m), finite > 0.<br>`g`: Gravity acceleration (m/s^2), finite > 0. | `rouhani_axelsson_2_void_fraction` |
| `FLUIDTWOPHASE.ZIVI_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. | `zivi_void_fraction` |
| `FLUIDTWOPHASE.CHISHOLM_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. | `chisholm_void_fraction` |
| `FLUIDTWOPHASE.SMITH_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. | `smith_void_fraction` |
| `FLUIDTWOPHASE.ARMAND_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. | `armand_void_fraction` |
| `FLUIDTWOPHASE.LOCKHART_MARTINELLI_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. | `lockhart_martinelli_void_fraction` |
| `FLUIDTWOPHASE.FAUSKE_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. | `fauske_void_fraction` |
| `FLUIDTWOPHASE.HUQ_LOTH_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. | `huq_loth_void_fraction` |
| `FLUIDTWOPHASE.BAROCZY_VOID_FRACTION` | `x`: Gas mass fraction (unitless), finite in [0, 1].<br>`phases`: Four-cell phase range; units and constraints as above. | `baroczy_void_fraction` |

`LOCKHART_MARTINELLI_XTT` has no finite value at x = 0. Quantities requiring a
strictly interior void fraction reject its endpoints, as shown in the table.
`EQUILIBRIUM_QUALITY` can return values outside [0, 1]; it does not clamp the result.

## Errors

| Wrapper error kind | Excel cell |
|---|---|
| `INVALID_INPUT` (1), including non-finite inputs or violated domains | `#NUM!` |
| `NO_VALUE` (2), including overflow or an undefined finite result | `#NUM!` |
| Other `FluidTwophaseError` kinds, including `BAD_CALL` (100) | `#VALUE!` |

The custom error hover message is `<input>: <reason>`; when there is no input name,
it uses `<code>: <reason>`. For example, quality 2 gives `x: outside its interval`.
The example prints that message next to the error cell. Excel displays the error code in the cell
and the message on hover. The registration layer also provides the Office `#N/A` constructor mapping,
but the current engine does not select it. Unrelated JavaScript exceptions are rethrown;
module loading failures and WebAssembly traps do not become a returned Rust error.

## How it works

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
See [the WebAssembly document](wasm.md) for ABI and fixture validation details.

## Build and sideload

These are **owner steps**, requiring an Excel host with custom functions and shared runtime support.
The gate checks the local build and tests without opening Excel or sideloading an add-in.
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

The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` is a separate
owner check with that CLI installed; it is not run by the gate. The gate's manifest check is local.
No publishing step is part of this build.

## Lint and tests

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

## Example

[The Node example](../excel/examples/example.ts) loads the module named by its first argument:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_fluid_twophase_wasm.wasm
```

Set A1:A4 to 1000, 1.2, 0.001, 0.00001 in that order (illustrative SI properties).
The five successful formulas span different modules and print 12 significant digits.
The last two formulas demonstrate an invalid quality and a phase range with only two cells.
The Node example models the short range deliberately to exercise the wrapper's argument-count error.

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
