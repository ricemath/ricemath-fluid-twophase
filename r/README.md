# fluidtwophase: two-phase flow in R

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/vb/README.md)

This library does calculations for a gas and a liquid that flow together in a pipe. It tells you how much of the pipe the gas fills, how fast each part moves, and how much pressure the flow loses. You give it the density and viscosity of each part and a few facts about the flow. It gives you a number, or an error that names the input that is wrong.

The source folder of this package is https://github.com/ricemath/ricemath-fluid-twophase/tree/main/r .

## Install

You need R, a C compiler and Rust, on Linux. Get the source of the library, then run these two commands in its top folder:

```sh
cargo build --release -p ricemath-fluid-twophase-capi
LIB="$PWD/target/release"
PKG_CPPFLAGS="-I$PWD/capi/include" \
PKG_LIBS="-L$LIB -Wl,-rpath,$LIB -lricemath_fluid_twophase_capi" \
R CMD INSTALL r
```

## Example

Water and air flow in a pipe. 1 percent of the mass is air. How much of the pipe cross-section does the air fill?

<!-- example -->
```r
library(fluidtwophase)
water_air <- phases(998.2, 1.204, 0.001002, 1.81e-05)
alpha <- homogeneous_void_fraction(0.01, water_air)
cat(sprintf("%.4f\n", alpha))
```

Output:

<!-- output -->
```text
0.8933
```

Each input is one number. Use consistent units, for example SI units.

Each calculation function also takes `single = TRUE`. It then calculates with 32-bit numbers. The constructor `phases` and the two library-information functions do not take this argument.

## Errors

A bad input of a calculation gives an R error of the class `fluidtwophase_error`. Your R session goes on. The error value holds `status`, `field` (the name of the wrong input) and `reason`. The function `phases` only collects the four numbers. They are checked when a calculation uses them.

```r
result <- tryCatch(
  homogeneous_void_fraction(2, water_air),
  fluidtwophase_error = function(e) e
)
fluidtwophase_error_kind(result$status)  # "invalid_input"
result$field                             # "x"
```

The kind `invalid_input` means that an input is outside its range. The kind `no_value` means that the inputs are in range but there is no number to give. A value of the wrong shape, for example two numbers for `x`, is a plain R error. `fluidtwophase_version()` gives the version of the library.

## C number forms

The C functions with endings `_ratio` and `_i64` are left out when their plain C function exists:
the forms of this language come with its own task. Plain and single precision calls remain covered.

## Functions

### `phases`

**In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.

**Inputs:**
- `rho_liquid`: the density of the liquid, in kg/m³. More than 0.
- `rho_gas`: the density of the gas, in kg/m³. More than 0 and less than `rho_liquid`.
- `mu_liquid`: the dynamic viscosity of the liquid, in Pa s. More than 0.
- `mu_gas`: the dynamic viscosity of the gas, in Pa s. More than 0 and not more than `mu_liquid`.

**Result:** A phases value: a named vector with the four numbers.

**It fails when:** A number is not finite or is 0 or less (`invalid_input`). The gas density is not less than the liquid density. The gas viscosity is more than the liquid viscosity.

### `slip_void_fraction`

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`, with the name of the first bad input). The result is too big for the number type (`no_value`).

### `homogeneous_void_fraction`

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `homogeneous_density`

**In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture density, in the density unit of `phases` (for example kg/m³).

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `mcadams_viscosity`

**In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `lockhart_martinelli_xtt`

**In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

**Inputs:**
- `x`: the quality, no unit. More than 0 and not more than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The Lockhart-Martinelli parameter `Xtt`, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The quality is 0, or the result is too big for the number type (`no_value`).

### `zivi_void_fraction`

**In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `chisholm_void_fraction`

**In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `smith_void_fraction`

**In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `armand_void_fraction`

**In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `lockhart_martinelli_void_fraction`

**In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type, for example at quality 0 (`no_value`).

### `fauske_void_fraction`

**In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `huq_loth_void_fraction`

**In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `baroczy_void_fraction`

**In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type, for example at quality 0 (`no_value`).

### `drift_flux_void_fraction`

**In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `rouhani_axelsson_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0 (9.81 on Earth).

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `gregory_scott_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `nicklin_wilkes_davidson_void_fraction`

**In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `dix_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `rouhani_axelsson_2_void_fraction`

**In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `drift_flux_quality`

**In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter, no unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The quality, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). No quality gives that void fraction, or the quality would be more than 1 (`no_value`).

