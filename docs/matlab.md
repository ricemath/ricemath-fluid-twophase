# ricemath-fluid-twophase, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#vb)

This library does calculations for a gas and a liquid that flow together in a pipe. Steam and water in a boiler tube are one example. Air and water in a pipe are another. Engineers must know how much of the pipe the gas fills, how fast each part moves, and how much pressure the flow loses. These numbers decide the size of pumps and pipes. You give the library the density and viscosity of each part and a few facts about the flow. It gives you a number, or an error that names the input that is wrong. For example: 1 percent of the mass of a flow of water and air is air. You ask how much of the pipe cross-section the air fills. The library answers 0.91. So the air fills 91 percent of the pipe, although it is only 1 percent of the mass.

## Words to know

- **Two-phase flow:** a flow in which a gas and a liquid move together.
- **Phase:** one of the two parts. It is the liquid or the gas.
- **Quality (`x`):** the share of the mass flow that is gas. It goes from 0 (all liquid) to 1 (all gas).
- **Void fraction (`alpha`):** the share of the pipe cross-section that the gas fills.
- **Slip ratio:** the gas speed divided by the liquid speed. A value of 1 means that both move at the same speed.
- **Homogeneous model:** a model that treats the mixture as one fluid with one speed.
- **Separated-flow model:** a model in which each phase has its own speed.
- **Mass flux:** the mass that flows each second through one square metre of the pipe cross-section. The unit is kg/(m² s).
- **Superficial velocity:** the speed that one phase would have if it filled the whole pipe alone.
- **Drift-flux model:** a model in which the gas moves with the average flow and also rises through the liquid, because it is light.
- **Pressure gradient:** the pressure loss for each metre of pipe. The unit is Pa/m.
- **Multiplier:** a number that says how many times the pressure loss of the two-phase flow is bigger than the loss of one phase alone.
- **Martinelli parameter:** a number that compares the liquid and the gas in the Lockhart-Martinelli method.
- **Density:** the mass of one cubic metre of a fluid. The unit is kg/m³.
- **Dynamic viscosity:** how much a fluid resists flowing. The unit is Pa s.
- **Surface tension:** the force along the surface of a liquid. The unit is N/m.
- **Enthalpy:** the heat content of one kilogram of fluid. The unit is J/kg.
- **Froude number:** a number that compares the push of the flow to gravity.
- **Weber number:** a number that compares the push of the flow to surface tension.
- **Error:** every function gives an array or throws an error. `ricemath:fluidtwophase:invalid_input` names an input that is wrong. `ricemath:fluidtwophase:no_value` means that the inputs are good, but the result has no finite value.

## Install

The MATLAB and Octave package is in this repository. It is in no package registry. You build it from a checkout.

- **Supported:** Octave 8 or newer with `mkoctfile`, on Linux. MATLAB R2018a or newer on Linux, with a C compiler that MATLAB supports. The build also needs Rust and `cargo`. Other platforms need a new build, because the package holds a binary for one platform and one Octave version.
- **Octave:** run these commands from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-twophase-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidtwophase_mex.mex
```

- **MATLAB:** build the C library as above. Then run this command from the repository root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_fluid_twophase_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_fluidtwophase_mex');
```

- **Import line:** add the folders to the path. Use absolute paths, so that a change of the current folder is safe. Then call each function with the prefix `ricemath.fluidtwophase.`:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
```

- **Octave package (optional):** in a fresh Octave session, make and install a package:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'pkg'));
archive = build_pkg(tempname(), ...
                    fullfile(root, 'target', 'matlab', 'ricemath_fluidtwophase_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-fluidtwophase');
```

  `build_pkg` needs Python 3 to make the archive `ricemath-fluidtwophase-0.1.2.tar.gz`. The installed package does not need Python. MATLAB does not use the Octave package.

## Quick start

This program gets four results. The phase values are examples. They are not a fluid property database. The script is [matlab/examples/example.m](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/matlab/examples/example.m).

```matlab
% EXAMPLE Compute flow quantities from illustrative SI phase properties.
% Copyright (c) 2026 Kevin J. Rice
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
alpha = ricemath.fluidtwophase.homogeneous_void_fraction(0.01, phases);
fprintf('homogeneous_void_fraction: %.12g\n', alpha);
zivi = ricemath.fluidtwophase.zivi_void_fraction(0.01, phases);
fprintf('zivi_void_fraction: %.12g\n', zivi);
gradient = ricemath.fluidtwophase.friction_gradient(0.02, 100, 0.05, 1000);
fprintf('friction_gradient: %.12g Pa/m\n', gradient);
velocity = ricemath.fluidtwophase.superficial_gas_velocity(0.01, phases, 100);
fprintf('superficial_gas_velocity: %.12g m/s\n', velocity);
[value, err] = ricemath.fluidtwophase.homogeneous_void_fraction(-1, phases);
fprintf('invalid x: code=%.12g name=%s field=%s reason=%s\n', ...
        err.status, err.kind_name, err.field, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
homogeneous_void_fraction: 0.90991810737
zivi_void_fraction: 0.502512562814
friction_gradient: 2 Pa/m
superficial_gas_velocity: 1 m/s
invalid x: code=257 name=invalid_input field=x reason=outside its interval
```

The last two lines of the script show an error. With two outputs, an error does not stop the program. With one output, it throws an error that you can catch:

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
try
    ricemath.fluidtwophase.homogeneous_void_fraction(-1, phases);
catch err
    fprintf('%s\n', err.identifier);
