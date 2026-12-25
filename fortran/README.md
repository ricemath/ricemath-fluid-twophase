# ricemath-fluid-twophase for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#vb)

This library does calculations for a gas and a liquid that flow together in a pipe. It tells you how much of the pipe the gas fills, how fast each part moves, and how much pressure the flow loses. You give it the density and viscosity of each part and a few facts about the flow. It gives you a number, or an error that names the input that is wrong. This package calls the C library of `ricemath-fluid-twophase` for the calculations.

The source folder of this package is https://github.com/ricemath/ricemath-fluid-twophase/tree/main/fortran .

## Install

You need `gfortran`, `fpm` (the Fortran package manager), Git and Rust. Rust builds the C library that this package calls. The steps below are for Linux. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-fluid-twophase
cd ricemath-fluid-twophase
cargo build --release -p ricemath-fluid-twophase-capi
```

Add the package to the `fpm.toml` of your own project. The path goes from your project to the `fortran` folder:

```toml
[dependencies]
ricemath-fluid-twophase.path = "../ricemath-fluid-twophase/fortran"
```

Then tell `fpm` where the C library is, and run your program:

```sh
export LD_LIBRARY_PATH="$PWD/../ricemath-fluid-twophase/target/release"
fpm run --link-flag "-L$PWD/../ricemath-fluid-twophase/target/release"
```

## Example

Water and air flow in a pipe. 1 percent of the mass is air. How much of the pipe cross-section does the air fill? The program then gives a wrong input and reads the error.

<!-- source of fortran/example/example.f90 -->
```fortran
program example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_fluid_twophase
  implicit none
  type(rm_phases) :: water_air
  type(rm_error_detail) :: detail
  real(c_double) :: alpha
  integer(c_int32_t) :: status

  ! Density (kg/m3) and viscosity (Pa s) of water and air.
  status = rm_phases_new(998.2_c_double, 1.204_c_double, 1.002e-3_c_double, 1.81e-5_c_double, &
                         water_air)
  if (status /= RM_OK) error stop "the phases are wrong"

  ! 1 percent of the mass is air. How much of the pipe does the air fill?
  status = rm_homogeneous_void_fraction(0.01_c_double, water_air, alpha)
  if (status /= RM_OK) error stop "no result"
  print "(a,f6.4)", "void fraction: ", alpha

  ! A quality above 1 is wrong. The program gets a status and goes on.
  status = rm_homogeneous_void_fraction(2.0_c_double, water_air, alpha, detail)
  print "(a,i0)", "status: ", status
  print "(2a)", "kind: ", rm_error_kind_name(status)
  print "(2a)", "wrong input: ", rm_detail_text(detail%field)
  print "(2a)", "reason: ", rm_detail_text(detail%reason)
