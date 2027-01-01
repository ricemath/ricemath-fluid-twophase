**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/vb/README.md)

# ricemath-fluid-twophase for C# and .NET

This library gives you the pressure drop, the void fraction and other values for a mix of gas and liquid in a pipe. The .NET assembly `RiceMath.FluidTwophase` calls the C library of this project. You call ordinary static methods of the class `FluidTwophase`, from C#, F# or Visual Basic.

## Install

You need .NET 10 or newer. The package uses no other package.

Install version 0.1.2 with `dotnet add package RiceMath.FluidTwophase`. If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-fluid-twophase-capi`
2. Build the project: `dotnet build csharp/src/RiceMath.FluidTwophase.csproj`
3. In your own project, reference it: `dotnet add reference csharp/src/RiceMath.FluidTwophase.csproj`
4. Set the environment variable `RICEMATH_FLUID_TWOPHASE_LIB` to the full path of the C library that step 1 made, in `target/release/`.

The package holds the C library, so you install nothing else.

The package holds the C library in `runtimes/<rid>/native/` for these platforms: linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The platform win-arm64 is not built (the C release builds no Windows ARM64 library), so the package has no library for it; use the environment variable below there.

The assembly needs the C library `ricemath_fluid_twophase_capi`: the file `libricemath_fluid_twophase_capi.so` on Linux, `libricemath_fluid_twophase_capi.dylib` on macOS and `ricemath_fluid_twophase_capi.dll` on Windows. The loader looks in this order:

1. The file named by the environment variable `RICEMATH_FLUID_TWOPHASE_LIB`.
2. The file `runtimes/<platform>/native/<file>` next to your program.
3. The system search of your platform.

When none of them works, the error message names the variable and the expected file name.

## Example

```csharp
using System.Globalization;
using RiceMath.FluidTwophase;

Phases water = FluidTwophase.PhasesNew(1000.0, 1.0, 1.0e-3, 1.0e-5);
double alpha = FluidTwophase.HomogeneousVoidFraction(0.5, water);
Console.WriteLine(alpha.ToString("F6", CultureInfo.InvariantCulture));
```

Output:

```
0.999001
```

The mass fraction of gas is 0.5. Half of the mass is gas, and the gas is 1000 times lighter. So the gas fills 99.9 percent of the pipe.

The same call in F#:

```fsharp
open System.Globalization
open RiceMath.FluidTwophase

let water = FluidTwophase.PhasesNew(1000.0, 1.0, 1.0e-3, 1.0e-5)
let alpha = FluidTwophase.HomogeneousVoidFraction(0.5, water)
printfn "%s" (alpha.ToString("F6", CultureInfo.InvariantCulture))
```

The same call in Visual Basic:

```vb
Imports System.Globalization
Imports RiceMath.FluidTwophase

Module Example
    Sub Main()
        Dim water As Phases = FluidTwophase.PhasesNew(1000.0, 1.0, 0.001, 0.00001)
        Dim alpha As Double = FluidTwophase.HomogeneousVoidFraction(0.5, water)
        Console.WriteLine(alpha.ToString("F6", CultureInfo.InvariantCulture))
    End Sub
End Module
```

Both print `0.999001`.

## How to read an error

When the C library rejects an input, the method throws `FluidTwophaseException`. A status number of the C library never reaches you. The exception has these parts:

- `Kind`: an `ErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
- `InputPosition`: the zero-based place of the bad input, or -1 when no input is named.
- `Field`: the name of the bad value. For the four numbers of a `Phases` value, it names the number.
- `Reason`: a short text from the library.
- `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`: more facts, or `null` when the library gives none.

```csharp
try
{
    FluidTwophase.HomogeneousVoidFraction(2.0, water);
}
catch (FluidTwophaseException e)
{
    Console.WriteLine($"{e.Kind} {e.InputPosition}");
}
```

Output (with `water` from the example above):

```
InvalidInput 0
```

The program does not stop. The quality `x` must be from 0 to 1.

## Numbers with an uncertainty

Plain calls do not change: the same signature, the same result bits and the same errors. This section is only for a caller who has measured inputs.

To go from the plain call to the uncertain call, pass one `Measured(value, stdDev)` for each input, in the order of the plain method. For a function that takes `Phases`, pass the four properties (`rhoLiquid`, `rhoGas`, `muLiquid`, `muGas`) one by one. `Measured.Exact(x)` is an exact input. `stdDev` has the unit of its input; for a temperature it is a difference.

