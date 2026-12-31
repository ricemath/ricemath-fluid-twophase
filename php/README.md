**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/vb/README.md)

# ricemath-fluid-twophase for PHP

This library gives you the pressure drop, the void fraction and other values for a mix of gas and liquid in a pipe. The PHP package `ricemath/fluid-twophase` calls the C library of this project with the FFI extension of PHP. You call ordinary static methods of the class `FluidTwophase`. Every function has a `double` form (the name), a `float` form (the name with `F32` at the end) and forms that give a result with a standard deviation.

## Install

You need PHP 8.2 or newer with the extension `ffi`. The package needs no other package. The code runs on PHP 8.2 to 8.5.

The package is not in a package index yet. Build it from the source. Do these steps:

1. Copy the folder `php/` of the repository to your project, for example to `libs/fluid-twophase/`.
2. Build the C library in the repository folder: `cargo build --release -p ricemath-fluid-twophase-capi`. The file is `target/release/libricemath_fluid_twophase_capi.so` (`.dylib` on macOS, `ricemath_fluid_twophase_capi.dll` on Windows).
3. Add a Composer path repository to the `composer.json` of your project, and ask for the package:

```json
{
    "repositories": [{"type": "path", "url": "libs/fluid-twophase"}],
    "require": {"ricemath/fluid-twophase": "*"}
}
```

4. Run `composer update` to make the folder `vendor/`. Without Composer, use `require 'libs/fluid-twophase/src/autoload.php';`.

The package looks for the C library in this order. The error text names each place that it tried.

1. The environment variable `RICEMATH_FLUID_TWOPHASE_LIB`: the full path of the library file.
2. The folder `lib/` inside the package folder (copy the library file there).
3. The system search of the operating system (the file name alone).

### The setting ffi.enable

PHP allows FFI on the command line by default. For a web server, PHP-FPM or Apache, the value of `ffi.enable` is `preload` by default, and your code cannot load a library. You have two choices:

- Set `ffi.enable=1` in `php.ini`. Do this only when all PHP code on the server is code that you trust.
- Keep `ffi.enable=preload` and load the library once at server start. Set `opcache.preload` to a PHP file that calls `RiceMath\FluidTwophase\Native::ffi()`. Set `ffi.preload` as the PHP manual says, when you want a fixed library file.

On the command line, you can start a program with `php -d ffi.enable=1 program.php`.

## Example

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\FluidTwophase\FluidTwophase;
use RiceMath\FluidTwophase\FluidTwophaseException;

try {
    $water = FluidTwophase::phasesNew(1000.0, 1.0, 1.0e-3, 1.0e-5);
    $alpha = FluidTwophase::homogeneousVoidFraction(0.5, $water);
    printf("%.6f\n", $alpha);
} catch (FluidTwophaseException $e) {
    echo $e->kind->name, ': ', $e->getMessage(), "\n";
}
```

Output:

```
0.999001
```

The mass fraction of gas is 0.5. Half of the mass is gas, and the gas is 1000 times lighter. So the gas fills 99.9 percent of the pipe.

## How to read an error

A function that cannot give a result throws a `FluidTwophaseException`. Catch it. It has these fields:

- `kind`: an `ErrorKind` value. `InvalidInput` means an input is not valid (not finite, or out of range). `NoValue` means no finite result exists. `NullPointer`, `Panic` and `UnknownError` mean a fault in the call or in the library. `Unavailable` means that a result with a standard deviation has no value. `Library` means that PHP cannot load the C library.
- `inputPosition`: the position of the wrong input, from 0, or -1 when no input is named.
- `field`: the name of the wrong input, for example `mu_gas`.
- `reason`: a short text from the C library.
- `expected`, `found`, `index`, `expectedValue` and `foundValue`: more facts, or `null` when the library gives none.

```php
try {
    FluidTwophase::homogeneousVoidFraction(1.5, $water);
} catch (FluidTwophaseException $e) {
    echo $e->kind->name, ' ', $e->field, "\n";   // InvalidInput x
}
```

## Numbers with a standard deviation

Each function has two more forms for numbers that have a standard deviation (a measure of how much the number can be wrong).

- The form with `Measured` at the end of the name takes `Measured` values (a value and a standard deviation) and a `MeasuredPhases` value for the phases. The inputs are independent. It gives a `MeasuredResult`.
- The form with `Propagate` at the end of the name takes three lists: the values, the standard deviations, and (when the inputs are not independent) a correlation matrix or `null`. Phases go in as four numbers: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`. Set `gradient` to `true` to get the change of the result for each input.

