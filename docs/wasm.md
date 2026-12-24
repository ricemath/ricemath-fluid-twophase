# WebAssembly module

The crate `wasm/` builds a module with a plain C ABI and no import.

Part status: done (parts 1 and 2: module; part 3: JavaScript wrapper; part 4: gate replay;
part 5: documentation and example).

## Install from npm

```sh
npm install @ricemath/fluid-twophase
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/fluid-twophase.
The package has the wrapper and the .wasm file. It has no dependencies.

## Build from source

Run from the repository root. Installing the Rust target is an owner step:

```sh
rustup target add wasm32-unknown-unknown
```

Build the module with the dependencies already available locally:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release \
  -p ricemath-fluid-twophase-wasm --target wasm32-unknown-unknown
```

The output is `target/wasm32-unknown-unknown/release/ricemath_fluid_twophase_wasm.wasm`.
The gate also copies it to `target/wasm/ricemath_fluid_twophase_wasm.wasm`.

## Use from Node

Use Node 22 or later. From the repository root, run the example with the build output path:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_fluid_twophase_wasm.wasm
```

Import `load` from `wasm/js/fluid-twophase.js` and pass the bytes read by `readFile`.
Await the loaded object, then call its `f64` or `f32` members as shown below.
The wrapper does not read files or fetch URLs itself.

## Rules

- Use one instance per thread. Its argument, result and error buffers belong to that instance;
  complete each call before reusing them. Each `load` creates a new instance.
- The WebAssembly import list is empty: no WASI, host functions or network access is required.
  The JavaScript wrapper uses the built-in WebAssembly API.
- JavaScript transports numbers as f64. The `f32` calls round every input to f32 before validation
  and computation, then widen the f32 result to a JavaScript number. Rounding can change whether
  an input is valid, for example when a positive input rounds to zero.
- The module accepts at most 16,777,216 flattened argument values per call. Each `phases` argument
  counts as four values. Larger requests are refused with `BAD_CALL` (100); each function also
  requires the exact argument count in the ABI table.
- Input and computation errors throw `FluidTwophaseError` with `status`, `code`, `input` and `reason`.
  A panic traps as `WebAssembly.RuntimeError`; it is not converted into a returned status.
- The package `@ricemath/fluid-twophase` is published on npm. The wrapper has no package dependencies.

## Module ABI

The host writes the argument list (f64), calls `rm_fluidtwophase_wasm_call` (or `_call_f32`) with a
function number, then reads the result list or the error record. A `phases` argument is four values:
`rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`. Status 0 is success, 100 is a refused call (wrong
count or unknown number), other values are C library codes.

| No. | Function | Arguments |
|----:|----------|-----------|
| 0 | homogeneous_void_fraction | x, phases |
| 1 | homogeneous_density | x, phases |
| 2 | mcadams_viscosity | x, phases |
| 3 | lockhart_martinelli_xtt | x, phases |
| 4 | slip_void_fraction | x, phases, slip |
| 5 | zivi_void_fraction | x, phases |
| 6 | chisholm_void_fraction | x, phases |
| 7 | smith_void_fraction | x, phases |
| 8 | armand_void_fraction | x, phases |
| 9 | lockhart_martinelli_void_fraction | x, phases |
| 10 | martinelli_parameter | dp_liquid, dp_gas |
| 11 | chisholm_liquid_multiplier | martinelli, c |
| 12 | chisholm_gas_multiplier | martinelli, c |
| 13 | lockhart_martinelli_gradient | dp_liquid, dp_gas, c |
| 14 | equilibrium_quality | enthalpy, h_liquid, h_gas |
| 15 | two_phase_froude_number | mass_flux, density, diameter, g |
| 16 | two_phase_weber_number | mass_flux, density, diameter, sigma |
| 17 | friction_gradient | darcy_f, mass_flux, diameter, density |
| 18 | muller_steinhagen_heck_gradient | x, dp_liquid_only, dp_gas_only |
| 19 | superficial_gas_velocity | x, phases, mass_flux |
| 20 | superficial_liquid_velocity | x, phases, mass_flux |
| 21 | slip_quality | alpha, phases, slip |
| 22 | slip_ratio | x, alpha, phases |
| 23 | friedel_multiplier | x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g |
| 24 | void_weighted_density | alpha, phases |
| 25 | momentum_density | x, alpha, phases |
| 26 | hydrostatic_gradient | alpha, phases, g, sin_angle |
| 27 | gas_velocity | x, alpha, phases, mass_flux |
| 28 | liquid_velocity | x, alpha, phases, mass_flux |
| 29 | drift_flux_void_fraction | x, phases, mass_flux, c0, drift_velocity |
| 30 | rouhani_axelsson_void_fraction | x, phases, sigma, mass_flux, g |
| 31 | chisholm_b_coefficient | gamma, mass_flux |
| 32 | chisholm_b_multiplier | x, dp_liquid_only, dp_gas_only, mass_flux |
| 33 | chisholm_b_gradient | x, dp_liquid_only, dp_gas_only, mass_flux |
| 34 | drift_flux_quality | alpha, phases, mass_flux, c0, drift_velocity |
| 35 | total_superficial_velocity | x, phases, mass_flux |
| 36 | fauske_void_fraction | x, phases |
| 37 | huq_loth_void_fraction | x, phases |
| 38 | baroczy_void_fraction | x, phases |
| 39 | gronnerud_multiplier | x, phases, mass_flux, diameter, g |
| 40 | gronnerud_gradient | x, phases, dp_liquid_only, mass_flux, diameter, g |
| 41 | gregory_scott_void_fraction | x, phases |
| 42 | nicklin_wilkes_davidson_void_fraction | x, phases, mass_flux, diameter, g |
| 43 | dix_void_fraction | x, phases, sigma, mass_flux, g |
| 44 | rouhani_axelsson_2_void_fraction | x, phases, sigma, mass_flux, diameter, g |
| 45 | acceleration_pressure_change | mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out |
| 46 | homogeneous_acceleration_pressure_change | mass_flux, x_in, phases_in, x_out, phases_out |

## JavaScript wrapper

`wasm/js/fluid-twophase.js` is an ES module for Node 22 and browsers (no import, no network).
`wasm/js/fluid-twophase.d.ts` holds the hand-written declarations; `wasm/js/package.json` names the
package `@ricemath/fluid-twophase`.

Exports:

- `STATUS`: frozen object of the C kinds (`OK` 0 to `UNKNOWN_ERROR` 5) and `BAD_CALL: 100`.
- `FluidTwophaseError`: extends `Error`; members `status`, `code` (status name), `input` (the field of
  the detail record) and `reason`.
- `load(source)`: `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. It returns
  `version`, `exports`, `functionNames`, `f64` and `f32`.

