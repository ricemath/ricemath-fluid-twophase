**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/vb/README.md)

# ricemath-fluid-twophase for Swift

This library gives you the pressure drop, the void fraction and other values for a mix of gas and liquid in a pipe. The Swift package `RiceMathFluidTwophase` calls the C library of this project. You call ordinary Swift functions. Every function has a `Double` form and a `Float` form. Most functions also have a form for numbers with a standard deviation.

## Install

You need Swift 6 on Linux. The package has no other dependency. The parts for iPhone and Mac are not in this release.

The package is not in a package index. Build the C library, then use the `swift/` folder as a path dependency. Do these steps:

1. Build the C library in the repository folder: `cargo build --release -p ricemath-fluid-twophase-capi`
2. In the `Package.swift` of your program, add the dependency and the product:

```swift
dependencies: [
    .package(path: "path/to/ricemath-fluid-twophase/swift")
],
targets: [
    .executableTarget(
        name: "MyProgram",
        dependencies: [.product(name: "RiceMathFluidTwophase", package: "swift")]
    )
]
```

3. Build and run with the folder of the C library on the linker path and on the run path:
   `swift run -Xlinker -L -Xlinker <repository>/target/release -Xlinker -rpath -Xlinker <repository>/target/release`

The C library is `libricemath_fluid_twophase_capi.so` in `target/release/`.

## Example

```swift
import RiceMathFluidTwophase

do {
    let water = try phasesNew(rhoLiquid: 1000.0, rhoGas: 1.0, muLiquid: 1.0e-3, muGas: 1.0e-5)
    let alpha = try homogeneousVoidFraction(x: 0.5, phases: water)
    print(alpha)
    _ = try homogeneousVoidFraction(x: 2.0, phases: water)
} catch let error as FluidTwophaseError {
    print(error.kind.name, error.inputPosition ?? -1)
}
```

Output:

```
0.999000999000999
invalid_input 0
```

The mass fraction of gas is 0.5. Half of the mass is gas, and the gas is 1000 times lighter. So the gas fills 99.9 percent of the pipe. The second call has a quality of 2.0, which is not allowed, so it throws an error.

## How to read an error

When the C library rejects an input, the function throws a `FluidTwophaseError`. The error has these parts:

- `kind`: an `ErrorKind`: `.invalidInput`, `.noValue`, `.nullPointer`, `.panic`, `.unknownError` or `.unavailable`. `kind.name` gives the name that the C library uses, for example `invalid_input`.
- `inputPosition`: the zero-based place of the bad input, or `nil` when no input is named.
- `field`: the name of the bad value. For the four numbers of a `Phases` value, it names the number.
- `reason`: a short text from the library.
- `expected`, `found`, `index`, `expectedValue` and `foundValue`: more facts, or `nil` when the library gives none.

The program does not stop. Use `do` and `catch`, as in the example. The quality `x` must be from 0 to 1.

## Numbers with an uncertainty

Most functions have more forms for numbers with a standard deviation.

- Same name, one `Measured` for each input, in the order of the plain function. Make it with `Measured(value, stdDev)`. A `Phases` value becomes a `MeasuredPhases` value with four `Measured` numbers. The result is a `MeasuredResult` with `value`, `stdDev` and `note`. The `Float` form uses `MeasuredF32`, `MeasuredPhasesF32` and `MeasuredResultF32`.
- The name with the ending `Propagate`: `values`, `stdDevs` and a `corr` matrix, or `nil` for independent inputs. Set `gradient: true` to get the partial derivatives. The result is `Propagated<Double>` or `Propagated<Float>`. A wrong count of numbers throws a `FluidTwophaseError`.

Always read `note`. A `note` of 0 means nothing to report. Another number means a warning: for example, an input is near the limit of its range. `noteText` gives the text. When the result is not available (a jump), the call throws an error of kind `.unavailable`.

```swift
let r = try thomVoidFraction(x: Measured(0.3, 0.003), gamma: Measured(20.0, 0.2))
print(r.value, r.stdDev, r.note)
```

The value has the same bits as the plain call.

## Functions

Each function has a `Double` form and a `Float` form with the same name. An input named `phases` is a `Phases` value (a `PhasesF32` value in the `Float` form). Make it with `phasesNew`. The table has one line for each function. Each line stands for the `Double` form, the `Float` form, the form with standard deviations and the `Propagate` form. The inputs of the forms for standard deviations are `Measured` values with the same unit.

<!-- functions:begin -->