end program example
```

Output:

<!-- expected output of fortran/example/example.f90 -->
```text
void fraction: 0.8933
status: 257
kind: invalid_input
wrong input: x
reason: outside its interval
```

The air fills 89 percent of the pipe, although it is only 1 percent of the mass.

## Numbers and units

Use one set of units in each call, for example SI units. The units below are SI units.

Each function takes numbers of the kind `c_double`. It also takes numbers of the kind `c_float`, and then calculates with 32-bit numbers. All numbers of one call must have the same kind. For `c_float`, use the type `rm_phases_f32` in place of `rm_phases`.

Most functions take `phases`. It holds the density and the viscosity of the liquid and of the gas. Make it once with `rm_phases_new`.

## Errors

Each function gives back a `status`. A `status` of 0 means that the result is in `out`. With any other `status`, `out` keeps its old value. A wrong input does not stop your program.

You can leave out `detail`. If you pass an `rm_error_detail`, it tells you more about an error:

- `rm_error_kind_name(status)` gives the kind of the error as text.
- `rm_detail_text(detail%field)` gives the name of the wrong input.
- `rm_detail_text(detail%reason)` gives the rule that the input breaks.

The kind `invalid_input` means that an input is outside its range. The kind `no_value` means that the inputs are in range but there is no number to give. To test the kind in a program, compare `rm_error_kind(status)` with `RM_INVALID_INPUT` or `RM_NO_VALUE`. `rm_version()` gives the version of the C library.

## Functions

### Phases and the homogeneous model

These functions describe the two phases and the simplest model. In this model, gas and liquid move at the same speed.

#### `phases_new`

**In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.

```fortran
status = rm_phases_new(rho_liquid, rho_gas, mu_liquid, mu_gas, out, detail)
```

**Inputs:**
- `rho_liquid`: the density of the liquid, in kg/m³. More than 0.
- `rho_gas`: the density of the gas, in kg/m³. More than 0 and less than `rho_liquid`.
- `mu_liquid`: the dynamic viscosity of the liquid, in Pa s. More than 0.
- `mu_gas`: the dynamic viscosity of the gas, in Pa s. More than 0 and not more than `mu_liquid`.

**Result:** `out`: an `rm_phases` value with the four numbers.

**It fails when:** A number is not finite or is 0 or less (`invalid_input`). The gas density is not less than the liquid density. The gas viscosity is more than the liquid viscosity.

#### `slip_void_fraction`

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

```fortran
status = rm_slip_void_fraction(x, phases, slip, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`, with the name of the first bad input). The result is too big for the number type (`no_value`).

#### `homogeneous_void_fraction`

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

```fortran
status = rm_homogeneous_void_fraction(x, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `homogeneous_density`

**In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

```fortran
status = rm_homogeneous_density(x, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the mixture density, in the density unit of `phases` (for example kg/m³).

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `mcadams_viscosity`

**In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

```fortran
status = rm_mcadams_viscosity(x, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the mixture viscosity, in the viscosity unit of `phases` (for example Pa s).

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `lockhart_martinelli_xtt`

**In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

```fortran
status = rm_lockhart_martinelli_xtt(x, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. More than 0 and not more than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the Lockhart-Martinelli parameter `Xtt`, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The quality is 0, or the result is too big for the number type (`no_value`).

### Void fraction from a slip correlation

Each function here estimates the void fraction from the quality and the phase properties alone. They differ in the experiments that they match. All of them take `x` (the quality, no unit, from 0 to 1) and `phases`.

#### `zivi_void_fraction`

**In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

```fortran
status = rm_zivi_void_fraction(x, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `chisholm_void_fraction`

**In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

```fortran
status = rm_chisholm_void_fraction(x, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `smith_void_fraction`

**In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

```fortran
status = rm_smith_void_fraction(x, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `armand_void_fraction`

**In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

```fortran
status = rm_armand_void_fraction(x, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `lockhart_martinelli_void_fraction`

**In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

```fortran
status = rm_lockhart_martinelli_void_fraction(x, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type, for example at quality 0 (`no_value`).

#### `fauske_void_fraction`

**In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

```fortran
status = rm_fauske_void_fraction(x, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `huq_loth_void_fraction`

**In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

```fortran
status = rm_huq_loth_void_fraction(x, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `baroczy_void_fraction`

**In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

```fortran
status = rm_baroczy_void_fraction(x, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type, for example at quality 0 (`no_value`).

### Void fraction from the drift-flux model

The drift-flux model says that the gas moves with the average flow, and that it also drifts upward because it is light. These functions use that idea.

#### `drift_flux_void_fraction`

**In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

```fortran
status = rm_drift_flux_void_fraction(x, phases, mass_flux, c0, drift_velocity, out, &
    detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `rouhani_axelsson_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

```fortran
status = rm_rouhani_axelsson_void_fraction(x, phases, sigma, mass_flux, g, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0 (9.81 on Earth).

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `gregory_scott_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

```fortran
status = rm_gregory_scott_void_fraction(x, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `nicklin_wilkes_davidson_void_fraction`

**In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

```fortran
status = rm_nicklin_wilkes_davidson_void_fraction(x, phases, mass_flux, diameter, g, &
    out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `dix_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

```fortran
status = rm_dix_void_fraction(x, phases, sigma, mass_flux, g, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `rouhani_axelsson_2_void_fraction`

**In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

```fortran
status = rm_rouhani_axelsson_2_void_fraction(x, phases, sigma, mass_flux, diameter, g, &
    out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** `out`: the void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `drift_flux_quality`

**In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

```fortran
status = rm_drift_flux_quality(alpha, phases, mass_flux, c0, drift_velocity, out, &
    detail)
```

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter, no unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** `out`: the quality, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). No quality gives that void fraction, or the quality would be more than 1 (`no_value`).

### Flow quantities

These functions turn a mass flow into speeds. They also move between the quality, the void fraction and the slip ratio.

#### `total_superficial_velocity`

**In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

```fortran
status = rm_total_superficial_velocity(x, phases, mass_flux, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** `out`: the total superficial velocity, in m/s.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `superficial_gas_velocity`

**In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

```fortran
status = rm_superficial_gas_velocity(x, phases, mass_flux, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** `out`: the superficial gas velocity, in m/s.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `superficial_liquid_velocity`

**In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

```fortran
status = rm_superficial_liquid_velocity(x, phases, mass_flux, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** `out`: the superficial liquid velocity, in m/s.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `equilibrium_quality`

**In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

```fortran
status = rm_equilibrium_quality(enthalpy, h_liquid, h_gas, out, detail)
```

**Inputs:**
- `enthalpy`: the enthalpy of the mixture, in J/kg. Any finite number.
- `h_liquid`: the enthalpy of the liquid, in J/kg. Any finite number.
- `h_gas`: the enthalpy of the gas, in J/kg. It must be more than `h_liquid`.

**Result:** `out`: the quality, no unit. It is not limited to the range 0 to 1.

**It fails when:** An input is not finite (`invalid_input`). `h_gas` is not more than `h_liquid`, or the result is too big for the number type (`no_value`).

#### `slip_quality`

**In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

```fortran
status = rm_slip_quality(alpha, phases, slip, out, detail)
```

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** `out`: the quality, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `slip_ratio`

**In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

```fortran
status = rm_slip_ratio(x, alpha, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. More than 0 and less than 1.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the slip ratio, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### Pressure loss from friction

These functions give the pressure that the flow loses to friction along the pipe. A multiplier says how many times the loss is bigger than the loss of one phase alone. The words "liquid only" mean that the whole flow is liquid. The words "gas only" mean that the whole flow is gas.

#### `friction_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

```fortran
status = rm_friction_gradient(darcy_f, mass_flux, diameter, density, out, detail)
```

**Inputs:**
- `darcy_f`: the Darcy friction factor, no unit. More than 0.
- `mass_flux`: the mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `density`: the density of the fluid, in kg/m³. More than 0.

**Result:** `out`: the friction pressure gradient, in Pa/m.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `martinelli_parameter`

**In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

```fortran
status = rm_martinelli_parameter(dp_liquid, dp_gas, out, detail)
```

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. More than 0.

**Result:** `out`: the Martinelli parameter, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `chisholm_liquid_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

```fortran
status = rm_chisholm_liquid_multiplier(martinelli, c, out, detail)
```

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. More than 0.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `RM_CHISHOLM_C_TT` (20), `RM_CHISHOLM_C_VT` (12), `RM_CHISHOLM_C_TV` (10) or `RM_CHISHOLM_C_VV` (5).

**Result:** `out`: the liquid multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `chisholm_gas_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

```fortran
status = rm_chisholm_gas_multiplier(martinelli, c, out, detail)
```

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `RM_CHISHOLM_C_TT`, `RM_CHISHOLM_C_VT`, `RM_CHISHOLM_C_TV` or `RM_CHISHOLM_C_VV`.

**Result:** `out`: the gas multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `lockhart_martinelli_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

```fortran
status = rm_lockhart_martinelli_gradient(dp_liquid, dp_gas, c, out, detail)
```

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more.

**Result:** `out`: the two-phase friction pressure gradient, in the unit of the inputs.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `chisholm_b_coefficient`

**In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

```fortran
status = rm_chisholm_b_coefficient(gamma, mass_flux, out, detail)
```

**Inputs:**
- `gamma`: the square root of the gas-only gradient divided by the square root of the liquid-only gradient, no unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** `out`: the coefficient B, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `chisholm_b_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

```fortran
status = rm_chisholm_b_multiplier(x, dp_liquid_only, dp_gas_only, mass_flux, out, &
    detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** `out`: the multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `chisholm_b_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

```fortran
status = rm_chisholm_b_gradient(x, dp_liquid_only, dp_gas_only, mass_flux, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** `out`: the two-phase friction pressure gradient, in the unit of the inputs.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `friedel_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

```fortran
status = rm_friedel_multiplier(x, phases, sigma, mass_flux, diameter, f_liquid_only, &
    f_gas_only, g, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `f_liquid_only`: the friction factor when all the flow is liquid, no unit. More than 0.
- `f_gas_only`: the friction factor when all the flow is gas, no unit. More than 0. Use the same type of factor (Darcy or Fanning) as for the liquid.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** `out`: the multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `two_phase_froude_number`

**In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

```fortran
status = rm_two_phase_froude_number(mass_flux, density, diameter, g, out, detail)
```

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** `out`: the Froude number, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `two_phase_weber_number`

**In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

```fortran
status = rm_two_phase_weber_number(mass_flux, density, diameter, sigma, out, detail)
```

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.

**Result:** `out`: the Weber number, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `muller_steinhagen_heck_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

```fortran
status = rm_muller_steinhagen_heck_gradient(x, dp_liquid_only, dp_gas_only, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. 0 or more.

**Result:** `out`: the two-phase friction pressure gradient, in the unit of the inputs.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `gronnerud_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

```fortran
status = rm_gronnerud_multiplier(x, phases, mass_flux, diameter, g, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** `out`: the multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `gronnerud_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

```fortran
status = rm_gronnerud_gradient(x, phases, dp_liquid_only, mass_flux, diameter, g, out, &
    detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** `out`: the two-phase friction pressure gradient, in the unit of `dp_liquid_only`.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

### Separated-flow quantities

In the separated-flow model, gas and liquid can move at different speeds. These functions use the void fraction to give true densities, true speeds and pressure changes.

#### `void_weighted_density`

**In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

```fortran
status = rm_void_weighted_density(alpha, phases, out, detail)
```

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the density, in the density unit of `phases`.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `momentum_density`

**In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

```fortran
status = rm_momentum_density(x, alpha, phases, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** `out`: the density, in the density unit of `phases`.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `acceleration_pressure_change`

**In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

```fortran
status = rm_acceleration_pressure_change(mass_flux, x_in, alpha_in, phases_in, x_out, &
    alpha_out, phases_out, out, detail)
```

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `x_in`: the quality at the inlet, no unit. From 0 to 1, both included.
- `alpha_in`: the void fraction at the inlet, no unit. More than 0 and less than 1.
- `phases_in`: the phase properties at the inlet.
- `x_out`: the quality at the outlet, no unit. From 0 to 1, both included.
- `alpha_out`: the void fraction at the outlet, no unit. More than 0 and less than 1.
- `phases_out`: the phase properties at the outlet.

**Result:** `out`: the pressure change, in Pa.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `homogeneous_acceleration_pressure_change`

**In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

```fortran
status = rm_homogeneous_acceleration_pressure_change(mass_flux, x_in, phases_in, x_out, &
    phases_out, out, detail)
```

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `x_in`: the quality at the inlet, no unit. From 0 to 1, both included.
- `phases_in`: the phase properties at the inlet.
- `x_out`: the quality at the outlet, no unit. From 0 to 1, both included.
- `phases_out`: the phase properties at the outlet.

**Result:** `out`: the pressure change, in Pa.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `hydrostatic_gradient`

**In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

```fortran
status = rm_hydrostatic_gradient(alpha, phases, g, sin_angle, out, detail)
```

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `g`: the acceleration of gravity, in m/s². More than 0.
- `sin_angle`: the sine of the angle of the pipe above horizontal, no unit. From -1 (straight down) to 1 (straight up).

**Result:** `out`: the pressure gradient, in Pa/m.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `gas_velocity`

**In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

```fortran
status = rm_gas_velocity(x, alpha, phases, mass_flux, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** `out`: the gas speed, in m/s.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

#### `liquid_velocity`

**In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

```fortran
status = rm_liquid_velocity(x, alpha, phases, mass_flux, out, detail)
```

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** `out`: the liquid speed, in m/s.

**It fails when:** An input is not finite or is outside the range above (`invalid_input`). The result is too big for the number type (`no_value`).

Not in this language: homogeneous_void_fraction_batch, homogeneous_density_batch, mcadams_viscosity_batch, slip_void_fraction_batch, batch_kernel

To calculate many values, call the function for one value in a loop.

## Numbers with an uncertainty

Use this section when an input is a measurement with a standard deviation. The plain calls above do not change: they have the same names, arguments, errors, result bits and speed as before. Add `use ricemath_fluid_twophase_measured` to also use the measured form. Each name that has a measured form takes the same inputs in the same order, but each real input is an `rm_measured` (`value`, `std_dev`) and each `phases` input is an `rm_measured_phases` (four `rm_measured` fields; make exact ones with `rm_exact`). The result is an `rm_measured_result`. The call is `status = rm_zivi_void_fraction(x, phases, result [, corr] [, detail])`, where `corr` is an optional N by N correlation matrix of the inputs (omitted means independent inputs; a phases input counts as four). The call goes to the `_propagate` exports of the C library.

- `result%value` is the plain result, `result%std_dev` is its standard deviation and `result%grad(i)` is the slope for input `i`, in the order of the call.
- Read the note with `rm_note_text(result)`, `rm_note_kind(result)` and `rm_note_input(result)`. `RM_NOTE_NEAR_LIMIT` means that the input `rm_note_input` is within two standard deviations of a limit or a seam; the result is complete. `rm_is_available(result)` is false when the output is unavailable.
- An input with `std_dev` zero is exact and adds nothing. A negative, infinite or NaN `std_dev`, or a `corr` that is not a valid matrix, gives `RM_INVALID_INPUT` with `detail%field` `std_dev` or `corr`. A nominal input that the plain call rejects gives the same status and detail as the plain call.
- When the only output is unavailable (for example at a jump of the formula), the status is `RM_UNAVAILABLE` and `result` is not changed.
- The function that has no measured form is `rm_phases_new`. The measured form takes `real(c_double)` only; it covers `rm_slip_void_fraction`, `rm_homogeneous_void_fraction`, `rm_homogeneous_density`, `rm_mcadams_viscosity` and `rm_lockhart_martinelli_xtt`.

The same quality, as a plain call and as a measured call:

<!-- source of fortran/example/measured.f90 -->
```fortran
program measured_example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_fluid_twophase
  use ricemath_fluid_twophase_measured
  implicit none
  type(rm_phases) :: water_air
  type(rm_measured_phases) :: water_air_m
  type(rm_measured_result) :: result
  real(c_double) :: alpha
  integer(c_int32_t) :: status

  status = rm_phases_new(998.2_c_double, 1.204_c_double, 1.002e-3_c_double, 1.81e-5_c_double, &
                         water_air)
  if (status /= RM_OK) error stop "the phases are wrong"
  water_air_m = rm_measured_phases(rm_exact(998.2_c_double), rm_exact(1.204_c_double), &
                                   rm_exact(1.002e-3_c_double), rm_exact(1.81e-5_c_double))

  ! The plain call.
  status = rm_zivi_void_fraction(0.3_c_double, water_air, alpha)
  if (status /= RM_OK) error stop "no result"
  print "(a,f6.4)", "plain: ", alpha

  ! The same name with a measured quality: 0.3 with a deviation of 0.01.
  status = rm_zivi_void_fraction(rm_measured(0.3_c_double, 0.01_c_double), water_air_m, result)
  if (status /= RM_OK) error stop "no result"
  print "(a,f6.4,a,f6.4)", "measured: ", result%value, " +/- ", result%std_dev
  print "(a,f7.4)", "slope for x: ", result%grad(1)

  ! A quality of 1 with a deviation reaches the limit of x. The result is complete and has a note.
  status = rm_zivi_void_fraction(rm_measured(1.0_c_double, 0.01_c_double), water_air_m, result)
  if (status /= RM_OK) error stop "no result"
  print "(2a)", "note: ", rm_note_text(result)
  print "(a,i0)", "input: ", rm_note_input(result)
end program measured_example
```

Output:

<!-- expected output of fortran/example/measured.f90 -->
```text
plain: 0.9742
measured: 0.9742 +/- 0.0012
slope for x:  0.1195
note: near_limit: input 1 is within two standard deviations of a limit or a seam
input: 1
```

Plain calls do not change.

## Release notes

### 0.1.1

First Fortran package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Boiling, condensation, critical flow and fittings

- `rm_thom_void_fraction(x, gamma, out [, detail])`
- `rm_thom_boiling_superheat(heat_flux, pressure, out [, detail])`
- `rm_cooper_pool_boiling_htc(p_r, roughness_um, molar_mass, heat_flux, out [, detail])`
- `rm_chen_enhancement_factor(x_tt, out [, detail])`
- `rm_chen_suppression_factor(re_tp, out [, detail])`
- `rm_nusselt_vertical_condensation_htc(rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t, out [, detail])`
- `rm_shah_condensation_htc(h_liquid, x, p_r, out [, detail])`
- `rm_critical_pressure_ratio_leung(w, out [, detail])`
- `rm_critical_mass_flux_leung(w, p0, rho0, out [, detail])`
- `rm_critical_slip_ratio_fauske(rho_liquid, rho_gas, out [, detail])`
- `rm_critical_slip_ratio_moody(rho_liquid, rho_gas, out [, detail])`
- `rm_fitting_multiplier_homogeneous(x, rho_liquid, rho_gas, out [, detail])`
- `rm_fitting_multiplier_chisholm(x, rho_liquid, rho_gas, b, out [, detail])`

These generics accept c_double or c_float inputs. SI units and domains match Rust;
the optional detail is caller-owned. Both precisions are checked against the Rust results.
