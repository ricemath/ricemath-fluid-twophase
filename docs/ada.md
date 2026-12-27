**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#vb)

# Ada API

The Ada library in `ada/` ports all 60 public flow functions of the Rust crate. It is a native Ada 2022 package tree
named `Ricemath_Fluid_Twophase`. The plain calls are native Ada and use no other library. The calls with an uncertainty
(the `_u` and `_propagate` forms) are in the package `Ricemath_Fluid_Twophase.Measured`, which imports 60 C functions
of the C library `ricemath-fluid-twophase-capi`. Several other packages, such as `Ricemath_Fluid_Twophase.Void_Slip`,
also depend on `Measured`, so a program that links them needs the C library even when it makes only plain calls.
Link it with `-largs -L target/release -lricemath_fluid_twophase_capi -lm -ldl -lpthread`. You can get the package with Alire.

## In plain words

This library works out how a mix of liquid and gas flows in a pipe. It gives you the void fraction (how much of the
pipe the gas fills), the density and viscosity of the mix, the speeds of the two phases and the pressure loss from
friction, height and acceleration. Each function takes plain numbers and returns a number or an error.
No function raises an exception.

## Install

The crate is not in the Alire index yet. Until it is, use a copy of this repository. Alire can use the copy:

```sh
alr with ricemath_fluid_twophase --use=<path of the copy>/ada
```

Or, from a clone of the repository, add the project file to your own project file:

```ada
with "ricemath-fluid-twophase/ada/ricemath_fluid_twophase.gpr";
```

Then build with `gprbuild`. The library needs Ada 2022 (`-gnat2022`). The plain calls need no other package. The package `Ricemath_Fluid_Twophase.Measured` needs the C library, as the first section says.

## Use

Every package is generic in the float type `Real`. Use `Long_Float` for 64 bits or `Float` for 32 bits.
First make an instance of `Phases`. Then make one instance of each package that you need:

```ada
package Props is new Ricemath_Fluid_Twophase.Phases (Long_Float);
package Basic is new Ricemath_Fluid_Twophase.Basic (Long_Float, Props);
```

Each function returns a `Result`. Check `Success` first. If it is `True`, read `Value`.
If it is `False`, read `Fault`. `Ricemath_Fluid_Twophase.Message (Fault)` gives the text of the error.
The text is the same as in the Rust crate.

| Package | Functions |
|---|---|
| `Ricemath_Fluid_Twophase.Boiling_Condensation` | Thom, Cooper and Chen boiling; Nusselt and Shah condensation |
| `Ricemath_Fluid_Twophase.Critical_Fittings` | Leung critical flow, Fauske and Moody slip, fitting multipliers |
| `Ricemath_Fluid_Twophase.Basic` | homogeneous model, slip void fraction, `Lockhart_Martinelli_Xtt` |
| `Ricemath_Fluid_Twophase.Void_Slip` | void fraction from a slip correlation |
| `Ricemath_Fluid_Twophase.Void_Drift` | void fraction from the drift-flux model |
| `Ricemath_Fluid_Twophase.Flow` | quality and velocities |
| `Ricemath_Fluid_Twophase.Chisholm` | Martinelli parameter and Chisholm gradients |
| `Ricemath_Fluid_Twophase.Friedel` | Friedel multiplier, Froude and Weber numbers |
| `Ricemath_Fluid_Twophase.Gradient` | friction gradients |
| `Ricemath_Fluid_Twophase.Separated` | separated-flow densities, pressure changes and velocities |

Units are SI. Density is in kg/m³, viscosity in Pa s, mass flux in kg/(m² s), diameter in m, surface tension in N/m,
gravity in m/s², velocity in m/s, pressure gradient in Pa/m and enthalpy in J/kg. Quality, void fraction, slip ratio,
friction factors and multipliers have no unit. The library does not check the validity range of a correlation.

## Errors

The type `Error` has three kinds: `Invalid_Input` (a bad argument, with `Name` and `Reason`), `No_Value`
(a result that is not finite, with `Why`) and `Length_Mismatch` (these functions do not use it).
The texts are:

```text
invalid input {name}: {reason}
no value: {reason}
```

## Example

This program is in `ada/examples/doc_example.adb`. A test keeps the code and the output below equal to the program.
Build it with `gprbuild -P ada/examples/examples.gpr`.

<!-- example: code -->
```ada
with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Fluid_Twophase;
with Ricemath_Fluid_Twophase.Basic;
with Ricemath_Fluid_Twophase.Void_Slip;

procedure Doc_Example is
   package RF renames Ricemath_Fluid_Twophase;
   package Props is new RF.Phases (Long_Float);
   package Basic is new RF.Basic (Long_Float, Props);
   package Slip is new RF.Void_Slip (Long_Float, Props);

   function Format (V : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (To => Buffer, Item => V, Aft => 6, Exp => 0);
      for I in Buffer'Range loop
         if Buffer (I) /= ' ' then
            return Buffer (I .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Format;

   procedure Report
     (Label : String; Ok : Boolean; Value : Long_Float; Fault : RF.Error) is
   begin
      if Ok then
         Ada.Text_IO.Put_Line (Label & " = " & Format (Value));
      else
         Ada.Text_IO.Put_Line (Label & " failed: " & RF.Message (Fault));
      end if;
   end Report;

   Water : constant Props.Phases_Result :=
     Props.New_Phases (998.0, 1.2, 1.0E-3, 1.8E-5);
   Bad   : constant Props.Phases_Result :=
     Props.New_Phases (1.2, 998.0, 1.0E-3, 1.8E-5);
begin
   if not Water.Success then
      Ada.Text_IO.Put_Line (RF.Message (Water.Fault));
      return;
   end if;
   declare
      Ph    : constant Props.Phases := Water.Value;
      Homog : constant Basic.Result := Basic.Homogeneous_Void_Fraction (0.1, Ph);
      Zivi  : constant Slip.Result := Slip.Zivi_Void_Fraction (0.1, Ph);
      Visc  : constant Basic.Result := Basic.Mcadams_Viscosity (0.1, Ph);
      Over  : constant Basic.Result := Basic.Homogeneous_Void_Fraction (1.5, Ph);
      None  : constant RF.Error := RF.No_Value_Error ("no result");
   begin
      Report ("homogeneous void fraction", Homog.Success,
              (if Homog.Success then Homog.Value else 0.0),
              (if Homog.Success then None else Homog.Fault));
      Report ("Zivi void fraction", Zivi.Success,
              (if Zivi.Success then Zivi.Value else 0.0),
              (if Zivi.Success then None else Zivi.Fault));
      Report ("McAdams viscosity", Visc.Success,
              (if Visc.Success then Visc.Value else 0.0),
              (if Visc.Success then None else Visc.Fault));
      Report ("quality 1.5", Over.Success,
              (if Over.Success then Over.Value else 0.0),
              (if Over.Success then None else Over.Fault));
   end;
   if not Bad.Success then
      Ada.Text_IO.Put_Line ("phases failed: " & RF.Message (Bad.Fault));
   end if;
end Doc_Example;
```