```csharp
using System.Globalization;
using RiceMath.FluidTwophase;

// Plain call
double alpha = FluidTwophase.ThomVoidFraction(0.3, 20.0);
Console.WriteLine(alpha.ToString("F6", CultureInfo.InvariantCulture));

// Call with measured inputs
MeasuredResult r = FluidTwophase.ThomVoidFraction(new Measured(0.3, 0.003), new Measured(20.0, 0.2));
Console.WriteLine(r.Value.ToString("F6", CultureInfo.InvariantCulture) + " ± " + r.StdDev.ToString("F6", CultureInfo.InvariantCulture));
```

Output:

```
0.895522
0.895522 ± 0.001632
```

`r.Value` has the same bits as the plain result. `r.Gradient` holds the partial derivatives, one for each input. For arrays and a correlation matrix, use the method with the ending `Propagate`, for example `ThomVoidFractionPropagate(values, stdDevs, correlation)`. The correlation matrix is `double[,]`, or `null` for independent inputs.

A warning `near_limit` means that the nominal value plus or minus 2 standard deviations leaves the range of an input. The result is complete; the warning names the input:

```csharp
MeasuredResult near = FluidTwophase.ThomVoidFraction(new Measured(0.99, 0.01), Measured.Exact(20.0));
Console.WriteLine(near.Value.ToString("F6", CultureInfo.InvariantCulture) + " ± " + near.StdDev.ToString("F6", CultureInfo.InvariantCulture) + " warnings=[" + string.Join(", ", near.Warnings) + "]");
```

Output:

```
0.999495 ± 0.000510 warnings=[near_limit (x)]
```

`ToString()` of the result shows the warnings. If an output is unavailable (the result jumps at a seam of its formula), `IsAvailable` is `false` and to read `Value` or `StdDev` throws `FluidTwophaseException` with kind `ErrorKind.Unavailable` and the reason. A `stdDev` that is negative, infinite or NaN throws `FluidTwophaseException` that names `std_dev`.

## Functions that are not C# methods

Each other function of the C header is a C# method. These are not, for the reasons given:

- `ErrorKind`: the C function turns a status number into a kind number. C# gives you the kind as the enum `ErrorKind` and never shows a status number.
- `ErrorKindName`: the C function gives the name of a kind number. Use `ErrorKind.ToString()`.
- The library has no function that takes a slice or a callback, so no method needs a `ReadOnlySpan` or a delegate.

## Functions

Each function has a `double` form and a `float` form with the same name. An input named `phases` is a `Phases` value (a `PhasesF32` value in the `float` form). Make it with `PhasesNew`.

Each function has a `double` form and a `float` form with the same name. An input named `phases` is a `Phases` value (a `PhasesF32` value in the `float` form). Make it with `PhasesNew`.

### PhasesNew

**In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.

**Inputs:**
- `rho_liquid`: the density of the liquid, in kg/m³. More than 0.
- `rho_gas`: the density of the gas, in kg/m³. More than 0 and less than `rho_liquid`.
- `mu_liquid`: the dynamic viscosity of the liquid, in Pa s. More than 0.
- `mu_gas`: the dynamic viscosity of the gas, in Pa s. More than 0 and not more than `mu_liquid`.

**Result:** A `Phases` value. The properties `RhoLiquid`, `RhoGas`, `MuLiquid` and `MuGas` give the four numbers back.

**C#:** `public static Phases PhasesNew(double rhoLiquid, double rhoGas, double muLiquid, double muGas)`

### HomogeneousVoidFraction

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double HomogeneousVoidFraction(double x, Phases phases)`

### HomogeneousDensity

**In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture density, in the density unit of `phases` (for example kg/m³).

**C#:** `public static double HomogeneousDensity(double x, Phases phases)`

### McadamsViscosity

**In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).

**C#:** `public static double McadamsViscosity(double x, Phases phases)`

### LockhartMartinelliXtt

**In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

**Inputs:**
- `x`: the quality, no unit. More than 0 and not more than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The Lockhart-Martinelli parameter `Xtt`, no unit.

**C#:** `public static double LockhartMartinelliXtt(double x, Phases phases)`

### SlipVoidFraction

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double SlipVoidFraction(double x, Phases phases, double slip)`

### ZiviVoidFraction

**In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double ZiviVoidFraction(double x, Phases phases)`

### ChisholmVoidFraction

**In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double ChisholmVoidFraction(double x, Phases phases)`

### SmithVoidFraction

**In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double SmithVoidFraction(double x, Phases phases)`

### ArmandVoidFraction

**In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double ArmandVoidFraction(double x, Phases phases)`

### LockhartMartinelliVoidFraction

