# ricemath-fluid-twophase, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#vb)

This library does calculations for a gas and a liquid that flow together in a pipe. Steam and water in a boiler tube are one example. Air and water in a pipe are another. Engineers must know how much of the pipe the gas fills, how fast each part moves, and how much pressure the flow loses. These numbers decide the size of pumps and pipes. You give the library the density and viscosity of each part and a few facts about the flow. It gives you a number, or an error that names the input that is wrong. For example: 1 percent of the mass of a flow of water and air is air. You ask how much of the pipe cross-section the air fills. The library answers 0.91. So the air fills 91 percent of the pipe, although it is only 1 percent of the mass.

In Excel, you use the library as worksheet functions. You type a formula such as `=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(0.3,A1:A4)` in a cell. The cell shows one number. This page has 120 functions. Each of the first 60 has its own section below. The other 60 end with `_U` and are in the section [Uncertainty](#uncertainty).

There are two ways to get the functions. The **Office add-in** works in Excel on the web, on Mac and on Windows. The **XLL** works in 64-bit Excel for Windows only. Both give the same names and the same results. Load only one of them.

## Install

The Excel add-ins are in this repository. They are in no package registry (no AppSource, no npm). You build them from a checkout of the repository.

**Which one to choose**

- Choose the **Office add-in** when you use Excel on the web or on a Mac, or when you want one route for all hosts. It needs an Excel host that supports custom functions with a shared runtime.
- Choose the **XLL** when you use 64-bit Excel for Windows. It needs no web server. It is not signed, so Windows can warn you about it. The install steps are in [the XLL page](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel-xll.md).
- Do not load both. The two add-ins register the same names and they conflict.

**Supported versions and platforms**

- Office add-in: any Excel host with custom functions and shared runtime support. Node 22 or later builds and tests it. The package has no runtime dependency.
- XLL: 64-bit Excel for Windows. 32-bit Excel is not supported.
- Only double precision is available in Excel.

**Install the Office add-in**

Run the commands from the repository root. Rust, the Rust target `wasm32-unknown-unknown` (`rustup target add wasm32-unknown-unknown`), Node 22 or later and `tsc` on your PATH must be present.

1. Build the WebAssembly module:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release \
     -p ricemath-fluid-twophase-wasm --target wasm32-unknown-unknown
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_fluid_twophase_wasm.wasm target/wasm/
   ```

2. Build the add-in:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The builder checks the metadata and the manifest. It compiles TypeScript. It copies the wrapper, the HTML page, the metadata, the manifest and the wasm module into the output folder. If the wasm module is missing, the builder prints `SKIPPED`. Build the module first, then sideload.
3. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a locally trusted certificate. The manifest URLs are placeholders that start with `https://localhost:3000/excel/`. Keep that folder layout. Make the server send `.wasm` files as `application/wasm`.
4. In Excel, choose **Insert > Add-ins > Upload My Add-in**. Select `target/excel/dist/excel/manifest.xml`. Some Excel versions show this option in a different place.

**Install the XLL**

Follow [the XLL page](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel-xll.md). In short: build `ricemath_fluidtwophase.xll`, unblock the file in Windows if it came from a download, then add it with **File > Options > Add-ins > Excel Add-ins > Go > Browse**.

**Import line**

Excel has no import line. After the add-in loads, every function is available with the prefix `FLUIDTWOPHASE.`, for example `=FLUIDTWOPHASE.ZIVI_VOID_FRACTION(0.3,A1:A4)`.

## Quick start

Type the four phase properties in the cells A1 to A4: liquid density (kg/m³), gas density (kg/m³), liquid viscosity (Pa s) and gas viscosity (Pa s). In the same way, type a second set in B1 to B4. The functions with an inlet and an outlet use B1:B4 for the outlet. The values below are illustrative SI properties.

<!-- cell values of the examples -->
```text
A1:A4 = 1000, 1.2, 0.001, 0.00001
B1:B4 = 950, 1.0, 0.0009, 0.00001
```

Then type a formula in any cell. The first five formulas below give a result. The last two show an error. The first of them has a quality of 2, which is outside [0, 1]. The second has a phase range with only two cells. The output shows the cell value, and for an error cell also the hover message. The numbers have 12 significant digits. Excel shows fewer digits, depending on the cell format.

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

A person who builds the add-in can run the same calls in Node. The program is under [Technical notes](#technical-notes).

## Functions

Use the namespace `FLUIDTWOPHASE`, for example `=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(0.3,A1:A4)`.

- **Every function returns one number.** The numbers are double precision.
- **Use one unit system for each call.** The tables give SI units.
- **Every numeric input must be finite.** Text, blank cells and error cells are not valid.
- **The checked limits are the limits in the tables.** The library does not check the validity ranges of the published correlations. Outside those ranges, a result is an extrapolation.
- **A `phases` range has four numeric cells** in this order: `rho_liquid`, `rho_gas` (kg/m³), `mu_liquid`, `mu_gas` (Pa s). The cells may be a 1×4 row, a 4×1 column or a 2×2 block, read row by row. All four must be above 0. `rho_gas` must be below `rho_liquid`. `mu_gas` must be at most `mu_liquid`. The same rules apply to `phases_in` and `phases_out`. You supply the fluid properties yourself.
- `LOCKHART_MARTINELLI_XTT` has no finite value at x = 0.
- The functions that need a void fraction strictly inside the range reject 0 and 1, as the tables show.
- `EQUILIBRIUM_QUALITY` can return a value outside [0, 1]. It does not clamp the result.

| Function | Arguments |
|---|---|
| [`FLUIDTWOPHASE.SLIP_VOID_FRACTION`](#slip_void_fraction) | x, phases, slip |
| [`FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION`](#homogeneous_void_fraction) | x, phases |
| [`FLUIDTWOPHASE.HOMOGENEOUS_DENSITY`](#homogeneous_density) | x, phases |
| [`FLUIDTWOPHASE.MCADAMS_VISCOSITY`](#mcadams_viscosity) | x, phases |
| [`FLUIDTWOPHASE.LOCKHART_MARTINELLI_XTT`](#lockhart_martinelli_xtt) | x, phases |
| [`FLUIDTWOPHASE.MARTINELLI_PARAMETER`](#martinelli_parameter) | dp_liquid, dp_gas |
| [`FLUIDTWOPHASE.CHISHOLM_LIQUID_MULTIPLIER`](#chisholm_liquid_multiplier) | martinelli, c |
| [`FLUIDTWOPHASE.CHISHOLM_GAS_MULTIPLIER`](#chisholm_gas_multiplier) | martinelli, c |
| [`FLUIDTWOPHASE.LOCKHART_MARTINELLI_GRADIENT`](#lockhart_martinelli_gradient) | dp_liquid, dp_gas, c |
| [`FLUIDTWOPHASE.CHISHOLM_B_COEFFICIENT`](#chisholm_b_coefficient) | gamma, mass_flux |
| [`FLUIDTWOPHASE.CHISHOLM_B_MULTIPLIER`](#chisholm_b_multiplier) | x, dp_liquid_only, dp_gas_only, mass_flux |
| [`FLUIDTWOPHASE.CHISHOLM_B_GRADIENT`](#chisholm_b_gradient) | x, dp_liquid_only, dp_gas_only, mass_flux |
| [`FLUIDTWOPHASE.DRIFT_FLUX_QUALITY`](#drift_flux_quality) | alpha, phases, mass_flux, c0, drift_velocity |
| [`FLUIDTWOPHASE.TOTAL_SUPERFICIAL_VELOCITY`](#total_superficial_velocity) | x, phases, mass_flux |
| [`FLUIDTWOPHASE.SUPERFICIAL_GAS_VELOCITY`](#superficial_gas_velocity) | x, phases, mass_flux |
| [`FLUIDTWOPHASE.SUPERFICIAL_LIQUID_VELOCITY`](#superficial_liquid_velocity) | x, phases, mass_flux |
| [`FLUIDTWOPHASE.EQUILIBRIUM_QUALITY`](#equilibrium_quality) | enthalpy, h_liquid, h_gas |
| [`FLUIDTWOPHASE.SLIP_QUALITY`](#slip_quality) | alpha, phases, slip |
| [`FLUIDTWOPHASE.SLIP_RATIO`](#slip_ratio) | x, alpha, phases |
| [`FLUIDTWOPHASE.FRIEDEL_MULTIPLIER`](#friedel_multiplier) | x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g |
| [`FLUIDTWOPHASE.TWO_PHASE_FROUDE_NUMBER`](#two_phase_froude_number) | mass_flux, density, diameter, g |
| [`FLUIDTWOPHASE.TWO_PHASE_WEBER_NUMBER`](#two_phase_weber_number) | mass_flux, density, diameter, sigma |
| [`FLUIDTWOPHASE.FRICTION_GRADIENT`](#friction_gradient) | darcy_f, mass_flux, diameter, density |
| [`FLUIDTWOPHASE.MULLER_STEINHAGEN_HECK_GRADIENT`](#muller_steinhagen_heck_gradient) | x, dp_liquid_only, dp_gas_only |
| [`FLUIDTWOPHASE.GRONNERUD_MULTIPLIER`](#gronnerud_multiplier) | x, phases, mass_flux, diameter, g |
| [`FLUIDTWOPHASE.GRONNERUD_GRADIENT`](#gronnerud_gradient) | x, phases, dp_liquid_only, mass_flux, diameter, g |
| [`FLUIDTWOPHASE.VOID_WEIGHTED_DENSITY`](#void_weighted_density) | alpha, phases |
| [`FLUIDTWOPHASE.MOMENTUM_DENSITY`](#momentum_density) | x, alpha, phases |
| [`FLUIDTWOPHASE.ACCELERATION_PRESSURE_CHANGE`](#acceleration_pressure_change) | mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out |
| [`FLUIDTWOPHASE.HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE`](#homogeneous_acceleration_pressure_change) | mass_flux, x_in, phases_in, x_out, phases_out |
| [`FLUIDTWOPHASE.HYDROSTATIC_GRADIENT`](#hydrostatic_gradient) | alpha, phases, g, sin_angle |
| [`FLUIDTWOPHASE.GAS_VELOCITY`](#gas_velocity) | x, alpha, phases, mass_flux |
| [`FLUIDTWOPHASE.LIQUID_VELOCITY`](#liquid_velocity) | x, alpha, phases, mass_flux |
| [`FLUIDTWOPHASE.DRIFT_FLUX_VOID_FRACTION`](#drift_flux_void_fraction) | x, phases, mass_flux, c0, drift_velocity |
| [`FLUIDTWOPHASE.ROUHANI_AXELSSON_VOID_FRACTION`](#rouhani_axelsson_void_fraction) | x, phases, sigma, mass_flux, g |
| [`FLUIDTWOPHASE.GREGORY_SCOTT_VOID_FRACTION`](#gregory_scott_void_fraction) | x, phases |
| [`FLUIDTWOPHASE.NICKLIN_WILKES_DAVIDSON_VOID_FRACTION`](#nicklin_wilkes_davidson_void_fraction) | x, phases, mass_flux, diameter, g |
| [`FLUIDTWOPHASE.DIX_VOID_FRACTION`](#dix_void_fraction) | x, phases, sigma, mass_flux, g |
| [`FLUIDTWOPHASE.ROUHANI_AXELSSON_2_VOID_FRACTION`](#rouhani_axelsson_2_void_fraction) | x, phases, sigma, mass_flux, diameter, g |
| [`FLUIDTWOPHASE.ZIVI_VOID_FRACTION`](#zivi_void_fraction) | x, phases |
| [`FLUIDTWOPHASE.CHISHOLM_VOID_FRACTION`](#chisholm_void_fraction) | x, phases |
| [`FLUIDTWOPHASE.SMITH_VOID_FRACTION`](#smith_void_fraction) | x, phases |
| [`FLUIDTWOPHASE.ARMAND_VOID_FRACTION`](#armand_void_fraction) | x, phases |
| [`FLUIDTWOPHASE.LOCKHART_MARTINELLI_VOID_FRACTION`](#lockhart_martinelli_void_fraction) | x, phases |
| [`FLUIDTWOPHASE.FAUSKE_VOID_FRACTION`](#fauske_void_fraction) | x, phases |
| [`FLUIDTWOPHASE.HUQ_LOTH_VOID_FRACTION`](#huq_loth_void_fraction) | x, phases |
| [`FLUIDTWOPHASE.BAROCZY_VOID_FRACTION`](#baroczy_void_fraction) | x, phases |

| [`FLUIDTWOPHASE.THOM_VOID_FRACTION`](#thom_void_fraction) | `x, gamma` |
| [`FLUIDTWOPHASE.THOM_BOILING_SUPERHEAT`](#thom_boiling_superheat) | `heat_flux, pressure` |
| [`FLUIDTWOPHASE.COOPER_POOL_BOILING_HTC`](#cooper_pool_boiling_htc) | `p_r, roughness_um, molar_mass, heat_flux` |
| [`FLUIDTWOPHASE.CHEN_ENHANCEMENT_FACTOR`](#chen_enhancement_factor) | `x_tt` |
| [`FLUIDTWOPHASE.CHEN_SUPPRESSION_FACTOR`](#chen_suppression_factor) | `re_tp` |
| [`FLUIDTWOPHASE.NUSSELT_VERTICAL_CONDENSATION_HTC`](#nusselt_vertical_condensation_htc) | `rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t` |
| [`FLUIDTWOPHASE.SHAH_CONDENSATION_HTC`](#shah_condensation_htc) | `h_liquid, x, p_r` |
| [`FLUIDTWOPHASE.CRITICAL_PRESSURE_RATIO_LEUNG`](#critical_pressure_ratio_leung) | `w` |
| [`FLUIDTWOPHASE.CRITICAL_MASS_FLUX_LEUNG`](#critical_mass_flux_leung) | `w, p0, rho0` |
| [`FLUIDTWOPHASE.CRITICAL_SLIP_RATIO_FAUSKE`](#critical_slip_ratio_fauske) | `rho_liquid, rho_gas` |
| [`FLUIDTWOPHASE.CRITICAL_SLIP_RATIO_MOODY`](#critical_slip_ratio_moody) | `rho_liquid, rho_gas` |
| [`FLUIDTWOPHASE.FITTING_MULTIPLIER_HOMOGENEOUS`](#fitting_multiplier_homogeneous) | `x, rho_liquid, rho_gas` |
| [`FLUIDTWOPHASE.FITTING_MULTIPLIER_CHISHOLM`](#fitting_multiplier_chisholm) | `x, rho_liquid, rho_gas, b` |

### `SLIP_VOID_FRACTION`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

- **Call:** `=FLUIDTWOPHASE.SLIP_VOID_FRACTION(x, phases, slip)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `slip` | number | no unit | Gas velocity over liquid velocity | finite and above 0 |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.SLIP_VOID_FRACTION(0.3,A1:A4,2)
  ```

  ```text
  0.994431185362
  ```

- **Method:** It balances the mass flow of each phase with the area that each phase fills.

### `HOMOGENEOUS_VOID_FRACTION`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

- **Call:** `=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(x, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(0.3,A1:A4)
  ```

  ```text
  0.997207818109
  ```

- **Method:** It is the slip formula with a slip ratio of 1.

### `HOMOGENEOUS_DENSITY`

- **In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

- **Call:** `=FLUIDTWOPHASE.HOMOGENEOUS_DENSITY(x, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), in kg/m³. The mixture density, in the density unit of `phases` (for example kg/m³).

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.HOMOGENEOUS_DENSITY(0.3,A1:A4)
  ```

  ```text
  3.98883127244
  ```

- **Method:** It adds the volume of the gas and the volume of the liquid for one kilogram of mixture.

### `MCADAMS_VISCOSITY`

- **In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

- **Call:** `=FLUIDTWOPHASE.MCADAMS_VISCOSITY(x, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), in Pa s. The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.MCADAMS_VISCOSITY(0.3,A1:A4)
  ```

  ```text
  0.0000325732899023
  ```

- **Method:** It uses the average of McAdams, which weights the viscosities by the mass shares.

### `LOCKHART_MARTINELLI_XTT`

- **In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

- **Call:** `=FLUIDTWOPHASE.LOCKHART_MARTINELLI_XTT(x, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), with no unit. The Lockhart-Martinelli parameter `Xtt`, no unit.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - The quality is 0, or the result is too big for the number type (`#NUM!`).
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.LOCKHART_MARTINELLI_XTT(0.3,A1:A4)
  ```

  ```text
  0.117698175260
  ```

- **Method:** It uses the power-law form of Lockhart and Martinelli for turbulent liquid and turbulent gas.

### `MARTINELLI_PARAMETER`

- **In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

- **Call:** `=FLUIDTWOPHASE.MARTINELLI_PARAMETER(dp_liquid, dp_gas)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp_liquid` | number | Pa/m | Liquid phase gradient | finite, at least 0 |
  | `dp_gas` | number | Pa/m | Gas phase gradient | finite, above 0 |

- **Result:** a number (double precision), with no unit. The Martinelli parameter, no unit.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.

- **Example:**

  ```text
  =FLUIDTWOPHASE.MARTINELLI_PARAMETER(100,10)
  ```

  ```text
  3.16227766017
  ```

- **Method:** It divides the square root of the liquid gradient by the square root of the gas gradient.

### `CHISHOLM_LIQUID_MULTIPLIER`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

- **Call:** `=FLUIDTWOPHASE.CHISHOLM_LIQUID_MULTIPLIER(martinelli, c)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `martinelli` | number | no unit | Martinelli parameter | finite, above 0 |
  | `c` | number | no unit | Chisholm coefficient | finite, at least 0 |

- **Result:** a number (double precision), with no unit. The liquid multiplier, no unit.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.

- **Example:**

  ```text
  =FLUIDTWOPHASE.CHISHOLM_LIQUID_MULTIPLIER(1.5,20)
  ```

  ```text
  14.7777777778
  ```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `CHISHOLM_GAS_MULTIPLIER`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

- **Call:** `=FLUIDTWOPHASE.CHISHOLM_GAS_MULTIPLIER(martinelli, c)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `martinelli` | number | no unit | Martinelli parameter | finite, at least 0 |
  | `c` | number | no unit | Chisholm coefficient | finite, at least 0 |

- **Result:** a number (double precision), with no unit. The gas multiplier, no unit.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.

- **Example:**

  ```text
  =FLUIDTWOPHASE.CHISHOLM_GAS_MULTIPLIER(1.5,20)
  ```

  ```text
  33.2500000000
  ```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `LOCKHART_MARTINELLI_GRADIENT`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

- **Call:** `=FLUIDTWOPHASE.LOCKHART_MARTINELLI_GRADIENT(dp_liquid, dp_gas, c)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp_liquid` | number | Pa/m | Liquid phase gradient | finite, at least 0 |
  | `dp_gas` | number | Pa/m | Gas phase gradient | finite, at least 0 |
  | `c` | number | no unit | Chisholm coefficient | finite, at least 0 |

- **Result:** a number (double precision), in Pa/m. The two-phase friction pressure gradient, in the unit of the inputs.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.

- **Example:**

  ```text
  =FLUIDTWOPHASE.LOCKHART_MARTINELLI_GRADIENT(100,10,20)
  ```

  ```text
  742.455532034
  ```

- **Method:** It uses the Lockhart-Martinelli method with the constant of Chisholm.

### `CHISHOLM_B_COEFFICIENT`

- **In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

- **Call:** `=FLUIDTWOPHASE.CHISHOLM_B_COEFFICIENT(gamma, mass_flux)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | no unit | Square-root gas-only/liquid-only gradient ratio | finite, above 0 |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, above 0 |

- **Result:** a number (double precision), with no unit. The coefficient B, no unit.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.

- **Example:**

  ```text
  =FLUIDTWOPHASE.CHISHOLM_B_COEFFICIENT(5,100)
  ```

  ```text
  4.80000000000
  ```

- **Method:** It picks a formula from ranges of `gamma` and of the mass flux.

### `CHISHOLM_B_MULTIPLIER`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

- **Call:** `=FLUIDTWOPHASE.CHISHOLM_B_MULTIPLIER(x, dp_liquid_only, dp_gas_only, mass_flux)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Mass fraction | finite, in [0, 1] |
  | `dp_liquid_only` | number | Pa/m | Whole-flow liquid-only gradient | finite, above 0 |
  | `dp_gas_only` | number | Pa/m | Whole-flow gas-only gradient | finite, above 0 |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, above 0 |

- **Result:** a number (double precision), with no unit. The multiplier, no unit.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.

- **Example:**

  ```text
  =FLUIDTWOPHASE.CHISHOLM_B_MULTIPLIER(0.3,1000,200,100)
  ```

  ```text
  -0.0773925451947
  ```

- **Method:** It uses the B method of Chisholm with an exponent of 0.25.

### `CHISHOLM_B_GRADIENT`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

- **Call:** `=FLUIDTWOPHASE.CHISHOLM_B_GRADIENT(x, dp_liquid_only, dp_gas_only, mass_flux)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Mass fraction | finite, in [0, 1] |
  | `dp_liquid_only` | number | Pa/m | Whole-flow liquid-only gradient | finite, above 0 |
  | `dp_gas_only` | number | Pa/m | Whole-flow gas-only gradient | finite, above 0 |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, above 0 |

- **Result:** a number (double precision), in Pa/m. The two-phase friction pressure gradient, in the unit of the inputs.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.

- **Example:**

  ```text
  =FLUIDTWOPHASE.CHISHOLM_B_GRADIENT(0.3,1000,200,100)
  ```

  ```text
  -77.3925451947
  ```

- **Method:** It multiplies the liquid-only gradient by the Chisholm B multiplier.

### `DRIFT_FLUX_QUALITY`

- **In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

- **Call:** `=FLUIDTWOPHASE.DRIFT_FLUX_QUALITY(alpha, phases, mass_flux, c0, drift_velocity)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | no unit | Void fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, above 0 |
  | `c0` | number | no unit | Distribution parameter | finite, at least 1 |
  | `drift_velocity` | number | m/s | Drift velocity | finite, at least 0 |

- **Result:** a number (double precision), with no unit. The quality, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - No quality gives that void fraction, or the quality would be more than 1 (`#NUM!`).
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.DRIFT_FLUX_QUALITY(0.8,A1:A4,100,1.2,0.2)
  ```

  ```text
  0.0746500777605
  ```

- **Method:** It solves the drift-flux relation for the quality.

### `TOTAL_SUPERFICIAL_VELOCITY`

- **In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

- **Call:** `=FLUIDTWOPHASE.TOTAL_SUPERFICIAL_VELOCITY(x, phases, mass_flux)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, at least 0 |

- **Result:** a number (double precision), in m/s. The total superficial velocity, in m/s.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.TOTAL_SUPERFICIAL_VELOCITY(0.3,A1:A4,100)
  ```

  ```text
  25.0700000000
  ```

- **Method:** It adds the two superficial velocities.

### `SUPERFICIAL_GAS_VELOCITY`

- **In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `=FLUIDTWOPHASE.SUPERFICIAL_GAS_VELOCITY(x, phases, mass_flux)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, at least 0 |

- **Result:** a number (double precision), in m/s. The superficial gas velocity, in m/s.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.SUPERFICIAL_GAS_VELOCITY(0.3,A1:A4,100)
  ```

  ```text
  25.0000000000
  ```

- **Method:** It divides the gas mass flux by the gas density.

### `SUPERFICIAL_LIQUID_VELOCITY`

- **In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `=FLUIDTWOPHASE.SUPERFICIAL_LIQUID_VELOCITY(x, phases, mass_flux)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, at least 0 |

- **Result:** a number (double precision), in m/s. The superficial liquid velocity, in m/s.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.SUPERFICIAL_LIQUID_VELOCITY(0.3,A1:A4,100)
  ```

  ```text
  0.0700000000000
  ```

- **Method:** It divides the liquid mass flux by the liquid density.

### `EQUILIBRIUM_QUALITY`

- **In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

- **Call:** `=FLUIDTWOPHASE.EQUILIBRIUM_QUALITY(enthalpy, h_liquid, h_gas)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `enthalpy` | number | J/kg | Mixture specific enthalpy | finite |
  | `h_liquid` | number | J/kg | Saturated liquid specific enthalpy | finite |
  | `h_gas` | number | J/kg | Saturated gas specific enthalpy | finite, above h_liquid |

- **Result:** a number (double precision), with no unit. The quality, no unit. It is not limited to the range 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - An input is not finite (`#NUM!`). `h_gas` is not more than `h_liquid`, or the result is too big for the number type (`#NUM!`).

- **Example:**

  ```text
  =FLUIDTWOPHASE.EQUILIBRIUM_QUALITY(1200000,1000000,2500000)
  ```

  ```text
  0.133333333333
  ```

- **Method:** It places the enthalpy between the liquid value and the gas value.

### `SLIP_QUALITY`

- **In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

- **Call:** `=FLUIDTWOPHASE.SLIP_QUALITY(alpha, phases, slip)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | no unit | Void fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `slip` | number | no unit | Gas/liquid velocity ratio | finite, above 0 |

- **Result:** a number (double precision), with no unit. The quality, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.SLIP_QUALITY(0.8,A1:A4,2)
  ```

  ```text
  0.00950871632330
  ```

- **Method:** It solves the slip formula for the quality.

### `SLIP_RATIO`

- **In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

- **Call:** `=FLUIDTWOPHASE.SLIP_RATIO(x, alpha, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Mass fraction | finite, in (0, 1) |
  | `alpha` | number | no unit | Void fraction | finite, in (0, 1) |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), with no unit. The slip ratio, no unit.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.SLIP_RATIO(0.3,0.8,A1:A4)
  ```

  ```text
  89.2857142857
  ```

- **Method:** It compares the mass flows and the areas of the two phases.

### `FRIEDEL_MULTIPLIER`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

- **Call:** `=FLUIDTWOPHASE.FRIEDEL_MULTIPLIER(x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `sigma` | number | N/m | Surface tension | finite, above 0 |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, above 0 |
  | `diameter` | number | m | Pipe diameter | finite, above 0 |
  | `f_liquid_only` | number | no unit | Whole-flow liquid friction factor | finite, above 0 |
  | `f_gas_only` | number | no unit | Whole-flow gas friction factor | finite, above 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite, above 0 |

- **Result:** a number (double precision), with no unit. The multiplier, no unit.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.FRIEDEL_MULTIPLIER(0.3,A1:A4,0.07,100,0.05,0.02,0.03,9.81)
  ```

  ```text
  235.787690004
  ```

- **Method:** It uses the correlation of Friedel.

### `TWO_PHASE_FROUDE_NUMBER`

- **In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

- **Call:** `=FLUIDTWOPHASE.TWO_PHASE_FROUDE_NUMBER(mass_flux, density, diameter, g)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, at least 0 |
  | `density` | number | kg/m³ | Density | finite, above 0 |
  | `diameter` | number | m | Pipe diameter | finite, above 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite, above 0 |

- **Result:** a number (double precision), with no unit. The Froude number, no unit.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.

- **Example:**

  ```text
  =FLUIDTWOPHASE.TWO_PHASE_FROUDE_NUMBER(100,50,0.05,9.81)
  ```

  ```text
  8.15494393476
  ```

- **Method:** It divides the square of the mass flux by gravity, diameter and the square of the density.

### `TWO_PHASE_WEBER_NUMBER`

- **In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

- **Call:** `=FLUIDTWOPHASE.TWO_PHASE_WEBER_NUMBER(mass_flux, density, diameter, sigma)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, at least 0 |
  | `density` | number | kg/m³ | Density | finite, above 0 |
  | `diameter` | number | m | Pipe diameter | finite, above 0 |
  | `sigma` | number | N/m | Surface tension | finite, above 0 |

- **Result:** a number (double precision), with no unit. The Weber number, no unit.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.

- **Example:**

  ```text
  =FLUIDTWOPHASE.TWO_PHASE_WEBER_NUMBER(100,50,0.05,0.07)
  ```

  ```text
  142.857142857
  ```

- **Method:** It divides the square of the mass flux times the diameter by surface tension and density.

### `FRICTION_GRADIENT`

- **In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

- **Call:** `=FLUIDTWOPHASE.FRICTION_GRADIENT(darcy_f, mass_flux, diameter, density)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `darcy_f` | number | no unit | Darcy friction factor | finite, above 0 |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, at least 0 |
  | `diameter` | number | m | Pipe diameter | finite, above 0 |
  | `density` | number | kg/m³ | Density | finite, above 0 |

- **Result:** a number (double precision), in Pa/m. The friction pressure gradient, in Pa/m.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.

- **Example:**

  ```text
  =FLUIDTWOPHASE.FRICTION_GRADIENT(0.02,100,0.05,50)
  ```

  ```text
  40.0000000000
  ```

- **Method:** It uses the Darcy-Weisbach equation.

### `MULLER_STEINHAGEN_HECK_GRADIENT`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

- **Call:** `=FLUIDTWOPHASE.MULLER_STEINHAGEN_HECK_GRADIENT(x, dp_liquid_only, dp_gas_only)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Mass fraction | finite, in [0, 1] |
  | `dp_liquid_only` | number | Pa/m | Whole-flow liquid-only gradient | finite, at least 0 |
  | `dp_gas_only` | number | Pa/m | Whole-flow gas-only gradient | finite, at least 0 |

- **Result:** a number (double precision), in Pa/m. The two-phase friction pressure gradient, in the unit of the inputs.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.

- **Example:**

  ```text
  =FLUIDTWOPHASE.MULLER_STEINHAGEN_HECK_GRADIENT(0.3,1000,200)
  ```

  ```text
  467.110080906
  ```

- **Method:** It uses the interpolation of Muller-Steinhagen and Heck.

### `GRONNERUD_MULTIPLIER`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

- **Call:** `=FLUIDTWOPHASE.GRONNERUD_MULTIPLIER(x, phases, mass_flux, diameter, g)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, above 0 |
  | `diameter` | number | m | Pipe diameter | finite, above 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite, above 0 |

- **Result:** a number (double precision), with no unit. The multiplier, no unit.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.GRONNERUD_MULTIPLIER(0.3,A1:A4,100,0.05,9.81)
  ```

  ```text
  79.4790207203
  ```

- **Method:** It uses the correlation of Gronnerud. The function does not check the range of the source data.

### `GRONNERUD_GRADIENT`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

- **Call:** `=FLUIDTWOPHASE.GRONNERUD_GRADIENT(x, phases, dp_liquid_only, mass_flux, diameter, g)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `dp_liquid_only` | number | Pa/m | Whole-flow liquid-only gradient | finite, at least 0 |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, above 0 |
  | `diameter` | number | m | Pipe diameter | finite, above 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite, above 0 |

- **Result:** a number (double precision), in Pa/m. The two-phase friction pressure gradient, in the unit of `dp_liquid_only`.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.GRONNERUD_GRADIENT(0.3,A1:A4,1000,100,0.05,9.81)
  ```

  ```text
  79479.0207203
  ```

- **Method:** It multiplies the liquid-only gradient by the Gronnerud multiplier.

### `VOID_WEIGHTED_DENSITY`

- **In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

- **Call:** `=FLUIDTWOPHASE.VOID_WEIGHTED_DENSITY(alpha, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | no unit | Void fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), in kg/m³. The density, in the density unit of `phases`.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.VOID_WEIGHTED_DENSITY(0.8,A1:A4)
  ```

  ```text
  200.960000000
  ```

- **Method:** It weights the two densities by the area share of each phase.

### `MOMENTUM_DENSITY`

- **In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

- **Call:** `=FLUIDTWOPHASE.MOMENTUM_DENSITY(x, alpha, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `alpha` | number | no unit | Void fraction | finite, in (0, 1) |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), in kg/m³. The density, in the density unit of `phases`.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.MOMENTUM_DENSITY(0.3,0.8,A1:A4)
  ```

  ```text
  10.3950103950
  ```

- **Method:** It uses the momentum balance of the separated-flow model.

### `ACCELERATION_PRESSURE_CHANGE`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

- **Call:** `=FLUIDTWOPHASE.ACCELERATION_PRESSURE_CHANGE(mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, above 0 |
  | `x_in` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `alpha_in` | number | no unit | Void fraction | finite, in (0, 1) |
  | `phases_in` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `x_out` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `alpha_out` | number | no unit | Void fraction | finite, in (0, 1) |
  | `phases_out` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), in Pa. The pressure change, in Pa.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.ACCELERATION_PRESSURE_CHANGE(100,0.1,0.5,A1:A4,0.3,0.7,B1:B4)
  ```

  ```text
  1120.04060150
  ```

- **Method:** It takes the change of the momentum flux between the outlet and the inlet.

### `HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

- **Call:** `=FLUIDTWOPHASE.HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE(mass_flux, x_in, phases_in, x_out, phases_out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, above 0 |
  | `x_in` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases_in` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `x_out` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases_out` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), in Pa. The pressure change, in Pa.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE(100,0.1,A1:A4,0.3,B1:B4)
  ```

  ```text
  2165.03508772
  ```

- **Method:** It takes the change of the momentum flux with the homogeneous density.

### `HYDROSTATIC_GRADIENT`

- **In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

- **Call:** `=FLUIDTWOPHASE.HYDROSTATIC_GRADIENT(alpha, phases, g, sin_angle)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | no unit | Void fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `g` | number | m/s^2 | Gravity acceleration | finite, above 0 |
  | `sin_angle` | number | no unit | Sine of upward inclination | finite, in [-1, 1] |

- **Result:** a number (double precision), in Pa/m. The pressure gradient, in Pa/m.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.HYDROSTATIC_GRADIENT(0.8,A1:A4,9.81,1)
  ```

  ```text
  1971.41760000
  ```

- **Method:** It multiplies the mixture density by gravity and by the sine of the angle.

### `GAS_VELOCITY`

- **In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

- **Call:** `=FLUIDTWOPHASE.GAS_VELOCITY(x, alpha, phases, mass_flux)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `alpha` | number | no unit | Void fraction | finite, in (0, 1) |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, at least 0 |

- **Result:** a number (double precision), in m/s. The gas speed, in m/s.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.GAS_VELOCITY(0.3,0.8,A1:A4,100)
  ```

  ```text
  31.2500000000
  ```

- **Method:** It divides the gas mass flux by the gas density and by the area share of the gas.

### `LIQUID_VELOCITY`

- **In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

- **Call:** `=FLUIDTWOPHASE.LIQUID_VELOCITY(x, alpha, phases, mass_flux)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `alpha` | number | no unit | Void fraction | finite, in (0, 1) |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, at least 0 |

- **Result:** a number (double precision), in m/s. The liquid speed, in m/s.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.LIQUID_VELOCITY(0.3,0.8,A1:A4,100)
  ```

  ```text
  0.350000000000
  ```

- **Method:** It divides the liquid mass flux by the liquid density and by the area share of the liquid.

### `DRIFT_FLUX_VOID_FRACTION`

- **In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

- **Call:** `=FLUIDTWOPHASE.DRIFT_FLUX_VOID_FRACTION(x, phases, mass_flux, c0, drift_velocity)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, above 0 |
  | `c0` | number | no unit | Distribution parameter | finite, at least 1 |
  | `drift_velocity` | number | m/s | Drift velocity | finite, at least 0 |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.DRIFT_FLUX_VOID_FRACTION(0.3,A1:A4,100,1.2,0.2)
  ```

  ```text
  0.825518425571
  ```

- **Method:** It uses the drift-flux relation of Zuber and Findlay.

### `ROUHANI_AXELSSON_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

- **Call:** `=FLUIDTWOPHASE.ROUHANI_AXELSSON_VOID_FRACTION(x, phases, sigma, mass_flux, g)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `sigma` | number | N/m | Surface tension | finite, above 0 |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, above 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite, above 0 |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.ROUHANI_AXELSSON_VOID_FRACTION(0.3,A1:A4,0.07,100,9.81)
  ```

  ```text
  0.915430605350
  ```

- **Method:** It uses the drift-flux relation with the spread and the drift speed of Rouhani and Axelsson, in the form of Steiner.

### `GREGORY_SCOTT_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

- **Call:** `=FLUIDTWOPHASE.GREGORY_SCOTT_VOID_FRACTION(x, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.GREGORY_SCOTT_VOID_FRACTION(0.3,A1:A4)
  ```

  ```text
  0.837989763117
  ```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.19 and no drift.

### `NICKLIN_WILKES_DAVIDSON_VOID_FRACTION`

- **In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

- **Call:** `=FLUIDTWOPHASE.NICKLIN_WILKES_DAVIDSON_VOID_FRACTION(x, phases, mass_flux, diameter, g)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, above 0 |
  | `diameter` | number | m | Pipe diameter | finite, above 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite, above 0 |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.NICKLIN_WILKES_DAVIDSON_VOID_FRACTION(0.3,A1:A4,100,0.05,9.81)
  ```

  ```text
  0.824290183982
  ```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.2 and a drift speed that comes from the pipe diameter.

### `DIX_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

- **Call:** `=FLUIDTWOPHASE.DIX_VOID_FRACTION(x, phases, sigma, mass_flux, g)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `sigma` | number | N/m | Surface tension | finite, above 0 |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, above 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite, above 0 |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.DIX_VOID_FRACTION(0.3,A1:A4,0.07,100,9.81)
  ```

  ```text
  0.935850357198
  ```

- **Method:** It uses the drift-flux relation of Dix.

### `ROUHANI_AXELSSON_2_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

- **Call:** `=FLUIDTWOPHASE.ROUHANI_AXELSSON_2_VOID_FRACTION(x, phases, sigma, mass_flux, diameter, g)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |
  | `sigma` | number | N/m | Surface tension | finite, above 0 |
  | `mass_flux` | number | kg/(m² s) | Mass flux | finite, above 0 |
  | `diameter` | number | m | Pipe diameter | finite, above 0 |
  | `g` | number | m/s^2 | Gravity acceleration | finite, above 0 |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.ROUHANI_AXELSSON_2_VOID_FRACTION(0.3,A1:A4,0.07,100,0.05,9.81)
  ```

  ```text
  0.724803687576
  ```

- **Method:** It uses the drift-flux relation of Rouhani and Axelsson, form II.

### `ZIVI_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

- **Call:** `=FLUIDTWOPHASE.ZIVI_VOID_FRACTION(x, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.ZIVI_VOID_FRACTION(0.3,A1:A4)
  ```

  ```text
  0.974327437760
  ```

- **Method:** It uses the slip ratio of Zivi, the cube root of the density ratio.

### `CHISHOLM_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

- **Call:** `=FLUIDTWOPHASE.CHISHOLM_VOID_FRACTION(x, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.CHISHOLM_VOID_FRACTION(0.3,A1:A4)
  ```

  ```text
  0.957548224987
  ```

- **Method:** It uses the slip ratio of Chisholm, which depends on the quality and the density ratio.

### `SMITH_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

- **Call:** `=FLUIDTWOPHASE.SMITH_VOID_FRACTION(x, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.SMITH_VOID_FRACTION(0.3,A1:A4)
  ```

  ```text
  0.965233609336
  ```

- **Method:** It uses the slip ratio of Smith, with the constant `SMITH_K` (0.4).

### `ARMAND_VOID_FRACTION`

- **In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

- **Call:** `=FLUIDTWOPHASE.ARMAND_VOID_FRACTION(x, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.ARMAND_VOID_FRACTION(0.3,A1:A4)
  ```

  ```text
  0.830674112485
  ```

- **Method:** It multiplies the homogeneous void fraction by 0.833.

### `LOCKHART_MARTINELLI_VOID_FRACTION`

- **In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

- **Call:** `=FLUIDTWOPHASE.LOCKHART_MARTINELLI_VOID_FRACTION(x, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - The result is too big for the number type, for example at quality 0 (`#NUM!`).
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.LOCKHART_MARTINELLI_VOID_FRACTION(0.3,A1:A4)
  ```

  ```text
  0.942247657308
  ```

- **Method:** It uses a power-law fit of the Lockhart-Martinelli parameter.

### `FAUSKE_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

- **Call:** `=FLUIDTWOPHASE.FAUSKE_VOID_FRACTION(x, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.FAUSKE_VOID_FRACTION(0.3,A1:A4)
  ```

  ```text
  0.925215704919
  ```

- **Method:** It uses the slip ratio of Fauske, the square root of the density ratio.

### `HUQ_LOTH_VOID_FRACTION`

- **In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

- **Call:** `=FLUIDTWOPHASE.HUQ_LOTH_VOID_FRACTION(x, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.HUQ_LOTH_VOID_FRACTION(0.3,A1:A4)
  ```

  ```text
  0.963515248685
  ```

- **Method:** It uses the formula of Huq and Loth.

### `BAROCZY_VOID_FRACTION`

- **In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

- **Call:** `=FLUIDTWOPHASE.BAROCZY_VOID_FRACTION(x, phases)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | no unit | Gas mass fraction | finite, in [0, 1] |
  | `phases` | range of 4 cells | kg/m³, kg/m³, Pa s, Pa s | Liquid density, gas density, liquid viscosity, gas viscosity, in this order | All four finite and above 0; gas density below liquid density; gas viscosity at most liquid viscosity |

- **Result:** a number (double precision), with no unit. The void fraction, no unit, from 0 to 1.

- **Errors:**

  - `#NUM!`: an input is not finite or is outside its limits. Correct the input that the hover message names.
  - `#NUM!`: the inputs are good, but the result is too big for a double. Use less extreme inputs.
  - The result is too big for the number type, for example at quality 0 (`#NUM!`).
  - A `phases` range with the wrong number of cells gives `#VALUE!`. Select exactly four cells.

- **Example:**

  ```text
  =FLUIDTWOPHASE.BAROCZY_VOID_FRACTION(0.3,A1:A4)
  ```

  ```text
  0.958745259410
  ```

- **Method:** It uses the power-law formula of Baroczy.

## Errors

An invalid call shows an error value in the cell.

| Cell | Cause | What to correct |
|---|---|---|
| `#NUM!` | An input is not finite, or is outside its limits. Or the result has no finite value, for example when it overflows. | Read the hover message. It names the input. Change that input to a value inside the limits of the function. |
| `#VALUE!` | A `phases` range has the wrong number of cells, or a cell is not a number, or the call is wrong in another way. | Select exactly four numeric cells for each `phases` range. Check the number of arguments. |

The hover message has the form `<input>: <reason>`. For example, a quality of 2 gives `x: outside its interval`. When no input has a name, the message has the form `<code>: <reason>`. Excel shows the error code in the cell and the message on hover.

## Number types

Excel exposes **double precision only** (64-bit floating point). Excel itself stores every number as a double. There is no single-precision function in this page. A cell holds one number, or a range of four numbers for the phase properties. Every function returns one number.

## Accuracy

The results are checked against independent calculations in high precision and against other numerical libraries. The report covers the functions that have reference rows. Its first 31 functions have 3,578 replays for each number type. The report states the error in units of the machine epsilon times a scale for each case. It is not a percentage. It is not a comparison with measured data. The largest error in the report is 13.04 for double precision (and 26.33 for single precision, which Excel does not use). Read the [validation report](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/validation-report.json). A separate test replays every function through the Excel add-in code and compares the result bits with the native double precision result.

Not in this language: homogeneous_void_fraction_batch, homogeneous_density_batch, mcadams_viscosity_batch, slip_void_fraction_batch, batch_kernel (the batch functions are in the Rust library only).

## Uncertainty

This section is for people who want to give a measured number: a value and its standard deviation. A person who does not need this can skip it. Existing formulas do not change: the plain function of each name above gives the same result as before.

The same name cannot take a measured number, because a cell holds one number. So each function has a second function with `_U` at the end. It takes the inputs in the same order, then one standard deviation for each input in the same order. An empty standard deviation cell counts as 0. The result is a row of three cells: the value, the standard deviation and a note. The note cell is empty, or it holds the text `near_limit: <input>` when an input is within 2 standard deviations of the edge of its range. The value in the first cell has the same bits as the plain function.

The plain formula and the formula with uncertainty, side by side (the phases are in A1:A4 and their standard deviations in C1:C4):

```text
=FLUIDTWOPHASE.HOMOGENEOUS_DENSITY(0.3,A1:A4)
=FLUIDTWOPHASE.HOMOGENEOUS_DENSITY_U(0.3,A1:A4,0.01,C1:C4)
```

The second formula fills three cells to the right: value, standard deviation, note. Excel shows the row when you enter it as a dynamic array formula. If a standard deviation is negative, infinite or not a number, the cell shows `#NUM!` and the text names `std_dev`. If the output cannot be given with a standard deviation (a jump of the formula inside the range of the input), the cell shows `#N/A` and the text gives the reason.

The functions below have an `_U` function. A function that Excel does not have today is not in this list: `Phases::new` of the Rust crate has no Excel function.

| Function with uncertainty | Plain function |
|---|---|
| [`FLUIDTWOPHASE.SLIP_VOID_FRACTION_U`](#slip_void_fraction_u) | `FLUIDTWOPHASE.SLIP_VOID_FRACTION` |
| [`FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION_U`](#homogeneous_void_fraction_u) | `FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION` |
| [`FLUIDTWOPHASE.HOMOGENEOUS_DENSITY_U`](#homogeneous_density_u) | `FLUIDTWOPHASE.HOMOGENEOUS_DENSITY` |
| [`FLUIDTWOPHASE.MCADAMS_VISCOSITY_U`](#mcadams_viscosity_u) | `FLUIDTWOPHASE.MCADAMS_VISCOSITY` |
| [`FLUIDTWOPHASE.LOCKHART_MARTINELLI_XTT_U`](#lockhart_martinelli_xtt_u) | `FLUIDTWOPHASE.LOCKHART_MARTINELLI_XTT` |
| [`FLUIDTWOPHASE.MARTINELLI_PARAMETER_U`](#martinelli_parameter_u) | `FLUIDTWOPHASE.MARTINELLI_PARAMETER` |
| [`FLUIDTWOPHASE.CHISHOLM_LIQUID_MULTIPLIER_U`](#chisholm_liquid_multiplier_u) | `FLUIDTWOPHASE.CHISHOLM_LIQUID_MULTIPLIER` |
| [`FLUIDTWOPHASE.CHISHOLM_GAS_MULTIPLIER_U`](#chisholm_gas_multiplier_u) | `FLUIDTWOPHASE.CHISHOLM_GAS_MULTIPLIER` |
| [`FLUIDTWOPHASE.LOCKHART_MARTINELLI_GRADIENT_U`](#lockhart_martinelli_gradient_u) | `FLUIDTWOPHASE.LOCKHART_MARTINELLI_GRADIENT` |
| [`FLUIDTWOPHASE.CHISHOLM_B_COEFFICIENT_U`](#chisholm_b_coefficient_u) | `FLUIDTWOPHASE.CHISHOLM_B_COEFFICIENT` |
| [`FLUIDTWOPHASE.CHISHOLM_B_MULTIPLIER_U`](#chisholm_b_multiplier_u) | `FLUIDTWOPHASE.CHISHOLM_B_MULTIPLIER` |
| [`FLUIDTWOPHASE.CHISHOLM_B_GRADIENT_U`](#chisholm_b_gradient_u) | `FLUIDTWOPHASE.CHISHOLM_B_GRADIENT` |
| [`FLUIDTWOPHASE.DRIFT_FLUX_QUALITY_U`](#drift_flux_quality_u) | `FLUIDTWOPHASE.DRIFT_FLUX_QUALITY` |
| [`FLUIDTWOPHASE.TOTAL_SUPERFICIAL_VELOCITY_U`](#total_superficial_velocity_u) | `FLUIDTWOPHASE.TOTAL_SUPERFICIAL_VELOCITY` |
| [`FLUIDTWOPHASE.SUPERFICIAL_GAS_VELOCITY_U`](#superficial_gas_velocity_u) | `FLUIDTWOPHASE.SUPERFICIAL_GAS_VELOCITY` |
| [`FLUIDTWOPHASE.SUPERFICIAL_LIQUID_VELOCITY_U`](#superficial_liquid_velocity_u) | `FLUIDTWOPHASE.SUPERFICIAL_LIQUID_VELOCITY` |
| [`FLUIDTWOPHASE.EQUILIBRIUM_QUALITY_U`](#equilibrium_quality_u) | `FLUIDTWOPHASE.EQUILIBRIUM_QUALITY` |
| [`FLUIDTWOPHASE.SLIP_QUALITY_U`](#slip_quality_u) | `FLUIDTWOPHASE.SLIP_QUALITY` |
| [`FLUIDTWOPHASE.SLIP_RATIO_U`](#slip_ratio_u) | `FLUIDTWOPHASE.SLIP_RATIO` |
| [`FLUIDTWOPHASE.FRIEDEL_MULTIPLIER_U`](#friedel_multiplier_u) | `FLUIDTWOPHASE.FRIEDEL_MULTIPLIER` |
| [`FLUIDTWOPHASE.TWO_PHASE_FROUDE_NUMBER_U`](#two_phase_froude_number_u) | `FLUIDTWOPHASE.TWO_PHASE_FROUDE_NUMBER` |
| [`FLUIDTWOPHASE.TWO_PHASE_WEBER_NUMBER_U`](#two_phase_weber_number_u) | `FLUIDTWOPHASE.TWO_PHASE_WEBER_NUMBER` |
| [`FLUIDTWOPHASE.FRICTION_GRADIENT_U`](#friction_gradient_u) | `FLUIDTWOPHASE.FRICTION_GRADIENT` |
| [`FLUIDTWOPHASE.MULLER_STEINHAGEN_HECK_GRADIENT_U`](#muller_steinhagen_heck_gradient_u) | `FLUIDTWOPHASE.MULLER_STEINHAGEN_HECK_GRADIENT` |
| [`FLUIDTWOPHASE.GRONNERUD_MULTIPLIER_U`](#gronnerud_multiplier_u) | `FLUIDTWOPHASE.GRONNERUD_MULTIPLIER` |
| [`FLUIDTWOPHASE.GRONNERUD_GRADIENT_U`](#gronnerud_gradient_u) | `FLUIDTWOPHASE.GRONNERUD_GRADIENT` |
| [`FLUIDTWOPHASE.VOID_WEIGHTED_DENSITY_U`](#void_weighted_density_u) | `FLUIDTWOPHASE.VOID_WEIGHTED_DENSITY` |
| [`FLUIDTWOPHASE.MOMENTUM_DENSITY_U`](#momentum_density_u) | `FLUIDTWOPHASE.MOMENTUM_DENSITY` |
| [`FLUIDTWOPHASE.ACCELERATION_PRESSURE_CHANGE_U`](#acceleration_pressure_change_u) | `FLUIDTWOPHASE.ACCELERATION_PRESSURE_CHANGE` |
| [`FLUIDTWOPHASE.HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE_U`](#homogeneous_acceleration_pressure_change_u) | `FLUIDTWOPHASE.HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE` |
| [`FLUIDTWOPHASE.HYDROSTATIC_GRADIENT_U`](#hydrostatic_gradient_u) | `FLUIDTWOPHASE.HYDROSTATIC_GRADIENT` |
| [`FLUIDTWOPHASE.GAS_VELOCITY_U`](#gas_velocity_u) | `FLUIDTWOPHASE.GAS_VELOCITY` |
| [`FLUIDTWOPHASE.LIQUID_VELOCITY_U`](#liquid_velocity_u) | `FLUIDTWOPHASE.LIQUID_VELOCITY` |
| [`FLUIDTWOPHASE.DRIFT_FLUX_VOID_FRACTION_U`](#drift_flux_void_fraction_u) | `FLUIDTWOPHASE.DRIFT_FLUX_VOID_FRACTION` |
| [`FLUIDTWOPHASE.ROUHANI_AXELSSON_VOID_FRACTION_U`](#rouhani_axelsson_void_fraction_u) | `FLUIDTWOPHASE.ROUHANI_AXELSSON_VOID_FRACTION` |
| [`FLUIDTWOPHASE.GREGORY_SCOTT_VOID_FRACTION_U`](#gregory_scott_void_fraction_u) | `FLUIDTWOPHASE.GREGORY_SCOTT_VOID_FRACTION` |
| [`FLUIDTWOPHASE.NICKLIN_WILKES_DAVIDSON_VOID_FRACTION_U`](#nicklin_wilkes_davidson_void_fraction_u) | `FLUIDTWOPHASE.NICKLIN_WILKES_DAVIDSON_VOID_FRACTION` |
| [`FLUIDTWOPHASE.DIX_VOID_FRACTION_U`](#dix_void_fraction_u) | `FLUIDTWOPHASE.DIX_VOID_FRACTION` |
| [`FLUIDTWOPHASE.ROUHANI_AXELSSON_2_VOID_FRACTION_U`](#rouhani_axelsson_2_void_fraction_u) | `FLUIDTWOPHASE.ROUHANI_AXELSSON_2_VOID_FRACTION` |
| [`FLUIDTWOPHASE.ZIVI_VOID_FRACTION_U`](#zivi_void_fraction_u) | `FLUIDTWOPHASE.ZIVI_VOID_FRACTION` |
| [`FLUIDTWOPHASE.CHISHOLM_VOID_FRACTION_U`](#chisholm_void_fraction_u) | `FLUIDTWOPHASE.CHISHOLM_VOID_FRACTION` |
| [`FLUIDTWOPHASE.SMITH_VOID_FRACTION_U`](#smith_void_fraction_u) | `FLUIDTWOPHASE.SMITH_VOID_FRACTION` |
| [`FLUIDTWOPHASE.ARMAND_VOID_FRACTION_U`](#armand_void_fraction_u) | `FLUIDTWOPHASE.ARMAND_VOID_FRACTION` |
| [`FLUIDTWOPHASE.LOCKHART_MARTINELLI_VOID_FRACTION_U`](#lockhart_martinelli_void_fraction_u) | `FLUIDTWOPHASE.LOCKHART_MARTINELLI_VOID_FRACTION` |
| [`FLUIDTWOPHASE.FAUSKE_VOID_FRACTION_U`](#fauske_void_fraction_u) | `FLUIDTWOPHASE.FAUSKE_VOID_FRACTION` |
| [`FLUIDTWOPHASE.HUQ_LOTH_VOID_FRACTION_U`](#huq_loth_void_fraction_u) | `FLUIDTWOPHASE.HUQ_LOTH_VOID_FRACTION` |
| [`FLUIDTWOPHASE.BAROCZY_VOID_FRACTION_U`](#baroczy_void_fraction_u) | `FLUIDTWOPHASE.BAROCZY_VOID_FRACTION` |
| [`FLUIDTWOPHASE.THOM_VOID_FRACTION_U`](#thom_void_fraction_u) | `FLUIDTWOPHASE.THOM_VOID_FRACTION` |
| [`FLUIDTWOPHASE.THOM_BOILING_SUPERHEAT_U`](#thom_boiling_superheat_u) | `FLUIDTWOPHASE.THOM_BOILING_SUPERHEAT` |
| [`FLUIDTWOPHASE.COOPER_POOL_BOILING_HTC_U`](#cooper_pool_boiling_htc_u) | `FLUIDTWOPHASE.COOPER_POOL_BOILING_HTC` |
| [`FLUIDTWOPHASE.CHEN_ENHANCEMENT_FACTOR_U`](#chen_enhancement_factor_u) | `FLUIDTWOPHASE.CHEN_ENHANCEMENT_FACTOR` |
| [`FLUIDTWOPHASE.CHEN_SUPPRESSION_FACTOR_U`](#chen_suppression_factor_u) | `FLUIDTWOPHASE.CHEN_SUPPRESSION_FACTOR` |
| [`FLUIDTWOPHASE.NUSSELT_VERTICAL_CONDENSATION_HTC_U`](#nusselt_vertical_condensation_htc_u) | `FLUIDTWOPHASE.NUSSELT_VERTICAL_CONDENSATION_HTC` |
| [`FLUIDTWOPHASE.SHAH_CONDENSATION_HTC_U`](#shah_condensation_htc_u) | `FLUIDTWOPHASE.SHAH_CONDENSATION_HTC` |
| [`FLUIDTWOPHASE.CRITICAL_PRESSURE_RATIO_LEUNG_U`](#critical_pressure_ratio_leung_u) | `FLUIDTWOPHASE.CRITICAL_PRESSURE_RATIO_LEUNG` |
| [`FLUIDTWOPHASE.CRITICAL_MASS_FLUX_LEUNG_U`](#critical_mass_flux_leung_u) | `FLUIDTWOPHASE.CRITICAL_MASS_FLUX_LEUNG` |
| [`FLUIDTWOPHASE.CRITICAL_SLIP_RATIO_FAUSKE_U`](#critical_slip_ratio_fauske_u) | `FLUIDTWOPHASE.CRITICAL_SLIP_RATIO_FAUSKE` |
| [`FLUIDTWOPHASE.CRITICAL_SLIP_RATIO_MOODY_U`](#critical_slip_ratio_moody_u) | `FLUIDTWOPHASE.CRITICAL_SLIP_RATIO_MOODY` |
| [`FLUIDTWOPHASE.FITTING_MULTIPLIER_HOMOGENEOUS_U`](#fitting_multiplier_homogeneous_u) | `FLUIDTWOPHASE.FITTING_MULTIPLIER_HOMOGENEOUS` |
| [`FLUIDTWOPHASE.FITTING_MULTIPLIER_CHISHOLM_U`](#fitting_multiplier_chisholm_u) | `FLUIDTWOPHASE.FITTING_MULTIPLIER_CHISHOLM` |


## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/CHANGELOG.md) has all notes.

### Unreleased

- 60 functions with `_U` at the end take a standard deviation for each input and give value, standard deviation and note. Existing formulas do not change. See [Uncertainty](#uncertainty).
- This page has a section for each of the 60 functions, with checked examples for the original 47. The thirteen additions cover boiling, condensation, critical flow and fittings.

### 0.1.1 (2026-12-12)

- The Excel add-ins (Office add-in and XLL) are in this repository. They are in no package registry. Build them from a checkout, as this page and [the XLL page](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel-xll.md) show.
- 47 functions at this release, in double precision. They include the new correlations of Fauske, Huq and Loth, Baroczy, Gregory and Scott, Nicklin, Wilkes and Davidson, Dix, Rouhani and Axelsson II, the Chisholm B method, Gronnerud, and the acceleration pressure change.

### 0.1.0 (2026-12-08)

- First release of the Rust crate only. It has no Excel part.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-twophase/issues).

## Technical notes

These notes are for maintainers. The XLL has its own technical text in [the XLL page](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel-xll.md).

### Status

The Office.js add-in is private. Nothing is published to AppSource or npm. This document completes the Office.js chain; the native XLL chain follows. The package has no runtime dependency; it loads the local WebAssembly wrapper.

### How it works

The manifest `excel/manifest.xml` points to the shared runtime page `excel/src/functions.html`, the registration script and the generated `excel/generated/functions.json`. The page loads Office.js and `register.js`. After Office is ready, the script fetches the adjacent wasm module, calls `load` and `setEngine`, installs the Office error factory and associates all 110 ids.

`excel/src/functions.ts` provides the typed functions and their JSDoc metadata. `node excel/tools/addin.mjs functions-json` generates the JSON; the gate uses `functions-json --check` to detect stale metadata without rewriting it. Each function calls the wrapper's `f64` member through `engine.ts`. The Rust computation runs through `wasm/` and `capi/`; the core uses `libm`. Excel adapters pass the same double precision result bits as the wrapper. See [the WebAssembly document](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/wasm.md) for ABI and fixture validation details.

### Wrapper error kinds

| Wrapper error kind | Excel cell |
|---|---|
| `INVALID_INPUT` (1), including non-finite inputs or violated domains | `#NUM!` |
| `NO_VALUE` (2), including overflow or an undefined finite result | `#NUM!` |
| Other `FluidTwophaseError` kinds, including `BAD_CALL` (100) | `#VALUE!` |

The example prints the hover message next to the error cell. The registration layer also provides the Office `#N/A` constructor mapping, but the current engine does not select it. Unrelated JavaScript exceptions are rethrown; module loading failures and WebAssembly traps do not become a returned Rust error.

### Build checks

The Office add-in build and sideload steps are **owner steps**, requiring an Excel host with custom functions and shared runtime support. The gate checks the local build and tests without opening Excel or sideloading an add-in. The TypeScript sources use erasable syntax.

The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` is a separate owner check with that CLI installed; it is not run by the gate. The gate's manifest check is local. No publishing step is part of this build.

Run `nice -n 10 tools/gate.sh` from the repository root. Its final line must be `GATE GREEN`. The Excel steps check generated metadata, run `tsc --strict --noEmit`, run ESLint with `typescript-eslint` strict rules and `prettier --check excel`, check lint exception syntax, check the manifest, run every `excel/tests/*.test.ts` with Node, then build the add-in. Optional missing tools produce `SKIPPED` messages; install them to exercise those checks.

Owner setup for the host tools (outside this private package):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host tool prefix. There is no `npm install` in the gate. Lint exceptions use `// eslint-disable-next-line <rule> -- <reason>` with a named rule and reason. Tests are awaited `node:test` cases with typed callbacks; no Excel host is needed. They check dispatch, errors, all-function fixture replay against native bits, metadata and manifest validation.

`excel/tests/docs.test.ts` checks this document: the function sections, the required sections, the example output of the quick start and the exact embedded source below. It also runs the example of each function section: it reads the cell values and the formula from the page, calls the function in the add-in code and compares the printed number with the block after the formula. An output difference names its line.

After the gate has built the module and native replay stream, run the Excel tests directly:

```sh
RICEMATH_FLUID_TWOPHASE_WASM="$PWD/target/wasm/ricemath_fluid_twophase_wasm.wasm" \
RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
node --experimental-strip-types --test excel/tests/*.test.ts
```

### Example program

[The Node example](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/excel/examples/example.ts) loads the module named by its first argument and prints the table of the quick start:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_fluid_twophase_wasm.wasm
```

The Node example models the short range deliberately to exercise the wrapper's argument-count error.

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Boiling, condensation, critical flow and fittings

### `thom_void_fraction`

`FLUIDTWOPHASE.THOM_VOID_FRACTION` takes `x gamma` in the Rust order. SI units and domains appear in the function help; results use f64.

### `thom_boiling_superheat`

`FLUIDTWOPHASE.THOM_BOILING_SUPERHEAT` takes `heat_flux pressure` in the Rust order. SI units and domains appear in the function help; results use f64.

### `cooper_pool_boiling_htc`

`FLUIDTWOPHASE.COOPER_POOL_BOILING_HTC` takes `p_r roughness_um molar_mass heat_flux` in the Rust order. SI units and domains appear in the function help; results use f64.

### `chen_enhancement_factor`

`FLUIDTWOPHASE.CHEN_ENHANCEMENT_FACTOR` takes `x_tt` in the Rust order. SI units and domains appear in the function help; results use f64.

### `chen_suppression_factor`

`FLUIDTWOPHASE.CHEN_SUPPRESSION_FACTOR` takes `re_tp` in the Rust order. SI units and domains appear in the function help; results use f64.

### `nusselt_vertical_condensation_htc`

`FLUIDTWOPHASE.NUSSELT_VERTICAL_CONDENSATION_HTC` takes `rho_liquid rho_gas mu_liquid k_liquid h_fg g length delta_t` in the Rust order. SI units and domains appear in the function help; results use f64.

### `shah_condensation_htc`

`FLUIDTWOPHASE.SHAH_CONDENSATION_HTC` takes `h_liquid x p_r` in the Rust order. SI units and domains appear in the function help; results use f64.

### `critical_pressure_ratio_leung`

`FLUIDTWOPHASE.CRITICAL_PRESSURE_RATIO_LEUNG` takes `w` in the Rust order. SI units and domains appear in the function help; results use f64.

### `critical_mass_flux_leung`

`FLUIDTWOPHASE.CRITICAL_MASS_FLUX_LEUNG` takes `w p0 rho0` in the Rust order. SI units and domains appear in the function help; results use f64.

### `critical_slip_ratio_fauske`

`FLUIDTWOPHASE.CRITICAL_SLIP_RATIO_FAUSKE` takes `rho_liquid rho_gas` in the Rust order. SI units and domains appear in the function help; results use f64.

### `critical_slip_ratio_moody`

`FLUIDTWOPHASE.CRITICAL_SLIP_RATIO_MOODY` takes `rho_liquid rho_gas` in the Rust order. SI units and domains appear in the function help; results use f64.

### `fitting_multiplier_homogeneous`

`FLUIDTWOPHASE.FITTING_MULTIPLIER_HOMOGENEOUS` takes `x rho_liquid rho_gas` in the Rust order. SI units and domains appear in the function help; results use f64.

### `fitting_multiplier_chisholm`

`FLUIDTWOPHASE.FITTING_MULTIPLIER_CHISHOLM` takes `x rho_liquid rho_gas b` in the Rust order. SI units and domains appear in the function help; results use f64.