### `total_superficial_velocity`

**In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The total superficial velocity, in m/s.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `superficial_gas_velocity`

**In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial gas velocity, in m/s.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `superficial_liquid_velocity`

**In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial liquid velocity, in m/s.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `equilibrium_quality`

**In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

**Inputs:**
- `enthalpy`: the enthalpy of the mixture, in J/kg. Any finite number.
- `h_liquid`: the enthalpy of the liquid, in J/kg. Any finite number.
- `h_gas`: the enthalpy of the gas, in J/kg. It must be more than `h_liquid`.

**Result:** The quality, no unit. It is not limited to the range 0 to 1.

**It fails when:** An input is not finite (`invalid_input`). `h_gas` is not more than `h_liquid`, or the result is too big for the number type (`no_value`).

### `slip_quality`

**In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The quality, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `slip_ratio`

**In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

**Inputs:**
- `x`: the quality, no unit. More than 0 and less than 1.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The slip ratio, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `friction_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

**Inputs:**
- `darcy_f`: the Darcy friction factor, no unit. More than 0.
- `mass_flux`: the mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `density`: the density of the fluid, in kg/m³. More than 0.

**Result:** The friction pressure gradient, in Pa/m.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `martinelli_parameter`

**In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. More than 0.

**Result:** The Martinelli parameter, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `chisholm_liquid_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. More than 0.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5).

**Result:** The liquid multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `chisholm_gas_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`.

**Result:** The gas multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `lockhart_martinelli_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `chisholm_b_coefficient`

**In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

**Inputs:**
- `gamma`: the square root of the gas-only gradient divided by the square root of the liquid-only gradient, no unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The coefficient B, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `chisholm_b_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `chisholm_b_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `friedel_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `f_liquid_only`: the friction factor when all the flow is liquid, no unit. More than 0.
- `f_gas_only`: the friction factor when all the flow is gas, no unit. More than 0. Use the same type of factor (Darcy or Fanning) as for the liquid.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `two_phase_froude_number`

**In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The Froude number, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `two_phase_weber_number`

**In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.