<!-- example: output -->
```text
homogeneous void fraction = 0.989294
Zivi void fraction = 0.907632
McAdams viscosity = 0.000155
quality 1.5 failed: invalid input x: outside its interval
phases failed: invalid input rho_gas: must be less than rho_liquid
```

## Functions

Each section shows the Ada call, the inputs, the result, the errors and an example.
In each example, `Ph` is a `Phases` value from `New_Phases`. The Ada names of the inputs are the Rust names in
title case (`mass_flux` is `Mass_Flux`). The numbers in an example only show the call. They are not a physical case.

### `New_Phases`

**In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.

**Ada call:** `Ricemath_Fluid_Twophase.Phases.New_Phases`, Rust name `Phases::new`.

**Parameters:**
- `Rho_Liquid`, `Rho_Gas`, `Mu_Liquid`, `Mu_Gas`: each a `Real`.

**Inputs, units and limits:**
- `rho_liquid`: the density of the liquid, in kg/m³. More than 0.
- `rho_gas`: the density of the gas, in kg/m³. More than 0 and less than `rho_liquid`.
- `mu_liquid`: the dynamic viscosity of the liquid, in Pa s. More than 0.
- `mu_gas`: the dynamic viscosity of the gas, in Pa s. More than 0 and not more than `mu_liquid`.

**Result:** A `Phases_Result`. If `Success` is `True`, `Value` is a `Phases` record with the fields `Rho_Liquid`, `Rho_Gas`, `Mu_Liquid` and `Mu_Gas`.

**Errors:** A number is not finite or is 0 or less (`Invalid_Input`). The gas density is not less than the liquid density. The gas viscosity is more than the liquid viscosity. The function returns the error in `Fault`.

**Example:**

```ada
Water : constant Props.Phases_Result :=
  Props.New_Phases (998.0, 1.2, 1.0E-3, 1.8E-5);
```

### `Slip_Void_Fraction`

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

**Ada call:** `Ricemath_Fluid_Twophase.Basic.Slip_Void_Fraction`, Rust name `slip_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.
- `Slip`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`, with the name of the first bad input). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Basic.Result := Basic.Slip_Void_Fraction
  (X => 0.2,
   Ph => Ph,
   Slip => 2.0);
```

### `Homogeneous_Void_Fraction`

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

**Ada call:** `Ricemath_Fluid_Twophase.Basic.Homogeneous_Void_Fraction`, Rust name `homogeneous_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Basic.Result := Basic.Homogeneous_Void_Fraction
  (X => 0.2,
   Ph => Ph);
```

### `Homogeneous_Density`

**In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

**Ada call:** `Ricemath_Fluid_Twophase.Basic.Homogeneous_Density`, Rust name `homogeneous_density`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture density, in the density unit of `phases` (for example kg/m³).

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Basic.Result := Basic.Homogeneous_Density
  (X => 0.2,
   Ph => Ph);
```

### `Mcadams_Viscosity`

**In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

**Ada call:** `Ricemath_Fluid_Twophase.Basic.Mcadams_Viscosity`, Rust name `mcadams_viscosity`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Basic.Result := Basic.Mcadams_Viscosity
  (X => 0.2,
   Ph => Ph);
```

### `Lockhart_Martinelli_Xtt`

**In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

**Ada call:** `Ricemath_Fluid_Twophase.Basic.Lockhart_Martinelli_Xtt`, Rust name `lockhart_martinelli_xtt`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. More than 0 and not more than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The Lockhart-Martinelli parameter `Xtt`, no unit.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The quality is 0, or the result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Basic.Result := Basic.Lockhart_Martinelli_Xtt
  (X => 0.2,
   Ph => Ph);
```

### `Zivi_Void_Fraction`

**In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

**Ada call:** `Ricemath_Fluid_Twophase.Void_Slip.Zivi_Void_Fraction`, Rust name `zivi_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Void_Slip.Result := Void_Slip.Zivi_Void_Fraction
  (X => 0.2,
   Ph => Ph);
```

### `Chisholm_Void_Fraction`

**In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

**Ada call:** `Ricemath_Fluid_Twophase.Void_Slip.Chisholm_Void_Fraction`, Rust name `chisholm_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Void_Slip.Result := Void_Slip.Chisholm_Void_Fraction
  (X => 0.2,
   Ph => Ph);
```

### `Smith_Void_Fraction`

**In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

**Ada call:** `Ricemath_Fluid_Twophase.Void_Slip.Smith_Void_Fraction`, Rust name `smith_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Void_Slip.Result := Void_Slip.Smith_Void_Fraction
  (X => 0.2,
   Ph => Ph);
```

### `Armand_Void_Fraction`

**In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

**Ada call:** `Ricemath_Fluid_Twophase.Void_Slip.Armand_Void_Fraction`, Rust name `armand_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Void_Slip.Result := Void_Slip.Armand_Void_Fraction
  (X => 0.2,
   Ph => Ph);
```

### `Lockhart_Martinelli_Void_Fraction`

**In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

**Ada call:** `Ricemath_Fluid_Twophase.Void_Slip.Lockhart_Martinelli_Void_Fraction`, Rust name `lockhart_martinelli_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type, for example at quality 0 (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Void_Slip.Result := Void_Slip.Lockhart_Martinelli_Void_Fraction
  (X => 0.2,
   Ph => Ph);
```

### `Fauske_Void_Fraction`

**In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

**Ada call:** `Ricemath_Fluid_Twophase.Void_Slip.Fauske_Void_Fraction`, Rust name `fauske_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Void_Slip.Result := Void_Slip.Fauske_Void_Fraction
  (X => 0.2,
   Ph => Ph);
```

### `Huq_Loth_Void_Fraction`

**In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

**Ada call:** `Ricemath_Fluid_Twophase.Void_Slip.Huq_Loth_Void_Fraction`, Rust name `huq_loth_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Void_Slip.Result := Void_Slip.Huq_Loth_Void_Fraction
  (X => 0.2,
   Ph => Ph);
```