A `MeasuredResult` has `value`, `stdDev`, `note` and `noteText`. Always read the note. When `note` is 0, there is nothing to report. When it is not 0, `noteText` tells you, for example, that an input is near a limit of the formula, and the number `note` tells you which input (kind + 256 * (position + 1)).

```php
$r = FluidTwophase::homogeneousVoidFractionMeasured(
    new Measured(0.5, 0.01),
    new MeasuredPhases(
        new Measured(1000.0, 1.0),
        new Measured(1.0, 0.01),
        new Measured(1.0e-3, 1.0e-5),
        new Measured(1.0e-5, 1.0e-7),
    ),
);
echo $r->value, ' ', $r->stdDev, ' ', $r->note, "\n";
```

## Functions that are not PHP methods

- `error_kind`: the C function turns a status number into a kind number. PHP gives you the kind as `ErrorKind` and never shows a status number.
- `error_kind_name`: use `ErrorKind::name`.
- `note_text` and its alias: the package calls it for you and gives the text in `MeasuredResult::noteText`.
- `version`: use `Native::version()`.

## Functions

The table has one line for each function. The inputs are the inputs of the `double` form, with their units. The forms are the `double` form (the name), the `float` form (the name and `F32`), the measured forms (`Measured`, `MeasuredF32`) and the propagate forms (`Propagate`, `PropagateF32`). An input named `phases` is a `Phases` value (a `MeasuredPhases` value in a measured form). Make a `Phases` value with `phasesNew`.

<!-- functions:begin (made by tools/gen_php.py, do not edit) -->

