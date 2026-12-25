# fluidtwophase, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-twophase.svg)](https://pkg.go.dev/ricemath.com/fluid-twophase)

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#vb)

This library does calculations for a gas and a liquid that flow together in a pipe. Steam and water in a boiler tube are one example. Air and water in a pipe are another. Engineers must know how much of the pipe the gas fills, how fast each part moves, and how much pressure the flow loses. These numbers decide the size of pumps and pipes. You give the library the density and viscosity of each part and a few facts about the flow. It gives you a number, or an error that names the input that is wrong. For example: 1 percent of the mass of a flow of water and air is air. You ask how much of the pipe cross-section the air fills. The library answers 0.91. So the air fills 91 percent of the pipe, although it is only 1 percent of the mass.

This page is for the Go package `fluidtwophase`. It has 60 flow functions and the constructor `NewPhases`. It uses only the Go standard library.

## Install

Run this command in your module:

```sh
go get ricemath.com/fluid-twophase@latest
```

To use one fixed version, write `@v0.1.1`. The tag of each release is `go/v` and the version, for example `go/v0.1.1`. The file [INSTALL.md](INSTALL.md) has more.

Then write the import line:

```go
import fluidtwophase "ricemath.com/fluid-twophase"
```

- **Go version:** 1.24 or newer.
- **Platforms:** any platform that Go supports. The checks build the package for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x (big-endian).
- **Dependencies:** none. The package uses only the standard library. It needs no cgo and no other module.

## Quick start

A program that gets a result:

```go
package main

import (
	"fmt"

	fluidtwophase "ricemath.com/fluid-twophase"
)

func main() {
	phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
	if err != nil {
		panic(err)
	}
	alpha, err := fluidtwophase.HomogeneousVoidFraction(0.01, phases)
	if err != nil {
		panic(err)
	}
	fmt.Printf("void fraction: %.4f\n", alpha)
}
```

```text
void fraction: 0.9419
```

A program that shows an error. The input quality `-0.1` is outside 0 to 1:

```go
package main

import (
	"errors"
	"fmt"

	fluidtwophase "ricemath.com/fluid-twophase"
)

func main() {
	phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
	if err != nil {
		panic(err)
	}
	_, err = fluidtwophase.HomogeneousVoidFraction(-0.1, phases)
	fmt.Printf("invalid input: %t\n", errors.Is(err, fluidtwophase.ErrInvalidInput))
	var detail *fluidtwophase.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("field: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
```

```text
invalid input: true
field: x; reason: outside its interval
error: invalid input x: outside its interval
```

## Functions

Words that the sections use:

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
- **Error:** every function gives a result and an `error`. `*InvalidInputError` names an input that is wrong. `*NoValueError` means that the inputs are good, but the result has no finite value.

Use consistent units in each call. All units are SI: density in kg/m³, viscosity in Pa s, mass flux in kg/(m² s), diameter in m, surface tension in N/m, gravity in m/s², drift velocity in m/s, pressure gradient in Pa/m and enthalpy in J/kg. Quality, void fraction, slip ratio, friction factors, multipliers and the constants `c` and `c0` have no unit. The functions do not check that an input is inside the range of a correlation. They check only the limits in each table.