| Function | Inputs | Result |
| --- | --- | --- |
| `phasesNew` | `rhoLiquid`: the density of the liquid, in kg/m³. More than 0.; `rhoGas`: the density of the gas, in kg/m³. More than 0 and less than `rho_liquid`.; `muLiquid`: the dynamic viscosity of the liquid, in Pa s. More than 0.; `muGas`: the dynamic viscosity of the gas, in Pa s. More than 0 and not more than `mu_liquid`. | A `Phases` value. The methods `rho_liquid()`, `rho_gas()`, `mu_liquid()` and `mu_gas()` give the four numbers back. |
| `homogeneousVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases. | The void fraction, no unit, from 0 to 1. |
| `homogeneousDensity` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases. | The mixture density, in the density unit of `phases` (for example kg/m³). |
| `mcadamsViscosity` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases. | The mixture viscosity, in the viscosity unit of `phases` (for example Pa s). |
| `lockhartMartinelliXtt` | `x`: the quality, no unit. More than 0 and not more than 1.; `phases`: the densities and viscosities of the two phases. | The Lockhart-Martinelli parameter `Xtt`, no unit. |
| `slipVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `slip`: the slip ratio, no unit. More than 0. | The void fraction, no unit, from 0 to 1. |
| `ziviVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases. | The void fraction, no unit, from 0 to 1. |
| `chisholmVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases. | The void fraction, no unit, from 0 to 1. |
| `smithVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases. | The void fraction, no unit, from 0 to 1. |
| `armandVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases. | The void fraction, no unit, from 0 to 1. |
| `lockhartMartinelliVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases. | The void fraction, no unit, from 0 to 1. |
| `martinelliParameter` | `dpLiquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.; `dpGas`: the friction pressure gradient of the gas alone, in the same unit. More than 0. | The Martinelli parameter, no unit. |
| `chisholmLiquidMultiplier` | `martinelli`: the Martinelli parameter, no unit. More than 0.; `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5). | The liquid multiplier, no unit. |
| `chisholmGasMultiplier` | `martinelli`: the Martinelli parameter, no unit. 0 or more.; `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`. | The gas multiplier, no unit. |
| `lockhartMartinelliGradient` | `dpLiquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.; `dpGas`: the friction pressure gradient of the gas alone, in the same unit. 0 or more.; `c`: the Chisholm constant, no unit. 0 or more. | The two-phase friction pressure gradient, in the unit of the inputs. |
| `equilibriumQuality` | `enthalpy`: the enthalpy of the mixture, in J/kg. Any finite number.; `hLiquid`: the enthalpy of the liquid, in J/kg. Any finite number.; `hGas`: the enthalpy of the gas, in J/kg. It must be more than `h_liquid`. | The quality, no unit. It is not limited to the range 0 to 1. |
| `twoPhaseFroudeNumber` | `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.; `density`: the density of the mixture, in kg/m³. More than 0.; `diameter`: the inside diameter of the pipe, in m. More than 0.; `g`: the acceleration of gravity, in m/s². More than 0. | The Froude number, no unit. |
| `twoPhaseWeberNumber` | `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.; `density`: the density of the mixture, in kg/m³. More than 0.; `diameter`: the inside diameter of the pipe, in m. More than 0.; `sigma`: the surface tension of the liquid, in N/m. More than 0. | The Weber number, no unit. |
| `frictionGradient` | `darcyF`: the Darcy friction factor, no unit. More than 0.; `massFlux`: the mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.; `diameter`: the inside diameter of the pipe, in m. More than 0.; `density`: the density of the fluid, in kg/m³. More than 0. | The friction pressure gradient, in Pa/m. |
| `mullerSteinhagenHeckGradient` | `x`: the quality, no unit. From 0 to 1, both included.; `dpLiquidOnly`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.; `dpGasOnly`: the friction pressure gradient when all the flow is gas, in the same unit. 0 or more. | The two-phase friction pressure gradient, in the unit of the inputs. |
| `superficialGasVelocity` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more. | The superficial gas velocity, in m/s. |
| `superficialLiquidVelocity` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more. | The superficial liquid velocity, in m/s. |
| `slipQuality` | `alpha`: the void fraction, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `slip`: the slip ratio, no unit. More than 0. | The quality, no unit, from 0 to 1. |
| `slipRatio` | `x`: the quality, no unit. More than 0 and less than 1.; `alpha`: the void fraction, no unit. More than 0 and less than 1.; `phases`: the densities and viscosities of the two phases. | The slip ratio, no unit. |
| `friedelMultiplier` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `sigma`: the surface tension of the liquid, in N/m. More than 0.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.; `diameter`: the inside diameter of the pipe, in m. More than 0.; `fLiquidOnly`: the friction factor when all the flow is liquid, no unit. More than 0.; `fGasOnly`: the friction factor when all the flow is gas, no unit. More than 0. Use the same type of factor (Darcy or Fanning) as for the liquid.; `g`: the acceleration of gravity, in m/s². More than 0. | The multiplier, no unit. |
| `voidWeightedDensity` | `alpha`: the void fraction, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases. | The density, in the density unit of `phases`. |
| `momentumDensity` | `x`: the quality, no unit. From 0 to 1, both included.; `alpha`: the void fraction, no unit. More than 0 and less than 1.; `phases`: the densities and viscosities of the two phases. | The density, in the density unit of `phases`. |
| `hydrostaticGradient` | `alpha`: the void fraction, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `g`: the acceleration of gravity, in m/s². More than 0.; `sinAngle`: the sine of the angle of the pipe above horizontal, no unit. From -1 (straight down) to 1 (straight up). | The pressure gradient, in Pa/m. |
| `gasVelocity` | `x`: the quality, no unit. From 0 to 1, both included.; `alpha`: the void fraction, no unit. More than 0 and less than 1.; `phases`: the densities and viscosities of the two phases.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more. | The gas speed, in m/s. |
| `liquidVelocity` | `x`: the quality, no unit. From 0 to 1, both included.; `alpha`: the void fraction, no unit. More than 0 and less than 1.; `phases`: the densities and viscosities of the two phases.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more. | The liquid speed, in m/s. |
| `driftFluxVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.; `c0`: the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more.; `driftVelocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more. | The void fraction, no unit, from 0 to 1. |
| `rouhaniAxelssonVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `sigma`: the surface tension of the liquid, in N/m. More than 0.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.; `g`: the acceleration of gravity, in m/s². More than 0 (9.81 on Earth). | The void fraction, no unit, from 0 to 1. |
| `chisholmBCoefficient` | `gamma`: the square root of the gas-only gradient divided by the square root of the liquid-only gradient, no unit. More than 0.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0. | The coefficient B, no unit. |
| `chisholmBMultiplier` | `x`: the quality, no unit. From 0 to 1, both included.; `dpLiquidOnly`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.; `dpGasOnly`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0. | The multiplier, no unit. |
| `chisholmBGradient` | `x`: the quality, no unit. From 0 to 1, both included.; `dpLiquidOnly`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.; `dpGasOnly`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0. | The two-phase friction pressure gradient, in the unit of the inputs. |
| `driftFluxQuality` | `alpha`: the void fraction, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.; `c0`: the distribution parameter, no unit. 1 or more.; `driftVelocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more. | The quality, no unit, from 0 to 1. |
| `totalSuperficialVelocity` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more. | The total superficial velocity, in m/s. |
| `thomVoidFraction` | none |  |
| `thomBoilingSuperheat` | none |  |
| `cooperPoolBoilingHtc` | none |  |
| `chenEnhancementFactor` | none |  |
| `chenSuppressionFactor` | none |  |
| `nusseltVerticalCondensationHtc` | none |  |
| `shahCondensationHtc` | none |  |
| `criticalPressureRatioLeung` | none |  |
| `criticalMassFluxLeung` | none |  |
| `criticalSlipRatioFauske` | none |  |
| `criticalSlipRatioMoody` | none |  |
| `fittingMultiplierHomogeneous` | none |  |
| `fittingMultiplierChisholm` | none |  |
| `gronnerudMultiplier` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.; `diameter`: the inside diameter of the pipe, in m. More than 0.; `g`: the acceleration of gravity, in m/s². More than 0. | The multiplier, no unit. |
| `gronnerudGradient` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `dpLiquidOnly`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.; `diameter`: the inside diameter of the pipe, in m. More than 0.; `g`: the acceleration of gravity, in m/s². More than 0. | The two-phase friction pressure gradient, in the unit of `dp_liquid_only`. |
| `accelerationPressureChange` | `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.; `xIn`: the quality at the inlet, no unit. From 0 to 1, both included.; `alphaIn`: the void fraction at the inlet, no unit. More than 0 and less than 1.; `phasesIn`: the phase properties at the inlet.; `xOut`: the quality at the outlet, no unit. From 0 to 1, both included.; `alphaOut`: the void fraction at the outlet, no unit. More than 0 and less than 1.; `phasesOut`: the phase properties at the outlet. | The pressure change, in Pa. |
| `homogeneousAccelerationPressureChange` | `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.; `xIn`: the quality at the inlet, no unit. From 0 to 1, both included.; `phasesIn`: the phase properties at the inlet.; `xOut`: the quality at the outlet, no unit. From 0 to 1, both included.; `phasesOut`: the phase properties at the outlet. | The pressure change, in Pa. |
| `gregoryScottVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases. | The void fraction, no unit, from 0 to 1. |
| `nicklinWilkesDavidsonVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.; `diameter`: the inside diameter of the pipe, in m. More than 0.; `g`: the acceleration of gravity, in m/s². More than 0. | The void fraction, no unit, from 0 to 1. |
| `dixVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `sigma`: the surface tension of the liquid, in N/m. More than 0.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.; `g`: the acceleration of gravity, in m/s². More than 0. | The void fraction, no unit, from 0 to 1. |
| `rouhaniAxelsson2VoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases.; `sigma`: the surface tension of the liquid, in N/m. More than 0.; `massFlux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.; `diameter`: the inside diameter of the pipe, in m. More than 0.; `g`: the acceleration of gravity, in m/s². More than 0. | The void fraction, no unit, from 0 to 1. |
| `fauskeVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases. | The void fraction, no unit, from 0 to 1. |
| `huqLothVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases. | The void fraction, no unit, from 0 to 1. |
| `baroczyVoidFraction` | `x`: the quality, no unit. From 0 to 1, both included.; `phases`: the densities and viscosities of the two phases. | The void fraction, no unit, from 0 to 1. |

### phasesNew

**In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.

**Swift:** `func phasesNew(rhoLiquid: Double, rhoGas: Double, muLiquid: Double, muGas: Double) throws -> Phases`

### homogeneousVoidFraction

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

**Swift:** `func homogeneousVoidFraction(x: Double, phases: Phases) throws -> Double`

### homogeneousDensity

**In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

**Swift:** `func homogeneousDensity(x: Double, phases: Phases) throws -> Double`

### mcadamsViscosity

**In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

**Swift:** `func mcadamsViscosity(x: Double, phases: Phases) throws -> Double`

### lockhartMartinelliXtt

**In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

**Swift:** `func lockhartMartinelliXtt(x: Double, phases: Phases) throws -> Double`

### slipVoidFraction

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

**Swift:** `func slipVoidFraction(x: Double, phases: Phases, slip: Double) throws -> Double`

### ziviVoidFraction

**In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

**Swift:** `func ziviVoidFraction(x: Double, phases: Phases) throws -> Double`

### chisholmVoidFraction

**In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

**Swift:** `func chisholmVoidFraction(x: Double, phases: Phases) throws -> Double`

### smithVoidFraction

**In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

**Swift:** `func smithVoidFraction(x: Double, phases: Phases) throws -> Double`

### armandVoidFraction

**In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

**Swift:** `func armandVoidFraction(x: Double, phases: Phases) throws -> Double`

### lockhartMartinelliVoidFraction

**In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

**Swift:** `func lockhartMartinelliVoidFraction(x: Double, phases: Phases) throws -> Double`

### martinelliParameter

**In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

**Swift:** `func martinelliParameter(dpLiquid: Double, dpGas: Double) throws -> Double`

### chisholmLiquidMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

**Swift:** `func chisholmLiquidMultiplier(martinelli: Double, c: Double) throws -> Double`

### chisholmGasMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

**Swift:** `func chisholmGasMultiplier(martinelli: Double, c: Double) throws -> Double`

### lockhartMartinelliGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

**Swift:** `func lockhartMartinelliGradient(dpLiquid: Double, dpGas: Double, c: Double) throws -> Double`

### equilibriumQuality

**In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

**Swift:** `func equilibriumQuality(enthalpy: Double, hLiquid: Double, hGas: Double) throws -> Double`

### twoPhaseFroudeNumber

**In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

**Swift:** `func twoPhaseFroudeNumber(massFlux: Double, density: Double, diameter: Double, g: Double) throws -> Double`

### twoPhaseWeberNumber

**In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

**Swift:** `func twoPhaseWeberNumber(massFlux: Double, density: Double, diameter: Double, sigma: Double) throws -> Double`

### frictionGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

**Swift:** `func frictionGradient(darcyF: Double, massFlux: Double, diameter: Double, density: Double) throws -> Double`

### mullerSteinhagenHeckGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

**Swift:** `func mullerSteinhagenHeckGradient(x: Double, dpLiquidOnly: Double, dpGasOnly: Double) throws -> Double`

### superficialGasVelocity

**In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Swift:** `func superficialGasVelocity(x: Double, phases: Phases, massFlux: Double) throws -> Double`

### superficialLiquidVelocity

**In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Swift:** `func superficialLiquidVelocity(x: Double, phases: Phases, massFlux: Double) throws -> Double`

### slipQuality

**In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

**Swift:** `func slipQuality(alpha: Double, phases: Phases, slip: Double) throws -> Double`

### slipRatio

**In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

**Swift:** `func slipRatio(x: Double, alpha: Double, phases: Phases) throws -> Double`

### friedelMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

**Swift:** `func friedelMultiplier(x: Double, phases: Phases, sigma: Double, massFlux: Double, diameter: Double, fLiquidOnly: Double, fGasOnly: Double, g: Double) throws -> Double`

### voidWeightedDensity

**In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

**Swift:** `func voidWeightedDensity(alpha: Double, phases: Phases) throws -> Double`

### momentumDensity

**In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

**Swift:** `func momentumDensity(x: Double, alpha: Double, phases: Phases) throws -> Double`

### hydrostaticGradient

**In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

**Swift:** `func hydrostaticGradient(alpha: Double, phases: Phases, g: Double, sinAngle: Double) throws -> Double`

### gasVelocity

**In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

**Swift:** `func gasVelocity(x: Double, alpha: Double, phases: Phases, massFlux: Double) throws -> Double`

### liquidVelocity

**In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

**Swift:** `func liquidVelocity(x: Double, alpha: Double, phases: Phases, massFlux: Double) throws -> Double`

### driftFluxVoidFraction

**In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

**Swift:** `func driftFluxVoidFraction(x: Double, phases: Phases, massFlux: Double, c0: Double, driftVelocity: Double) throws -> Double`

### rouhaniAxelssonVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

**Swift:** `func rouhaniAxelssonVoidFraction(x: Double, phases: Phases, sigma: Double, massFlux: Double, g: Double) throws -> Double`

### chisholmBCoefficient

**In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

**Swift:** `func chisholmBCoefficient(gamma: Double, massFlux: Double) throws -> Double`

### chisholmBMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

**Swift:** `func chisholmBMultiplier(x: Double, dpLiquidOnly: Double, dpGasOnly: Double, massFlux: Double) throws -> Double`

### chisholmBGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

**Swift:** `func chisholmBGradient(x: Double, dpLiquidOnly: Double, dpGasOnly: Double, massFlux: Double) throws -> Double`

### driftFluxQuality

**In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

**Swift:** `func driftFluxQuality(alpha: Double, phases: Phases, massFlux: Double, c0: Double, driftVelocity: Double) throws -> Double`

### totalSuperficialVelocity

**In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

**Swift:** `func totalSuperficialVelocity(x: Double, phases: Phases, massFlux: Double) throws -> Double`

### thomVoidFraction

**In plain words:** Estimates the gas area share from the gas mass share and a supplied coefficient.

**Swift:** `func thomVoidFraction(x: Double, gamma: Double) throws -> Double`

### thomBoilingSuperheat

**In plain words:** Estimates how much hotter a water-boiling wall is than the boiling temperature.

**Swift:** `func thomBoilingSuperheat(heatFlux: Double, pressure: Double) throws -> Double`

### cooperPoolBoilingHtc

**In plain words:** Estimates how readily a boiling pool transfers heat from a heated surface.

**Swift:** `func cooperPoolBoilingHtc(pR: Double, roughnessUm: Double, molarMass: Double, heatFlux: Double) throws -> Double`

### chenEnhancementFactor

**In plain words:** Estimates the factor used to increase the moving-liquid part of a boiling heat transfer estimate.

**Swift:** `func chenEnhancementFactor(xTt: Double) throws -> Double`

### chenSuppressionFactor

**In plain words:** Estimates how much moving flow reduces the bubble-forming part of a boiling heat transfer estimate.

**Swift:** `func chenSuppressionFactor(reTp: Double) throws -> Double`

### nusseltVerticalCondensationHtc

**In plain words:** Estimates heat transfer through a liquid film formed when vapour condenses on a vertical plate.

**Swift:** `func nusseltVerticalCondensationHtc(rhoLiquid: Double, rhoGas: Double, muLiquid: Double, kLiquid: Double, hFg: Double, g: Double, length: Double, deltaT: Double) throws -> Double`

### shahCondensationHtc

**In plain words:** Estimates heat transfer during condensation inside a tube from a liquid-only reference coefficient.

**Swift:** `func shahCondensationHtc(hLiquid: Double, x: Double, pR: Double) throws -> Double`

### criticalPressureRatioLeung

**In plain words:** Estimates critical pressure divided by upstream reference pressure from a supplied flow parameter.

**Swift:** `func criticalPressureRatioLeung(w: Double) throws -> Double`

### criticalMassFluxLeung

**In plain words:** Estimates the limiting mass flow per pipe area from upstream properties and the supplied omega parameter.

**Swift:** `func criticalMassFluxLeung(w: Double, p0: Double, rho0: Double) throws -> Double`

### criticalSlipRatioFauske

**In plain words:** Estimates gas speed divided by liquid speed for the Fauske critical-flow model.

**Swift:** `func criticalSlipRatioFauske(rhoLiquid: Double, rhoGas: Double) throws -> Double`

### criticalSlipRatioMoody

**In plain words:** Estimates gas speed divided by liquid speed for the Moody critical-flow model.

**Swift:** `func criticalSlipRatioMoody(rhoLiquid: Double, rhoGas: Double) throws -> Double`

### fittingMultiplierHomogeneous

**In plain words:** Estimates a local fitting-loss multiplier when both phases move at one speed.

**Swift:** `func fittingMultiplierHomogeneous(x: Double, rhoLiquid: Double, rhoGas: Double) throws -> Double`

### fittingMultiplierChisholm

**In plain words:** Estimates a local fitting-loss multiplier from quality, densities and a coefficient you supply.

**Swift:** `func fittingMultiplierChisholm(x: Double, rhoLiquid: Double, rhoGas: Double, b: Double) throws -> Double`

### gronnerudMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

**Swift:** `func gronnerudMultiplier(x: Double, phases: Phases, massFlux: Double, diameter: Double, g: Double) throws -> Double`

### gronnerudGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

**Swift:** `func gronnerudGradient(x: Double, phases: Phases, dpLiquidOnly: Double, massFlux: Double, diameter: Double, g: Double) throws -> Double`

### accelerationPressureChange

**In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

**Swift:** `func accelerationPressureChange(massFlux: Double, xIn: Double, alphaIn: Double, phasesIn: Phases, xOut: Double, alphaOut: Double, phasesOut: Phases) throws -> Double`

### homogeneousAccelerationPressureChange

**In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

**Swift:** `func homogeneousAccelerationPressureChange(massFlux: Double, xIn: Double, phasesIn: Phases, xOut: Double, phasesOut: Phases) throws -> Double`

### gregoryScottVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

**Swift:** `func gregoryScottVoidFraction(x: Double, phases: Phases) throws -> Double`

### nicklinWilkesDavidsonVoidFraction

**In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

**Swift:** `func nicklinWilkesDavidsonVoidFraction(x: Double, phases: Phases, massFlux: Double, diameter: Double, g: Double) throws -> Double`

### dixVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

**Swift:** `func dixVoidFraction(x: Double, phases: Phases, sigma: Double, massFlux: Double, g: Double) throws -> Double`

### rouhaniAxelsson2VoidFraction

**In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

**Swift:** `func rouhaniAxelsson2VoidFraction(x: Double, phases: Phases, sigma: Double, massFlux: Double, diameter: Double, g: Double) throws -> Double`

### fauskeVoidFraction

**In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

**Swift:** `func fauskeVoidFraction(x: Double, phases: Phases) throws -> Double`

### huqLothVoidFraction

**In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

**Swift:** `func huqLothVoidFraction(x: Double, phases: Phases) throws -> Double`

### baroczyVoidFraction

**In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

**Swift:** `func baroczyVoidFraction(x: Double, phases: Phases) throws -> Double`

<!-- functions:end -->

Not in this language: errorKind, errorKindName, batch_kernel, homogeneous_density_batch, homogeneous_void_fraction_batch, mcadams_viscosity_batch, slip_void_fraction_batch

These functions are not Swift functions, for these reasons:

- `errorKind` and `errorKindName` turn a status number into a kind. Swift gives you the kind as `ErrorKind` and never shows a status number. Use `ErrorKind.name`.
- The batch calls (`batch_kernel`, `homogeneous_density_batch`, `homogeneous_void_fraction_batch`, `mcadams_viscosity_batch` and `slip_void_fraction_batch`) are not in the C library, so the Swift package has no whole-column call. Call the single function in a loop.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