Each of `f64` and `f32` has `call(name, args)` and one camelCase member per function. A function
number is found by its name in `functionNames`. An unknown name throws status 100 and calls nothing.
A `phases` argument is a list of four values or an object with `rho_liquid`, `rho_gas`, `mu_liquid`,
`mu_gas`. Each function returns one number.

Member table: the member name is the function name of the table above in camelCase (for example
`homogeneous_void_fraction` is `homogeneousVoidFraction`); the arguments are in the same order, with
camelCase names in the declarations.

```js
import { readFile } from 'node:fs/promises';
import { load, FluidTwophaseError } from './fluid-twophase.js';

const m = await load(await readFile('ricemath_fluid_twophase_wasm.wasm'));
const phases = [1000, 1.2, 1e-3, 1e-5];
console.log(m.f64.homogeneousVoidFraction(0.3, phases));
try {
  m.f64.homogeneousVoidFraction(2, phases);
} catch (e) {
  if (e instanceof FluidTwophaseError) console.log(e.status, e.code, e.input);
}
```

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

## Tests and proof of equal bits

Run `nice -n 10 tools/gate.sh`. With Node and the Rust target `wasm32-unknown-unknown`
installed, the WebAssembly step builds the release module and copies it to `target/wasm/`.
Otherwise it prints `SKIPPED:` with the missing prerequisite and continues.

`wasm/tests/check-types.mjs` compares the wrapper's value exports with its runtime exports
and declarations in both directions. It compares every `Functions` member with both precision
objects and checks that the package is private and has no dependencies. It prints `types check:`.

The native example `wasm/examples/fixture_results.rs` includes all fourteen fixture files:
`tests/fixtures/values{,_f32}.tsv` and the six pairs in `tests/data/`. Each row must succeed
or return the error named by the fixture. A refused call fails the example.
The gate writes its output to `target/wasm/fixture_results.tsv`.

Each tab-separated `R` line contains the precision, function number, file and line identifier,
space-separated argument bits, result bits (or `-`), numeric status and detail field (or `-`).
All numbers use sixteen hexadecimal digits of the f64 transport representation, including
results computed as f32 and widened to f64. The final line is `END <count>`.
This stream can also serve Python and Perl binding replays.

`wasm/tests/replay.mjs` requires an empty module import list and runs every row through
the wrapper's `call`. It compares status, result bits (including NaN bits) and detail field,
checks the final count and coverage of every function in both precisions, and checks three
named members against `call`. It reports at most twenty differences and exits with failure
on any mismatch. Success prints `wasm replay: <n> fixture rows with equal bits`.
Both Node scripts accept a module path as their first argument; replay accepts the native
stream path as its second argument. Their defaults are the paths written by the gate.

## Example

[The Node example](../wasm/js/example.mjs) uses illustrative SI phase properties.
It calls five members from different modules, including one f32 call, and reports an invalid quality.
Every printed number comes from the module. The gate runs this program and compares its output
with the block below.

<!-- expected output of wasm/js/example.mjs -->
```text
homogeneousVoidFraction: 0.997207818109294
ziviVoidFraction: 0.9743274450302124
lockhartMartinelliGradient: 742.4555320336759
hydrostaticGradient: 1971.4175999999995
superficialGasVelocity: 25
error: status=257 code=invalid_input input=x reason=outside its interval
```