### `Baroczy_Void_Fraction`

**In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

**Ada call:** `Ricemath_Fluid_Twophase.Void_Slip.Baroczy_Void_Fraction`, Rust name `baroczy_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type, for example at quality 0 (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Void_Slip.Result := Void_Slip.Baroczy_Void_Fraction
  (X => 0.2,
   Ph => Ph);
```

### `Drift_Flux_Void_Fraction`

**In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

**Ada call:** `Ricemath_Fluid_Twophase.Void_Drift.Drift_Flux_Void_Fraction`, Rust name `drift_flux_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.
- `Mass_Flux`: a `Real`.
- `C0`: a `Real`.
- `Drift_Velocity`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Void_Drift.Result := Void_Drift.Drift_Flux_Void_Fraction
  (X => 0.2,
   Ph => Ph,
   Mass_Flux => 300.0,
   C0 => 1.2,
   Drift_Velocity => 0.2);
```

### `Rouhani_Axelsson_Void_Fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

**Ada call:** `Ricemath_Fluid_Twophase.Void_Drift.Rouhani_Axelsson_Void_Fraction`, Rust name `rouhani_axelsson_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.
- `Sigma`: a `Real`.
- `Mass_Flux`: a `Real`.
- `G`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0 (9.81 on Earth).

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Void_Drift.Result := Void_Drift.Rouhani_Axelsson_Void_Fraction
  (X => 0.2,
   Ph => Ph,
   Sigma => 0.05,
   Mass_Flux => 300.0,
   G => 9.81);
```

### `Gregory_Scott_Void_Fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

**Ada call:** `Ricemath_Fluid_Twophase.Void_Drift.Gregory_Scott_Void_Fraction`, Rust name `gregory_scott_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Void_Drift.Result := Void_Drift.Gregory_Scott_Void_Fraction
  (X => 0.2,
   Ph => Ph);
```

### `Nicklin_Wilkes_Davidson_Void_Fraction`

**In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

**Ada call:** `Ricemath_Fluid_Twophase.Void_Drift.Nicklin_Wilkes_Davidson_Void_Fraction`, Rust name `nicklin_wilkes_davidson_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.
- `Mass_Flux`: a `Real`.
- `Diameter`: a `Real`.
- `G`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Void_Drift.Result := Void_Drift.Nicklin_Wilkes_Davidson_Void_Fraction
  (X => 0.2,
   Ph => Ph,
   Mass_Flux => 300.0,
   Diameter => 0.02,
   G => 9.81);
```

### `Dix_Void_Fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

**Ada call:** `Ricemath_Fluid_Twophase.Void_Drift.Dix_Void_Fraction`, Rust name `dix_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.
- `Sigma`: a `Real`.
- `Mass_Flux`: a `Real`.
- `G`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Void_Drift.Result := Void_Drift.Dix_Void_Fraction
  (X => 0.2,
   Ph => Ph,
   Sigma => 0.05,
   Mass_Flux => 300.0,
   G => 9.81);
```

### `Rouhani_Axelsson_2_Void_Fraction`

**In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

**Ada call:** `Ricemath_Fluid_Twophase.Void_Drift.Rouhani_Axelsson_2_Void_Fraction`, Rust name `rouhani_axelsson_2_void_fraction`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.
- `Sigma`: a `Real`.
- `Mass_Flux`: a `Real`.
- `Diameter`: a `Real`.
- `G`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Void_Drift.Result := Void_Drift.Rouhani_Axelsson_2_Void_Fraction
  (X => 0.2,
   Ph => Ph,
   Sigma => 0.05,
   Mass_Flux => 300.0,
   Diameter => 0.02,
   G => 9.81);
```

### `Drift_Flux_Quality`

**In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

**Ada call:** `Ricemath_Fluid_Twophase.Flow.Drift_Flux_Quality`, Rust name `drift_flux_quality`.

**Parameters:**
- `Alpha`: a `Real`.
- `Ph`: a `Phases` value.
- `Mass_Flux`: a `Real`.
- `C0`: a `Real`.
- `Drift_Velocity`: a `Real`.

**Inputs, units and limits:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter, no unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The quality, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). No quality gives that void fraction, or the quality would be more than 1 (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Flow.Result := Flow.Drift_Flux_Quality
  (Alpha => 0.6,
   Ph => Ph,
   Mass_Flux => 300.0,
   C0 => 1.2,
   Drift_Velocity => 0.2);
```

### `Total_Superficial_Velocity`

**In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

**Ada call:** `Ricemath_Fluid_Twophase.Flow.Total_Superficial_Velocity`, Rust name `total_superficial_velocity`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.
- `Mass_Flux`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The total superficial velocity, in m/s.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Flow.Result := Flow.Total_Superficial_Velocity
  (X => 0.2,
   Ph => Ph,
   Mass_Flux => 300.0);
```

### `Superficial_Gas_Velocity`

**In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Ada call:** `Ricemath_Fluid_Twophase.Flow.Superficial_Gas_Velocity`, Rust name `superficial_gas_velocity`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.
- `Mass_Flux`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial gas velocity, in m/s.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Flow.Result := Flow.Superficial_Gas_Velocity
  (X => 0.2,
   Ph => Ph,
   Mass_Flux => 300.0);
```

### `Superficial_Liquid_Velocity`

**In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Ada call:** `Ricemath_Fluid_Twophase.Flow.Superficial_Liquid_Velocity`, Rust name `superficial_liquid_velocity`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.
- `Mass_Flux`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial liquid velocity, in m/s.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Flow.Result := Flow.Superficial_Liquid_Velocity
  (X => 0.2,
   Ph => Ph,
   Mass_Flux => 300.0);
```

### `Equilibrium_Quality`

**In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

**Ada call:** `Ricemath_Fluid_Twophase.Flow.Equilibrium_Quality`, Rust name `equilibrium_quality`.

**Parameters:**
- `Enthalpy`: a `Real`.
- `H_Liquid`: a `Real`.
- `H_Gas`: a `Real`.

**Inputs, units and limits:**
- `enthalpy`: the enthalpy of the mixture, in J/kg. Any finite number.
- `h_liquid`: the enthalpy of the liquid, in J/kg. Any finite number.
- `h_gas`: the enthalpy of the gas, in J/kg. It must be more than `h_liquid`.

**Result:** The quality, no unit. It is not limited to the range 0 to 1.

**Errors:** An input is not finite (`Invalid_Input`). `h_gas` is not more than `h_liquid`, or the result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Flow.Result := Flow.Equilibrium_Quality
  (Enthalpy => 3.0E5,
   H_Liquid => 2.0E5,
   H_Gas => 2.7E6);
```

