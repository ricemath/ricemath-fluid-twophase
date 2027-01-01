**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/vb/README.md)

# ricemath-fluid-twophase for Java

This library gives you the pressure drop, the void fraction and other values for a mix of gas and liquid in a pipe. The Java package `com.ricemath.fluidtwophase` calls the C library of this project. You call ordinary static methods. Every method has a `double` form and a `float` form.

## Install

You need Java 22 or newer. The package uses the Foreign Function and Memory API, which is final since Java 22. It needs no other package.

Install with Maven using version 0.1.2:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-fluid-twophase</artifactId>
  <version>0.1.2</version>
</dependency>
```

Or with Gradle:

```groovy
implementation 'com.ricemath:ricemath-fluid-twophase:0.1.2'
```

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-fluid-twophase-capi`
2. Compile the Java files: `javac --release 22 -d build/classes $(find java/src/main/java -name '*.java')`
3. Make the jar: `jar --create --file build/ricemath-fluid-twophase.jar -C build/classes .`
4. Put the jar on your class path. Start Java with `--enable-native-access=ALL-UNNAMED` and `-Dricemath.fluid-twophase.lib=<full path of the C library in target/release/>`.

Start Java with `--enable-native-access=ALL-UNNAMED`. The jar contains the C library;
you do not need a separate native installation. Supported platforms are Linux
(glibc) x86_64 and aarch64, macOS x86_64 and aarch64, and Windows x86_64.
The loader reads `native/<os>-<arch>/<file>` from the jar, extracts it to a private
process temporary directory, and unloads and removes it at JVM shutdown.

To use a separately built C library, set `ricemath.fluid-twophase.lib` to its
absolute filename, or set `RICEMATH_FLUID_TWOPHASE_LIB`. The property takes
precedence over the environment variable, then the loader tries the jar.
An absent platform produces an error naming the platform and the property.

For Maven packaging, stage the native binaries in
`java/src/main/resources/native/<os>-<arch>/`, then run `mvn -f java/pom.xml package`.
The Maven workflow assembles all five platforms and tests the same jar on each.
A manual workflow run builds and tests only. A `v*` tag can publish through the
`maven-central` environment after tests pass. The environment needs
`MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD`, `MAVEN_GPG_PRIVATE_KEY` and
`MAVEN_GPG_PASSPHRASE`; missing values stop publishing with a clear error.
An existing version on Maven Central is skipped.

## Example

```java
import com.ricemath.fluidtwophase.FluidTwophase;
import com.ricemath.fluidtwophase.Phases;

public final class Example {
    public static void main(String[] args) {
        Phases water = FluidTwophase.phasesNew(1000.0, 1.0, 1.0e-3, 1.0e-5);
        double alpha = FluidTwophase.homogeneousVoidFraction(0.5, water);
        System.out.println(String.format("%.6f", alpha));
    }
}
```

Output:

```
0.999001
```

The mass fraction of gas is 0.5. Half of the mass is gas, and the gas is 1000 times lighter. So the gas fills 99.9 percent of the pipe.

## How to read an error

When the C library rejects an input, the method throws `FluidTwophaseException`. The exception has these parts:

- `kind()`: an `ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `inputPosition()`: the zero-based place of the bad input, or -1 when no input is named.
- `field()`: the name of the bad value. For the four numbers of a `Phases` value, it names the number.
- `reason()`: a short text from the library.
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()`: more facts, or `null` when the library gives none.

```java
try {
    FluidTwophase.homogeneousVoidFraction(2.0, water);
} catch (FluidTwophaseException e) {
    System.out.println(e.kind() + " " + e.inputPosition());
}
```

Output (with `water` from the example above):

```
INVALID_INPUT 0
```

The program does not stop. The quality `x` must be from 0 to 1.

## Numbers with an uncertainty

The 55 functions that the C header `ricemath_fluid_twophase_uncertain.h` lists have two more forms. The plain
methods do not change.

- Same name, one `Measured` for each input in the order of the plain method. A `Phases` value is its four
  properties (`rhoLiquid`, `rhoGas`, `muLiquid`, `muGas`). The result is a `MeasuredResult`.