| Function | Inputs, with units | Result | Forms |
|---|---|---|---|
| `phasesNew` | rho_liquid (in kg/m³); rho_gas (in kg/m³); mu_liquid (in Pa s); mu_gas (in Pa s) | A `Phases` value, no unit | double, float |
| `homogeneousVoidFraction` | x (no unit); phases (a value of the type Phases) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `homogeneousDensity` | x (no unit); phases (a value of the type Phases) | The mixture density, in the density unit of `phases` (for example kg/m³) | double, float, propagate, propagate float, measured, measured float |
| `mcadamsViscosity` | x (no unit); phases (a value of the type Phases) | The mixture viscosity, in the viscosity unit of `phases` (for example Pa s) | double, float, propagate, propagate float, measured, measured float |
| `lockhartMartinelliXtt` | x (no unit); phases (a value of the type Phases) | The Lockhart-Martinelli parameter `Xtt`, no unit | double, float, propagate, propagate float, measured, measured float |
| `slipVoidFraction` | x (no unit); phases (a value of the type Phases); slip (no unit) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `ziviVoidFraction` | x (no unit); phases (a value of the type Phases) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `chisholmVoidFraction` | x (no unit); phases (a value of the type Phases) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `smithVoidFraction` | x (no unit); phases (a value of the type Phases) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `armandVoidFraction` | x (no unit); phases (a value of the type Phases) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `lockhartMartinelliVoidFraction` | x (no unit); phases (a value of the type Phases) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `martinelliParameter` | dp_liquid (in Pa/m); dp_gas (in the same unit) | The Martinelli parameter, no unit | double, float, propagate, propagate float, measured, measured float |
| `chisholmLiquidMultiplier` | martinelli (no unit); c (no unit) | The liquid multiplier, no unit | double, float, propagate, propagate float, measured, measured float |
| `chisholmGasMultiplier` | martinelli (no unit); c (no unit) | The gas multiplier, no unit | double, float, propagate, propagate float, measured, measured float |
| `lockhartMartinelliGradient` | dp_liquid (in Pa/m); dp_gas (in the same unit); c (no unit) | The two-phase friction pressure gradient, in the unit of the inputs | double, float, propagate, propagate float, measured, measured float |
| `equilibriumQuality` | enthalpy (in J/kg); h_liquid (in J/kg); h_gas (in J/kg) | The quality, no unit | double, float, propagate, propagate float, measured, measured float |
| `twoPhaseFroudeNumber` | mass_flux (in kg/(m² s)); density (in kg/m³); diameter (in m); g (in m/s²) | The Froude number, no unit | double, float, propagate, propagate float, measured, measured float |
| `twoPhaseWeberNumber` | mass_flux (in kg/(m² s)); density (in kg/m³); diameter (in m); sigma (in N/m) | The Weber number, no unit | double, float, propagate, propagate float, measured, measured float |
| `frictionGradient` | darcy_f (no unit); mass_flux (in kg/(m² s)); diameter (in m); density (in kg/m³) | The friction pressure gradient, in Pa/m | double, float, propagate, propagate float, measured, measured float |
| `mullerSteinhagenHeckGradient` | x (no unit); dp_liquid_only (in Pa/m); dp_gas_only (in the same unit) | The two-phase friction pressure gradient, in the unit of the inputs | double, float, propagate, propagate float, measured, measured float |
| `superficialGasVelocity` | x (no unit); phases (a value of the type Phases); mass_flux (in kg/(m² s)) | The superficial gas velocity, in m/s | double, float, propagate, propagate float, measured, measured float |
| `superficialLiquidVelocity` | x (no unit); phases (a value of the type Phases); mass_flux (in kg/(m² s)) | The superficial liquid velocity, in m/s | double, float, propagate, propagate float, measured, measured float |
| `slipQuality` | alpha (no unit); phases (a value of the type Phases); slip (no unit) | The quality, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `slipRatio` | x (no unit); alpha (no unit); phases (a value of the type Phases) | The slip ratio, no unit | double, float, propagate, propagate float, measured, measured float |
| `friedelMultiplier` | x (no unit); phases (a value of the type Phases); sigma (in N/m); mass_flux (in kg/(m² s)); diameter (in m); f_liquid_only (no unit); f_gas_only (no unit); g (in m/s²) | The multiplier, no unit | double, float, propagate, propagate float, measured, measured float |
| `voidWeightedDensity` | alpha (no unit); phases (a value of the type Phases) | The density, in the density unit of `phases` | double, float, propagate, propagate float, measured, measured float |
| `momentumDensity` | x (no unit); alpha (no unit); phases (a value of the type Phases) | The density, in the density unit of `phases` | double, float, propagate, propagate float, measured, measured float |
| `hydrostaticGradient` | alpha (no unit); phases (a value of the type Phases); g (in m/s²); sin_angle (no unit) | The pressure gradient, in Pa/m | double, float, propagate, propagate float, measured, measured float |
| `gasVelocity` | x (no unit); alpha (no unit); phases (a value of the type Phases); mass_flux (in kg/(m² s)) | The gas speed, in m/s | double, float, propagate, propagate float, measured, measured float |
| `liquidVelocity` | x (no unit); alpha (no unit); phases (a value of the type Phases); mass_flux (in kg/(m² s)) | The liquid speed, in m/s | double, float, propagate, propagate float, measured, measured float |
| `driftFluxVoidFraction` | x (no unit); phases (a value of the type Phases); mass_flux (in kg/(m² s)); c0 (a value of the type Phases); drift_velocity (in m/s) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `rouhaniAxelssonVoidFraction` | x (no unit); phases (a value of the type Phases); sigma (in N/m); mass_flux (in kg/(m² s)); g (in m/s²) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `chisholmBCoefficient` | gamma (no unit); mass_flux (in kg/(m² s)) | The coefficient B, no unit | double, float, propagate, propagate float, measured, measured float |
| `chisholmBMultiplier` | x (no unit); dp_liquid_only (in Pa/m); dp_gas_only (in the same unit); mass_flux (in kg/(m² s)) | The multiplier, no unit | double, float, propagate, propagate float, measured, measured float |
| `chisholmBGradient` | x (no unit); dp_liquid_only (in Pa/m); dp_gas_only (in the same unit); mass_flux (in kg/(m² s)) | The two-phase friction pressure gradient, in the unit of the inputs | double, float, propagate, propagate float, measured, measured float |
| `driftFluxQuality` | alpha (no unit); phases (a value of the type Phases); mass_flux (in kg/(m² s)); c0 (no unit); drift_velocity (in m/s) | The quality, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `totalSuperficialVelocity` | x (no unit); phases (a value of the type Phases); mass_flux (in kg/(m² s)) | The total superficial velocity, in m/s | double, float, propagate, propagate float, measured, measured float |
| `thomVoidFraction` | none | Gas area share, no unit, from 0 to 1 for ordinary finite arithmetic | double, float, propagate, propagate float, measured, measured float |
| `thomBoilingSuperheat` | none | Wall superheat in K | double, float, propagate, propagate float, measured, measured float |
| `cooperPoolBoilingHtc` | none | Heat transfer coefficient in W/(m² K) | double, float, propagate, propagate float, measured, measured float |
| `chenEnhancementFactor` | none | Enhancement factor, no unit, at least 1 for ordinary finite arithmetic | double, float, propagate, propagate float, measured, measured float |
| `chenSuppressionFactor` | none | Suppression factor, no unit; zero input gives 1, and increasing input reduces the result toward zero | double, float, propagate, propagate float, measured, measured float |
| `nusseltVerticalCondensationHtc` | none | Mean heat transfer coefficient in W/(m² K) | double, float, propagate, propagate float, measured, measured float |
| `shahCondensationHtc` | none | Heat transfer coefficient in W/(m² K) | double, float, propagate, propagate float, measured, measured float |
| `criticalPressureRatioLeung` | none | Critical pressure ratio, no unit, intended between 0 and 1 | double, float, propagate, propagate float, measured, measured float |
| `criticalMassFluxLeung` | none | Critical mass flux in kg/(m² s) | double, float, propagate, propagate float, measured, measured float |
| `criticalSlipRatioFauske` | none | Slip ratio, no unit, at least 1 for finite arithmetic | double, float, propagate, propagate float, measured, measured float |
| `criticalSlipRatioMoody` | none | Slip ratio, no unit, at least 1 for finite arithmetic | double, float, propagate, propagate float, measured, measured float |
| `fittingMultiplierHomogeneous` | none | Fitting-loss multiplier, no unit | double, float, propagate, propagate float, measured, measured float |
| `fittingMultiplierChisholm` | none | Fitting-loss multiplier, no unit | double, float, propagate, propagate float, measured, measured float |
| `gronnerudMultiplier` | x (no unit); phases (a value of the type Phases); mass_flux (in kg/(m² s)); diameter (in m); g (in m/s²) | The multiplier, no unit | double, float, propagate, propagate float, measured, measured float |
| `gronnerudGradient` | x (no unit); phases (a value of the type Phases); dp_liquid_only (in Pa/m); mass_flux (in kg/(m² s)); diameter (in m); g (in m/s²) | The two-phase friction pressure gradient, in the unit of `dp_liquid_only` | double, float, propagate, propagate float, measured, measured float |
| `accelerationPressureChange` | mass_flux (in kg/(m² s)); x_in (no unit); alpha_in (no unit); phases_in (a value of the type Phases); x_out (no unit); alpha_out (no unit); phases_out (a value of the type Phases) | The pressure change, in Pa | double, float, propagate, propagate float, measured, measured float |
| `homogeneousAccelerationPressureChange` | mass_flux (in kg/(m² s)); x_in (no unit); phases_in (a value of the type Phases); x_out (no unit); phases_out (a value of the type Phases) | The pressure change, in Pa | double, float, propagate, propagate float, measured, measured float |
| `gregoryScottVoidFraction` | x (no unit); phases (a value of the type Phases) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `nicklinWilkesDavidsonVoidFraction` | x (no unit); phases (a value of the type Phases); mass_flux (in kg/(m² s)); diameter (in m); g (in m/s²) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `dixVoidFraction` | x (no unit); phases (a value of the type Phases); sigma (in N/m); mass_flux (in kg/(m² s)); g (in m/s²) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `rouhaniAxelsson2VoidFraction` | x (no unit); phases (a value of the type Phases); sigma (in N/m); mass_flux (in kg/(m² s)); diameter (in m); g (in m/s²) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `fauskeVoidFraction` | x (no unit); phases (a value of the type Phases) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `huqLothVoidFraction` | x (no unit); phases (a value of the type Phases) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |
| `baroczyVoidFraction` | x (no unit); phases (a value of the type Phases) | The void fraction, no unit, from 0 to 1 | double, float, propagate, propagate float, measured, measured float |