### `Slip_Quality`

**In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

**Ada call:** `Ricemath_Fluid_Twophase.Flow.Slip_Quality`, Rust name `slip_quality`.

**Parameters:**
- `Alpha`: a `Real`.
- `Ph`: a `Phases` value.
- `Slip`: a `Real`.

**Inputs, units and limits:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The quality, no unit, from 0 to 1.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Flow.Result := Flow.Slip_Quality
  (Alpha => 0.6,
   Ph => Ph,
   Slip => 2.0);
```

### `Slip_Ratio`

**In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

**Ada call:** `Ricemath_Fluid_Twophase.Flow.Slip_Ratio`, Rust name `slip_ratio`.

**Parameters:**
- `X`: a `Real`.
- `Alpha`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. More than 0 and less than 1.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The slip ratio, no unit.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Flow.Result := Flow.Slip_Ratio
  (X => 0.2,
   Alpha => 0.6,
   Ph => Ph);
```

### `Friction_Gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

**Ada call:** `Ricemath_Fluid_Twophase.Gradient.Friction_Gradient`, Rust name `friction_gradient`.

**Parameters:**
- `Darcy_F`: a `Real`.
- `Mass_Flux`: a `Real`.
- `Diameter`: a `Real`.
- `Density`: a `Real`.

**Inputs, units and limits:**
- `darcy_f`: the Darcy friction factor, no unit. More than 0.
- `mass_flux`: the mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `density`: the density of the fluid, in kg/m³. More than 0.

**Result:** The friction pressure gradient, in Pa/m.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Gradient.Result := Gradient.Friction_Gradient
  (Darcy_F => 0.02,
   Mass_Flux => 300.0,
   Diameter => 0.02,
   Density => 500.0);
```

### `Martinelli_Parameter`

**In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

**Ada call:** `Ricemath_Fluid_Twophase.Chisholm.Martinelli_Parameter`, Rust name `martinelli_parameter`.

**Parameters:**
- `Dp_Liquid`: a `Real`.
- `Dp_Gas`: a `Real`.

**Inputs, units and limits:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. More than 0.

**Result:** The Martinelli parameter, no unit.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Chisholm.Result := Chisholm.Martinelli_Parameter
  (Dp_Liquid => 1000.0,
   Dp_Gas => 400.0);
```

### `Chisholm_Liquid_Multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

**Ada call:** `Ricemath_Fluid_Twophase.Chisholm.Chisholm_Liquid_Multiplier`, Rust name `chisholm_liquid_multiplier`.

**Parameters:**
- `Martinelli`: a `Real`.
- `C`: a `Real`.

**Inputs, units and limits:**
- `martinelli`: the Martinelli parameter, no unit. More than 0.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5).

**Result:** The liquid multiplier, no unit.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Chisholm.Result := Chisholm.Chisholm_Liquid_Multiplier
  (Martinelli => 1.5,
   C => 20.0);
```

### `Chisholm_Gas_Multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

**Ada call:** `Ricemath_Fluid_Twophase.Chisholm.Chisholm_Gas_Multiplier`, Rust name `chisholm_gas_multiplier`.

**Parameters:**
- `Martinelli`: a `Real`.
- `C`: a `Real`.

**Inputs, units and limits:**
- `martinelli`: the Martinelli parameter, no unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`.

**Result:** The gas multiplier, no unit.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Chisholm.Result := Chisholm.Chisholm_Gas_Multiplier
  (Martinelli => 1.5,
   C => 20.0);
```

### `Lockhart_Martinelli_Gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

**Ada call:** `Ricemath_Fluid_Twophase.Chisholm.Lockhart_Martinelli_Gradient`, Rust name `lockhart_martinelli_gradient`.

**Parameters:**
- `Dp_Liquid`: a `Real`.
- `Dp_Gas`: a `Real`.
- `C`: a `Real`.

**Inputs, units and limits:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Chisholm.Result := Chisholm.Lockhart_Martinelli_Gradient
  (Dp_Liquid => 1000.0,
   Dp_Gas => 400.0,
   C => 20.0);
```

### `Chisholm_B_Coefficient`

**In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

**Ada call:** `Ricemath_Fluid_Twophase.Chisholm.Chisholm_B_Coefficient`, Rust name `chisholm_b_coefficient`.

**Parameters:**
- `Gamma`: a `Real`.
- `Mass_Flux`: a `Real`.

**Inputs, units and limits:**
- `gamma`: the square root of the gas-only gradient divided by the square root of the liquid-only gradient, no unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The coefficient B, no unit.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Chisholm.Result := Chisholm.Chisholm_B_Coefficient
  (Gamma => 5.0,
   Mass_Flux => 300.0);
```

### `Chisholm_B_Multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

**Ada call:** `Ricemath_Fluid_Twophase.Chisholm.Chisholm_B_Multiplier`, Rust name `chisholm_b_multiplier`.

**Parameters:**
- `X`: a `Real`.
- `Dp_Liquid_Only`: a `Real`.
- `Dp_Gas_Only`: a `Real`.
- `Mass_Flux`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The multiplier, no unit.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Chisholm.Result := Chisholm.Chisholm_B_Multiplier
  (X => 0.2,
   Dp_Liquid_Only => 1000.0,
   Dp_Gas_Only => 400.0,
   Mass_Flux => 300.0);
```

### `Chisholm_B_Gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

**Ada call:** `Ricemath_Fluid_Twophase.Chisholm.Chisholm_B_Gradient`, Rust name `chisholm_b_gradient`.

**Parameters:**
- `X`: a `Real`.
- `Dp_Liquid_Only`: a `Real`.
- `Dp_Gas_Only`: a `Real`.
- `Mass_Flux`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Chisholm.Result := Chisholm.Chisholm_B_Gradient
  (X => 0.2,
   Dp_Liquid_Only => 1000.0,
   Dp_Gas_Only => 400.0,
   Mass_Flux => 300.0);
```

### `Friedel_Multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

