**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/vb/README.md)

# ricemath-fluid-twophase for Kotlin

This library gives you the pressure drop, the void fraction and other values for a mix of gas and liquid in a pipe. The Kotlin package `com.ricemath.fluidtwophase.kotlin` is a thin layer over the Java package of this project, which calls the C library. You call ordinary functions with named arguments. Every function has a `Double` form and a `Float` form. The package does no calculation itself.

## Install

You need Java 22 or later, on a desktop or a server. The package does not run on Android. You also need a Kotlin compiler (`kotlinc`) and a JDK with `javac`.

Use the Java package with Maven or Gradle as shown in [the Java install instructions](../java/README.md#install). To build the Kotlin layer from source, do these steps in the repository folder:

1. Build the C library: `cargo build --release -p ricemath-fluid-twophase-capi`
2. Compile the Java files: `javac --release 22 -d build/java $(find java/src/main/java -name '*.java')`
3. Compile the Kotlin files: `kotlinc -jvm-target 22 -cp build/java -d build/kotlin kotlin/src/main/kotlin YourProgram.kt`
4. Start your program with `java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-twophase.lib=<full path of the C library in target/release/>`. Put `build/java`, `build/kotlin` and `kotlin-stdlib.jar` of your Kotlin compiler on the class path.

## Example

```kotlin
import com.ricemath.fluidtwophase.kotlin.FluidTwophaseException
import com.ricemath.fluidtwophase.kotlin.homogeneousVoidFraction
import com.ricemath.fluidtwophase.kotlin.measured
import com.ricemath.fluidtwophase.kotlin.phasesNew
import com.ricemath.fluidtwophase.kotlin.thomVoidFraction
import java.util.Locale

fun main() {
    val water = phasesNew(rhoLiquid = 1000.0, rhoGas = 1.0, muLiquid = 1.0e-3, muGas = 1.0e-5)
    println("%.6f".format(Locale.ROOT, homogeneousVoidFraction(x = 0.5, phases = water)))
    try {
        homogeneousVoidFraction(x = 2.0, phases = water)
    } catch (e: FluidTwophaseException) {
        println("${e.kind()} ${e.inputPosition()}")
    }
    val r = thomVoidFraction(x = measured(0.3, 0.003), gamma = measured(20.0, 0.2))
    println("%.6f %.6f".format(Locale.ROOT, r.value(), r.stdDev()))
}
```

Output:

```
0.999001
INVALID_INPUT 0
0.895522 0.001632
```

The mass fraction of gas is 0.5. Half of the mass is gas, and the gas is 1000 times lighter. So the gas fills 99.9 percent of the pipe. The call with `x = 2.0` throws, and the program prints the kind and the place of the bad input. The last line is the result of `thomVoidFraction` with its standard deviation.

## How to read an error

When the C library rejects an input, the function throws `FluidTwophaseException`. The exception has these parts:

- `kind()`: an `ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNAVAILABLE` or `UNKNOWN_ERROR`.
- `inputPosition()`: the zero-based place of the bad input, or -1 when no input is named.
- `field()`: the name of the bad value. For the four numbers of a `Phases` value, it names the number.
- `reason()`: a short text from the library.
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()`: more facts, or `null` when the library gives none.

In the example above, the quality `x` must be from 0 to 1, so the call with `x = 2.0` throws.

## Numbers with an uncertainty

Many functions have two more forms. They take a standard deviation for each input.

- Same name, with one `Measured` for each input, in the order of the plain function. Make a value with `measured(value, stdDev)`. The `stdDev` is 0.0 when you do not give it. A `Phases` value is its four properties (`rhoLiquid`, `rhoGas`, `muLiquid`, `muGas`).
- The name with the ending `Propagate`: `values`, `stdDevs` and a `correlation` matrix. The matrix is `null` when the inputs are independent.

Both forms give a `MeasuredResult`. Call `value()` for the result and `stdDev()` for its standard deviation. The standard deviation has the unit of the result. `warnings` lists notes. The note `near_limit` means that an input is near the edge of its range. The note `unavailable` means that the result has a jump near the inputs; then `value()` and `stdDev()` throw `FluidTwophaseException`, and `isAvailable()` is false. The nominal result is the same as in the plain function.

## Functions that are not in this package

The C library has functions that this package does not have. The file `kotlin/not-in-this-package.tsv` lists each one with its reason. The `Float` form of an uncertain function is one of them: use the `Double` form.

Not in this language: batch_kernel, homogeneous_density_batch, homogeneous_void_fraction_batch, mcadams_viscosity_batch, slip_void_fraction_batch (these functions are in the Rust library only).

<!-- BEGIN GENERATED FUNCTIONS (python3 -I tools/gen_kotlin.py) -->

## Functions

| Function | Inputs, with units | Result, with unit | Forms |
| --- | --- | --- | --- |
| `version` | none | A `String` value, no unit. | double |
| `phasesNew` | `rho_liquid` the density of the liquid, in kg/m³; `rho_gas` the density of the gas, in kg/m³; `mu_liquid` the dynamic viscosity of the liquid, in Pa s; `mu_gas` the dynamic viscosity of the gas, in Pa s | A `Phases` value. The methods `rho_liquid()`, `rho_gas()`, `mu_liquid()` and `mu_gas()` give the four numbers back. | double, float |
| `homogeneousVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `homogeneousDensity` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases | The mixture density, in the density unit of `phases` (for example kg/m³). | double, float, measured, propagate |
| `mcadamsViscosity` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases | The mixture viscosity, in the viscosity unit of `phases` (for example Pa s). | double, float, measured, propagate |
| `lockhartMartinelliXtt` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases | The Lockhart-Martinelli parameter `Xtt`, no unit. | double, float, measured, propagate |
| `slipVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases; `slip` the slip ratio, no unit | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `ziviVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `chisholmVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `smithVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `armandVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `lockhartMartinelliVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `martinelliParameter` | `dp_liquid` the friction pressure gradient of the liquid alone, in Pa/m; `dp_gas` the friction pressure gradient of the gas alone, in the same unit | The Martinelli parameter, no unit. | double, float, measured, propagate |
| `chisholmLiquidMultiplier` | `martinelli` the Martinelli parameter, no unit; `c` the Chisholm constant, no unit | The liquid multiplier, no unit. | double, float, measured, propagate |
| `chisholmGasMultiplier` | `martinelli` the Martinelli parameter, no unit; `c` the Chisholm constant, no unit | The gas multiplier, no unit. | double, float, measured, propagate |
| `lockhartMartinelliGradient` | `dp_liquid` the friction pressure gradient of the liquid alone, in Pa/m; `dp_gas` the friction pressure gradient of the gas alone, in the same unit; `c` the Chisholm constant, no unit | The two-phase friction pressure gradient, in the unit of the inputs. | double, float, measured, propagate |
| `equilibriumQuality` | `enthalpy` the enthalpy of the mixture, in J/kg; `h_liquid` the enthalpy of the liquid, in J/kg; `h_gas` the enthalpy of the gas, in J/kg | The quality, no unit. It is not limited to the range 0 to 1. | double, float, measured, propagate |
| `twoPhaseFroudeNumber` | `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s); `density` the density of the mixture, in kg/m³; `diameter` the inside diameter of the pipe, in m; `g` the acceleration of gravity, in m/s² | The Froude number, no unit. | double, float, measured, propagate |
| `twoPhaseWeberNumber` | `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s); `density` the density of the mixture, in kg/m³; `diameter` the inside diameter of the pipe, in m; `sigma` the surface tension of the liquid, in N/m | The Weber number, no unit. | double, float, measured, propagate |
| `frictionGradient` | `darcy_f` the Darcy friction factor, no unit; `mass_flux` the mass flow for each unit of pipe cross-section, in kg/(m² s); `diameter` the inside diameter of the pipe, in m; `density` the density of the fluid, in kg/m³ | The friction pressure gradient, in Pa/m. | double, float, measured, propagate |
| `mullerSteinhagenHeckGradient` | `x` the quality, no unit; `dp_liquid_only` the friction pressure gradient when all the flow is liquid, in Pa/m; `dp_gas_only` the friction pressure gradient when all the flow is gas, in the same unit | The two-phase friction pressure gradient, in the unit of the inputs. | double, float, measured, propagate |
| `superficialGasVelocity` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s) | The superficial gas velocity, in m/s. | double, float, measured, propagate |
| `superficialLiquidVelocity` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s) | The superficial liquid velocity, in m/s. | double, float, measured, propagate |
| `slipQuality` | `alpha` the void fraction, no unit; `phases` the densities and viscosities of the two phases; `slip` the slip ratio, no unit | The quality, no unit, from 0 to 1. | double, float, measured, propagate |
| `slipRatio` | `x` the quality, no unit; `alpha` the void fraction, no unit; `phases` the densities and viscosities of the two phases | The slip ratio, no unit. | double, float, measured, propagate |
| `friedelMultiplier` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases; `sigma` the surface tension of the liquid, in N/m; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s); `diameter` the inside diameter of the pipe, in m; `f_liquid_only` the friction factor when all the flow is liquid, no unit; `f_gas_only` the friction factor when all the flow is gas, no unit; `g` the acceleration of gravity, in m/s² | The multiplier, no unit. | double, float, measured, propagate |
| `voidWeightedDensity` | `alpha` the void fraction, no unit; `phases` the densities and viscosities of the two phases | The density, in the density unit of `phases`. | double, float, measured, propagate |
| `momentumDensity` | `x` the quality, no unit; `alpha` the void fraction, no unit; `phases` the densities and viscosities of the two phases | The density, in the density unit of `phases`. | double, float, measured, propagate |
| `hydrostaticGradient` | `alpha` the void fraction, no unit; `phases` the densities and viscosities of the two phases; `g` the acceleration of gravity, in m/s²; `sin_angle` the sine of the angle of the pipe above horizontal, no unit | The pressure gradient, in Pa/m. | double, float, measured, propagate |
| `gasVelocity` | `x` the quality, no unit; `alpha` the void fraction, no unit; `phases` the densities and viscosities of the two phases; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s) | The gas speed, in m/s. | double, float, measured, propagate |
| `liquidVelocity` | `x` the quality, no unit; `alpha` the void fraction, no unit; `phases` the densities and viscosities of the two phases; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s) | The liquid speed, in m/s. | double, float, measured, propagate |
| `driftFluxVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s); `c0` the distribution parameter; `drift_velocity` the speed at which the gas rises through the liquid, in m/s | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `rouhaniAxelssonVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases; `sigma` the surface tension of the liquid, in N/m; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s); `g` the acceleration of gravity, in m/s² | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `chisholmBCoefficient` | `gamma` the square root of the gas-only gradient divided by the square root of the liquid-only gradient, no unit; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s) | The coefficient B, no unit. | double, float, measured, propagate |
| `chisholmBMultiplier` | `x` the quality, no unit; `dp_liquid_only` the friction pressure gradient when all the flow is liquid, in Pa/m; `dp_gas_only` the friction pressure gradient when all the flow is gas, in the same unit; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s) | The multiplier, no unit. | double, float, measured, propagate |
| `chisholmBGradient` | `x` the quality, no unit; `dp_liquid_only` the friction pressure gradient when all the flow is liquid, in Pa/m; `dp_gas_only` the friction pressure gradient when all the flow is gas, in the same unit; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s) | The two-phase friction pressure gradient, in the unit of the inputs. | double, float, measured, propagate |
| `driftFluxQuality` | `alpha` the void fraction, no unit; `phases` the densities and viscosities of the two phases; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s); `c0` the distribution parameter, no unit; `drift_velocity` the speed at which the gas rises through the liquid, in m/s | The quality, no unit, from 0 to 1. | double, float, measured, propagate |
| `totalSuperficialVelocity` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s) | The total superficial velocity, in m/s. | double, float, measured, propagate |
| `thomVoidFraction` | none | Gas area share, no unit, from 0 to 1 for ordinary finite arithmetic. | double, float, measured, propagate |
| `thomBoilingSuperheat` | none | Wall superheat in K. | double, float, measured, propagate |
| `cooperPoolBoilingHtc` | none | Heat transfer coefficient in W/(m² K). | double, float, measured, propagate |
| `chenEnhancementFactor` | none | Enhancement factor, no unit, at least 1 for ordinary finite arithmetic. | double, float, measured, propagate |
| `chenSuppressionFactor` | none | Suppression factor, no unit; zero input gives 1, and increasing input reduces the result toward zero. | double, float, measured, propagate |
| `nusseltVerticalCondensationHtc` | none | Mean heat transfer coefficient in W/(m² K). | double, float, measured, propagate |
| `shahCondensationHtc` | none | Heat transfer coefficient in W/(m² K). | double, float, measured, propagate |
| `criticalPressureRatioLeung` | none | Critical pressure ratio, no unit, intended between 0 and 1. | double, float, measured, propagate |
| `criticalMassFluxLeung` | none | Critical mass flux in kg/(m² s). | double, float, measured, propagate |
| `criticalSlipRatioFauske` | none | Slip ratio, no unit, at least 1 for finite arithmetic. | double, float, measured, propagate |
| `criticalSlipRatioMoody` | none | Slip ratio, no unit, at least 1 for finite arithmetic. | double, float, measured, propagate |
| `fittingMultiplierHomogeneous` | none | Fitting-loss multiplier, no unit. | double, float, measured, propagate |
| `fittingMultiplierChisholm` | none | Fitting-loss multiplier, no unit. | double, float, measured, propagate |
| `gronnerudMultiplier` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s); `diameter` the inside diameter of the pipe, in m; `g` the acceleration of gravity, in m/s² | The multiplier, no unit. | double, float, measured, propagate |
| `gronnerudGradient` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases; `dp_liquid_only` the friction pressure gradient when all the flow is liquid, in Pa/m; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s); `diameter` the inside diameter of the pipe, in m; `g` the acceleration of gravity, in m/s² | The two-phase friction pressure gradient, in the unit of `dp_liquid_only`. | double, float, measured, propagate |
| `accelerationPressureChange` | `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s); `x_in` the quality at the inlet, no unit; `alpha_in` the void fraction at the inlet, no unit; `phases_in` the phase properties at the inlet; `x_out` the quality at the outlet, no unit; `alpha_out` the void fraction at the outlet, no unit; `phases_out` the phase properties at the outlet | The pressure change, in Pa. | double, float, measured, propagate |
| `homogeneousAccelerationPressureChange` | `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s); `x_in` the quality at the inlet, no unit; `phases_in` the phase properties at the inlet; `x_out` the quality at the outlet, no unit; `phases_out` the phase properties at the outlet | The pressure change, in Pa. | double, float, measured, propagate |
| `gregoryScottVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `nicklinWilkesDavidsonVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s); `diameter` the inside diameter of the pipe, in m; `g` the acceleration of gravity, in m/s² | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `dixVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases; `sigma` the surface tension of the liquid, in N/m; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s); `g` the acceleration of gravity, in m/s² | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `rouhaniAxelsson2VoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases; `sigma` the surface tension of the liquid, in N/m; `mass_flux` the total mass flow for each unit of pipe cross-section, in kg/(m² s); `diameter` the inside diameter of the pipe, in m; `g` the acceleration of gravity, in m/s² | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `fauskeVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `huqLothVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `baroczyVoidFraction` | `x` the quality, no unit; `phases` the densities and viscosities of the two phases | The void fraction, no unit, from 0 to 1. | double, float, measured, propagate |
| `batch_kernel` | none | Not in this package: the function is in the Rust library only. | none |
| `homogeneous_density_batch` | none | Not in this package: the function is in the Rust library only. | none |
| `homogeneous_void_fraction_batch` | none | Not in this package: the function is in the Rust library only. | none |
| `mcadams_viscosity_batch` | none | Not in this package: the function is in the Rust library only. | none |
| `slip_void_fraction_batch` | none | Not in this package: the function is in the Rust library only. | none |