### phasesNew

**In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions.

**PHP:** `FluidTwophase::phasesNew(float $rhoLiquid, float $rhoGas, float $muLiquid, float $muGas): Phases`

### homogeneousVoidFraction

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::homogeneousVoidFraction(float $x, Phases $phases): float`

### homogeneousDensity

**In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture density, in the density unit of `phases` (for example kg/m³).

**PHP:** `FluidTwophase::homogeneousDensity(float $x, Phases $phases): float`

### mcadamsViscosity

**In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).

**PHP:** `FluidTwophase::mcadamsViscosity(float $x, Phases $phases): float`

### lockhartMartinelliXtt

**In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

**Inputs:**
- `x`: the quality, no unit. More than 0 and not more than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The Lockhart-Martinelli parameter `Xtt`, no unit.

**PHP:** `FluidTwophase::lockhartMartinelliXtt(float $x, Phases $phases): float`

### slipVoidFraction

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::slipVoidFraction(float $x, Phases $phases, float $slip): float`

### ziviVoidFraction

**In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::ziviVoidFraction(float $x, Phases $phases): float`

### chisholmVoidFraction

**In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::chisholmVoidFraction(float $x, Phases $phases): float`

### smithVoidFraction

**In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::smithVoidFraction(float $x, Phases $phases): float`

### armandVoidFraction

**In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::armandVoidFraction(float $x, Phases $phases): float`