| Function | Result unit |
|---|---|
| [`NewPhases`](#newphases) | a `Phases[T]` value |
| [`SlipVoidFraction`](#slipvoidfraction) | 1 |
| [`HomogeneousVoidFraction`](#homogeneousvoidfraction) | 1 |
| [`HomogeneousDensity`](#homogeneousdensity) | kg/m³ |
| [`McadamsViscosity`](#mcadamsviscosity) | Pa s |
| [`LockhartMartinelliXtt`](#lockhartmartinellixtt) | 1 |
| [`ZiviVoidFraction`](#zivivoidfraction) | 1 |
| [`ChisholmVoidFraction`](#chisholmvoidfraction) | 1 |
| [`SmithVoidFraction`](#smithvoidfraction) | 1 |
| [`ArmandVoidFraction`](#armandvoidfraction) | 1 |
| [`LockhartMartinelliVoidFraction`](#lockhartmartinellivoidfraction) | 1 |
| [`FauskeVoidFraction`](#fauskevoidfraction) | 1 |
| [`HuqLothVoidFraction`](#huqlothvoidfraction) | 1 |
| [`BaroczyVoidFraction`](#baroczyvoidfraction) | 1 |
| [`DriftFluxVoidFraction`](#driftfluxvoidfraction) | 1 |
| [`RouhaniAxelssonVoidFraction`](#rouhaniaxelssonvoidfraction) | 1 |
| [`GregoryScottVoidFraction`](#gregoryscottvoidfraction) | 1 |
| [`NicklinWilkesDavidsonVoidFraction`](#nicklinwilkesdavidsonvoidfraction) | 1 |
| [`DixVoidFraction`](#dixvoidfraction) | 1 |
| [`RouhaniAxelsson2VoidFraction`](#rouhaniaxelsson2voidfraction) | 1 |
| [`DriftFluxQuality`](#driftfluxquality) | 1 |
| [`TotalSuperficialVelocity`](#totalsuperficialvelocity) | m/s |
| [`SuperficialGasVelocity`](#superficialgasvelocity) | m/s |
| [`SuperficialLiquidVelocity`](#superficialliquidvelocity) | m/s |
| [`EquilibriumQuality`](#equilibriumquality) | 1 |
| [`SlipQuality`](#slipquality) | 1 |
| [`SlipRatio`](#slipratio) | 1 |
| [`FrictionGradient`](#frictiongradient) | Pa/m |
| [`MartinelliParameter`](#martinelliparameter) | 1 |
| [`ChisholmLiquidMultiplier`](#chisholmliquidmultiplier) | 1 |
| [`ChisholmGasMultiplier`](#chisholmgasmultiplier) | 1 |
| [`LockhartMartinelliGradient`](#lockhartmartinelligradient) | Pa/m |
| [`ChisholmBCoefficient`](#chisholmbcoefficient) | 1 |
| [`ChisholmBMultiplier`](#chisholmbmultiplier) | 1 |
| [`ChisholmBGradient`](#chisholmbgradient) | Pa/m |
| [`FriedelMultiplier`](#friedelmultiplier) | 1 |
| [`TwoPhaseFroudeNumber`](#twophasefroudenumber) | 1 |
| [`TwoPhaseWeberNumber`](#twophasewebernumber) | 1 |
| [`MullerSteinhagenHeckGradient`](#mullersteinhagenheckgradient) | Pa/m |
| [`GronnerudMultiplier`](#gronnerudmultiplier) | 1 |
| [`GronnerudGradient`](#gronnerudgradient) | Pa/m |
| [`VoidWeightedDensity`](#voidweighteddensity) | kg/m³ |
| [`MomentumDensity`](#momentumdensity) | kg/m³ |
| [`AccelerationPressureChange`](#accelerationpressurechange) | Pa |
| [`HomogeneousAccelerationPressureChange`](#homogeneousaccelerationpressurechange) | Pa |
| [`HydrostaticGradient`](#hydrostaticgradient) | Pa/m |
| [`GasVelocity`](#gasvelocity) | m/s |
| [`LiquidVelocity`](#liquidvelocity) | m/s |

### `NewPhases`

- **In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.

- **Call:** `func NewPhases[T Float](rhoLiquid, rhoGas, muLiquid, muGas T) (Phases[T], error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rhoLiquid` | `T` | kg/m³ | the density of the liquid | More than 0 |
  | `rhoGas` | `T` | kg/m³ | the density of the gas | More than 0 and less than `rhoLiquid` |
  | `muLiquid` | `T` | Pa s | the dynamic viscosity of the liquid | More than 0 |
  | `muGas` | `T` | Pa s | the dynamic viscosity of the gas | More than 0 and not more than `muLiquid` |

- **Result:** A `Phases[T]` value. The methods `RhoLiquid()`, `RhoGas()`, `MuLiquid()` and `MuGas()` give the four numbers back.

- **Errors:** A number is not finite or is 0 or less (`*InvalidInputError`). The gas density is not less than the liquid density. The gas viscosity is more than the liquid viscosity. Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("liquid density: %.10g\n", phases.RhoLiquid())
  fmt.Printf("gas density: %.10g\n", phases.RhoGas())
  fmt.Printf("liquid viscosity: %.10g\n", phases.MuLiquid())
  fmt.Printf("gas viscosity: %.10g\n", phases.MuGas())
  ```

  ```text
  liquid density: 958.35
  gas density: 0.5975
  liquid viscosity: 0.000282
  gas viscosity: 1.227e-05
  ```

- **Method:** It checks each number and stores it without change.

### `SlipVoidFraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

- **Call:** `func SlipVoidFraction[T Float](x T, phases Phases[T], slip T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `slip` | `T` | none | the slip ratio | More than 0 |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, with the name of the first bad input). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.SlipVoidFraction(0.2, phases, 2.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("SlipVoidFraction: %.10g\n", result)
  ```

  ```text
  SlipVoidFraction: 0.9950370147
  ```

- **Method:** It balances the mass flow of each phase with the area that each phase fills.

### `HomogeneousVoidFraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

- **Call:** `func HomogeneousVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.HomogeneousVoidFraction(0.2, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("HomogeneousVoidFraction: %.10g\n", result)
  ```

  ```text
  HomogeneousVoidFraction: 0.9975123342
  ```

- **Method:** It is the slip formula with a slip ratio of 1.

### `HomogeneousDensity`

- **In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

- **Call:** `func HomogeneousDensity[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: kg/m³. The mixture density, in the density unit of `phases` (for example kg/m³).

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.HomogeneousDensity(0.2, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("HomogeneousDensity: %.10g\n", result)
  ```

  ```text
  HomogeneousDensity: 2.980068099
  ```

- **Method:** It adds the volume of the gas and the volume of the liquid for one kilogram of mixture.

### `McadamsViscosity`

- **In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

- **Call:** `func McadamsViscosity[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: Pa s. The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.McadamsViscosity(0.2, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("McadamsViscosity: %.10g\n", result)
  ```

  ```text
  McadamsViscosity: 5.225534614e-05
  ```

- **Method:** It uses the average of McAdams, which weights the viscosities by the mass shares.

### `LockhartMartinelliXtt`

- **In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

- **Call:** `func LockhartMartinelliXtt[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | More than 0 and not more than 1 |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: 1. The Lockhart-Martinelli parameter `Xtt`, no unit.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The quality is 0, or the result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.LockhartMartinelliXtt(0.2, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("LockhartMartinelliXtt: %.10g\n", result)
  ```

  ```text
  LockhartMartinelliXtt: 0.118960102
  ```

- **Method:** It uses the power-law form of Lockhart and Martinelli for turbulent liquid and turbulent gas.

### `ZiviVoidFraction`

- **In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

- **Call:** `func ZiviVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.ZiviVoidFraction(0.2, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("ZiviVoidFraction: %.10g\n", result)
  ```

  ```text
  ZiviVoidFraction: 0.9716356645
  ```

- **Method:** It uses the slip ratio of Zivi, the cube root of the density ratio.

### `ChisholmVoidFraction`

- **In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

- **Call:** `func ChisholmVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.ChisholmVoidFraction(0.2, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("ChisholmVoidFraction: %.10g\n", result)
  ```

  ```text
  ChisholmVoidFraction: 0.9571922967
  ```

- **Method:** It uses the slip ratio of Chisholm, which depends on the quality and the density ratio.

### `SmithVoidFraction`

- **In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

- **Call:** `func SmithVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.SmithVoidFraction(0.2, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("SmithVoidFraction: %.10g\n", result)
  ```

  ```text
  SmithVoidFraction: 0.9632233151
  ```

- **Method:** It uses the slip ratio of Smith, with the constant `SMITH_K` (0.4).

### `ArmandVoidFraction`

- **In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

- **Call:** `func ArmandVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.ArmandVoidFraction(0.2, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("ArmandVoidFraction: %.10g\n", result)
  ```

  ```text
  ArmandVoidFraction: 0.8309277744
  ```

- **Method:** It multiplies the homogeneous void fraction by 0.833.

### `LockhartMartinelliVoidFraction`

- **In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

- **Call:** `func LockhartMartinelliVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type, for example at quality 0 (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.LockhartMartinelliVoidFraction(0.2, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("LockhartMartinelliVoidFraction: %.10g\n", result)
  ```

  ```text
  LockhartMartinelliVoidFraction: 0.9418342347
  ```

- **Method:** It uses a power-law fit of the Lockhart-Martinelli parameter.

### `FauskeVoidFraction`

- **In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

- **Call:** `func FauskeVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.FauskeVoidFraction(0.2, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("FauskeVoidFraction: %.10g\n", result)
  ```

  ```text
  FauskeVoidFraction: 0.9091923103
  ```

- **Method:** It uses the slip ratio of Fauske, the square root of the density ratio.

### `HuqLothVoidFraction`

- **In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

- **Call:** `func HuqLothVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.HuqLothVoidFraction(0.2, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("HuqLothVoidFraction: %.10g\n", result)
  ```

  ```text
  HuqLothVoidFraction: 0.9607902288
  ```

- **Method:** It uses the formula of Huq and Loth.

### `BaroczyVoidFraction`

- **In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

- **Call:** `func BaroczyVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type, for example at quality 0 (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.BaroczyVoidFraction(0.2, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("BaroczyVoidFraction: %.10g\n", result)
  ```

  ```text
  BaroczyVoidFraction: 0.96655267
  ```

- **Method:** It uses the power-law formula of Baroczy.

### `DriftFluxVoidFraction`

- **In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

- **Call:** `func DriftFluxVoidFraction[T Float](x T, phases Phases[T], massFlux, c0, driftVelocity T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
  | `c0` | `T` | none | the distribution parameter. It tells how the gas spreads over the cross-section | 1 or more |
  | `driftVelocity` | `T` | m/s | the speed at which the gas rises through the liquid | 0 or more |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.DriftFluxVoidFraction(0.2, phases, 300.0, 1.2, 0.2)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("DriftFluxVoidFraction: %.10g\n", result)
  ```

  ```text
  DriftFluxVoidFraction: 0.8298863242
  ```

- **Method:** It uses the drift-flux relation of Zuber and Findlay.

### `RouhaniAxelssonVoidFraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

- **Call:** `func RouhaniAxelssonVoidFraction[T Float](x T, phases Phases[T], sigma, massFlux, g T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `sigma` | `T` | N/m | the surface tension of the liquid | More than 0 |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
  | `g` | `T` | m/s² | the acceleration of gravity | More than 0 (9.81 on Earth) |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.RouhaniAxelssonVoidFraction(0.2, phases, 0.0589, 300.0, 9.81)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("RouhaniAxelssonVoidFraction: %.10g\n", result)
  ```

  ```text
  RouhaniAxelssonVoidFraction: 0.9089205918
  ```

- **Method:** It uses the drift-flux relation with the spread and the drift speed of Rouhani and Axelsson, in the form of Steiner.

### `GregoryScottVoidFraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

- **Call:** `func GregoryScottVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.GregoryScottVoidFraction(0.2, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("GregoryScottVoidFraction: %.10g\n", result)
  ```

  ```text
  GregoryScottVoidFraction: 0.838245659
  ```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.19 and no drift.

### `NicklinWilkesDavidsonVoidFraction`

- **In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

- **Call:** `func NicklinWilkesDavidsonVoidFraction[T Float](x T, phases Phases[T], massFlux, diameter, g T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
  | `diameter` | `T` | m | the inside diameter of the pipe | More than 0 |
  | `g` | `T` | m/s² | the acceleration of gravity | More than 0 |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.NicklinWilkesDavidsonVoidFraction(0.2, phases, 300.0, 0.05, 9.81)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("NicklinWilkesDavidsonVoidFraction: %.10g\n", result)
  ```

  ```text
  NicklinWilkesDavidsonVoidFraction: 0.8295769538
  ```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.2 and a drift speed that comes from the pipe diameter.

### `DixVoidFraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

- **Call:** `func DixVoidFraction[T Float](x T, phases Phases[T], sigma, massFlux, g T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `sigma` | `T` | N/m | the surface tension of the liquid | More than 0 |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
  | `g` | `T` | m/s² | the acceleration of gravity | More than 0 |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.DixVoidFraction(0.2, phases, 0.0589, 300.0, 9.81)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("DixVoidFraction: %.10g\n", result)
  ```

  ```text
  DixVoidFraction: 0.9420788131
  ```

- **Method:** It uses the drift-flux relation of Dix.

### `RouhaniAxelsson2VoidFraction`

- **In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

- **Call:** `func RouhaniAxelsson2VoidFraction[T Float](x T, phases Phases[T], sigma, massFlux, diameter, g T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `sigma` | `T` | N/m | the surface tension of the liquid | More than 0 |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
  | `diameter` | `T` | m | the inside diameter of the pipe | More than 0 |
  | `g` | `T` | m/s² | the acceleration of gravity | More than 0 |

- **Result:** type `T`, unit: 1. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.RouhaniAxelsson2VoidFraction(0.2, phases, 0.0589, 300.0, 0.05, 9.81)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("RouhaniAxelsson2VoidFraction: %.10g\n", result)
  ```

  ```text
  RouhaniAxelsson2VoidFraction: 0.8039329994
  ```

- **Method:** It uses the drift-flux relation of Rouhani and Axelsson, form II.

### `DriftFluxQuality`

- **In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

- **Call:** `func DriftFluxQuality[T Float](alpha T, phases Phases[T], massFlux, c0, driftVelocity T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `T` | none | the void fraction | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
  | `c0` | `T` | none | the distribution parameter | 1 or more |
  | `driftVelocity` | `T` | m/s | the speed at which the gas rises through the liquid | 0 or more |

- **Result:** type `T`, unit: 1. The quality, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). No quality gives that void fraction, or the quality would be more than 1 (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.DriftFluxQuality(0.4, phases, 300.0, 1.2, 0.2)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("DriftFluxQuality: %.10g\n", result)
  ```

  ```text
  DriftFluxQuality: 0.0008814113826
  ```

- **Method:** It solves the drift-flux relation for the quality.

### `TotalSuperficialVelocity`

- **In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

- **Call:** `func TotalSuperficialVelocity[T Float](x T, phases Phases[T], massFlux T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** type `T`, unit: m/s. The total superficial velocity, in m/s.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.TotalSuperficialVelocity(0.2, phases, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("TotalSuperficialVelocity: %.10g\n", result)
  ```

  ```text
  TotalSuperficialVelocity: 100.6688405
  ```

- **Method:** It adds the two superficial velocities.

### `SuperficialGasVelocity`

- **In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `func SuperficialGasVelocity[T Float](x T, phases Phases[T], massFlux T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** type `T`, unit: m/s. The superficial gas velocity, in m/s.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.SuperficialGasVelocity(0.2, phases, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("SuperficialGasVelocity: %.10g\n", result)
  ```

  ```text
  SuperficialGasVelocity: 100.41841
  ```

- **Method:** It divides the gas mass flux by the gas density.

### `SuperficialLiquidVelocity`

- **In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `func SuperficialLiquidVelocity[T Float](x T, phases Phases[T], massFlux T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** type `T`, unit: m/s. The superficial liquid velocity, in m/s.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.SuperficialLiquidVelocity(0.2, phases, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("SuperficialLiquidVelocity: %.10g\n", result)
  ```

  ```text
  SuperficialLiquidVelocity: 0.2504304273
  ```

- **Method:** It divides the liquid mass flux by the liquid density.

### `EquilibriumQuality`

- **In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

- **Call:** `func EquilibriumQuality[T Float](enthalpy, hLiquid, hGas T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `enthalpy` | `T` | J/kg | the enthalpy of the mixture | Any finite number |
  | `hLiquid` | `T` | J/kg | the enthalpy of the liquid | Any finite number |
  | `hGas` | `T` | J/kg | the enthalpy of the gas | It must be more than `hLiquid` |

- **Result:** type `T`, unit: 1. The quality, no unit. It is not limited to the range 0 to 1.

- **Errors:** An input is not finite (`*InvalidInputError`). `hGas` is not more than `hLiquid`, or the result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.EquilibriumQuality(800000.0, 400000.0, 2700000.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("EquilibriumQuality: %.10g\n", result)
  ```

  ```text
  EquilibriumQuality: 0.1739130435
  ```

- **Method:** It places the enthalpy between the liquid value and the gas value.

### `SlipQuality`

- **In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

- **Call:** `func SlipQuality[T Float](alpha T, phases Phases[T], slip T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `T` | none | the void fraction | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `slip` | `T` | none | the slip ratio | More than 0 |

- **Result:** type `T`, unit: 1. The quality, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.SlipQuality(0.4, phases, 2.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("SlipQuality: %.10g\n", result)
  ```

  ```text
  SlipQuality: 0.0008305994217
  ```

- **Method:** It solves the slip formula for the quality.

### `SlipRatio`

- **In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

- **Call:** `func SlipRatio[T Float](x, alpha T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | More than 0 and less than 1 |
  | `alpha` | `T` | none | the void fraction | More than 0 and less than 1 |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: 1. The slip ratio, no unit.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.SlipRatio(0.2, 0.4, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("SlipRatio: %.10g\n", result)
  ```

  ```text
  SlipRatio: 601.4748954
  ```

- **Method:** It compares the mass flows and the areas of the two phases.

### `FrictionGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

- **Call:** `func FrictionGradient[T Float](darcyF, massFlux, diameter, density T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `darcyF` | `T` | none | the Darcy friction factor | More than 0 |
  | `massFlux` | `T` | kg/(m² s) | the mass flow for each unit of pipe cross-section | 0 or more |
  | `diameter` | `T` | m | the inside diameter of the pipe | More than 0 |
  | `density` | `T` | kg/m³ | the density of the fluid | More than 0 |

- **Result:** type `T`, unit: Pa/m. The friction pressure gradient, in Pa/m.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.FrictionGradient(0.02, 300.0, 0.05, 958.35)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("FrictionGradient: %.10g\n", result)
  ```

  ```text
  FrictionGradient: 18.78228205
  ```

- **Method:** It uses the Darcy-Weisbach equation.

### `MartinelliParameter`

- **In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

- **Call:** `func MartinelliParameter[T Float](dpLiquid, dpGas T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dpLiquid` | `T` | Pa/m | the friction pressure gradient of the liquid alone | 0 or more |
  | `dpGas` | `T` | the same unit | the friction pressure gradient of the gas alone | More than 0 |

- **Result:** type `T`, unit: 1. The Martinelli parameter, no unit.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.MartinelliParameter(1000.0, 500.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("MartinelliParameter: %.10g\n", result)
  ```

  ```text
  MartinelliParameter: 1.414213562
  ```

- **Method:** It divides the square root of the liquid gradient by the square root of the gas gradient.

### `ChisholmLiquidMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

- **Call:** `func ChisholmLiquidMultiplier[T Float](martinelli, c T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `martinelli` | `T` | none | the Martinelli parameter | More than 0 |
  | `c` | `T` | none | the Chisholm constant. 0 or more | Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5) |

- **Result:** type `T`, unit: 1. The liquid multiplier, no unit.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.ChisholmLiquidMultiplier(1.5, 20.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("ChisholmLiquidMultiplier: %.10g\n", result)
  ```

  ```text
  ChisholmLiquidMultiplier: 14.77777778
  ```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `ChisholmGasMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

- **Call:** `func ChisholmGasMultiplier[T Float](martinelli, c T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `martinelli` | `T` | none | the Martinelli parameter | 0 or more |
  | `c` | `T` | none | the Chisholm constant. 0 or more | Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV` |

- **Result:** type `T`, unit: 1. The gas multiplier, no unit.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.ChisholmGasMultiplier(1.5, 20.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("ChisholmGasMultiplier: %.10g\n", result)
  ```

  ```text
  ChisholmGasMultiplier: 33.25
  ```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `LockhartMartinelliGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

- **Call:** `func LockhartMartinelliGradient[T Float](dpLiquid, dpGas, c T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dpLiquid` | `T` | Pa/m | the friction pressure gradient of the liquid alone | 0 or more |
  | `dpGas` | `T` | the same unit | the friction pressure gradient of the gas alone | 0 or more |
  | `c` | `T` | none | the Chisholm constant | 0 or more |

- **Result:** type `T`, unit: Pa/m. The two-phase friction pressure gradient, in the unit of the inputs.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.LockhartMartinelliGradient(1000.0, 500.0, 20.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("LockhartMartinelliGradient: %.10g\n", result)
  ```

  ```text
  LockhartMartinelliGradient: 15642.13562
  ```

- **Method:** It uses the Lockhart-Martinelli method with the constant of Chisholm.

### `ChisholmBCoefficient`

- **In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

- **Call:** `func ChisholmBCoefficient[T Float](gamma, massFlux T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `T` | none | the square root of the gas-only gradient divided by the square root of the liquid-only gradient | More than 0 |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |

- **Result:** type `T`, unit: 1. The coefficient B, no unit.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.ChisholmBCoefficient(10.0, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("ChisholmBCoefficient: %.10g\n", result)
  ```

  ```text
  ChisholmBCoefficient: 3.0022214
  ```

- **Method:** It picks a formula from ranges of `gamma` and of the mass flux.

### `ChisholmBMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

- **Call:** `func ChisholmBMultiplier[T Float](x, dpLiquidOnly, dpGasOnly, massFlux T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `dpLiquidOnly` | `T` | Pa/m | the friction pressure gradient when all the flow is liquid | More than 0 |
  | `dpGasOnly` | `T` | the same unit | the friction pressure gradient when all the flow is gas | More than 0 |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |

- **Result:** type `T`, unit: 1. The multiplier, no unit.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.ChisholmBMultiplier(0.2, 1000.0, 500.0, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("ChisholmBMultiplier: %.10g\n", result)
  ```

  ```text
  ChisholmBMultiplier: 0.4872385874
  ```

- **Method:** It uses the B method of Chisholm with an exponent of 0.25.

### `ChisholmBGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

- **Call:** `func ChisholmBGradient[T Float](x, dpLiquidOnly, dpGasOnly, massFlux T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `dpLiquidOnly` | `T` | Pa/m | the friction pressure gradient when all the flow is liquid | More than 0 |
  | `dpGasOnly` | `T` | the same unit | the friction pressure gradient when all the flow is gas | More than 0 |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |

- **Result:** type `T`, unit: Pa/m. The two-phase friction pressure gradient, in the unit of the inputs.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.ChisholmBGradient(0.2, 1000.0, 500.0, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("ChisholmBGradient: %.10g\n", result)
  ```

  ```text
  ChisholmBGradient: 487.2385874
  ```

- **Method:** It multiplies the liquid-only gradient by the Chisholm B multiplier.

### `FriedelMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

- **Call:** `func FriedelMultiplier[T Float](x T, phases Phases[T], sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `sigma` | `T` | N/m | the surface tension of the liquid | More than 0 |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
  | `diameter` | `T` | m | the inside diameter of the pipe | More than 0 |
  | `fLiquidOnly` | `T` | none | the friction factor when all the flow is liquid | More than 0 |
  | `fGasOnly` | `T` | none | the friction factor when all the flow is gas. More than 0 | Use the same type of factor (Darcy or Fanning) as for the liquid |
  | `g` | `T` | m/s² | the acceleration of gravity | More than 0 |

- **Result:** type `T`, unit: 1. The multiplier, no unit.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.FriedelMultiplier(0.2, phases, 0.0589, 300.0, 0.05, 0.02, 0.02, 9.81)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("FriedelMultiplier: %.10g\n", result)
  ```

  ```text
  FriedelMultiplier: 238.4482031
  ```

- **Method:** It uses the correlation of Friedel.

### `TwoPhaseFroudeNumber`

- **In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

- **Call:** `func TwoPhaseFroudeNumber[T Float](massFlux, density, diameter, g T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |
  | `density` | `T` | kg/m³ | the density of the mixture | More than 0 |
  | `diameter` | `T` | m | the inside diameter of the pipe | More than 0 |
  | `g` | `T` | m/s² | the acceleration of gravity | More than 0 |

- **Result:** type `T`, unit: 1. The Froude number, no unit.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.TwoPhaseFroudeNumber(300.0, 50.0, 0.05, 9.81)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("TwoPhaseFroudeNumber: %.10g\n", result)
  ```

  ```text
  TwoPhaseFroudeNumber: 73.39449541
  ```

- **Method:** It divides the square of the mass flux by gravity, diameter and the square of the density.

### `TwoPhaseWeberNumber`

- **In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

- **Call:** `func TwoPhaseWeberNumber[T Float](massFlux, density, diameter, sigma T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |
  | `density` | `T` | kg/m³ | the density of the mixture | More than 0 |
  | `diameter` | `T` | m | the inside diameter of the pipe | More than 0 |
  | `sigma` | `T` | N/m | the surface tension of the liquid | More than 0 |

- **Result:** type `T`, unit: 1. The Weber number, no unit.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.TwoPhaseWeberNumber(300.0, 958.35, 0.05, 0.0589)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("TwoPhaseWeberNumber: %.10g\n", result)
  ```

  ```text
  TwoPhaseWeberNumber: 79.72106132
  ```

- **Method:** It divides the square of the mass flux times the diameter by surface tension and density.

### `MullerSteinhagenHeckGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

- **Call:** `func MullerSteinhagenHeckGradient[T Float](x, dpLiquidOnly, dpGasOnly T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `dpLiquidOnly` | `T` | Pa/m | the friction pressure gradient when all the flow is liquid | 0 or more |
  | `dpGasOnly` | `T` | the same unit | the friction pressure gradient when all the flow is gas | 0 or more |

- **Result:** type `T`, unit: Pa/m. The two-phase friction pressure gradient, in the unit of the inputs.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.MullerSteinhagenHeckGradient(0.2, 1000.0, 500.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("MullerSteinhagenHeckGradient: %.10g\n", result)
  ```

  ```text
  MullerSteinhagenHeckGradient: 746.6542134
  ```

- **Method:** It uses the interpolation of Muller-Steinhagen and Heck.

### `GronnerudMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

- **Call:** `func GronnerudMultiplier[T Float](x T, phases Phases[T], massFlux, diameter, g T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
  | `diameter` | `T` | m | the inside diameter of the pipe | More than 0 |
  | `g` | `T` | m/s² | the acceleration of gravity | More than 0 |

- **Result:** type `T`, unit: 1. The multiplier, no unit.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.GronnerudMultiplier(0.2, phases, 300.0, 0.05, 9.81)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("GronnerudMultiplier: %.10g\n", result)
  ```

  ```text
  GronnerudMultiplier: 195.2535837
  ```

- **Method:** It uses the correlation of Gronnerud. The function does not check the range of the source data.

### `GronnerudGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

- **Call:** `func GronnerudGradient[T Float](x T, phases Phases[T], dpLiquidOnly, massFlux, diameter, g T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `dpLiquidOnly` | `T` | Pa/m | the friction pressure gradient when all the flow is liquid | 0 or more |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
  | `diameter` | `T` | m | the inside diameter of the pipe | More than 0 |
  | `g` | `T` | m/s² | the acceleration of gravity | More than 0 |

- **Result:** type `T`, unit: Pa/m. The two-phase friction pressure gradient, in the unit of `dpLiquidOnly`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.GronnerudGradient(0.2, phases, 1000.0, 300.0, 0.05, 9.81)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("GronnerudGradient: %.10g\n", result)
  ```

  ```text
  GronnerudGradient: 195253.5837
  ```

- **Method:** It multiplies the liquid-only gradient by the Gronnerud multiplier.

### `VoidWeightedDensity`

- **In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

- **Call:** `func VoidWeightedDensity[T Float](alpha T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `T` | none | the void fraction | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: kg/m³. The density, in the density unit of `phases`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.VoidWeightedDensity(0.4, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("VoidWeightedDensity: %.10g\n", result)
  ```

  ```text
  VoidWeightedDensity: 575.249
  ```

- **Method:** It weights the two densities by the area share of each phase.

### `MomentumDensity`

- **In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

- **Call:** `func MomentumDensity[T Float](x, alpha T, phases Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `alpha` | `T` | none | the void fraction | More than 0 and less than 1 |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |

- **Result:** type `T`, unit: kg/m³. The density, in the density unit of `phases`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.MomentumDensity(0.2, 0.4, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("MomentumDensity: %.10g\n", result)
  ```

  ```text
  MomentumDensity: 5.935526852
  ```

- **Method:** It uses the momentum balance of the separated-flow model.

### `AccelerationPressureChange`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

- **Call:** `func AccelerationPressureChange[T Float](massFlux, xIn, alphaIn T, phasesIn Phases[T], xOut, alphaOut T, phasesOut Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
  | `xIn` | `T` | none | the quality at the inlet | From 0 to 1, both included |
  | `alphaIn` | `T` | none | the void fraction at the inlet | More than 0 and less than 1 |
  | `phasesIn` | `Phases[T]` | none | the phase properties at the inlet | none |
  | `xOut` | `T` | none | the quality at the outlet | From 0 to 1, both included |
  | `alphaOut` | `T` | none | the void fraction at the outlet | More than 0 and less than 1 |
  | `phasesOut` | `Phases[T]` | none | the phase properties at the outlet | none |

- **Result:** type `T`, unit: Pa. The pressure change, in Pa.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.AccelerationPressureChange(300.0, 0.1, 0.3, phases, 0.3, 0.6, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("AccelerationPressureChange: %.10g\n", result)
  ```

  ```text
  AccelerationPressureChange: 17579.59432
  ```

- **Method:** It takes the change of the momentum flux between the outlet and the inlet.

### `HomogeneousAccelerationPressureChange`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

- **Call:** `func HomogeneousAccelerationPressureChange[T Float](massFlux, xIn T, phasesIn Phases[T], xOut T, phasesOut Phases[T]) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0 |
  | `xIn` | `T` | none | the quality at the inlet | From 0 to 1, both included |
  | `phasesIn` | `Phases[T]` | none | the phase properties at the inlet | none |
  | `xOut` | `T` | none | the quality at the outlet | From 0 to 1, both included |
  | `phasesOut` | `Phases[T]` | none | the phase properties at the outlet | none |

- **Result:** type `T`, unit: Pa. The pressure change, in Pa.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.HomogeneousAccelerationPressureChange(300.0, 0.1, phases, 0.3, phases)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("HomogeneousAccelerationPressureChange: %.10g\n", result)
  ```

  ```text
  HomogeneousAccelerationPressureChange: 30106.74073
  ```

- **Method:** It takes the change of the momentum flux with the homogeneous density.

### `HydrostaticGradient`

- **In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

- **Call:** `func HydrostaticGradient[T Float](alpha T, phases Phases[T], g, sinAngle T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `T` | none | the void fraction | From 0 to 1, both included |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `g` | `T` | m/s² | the acceleration of gravity | More than 0 |
  | `sinAngle` | `T` | none | the sine of the angle of the pipe above horizontal | From -1 (straight down) to 1 (straight up) |

- **Result:** type `T`, unit: Pa/m. The pressure gradient, in Pa/m.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.HydrostaticGradient(0.4, phases, 9.81, 1.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("HydrostaticGradient: %.10g\n", result)
  ```

  ```text
  HydrostaticGradient: 5643.19269
  ```

- **Method:** It multiplies the mixture density by gravity and by the sine of the angle.

### `GasVelocity`

- **In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

- **Call:** `func GasVelocity[T Float](x, alpha T, phases Phases[T], massFlux T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `alpha` | `T` | none | the void fraction | More than 0 and less than 1 |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** type `T`, unit: m/s. The gas speed, in m/s.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.GasVelocity(0.2, 0.4, phases, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("GasVelocity: %.10g\n", result)
  ```

  ```text
  GasVelocity: 251.0460251
  ```

- **Method:** It divides the gas mass flux by the gas density and by the area share of the gas.

### `LiquidVelocity`

- **In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

- **Call:** `func LiquidVelocity[T Float](x, alpha T, phases Phases[T], massFlux T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | the quality | From 0 to 1, both included |
  | `alpha` | `T` | none | the void fraction | More than 0 and less than 1 |
  | `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | none |
  | `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more |

- **Result:** type `T`, unit: m/s. The liquid speed, in m/s.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
  if err != nil {
  	panic(err)
  }
  result, err := fluidtwophase.LiquidVelocity(0.2, 0.4, phases, 300.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("LiquidVelocity: %.10g\n", result)
  ```

  ```text
  LiquidVelocity: 0.4173840455
  ```

- **Method:** It divides the liquid mass flux by the liquid density and by the area share of the liquid.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `ThomVoidFraction`

- **In plain words:** Estimates the gas area share from the gas mass share and a supplied coefficient.

- **Call:** `func ThomVoidFraction[T Float](x, gamma T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | The quality | From 0 to 1, both included. |
  | `gamma` | `T` | none | The coefficient of Thom | Finite and more than 0. |

- **Result:** type `T`. The void fraction, no unit, from 0 to 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.ThomVoidFraction(0.1, 5.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("ThomVoidFraction: %.10g\n", result)
  ```

  ```text
  ThomVoidFraction: 0.3571428571
  ```

### `ThomBoilingSuperheat`

- **In plain words:** Estimates how much hotter a water-boiling wall is than the boiling temperature.

- **Call:** `func ThomBoilingSuperheat[T Float](heatFlux, pressure T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `heatFlux` | `T` | W/m² | The heat flow for each unit of area | Finite, 0 or more. |
  | `pressure` | `T` | Pa | The pressure | Finite, 0 or more. |

- **Result:** type `T`. The wall superheat, in K.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.ThomBoilingSuperheat(100000.0, 7000000.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("ThomBoilingSuperheat: %.10g\n", result)
  ```

  ```text
  ThomBoilingSuperheat: 3.203582146
  ```

### `CooperPoolBoilingHTC`

- **In plain words:** Estimates how readily a boiling pool transfers heat from a heated surface.

- **Call:** `func CooperPoolBoilingHTC[T Float](pR, roughnessUm, molarMass, heatFlux T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pR` | `T` | none | The reduced pressure | Finite, more than 0 and less than 1. |
  | `roughnessUm` | `T` | µm | The roughness of the surface | Finite and more than 0. |
  | `molarMass` | `T` | g/mol | The molar mass | Finite and more than 0. |
  | `heatFlux` | `T` | W/m² | The heat flow for each unit of area | Finite and more than 0. |

- **Result:** type `T`. The heat transfer coefficient, in W/(m² K).

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.CooperPoolBoilingHTC(0.1, 1.0, 18.015, 100000.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("CooperPoolBoilingHTC: %.10g\n", result)
  ```

  ```text
  CooperPoolBoilingHTC: 22006.22537
  ```

### `ChenEnhancementFactor`

- **In plain words:** Estimates the factor used to increase the moving-liquid part of a boiling heat transfer estimate.

- **Call:** `func ChenEnhancementFactor[T Float](xTt T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `xTt` | `T` | none | The Martinelli parameter | Finite and more than 0. |

- **Result:** type `T`. The enhancement factor, no unit, 1 or more.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.ChenEnhancementFactor(0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("ChenEnhancementFactor: %.10g\n", result)
  ```

  ```text
  ChenEnhancementFactor: 4.21671436
  ```

### `ChenSuppressionFactor`

- **In plain words:** Estimates how much moving flow reduces the bubble-forming part of a boiling heat transfer estimate.

- **Call:** `func ChenSuppressionFactor[T Float](reTp T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `reTp` | `T` | none | The two-phase Reynolds number, already scaled by the enhancement factor to the power 1.25 | Finite, 0 or more. |

- **Result:** type `T`. The suppression factor, no unit. Input 0 gives 1.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.ChenSuppressionFactor(50000.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("ChenSuppressionFactor: %.10g\n", result)
  ```

  ```text
  ChenSuppressionFactor: 0.5567915329
  ```

### `NusseltVerticalCondensationHTC`

- **In plain words:** Estimates heat transfer through a liquid film formed when vapour condenses on a vertical plate.

- **Call:** `func NusseltVerticalCondensationHTC[T Float](rhoLiquid, rhoGas, muLiquid, kLiquid, hFg, g, length, deltaT T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rhoLiquid` | `T` | kg/m³ | The density of the liquid | Finite and more than 0. More than `rho_gas`. |
  | `rhoGas` | `T` | kg/m³ | The density of the gas | Finite and more than 0. |
  | `muLiquid` | `T` | Pa s | The viscosity of the liquid | Finite and more than 0. |
  | `kLiquid` | `T` | W/(m K) | The thermal conductivity of the liquid | Finite and more than 0. |
  | `hFg` | `T` | J/kg | The latent heat | Finite and more than 0. |
  | `g` | `T` | m/s² | The gravity | Finite and more than 0. |
  | `length` | `T` | m | The height of the plate | Finite and more than 0. |
  | `deltaT` | `T` | K | The wall subcooling | Finite and more than 0. |

- **Result:** type `T`. The mean heat transfer coefficient, in W/(m² K).

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.NusseltVerticalCondensationHTC(958.35, 0.5975, 0.000282, 0.68, 2257000.0, 9.81, 1.0, 10.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("NusseltVerticalCondensationHTC: %.10g\n", result)
  ```

  ```text
  NusseltVerticalCondensationHTC: 6506.172927
  ```

### `ShahCondensationHTC`

- **In plain words:** Estimates heat transfer during condensation inside a tube from a liquid-only reference coefficient.

- **Call:** `func ShahCondensationHTC[T Float](hLiquid, x, pR T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hLiquid` | `T` | W/(m² K) | The coefficient for the whole flow as liquid | Finite, 0 or more. |
  | `x` | `T` | none | The quality | From 0 to 1, both included. |
  | `pR` | `T` | none | The reduced pressure | Finite, more than 0 and less than 1. |

- **Result:** type `T`. The heat transfer coefficient, in W/(m² K).

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.ShahCondensationHTC(5000.0, 0.3, 0.1)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("ShahCondensationHTC: %.10g\n", result)
  ```

  ```text
  ShahCondensationHTC: 21754.53183
  ```

### `CriticalPressureRatioLeung`

- **In plain words:** Estimates critical pressure divided by upstream reference pressure from a supplied flow parameter.

- **Call:** `func CriticalPressureRatioLeung[T Float](w T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `w` | `T` | none | The omega parameter | Finite and more than 0. |

- **Result:** type `T`. The critical pressure ratio, no unit.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.CriticalPressureRatioLeung(2.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("CriticalPressureRatioLeung: %.10g\n", result)
  ```

  ```text
  CriticalPressureRatioLeung: 0.6925040665
  ```

### `CriticalMassFluxLeung`

- **In plain words:** Estimates the limiting mass flow per pipe area from upstream properties and the supplied omega parameter.

- **Call:** `func CriticalMassFluxLeung[T Float](w, p0, rho0 T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `w` | `T` | none | The omega parameter | Finite and more than 0. |
  | `p0` | `T` | Pa | The stagnation pressure | Finite and more than 0. |
  | `rho0` | `T` | kg/m³ | The stagnation density | Finite and more than 0. |

- **Result:** type `T`. The critical mass flux, in kg/(m² s).

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.CriticalMassFluxLeung(2.0, 1000000.0, 500.0)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("CriticalMassFluxLeung: %.10g\n", result)
  ```

  ```text
  CriticalMassFluxLeung: 10949.45069
  ```

### `CriticalSlipRatioFauske`

- **In plain words:** Estimates gas speed divided by liquid speed for the Fauske critical-flow model.

- **Call:** `func CriticalSlipRatioFauske[T Float](rhoLiquid, rhoGas T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rhoLiquid` | `T` | kg/m³ | The density of the liquid | Finite and more than 0. Not less than `rho_gas`. |
  | `rhoGas` | `T` | kg/m³ | The density of the gas | Finite and more than 0. |

- **Result:** type `T`. The slip ratio, no unit, 1 or more.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.CriticalSlipRatioFauske(958.35, 0.5975)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("CriticalSlipRatioFauske: %.10g\n", result)
  ```

  ```text
  CriticalSlipRatioFauske: 40.049133
  ```

### `CriticalSlipRatioMoody`

- **In plain words:** Estimates gas speed divided by liquid speed for the Moody critical-flow model.

- **Call:** `func CriticalSlipRatioMoody[T Float](rhoLiquid, rhoGas T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rhoLiquid` | `T` | kg/m³ | The density of the liquid | Finite and more than 0. Not less than `rho_gas`. |
  | `rhoGas` | `T` | kg/m³ | The density of the gas | Finite and more than 0. |

- **Result:** type `T`. The slip ratio, no unit, 1 or more.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.CriticalSlipRatioMoody(958.35, 0.5975)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("CriticalSlipRatioMoody: %.10g\n", result)
  ```

  ```text
  CriticalSlipRatioMoody: 11.70564671
  ```

### `FittingMultiplierHomogeneous`

- **In plain words:** Estimates a local fitting-loss multiplier when both phases move at one speed.

- **Call:** `func FittingMultiplierHomogeneous[T Float](x, rhoLiquid, rhoGas T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | The quality | From 0 to 1, both included. |
  | `rhoLiquid` | `T` | kg/m³ | The density of the liquid | Finite and more than 0. Not less than `rho_gas`. |
  | `rhoGas` | `T` | kg/m³ | The density of the gas | Finite and more than 0. |

- **Result:** type `T`. The fitting-loss multiplier, no unit.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.FittingMultiplierHomogeneous(0.1, 958.35, 0.5975)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("FittingMultiplierHomogeneous: %.10g\n", result)
  ```

  ```text
  FittingMultiplierHomogeneous: 161.2933054
  ```

### `FittingMultiplierChisholm`

- **In plain words:** Estimates a local fitting-loss multiplier from quality, densities and a coefficient you supply.

- **Call:** `func FittingMultiplierChisholm[T Float](x, rhoLiquid, rhoGas, b T) (T, error)`. `T` is `float64` or `float32`. All arguments of one call have the same type `T`.

- **Inputs:**

  | Name | Go type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `T` | none | The quality | From 0 to 1, both included. |
  | `rhoLiquid` | `T` | kg/m³ | The density of the liquid | Finite and more than 0. Not less than `rho_gas`. |
  | `rhoGas` | `T` | kg/m³ | The density of the gas | Finite and more than 0. |
  | `b` | `T` | none | The coefficient that you supply | Finite, 0 or more. |

- **Result:** type `T`. The fitting-loss multiplier, no unit.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`). The result is too big for the number type (`*NoValueError`). Test the cause with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. For an invalid input, correct the input that `InvalidInputError.Name` names. For no value, use inputs that give a result that fits the number type.

- **Example:**

  ```go
  result, err := fluidtwophase.FittingMultiplierChisholm(0.1, 958.35, 0.5975, 1.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("FittingMultiplierChisholm: %.10g\n", result)
  ```

  ```text
  FittingMultiplierChisholm: 233.4252929
  ```

## Errors

Every function returns `(result, error)`. Check the error before you use the result. There are two kinds of error:

- `*InvalidInputError`: an input is wrong. The field `Name` is the name of the first wrong argument, for example `x` or `muGas`. The field `Reason` says why.
- `*NoValueError`: the inputs are good, but the result has no finite value, or the result is too big for the number type, or a drift-flux void fraction has no quality from 0 to 1. The field `Reason` says why.

Test an error with `errors.Is`. It also works for a wrapped error:

```go
if errors.Is(err, fluidtwophase.ErrInvalidInput) {
	// an input is wrong
}
if errors.Is(err, fluidtwophase.ErrNoValue) {
	// the result has no finite value
}
```

Read the fields with `errors.As`:

```go
var detail *fluidtwophase.InvalidInputError
if errors.As(err, &detail) {
	fmt.Println(detail.Name, detail.Reason)
}
```

The text of an error is `invalid input {name}: {reason}` or `no value: {reason}`.

## Number types

- Each function is generic over `Float`. `Float` is the type set `~float32 | ~float64`. Types that you define on `float32` or `float64` also work.
- All number arguments and the `Phases[T]` value of one call must have the same `T`. Go infers `T` from the arguments. A constant such as `0.2` takes the type of the other arguments.
- With `float32`, the function does its work in single precision. The result has about 7 digits. With `float64`, the result has about 16 digits.
- Go computes some `float32` operations in `float64` and converts back. A result can differ from another language in the last bits.
- The functions do not use the fused multiply-add instruction, so the results are the same on each processor.

## Accuracy

The results are checked against independent calculations in high precision and against other numerical libraries. The check has 3,578 replays for each number type. The report states the error in units of the machine epsilon times a scale for each case. It is not a percentage. It is not a comparison with measured data. The largest error in the report is 7.183 for `float64` and 20.86 for `float32` in those units. The Go results stay within the same bounds as the Rust results. Read the [validation report](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/validation-report.json).

Not in this language: homogeneous_void_fraction_batch, homogeneous_density_batch, mcadams_viscosity_batch, slip_void_fraction_batch, batch_kernel (the batch functions are in the Rust library only).

## Release notes

Newest first. A release is the git tag `go/v` and the version, for example `go/v0.1.1`. The version is the version of the Rust crate. Version 0 makes no promise that the API stays the same. The [CHANGELOG.md of this folder](CHANGELOG.md) lists the Go releases. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/CHANGELOG.md) has all notes.

### Unreleased

- This page: a plain-language section for every Go function.

### 0.1.1 (2026-12-12)

- Go: the package `fluidtwophase` has all 47 flow functions, in `float32` and `float64`. Install it with `go get ricemath.com/fluid-twophase@latest`.
- The package has the correlations of Fauske, Huq and Loth, Baroczy, Gregory and Scott, Nicklin, Wilkes and Davidson, Dix, Rouhani and Axelsson II, the Chisholm B method, Gronnerud, and the acceleration pressure change.

### 0.1.0 (2026-12-08)

- First release of the Rust crate. The Go package is not part of this release.

## Help

Read the [package documentation](https://pkg.go.dev/ricemath.com/fluid-twophase) and the [maintainer document](https://github.com/ricemath/ricemath-fluid-twophase/blob/HEAD/docs/go.md). The licence is MIT OR Apache-2.0. Read [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE) in this folder.

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-twophase/issues).

## Technical notes

The source of this page is built from the Go signatures and from the shared function text. The text below is for maintainers.

The full maintainer document is [docs/go.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/go.md).

### Example

This program is the first example of the package tests in `example_test.go`. The quality `0.0` gives the void fraction 0:

```go
package main

import (
	"fmt"

	fluidtwophase "ricemath.com/fluid-twophase"
)

func main() {
	phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
	if err != nil {
		panic(err)
	}
	alpha, err := fluidtwophase.SlipVoidFraction(0.0, phases, 1.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("slip void fraction: %.10g\n", alpha)
}
```

```text
slip void fraction: 0
```

### Results and bits

The Go functions take the steps of the Rust code. The transcendental functions in Go's `math` package use different
algorithms from Rust's `libm`, and Go computes the `float32` transcendental operations in `float64` before converting
back. Results can differ from Rust in the last bits: they are not guaranteed bit-identical. The Go tests hold every
successful fixture result within the tolerance of its fixture row, with the same bounds as the Rust tests.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product to T, so no architecture
fuses the product and sum into an FMA (fused multiply-add). NaN payloads are not generally preserved.

### Tests

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv` and the additional tables in `tests/data/`:
`chisholm_b.tsv`, `flow_2.tsv`, `gronnerud.tsv`, `drift_2.tsv`, `void_slip_2.tsv` and each matching `_f32.tsv` table.
Tests check row tolerances, error kinds, argument names, endpoints, monotonicity and inverses. Never hand-edit the tables.

Run the full gate from the repository root with `nice -n 10 tools/gate.sh`.

The Go steps of the gate run the following commands (from `go/`, except where noted). Optional lint tools run when
installed. The gate sets `GOTOOLCHAIN=local`, `GOPROXY=off` and `GOWORK=off`, and checks that there is no `require` in
the library's `go.mod` and no `go.sum`.

```sh
go build ./...
go vet ./...
# From the repository root; both commands must print nothing:
gofumpt -l go
goimports -l go
# From go/; golangci-lint reads go/.golangci.yml:
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The race detector uses a C compiler; without one the gate runs the tests and benchmarks with `CGO_ENABLED=0` and skips
the race detector. The cross builds include big-endian linux/s390x. To run just the examples and document checks:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

### Example

The marked bodies from [example_test.go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/example_test.go) go inside a function;
import `fmt`, `errors` and `fluidtwophase` at package level. They use the first successful
`slip_void_fraction` row and the first `homogeneous_void_fraction` error row (quality -0.1) of `values.tsv`.
The other examples use their function's first successful row in `values.tsv`, except
`DriftFluxQuality`, whose rows are in `tests/data/flow_2.tsv`.

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
alpha, err := fluidtwophase.SlipVoidFraction(0.0, phases, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("slip void fraction: %.10g\n", alpha)
```

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
_, err = fluidtwophase.HomogeneousVoidFraction(-0.1, phases)
fmt.Printf("invalid input: %t\n", errors.Is(err, fluidtwophase.ErrInvalidInput))
var detail *fluidtwophase.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("field: %s; reason: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("error: %v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
slip void fraction: 0
invalid input: true
field: x; reason: outside its interval
error: invalid input x: outside its interval
```

### cgo package

The optional package `fluidtwophasecgo` returns the Rust results through the C library:

```go
import fluidtwophasecgo "ricemath.com/fluid-twophase/cgo"
```

Build the static library from the repository root before building or testing a cgo caller:

```sh
cargo build --release -p ricemath-fluid-twophase-capi
cd go
go test -race ./cgo/
go test -run '^$' -bench . -benchtime 1x ./cgo/
```

This package needs cgo and a C compiler. It links `target/release/libricemath_fluid_twophase_capi.a`.
It covers the header's 31 flow functions and phase constructor in both precisions: unsuffixed functions
use `float64`; functions with the `F32` suffix use `float32`. Pass `fluidtwophase.Phases[float64]` or
`fluidtwophase.Phases[float32]`. Error types are the same `InvalidInputError` and `NoValueError` as pure Go;
each C call owns its error detail. The package comment lists the 16 flow functions without a C entry point.
With `CGO_ENABLED=0`, only the package documentation builds; no cgo functions are available.

One run of `go test -run '^$' -bench . -benchtime=100ms ./cgo/`, on an Intel(R) Xeon(R) CPU @ 2.80GHz:

| Benchmark | ns/op |
|---|---:|
| `BenchmarkDriftFluxVoidFractionGo` | 70.54 |
| `BenchmarkDriftFluxVoidFractionCgo` | 394.6 |
| `BenchmarkSlipVoidFractionGo` | 23.93 |
| `BenchmarkSlipVoidFractionCgo` | 574.5 |

Arguments come from each function's first successful `values.tsv` row. These are quality-zero endpoint calls;
the results measure those paths, including the C boundary, rather than general correlation throughput.
Timing varies with the system and run. The one-iteration gate benchmarks check execution only.
Choose pure Go by default for its broader API, simple builds, and lower call overhead in this run.
Choose cgo when results must have the exact Rust bits at the selected precision.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