### version

**In plain words:** Gives the version of the C library.

**Inputs:**
- none

**Result:** A `String` value, no unit.

**Kotlin:** `fun version(): String`

### phasesNew

**In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.

**Inputs:**
- `rho_liquid`: the density of the liquid, in kg/m³. More than 0.
- `rho_gas`: the density of the gas, in kg/m³. More than 0 and less than `rho_liquid`.
- `mu_liquid`: the dynamic viscosity of the liquid, in Pa s. More than 0.
- `mu_gas`: the dynamic viscosity of the gas, in Pa s. More than 0 and not more than `mu_liquid`.

**Result:** A `Phases` value. The methods `rho_liquid()`, `rho_gas()`, `mu_liquid()` and `mu_gas()` give the four numbers back.

**Kotlin:** `fun phasesNew(rhoLiquid: Double, rhoGas: Double, muLiquid: Double, muGas: Double): Phases`

**Kotlin:** `fun phasesNew(rhoLiquid: Float, rhoGas: Float, muLiquid: Float, muGas: Float): PhasesF32`

### homogeneousVoidFraction

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun homogeneousVoidFraction(x: Double, phases: Phases): Double`

**Kotlin:** `fun homogeneousVoidFraction(x: Float, phases: PhasesF32): Float`

**Kotlin:** `fun homogeneousVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun homogeneousVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### homogeneousDensity