### lockhartMartinelliVoidFraction

**In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::lockhartMartinelliVoidFraction(float $x, Phases $phases): float`

### martinelliParameter

**In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. More than 0.

**Result:** The Martinelli parameter, no unit.

**PHP:** `FluidTwophase::martinelliParameter(float $dpLiquid, float $dpGas): float`

### chisholmLiquidMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. More than 0.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5).

**Result:** The liquid multiplier, no unit.

**PHP:** `FluidTwophase::chisholmLiquidMultiplier(float $martinelli, float $c): float`

### chisholmGasMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`.

**Result:** The gas multiplier, no unit.

**PHP:** `FluidTwophase::chisholmGasMultiplier(float $martinelli, float $c): float`

### lockhartMartinelliGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**PHP:** `FluidTwophase::lockhartMartinelliGradient(float $dpLiquid, float $dpGas, float $c): float`

### equilibriumQuality

**In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

**Inputs:**
- `enthalpy`: the enthalpy of the mixture, in J/kg. Any finite number.
- `h_liquid`: the enthalpy of the liquid, in J/kg. Any finite number.
- `h_gas`: the enthalpy of the gas, in J/kg. It must be more than `h_liquid`.

**Result:** The quality, no unit. It is not limited to the range 0 to 1.

**PHP:** `FluidTwophase::equilibriumQuality(float $enthalpy, float $hLiquid, float $hGas): float`

### twoPhaseFroudeNumber

**In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The Froude number, no unit.

**PHP:** `FluidTwophase::twoPhaseFroudeNumber(float $massFlux, float $density, float $diameter, float $g): float`

### twoPhaseWeberNumber

**In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.

**Result:** The Weber number, no unit.

**PHP:** `FluidTwophase::twoPhaseWeberNumber(float $massFlux, float $density, float $diameter, float $sigma): float`

### frictionGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

**Inputs:**
- `darcy_f`: the Darcy friction factor, no unit. More than 0.
- `mass_flux`: the mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `density`: the density of the fluid, in kg/m³. More than 0.

**Result:** The friction pressure gradient, in Pa/m.

**PHP:** `FluidTwophase::frictionGradient(float $darcyF, float $massFlux, float $diameter, float $density): float`

### mullerSteinhagenHeckGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**PHP:** `FluidTwophase::mullerSteinhagenHeckGradient(float $x, float $dpLiquidOnly, float $dpGasOnly): float`