**Ada call:** `Ricemath_Fluid_Twophase.Friedel.Friedel_Multiplier`, Rust name `friedel_multiplier`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.
- `Sigma`: a `Real`.
- `Mass_Flux`: a `Real`.
- `Diameter`: a `Real`.
- `F_Liquid_Only`: a `Real`.
- `F_Gas_Only`: a `Real`.
- `G`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `f_liquid_only`: the friction factor when all the flow is liquid, no unit. More than 0.
- `f_gas_only`: the friction factor when all the flow is gas, no unit. More than 0. Use the same type of factor (Darcy or Fanning) as for the liquid.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The multiplier, no unit.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Friedel.Result := Friedel.Friedel_Multiplier
  (X => 0.2,
   Ph => Ph,
   Sigma => 0.05,
   Mass_Flux => 300.0,
   Diameter => 0.02,
   F_Liquid_Only => 0.02,
   F_Gas_Only => 0.02,
   G => 9.81);
```

### `Two_Phase_Froude_Number`

**In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

**Ada call:** `Ricemath_Fluid_Twophase.Friedel.Two_Phase_Froude_Number`, Rust name `two_phase_froude_number`.

**Parameters:**
- `Mass_Flux`: a `Real`.
- `Density`: a `Real`.
- `Diameter`: a `Real`.
- `G`: a `Real`.

**Inputs, units and limits:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The Froude number, no unit.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Friedel.Result := Friedel.Two_Phase_Froude_Number
  (Mass_Flux => 300.0,
   Density => 500.0,
   Diameter => 0.02,
   G => 9.81);
```

### `Two_Phase_Weber_Number`

**In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

**Ada call:** `Ricemath_Fluid_Twophase.Friedel.Two_Phase_Weber_Number`, Rust name `two_phase_weber_number`.

**Parameters:**
- `Mass_Flux`: a `Real`.
- `Density`: a `Real`.
- `Diameter`: a `Real`.
- `Sigma`: a `Real`.

**Inputs, units and limits:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.

**Result:** The Weber number, no unit.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Friedel.Result := Friedel.Two_Phase_Weber_Number
  (Mass_Flux => 300.0,
   Density => 500.0,
   Diameter => 0.02,
   Sigma => 0.05);
```

### `Muller_Steinhagen_Heck_Gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

**Ada call:** `Ricemath_Fluid_Twophase.Gradient.Muller_Steinhagen_Heck_Gradient`, Rust name `muller_steinhagen_heck_gradient`.

**Parameters:**
- `X`: a `Real`.
- `Dp_Liquid_Only`: a `Real`.
- `Dp_Gas_Only`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Gradient.Result := Gradient.Muller_Steinhagen_Heck_Gradient
  (X => 0.2,
   Dp_Liquid_Only => 1000.0,
   Dp_Gas_Only => 400.0);
```

### `Gronnerud_Multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

**Ada call:** `Ricemath_Fluid_Twophase.Gradient.Gronnerud_Multiplier`, Rust name `gronnerud_multiplier`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.
- `Mass_Flux`: a `Real`.
- `Diameter`: a `Real`.
- `G`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The multiplier, no unit.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Gradient.Result := Gradient.Gronnerud_Multiplier
  (X => 0.2,
   Ph => Ph,
   Mass_Flux => 300.0,
   Diameter => 0.02,
   G => 9.81);
```

### `Gronnerud_Gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

**Ada call:** `Ricemath_Fluid_Twophase.Gradient.Gronnerud_Gradient`, Rust name `gronnerud_gradient`.

**Parameters:**
- `X`: a `Real`.
- `Ph`: a `Phases` value.
- `Dp_Liquid_Only`: a `Real`.
- `Mass_Flux`: a `Real`.
- `Diameter`: a `Real`.
- `G`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The two-phase friction pressure gradient, in the unit of `dp_liquid_only`.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Gradient.Result := Gradient.Gronnerud_Gradient
  (X => 0.2,
   Ph => Ph,
   Dp_Liquid_Only => 1000.0,
   Mass_Flux => 300.0,
   Diameter => 0.02,
   G => 9.81);
```

### `Void_Weighted_Density`

**In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

**Ada call:** `Ricemath_Fluid_Twophase.Separated.Void_Weighted_Density`, Rust name `void_weighted_density`.

**Parameters:**
- `Alpha`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Separated.Result := Separated.Void_Weighted_Density
  (Alpha => 0.6,
   Ph => Ph);
```

### `Momentum_Density`

**In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

**Ada call:** `Ricemath_Fluid_Twophase.Separated.Momentum_Density`, Rust name `momentum_density`.

**Parameters:**
- `X`: a `Real`.
- `Alpha`: a `Real`.
- `Ph`: a `Phases` value.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Separated.Result := Separated.Momentum_Density
  (X => 0.2,
   Alpha => 0.6,
   Ph => Ph);
```

### `Acceleration_Pressure_Change`

**In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

**Ada call:** `Ricemath_Fluid_Twophase.Separated.Acceleration_Pressure_Change`, Rust name `acceleration_pressure_change`.

**Parameters:**
- `Mass_Flux`: a `Real`.
- `X_In`: a `Real`.
- `Alpha_In`: a `Real`.
- `Ph_In`: a `Phases` value.
- `X_Out`: a `Real`.
- `Alpha_Out`: a `Real`.
- `Ph_Out`: a `Phases` value.

**Inputs, units and limits:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `x_in`: the quality at the inlet, no unit. From 0 to 1, both included.
- `alpha_in`: the void fraction at the inlet, no unit. More than 0 and less than 1.
- `phases_in`: the phase properties at the inlet.
- `x_out`: the quality at the outlet, no unit. From 0 to 1, both included.
- `alpha_out`: the void fraction at the outlet, no unit. More than 0 and less than 1.
- `phases_out`: the phase properties at the outlet.

**Result:** The pressure change, in Pa.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Separated.Result := Separated.Acceleration_Pressure_Change
  (Mass_Flux => 300.0,
   X_In => 0.1,
   Alpha_In => 0.4,
   Ph_In => Ph,
   X_Out => 0.4,
   Alpha_Out => 0.8,
   Ph_Out => Ph);
```

### `Homogeneous_Acceleration_Pressure_Change`

**In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

**Ada call:** `Ricemath_Fluid_Twophase.Separated.Homogeneous_Acceleration_Pressure_Change`, Rust name `homogeneous_acceleration_pressure_change`.

**Parameters:**
- `Mass_Flux`: a `Real`.
- `X_In`: a `Real`.
- `Ph_In`: a `Phases` value.
- `X_Out`: a `Real`.
- `Ph_Out`: a `Phases` value.