end
```

```text
ricemath:fluidtwophase:invalid_input
```

## Functions

Every call uses the namespace `ricemath.fluidtwophase`. In the examples, the call `ricemath.fluidtwophase.<name>` is the full name. The index below links each name to its section.

| Function | What it returns |
|---|---|
| [`acceleration_pressure_change`](#acceleration-pressure-change) | Pa numeric array |
| [`armand_void_fraction`](#armand-void-fraction) | unitless numeric array |
| [`baroczy_void_fraction`](#baroczy-void-fraction) | unitless numeric array |
| [`chisholm_b_coefficient`](#chisholm-b-coefficient) | unitless numeric array |
| [`chisholm_b_gradient`](#chisholm-b-gradient) | Pa/m numeric array |
| [`chisholm_b_multiplier`](#chisholm-b-multiplier) | unitless numeric array |
| [`chisholm_gas_multiplier`](#chisholm-gas-multiplier) | unitless numeric array |
| [`chisholm_liquid_multiplier`](#chisholm-liquid-multiplier) | unitless numeric array |
| [`chisholm_void_fraction`](#chisholm-void-fraction) | unitless numeric array |
| [`dix_void_fraction`](#dix-void-fraction) | unitless numeric array |
| [`drift_flux_quality`](#drift-flux-quality) | unitless numeric array |
| [`drift_flux_void_fraction`](#drift-flux-void-fraction) | unitless numeric array |
| [`equilibrium_quality`](#equilibrium-quality) | unitless numeric array |
| [`fauske_void_fraction`](#fauske-void-fraction) | unitless numeric array |
| [`friction_gradient`](#friction-gradient) | Pa/m numeric array |
| [`friedel_multiplier`](#friedel-multiplier) | unitless numeric array |
| [`gas_velocity`](#gas-velocity) | m/s numeric array |
| [`gregory_scott_void_fraction`](#gregory-scott-void-fraction) | unitless numeric array |
| [`gronnerud_gradient`](#gronnerud-gradient) | Pa/m numeric array |
| [`gronnerud_multiplier`](#gronnerud-multiplier) | unitless numeric array |
| [`homogeneous_acceleration_pressure_change`](#homogeneous-acceleration-pressure-change) | Pa numeric array |
| [`homogeneous_density`](#homogeneous-density) | kg/m^3 numeric array |
| [`homogeneous_void_fraction`](#homogeneous-void-fraction) | unitless numeric array |
| [`huq_loth_void_fraction`](#huq-loth-void-fraction) | unitless numeric array |
| [`hydrostatic_gradient`](#hydrostatic-gradient) | Pa/m numeric array |
| [`liquid_velocity`](#liquid-velocity) | m/s numeric array |
| [`lockhart_martinelli_gradient`](#lockhart-martinelli-gradient) | Pa/m numeric array |
| [`lockhart_martinelli_void_fraction`](#lockhart-martinelli-void-fraction) | unitless numeric array |
| [`lockhart_martinelli_xtt`](#lockhart-martinelli-xtt) | unitless numeric array |
| [`martinelli_parameter`](#martinelli-parameter) | unitless numeric array |
| [`mcadams_viscosity`](#mcadams-viscosity) | Pa s numeric array |
| [`momentum_density`](#momentum-density) | kg/m^3 numeric array |
| [`muller_steinhagen_heck_gradient`](#muller-steinhagen-heck-gradient) | Pa/m numeric array |
| [`nicklin_wilkes_davidson_void_fraction`](#nicklin-wilkes-davidson-void-fraction) | unitless numeric array |
| [`phases_new`](#phases-new) | phase struct (kg/m^3, Pa s) |
| [`rouhani_axelsson_2_void_fraction`](#rouhani-axelsson-2-void-fraction) | unitless numeric array |
| [`rouhani_axelsson_void_fraction`](#rouhani-axelsson-void-fraction) | unitless numeric array |
| [`slip_quality`](#slip-quality) | unitless numeric array |
| [`slip_ratio`](#slip-ratio) | unitless numeric array |
| [`slip_void_fraction`](#slip-void-fraction) | unitless numeric array |
| [`smith_void_fraction`](#smith-void-fraction) | unitless numeric array |
| [`superficial_gas_velocity`](#superficial-gas-velocity) | m/s numeric array |
| [`superficial_liquid_velocity`](#superficial-liquid-velocity) | m/s numeric array |
| [`total_superficial_velocity`](#total-superficial-velocity) | m/s numeric array |
| [`two_phase_froude_number`](#two-phase-froude-number) | unitless numeric array |
| [`two_phase_weber_number`](#two-phase-weber-number) | unitless numeric array |
| [`void_weighted_density`](#void-weighted-density) | kg/m^3 numeric array |
| [`zivi_void_fraction`](#zivi-void-fraction) | unitless numeric array |
| [`functions`](#functions) | Cell array of the function names |
| [`version`](#version) | Version text |

### `acceleration_pressure_change`

**In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

- **Call:** `result = ricemath.fluidtwophase.acceleration_pressure_change(mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `x_in` | `double` or `single` array, real, full | none | the quality at the inlet | From 0 to 1, both included |
| `alpha_in` | `double` or `single` array, real, full | none | the void fraction at the inlet | More than 0 and less than 1 |
| `phases_in` | struct from `phases_new` | kg/m³ and Pa s | the phase properties at the inlet | each field is a positive, finite array |
| `x_out` | `double` or `single` array, real, full | none | the quality at the outlet | From 0 to 1, both included |
| `alpha_out` | `double` or `single` array, real, full | none | the void fraction at the outlet | More than 0 and less than 1 |
| `phases_out` | struct from `phases_new` | kg/m³ and Pa s | the phase properties at the outlet | each field is a positive, finite array |

- **Result:** The pressure change, in Pa. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.acceleration_pressure_change(100, 0.1, 0.4, phases, 0.3, 0.6, phases);
fprintf('%.12g\n', result);
```

```text
1248.75
```

- **Method:** It takes the change of the momentum flux between the outlet and the inlet.

### `armand_void_fraction`

**In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

- **Call:** `result = ricemath.fluidtwophase.armand_void_fraction(x, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.armand_void_fraction(0.1, phases);
fprintf('%.12g\n', result);
```

```text
0.82556987116
```

- **Method:** It multiplies the homogeneous void fraction by 0.833.

### `baroczy_void_fraction`

**In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

- **Call:** `result = ricemath.fluidtwophase.baroczy_void_fraction(x, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type, for example at quality 0 (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.baroczy_void_fraction(0.1, phases);
fprintf('%.12g\n', result);
```

```text
0.905972581798
```

- **Method:** It uses the power-law formula of Baroczy.

### `chisholm_b_coefficient`

**In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

- **Call:** `result = ricemath.fluidtwophase.chisholm_b_coefficient(gamma, mass_flux)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `double` or `single` array, real, full | none | the square root of the gas-only gradient divided by the square root of the liquid-only gradient | More than 0 |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |

- **Result:** The coefficient B, no unit. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
result = ricemath.fluidtwophase.chisholm_b_coefficient(10, 100);
fprintf('%.12g\n', result);
```

```text
5.2
```

- **Method:** It picks a formula from ranges of `gamma` and of the mass flux.

### `chisholm_b_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

- **Call:** `result = ricemath.fluidtwophase.chisholm_b_gradient(x, dp_liquid_only, dp_gas_only, mass_flux)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `dp_liquid_only` | `double` or `single` array, real, full | Pa/m | the friction pressure gradient when all the flow is liquid | More than 0 |
| `dp_gas_only` | `double` or `single` array, real, full | the same unit | the friction pressure gradient when all the flow is gas | More than 0 |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |

- **Result:** The two-phase friction pressure gradient, in the unit of the inputs. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
result = ricemath.fluidtwophase.chisholm_b_gradient(0.1, 100, 50, 100);
fprintf('%.12g\n', result);
```

```text
69.9249369511
```

- **Method:** It multiplies the liquid-only gradient by the Chisholm B multiplier.

### `chisholm_b_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

- **Call:** `result = ricemath.fluidtwophase.chisholm_b_multiplier(x, dp_liquid_only, dp_gas_only, mass_flux)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `dp_liquid_only` | `double` or `single` array, real, full | Pa/m | the friction pressure gradient when all the flow is liquid | More than 0 |
| `dp_gas_only` | `double` or `single` array, real, full | the same unit | the friction pressure gradient when all the flow is gas | More than 0 |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |

- **Result:** The multiplier, no unit. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
result = ricemath.fluidtwophase.chisholm_b_multiplier(0.1, 100, 50, 100);
fprintf('%.12g\n', result);
```

```text
0.699249369511
```

- **Method:** It uses the B method of Chisholm with an exponent of 0.25.

### `chisholm_gas_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

- **Call:** `result = ricemath.fluidtwophase.chisholm_gas_multiplier(martinelli, c)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `martinelli` | `double` or `single` array, real, full | none | the Martinelli parameter | 0 or more |
| `c` | `double` or `single` array, real, full | none | the Chisholm constant | 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV` |

- **Result:** The gas multiplier, no unit. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
result = ricemath.fluidtwophase.chisholm_gas_multiplier(1.5, 20);
fprintf('%.12g\n', result);
```

```text
33.25
```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `chisholm_liquid_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

- **Call:** `result = ricemath.fluidtwophase.chisholm_liquid_multiplier(martinelli, c)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `martinelli` | `double` or `single` array, real, full | none | the Martinelli parameter | More than 0 |
| `c` | `double` or `single` array, real, full | none | the Chisholm constant | 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5) |

- **Result:** The liquid multiplier, no unit. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
result = ricemath.fluidtwophase.chisholm_liquid_multiplier(1.5, 20);
fprintf('%.12g\n', result);
```

```text
14.7777777778
```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `chisholm_void_fraction`

**In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

- **Call:** `result = ricemath.fluidtwophase.chisholm_void_fraction(x, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.chisholm_void_fraction(0.1, phases);
fprintf('%.12g\n', result);
```

```text
0.917091201856
```

- **Method:** It uses the slip ratio of Chisholm, which depends on the quality and the density ratio.

### `dix_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

- **Call:** `result = ricemath.fluidtwophase.dix_void_fraction(x, phases, sigma, mass_flux, g)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `sigma` | `double` or `single` array, real, full | N/m | the surface tension of the liquid | More than 0 |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `g` | `double` or `single` array, real, full | m/s² | the acceleration of gravity | More than 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.dix_void_fraction(0.1, phases, 0.07, 100, 9.81);
fprintf('%.12g\n', result);
```

```text
0.876214877807
```

- **Method:** It uses the drift-flux relation of Dix.

### `drift_flux_quality`

**In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

- **Call:** `result = ricemath.fluidtwophase.drift_flux_quality(alpha, phases, mass_flux, c0, drift_velocity)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` or `single` array, real, full | none | the void fraction | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `c0` | `double` or `single` array, real, full | none | the distribution parameter | 1 or more |
| `drift_velocity` | `double` or `single` array, real, full | m/s | the speed at which the gas rises through the liquid | 0 or more |

- **Result:** The quality, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). No quality gives that void fraction, or the quality would be more than 1 (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.drift_flux_quality(0.5, phases, 100, 1.2, 0.2);
fprintf('%.12g\n', result);
```

```text
0.00399400898652
```

- **Method:** It solves the drift-flux relation for the quality.

### `drift_flux_void_fraction`

**In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

- **Call:** `result = ricemath.fluidtwophase.drift_flux_void_fraction(x, phases, mass_flux, c0, drift_velocity)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `c0` | `double` or `single` array, real, full | none | the distribution parameter | It tells how the gas spreads over the cross-section. No unit. 1 or more |
| `drift_velocity` | `double` or `single` array, real, full | m/s | the speed at which the gas rises through the liquid | 0 or more |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.drift_flux_void_fraction(0.1, phases, 100, 1.2, 0.2);
fprintf('%.12g\n', result);
```

```text
0.812479688008
```

- **Method:** It uses the drift-flux relation of Zuber and Findlay.

### `equilibrium_quality`

**In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

- **Call:** `result = ricemath.fluidtwophase.equilibrium_quality(enthalpy, h_liquid, h_gas)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | `double` or `single` array, real, full | J/kg | the enthalpy of the mixture | Any finite number |
| `h_liquid` | `double` or `single` array, real, full | J/kg | the enthalpy of the liquid | Any finite number |
| `h_gas` | `double` or `single` array, real, full | J/kg | the enthalpy of the gas | It must be more than `h_liquid` |

- **Result:** The quality, no unit. It is not limited to the range 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite (`ricemath:fluidtwophase:invalid_input`). `h_gas` is not more than `h_liquid`, or the result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
result = ricemath.fluidtwophase.equilibrium_quality(1.2e6, 1e6, 2.7e6);
fprintf('%.12g\n', result);
```

```text
0.117647058824
```

- **Method:** It places the enthalpy between the liquid value and the gas value.

### `fauske_void_fraction`

**In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

- **Call:** `result = ricemath.fluidtwophase.fauske_void_fraction(x, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.fauske_void_fraction(0.1, phases);
fprintf('%.12g\n', result);
```

```text
0.778449413041
```

- **Method:** It uses the slip ratio of Fauske, the square root of the density ratio.

### `friction_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

- **Call:** `result = ricemath.fluidtwophase.friction_gradient(darcy_f, mass_flux, diameter, density)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `darcy_f` | `double` or `single` array, real, full | none | the Darcy friction factor | More than 0 |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the mass flow for each unit of pipe cross-section | 0 or more |
| `diameter` | `double` or `single` array, real, full | m | the inside diameter of the pipe | More than 0 |
| `density` | `double` or `single` array, real, full | kg/m³ | the density of the fluid | More than 0 |

- **Result:** The friction pressure gradient, in Pa/m. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
result = ricemath.fluidtwophase.friction_gradient(0.02, 100, 0.05, 500);
fprintf('%.12g\n', result);
```

```text
4
```

- **Method:** It uses the Darcy-Weisbach equation.

### `friedel_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

- **Call:** `result = ricemath.fluidtwophase.friedel_multiplier(x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `sigma` | `double` or `single` array, real, full | N/m | the surface tension of the liquid | More than 0 |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `diameter` | `double` or `single` array, real, full | m | the inside diameter of the pipe | More than 0 |
| `f_liquid_only` | `double` or `single` array, real, full | none | the friction factor when all the flow is liquid | More than 0 |
| `f_gas_only` | `double` or `single` array, real, full | none | the friction factor when all the flow is gas | More than 0. Use the same type of factor (Darcy or Fanning) as for the liquid |
| `g` | `double` or `single` array, real, full | m/s² | the acceleration of gravity | More than 0 |

- **Result:** The multiplier, no unit. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.friedel_multiplier(0.1, phases, 0.07, 100, 0.05, 0.02, 0.03, 9.81);
fprintf('%.12g\n', result);
```

```text
88.7468175001
```

- **Method:** It uses the correlation of Friedel.

### `gas_velocity`

**In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

- **Call:** `result = ricemath.fluidtwophase.gas_velocity(x, alpha, phases, mass_flux)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `alpha` | `double` or `single` array, real, full | none | the void fraction | More than 0 and less than 1 |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** The gas speed, in m/s. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.gas_velocity(0.1, 0.5, phases, 100);
fprintf('%.12g\n', result);
```

```text
20
```

- **Method:** It divides the gas mass flux by the gas density and by the area share of the gas.

### `gregory_scott_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

- **Call:** `result = ricemath.fluidtwophase.gregory_scott_void_fraction(x, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.gregory_scott_void_fraction(0.1, phases);
fprintf('%.12g\n', result);
```

```text
0.83284056933
```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.19 and no drift.

### `gronnerud_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

- **Call:** `result = ricemath.fluidtwophase.gronnerud_gradient(x, phases, dp_liquid_only, mass_flux, diameter, g)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `dp_liquid_only` | `double` or `single` array, real, full | Pa/m | the friction pressure gradient when all the flow is liquid | 0 or more |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `diameter` | `double` or `single` array, real, full | m | the inside diameter of the pipe | More than 0 |
| `g` | `double` or `single` array, real, full | m/s² | the acceleration of gravity | More than 0 |

- **Result:** The two-phase friction pressure gradient, in the unit of `dp_liquid_only`. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.gronnerud_gradient(0.1, phases, 100, 100, 0.05, 9.81);
fprintf('%.12g\n', result);
```

```text
2131.34048413
```

- **Method:** It multiplies the liquid-only gradient by the Gronnerud multiplier.

### `gronnerud_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

- **Call:** `result = ricemath.fluidtwophase.gronnerud_multiplier(x, phases, mass_flux, diameter, g)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `diameter` | `double` or `single` array, real, full | m | the inside diameter of the pipe | More than 0 |
| `g` | `double` or `single` array, real, full | m/s² | the acceleration of gravity | More than 0 |

- **Result:** The multiplier, no unit. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.gronnerud_multiplier(0.1, phases, 100, 0.05, 9.81);
fprintf('%.12g\n', result);
```

```text
21.3134048413
```

- **Method:** It uses the correlation of Gronnerud. The function does not check the range of the source data.

### `homogeneous_acceleration_pressure_change`

**In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

- **Call:** `result = ricemath.fluidtwophase.homogeneous_acceleration_pressure_change(mass_flux, x_in, phases_in, x_out, phases_out)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `x_in` | `double` or `single` array, real, full | none | the quality at the inlet | From 0 to 1, both included |
| `phases_in` | struct from `phases_new` | kg/m³ and Pa s | the phase properties at the inlet | each field is a positive, finite array |
| `x_out` | `double` or `single` array, real, full | none | the quality at the outlet | From 0 to 1, both included |
| `phases_out` | struct from `phases_new` | kg/m³ and Pa s | the phase properties at the outlet | each field is a positive, finite array |

- **Result:** The pressure change, in Pa. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.homogeneous_acceleration_pressure_change(100, 0.1, phases, 0.3, phases);
fprintf('%.12g\n', result);
```

```text
1998
```

- **Method:** It takes the change of the momentum flux with the homogeneous density.

### `homogeneous_density`

**In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

- **Call:** `result = ricemath.fluidtwophase.homogeneous_density(x, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The mixture density, in the density unit of `phases` (for example kg/m³). It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.homogeneous_density(0.1, phases);
fprintf('%.12g\n', result);
```

```text
9.91080277502
```

- **Method:** It adds the volume of the gas and the volume of the liquid for one kilogram of mixture.

### `homogeneous_void_fraction`

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

- **Call:** `result = ricemath.fluidtwophase.homogeneous_void_fraction(x, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.homogeneous_void_fraction(0.1, phases);
fprintf('%.12g\n', result);
```

```text
0.991080277502
```

- **Method:** It is the slip formula with a slip ratio of 1.

### `huq_loth_void_fraction`

**In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

- **Call:** `result = ricemath.fluidtwophase.huq_loth_void_fraction(x, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.huq_loth_void_fraction(0.1, phases);
fprintf('%.12g\n', result);
```

```text
0.918142642213
```

- **Method:** It uses the formula of Huq and Loth.

### `hydrostatic_gradient`

**In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

- **Call:** `result = ricemath.fluidtwophase.hydrostatic_gradient(alpha, phases, g, sin_angle)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` or `single` array, real, full | none | the void fraction | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `g` | `double` or `single` array, real, full | m/s² | the acceleration of gravity | More than 0 |
| `sin_angle` | `double` or `single` array, real, full | none | the sine of the angle of the pipe above horizontal | From -1 (straight down) to 1 (straight up) |

- **Result:** The pressure gradient, in Pa/m. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.hydrostatic_gradient(0.5, phases, 9.81, 0.5);
fprintf('%.12g\n', result);
```

```text
2454.9525
```

- **Method:** It multiplies the mixture density by gravity and by the sine of the angle.

### `liquid_velocity`

**In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

- **Call:** `result = ricemath.fluidtwophase.liquid_velocity(x, alpha, phases, mass_flux)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `alpha` | `double` or `single` array, real, full | none | the void fraction | More than 0 and less than 1 |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** The liquid speed, in m/s. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.liquid_velocity(0.1, 0.5, phases, 100);
fprintf('%.12g\n', result);
```

```text
0.18
```

- **Method:** It divides the liquid mass flux by the liquid density and by the area share of the liquid.

### `lockhart_martinelli_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

- **Call:** `result = ricemath.fluidtwophase.lockhart_martinelli_gradient(dp_liquid, dp_gas, c)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp_liquid` | `double` or `single` array, real, full | Pa/m | the friction pressure gradient of the liquid alone | 0 or more |
| `dp_gas` | `double` or `single` array, real, full | the same unit | the friction pressure gradient of the gas alone | 0 or more |
| `c` | `double` or `single` array, real, full | none | the Chisholm constant | 0 or more |

- **Result:** The two-phase friction pressure gradient, in the unit of the inputs. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
result = ricemath.fluidtwophase.lockhart_martinelli_gradient(100, 50, 20);
fprintf('%.12g\n', result);
```

```text
1564.21356237
```

- **Method:** It uses the Lockhart-Martinelli method with the constant of Chisholm.

### `lockhart_martinelli_void_fraction`

**In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

- **Call:** `result = ricemath.fluidtwophase.lockhart_martinelli_void_fraction(x, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type, for example at quality 0 (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.lockhart_martinelli_void_fraction(0.1, phases);
fprintf('%.12g\n', result);
```

```text
0.880189427704
```

- **Method:** It uses a power-law fit of the Lockhart-Martinelli parameter.

### `lockhart_martinelli_xtt`

**In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

- **Call:** `result = ricemath.fluidtwophase.lockhart_martinelli_xtt(x, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | More than 0 and not more than 1 |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The Lockhart-Martinelli parameter `Xtt`, no unit. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The quality is 0, or the result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.lockhart_martinelli_xtt(0.1, phases);
fprintf('%.12g\n', result);
```

```text
0.362091440391
```

- **Method:** It uses the power-law form of Lockhart and Martinelli for turbulent liquid and turbulent gas.

### `martinelli_parameter`

**In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

- **Call:** `result = ricemath.fluidtwophase.martinelli_parameter(dp_liquid, dp_gas)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp_liquid` | `double` or `single` array, real, full | Pa/m | the friction pressure gradient of the liquid alone | 0 or more |
| `dp_gas` | `double` or `single` array, real, full | the same unit | the friction pressure gradient of the gas alone | More than 0 |

- **Result:** The Martinelli parameter, no unit. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
result = ricemath.fluidtwophase.martinelli_parameter(100, 50);
fprintf('%.12g\n', result);
```

```text
1.41421356237
```

- **Method:** It divides the square root of the liquid gradient by the square root of the gas gradient.

### `mcadams_viscosity`

**In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

- **Call:** `result = ricemath.fluidtwophase.mcadams_viscosity(x, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The mixture viscosity, in the viscosity unit of `phases` (for example Pa s). It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.mcadams_viscosity(0.1, phases);
fprintf('%.12g\n', result);
```

```text
9.17431192661e-05
```

- **Method:** It uses the average of McAdams, which weights the viscosities by the mass shares.

### `momentum_density`

**In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

- **Call:** `result = ricemath.fluidtwophase.momentum_density(x, alpha, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `alpha` | `double` or `single` array, real, full | none | the void fraction | More than 0 and less than 1 |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The density, in the density unit of `phases`. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.momentum_density(0.1, 0.5, phases);
fprintf('%.12g\n', result);
```

```text
46.2534690102
```

- **Method:** It uses the momentum balance of the separated-flow model.

### `muller_steinhagen_heck_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

- **Call:** `result = ricemath.fluidtwophase.muller_steinhagen_heck_gradient(x, dp_liquid_only, dp_gas_only)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `dp_liquid_only` | `double` or `single` array, real, full | Pa/m | the friction pressure gradient when all the flow is liquid | 0 or more |
| `dp_gas_only` | `double` or `single` array, real, full | the same unit | the friction pressure gradient when all the flow is gas | 0 or more |

- **Result:** The two-phase friction pressure gradient, in the unit of the inputs. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
result = ricemath.fluidtwophase.muller_steinhagen_heck_gradient(0.1, 100, 50);
fprintf('%.12g\n', result);
```

```text
86.9440446145
```

- **Method:** It uses the interpolation of Muller-Steinhagen and Heck.

### `nicklin_wilkes_davidson_void_fraction`

**In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

- **Call:** `result = ricemath.fluidtwophase.nicklin_wilkes_davidson_void_fraction(x, phases, mass_flux, diameter, g)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `diameter` | `double` or `single` array, real, full | m | the inside diameter of the pipe | More than 0 |
| `g` | `double` or `single` array, real, full | m/s² | the acceleration of gravity | More than 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.nicklin_wilkes_davidson_void_fraction(0.1, phases, 100, 0.05, 9.81);
fprintf('%.12g\n', result);
```

```text
0.809511765306
```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.2 and a drift speed that comes from the pipe diameter.

### `phases_new`

**In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.

- **Call:** `result = ricemath.fluidtwophase.phases_new(rho_liquid, rho_gas, mu_liquid, mu_gas)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rho_liquid` | `double` or `single` array, real, full | kg/m³ | the density of the liquid | More than 0 |
| `rho_gas` | `double` or `single` array, real, full | kg/m³ | the density of the gas | More than 0 and less than `rho_liquid` |
| `mu_liquid` | `double` or `single` array, real, full | Pa s | the dynamic viscosity of the liquid | More than 0 |
| `mu_gas` | `double` or `single` array, real, full | Pa s | the dynamic viscosity of the gas | More than 0 and not more than `mu_liquid` |

- **Result:** a struct with the fields `rho_liquid` (kg/m³), `rho_gas` (kg/m³), `mu_liquid` (Pa s) and `mu_gas` (Pa s). Each field has the broadcast shape of the inputs.
- **Errors:** A number is not finite or is 0 or less (`ricemath:fluidtwophase:invalid_input`). The gas density is not less than the liquid density. The gas viscosity is more than the liquid viscosity. Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
fprintf('%.12g %.12g %.12g %.12g\n', phases.rho_liquid, phases.rho_gas, ...
        phases.mu_liquid, phases.mu_gas);
```

```text
1000 1 0.001 1e-05
```

- **Method:** It checks each number and stores it without change.

### `rouhani_axelsson_2_void_fraction`

**In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

- **Call:** `result = ricemath.fluidtwophase.rouhani_axelsson_2_void_fraction(x, phases, sigma, mass_flux, diameter, g)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `sigma` | `double` or `single` array, real, full | N/m | the surface tension of the liquid | More than 0 |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `diameter` | `double` or `single` array, real, full | m | the inside diameter of the pipe | More than 0 |
| `g` | `double` or `single` array, real, full | m/s² | the acceleration of gravity | More than 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.rouhani_axelsson_2_void_fraction(0.1, phases, 0.07, 100, 0.05, 9.81);
fprintf('%.12g\n', result);
```

```text
0.663644347158
```

- **Method:** It uses the drift-flux relation of Rouhani and Axelsson, form II.

### `rouhani_axelsson_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

- **Call:** `result = ricemath.fluidtwophase.rouhani_axelsson_void_fraction(x, phases, sigma, mass_flux, g)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `sigma` | `double` or `single` array, real, full | N/m | the surface tension of the liquid | More than 0 |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
| `g` | `double` or `single` array, real, full | m/s² | the acceleration of gravity | More than 0 (9.81 on Earth) |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.rouhani_axelsson_void_fraction(0.1, phases, 0.07, 100, 9.81);
fprintf('%.12g\n', result);
```

```text
0.880933627765
```

- **Method:** It uses the drift-flux relation with the spread and the drift speed of Rouhani and Axelsson, in the form of Steiner.

### `slip_quality`

**In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

- **Call:** `result = ricemath.fluidtwophase.slip_quality(alpha, phases, slip)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` or `single` array, real, full | none | the void fraction | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `slip` | `double` or `single` array, real, full | none | the slip ratio | More than 0 |

- **Result:** The quality, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.slip_quality(0.5, phases, 2);
fprintf('%.12g\n', result);
```

```text
0.00199600798403
```

- **Method:** It solves the slip formula for the quality.

### `slip_ratio`

**In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

- **Call:** `result = ricemath.fluidtwophase.slip_ratio(x, alpha, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | More than 0 and less than 1 |
| `alpha` | `double` or `single` array, real, full | none | the void fraction | More than 0 and less than 1 |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The slip ratio, no unit. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.slip_ratio(0.1, 0.5, phases);
fprintf('%.12g\n', result);
```

```text
111.111111111
```

- **Method:** It compares the mass flows and the areas of the two phases.

### `slip_void_fraction`

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

- **Call:** `result = ricemath.fluidtwophase.slip_void_fraction(x, phases, slip)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `slip` | `double` or `single` array, real, full | none | the slip ratio | More than 0 |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`, with the name of the first bad input). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.slip_void_fraction(0.1, phases, 2);
fprintf('%.12g\n', result);
```

```text
0.98231827112
```

- **Method:** It balances the mass flow of each phase with the area that each phase fills.

### `smith_void_fraction`

**In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

- **Call:** `result = ricemath.fluidtwophase.smith_void_fraction(x, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.smith_void_fraction(0.1, phases);
fprintf('%.12g\n', result);
```

```text
0.923052633028
```

- **Method:** It uses the slip ratio of Smith, with the constant `SMITH_K` (0.4).

### `superficial_gas_velocity`

**In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `result = ricemath.fluidtwophase.superficial_gas_velocity(x, phases, mass_flux)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** The superficial gas velocity, in m/s. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.superficial_gas_velocity(0.1, phases, 100);
fprintf('%.12g\n', result);
```

```text
10
```

- **Method:** It divides the gas mass flux by the gas density.

### `superficial_liquid_velocity`

**In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `result = ricemath.fluidtwophase.superficial_liquid_velocity(x, phases, mass_flux)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** The superficial liquid velocity, in m/s. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.superficial_liquid_velocity(0.1, phases, 100);
fprintf('%.12g\n', result);
```

```text
0.09
```

- **Method:** It divides the liquid mass flux by the liquid density.

### `total_superficial_velocity`

**In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

- **Call:** `result = ricemath.fluidtwophase.total_superficial_velocity(x, phases, mass_flux)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** The total superficial velocity, in m/s. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.total_superficial_velocity(0.1, phases, 100);
fprintf('%.12g\n', result);
```

```text
10.09
```

- **Method:** It adds the two superficial velocities.

### `two_phase_froude_number`

**In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

- **Call:** `result = ricemath.fluidtwophase.two_phase_froude_number(mass_flux, density, diameter, g)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |
| `density` | `double` or `single` array, real, full | kg/m³ | the density of the mixture | More than 0 |
| `diameter` | `double` or `single` array, real, full | m | the inside diameter of the pipe | More than 0 |
| `g` | `double` or `single` array, real, full | m/s² | the acceleration of gravity | More than 0 |

- **Result:** The Froude number, no unit. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
result = ricemath.fluidtwophase.two_phase_froude_number(100, 500, 0.05, 9.81);
fprintf('%.12g\n', result);
```

```text
0.0815494393476
```

- **Method:** It divides the square of the mass flux by gravity, diameter and the square of the density.

### `two_phase_weber_number`

**In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

- **Call:** `result = ricemath.fluidtwophase.two_phase_weber_number(mass_flux, density, diameter, sigma)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mass_flux` | `double` or `single` array, real, full | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |
| `density` | `double` or `single` array, real, full | kg/m³ | the density of the mixture | More than 0 |
| `diameter` | `double` or `single` array, real, full | m | the inside diameter of the pipe | More than 0 |
| `sigma` | `double` or `single` array, real, full | N/m | the surface tension of the liquid | More than 0 |

- **Result:** The Weber number, no unit. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
result = ricemath.fluidtwophase.two_phase_weber_number(100, 500, 0.05, 0.07);
fprintf('%.12g\n', result);
```

```text
14.2857142857
```

- **Method:** It divides the square of the mass flux times the diameter by surface tension and density.

### `void_weighted_density`

**In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

- **Call:** `result = ricemath.fluidtwophase.void_weighted_density(alpha, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` or `single` array, real, full | none | the void fraction | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The density, in the density unit of `phases`. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.void_weighted_density(0.5, phases);
fprintf('%.12g\n', result);
```

```text
500.5
```

- **Method:** It weights the two densities by the area share of each phase.

### `zivi_void_fraction`

**In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

- **Call:** `result = ricemath.fluidtwophase.zivi_void_fraction(x, phases)`. Use `[result, err] = ...` to get the error as a value. Give one `single` input to run the whole call in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array, real, full | none | the quality | From 0 to 1, both included |
| `phases` | struct from `phases_new` | kg/m³ and Pa s | the densities and viscosities of the two phases | each field is a positive, finite array |

- **Result:** The void fraction, no unit, from 0 to 1. It is a `double` array, or a `single` array when any input is `single`. It has the broadcast shape of the inputs.
- **Errors:** An input is not finite or is outside the range above (`ricemath:fluidtwophase:invalid_input`). The result is too big for the number type (`ricemath:fluidtwophase:no_value`). Correct the input that `err.field` names, then call again.
- **Example:**

```matlab
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
result = ricemath.fluidtwophase.zivi_void_fraction(0.1, phases);
fprintf('%.12g\n', result);
```

```text
0.917431192661
```

- **Method:** It uses the slip ratio of Zivi, the cube root of the density ratio.

### `functions`

**In plain words:** Lists the names of the functions that the package offers.

- **Call:** `names = ricemath.fluidtwophase.functions()`
- **Inputs:** none.
- **Result:** a cell array of character vectors, one for each function name.
- **Errors:** none.
- **Example:**

```matlab
names = ricemath.fluidtwophase.functions();
fprintf('%s\n', class(names));
```

```text
cell
```

- **Method:** The gateway returns its own table of bound names.

### `version`

**In plain words:** Tells you the version of the library that the package contains.

- **Call:** `text = ricemath.fluidtwophase.version()`
- **Inputs:** none.
- **Result:** a character vector, for example `0.1.2`.
- **Errors:** none.
- **Example:**

```matlab
fprintf('%s\n', ricemath.fluidtwophase.version());
```

```text
0.1.2
```

- **Method:** It returns the version text of the compiled library.

## Uncertain inputs

A plain call takes numbers and returns a number. It does not change.

A second form takes a number with a measured spread. Give it as a scalar struct with the fields `value` and
`std_dev`. You can mix numbers and structs in one call, in the usual argument order. A plain number counts as exact
(`std_dev` 0). The call returns a struct with `value`, `std_dev`, `gradient` and `unavailable`.

```matlab
% Plain call: one number.
alpha = ricemath.fluidtwophase.thom_void_fraction(0.3, 20);
% Same function name with a measured quality: a struct.
x = struct('value', 0.3, 'std_dev', 0.01);
result = ricemath.fluidtwophase.thom_void_fraction(x, 20);
fprintf('%.6g +/- %.3g\n', result.value, result.std_dev);
```

`result.value` is the plain result. `result.gradient` is a row with the derivative of the result with respect to each
input, in argument order. A phases struct takes a number or a measured struct in each of its four fields.

The inputs are independent. The library does not know if two measured inputs depend on each other. It computes
`std_dev` as the square root of the sum of the squared products of each gradient entry and its input `std_dev`. For
inputs that depend on each other, use `gradient` and your own covariance: the variance is `g * C * g'`, where `g` is
the gradient row and `C` is the covariance matrix of the inputs. A `std_dev` has the unit of its input. For a
temperature, it is a difference.

These inputs give an error with the identifier `ricemath:fluidtwophase:invalid_input`: a struct array, a missing
field, a negative, infinite or NaN `std_dev` (the message names `std_dev`), and a value outside the range of the
function. If a value is within two `std_dev` of a limit, you get the full result and the warning
`ricemath:fluidtwophase:near_limit`. The message names the input. If a step in the formula is too large to
estimate, the result is NaN and `unavailable` holds the reason. If no result is left, the call throws an error.

MATLAB cannot tell a RiceMath `Uncertain` handle that is stored in a plain double from a plain number. Pass a struct
with `value` and `std_dev` for a measured input.

## Errors

- **One output:** `result = ricemath.fluidtwophase.<function>(...)` throws an error when the library reports an error. The identifier is one of `ricemath:fluidtwophase:invalid_input` (an input is wrong), `ricemath:fluidtwophase:no_value` (the inputs are good, but the result has no finite value), `ricemath:fluidtwophase:null_pointer`, `ricemath:fluidtwophase:panic` or `ricemath:fluidtwophase:unknown_error`. The message is the text of the library. Catch it with `try ... catch err`, then read `err.identifier` and `err.message`.
- **Two outputs:** `[result, err] = ricemath.fluidtwophase.<function>(...)` gives `err = []` when the call works. When the library reports an error, `result = []` and `err` is a struct with the fields `status`, `code` (the same as `status`), `kind_name`, `message`, `set`, `field` and `reason`. The field `field` names the bad input.
- **Whole call:** an array call fails as a whole. You get no partial result.
- **Always an error:** an input of the wrong class or of incompatible sizes throws an error in both forms.
- **No memory:** the library keeps no error between calls.

## Number types

- **Accepted:** full, real arrays of class `double` or `single`. A scalar grows to the size of the other inputs. Sizes that differ only where one size is 1 broadcast together. Empty arrays keep their broadcast size.
- **Rejected:** integer, complex and sparse arrays, and logical or character data.
- **Precision:** one `single` input, even a field of a phase struct, makes the whole call run in single precision. Otherwise the call uses `double`. The result has the class that the call used.
- **Single precision:** the library converts `single` inputs before it calls the single-precision code. It does not round a double answer afterwards. The two answers can differ in the last digits.
- **Units:** use one system of units. The functions in this page use SI units: densities in kg/m³, viscosities in Pa s, mass flux in kg/(m² s), diameter in m, surface tension in N/m, gravity in m/s², pressure gradients in Pa/m, pressure change in Pa and enthalpy in J/kg.

## Differences between MATLAB and Octave

- Octave needs the Octave package or the `addpath` lines, and a MEX file that was built with `mkoctfile` for the same Octave version.
- MATLAB needs a MEX file that was built with `mex`. It does not use the Octave package.
- The calls, the inputs and the error identifiers are the same in both programs.

## Accuracy

The results are the same as the results of the Rust library, bit for bit, for both number types. Tests replay every checked case through the MEX file in `double` and in `single`, and they also check the error cases. The Rust results were checked against mpmath at 70 digits and against independent numpy and `fluids` calculations, with 3,578 replays for each number type. The report states the error in units of epsilon (the smallest relative step of the number type) times a scale for each case. The largest error in the report is 7.183 for `double` and 20.86 for `single`. This is not a percentage. It is not a claim about accuracy against measured data. Read the [validation report](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/validation-report.json).

Not in this language: homogeneous_void_fraction_batch, homogeneous_density_batch, mcadams_viscosity_batch, slip_void_fraction_batch, batch_kernel (the batch functions are in the Rust library only).

## Release notes

Newest first. This list holds only what a MATLAB or Octave user can see.

- **Unreleased:** plain-language pages for the library and for every function.
- **0.1.1 (2026-12-12):** the MATLAB and Octave binding is in this repository. Build it from a checkout, as the Install section shows. More functions than in 0.1.0: the correlations of Fauske, Huq and Loth, Baroczy, Gregory and Scott, Nicklin, Wilkes and Davidson, Dix, Rouhani and Axelsson II, the Chisholm B method, Gronnerud, and the acceleration pressure change.
- **0.1.0 (2026-12-08):** first release of the Rust library. The MATLAB and Octave binding did not exist.

The Rust crate `ricemath-fluid-twophase` is on crates.io (0.1.0 and 0.1.1). The MATLAB and Octave package is in no registry. Read the full [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-twophase/issues).

## Technical notes

These notes are for maintainers.

### Status of the binding

The functions in `matlab/` call the Rust C library through one MEX gateway.
They are not published; no File Exchange upload or package distribution is provided.
Octave 8 or newer and `mkoctfile` are required for the checked build below.
The package contains a binary for the platform and Octave ABI used to build it.
Rebuild it for another platform or Octave ABI.

### Build with Octave

Run these commands from the repository root. Rust and the Octave development
headers must be installed. These are the Linux commands used by the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-twophase-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidtwophase_mex.mex
```

For direct use, add absolute paths so that changing the current folder is safe:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
```

To create and install an Octave package instead, use a fresh Octave session:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'pkg'));
archive = build_pkg(tempname(), ...
                    fullfile(root, 'target', 'matlab', 'ricemath_fluidtwophase_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-fluidtwophase');
```

`build_pkg(out_dir, mex_file)` returns the absolute archive path. It stages
`matlab/src`, the generated `+ricemath` namespace, the MEX binary, DESCRIPTION,
an INDEX made from `python3 -I tools/matlab/gen_mex.py --list`, and both licence
files under `out_dir`. Octave also requires COPYING; it contains the MIT licence.
The staging folder is removed on success or failure. The archive is named
`ricemath-fluidtwophase-0.1.2.tar.gz`. Output inside the checkout is rejected.
Python 3 is needed to build the archive, but not to use the installed package.
The metadata follows the installed Octave manual, sections 37.4.1 (DESCRIPTION)
and 37.4.2 (INDEX); `help pkg` documents install, load, prefix and local_list.

### Build with MATLAB

Build the C static library as above, then use this Linux MATLAB command from
the repository root (adjust native linker libraries for other platforms):

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_fluid_twophase_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_fluidtwophase_mex');
```

Use the direct `addpath` commands above. MATLAB does not use the Octave package.
The gate does not run MATLAB: no MATLAB licence is available to the gate.
MATLAB compilation and `checkcode` remain owner steps (D54).

### Bits

Numeric results use the same Rust computation and `libm` as the C API, with
no MATLAB formula implementation. The gate compares result bits for both
precisions against native Rust results for every generated fixture row.
It also checks status codes and C detail fields on errors. `single` inputs
are converted before calling f32; casting an f64 answer afterwards is different.
These checks establish parity with the core, not experimental correlation accuracy.
No published validity ranges are checked; see [PLAN.md](../PLAN.md).

### Lint and tests

Run `tools/gate.sh` from the repository root; success ends with `GATE GREEN`.
It checks generated files with `python3 -I tools/matlab/gen_mex.py --check`,
runs available `mh_style`, `mh_lint` and `mh_metric --ci` over `matlab/`, and
checks the C gateway with the configured compiler, clang-tidy and cppcheck.
It builds the MEX gateway, produces native Rust fixture results, and runs
every `matlab/tests/test_*.m` via `matlab/tests/run_tests.m`.
The replay checks every fixture in both precisions, including bits and errors.

Allowed exceptions require a reason: `% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");`.
No exceptions are needed by the example or package builder.

`test_docs.m` checks the example block against the script and compares captured
output line by line. A changed output line reports its line number. It also
checks that every name from `--list` appears here. `test_pkg.m` builds, installs,
loads and uninstalls the package with a temporary prefix and package list in an
isolated Octave process. It calls the installed gateway without checkout binding
paths. `onCleanup` removes the temporary folders even on failure.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Boiling, condensation, critical flow and fittings

- `thom_void_fraction`: `x, gamma` in Rust order.
- `thom_boiling_superheat`: `heat_flux, pressure` in Rust order.
- `cooper_pool_boiling_htc`: `p_r, roughness_um, molar_mass, heat_flux` in Rust order.
- `chen_enhancement_factor`: `x_tt` in Rust order.
- `chen_suppression_factor`: `re_tp` in Rust order.
- `nusselt_vertical_condensation_htc`: `rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t` in Rust order.
- `shah_condensation_htc`: `h_liquid, x, p_r` in Rust order.
- `critical_pressure_ratio_leung`: `w` in Rust order.
- `critical_mass_flux_leung`: `w, p0, rho0` in Rust order.
- `critical_slip_ratio_fauske`: `rho_liquid, rho_gas` in Rust order.
- `critical_slip_ratio_moody`: `rho_liquid, rho_gas` in Rust order.
- `fitting_multiplier_homogeneous`: `x, rho_liquid, rho_gas` in Rust order.
- `fitting_multiplier_chisholm`: `x, rho_liquid, rho_gas, b` in Rust order.

Each namespace function accepts broadcastable arrays, uses single precision when
any input is single, and supports `[result, err]`. The generated help gives SI units.