### superficialGasVelocity

**In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial gas velocity, in m/s.

**PHP:** `FluidTwophase::superficialGasVelocity(float $x, Phases $phases, float $massFlux): float`

### superficialLiquidVelocity

**In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial liquid velocity, in m/s.

**PHP:** `FluidTwophase::superficialLiquidVelocity(float $x, Phases $phases, float $massFlux): float`

### slipQuality

**In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The quality, no unit, from 0 to 1.

**PHP:** `FluidTwophase::slipQuality(float $alpha, Phases $phases, float $slip): float`

### slipRatio

**In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

**Inputs:**
- `x`: the quality, no unit. More than 0 and less than 1.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The slip ratio, no unit.

**PHP:** `FluidTwophase::slipRatio(float $x, float $alpha, Phases $phases): float`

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

**PHP:** `FluidTwophase::friedelMultiplier(float $x, Phases $phases, float $sigma, float $massFlux, float $diameter, float $fLiquidOnly, float $fGasOnly, float $g): float`

### voidWeightedDensity

**In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**PHP:** `FluidTwophase::voidWeightedDensity(float $alpha, Phases $phases): float`

### momentumDensity

**In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**PHP:** `FluidTwophase::momentumDensity(float $x, float $alpha, Phases $phases): float`

### hydrostaticGradient

**In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `g`: the acceleration of gravity, in m/s². More than 0.
- `sin_angle`: the sine of the angle of the pipe above horizontal, no unit. From -1 (straight down) to 1 (straight up).

**Result:** The pressure gradient, in Pa/m.

**PHP:** `FluidTwophase::hydrostaticGradient(float $alpha, Phases $phases, float $g, float $sinAngle): float`

### gasVelocity

**In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The gas speed, in m/s.

**PHP:** `FluidTwophase::gasVelocity(float $x, float $alpha, Phases $phases, float $massFlux): float`

### liquidVelocity

**In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The liquid speed, in m/s.

**PHP:** `FluidTwophase::liquidVelocity(float $x, float $alpha, Phases $phases, float $massFlux): float`

### driftFluxVoidFraction

**In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::driftFluxVoidFraction(float $x, Phases $phases, float $massFlux, float $c0, float $driftVelocity): float`

### rouhaniAxelssonVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0 (9.81 on Earth).

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::rouhaniAxelssonVoidFraction(float $x, Phases $phases, float $sigma, float $massFlux, float $g): float`

### chisholmBCoefficient

**In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

**Inputs:**
- `gamma`: the square root of the gas-only gradient divided by the square root of the liquid-only gradient, no unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The coefficient B, no unit.

**PHP:** `FluidTwophase::chisholmBCoefficient(float $gamma, float $massFlux): float`

### chisholmBMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The multiplier, no unit.

**PHP:** `FluidTwophase::chisholmBMultiplier(float $x, float $dpLiquidOnly, float $dpGasOnly, float $massFlux): float`

### chisholmBGradient

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**PHP:** `FluidTwophase::chisholmBGradient(float $x, float $dpLiquidOnly, float $dpGasOnly, float $massFlux): float`

### driftFluxQuality

**In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter, no unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The quality, no unit, from 0 to 1.

**PHP:** `FluidTwophase::driftFluxQuality(float $alpha, Phases $phases, float $massFlux, float $c0, float $driftVelocity): float`

### totalSuperficialVelocity

**In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The total superficial velocity, in m/s.

**PHP:** `FluidTwophase::totalSuperficialVelocity(float $x, Phases $phases, float $massFlux): float`

### thomVoidFraction

**In plain words:** Estimates the gas area share from the gas mass share and a supplied coefficient.

**Inputs:** `x`: quality from 0 to 1; `gamma`: a positive coefficient; both finite and without units.

**Result:** Gas area share, no unit, from 0 to 1 for ordinary finite arithmetic.

**PHP:** `FluidTwophase::thomVoidFraction(float $x, float $gamma): float`

### thomBoilingSuperheat

**In plain words:** Estimates how much hotter a water-boiling wall is than the boiling temperature.