**Inputs, units and limits:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `x_in`: the quality at the inlet, no unit. From 0 to 1, both included.
- `phases_in`: the phase properties at the inlet.
- `x_out`: the quality at the outlet, no unit. From 0 to 1, both included.
- `phases_out`: the phase properties at the outlet.

**Result:** The pressure change, in Pa.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Separated.Result := Separated.Homogeneous_Acceleration_Pressure_Change
  (Mass_Flux => 300.0,
   X_In => 0.1,
   Ph_In => Ph,
   X_Out => 0.4,
   Ph_Out => Ph);
```

### `Hydrostatic_Gradient`

**In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

**Ada call:** `Ricemath_Fluid_Twophase.Separated.Hydrostatic_Gradient`, Rust name `hydrostatic_gradient`.

**Parameters:**
- `Alpha`: a `Real`.
- `Ph`: a `Phases` value.
- `G`: a `Real`.
- `Sin_Angle`: a `Real`.

**Inputs, units and limits:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `g`: the acceleration of gravity, in m/s². More than 0.
- `sin_angle`: the sine of the angle of the pipe above horizontal, no unit. From -1 (straight down) to 1 (straight up).

**Result:** The pressure gradient, in Pa/m.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Separated.Result := Separated.Hydrostatic_Gradient
  (Alpha => 0.6,
   Ph => Ph,
   G => 9.81,
   Sin_Angle => 0.5);
```

### `Gas_Velocity`

**In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

**Ada call:** `Ricemath_Fluid_Twophase.Separated.Gas_Velocity`, Rust name `gas_velocity`.

**Parameters:**
- `X`: a `Real`.
- `Alpha`: a `Real`.
- `Ph`: a `Phases` value.
- `Mass_Flux`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The gas speed, in m/s.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Separated.Result := Separated.Gas_Velocity
  (X => 0.2,
   Alpha => 0.6,
   Ph => Ph,
   Mass_Flux => 300.0);
```

### `Liquid_Velocity`

**In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

**Ada call:** `Ricemath_Fluid_Twophase.Separated.Liquid_Velocity`, Rust name `liquid_velocity`.

**Parameters:**
- `X`: a `Real`.
- `Alpha`: a `Real`.
- `Ph`: a `Phases` value.
- `Mass_Flux`: a `Real`.

**Inputs, units and limits:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The liquid speed, in m/s.

**Errors:** An input is not finite or is outside the range above (`Invalid_Input`). The result is too big for the number type (`No_Value`). The function returns the error in `Fault`.

**Example:**

```ada
R : constant Separated.Result := Separated.Liquid_Velocity
  (X => 0.2,
   Alpha => 0.6,
   Ph => Ph,
   Mass_Flux => 300.0);