**In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double LockhartMartinelliVoidFraction(double x, Phases phases)`

### MartinelliParameter

**In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. More than 0.

**Result:** The Martinelli parameter, no unit.

**C#:** `public static double MartinelliParameter(double dpLiquid, double dpGas)`

### ChisholmLiquidMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. More than 0.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5).

**Result:** The liquid multiplier, no unit.

**C#:** `public static double ChisholmLiquidMultiplier(double martinelli, double c)`

### ChisholmGasMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`.

**Result:** The gas multiplier, no unit.

**C#:** `public static double ChisholmGasMultiplier(double martinelli, double c)`

### LockhartMartinelliGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**C#:** `public static double LockhartMartinelliGradient(double dpLiquid, double dpGas, double c)`

### EquilibriumQuality

**In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

**Inputs:**
- `enthalpy`: the enthalpy of the mixture, in J/kg. Any finite number.
- `h_liquid`: the enthalpy of the liquid, in J/kg. Any finite number.
- `h_gas`: the enthalpy of the gas, in J/kg. It must be more than `h_liquid`.

**Result:** The quality, no unit. It is not limited to the range 0 to 1.

**C#:** `public static double EquilibriumQuality(double enthalpy, double hLiquid, double hGas)`

### TwoPhaseFroudeNumber

**In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The Froude number, no unit.

**C#:** `public static double TwoPhaseFroudeNumber(double massFlux, double density, double diameter, double g)`

### TwoPhaseWeberNumber

**In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.

**Result:** The Weber number, no unit.

**C#:** `public static double TwoPhaseWeberNumber(double massFlux, double density, double diameter, double sigma)`

### FrictionGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

**Inputs:**
- `darcy_f`: the Darcy friction factor, no unit. More than 0.
- `mass_flux`: the mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `density`: the density of the fluid, in kg/m³. More than 0.

**Result:** The friction pressure gradient, in Pa/m.

**C#:** `public static double FrictionGradient(double darcyF, double massFlux, double diameter, double density)`

### MullerSteinhagenHeckGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**C#:** `public static double MullerSteinhagenHeckGradient(double x, double dpLiquidOnly, double dpGasOnly)`

### SuperficialGasVelocity

**In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial gas velocity, in m/s.

**C#:** `public static double SuperficialGasVelocity(double x, Phases phases, double massFlux)`

### SuperficialLiquidVelocity

**In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial liquid velocity, in m/s.

**C#:** `public static double SuperficialLiquidVelocity(double x, Phases phases, double massFlux)`

### SlipQuality

**In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The quality, no unit, from 0 to 1.

**C#:** `public static double SlipQuality(double alpha, Phases phases, double slip)`

### SlipRatio

**In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

**Inputs:**
- `x`: the quality, no unit. More than 0 and less than 1.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The slip ratio, no unit.

**C#:** `public static double SlipRatio(double x, double alpha, Phases phases)`

### FriedelMultiplier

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

**C#:** `public static double FriedelMultiplier(double x, Phases phases, double sigma, double massFlux, double diameter, double fLiquidOnly, double fGasOnly, double g)`

### VoidWeightedDensity

**In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**C#:** `public static double VoidWeightedDensity(double alpha, Phases phases)`

### MomentumDensity

**In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**C#:** `public static double MomentumDensity(double x, double alpha, Phases phases)`

### HydrostaticGradient

**In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `g`: the acceleration of gravity, in m/s². More than 0.
- `sin_angle`: the sine of the angle of the pipe above horizontal, no unit. From -1 (straight down) to 1 (straight up).

**Result:** The pressure gradient, in Pa/m.

**C#:** `public static double HydrostaticGradient(double alpha, Phases phases, double g, double sinAngle)`

### GasVelocity

**In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The gas speed, in m/s.

**C#:** `public static double GasVelocity(double x, double alpha, Phases phases, double massFlux)`

### LiquidVelocity

**In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The liquid speed, in m/s.

**C#:** `public static double LiquidVelocity(double x, double alpha, Phases phases, double massFlux)`

### DriftFluxVoidFraction

**In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double DriftFluxVoidFraction(double x, Phases phases, double massFlux, double c0, double driftVelocity)`

### RouhaniAxelssonVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0 (9.81 on Earth).

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double RouhaniAxelssonVoidFraction(double x, Phases phases, double sigma, double massFlux, double g)`

### ChisholmBCoefficient

**In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

**Inputs:**
- `gamma`: the square root of the gas-only gradient divided by the square root of the liquid-only gradient, no unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The coefficient B, no unit.

**C#:** `public static double ChisholmBCoefficient(double gamma, double massFlux)`

### ChisholmBMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The multiplier, no unit.