**Result:** The Weber number, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `muller_steinhagen_heck_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `gronnerud_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `gronnerud_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The two-phase friction pressure gradient, in the unit of `dp_liquid_only`.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `void_weighted_density`

**In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `momentum_density`

**In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `acceleration_pressure_change`

**In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `x_in`: the quality at the inlet, no unit. From 0 to 1, both included.
- `alpha_in`: the void fraction at the inlet, no unit. More than 0 and less than 1.
- `phases_in`: the phase properties at the inlet.
- `x_out`: the quality at the outlet, no unit. From 0 to 1, both included.
- `alpha_out`: the void fraction at the outlet, no unit. More than 0 and less than 1.
- `phases_out`: the phase properties at the outlet.

**Result:** The pressure change, in Pa.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `homogeneous_acceleration_pressure_change`

**In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `x_in`: the quality at the inlet, no unit. From 0 to 1, both included.
- `phases_in`: the phase properties at the inlet.
- `x_out`: the quality at the outlet, no unit. From 0 to 1, both included.
- `phases_out`: the phase properties at the outlet.

**Result:** The pressure change, in Pa.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `hydrostatic_gradient`

**In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `g`: the acceleration of gravity, in m/s². More than 0.
- `sin_angle`: the sine of the angle of the pipe above horizontal, no unit. From -1 (straight down) to 1 (straight up).

**Result:** The pressure gradient, in Pa/m.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `gas_velocity`

**In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The gas speed, in m/s.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `liquid_velocity`

**In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The liquid speed, in m/s.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### `thom_void_fraction`

**In plain words:** Estimates the gas area share from the gas mass share and a supplied coefficient.

**Inputs:** `x`: quality from 0 to 1; `gamma`: a positive coefficient; both finite and without units.

**Result:** Gas area share, no unit, from 0 to 1 for ordinary finite arithmetic.

**It fails when:** An input is not finite or outside its domain (`invalid_input`, checking `x` then `gamma`). A nonfinite result gives `no_value`.

### `thom_boiling_superheat`

**In plain words:** Estimates how much hotter a water-boiling wall is than the boiling temperature.

**Inputs:** Finite `heat_flux >= 0` in W/m² and `pressure >= 0` in Pa.

**Result:** Wall superheat in K.

**It fails when:** An input is not finite or is negative (`invalid_input`, checking heat flux then pressure). A nonfinite result gives `no_value`.

### `cooper_pool_boiling_htc`

**In plain words:** Estimates how readily a boiling pool transfers heat from a heated surface.

**Inputs:** Finite `p_r` strictly between 0 and 1; positive `roughness_um` in micrometres, `molar_mass` in g/mol and `heat_flux` in W/m².

**Result:** Heat transfer coefficient in W/(m² K).

**It fails when:** An input is not finite or outside its domain (`invalid_input`, in argument order). A nonfinite result gives `no_value`.

### `chen_enhancement_factor`

**In plain words:** Estimates the factor used to increase the moving-liquid part of a boiling heat transfer estimate.

**Inputs:** Finite positive `x_tt`, the Martinelli parameter, no unit.

**Result:** Enhancement factor, no unit, at least 1 for ordinary finite arithmetic.

**It fails when:** `x_tt` is not finite or positive (`invalid_input`). A nonfinite result gives `no_value`.

### `chen_suppression_factor`

**In plain words:** Estimates how much moving flow reduces the bubble-forming part of a boiling heat transfer estimate.

**Inputs:** Finite `re_tp >= 0`, no unit, already scaled by the enhancement factor raised to 1.25.

**Result:** Suppression factor, no unit; zero input gives 1, and increasing input reduces the result toward zero.

**It fails when:** `re_tp` is not finite or is negative (`invalid_input`). A nonfinite result gives `no_value`.

### `nusselt_vertical_condensation_htc`

**In plain words:** Estimates heat transfer through a liquid film formed when vapour condenses on a vertical plate.

**Inputs:** All finite and positive: `rho_liquid` and `rho_gas` in kg/m³, with `rho_gas < rho_liquid`; `mu_liquid` in Pa s; liquid thermal conductivity `k_liquid` in W/(m K); latent heat `h_fg` in J/kg; `g` in m/s²; plate height `length` in m; wall subcooling `delta_t` in K. Thermal conductivity measures heat flow through a temperature gradient; latent heat is energy per mass released by condensation; subcooling is how far the wall is below the condensation temperature.

**Result:** Mean heat transfer coefficient in W/(m² K).

**It fails when:** An input is not finite or outside its domain (`invalid_input`, in argument order). A nonfinite result gives `no_value`.

### `shah_condensation_htc`

**In plain words:** Estimates heat transfer during condensation inside a tube from a liquid-only reference coefficient.

**Inputs:** Finite `h_liquid >= 0` in W/(m² K), for the whole flow as liquid; `x` from 0 to 1; `p_r` strictly between 0 and 1; the last two have no unit.

**Result:** Heat transfer coefficient in W/(m² K).

**It fails when:** An input is not finite or outside its domain (`invalid_input`, checking `h_liquid`, `x`, then `p_r`). A nonfinite result gives `no_value`.

### `critical_pressure_ratio_leung`

**In plain words:** Estimates critical pressure divided by upstream reference pressure from a supplied flow parameter.

**Inputs:** Finite positive omega parameter `w`, no unit.

**Result:** Critical pressure ratio, no unit, intended between 0 and 1.

**It fails when:** `w` is not finite or positive (`invalid_input`). The function checks whether its final value is finite (`no_value`); it does not report convergence or validate the physical applicability of `w`.

### `critical_mass_flux_leung`

**In plain words:** Estimates the limiting mass flow per pipe area from upstream properties and the supplied omega parameter.

**Inputs:** Finite positive `w` without units, stagnation pressure `p0` in Pa and stagnation density `rho0` in kg/m³.

**Result:** Critical mass flux in kg/(m² s).

**It fails when:** An input is not finite or positive (`invalid_input`, in argument order). A nonfinite result gives `no_value`.

### `critical_slip_ratio_fauske`

**In plain words:** Estimates gas speed divided by liquid speed for the Fauske critical-flow model.

**Inputs:** Finite positive `rho_liquid` and `rho_gas` in one density unit (kg/m³ with SI inputs), with `rho_liquid >= rho_gas`.

**Result:** Slip ratio, no unit, at least 1 for finite arithmetic.

**It fails when:** A density is not finite or positive, or gas density exceeds liquid density (`invalid_input`, checking liquid first). A nonfinite result gives `no_value`.

### `critical_slip_ratio_moody`

**In plain words:** Estimates gas speed divided by liquid speed for the Moody critical-flow model.

**Inputs:** Finite positive `rho_liquid` and `rho_gas` in one density unit (kg/m³ with SI inputs), with `rho_liquid >= rho_gas`.

**Result:** Slip ratio, no unit, at least 1 for finite arithmetic.

**It fails when:** A density is not finite or positive, or gas density exceeds liquid density (`invalid_input`, checking liquid first). A nonfinite result gives `no_value`.

### `fitting_multiplier_homogeneous`

**In plain words:** Estimates a local fitting-loss multiplier when both phases move at one speed.

**Inputs:** Finite `x` from 0 to 1; finite positive `rho_liquid` and `rho_gas` in one density unit (kg/m³ with SI inputs), with `rho_liquid >= rho_gas`.

**Result:** Fitting-loss multiplier, no unit.

**It fails when:** An input is not finite or outside its domain (`invalid_input`, in argument order). A nonfinite result gives `no_value`.

### `fitting_multiplier_chisholm`

**In plain words:** Estimates a local fitting-loss multiplier from quality, densities and a coefficient you supply.

**Inputs:** Finite `x` from 0 to 1; finite positive `rho_liquid` and `rho_gas` in one density unit (kg/m³ with SI inputs), with `rho_liquid >= rho_gas`; finite `b >= 0`, no unit.

**Result:** Fitting-loss multiplier, no unit.

**It fails when:** An input is not finite or outside its domain (`invalid_input`, in argument order). A nonfinite result gives `no_value`.

Not in this language: Phases::rho_liquid, Phases::rho_gas, Phases::mu_liquid, Phases::mu_gas, homogeneous_void_fraction_batch, homogeneous_density_batch, mcadams_viscosity_batch, slip_void_fraction_batch, batch_kernel


### `fluidtwophase_version`

Call `fluidtwophase_version()` with no inputs to get the version of the C library as text.

### `fluidtwophase_error_kind`

Call `fluidtwophase_error_kind(status)` with an error status code to get its kind as text, such as `invalid_input` or `no_value`.

## Uncertain inputs

A scalar input of a calculation may be an uncertain object instead of a number. The object has a numeric `nominal` and `std_dev`, read through the accessors `nominal()` and `std_dev()` of your own code, and the arithmetic operators of its class. If the class has a `covariance(a, b)` accessor, the correlations come from it. The package imports no uncertainty package. The function is called once for the nominal value and the C library gives the full gradient. The result is the nominal value plus the gradient times the deviations, with your operators.

Plain and uncertain calls side by side (the functions `homogeneous_void_fraction`, `homogeneous_density`, `mcadams_viscosity`, `lockhart_martinelli_xtt` and `slip_void_fraction` take plain numbers only). A plain call does not change: it returns the same number, bit for bit.

```r
nominal <- function(x, ...) UseMethod("nominal")
nominal.unc <- function(x, ...) x$nominal
std_dev <- function(x, ...) UseMethod("std_dev")
std_dev.unc <- function(x, ...) x$std_dev
Ops.unc <- function(e1, e2) {
  v <- function(a) if (inherits(a, "unc")) a$nominal else a
  s <- function(a) if (inherits(a, "unc")) a$std_dev else 0
  if (.Generic == "+") return(structure(list(nominal = v(e1) + v(e2), std_dev = sqrt(s(e1)^2 + s(e2)^2)), class = "unc"))
  if (.Generic == "-") return(structure(list(nominal = v(e1) - v(e2), std_dev = sqrt(s(e1)^2 + s(e2)^2)), class = "unc"))
  if (.Generic == "*") return(structure(list(nominal = v(e1) * v(e2),
    std_dev = sqrt((v(e2) * s(e1))^2 + (v(e1) * s(e2))^2)), class = "unc"))
  stop("not supported")
}
water_air <- phases(998.2, 1.204, 0.001002, 1.81e-05)
plain <- zivi_void_fraction(0.01, water_air)
x <- structure(list(nominal = 0.01, std_dev = 0.001), class = "unc")
measured <- zivi_void_fraction(x, water_air)
c(plain = plain, nominal = measured$nominal)
```

An input at a limit of its range gives the result and a warning of the class `fluidtwophase_near_limit`. A jump with no value gives `NA` and the field `unavailable` names the reason. An uncertain element inside a vector gives an error of the class `fluidtwophase_type_error`. A bad `std_dev` gives a `fluidtwophase_error` that names `std_dev`.

## Release notes

### 0.1.1

First R package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