```

## Not in the Ada library

Not in this language: batch_kernel, homogeneous_density_batch, homogeneous_void_fraction_batch, mcadams_viscosity_batch, slip_void_fraction_batch

The batch functions work on slices. In Ada, call the single function in a loop.

## Release notes

- 0.1.1: the first Ada release. It has all 60 public flow functions, the phases type, the constants and a checked example.

## Licence

MIT or Apache Licence 2.0, at your option. See `LICENSE-MIT` and `LICENSE-APACHE` in the repository.

### `Thom_Void_Fraction`

Estimate void fraction from quality and a supplied Thom factor.

**Ada call:** `Ricemath_Fluid_Twophase.Boiling_Condensation.Thom_Void_Fraction (X, Gamma)`.

**Inputs, units and limits:** x in [0, 1]; gamma > 0; both dimensionless. All inputs must be finite. Published validity ranges are not checked.

**Result:** A `Result` containing void fraction, dimensionless.

**Errors:** `Invalid_Input` names the first invalid argument in call order; `No_Value` means the result is not finite.

**Example:** Instantiate `Boiling_Condensation` with `Float` or `Long_Float` as `Model`, then check `R.Success` before reading `R.Value`.

```ada
R : constant Model.Result := Model.Thom_Void_Fraction (0.5, 1.0);
```

### `Thom_Boiling_Superheat`

Estimate wall superheat for nucleate boiling of water.

**Ada call:** `Ricemath_Fluid_Twophase.Boiling_Condensation.Thom_Boiling_Superheat (Heat_Flux, Pressure)`.

**Inputs, units and limits:** heat_flux >= 0 in W/m²; pressure >= 0 in Pa. All inputs must be finite. Published validity ranges are not checked.

**Result:** A `Result` containing wall superheat in K.

**Errors:** `Invalid_Input` names the first invalid argument in call order; `No_Value` means the result is not finite.

**Example:** Instantiate `Boiling_Condensation` with `Float` or `Long_Float` as `Model`, then check `R.Success` before reading `R.Value`.

```ada
R : constant Model.Result := Model.Thom_Boiling_Superheat (0.0, 1e6);
```

### `Cooper_Pool_Boiling_Htc`

Estimate the pool boiling heat transfer coefficient.

**Ada call:** `Ricemath_Fluid_Twophase.Boiling_Condensation.Cooper_Pool_Boiling_Htc (P_R, Roughness_Um, Molar_Mass, Heat_Flux)`.

**Inputs, units and limits:** 0 < p_r < 1; roughness_um > 0 in micrometres; molar_mass > 0 in g/mol; heat_flux > 0 in W/m². All inputs must be finite. Published validity ranges are not checked.

**Result:** A `Result` containing heat transfer coefficient in W/(m² K).

**Errors:** `Invalid_Input` names the first invalid argument in call order; `No_Value` means the result is not finite.

**Example:** Instantiate `Boiling_Condensation` with `Float` or `Long_Float` as `Model`, then check `R.Success` before reading `R.Value`.

```ada
R : constant Model.Result := Model.Cooper_Pool_Boiling_Htc (0.1, 1.0, 18.015, 5e4);
```

### `Chen_Enhancement_Factor`

Find the convective enhancement factor for Chen boiling.

**Ada call:** `Ricemath_Fluid_Twophase.Boiling_Condensation.Chen_Enhancement_Factor (X_Tt)`.

**Inputs, units and limits:** x_tt > 0, dimensionless Martinelli parameter. All inputs must be finite. Published validity ranges are not checked.

**Result:** A `Result` containing enhancement factor, dimensionless.

**Errors:** `Invalid_Input` names the first invalid argument in call order; `No_Value` means the result is not finite.

**Example:** Instantiate `Boiling_Condensation` with `Float` or `Long_Float` as `Model`, then check `R.Success` before reading `R.Value`.

```ada
R : constant Model.Result := Model.Chen_Enhancement_Factor (25.0);
```

### `Chen_Suppression_Factor`

Find the suppression factor for Chen boiling.

**Ada call:** `Ricemath_Fluid_Twophase.Boiling_Condensation.Chen_Suppression_Factor (Re_Tp)`.

**Inputs, units and limits:** re_tp >= 0, dimensionless two-phase Reynolds number already scaled by the caller. All inputs must be finite. Published validity ranges are not checked.

**Result:** A `Result` containing suppression factor, dimensionless.

**Errors:** `Invalid_Input` names the first invalid argument in call order; `No_Value` means the result is not finite.

**Example:** Instantiate `Boiling_Condensation` with `Float` or `Long_Float` as `Model`, then check `R.Success` before reading `R.Value`.

```ada
R : constant Model.Result := Model.Chen_Suppression_Factor (0.0);
```

### `Nusselt_Vertical_Condensation_Htc`

Estimate heat transfer through a laminar condensate film on a vertical plate.

**Ada call:** `Ricemath_Fluid_Twophase.Boiling_Condensation.Nusselt_Vertical_Condensation_Htc (Rho_Liquid, Rho_Gas, Mu_Liquid, K_Liquid, H_Fg, G, Length, Delta_T)`.

**Inputs, units and limits:** rho_liquid > rho_gas > 0 in kg/m³; mu_liquid > 0 in Pa s; k_liquid > 0 in W/(m K); h_fg > 0 in J/kg; g > 0 in m/s²; length > 0 in m; delta_t > 0 in K. All inputs must be finite. Published validity ranges are not checked.

**Result:** A `Result` containing heat transfer coefficient in W/(m² K).

**Errors:** `Invalid_Input` names the first invalid argument in call order; `No_Value` means the result is not finite.

**Example:** Instantiate `Boiling_Condensation` with `Float` or `Long_Float` as `Model`, then check `R.Success` before reading `R.Value`.

```ada
R : constant Model.Result := Model.Nusselt_Vertical_Condensation_Htc (958.35, 0.5975, 2.82e-4, 0.679, 2.257e6, 9.80665, 1.0, 10.0);
```

### `Shah_Condensation_Htc`

Estimate the heat transfer coefficient during in-tube condensation.

**Ada call:** `Ricemath_Fluid_Twophase.Boiling_Condensation.Shah_Condensation_Htc (H_Liquid, X, P_R)`.

**Inputs, units and limits:** h_liquid >= 0 in W/(m² K); x in [0, 1]; 0 < p_r < 1, dimensionless reduced pressure. All inputs must be finite. Published validity ranges are not checked.

**Result:** A `Result` containing heat transfer coefficient in W/(m² K).

**Errors:** `Invalid_Input` names the first invalid argument in call order; `No_Value` means the result is not finite.

**Example:** Instantiate `Boiling_Condensation` with `Float` or `Long_Float` as `Model`, then check `R.Success` before reading `R.Value`.

```ada
R : constant Model.Result := Model.Shah_Condensation_Htc (500.0, 0.0, 0.2);
```

### `Critical_Pressure_Ratio_Leung`

Find the critical to stagnation pressure ratio.

**Ada call:** `Ricemath_Fluid_Twophase.Critical_Fittings.Critical_Pressure_Ratio_Leung (W)`.

**Inputs, units and limits:** w > 0, dimensionless omega parameter. All inputs must be finite. Published validity ranges are not checked.

**Result:** A `Result` containing pressure ratio, dimensionless.

**Errors:** `Invalid_Input` names the first invalid argument in call order; `No_Value` means the result is not finite.

**Example:** Instantiate `Critical_Fittings` with `Float` or `Long_Float` as `Model`, then check `R.Success` before reading `R.Value`.

```ada
R : constant Model.Result := Model.Critical_Pressure_Ratio_Leung (1.0);
```

### `Critical_Mass_Flux_Leung`

Estimate critical mass flux from the omega model.

**Ada call:** `Ricemath_Fluid_Twophase.Critical_Fittings.Critical_Mass_Flux_Leung (W, P0, Rho0)`.

**Inputs, units and limits:** w > 0, dimensionless; p0 > 0 in Pa; rho0 > 0 in kg/m³. All inputs must be finite. Published validity ranges are not checked.

**Result:** A `Result` containing mass flux in kg/(m² s).

**Errors:** `Invalid_Input` names the first invalid argument in call order; `No_Value` means the result is not finite.

**Example:** Instantiate `Critical_Fittings` with `Float` or `Long_Float` as `Model`, then check `R.Success` before reading `R.Value`.

```ada
R : constant Model.Result := Model.Critical_Mass_Flux_Leung (1.0, 1e6, 800.0);
```

### `Critical_Slip_Ratio_Fauske`

Estimate critical slip using the square root of the density ratio.

**Ada call:** `Ricemath_Fluid_Twophase.Critical_Fittings.Critical_Slip_Ratio_Fauske (Rho_Liquid, Rho_Gas)`.

**Inputs, units and limits:** rho_liquid >= rho_gas > 0, both in kg/m³. All inputs must be finite. Published validity ranges are not checked.

**Result:** A `Result` containing slip ratio, dimensionless.

**Errors:** `Invalid_Input` names the first invalid argument in call order; `No_Value` means the result is not finite.

**Example:** Instantiate `Critical_Fittings` with `Float` or `Long_Float` as `Model`, then check `R.Success` before reading `R.Value`.

```ada
R : constant Model.Result := Model.Critical_Slip_Ratio_Fauske (1000.0, 10.0);
```

### `Critical_Slip_Ratio_Moody`

Estimate critical slip using the cube root of the density ratio.

**Ada call:** `Ricemath_Fluid_Twophase.Critical_Fittings.Critical_Slip_Ratio_Moody (Rho_Liquid, Rho_Gas)`.

**Inputs, units and limits:** rho_liquid >= rho_gas > 0, both in kg/m³. All inputs must be finite. Published validity ranges are not checked.

**Result:** A `Result` containing slip ratio, dimensionless.

**Errors:** `Invalid_Input` names the first invalid argument in call order; `No_Value` means the result is not finite.

**Example:** Instantiate `Critical_Fittings` with `Float` or `Long_Float` as `Model`, then check `R.Success` before reading `R.Value`.

```ada
R : constant Model.Result := Model.Critical_Slip_Ratio_Moody (1.0, 1.0);
```

### `Fitting_Multiplier_Homogeneous`

Estimate a two-phase fitting pressure multiplier.

**Ada call:** `Ricemath_Fluid_Twophase.Critical_Fittings.Fitting_Multiplier_Homogeneous (X, Rho_Liquid, Rho_Gas)`.

**Inputs, units and limits:** x in [0, 1], dimensionless; rho_liquid >= rho_gas > 0 in kg/m³. All inputs must be finite. Published validity ranges are not checked.

**Result:** A `Result` containing pressure multiplier, dimensionless.

**Errors:** `Invalid_Input` names the first invalid argument in call order; `No_Value` means the result is not finite.

**Example:** Instantiate `Critical_Fittings` with `Float` or `Long_Float` as `Model`, then check `R.Success` before reading `R.Value`.

```ada
R : constant Model.Result := Model.Fitting_Multiplier_Homogeneous (0.0, 1000.0, 1.0);
```

### `Fitting_Multiplier_Chisholm`

Estimate a fitting pressure multiplier with a supplied Chisholm coefficient.

**Ada call:** `Ricemath_Fluid_Twophase.Critical_Fittings.Fitting_Multiplier_Chisholm (X, Rho_Liquid, Rho_Gas, B)`.

**Inputs, units and limits:** x in [0, 1]; rho_liquid >= rho_gas > 0 in kg/m³; b >= 0, dimensionless. All inputs must be finite. Published validity ranges are not checked.

**Result:** A `Result` containing pressure multiplier, dimensionless.

**Errors:** `Invalid_Input` names the first invalid argument in call order; `No_Value` means the result is not finite.

**Example:** Instantiate `Critical_Fittings` with `Float` or `Long_Float` as `Model`, then check `R.Success` before reading `R.Value`.

```ada
R : constant Model.Result := Model.Fitting_Multiplier_Chisholm (1.0, 1000.0, 1.0, 5.0);
```

## Numbers with a measured uncertainty (Void_Slip)

The eight `Void_Slip` functions have a second form that takes `Measured` inputs (a value and a `Std_Dev`).
The plain form is unchanged: it has the same signature, errors, result bits and speed as before.

**Measured call:** the inputs follow the order of the plain call. `Measured_Phases` holds the four properties, each as `Measured`. The correlation of the inputs is identity unless you pass a 5 × 5 `Correlation_Matrix` as the last argument. The call goes to the C `_propagate` export of the capi crate, so the program links the capi library.

**Result:** a `Measured.Outcome`. When `Success` is true, `Data` holds the value, `Std_Dev`, the gradient (one entry for each input) and a `Note`. `Measured.Note_Of` gives the note: `Near_Limit` (success; `Input` is the position of the input, 1 for x) or `Unavailable`. Reading `Value` or `Std_Dev` of an unavailable output raises `Measured.Unavailable_Value`. `Measured.Image` shows the value, the deviation and the note as text. When `Success` is false, `Failure` holds the error of the plain call, or an `Invalid_Input` that names `std_dev` or `corr`.

```ada
R : constant Model.M.Outcome := Model.Zivi_Void_Fraction ((0.3, 0.01), Phases_Measured);
--  R.Data: Measured.Value, Measured.Std_Dev, Measured.Gradient, Measured.Image (R.Data, Model.Input_Names)
```

**Example of a plain call and a call with an uncertainty** (`Slip_Ratio`, in the package `Flow`; the inputs follow the order of the plain call):

```ada
--  Plain call: numbers in, a Result out. It has not changed.
Plain : constant Model.Result := Model.Slip_Ratio (0.3, 0.5, Phases);
--  Call with an uncertainty: each input is (value, std_dev); the outcome holds value, std_dev, gradient and note.
Meas : constant Model.M.Outcome := Model.Slip_Ratio ((0.3, 0.01), (0.5, 0.02), Phases_Measured);
```

A test for this form is `ada/tests/measured/measured_tests.adb` (project `measured_tests.gpr`). The same form now exists for 24 more functions, in the packages `Separated`, `Boiling_Condensation`, `Chisholm`, `Critical_Fittings`, `Void_Drift`, `Flow`, `Gradient` and `Friedel`: `acceleration_pressure_change`, `chen_enhancement_factor`, `chen_suppression_factor`, `chisholm_b_coefficient`, `chisholm_b_gradient`, `chisholm_b_multiplier`, `chisholm_gas_multiplier`, `chisholm_liquid_multiplier`, `cooper_pool_boiling_htc`, `critical_mass_flux_leung`, `critical_pressure_ratio_leung`, `critical_slip_ratio_fauske`, `critical_slip_ratio_moody`, `dix_void_fraction`, `drift_flux_quality`, `drift_flux_void_fraction`, `equilibrium_quality`, `fitting_multiplier_chisholm`, `fitting_multiplier_homogeneous`, `friction_gradient`, `friedel_multiplier`, `gas_velocity`, `gregory_scott_void_fraction` and `gronnerud_gradient`. Inputs follow the order of the plain call; each `Measured_Phases` value counts as four inputs (rho_liquid, rho_gas, mu_liquid, mu_gas). The value of a new form has the bits of the Rust core. For `cooper_pool_boiling_htc` and `critical_slip_ratio_moody` the Ada plain call can differ from that value by a few ulp. The other 23 functions with a `_u` or `_propagate` form also have it now: `gronnerud_multiplier`, `homogeneous_acceleration_pressure_change`, `hydrostatic_gradient`, `liquid_velocity`, `lockhart_martinelli_gradient`, `martinelli_parameter`, `momentum_density`, `muller_steinhagen_heck_gradient`, `nicklin_wilkes_davidson_void_fraction`, `nusselt_vertical_condensation_htc`, `rouhani_axelsson_2_void_fraction`, `rouhani_axelsson_void_fraction`, `shah_condensation_htc`, `slip_quality`, `slip_ratio`, `superficial_gas_velocity`, `superficial_liquid_velocity`, `thom_boiling_superheat`, `thom_void_fraction`, `total_superficial_velocity`, `two_phase_froude_number`, `two_phase_weber_number` and `void_weighted_density`. When the Rust core has no slope for an uncertain input (for example `thom_boiling_superheat` with an uncertain heat flux of 0), the call gives `Success = False` with a `No_Value` error, not a number. `python3 -I tools/check_ada_uncertain.py` prints nothing and exits 0 when no form is missing.

## Technical notes

The tool `tools/check_ada_uncertain.py` runs in `tools/gate.sh`. It fails when a function with an uncertainty form in the C header has no such form in `ada/`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