**C#:** `public static double ChisholmBMultiplier(double x, double dpLiquidOnly, double dpGasOnly, double massFlux)`

### ChisholmBGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**C#:** `public static double ChisholmBGradient(double x, double dpLiquidOnly, double dpGasOnly, double massFlux)`

### DriftFluxQuality

**In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter, no unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The quality, no unit, from 0 to 1.

**C#:** `public static double DriftFluxQuality(double alpha, Phases phases, double massFlux, double c0, double driftVelocity)`

### TotalSuperficialVelocity

**In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The total superficial velocity, in m/s.

**C#:** `public static double TotalSuperficialVelocity(double x, Phases phases, double massFlux)`

### ThomVoidFraction

**In plain words:** Calls the C function `thom_void_fraction`.

### ThomBoilingSuperheat

**In plain words:** Calls the C function `thom_boiling_superheat`.

### CooperPoolBoilingHtc

**In plain words:** Calls the C function `cooper_pool_boiling_htc`.

### ChenEnhancementFactor

**In plain words:** Calls the C function `chen_enhancement_factor`.

### ChenSuppressionFactor

**In plain words:** Calls the C function `chen_suppression_factor`.

### NusseltVerticalCondensationHtc

**In plain words:** Calls the C function `nusselt_vertical_condensation_htc`.

### ShahCondensationHtc

**In plain words:** Calls the C function `shah_condensation_htc`.

### CriticalPressureRatioLeung

**In plain words:** Calls the C function `critical_pressure_ratio_leung`.

### CriticalMassFluxLeung

**In plain words:** Calls the C function `critical_mass_flux_leung`.

### CriticalSlipRatioFauske

**In plain words:** Calls the C function `critical_slip_ratio_fauske`.

### CriticalSlipRatioMoody

**In plain words:** Calls the C function `critical_slip_ratio_moody`.

### FittingMultiplierHomogeneous

**In plain words:** Calls the C function `fitting_multiplier_homogeneous`.

### FittingMultiplierChisholm

**In plain words:** Calls the C function `fitting_multiplier_chisholm`.

### GronnerudMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The multiplier, no unit.

**C#:** `public static double GronnerudMultiplier(double x, Phases phases, double massFlux, double diameter, double g)`

### GronnerudGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The two-phase friction pressure gradient, in the unit of `dp_liquid_only`.

**C#:** `public static double GronnerudGradient(double x, Phases phases, double dpLiquidOnly, double massFlux, double diameter, double g)`

### AccelerationPressureChange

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

**C#:** `public static double AccelerationPressureChange(double massFlux, double xIn, double alphaIn, Phases phasesIn, double xOut, double alphaOut, Phases phasesOut)`

### HomogeneousAccelerationPressureChange

**In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `x_in`: the quality at the inlet, no unit. From 0 to 1, both included.
- `phases_in`: the phase properties at the inlet.
- `x_out`: the quality at the outlet, no unit. From 0 to 1, both included.
- `phases_out`: the phase properties at the outlet.

**Result:** The pressure change, in Pa.

**C#:** `public static double HomogeneousAccelerationPressureChange(double massFlux, double xIn, Phases phasesIn, double xOut, Phases phasesOut)`

### GregoryScottVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double GregoryScottVoidFraction(double x, Phases phases)`

### NicklinWilkesDavidsonVoidFraction

**In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double NicklinWilkesDavidsonVoidFraction(double x, Phases phases, double massFlux, double diameter, double g)`

### DixVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double DixVoidFraction(double x, Phases phases, double sigma, double massFlux, double g)`

### RouhaniAxelsson2VoidFraction

**In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double RouhaniAxelsson2VoidFraction(double x, Phases phases, double sigma, double massFlux, double diameter, double g)`

### FauskeVoidFraction

**In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double FauskeVoidFraction(double x, Phases phases)`

### HuqLothVoidFraction

**In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double HuqLothVoidFraction(double x, Phases phases)`

### BaroczyVoidFraction

**In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**C#:** `public static double BaroczyVoidFraction(double x, Phases phases)`

Not in this language: batch_kernel, homogeneous_density_batch, homogeneous_void_fraction_batch, mcadams_viscosity_batch, slip_void_fraction_batch (these functions are in the Rust library only).

## Release notes

- 0.1: the first C# release. All functions of the C library as static methods, with `double` and `float` forms.

More: https://github.com/ricemath/ricemath-fluid-twophase/tree/main/csharp

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## C number forms

The C header also declares these forms for functions that have a plain C form:

- `*_ratio`: the forms of this language come with its own task.
- `*_i64`: the forms of this language come with its own task.

The coverage test checks these exceptions and still requires every plain and float C# method.