**In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture density, in the density unit of `phases` (for example kg/m³).

**Kotlin:** `fun homogeneousDensity(x: Double, phases: Phases): Double`

**Kotlin:** `fun homogeneousDensity(x: Float, phases: PhasesF32): Float`

**Kotlin:** `fun homogeneousDensity(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun homogeneousDensityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### mcadamsViscosity

**In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).

**Kotlin:** `fun mcadamsViscosity(x: Double, phases: Phases): Double`

**Kotlin:** `fun mcadamsViscosity(x: Float, phases: PhasesF32): Float`

**Kotlin:** `fun mcadamsViscosity(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun mcadamsViscosityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### lockhartMartinelliXtt

**In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

**Inputs:**
- `x`: the quality, no unit. More than 0 and not more than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The Lockhart-Martinelli parameter `Xtt`, no unit.

**Kotlin:** `fun lockhartMartinelliXtt(x: Double, phases: Phases): Double`

**Kotlin:** `fun lockhartMartinelliXtt(x: Float, phases: PhasesF32): Float`

**Kotlin:** `fun lockhartMartinelliXtt(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun lockhartMartinelliXttPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### slipVoidFraction

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun slipVoidFraction(x: Double, phases: Phases, slip: Double): Double`

**Kotlin:** `fun slipVoidFraction(x: Float, phases: PhasesF32, slip: Float): Float`

**Kotlin:** `fun slipVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, slip: Measured): MeasuredResult`

**Kotlin:** `fun slipVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### ziviVoidFraction

**In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun ziviVoidFraction(x: Double, phases: Phases): Double`

**Kotlin:** `fun ziviVoidFraction(x: Float, phases: PhasesF32): Float`

**Kotlin:** `fun ziviVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun ziviVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### chisholmVoidFraction

**In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun chisholmVoidFraction(x: Double, phases: Phases): Double`

**Kotlin:** `fun chisholmVoidFraction(x: Float, phases: PhasesF32): Float`

**Kotlin:** `fun chisholmVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun chisholmVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### smithVoidFraction

**In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun smithVoidFraction(x: Double, phases: Phases): Double`

**Kotlin:** `fun smithVoidFraction(x: Float, phases: PhasesF32): Float`

**Kotlin:** `fun smithVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun smithVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### armandVoidFraction

**In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun armandVoidFraction(x: Double, phases: Phases): Double`

**Kotlin:** `fun armandVoidFraction(x: Float, phases: PhasesF32): Float`

**Kotlin:** `fun armandVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun armandVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### lockhartMartinelliVoidFraction

**In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun lockhartMartinelliVoidFraction(x: Double, phases: Phases): Double`

**Kotlin:** `fun lockhartMartinelliVoidFraction(x: Float, phases: PhasesF32): Float`

**Kotlin:** `fun lockhartMartinelliVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun lockhartMartinelliVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### martinelliParameter

**In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. More than 0.

**Result:** The Martinelli parameter, no unit.

**Kotlin:** `fun martinelliParameter(dpLiquid: Double, dpGas: Double): Double`

**Kotlin:** `fun martinelliParameter(dpLiquid: Float, dpGas: Float): Float`

**Kotlin:** `fun martinelliParameter(dpLiquid: Measured, dpGas: Measured): MeasuredResult`

**Kotlin:** `fun martinelliParameterPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### chisholmLiquidMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. More than 0.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5).

**Result:** The liquid multiplier, no unit.

**Kotlin:** `fun chisholmLiquidMultiplier(martinelli: Double, c: Double): Double`

**Kotlin:** `fun chisholmLiquidMultiplier(martinelli: Float, c: Float): Float`

**Kotlin:** `fun chisholmLiquidMultiplier(martinelli: Measured, c: Measured): MeasuredResult`

**Kotlin:** `fun chisholmLiquidMultiplierPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### chisholmGasMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`.

**Result:** The gas multiplier, no unit.

**Kotlin:** `fun chisholmGasMultiplier(martinelli: Double, c: Double): Double`

**Kotlin:** `fun chisholmGasMultiplier(martinelli: Float, c: Float): Float`

**Kotlin:** `fun chisholmGasMultiplier(martinelli: Measured, c: Measured): MeasuredResult`

**Kotlin:** `fun chisholmGasMultiplierPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### lockhartMartinelliGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**Kotlin:** `fun lockhartMartinelliGradient(dpLiquid: Double, dpGas: Double, c: Double): Double`

**Kotlin:** `fun lockhartMartinelliGradient(dpLiquid: Float, dpGas: Float, c: Float): Float`

**Kotlin:** `fun lockhartMartinelliGradient(dpLiquid: Measured, dpGas: Measured, c: Measured): MeasuredResult`

**Kotlin:** `fun lockhartMartinelliGradientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### equilibriumQuality

**In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

**Inputs:**
- `enthalpy`: the enthalpy of the mixture, in J/kg. Any finite number.
- `h_liquid`: the enthalpy of the liquid, in J/kg. Any finite number.
- `h_gas`: the enthalpy of the gas, in J/kg. It must be more than `h_liquid`.

**Result:** The quality, no unit. It is not limited to the range 0 to 1.

**Kotlin:** `fun equilibriumQuality(enthalpy: Double, hLiquid: Double, hGas: Double): Double`

**Kotlin:** `fun equilibriumQuality(enthalpy: Float, hLiquid: Float, hGas: Float): Float`

**Kotlin:** `fun equilibriumQuality(enthalpy: Measured, hLiquid: Measured, hGas: Measured): MeasuredResult`

**Kotlin:** `fun equilibriumQualityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### twoPhaseFroudeNumber

**In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The Froude number, no unit.

**Kotlin:** `fun twoPhaseFroudeNumber(massFlux: Double, density: Double, diameter: Double, g: Double): Double`

**Kotlin:** `fun twoPhaseFroudeNumber(massFlux: Float, density: Float, diameter: Float, g: Float): Float`

**Kotlin:** `fun twoPhaseFroudeNumber(massFlux: Measured, density: Measured, diameter: Measured, g: Measured): MeasuredResult`

**Kotlin:** `fun twoPhaseFroudeNumberPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### twoPhaseWeberNumber

**In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.

**Result:** The Weber number, no unit.

**Kotlin:** `fun twoPhaseWeberNumber(massFlux: Double, density: Double, diameter: Double, sigma: Double): Double`

**Kotlin:** `fun twoPhaseWeberNumber(massFlux: Float, density: Float, diameter: Float, sigma: Float): Float`

**Kotlin:** `fun twoPhaseWeberNumber(massFlux: Measured, density: Measured, diameter: Measured, sigma: Measured): MeasuredResult`

**Kotlin:** `fun twoPhaseWeberNumberPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### frictionGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

**Inputs:**
- `darcy_f`: the Darcy friction factor, no unit. More than 0.
- `mass_flux`: the mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `density`: the density of the fluid, in kg/m³. More than 0.

**Result:** The friction pressure gradient, in Pa/m.

**Kotlin:** `fun frictionGradient(darcyF: Double, massFlux: Double, diameter: Double, density: Double): Double`

**Kotlin:** `fun frictionGradient(darcyF: Float, massFlux: Float, diameter: Float, density: Float): Float`

**Kotlin:** `fun frictionGradient(darcyF: Measured, massFlux: Measured, diameter: Measured, density: Measured): MeasuredResult`

**Kotlin:** `fun frictionGradientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### mullerSteinhagenHeckGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**Kotlin:** `fun mullerSteinhagenHeckGradient(x: Double, dpLiquidOnly: Double, dpGasOnly: Double): Double`

**Kotlin:** `fun mullerSteinhagenHeckGradient(x: Float, dpLiquidOnly: Float, dpGasOnly: Float): Float`

**Kotlin:** `fun mullerSteinhagenHeckGradient(x: Measured, dpLiquidOnly: Measured, dpGasOnly: Measured): MeasuredResult`

**Kotlin:** `fun mullerSteinhagenHeckGradientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### superficialGasVelocity

**In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial gas velocity, in m/s.

**Kotlin:** `fun superficialGasVelocity(x: Double, phases: Phases, massFlux: Double): Double`

**Kotlin:** `fun superficialGasVelocity(x: Float, phases: PhasesF32, massFlux: Float): Float`

**Kotlin:** `fun superficialGasVelocity(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured): MeasuredResult`

**Kotlin:** `fun superficialGasVelocityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### superficialLiquidVelocity

**In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial liquid velocity, in m/s.

**Kotlin:** `fun superficialLiquidVelocity(x: Double, phases: Phases, massFlux: Double): Double`

**Kotlin:** `fun superficialLiquidVelocity(x: Float, phases: PhasesF32, massFlux: Float): Float`

**Kotlin:** `fun superficialLiquidVelocity(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured): MeasuredResult`

**Kotlin:** `fun superficialLiquidVelocityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### slipQuality

**In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The quality, no unit, from 0 to 1.

**Kotlin:** `fun slipQuality(alpha: Double, phases: Phases, slip: Double): Double`

**Kotlin:** `fun slipQuality(alpha: Float, phases: PhasesF32, slip: Float): Float`

**Kotlin:** `fun slipQuality(alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, slip: Measured): MeasuredResult`

**Kotlin:** `fun slipQualityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### slipRatio

**In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

**Inputs:**
- `x`: the quality, no unit. More than 0 and less than 1.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The slip ratio, no unit.

**Kotlin:** `fun slipRatio(x: Double, alpha: Double, phases: Phases): Double`

**Kotlin:** `fun slipRatio(x: Float, alpha: Float, phases: PhasesF32): Float`

**Kotlin:** `fun slipRatio(x: Measured, alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun slipRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### friedelMultiplier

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

**Kotlin:** `fun friedelMultiplier(x: Double, phases: Phases, sigma: Double, massFlux: Double, diameter: Double, fLiquidOnly: Double, fGasOnly: Double, g: Double): Double`

**Kotlin:** `fun friedelMultiplier(x: Float, phases: PhasesF32, sigma: Float, massFlux: Float, diameter: Float, fLiquidOnly: Float, fGasOnly: Float, g: Float): Float`

**Kotlin:** `fun friedelMultiplier(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, sigma: Measured, massFlux: Measured, diameter: Measured, fLiquidOnly: Measured, fGasOnly: Measured, g: Measured): MeasuredResult`

**Kotlin:** `fun friedelMultiplierPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### voidWeightedDensity

**In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**Kotlin:** `fun voidWeightedDensity(alpha: Double, phases: Phases): Double`

**Kotlin:** `fun voidWeightedDensity(alpha: Float, phases: PhasesF32): Float`

**Kotlin:** `fun voidWeightedDensity(alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun voidWeightedDensityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### momentumDensity

**In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**Kotlin:** `fun momentumDensity(x: Double, alpha: Double, phases: Phases): Double`

**Kotlin:** `fun momentumDensity(x: Float, alpha: Float, phases: PhasesF32): Float`

**Kotlin:** `fun momentumDensity(x: Measured, alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun momentumDensityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### hydrostaticGradient

**In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `g`: the acceleration of gravity, in m/s². More than 0.
- `sin_angle`: the sine of the angle of the pipe above horizontal, no unit. From -1 (straight down) to 1 (straight up).

**Result:** The pressure gradient, in Pa/m.

**Kotlin:** `fun hydrostaticGradient(alpha: Double, phases: Phases, g: Double, sinAngle: Double): Double`

**Kotlin:** `fun hydrostaticGradient(alpha: Float, phases: PhasesF32, g: Float, sinAngle: Float): Float`

**Kotlin:** `fun hydrostaticGradient(alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, g: Measured, sinAngle: Measured): MeasuredResult`

**Kotlin:** `fun hydrostaticGradientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### gasVelocity

**In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The gas speed, in m/s.

**Kotlin:** `fun gasVelocity(x: Double, alpha: Double, phases: Phases, massFlux: Double): Double`

**Kotlin:** `fun gasVelocity(x: Float, alpha: Float, phases: PhasesF32, massFlux: Float): Float`

**Kotlin:** `fun gasVelocity(x: Measured, alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured): MeasuredResult`

**Kotlin:** `fun gasVelocityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### liquidVelocity

**In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The liquid speed, in m/s.

**Kotlin:** `fun liquidVelocity(x: Double, alpha: Double, phases: Phases, massFlux: Double): Double`

**Kotlin:** `fun liquidVelocity(x: Float, alpha: Float, phases: PhasesF32, massFlux: Float): Float`

**Kotlin:** `fun liquidVelocity(x: Measured, alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured): MeasuredResult`

**Kotlin:** `fun liquidVelocityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### driftFluxVoidFraction

**In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun driftFluxVoidFraction(x: Double, phases: Phases, massFlux: Double, c0: Double, driftVelocity: Double): Double`

**Kotlin:** `fun driftFluxVoidFraction(x: Float, phases: PhasesF32, massFlux: Float, c0: Float, driftVelocity: Float): Float`

**Kotlin:** `fun driftFluxVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured, c0: Measured, driftVelocity: Measured): MeasuredResult`

**Kotlin:** `fun driftFluxVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### rouhaniAxelssonVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0 (9.81 on Earth).

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun rouhaniAxelssonVoidFraction(x: Double, phases: Phases, sigma: Double, massFlux: Double, g: Double): Double`

**Kotlin:** `fun rouhaniAxelssonVoidFraction(x: Float, phases: PhasesF32, sigma: Float, massFlux: Float, g: Float): Float`

**Kotlin:** `fun rouhaniAxelssonVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, sigma: Measured, massFlux: Measured, g: Measured): MeasuredResult`

**Kotlin:** `fun rouhaniAxelssonVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### chisholmBCoefficient

**In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

**Inputs:**
- `gamma`: the square root of the gas-only gradient divided by the square root of the liquid-only gradient, no unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The coefficient B, no unit.

**Kotlin:** `fun chisholmBCoefficient(gamma: Double, massFlux: Double): Double`

**Kotlin:** `fun chisholmBCoefficient(gamma: Float, massFlux: Float): Float`

**Kotlin:** `fun chisholmBCoefficient(gamma: Measured, massFlux: Measured): MeasuredResult`

**Kotlin:** `fun chisholmBCoefficientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### chisholmBMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The multiplier, no unit.

**Kotlin:** `fun chisholmBMultiplier(x: Double, dpLiquidOnly: Double, dpGasOnly: Double, massFlux: Double): Double`

**Kotlin:** `fun chisholmBMultiplier(x: Float, dpLiquidOnly: Float, dpGasOnly: Float, massFlux: Float): Float`

**Kotlin:** `fun chisholmBMultiplier(x: Measured, dpLiquidOnly: Measured, dpGasOnly: Measured, massFlux: Measured): MeasuredResult`

**Kotlin:** `fun chisholmBMultiplierPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### chisholmBGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**Kotlin:** `fun chisholmBGradient(x: Double, dpLiquidOnly: Double, dpGasOnly: Double, massFlux: Double): Double`

**Kotlin:** `fun chisholmBGradient(x: Float, dpLiquidOnly: Float, dpGasOnly: Float, massFlux: Float): Float`

**Kotlin:** `fun chisholmBGradient(x: Measured, dpLiquidOnly: Measured, dpGasOnly: Measured, massFlux: Measured): MeasuredResult`

**Kotlin:** `fun chisholmBGradientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### driftFluxQuality

**In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter, no unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The quality, no unit, from 0 to 1.

**Kotlin:** `fun driftFluxQuality(alpha: Double, phases: Phases, massFlux: Double, c0: Double, driftVelocity: Double): Double`

**Kotlin:** `fun driftFluxQuality(alpha: Float, phases: PhasesF32, massFlux: Float, c0: Float, driftVelocity: Float): Float`

**Kotlin:** `fun driftFluxQuality(alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured, c0: Measured, driftVelocity: Measured): MeasuredResult`

**Kotlin:** `fun driftFluxQualityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### totalSuperficialVelocity

**In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The total superficial velocity, in m/s.

**Kotlin:** `fun totalSuperficialVelocity(x: Double, phases: Phases, massFlux: Double): Double`

**Kotlin:** `fun totalSuperficialVelocity(x: Float, phases: PhasesF32, massFlux: Float): Float`

**Kotlin:** `fun totalSuperficialVelocity(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured): MeasuredResult`

**Kotlin:** `fun totalSuperficialVelocityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### thomVoidFraction

**In plain words:** Estimates the gas area share from the gas mass share and a supplied coefficient.

**Inputs:**
- none

**Result:** Gas area share, no unit, from 0 to 1 for ordinary finite arithmetic.

**Kotlin:** `fun thomVoidFraction(x: Double, gamma: Double): Double`

**Kotlin:** `fun thomVoidFraction(x: Float, gamma: Float): Float`

**Kotlin:** `fun thomVoidFraction(x: Measured, gamma: Measured): MeasuredResult`

**Kotlin:** `fun thomVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### thomBoilingSuperheat

**In plain words:** Estimates how much hotter a water-boiling wall is than the boiling temperature.

**Inputs:**
- none

**Result:** Wall superheat in K.

**Kotlin:** `fun thomBoilingSuperheat(heatFlux: Double, pressure: Double): Double`

**Kotlin:** `fun thomBoilingSuperheat(heatFlux: Float, pressure: Float): Float`

**Kotlin:** `fun thomBoilingSuperheat(heatFlux: Measured, pressure: Measured): MeasuredResult`

**Kotlin:** `fun thomBoilingSuperheatPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### cooperPoolBoilingHtc

**In plain words:** Estimates how readily a boiling pool transfers heat from a heated surface.

**Inputs:**
- none

**Result:** Heat transfer coefficient in W/(m² K).

**Kotlin:** `fun cooperPoolBoilingHtc(pR: Double, roughnessUm: Double, molarMass: Double, heatFlux: Double): Double`

**Kotlin:** `fun cooperPoolBoilingHtc(pR: Float, roughnessUm: Float, molarMass: Float, heatFlux: Float): Float`

**Kotlin:** `fun cooperPoolBoilingHtc(pR: Measured, roughnessUm: Measured, molarMass: Measured, heatFlux: Measured): MeasuredResult`

**Kotlin:** `fun cooperPoolBoilingHtcPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### chenEnhancementFactor

**In plain words:** Estimates the factor used to increase the moving-liquid part of a boiling heat transfer estimate.

**Inputs:**
- none

**Result:** Enhancement factor, no unit, at least 1 for ordinary finite arithmetic.

**Kotlin:** `fun chenEnhancementFactor(xTt: Double): Double`

**Kotlin:** `fun chenEnhancementFactor(xTt: Float): Float`

**Kotlin:** `fun chenEnhancementFactor(xTt: Measured): MeasuredResult`

**Kotlin:** `fun chenEnhancementFactorPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### chenSuppressionFactor

**In plain words:** Estimates how much moving flow reduces the bubble-forming part of a boiling heat transfer estimate.

**Inputs:**
- none

**Result:** Suppression factor, no unit; zero input gives 1, and increasing input reduces the result toward zero.

**Kotlin:** `fun chenSuppressionFactor(reTp: Double): Double`

**Kotlin:** `fun chenSuppressionFactor(reTp: Float): Float`

**Kotlin:** `fun chenSuppressionFactor(reTp: Measured): MeasuredResult`

**Kotlin:** `fun chenSuppressionFactorPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### nusseltVerticalCondensationHtc

**In plain words:** Estimates heat transfer through a liquid film formed when vapour condenses on a vertical plate.

**Inputs:**
- none

**Result:** Mean heat transfer coefficient in W/(m² K).

**Kotlin:** `fun nusseltVerticalCondensationHtc(rhoLiquid: Double, rhoGas: Double, muLiquid: Double, kLiquid: Double, hFg: Double, g: Double, length: Double, deltaT: Double): Double`

**Kotlin:** `fun nusseltVerticalCondensationHtc(rhoLiquid: Float, rhoGas: Float, muLiquid: Float, kLiquid: Float, hFg: Float, g: Float, length: Float, deltaT: Float): Float`

**Kotlin:** `fun nusseltVerticalCondensationHtc(rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, kLiquid: Measured, hFg: Measured, g: Measured, length: Measured, deltaT: Measured): MeasuredResult`

**Kotlin:** `fun nusseltVerticalCondensationHtcPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### shahCondensationHtc

**In plain words:** Estimates heat transfer during condensation inside a tube from a liquid-only reference coefficient.

**Inputs:**
- none

**Result:** Heat transfer coefficient in W/(m² K).

**Kotlin:** `fun shahCondensationHtc(hLiquid: Double, x: Double, pR: Double): Double`

**Kotlin:** `fun shahCondensationHtc(hLiquid: Float, x: Float, pR: Float): Float`

**Kotlin:** `fun shahCondensationHtc(hLiquid: Measured, x: Measured, pR: Measured): MeasuredResult`

**Kotlin:** `fun shahCondensationHtcPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### criticalPressureRatioLeung

**In plain words:** Estimates critical pressure divided by upstream reference pressure from a supplied flow parameter.

**Inputs:**
- none

**Result:** Critical pressure ratio, no unit, intended between 0 and 1.

**Kotlin:** `fun criticalPressureRatioLeung(w: Double): Double`

**Kotlin:** `fun criticalPressureRatioLeung(w: Float): Float`

**Kotlin:** `fun criticalPressureRatioLeung(w: Measured): MeasuredResult`

**Kotlin:** `fun criticalPressureRatioLeungPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### criticalMassFluxLeung

**In plain words:** Estimates the limiting mass flow per pipe area from upstream properties and the supplied omega parameter.

**Inputs:**
- none

**Result:** Critical mass flux in kg/(m² s).

**Kotlin:** `fun criticalMassFluxLeung(w: Double, p0: Double, rho0: Double): Double`

**Kotlin:** `fun criticalMassFluxLeung(w: Float, p0: Float, rho0: Float): Float`

**Kotlin:** `fun criticalMassFluxLeung(w: Measured, p0: Measured, rho0: Measured): MeasuredResult`

**Kotlin:** `fun criticalMassFluxLeungPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### criticalSlipRatioFauske

**In plain words:** Estimates gas speed divided by liquid speed for the Fauske critical-flow model.

**Inputs:**
- none

**Result:** Slip ratio, no unit, at least 1 for finite arithmetic.

**Kotlin:** `fun criticalSlipRatioFauske(rhoLiquid: Double, rhoGas: Double): Double`

**Kotlin:** `fun criticalSlipRatioFauske(rhoLiquid: Float, rhoGas: Float): Float`

**Kotlin:** `fun criticalSlipRatioFauske(rhoLiquid: Measured, rhoGas: Measured): MeasuredResult`

**Kotlin:** `fun criticalSlipRatioFauskePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### criticalSlipRatioMoody

**In plain words:** Estimates gas speed divided by liquid speed for the Moody critical-flow model.

**Inputs:**
- none

**Result:** Slip ratio, no unit, at least 1 for finite arithmetic.

**Kotlin:** `fun criticalSlipRatioMoody(rhoLiquid: Double, rhoGas: Double): Double`

**Kotlin:** `fun criticalSlipRatioMoody(rhoLiquid: Float, rhoGas: Float): Float`

**Kotlin:** `fun criticalSlipRatioMoody(rhoLiquid: Measured, rhoGas: Measured): MeasuredResult`

**Kotlin:** `fun criticalSlipRatioMoodyPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### fittingMultiplierHomogeneous

**In plain words:** Estimates a local fitting-loss multiplier when both phases move at one speed.

**Inputs:**
- none

**Result:** Fitting-loss multiplier, no unit.

**Kotlin:** `fun fittingMultiplierHomogeneous(x: Double, rhoLiquid: Double, rhoGas: Double): Double`

**Kotlin:** `fun fittingMultiplierHomogeneous(x: Float, rhoLiquid: Float, rhoGas: Float): Float`

**Kotlin:** `fun fittingMultiplierHomogeneous(x: Measured, rhoLiquid: Measured, rhoGas: Measured): MeasuredResult`

**Kotlin:** `fun fittingMultiplierHomogeneousPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### fittingMultiplierChisholm

**In plain words:** Estimates a local fitting-loss multiplier from quality, densities and a coefficient you supply.

**Inputs:**
- none

**Result:** Fitting-loss multiplier, no unit.

**Kotlin:** `fun fittingMultiplierChisholm(x: Double, rhoLiquid: Double, rhoGas: Double, b: Double): Double`

**Kotlin:** `fun fittingMultiplierChisholm(x: Float, rhoLiquid: Float, rhoGas: Float, b: Float): Float`

**Kotlin:** `fun fittingMultiplierChisholm(x: Measured, rhoLiquid: Measured, rhoGas: Measured, b: Measured): MeasuredResult`

**Kotlin:** `fun fittingMultiplierChisholmPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### gronnerudMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The multiplier, no unit.

**Kotlin:** `fun gronnerudMultiplier(x: Double, phases: Phases, massFlux: Double, diameter: Double, g: Double): Double`

**Kotlin:** `fun gronnerudMultiplier(x: Float, phases: PhasesF32, massFlux: Float, diameter: Float, g: Float): Float`

**Kotlin:** `fun gronnerudMultiplier(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured, diameter: Measured, g: Measured): MeasuredResult`

**Kotlin:** `fun gronnerudMultiplierPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### gronnerudGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The two-phase friction pressure gradient, in the unit of `dp_liquid_only`.

**Kotlin:** `fun gronnerudGradient(x: Double, phases: Phases, dpLiquidOnly: Double, massFlux: Double, diameter: Double, g: Double): Double`

**Kotlin:** `fun gronnerudGradient(x: Float, phases: PhasesF32, dpLiquidOnly: Float, massFlux: Float, diameter: Float, g: Float): Float`

**Kotlin:** `fun gronnerudGradient(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, dpLiquidOnly: Measured, massFlux: Measured, diameter: Measured, g: Measured): MeasuredResult`

**Kotlin:** `fun gronnerudGradientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### accelerationPressureChange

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

**Kotlin:** `fun accelerationPressureChange(massFlux: Double, xIn: Double, alphaIn: Double, phasesIn: Phases, xOut: Double, alphaOut: Double, phasesOut: Phases): Double`

**Kotlin:** `fun accelerationPressureChange(massFlux: Float, xIn: Float, alphaIn: Float, phasesIn: PhasesF32, xOut: Float, alphaOut: Float, phasesOut: PhasesF32): Float`

**Kotlin:** `fun accelerationPressureChange(massFlux: Measured, xIn: Measured, alphaIn: Measured, rhoLiquidIn: Measured, rhoGasIn: Measured, muLiquidIn: Measured, muGasIn: Measured, xOut: Measured, alphaOut: Measured, rhoLiquidOut: Measured, rhoGasOut: Measured, muLiquidOut: Measured, muGasOut: Measured): MeasuredResult`

**Kotlin:** `fun accelerationPressureChangePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### homogeneousAccelerationPressureChange

**In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `x_in`: the quality at the inlet, no unit. From 0 to 1, both included.
- `phases_in`: the phase properties at the inlet.
- `x_out`: the quality at the outlet, no unit. From 0 to 1, both included.
- `phases_out`: the phase properties at the outlet.

**Result:** The pressure change, in Pa.

**Kotlin:** `fun homogeneousAccelerationPressureChange(massFlux: Double, xIn: Double, phasesIn: Phases, xOut: Double, phasesOut: Phases): Double`

**Kotlin:** `fun homogeneousAccelerationPressureChange(massFlux: Float, xIn: Float, phasesIn: PhasesF32, xOut: Float, phasesOut: PhasesF32): Float`

**Kotlin:** `fun homogeneousAccelerationPressureChange(massFlux: Measured, xIn: Measured, rhoLiquidIn: Measured, rhoGasIn: Measured, muLiquidIn: Measured, muGasIn: Measured, xOut: Measured, rhoLiquidOut: Measured, rhoGasOut: Measured, muLiquidOut: Measured, muGasOut: Measured): MeasuredResult`

**Kotlin:** `fun homogeneousAccelerationPressureChangePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### gregoryScottVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun gregoryScottVoidFraction(x: Double, phases: Phases): Double`

**Kotlin:** `fun gregoryScottVoidFraction(x: Float, phases: PhasesF32): Float`

**Kotlin:** `fun gregoryScottVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun gregoryScottVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### nicklinWilkesDavidsonVoidFraction

**In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun nicklinWilkesDavidsonVoidFraction(x: Double, phases: Phases, massFlux: Double, diameter: Double, g: Double): Double`

**Kotlin:** `fun nicklinWilkesDavidsonVoidFraction(x: Float, phases: PhasesF32, massFlux: Float, diameter: Float, g: Float): Float`

**Kotlin:** `fun nicklinWilkesDavidsonVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured, diameter: Measured, g: Measured): MeasuredResult`

**Kotlin:** `fun nicklinWilkesDavidsonVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### dixVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun dixVoidFraction(x: Double, phases: Phases, sigma: Double, massFlux: Double, g: Double): Double`

**Kotlin:** `fun dixVoidFraction(x: Float, phases: PhasesF32, sigma: Float, massFlux: Float, g: Float): Float`

**Kotlin:** `fun dixVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, sigma: Measured, massFlux: Measured, g: Measured): MeasuredResult`

**Kotlin:** `fun dixVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### rouhaniAxelsson2VoidFraction

**In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun rouhaniAxelsson2VoidFraction(x: Double, phases: Phases, sigma: Double, massFlux: Double, diameter: Double, g: Double): Double`

**Kotlin:** `fun rouhaniAxelsson2VoidFraction(x: Float, phases: PhasesF32, sigma: Float, massFlux: Float, diameter: Float, g: Float): Float`

**Kotlin:** `fun rouhaniAxelsson2VoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, sigma: Measured, massFlux: Measured, diameter: Measured, g: Measured): MeasuredResult`

**Kotlin:** `fun rouhaniAxelsson2VoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### fauskeVoidFraction

**In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun fauskeVoidFraction(x: Double, phases: Phases): Double`

**Kotlin:** `fun fauskeVoidFraction(x: Float, phases: PhasesF32): Float`

**Kotlin:** `fun fauskeVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun fauskeVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### huqLothVoidFraction

**In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun huqLothVoidFraction(x: Double, phases: Phases): Double`

**Kotlin:** `fun huqLothVoidFraction(x: Float, phases: PhasesF32): Float`

**Kotlin:** `fun huqLothVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun huqLothVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

### baroczyVoidFraction

**In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Kotlin:** `fun baroczyVoidFraction(x: Double, phases: Phases): Double`

**Kotlin:** `fun baroczyVoidFraction(x: Float, phases: PhasesF32): Float`

**Kotlin:** `fun baroczyVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult`

**Kotlin:** `fun baroczyVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult`

<!-- END GENERATED FUNCTIONS -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