**Inputs:** Finite `heat_flux >= 0` in W/m² and `pressure >= 0` in Pa.

**Result:** Wall superheat in K.

**PHP:** `FluidTwophase::thomBoilingSuperheat(float $heatFlux, float $pressure): float`

### cooperPoolBoilingHtc

**In plain words:** Estimates how readily a boiling pool transfers heat from a heated surface.

**Inputs:** Finite `p_r` strictly between 0 and 1; positive `roughness_um` in micrometres, `molar_mass` in g/mol and `heat_flux` in W/m².

**Result:** Heat transfer coefficient in W/(m² K).

**PHP:** `FluidTwophase::cooperPoolBoilingHtc(float $pR, float $roughnessUm, float $molarMass, float $heatFlux): float`

### chenEnhancementFactor

**In plain words:** Estimates the factor used to increase the moving-liquid part of a boiling heat transfer estimate.

**Inputs:** Finite positive `x_tt`, the Martinelli parameter, no unit.

**Result:** Enhancement factor, no unit, at least 1 for ordinary finite arithmetic.

**PHP:** `FluidTwophase::chenEnhancementFactor(float $xTt): float`

### chenSuppressionFactor

**In plain words:** Estimates how much moving flow reduces the bubble-forming part of a boiling heat transfer estimate.

**Inputs:** Finite `re_tp >= 0`, no unit, already scaled by the enhancement factor raised to 1.25.

**Result:** Suppression factor, no unit; zero input gives 1, and increasing input reduces the result toward zero.

**PHP:** `FluidTwophase::chenSuppressionFactor(float $reTp): float`

### nusseltVerticalCondensationHtc

**In plain words:** Estimates heat transfer through a liquid film formed when vapour condenses on a vertical plate.

**Inputs:** All finite and positive: `rho_liquid` and `rho_gas` in kg/m³, with `rho_gas < rho_liquid`; `mu_liquid` in Pa s; liquid thermal conductivity `k_liquid` in W/(m K); latent heat `h_fg` in J/kg; `g` in m/s²; plate height `length` in m; wall subcooling `delta_t` in K. Thermal conductivity measures heat flow through a temperature gradient; latent heat is energy per mass released by condensation; subcooling is how far the wall is below the condensation temperature.

**Result:** Mean heat transfer coefficient in W/(m² K).

**PHP:** `FluidTwophase::nusseltVerticalCondensationHtc(float $rhoLiquid, float $rhoGas, float $muLiquid, float $kLiquid, float $hFg, float $g, float $length, float $deltaT): float`

### shahCondensationHtc

**In plain words:** Estimates heat transfer during condensation inside a tube from a liquid-only reference coefficient.

**Inputs:** Finite `h_liquid >= 0` in W/(m² K), for the whole flow as liquid; `x` from 0 to 1; `p_r` strictly between 0 and 1; the last two have no unit.

**Result:** Heat transfer coefficient in W/(m² K).

**PHP:** `FluidTwophase::shahCondensationHtc(float $hLiquid, float $x, float $pR): float`

### criticalPressureRatioLeung

**In plain words:** Estimates critical pressure divided by upstream reference pressure from a supplied flow parameter.

**Inputs:** Finite positive omega parameter `w`, no unit.

**Result:** Critical pressure ratio, no unit, intended between 0 and 1.

**PHP:** `FluidTwophase::criticalPressureRatioLeung(float $w): float`

### criticalMassFluxLeung

**In plain words:** Estimates the limiting mass flow per pipe area from upstream properties and the supplied omega parameter.

**Inputs:** Finite positive `w` without units, stagnation pressure `p0` in Pa and stagnation density `rho0` in kg/m³.

**Result:** Critical mass flux in kg/(m² s).

**PHP:** `FluidTwophase::criticalMassFluxLeung(float $w, float $p0, float $rho0): float`

### criticalSlipRatioFauske

**In plain words:** Estimates gas speed divided by liquid speed for the Fauske critical-flow model.

**Inputs:** Finite positive `rho_liquid` and `rho_gas` in one density unit (kg/m³ with SI inputs), with `rho_liquid >= rho_gas`.

**Result:** Slip ratio, no unit, at least 1 for finite arithmetic.