- The name with the ending `Propagate`: `double[] values`, `double[] stdDevs` and a `double[][]` correlation
  matrix, or `null` for independent inputs. Standard deviations have the unit of their input (a temperature
  difference for a temperature).

Both forms call the C function `_propagate` and give the same nominal bits as the plain method. A nominal input
outside its range throws `FluidTwophaseException`. An input whose two-standard-deviation interval leaves its range
gives a full result with the warning `near_limit` and one `System.Logger` WARNING. A jump at a seam makes the
output unavailable; `value()` and `stdDev()` then throw. `tools/gen_java_uncertain.py` writes these methods.

Plain calls do not change: a plain call with `double` or `float` arguments needs no cast and gives the same bits
as before. The two calls below use the same method name. The measured call takes the arguments in the plain order.

```java
// Plain call
double plain = FluidTwophase.thomVoidFraction(0.3, 20.0);

// Same name, with a measured value for each input
MeasuredResult r = FluidTwophase.thomVoidFraction(new Measured(0.3, 0.003), new Measured(20.0, 0.2));
double value = r.value();   // has the same bits as plain
double stdDev = r.stdDev();
```

## Functions that are not Java methods

Each other function of the C header is a Java method. These three are not, for the reasons given:

- `errorKind`: the C function turns a status number into a kind number. Java gives you the kind as `ErrorKind` and never shows a status number.
- `errorKindName`: the C function gives the name of a kind number. Use `ErrorKind.name()`.
- The library has no function that takes a slice or a callback, so no method needs a `double[]` or a callback.

## Functions

Each function has a `double` form and a `float` form with the same name. An input named `phases` is a `Phases` value (a `PhasesF32` value in the `float` form). Make it with `phasesNew`.

### phasesNew

**In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.

**Inputs:**
- `rho_liquid`: the density of the liquid, in kg/m³. More than 0.
- `rho_gas`: the density of the gas, in kg/m³. More than 0 and less than `rho_liquid`.
- `mu_liquid`: the dynamic viscosity of the liquid, in Pa s. More than 0.
- `mu_gas`: the dynamic viscosity of the gas, in Pa s. More than 0 and not more than `mu_liquid`.

**Result:** A `Phases` value. The methods `rho_liquid()`, `rho_gas()`, `mu_liquid()` and `mu_gas()` give the four numbers back.

**Java:** `static Phases phasesNew(double rhoLiquid, double rhoGas, double muLiquid, double muGas)`

### homogeneousVoidFraction

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double homogeneousVoidFraction(double x, Phases phases)`

### homogeneousDensity

**In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture density, in the density unit of `phases` (for example kg/m³).

**Java:** `static double homogeneousDensity(double x, Phases phases)`

### mcadamsViscosity

**In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).

**Java:** `static double mcadamsViscosity(double x, Phases phases)`

### lockhartMartinelliXtt

**In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

**Inputs:**
- `x`: the quality, no unit. More than 0 and not more than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The Lockhart-Martinelli parameter `Xtt`, no unit.

**Java:** `static double lockhartMartinelliXtt(double x, Phases phases)`

### slipVoidFraction

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double slipVoidFraction(double x, Phases phases, double slip)`

### ziviVoidFraction

**In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double ziviVoidFraction(double x, Phases phases)`

### chisholmVoidFraction

**In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double chisholmVoidFraction(double x, Phases phases)`

### smithVoidFraction

**In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double smithVoidFraction(double x, Phases phases)`

### armandVoidFraction

**In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double armandVoidFraction(double x, Phases phases)`

### lockhartMartinelliVoidFraction

**In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double lockhartMartinelliVoidFraction(double x, Phases phases)`

### martinelliParameter

**In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. More than 0.

**Result:** The Martinelli parameter, no unit.

**Java:** `static double martinelliParameter(double dpLiquid, double dpGas)`

### chisholmLiquidMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. More than 0.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5).

**Result:** The liquid multiplier, no unit.

**Java:** `static double chisholmLiquidMultiplier(double martinelli, double c)`

### chisholmGasMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`.

**Result:** The gas multiplier, no unit.

**Java:** `static double chisholmGasMultiplier(double martinelli, double c)`

### lockhartMartinelliGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**Java:** `static double lockhartMartinelliGradient(double dpLiquid, double dpGas, double c)`

### equilibriumQuality

**In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

**Inputs:**
- `enthalpy`: the enthalpy of the mixture, in J/kg. Any finite number.
- `h_liquid`: the enthalpy of the liquid, in J/kg. Any finite number.
- `h_gas`: the enthalpy of the gas, in J/kg. It must be more than `h_liquid`.

**Result:** The quality, no unit. It is not limited to the range 0 to 1.

**Java:** `static double equilibriumQuality(double enthalpy, double hLiquid, double hGas)`

### twoPhaseFroudeNumber

**In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The Froude number, no unit.

**Java:** `static double twoPhaseFroudeNumber(double massFlux, double density, double diameter, double g)`

### twoPhaseWeberNumber

**In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.

**Result:** The Weber number, no unit.

**Java:** `static double twoPhaseWeberNumber(double massFlux, double density, double diameter, double sigma)`

### frictionGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

**Inputs:**
- `darcy_f`: the Darcy friction factor, no unit. More than 0.
- `mass_flux`: the mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `density`: the density of the fluid, in kg/m³. More than 0.

**Result:** The friction pressure gradient, in Pa/m.

**Java:** `static double frictionGradient(double darcyF, double massFlux, double diameter, double density)`

### mullerSteinhagenHeckGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**Java:** `static double mullerSteinhagenHeckGradient(double x, double dpLiquidOnly, double dpGasOnly)`

### superficialGasVelocity

**In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial gas velocity, in m/s.

**Java:** `static double superficialGasVelocity(double x, Phases phases, double massFlux)`

### superficialLiquidVelocity

**In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial liquid velocity, in m/s.

**Java:** `static double superficialLiquidVelocity(double x, Phases phases, double massFlux)`

### slipQuality

**In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The quality, no unit, from 0 to 1.

**Java:** `static double slipQuality(double alpha, Phases phases, double slip)`

### slipRatio

**In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

**Inputs:**
- `x`: the quality, no unit. More than 0 and less than 1.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The slip ratio, no unit.

**Java:** `static double slipRatio(double x, double alpha, Phases phases)`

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

**Java:** `static double friedelMultiplier(double x, Phases phases, double sigma, double massFlux, double diameter, double fLiquidOnly, double fGasOnly, double g)`

### voidWeightedDensity

**In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**Java:** `static double voidWeightedDensity(double alpha, Phases phases)`

### momentumDensity

**In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**Java:** `static double momentumDensity(double x, double alpha, Phases phases)`

### hydrostaticGradient

**In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `g`: the acceleration of gravity, in m/s². More than 0.
- `sin_angle`: the sine of the angle of the pipe above horizontal, no unit. From -1 (straight down) to 1 (straight up).

**Result:** The pressure gradient, in Pa/m.

**Java:** `static double hydrostaticGradient(double alpha, Phases phases, double g, double sinAngle)`

### gasVelocity

**In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The gas speed, in m/s.

**Java:** `static double gasVelocity(double x, double alpha, Phases phases, double massFlux)`

### liquidVelocity

**In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The liquid speed, in m/s.

**Java:** `static double liquidVelocity(double x, double alpha, Phases phases, double massFlux)`

### driftFluxVoidFraction

**In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double driftFluxVoidFraction(double x, Phases phases, double massFlux, double c0, double driftVelocity)`

### rouhaniAxelssonVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0 (9.81 on Earth).

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double rouhaniAxelssonVoidFraction(double x, Phases phases, double sigma, double massFlux, double g)`

### chisholmBCoefficient

**In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

**Inputs:**
- `gamma`: the square root of the gas-only gradient divided by the square root of the liquid-only gradient, no unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The coefficient B, no unit.

**Java:** `static double chisholmBCoefficient(double gamma, double massFlux)`

### chisholmBMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The multiplier, no unit.

**Java:** `static double chisholmBMultiplier(double x, double dpLiquidOnly, double dpGasOnly, double massFlux)`

### chisholmBGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**Java:** `static double chisholmBGradient(double x, double dpLiquidOnly, double dpGasOnly, double massFlux)`

### driftFluxQuality

**In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter, no unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The quality, no unit, from 0 to 1.