**PHP:** `FluidTwophase::criticalSlipRatioFauske(float $rhoLiquid, float $rhoGas): float`

### criticalSlipRatioMoody

**In plain words:** Estimates gas speed divided by liquid speed for the Moody critical-flow model.

**Inputs:** Finite positive `rho_liquid` and `rho_gas` in one density unit (kg/m³ with SI inputs), with `rho_liquid >= rho_gas`.

**Result:** Slip ratio, no unit, at least 1 for finite arithmetic.

**PHP:** `FluidTwophase::criticalSlipRatioMoody(float $rhoLiquid, float $rhoGas): float`

### fittingMultiplierHomogeneous

**In plain words:** Estimates a local fitting-loss multiplier when both phases move at one speed.

**Inputs:** Finite `x` from 0 to 1; finite positive `rho_liquid` and `rho_gas` in one density unit (kg/m³ with SI inputs), with `rho_liquid >= rho_gas`.

**Result:** Fitting-loss multiplier, no unit.

**PHP:** `FluidTwophase::fittingMultiplierHomogeneous(float $x, float $rhoLiquid, float $rhoGas): float`

### fittingMultiplierChisholm

**In plain words:** Estimates a local fitting-loss multiplier from quality, densities and a coefficient you supply.

**Inputs:** Finite `x` from 0 to 1; finite positive `rho_liquid` and `rho_gas` in one density unit (kg/m³ with SI inputs), with `rho_liquid >= rho_gas`; finite `b >= 0`, no unit.

**Result:** Fitting-loss multiplier, no unit.

**PHP:** `FluidTwophase::fittingMultiplierChisholm(float $x, float $rhoLiquid, float $rhoGas, float $b): float`

### gronnerudMultiplier

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The multiplier, no unit.

**PHP:** `FluidTwophase::gronnerudMultiplier(float $x, Phases $phases, float $massFlux, float $diameter, float $g): float`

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

**PHP:** `FluidTwophase::gronnerudGradient(float $x, Phases $phases, float $dpLiquidOnly, float $massFlux, float $diameter, float $g): float`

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

**PHP:** `FluidTwophase::accelerationPressureChange(float $massFlux, float $xIn, float $alphaIn, Phases $phasesIn, float $xOut, float $alphaOut, Phases $phasesOut): float`

### homogeneousAccelerationPressureChange

**In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `x_in`: the quality at the inlet, no unit. From 0 to 1, both included.
- `phases_in`: the phase properties at the inlet.
- `x_out`: the quality at the outlet, no unit. From 0 to 1, both included.
- `phases_out`: the phase properties at the outlet.

**Result:** The pressure change, in Pa.

**PHP:** `FluidTwophase::homogeneousAccelerationPressureChange(float $massFlux, float $xIn, Phases $phasesIn, float $xOut, Phases $phasesOut): float`

### gregoryScottVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::gregoryScottVoidFraction(float $x, Phases $phases): float`

### nicklinWilkesDavidsonVoidFraction

**In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::nicklinWilkesDavidsonVoidFraction(float $x, Phases $phases, float $massFlux, float $diameter, float $g): float`

### dixVoidFraction

**In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::dixVoidFraction(float $x, Phases $phases, float $sigma, float $massFlux, float $g): float`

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

**PHP:** `FluidTwophase::rouhaniAxelsson2VoidFraction(float $x, Phases $phases, float $sigma, float $massFlux, float $diameter, float $g): float`

### fauskeVoidFraction

**In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::fauskeVoidFraction(float $x, Phases $phases): float`

### huqLothVoidFraction

**In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::huqLothVoidFraction(float $x, Phases $phases): float`

### baroczyVoidFraction

**In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**PHP:** `FluidTwophase::baroczyVoidFraction(float $x, Phases $phases): float`

<!-- functions:end -->

Not in this language: batch_kernel, homogeneous_density_batch, homogeneous_void_fraction_batch, mcadams_viscosity_batch, slip_void_fraction_batch (these functions are in the Rust library only).

## Release notes

- 0.1: the first PHP release. All functions of the C library as static methods, with `double`, `float` and standard deviation forms.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