**Java:** `static double driftFluxQuality(double alpha, Phases phases, double massFlux, double c0, double driftVelocity)`

### totalSuperficialVelocity

**In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The total superficial velocity, in m/s.

**Java:** `static double totalSuperficialVelocity(double x, Phases phases, double massFlux)`

### thomVoidFraction

**In plain words:** Calls the C function `thom_void_fraction`.

### thomBoilingSuperheat

**In plain words:** Calls the C function `thom_boiling_superheat`.

### cooperPoolBoilingHtc

**In plain words:** Calls the C function `cooper_pool_boiling_htc`.

### chenEnhancementFactor

**In plain words:** Calls the C function `chen_enhancement_factor`.

### chenSuppressionFactor

**In plain words:** Calls the C function `chen_suppression_factor`.

### nusseltVerticalCondensationHtc

**In plain words:** Calls the C function `nusselt_vertical_condensation_htc`.

### shahCondensationHtc

**In plain words:** Calls the C function `shah_condensation_htc`.

### criticalPressureRatioLeung

**In plain words:** Calls the C function `critical_pressure_ratio_leung`.

### criticalMassFluxLeung

**In plain words:** Calls the C function `critical_mass_flux_leung`.

### criticalSlipRatioFauske

**In plain words:** Calls the C function `critical_slip_ratio_fauske`.

### criticalSlipRatioMoody

**In plain words:** Calls the C function `critical_slip_ratio_moody`.

### fittingMultiplierHomogeneous

**In plain words:** Calls the C function `fitting_multiplier_homogeneous`.

### fittingMultiplierChisholm

**In plain words:** Calls the C function `fitting_multiplier_chisholm`.

### gronnerudMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The multiplier, no unit.

**Java:** `static double gronnerudMultiplier(double x, Phases phases, double massFlux, double diameter, double g)`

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

**Java:** `static double gronnerudGradient(double x, Phases phases, double dpLiquidOnly, double massFlux, double diameter, double g)`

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

**Java:** `static double accelerationPressureChange(double massFlux, double xIn, double alphaIn, Phases phasesIn, double xOut, double alphaOut, Phases phasesOut)`

### homogeneousAccelerationPressureChange

**In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `x_in`: the quality at the inlet, no unit. From 0 to 1, both included.
- `phases_in`: the phase properties at the inlet.
- `x_out`: the quality at the outlet, no unit. From 0 to 1, both included.
- `phases_out`: the phase properties at the outlet.

**Result:** The pressure change, in Pa.

**Java:** `static double homogeneousAccelerationPressureChange(double massFlux, double xIn, Phases phasesIn, double xOut, Phases phasesOut)`

### gregoryScottVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double gregoryScottVoidFraction(double x, Phases phases)`

### nicklinWilkesDavidsonVoidFraction

**In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double nicklinWilkesDavidsonVoidFraction(double x, Phases phases, double massFlux, double diameter, double g)`

### dixVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double dixVoidFraction(double x, Phases phases, double sigma, double massFlux, double g)`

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

**Java:** `static double rouhaniAxelsson2VoidFraction(double x, Phases phases, double sigma, double massFlux, double diameter, double g)`

### fauskeVoidFraction

**In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double fauskeVoidFraction(double x, Phases phases)`

### huqLothVoidFraction

**In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double huqLothVoidFraction(double x, Phases phases)`

### baroczyVoidFraction

**In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**Java:** `static double baroczyVoidFraction(double x, Phases phases)`

Not in this language: batch_kernel, homogeneous_density_batch, homogeneous_void_fraction_batch, mcadams_viscosity_batch, slip_void_fraction_batch (these functions are in the Rust library only).

## Release notes

- 0.1: the first Java release. All functions of the C library as static methods, with `double` and `float` forms.

More: https://github.com/ricemath/ricemath-fluid-twophase/tree/main/java

## Technical notes

For an offline source build, use `tools/gate.sh`: its Java step uses `javac` and `jar`, with no Maven download.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## C number forms

The C header also declares these forms for functions that have a plain C form:

- `*_ratio`: the forms of this language come with its own task.
- `*_i64`: the forms of this language come with its own task.

The coverage test checks these exceptions and still requires every plain and float Java method.
