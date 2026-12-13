# fluidtwophase, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#vb)

This library does calculations for a gas and a liquid that flow together in a pipe. Steam and water in a boiler tube are one example. Air and water in a pipe are another. Engineers must know how much of the pipe the gas fills, how fast each part moves, and how much pressure the flow loses. These numbers decide the size of pumps and pipes. You give the library the density and viscosity of each part and a few facts about the flow. It gives you a number, or an error that names the input that is wrong. For example: 1 percent of the mass of a flow of water and air is air. You ask how much of the pipe cross-section the air fills. The library answers 0.91. So the air fills 91 percent of the pipe, although it is only 1 percent of the mass.

This page is for the Go package `fluidtwophase`. It has 47 functions. They work with `float32` and `float64` numbers. The package uses only the standard library.

## Install

Go does not have a released version of this package yet. `go get` does not work today. Build it from a checkout of the repository instead.

- You need Go 1.24 or newer.
- The code builds on Linux (amd64, arm64 and s390x), macOS (arm64), Windows (amd64) and `js/wasm`.
- The package needs no C compiler and no other package.

1. Clone the repository:

```sh
git clone https://github.com/ricemath/ricemath-fluid-twophase
```

2. Add the module to the `go.mod` of your program. Use a local `replace` and adjust the path:

```go
require github.com/ricemath/ricemath-fluid-twophase-rust/go v0.0.0
replace github.com/ricemath/ricemath-fluid-twophase-rust/go => ../ricemath-fluid-twophase/go
```

3. Import it in your code:

```go
import fluidtwophase "github.com/ricemath/ricemath-fluid-twophase-rust/go"
```

## Quick start

This program makes the two phases, then gets a result. The result is the void fraction: the share of the pipe cross-section that the gas fills.

```go
package main

import (
	"fmt"

	fluidtwophase "github.com/ricemath/ricemath-fluid-twophase-rust/go"
)

func main() {
	// Water and steam at about 1 bar: density in kg/m3, viscosity in Pa s.
	phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
	if err != nil {
		panic(err)
	}
	// Quality 0.1: one tenth of the mass flow is steam. Slip ratio 2.
	alpha, err := fluidtwophase.SlipVoidFraction(0.1, phases, 2.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("void fraction: %.6g\n", alpha)
}
```

```text
void fraction: 0.988902
```

This program shows an error. The quality is less than 0, so the function gives an error that names the input:

```go
package main

import (
	"errors"
	"fmt"

	fluidtwophase "github.com/ricemath/ricemath-fluid-twophase-rust/go"
)

func main() {
	phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
	if err != nil {
		panic(err)
	}
	// Quality -0.1 is not allowed: it must be from 0 to 1.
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

Each function has its own section below. All functions use one set of units that you choose. This page uses SI units. A function gives `(T, error)`. Check the error before you use the result. The functions check only the inputs that the tables show: they do not check the range of a correlation.

| Go function | Unit of the result |
|---|---|
| [`NewPhases`](#newphases) | none (a checked `Phases[T]` value) |
| [`SlipVoidFraction`](#slipvoidfraction) | 1 |
| [`HomogeneousVoidFraction`](#homogeneousvoidfraction) | 1 |
| [`HomogeneousDensity`](#homogeneousdensity) | the density unit of `phases` (for example kg/m³) |
| [`McadamsViscosity`](#mcadamsviscosity) | the viscosity unit of `phases` (for example Pa s) |
| [`LockhartMartinelliXtt`](#lockhartmartinellixtt) | 1 |
| [`MartinelliParameter`](#martinelliparameter) | 1 |
| [`ChisholmLiquidMultiplier`](#chisholmliquidmultiplier) | 1 |
| [`ChisholmGasMultiplier`](#chisholmgasmultiplier) | 1 |
| [`LockhartMartinelliGradient`](#lockhartmartinelligradient) | the unit of the inputs |
| [`ChisholmBCoefficient`](#chisholmbcoefficient) | 1 |
| [`ChisholmBMultiplier`](#chisholmbmultiplier) | 1 |
| [`ChisholmBGradient`](#chisholmbgradient) | the unit of the inputs |
| [`DriftFluxQuality`](#driftfluxquality) | 1 |
| [`TotalSuperficialVelocity`](#totalsuperficialvelocity) | m/s |
| [`SuperficialGasVelocity`](#superficialgasvelocity) | m/s |
| [`SuperficialLiquidVelocity`](#superficialliquidvelocity) | m/s |
| [`EquilibriumQuality`](#equilibriumquality) | 1 |
| [`SlipQuality`](#slipquality) | 1 |
| [`SlipRatio`](#slipratio) | 1 |
| [`FriedelMultiplier`](#friedelmultiplier) | 1 |
| [`TwoPhaseFroudeNumber`](#twophasefroudenumber) | 1 |
| [`TwoPhaseWeberNumber`](#twophasewebernumber) | 1 |
| [`FrictionGradient`](#frictiongradient) | Pa/m |
| [`MullerSteinhagenHeckGradient`](#mullersteinhagenheckgradient) | the unit of the inputs |
| [`GronnerudMultiplier`](#gronnerudmultiplier) | 1 |
| [`GronnerudGradient`](#gronnerudgradient) | the unit of `dp_liquid_only` |
| [`VoidWeightedDensity`](#voidweighteddensity) | the density unit of `phases` |
| [`MomentumDensity`](#momentumdensity) | the density unit of `phases` |
| [`AccelerationPressureChange`](#accelerationpressurechange) | Pa |
| [`HomogeneousAccelerationPressureChange`](#homogeneousaccelerationpressurechange) | Pa |
| [`HydrostaticGradient`](#hydrostaticgradient) | Pa/m |
| [`GasVelocity`](#gasvelocity) | m/s |
| [`LiquidVelocity`](#liquidvelocity) | m/s |
| [`DriftFluxVoidFraction`](#driftfluxvoidfraction) | 1 |
| [`RouhaniAxelssonVoidFraction`](#rouhaniaxelssonvoidfraction) | 1 |
| [`GregoryScottVoidFraction`](#gregoryscottvoidfraction) | 1 |
| [`NicklinWilkesDavidsonVoidFraction`](#nicklinwilkesdavidsonvoidfraction) | 1 |
| [`DixVoidFraction`](#dixvoidfraction) | 1 |
| [`RouhaniAxelsson2VoidFraction`](#rouhaniaxelsson2voidfraction) | 1 |
| [`ZiviVoidFraction`](#zivivoidfraction) | 1 |
| [`ChisholmVoidFraction`](#chisholmvoidfraction) | 1 |
| [`SmithVoidFraction`](#smithvoidfraction) | 1 |
| [`ArmandVoidFraction`](#armandvoidfraction) | 1 |
| [`LockhartMartinelliVoidFraction`](#lockhartmartinellivoidfraction) | 1 |
| [`FauskeVoidFraction`](#fauskevoidfraction) | 1 |
| [`HuqLothVoidFraction`](#huqlothvoidfraction) | 1 |
| [`BaroczyVoidFraction`](#baroczyvoidfraction) | 1 |

### `NewPhases`

- **In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.

- **Call:** `func NewPhases[T Float](rhoLiquid, rhoGas, muLiquid, muGas T) (Phases[T], error)`. `T` is `float32` or `float64`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rhoLiquid` | `T` | kg/m³ | the density of the liquid | More than 0. |
| `rhoGas` | `T` | kg/m³ | the density of the gas | More than 0 and less than `rhoLiquid`. |
| `muLiquid` | `T` | Pa s | the dynamic viscosity of the liquid | More than 0. |
| `muGas` | `T` | Pa s | the dynamic viscosity of the gas | More than 0 and not more than `muLiquid`. |

- **Result:** A `Phases[T]` value, no unit. The methods `RhoLiquid()`, `RhoGas()`, `MuLiquid()` and `MuGas()` give the four numbers back. It is the first value of the pair `(Phases[T], error)`.

- **Errors:** A number is not finite or is 0 or less (`*InvalidInputError`, which matches `ErrInvalidInput`). The gas density is not less than the liquid density. The gas viscosity is more than the liquid viscosity. Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
fmt.Printf("%g %g %g %g\n", phases.RhoLiquid(), phases.RhoGas(), phases.MuLiquid(), phases.MuGas())
```

```text
958.35 0.5975 0.000282 1.227e-05
```

- **Method:** It checks each number and stores it without change.

### `SlipVoidFraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

- **Call:** `func SlipVoidFraction[T Float](x T, phases Phases[T], slip T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `slip` | `T` | 1 | the slip ratio | More than 0. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`, with the name of the first bad input). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.SlipVoidFraction(0.1, phases, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.988902
```

- **Method:** It balances the mass flow of each phase with the area that each phase fills.

### `HomogeneousVoidFraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

- **Call:** `func HomogeneousVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.HomogeneousVoidFraction(0.1, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.99442
```

- **Method:** It is the slip formula with a slip ratio of 1.

### `HomogeneousDensity`

- **In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

- **Call:** `func HomogeneousDensity[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The mixture density, in the density unit of `phases` (for example kg/m³). It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.HomogeneousDensity(0.1, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
5.94166
```

- **Method:** It adds the volume of the gas and the volume of the liquid for one kilogram of mixture.

### `McadamsViscosity`

- **In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

- **Call:** `func McadamsViscosity[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The mixture viscosity, in the viscosity unit of `phases` (for example Pa s). It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.McadamsViscosity(0.1, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
8.81722e-05
```

- **Method:** It uses the average of McAdams, which weights the viscosities by the mass shares.

### `LockhartMartinelliXtt`

- **In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

- **Call:** `func LockhartMartinelliXtt[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | More than 0 and not more than 1. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The Lockhart-Martinelli parameter `Xtt`, no unit. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The quality is 0, or the result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.LockhartMartinelliXtt(0.1, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.246812
```

- **Method:** It uses the power-law form of Lockhart and Martinelli for turbulent liquid and turbulent gas.

### `MartinelliParameter`

- **In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

- **Call:** `func MartinelliParameter[T Float](dpLiquid, dpGas T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dpLiquid` | `T` | Pa/m | the friction pressure gradient of the liquid alone | 0 or more. |
| `dpGas` | `T` | the same unit | the friction pressure gradient of the gas alone | More than 0. |

- **Result:** The Martinelli parameter, no unit. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
result, err := fluidtwophase.MartinelliParameter(1000.0, 500.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
1.41421
```

- **Method:** It divides the square root of the liquid gradient by the square root of the gas gradient.

### `ChisholmLiquidMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

- **Call:** `func ChisholmLiquidMultiplier[T Float](martinelli, c T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `martinelli` | `T` | 1 | the Martinelli parameter | More than 0. |
| `c` | `T` | 1 | the Chisholm constant | 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5). |

- **Result:** The liquid multiplier, no unit. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
result, err := fluidtwophase.ChisholmLiquidMultiplier(1.5, 20.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
14.7778
```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `ChisholmGasMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

- **Call:** `func ChisholmGasMultiplier[T Float](martinelli, c T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `martinelli` | `T` | 1 | the Martinelli parameter | 0 or more. |
| `c` | `T` | 1 | the Chisholm constant | 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`. |

- **Result:** The gas multiplier, no unit. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
result, err := fluidtwophase.ChisholmGasMultiplier(1.5, 20.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
33.25
```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `LockhartMartinelliGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

- **Call:** `func LockhartMartinelliGradient[T Float](dpLiquid, dpGas, c T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dpLiquid` | `T` | Pa/m | the friction pressure gradient of the liquid alone | 0 or more. |
| `dpGas` | `T` | the same unit | the friction pressure gradient of the gas alone | 0 or more. |
| `c` | `T` | 1 | the Chisholm constant | 0 or more. |

- **Result:** The two-phase friction pressure gradient, in the unit of the inputs. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
result, err := fluidtwophase.LockhartMartinelliGradient(1000.0, 500.0, 20.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
15642.1
```

- **Method:** It uses the Lockhart-Martinelli method with the constant of Chisholm.

### `ChisholmBCoefficient`

- **In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

- **Call:** `func ChisholmBCoefficient[T Float](gamma, massFlux T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `T` | 1 | the square root of the gas-only gradient divided by the square root of the liquid-only gradient | More than 0. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |

- **Result:** The coefficient B, no unit. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
result, err := fluidtwophase.ChisholmBCoefficient(0.5, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
4.8
```

- **Method:** It picks a formula from ranges of `gamma` and of the mass flux.

### `ChisholmBMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

- **Call:** `func ChisholmBMultiplier[T Float](x, dpLiquidOnly, dpGasOnly, massFlux T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `dpLiquidOnly` | `T` | Pa/m | the friction pressure gradient when all the flow is liquid | More than 0. |
| `dpGasOnly` | `T` | the same unit | the friction pressure gradient when all the flow is gas | More than 0. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |

- **Result:** The multiplier, no unit. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
result, err := fluidtwophase.ChisholmBMultiplier(0.1, 1000.0, 500.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.699249
```

- **Method:** It uses the B method of Chisholm with an exponent of 0.25.

### `ChisholmBGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

- **Call:** `func ChisholmBGradient[T Float](x, dpLiquidOnly, dpGasOnly, massFlux T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `dpLiquidOnly` | `T` | Pa/m | the friction pressure gradient when all the flow is liquid | More than 0. |
| `dpGasOnly` | `T` | the same unit | the friction pressure gradient when all the flow is gas | More than 0. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |

- **Result:** The two-phase friction pressure gradient, in the unit of the inputs. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
result, err := fluidtwophase.ChisholmBGradient(0.1, 1000.0, 500.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
699.249
```

- **Method:** It multiplies the liquid-only gradient by the Chisholm B multiplier.

### `DriftFluxQuality`

- **In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

- **Call:** `func DriftFluxQuality[T Float](alpha T, phases Phases[T], massFlux, c0, driftVelocity T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `T` | 1 | the void fraction | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
| `c0` | `T` | 1 | the distribution parameter | 1 or more. |
| `driftVelocity` | `T` | m/s | the speed at which the gas rises through the liquid | 0 or more. |

- **Result:** The quality, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). No quality gives that void fraction, or the quality would be more than 1 (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.DriftFluxQuality(0.5, phases, 300.0, 1.2, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.00143178
```

- **Method:** It solves the drift-flux relation for the quality.

### `TotalSuperficialVelocity`

- **In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

- **Call:** `func TotalSuperficialVelocity[T Float](x T, phases Phases[T], massFlux T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** The total superficial velocity, in m/s. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.TotalSuperficialVelocity(0.1, phases, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
50.4909
```

- **Method:** It adds the two superficial velocities.

### `SuperficialGasVelocity`

- **In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `func SuperficialGasVelocity[T Float](x T, phases Phases[T], massFlux T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** The superficial gas velocity, in m/s. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.SuperficialGasVelocity(0.1, phases, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
50.2092
```

- **Method:** It divides the gas mass flux by the gas density.

### `SuperficialLiquidVelocity`

- **In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `func SuperficialLiquidVelocity[T Float](x T, phases Phases[T], massFlux T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** The superficial liquid velocity, in m/s. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.SuperficialLiquidVelocity(0.1, phases, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.281734
```

- **Method:** It divides the liquid mass flux by the liquid density.

### `EquilibriumQuality`

- **In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

- **Call:** `func EquilibriumQuality[T Float](enthalpy, hLiquid, hGas T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | `T` | J/kg | the enthalpy of the mixture | Any finite number. |
| `hLiquid` | `T` | J/kg | the enthalpy of the liquid | Any finite number. |
| `hGas` | `T` | J/kg | the enthalpy of the gas | It must be more than `hLiquid`. |

- **Result:** The quality, no unit. It is not limited to the range 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite (`*InvalidInputError`, which matches `ErrInvalidInput`). `hGas` is not more than `hLiquid`, or the result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
result, err := fluidtwophase.EquilibriumQuality(1.2e6, 1e6, 2.7e6)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.117647
```

- **Method:** It places the enthalpy between the liquid value and the gas value.

### `SlipQuality`

- **In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

- **Call:** `func SlipQuality[T Float](alpha T, phases Phases[T], slip T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `T` | 1 | the void fraction | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `slip` | `T` | 1 | the slip ratio | More than 0. |

- **Result:** The quality, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.SlipQuality(0.5, phases, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.00124538
```

- **Method:** It solves the slip formula for the quality.

### `SlipRatio`

- **In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

- **Call:** `func SlipRatio[T Float](x, alpha T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | More than 0 and less than 1. |
| `alpha` | `T` | 1 | the void fraction | More than 0 and less than 1. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The slip ratio, no unit. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.SlipRatio(0.1, 0.5, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
178.215
```

- **Method:** It compares the mass flows and the areas of the two phases.

### `FriedelMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

- **Call:** `func FriedelMultiplier[T Float](x T, phases Phases[T], sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `sigma` | `T` | N/m | the surface tension of the liquid | More than 0. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
| `diameter` | `T` | m | the inside diameter of the pipe | More than 0. |
| `fLiquidOnly` | `T` | 1 | the friction factor when all the flow is liquid | More than 0. |
| `fGasOnly` | `T` | 1 | the friction factor when all the flow is gas | More than 0. Use the same type of factor (Darcy or Fanning) as for the liquid. |
| `g` | `T` | m/s² | the acceleration of gravity | More than 0. |

- **Result:** The multiplier, no unit. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.FriedelMultiplier(0.1, phases, 0.0589, 300.0, 0.025, 0.02, 0.018, 9.81)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
127.649
```

- **Method:** It uses the correlation of Friedel.

### `TwoPhaseFroudeNumber`

- **In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

- **Call:** `func TwoPhaseFroudeNumber[T Float](massFlux, density, diameter, g T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |
| `density` | `T` | kg/m³ | the density of the mixture | More than 0. |
| `diameter` | `T` | m | the inside diameter of the pipe | More than 0. |
| `g` | `T` | m/s² | the acceleration of gravity | More than 0. |

- **Result:** The Froude number, no unit. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
result, err := fluidtwophase.TwoPhaseFroudeNumber(300.0, 50.0, 0.025, 9.81)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
146.789
```

- **Method:** It divides the square of the mass flux by gravity, diameter and the square of the density.

### `TwoPhaseWeberNumber`

- **In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

- **Call:** `func TwoPhaseWeberNumber[T Float](massFlux, density, diameter, sigma T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |
| `density` | `T` | kg/m³ | the density of the mixture | More than 0. |
| `diameter` | `T` | m | the inside diameter of the pipe | More than 0. |
| `sigma` | `T` | N/m | the surface tension of the liquid | More than 0. |

- **Result:** The Weber number, no unit. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
result, err := fluidtwophase.TwoPhaseWeberNumber(300.0, 50.0, 0.025, 0.0589)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
764.007
```

- **Method:** It divides the square of the mass flux times the diameter by surface tension and density.

### `FrictionGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

- **Call:** `func FrictionGradient[T Float](darcyF, massFlux, diameter, density T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `darcyF` | `T` | 1 | the Darcy friction factor | More than 0. |
| `massFlux` | `T` | kg/(m² s) | the mass flow for each unit of pipe cross-section | 0 or more. |
| `diameter` | `T` | m | the inside diameter of the pipe | More than 0. |
| `density` | `T` | kg/m³ | the density of the fluid | More than 0. |

- **Result:** The friction pressure gradient, in Pa/m. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
result, err := fluidtwophase.FrictionGradient(0.02, 300.0, 0.025, 50.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
720
```

- **Method:** It uses the Darcy-Weisbach equation.

### `MullerSteinhagenHeckGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

- **Call:** `func MullerSteinhagenHeckGradient[T Float](x, dpLiquidOnly, dpGasOnly T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `dpLiquidOnly` | `T` | Pa/m | the friction pressure gradient when all the flow is liquid | 0 or more. |
| `dpGasOnly` | `T` | the same unit | the friction pressure gradient when all the flow is gas | 0 or more. |

- **Result:** The two-phase friction pressure gradient, in the unit of the inputs. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
result, err := fluidtwophase.MullerSteinhagenHeckGradient(0.1, 1000.0, 500.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
869.44
```

- **Method:** It uses the interpolation of Muller-Steinhagen and Heck.

### `GronnerudMultiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

- **Call:** `func GronnerudMultiplier[T Float](x T, phases Phases[T], massFlux, diameter, g T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
| `diameter` | `T` | m | the inside diameter of the pipe | More than 0. |
| `g` | `T` | m/s² | the acceleration of gravity | More than 0. |

- **Result:** The multiplier, no unit. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.GronnerudMultiplier(0.1, phases, 300.0, 0.025, 9.81)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
92.3266
```

- **Method:** It uses the correlation of Gronnerud. The function does not check the range of the source data.

### `GronnerudGradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

- **Call:** `func GronnerudGradient[T Float](x T, phases Phases[T], dpLiquidOnly, massFlux, diameter, g T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `dpLiquidOnly` | `T` | Pa/m | the friction pressure gradient when all the flow is liquid | 0 or more. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
| `diameter` | `T` | m | the inside diameter of the pipe | More than 0. |
| `g` | `T` | m/s² | the acceleration of gravity | More than 0. |

- **Result:** The two-phase friction pressure gradient, in the unit of `dpLiquidOnly`. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.GronnerudGradient(0.1, phases, 1000.0, 300.0, 0.025, 9.81)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
92326.6
```

- **Method:** It multiplies the liquid-only gradient by the Gronnerud multiplier.

### `VoidWeightedDensity`

- **In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

- **Call:** `func VoidWeightedDensity[T Float](alpha T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `T` | 1 | the void fraction | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The density, in the density unit of `phases`. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.VoidWeightedDensity(0.5, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
479.474
```

- **Method:** It weights the two densities by the area share of each phase.

### `MomentumDensity`

- **In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

- **Call:** `func MomentumDensity[T Float](x, alpha T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `alpha` | `T` | 1 | the void fraction | More than 0 and less than 1. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The density, in the density unit of `phases`. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.MomentumDensity(0.1, 0.5, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
28.4388
```

- **Method:** It uses the momentum balance of the separated-flow model.

### `AccelerationPressureChange`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

- **Call:** `func AccelerationPressureChange[T Float](massFlux, xIn, alphaIn T, phasesIn Phases[T], xOut, alphaOut T, phasesOut Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
| `xIn` | `T` | 1 | the quality at the inlet | From 0 to 1, both included. |
| `alphaIn` | `T` | 1 | the void fraction at the inlet | More than 0 and less than 1. |
| `phasesIn` | `Phases[T]` | none | the phase properties at the inlet | Made by `NewPhases`. |
| `xOut` | `T` | 1 | the quality at the outlet | From 0 to 1, both included. |
| `alphaOut` | `T` | 1 | the void fraction at the outlet | More than 0 and less than 1. |
| `phasesOut` | `Phases[T]` | none | the phase properties at the outlet | Made by `NewPhases`. |

- **Result:** The pressure change, in Pa. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.AccelerationPressureChange(300.0, 0.1, 0.5, phases, 0.3, 0.7, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
16355.1
```

- **Method:** It takes the change of the momentum flux between the outlet and the inlet.

### `HomogeneousAccelerationPressureChange`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

- **Call:** `func HomogeneousAccelerationPressureChange[T Float](massFlux, xIn T, phasesIn Phases[T], xOut T, phasesOut Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
| `xIn` | `T` | 1 | the quality at the inlet | From 0 to 1, both included. |
| `phasesIn` | `Phases[T]` | none | the phase properties at the inlet | Made by `NewPhases`. |
| `xOut` | `T` | 1 | the quality at the outlet | From 0 to 1, both included. |
| `phasesOut` | `Phases[T]` | none | the phase properties at the outlet | Made by `NewPhases`. |

- **Result:** The pressure change, in Pa. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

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
fmt.Printf("%.6g\n", result)
```

```text
30106.7
```

- **Method:** It takes the change of the momentum flux with the homogeneous density.

### `HydrostaticGradient`

- **In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

- **Call:** `func HydrostaticGradient[T Float](alpha T, phases Phases[T], g, sinAngle T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `T` | 1 | the void fraction | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `g` | `T` | m/s² | the acceleration of gravity | More than 0. |
| `sinAngle` | `T` | 1 | the sine of the angle of the pipe above horizontal | From -1 (straight down) to 1 (straight up). |

- **Result:** The pressure gradient, in Pa/m. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.HydrostaticGradient(0.5, phases, 9.81, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
4703.64
```

- **Method:** It multiplies the mixture density by gravity and by the sine of the angle.

### `GasVelocity`

- **In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

- **Call:** `func GasVelocity[T Float](x, alpha T, phases Phases[T], massFlux T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `alpha` | `T` | 1 | the void fraction | More than 0 and less than 1. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** The gas speed, in m/s. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.GasVelocity(0.1, 0.5, phases, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
100.418
```

- **Method:** It divides the gas mass flux by the gas density and by the area share of the gas.

### `LiquidVelocity`

- **In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

- **Call:** `func LiquidVelocity[T Float](x, alpha T, phases Phases[T], massFlux T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `alpha` | `T` | 1 | the void fraction | More than 0 and less than 1. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** The liquid speed, in m/s. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.LiquidVelocity(0.1, 0.5, phases, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.563468
```

- **Method:** It divides the liquid mass flux by the liquid density and by the area share of the liquid.

### `DriftFluxVoidFraction`

- **In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

- **Call:** `func DriftFluxVoidFraction[T Float](x T, phases Phases[T], massFlux, c0, driftVelocity T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
| `c0` | `T` | none | the distribution parameter | It tells how the gas spreads over the cross-section. No unit. 1 or more. |
| `driftVelocity` | `T` | m/s | the speed at which the gas rises through the liquid | 0 or more. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.DriftFluxVoidFraction(0.1, phases, 300.0, 1.2, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.825957
```

- **Method:** It uses the drift-flux relation of Zuber and Findlay.

### `RouhaniAxelssonVoidFraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

- **Call:** `func RouhaniAxelssonVoidFraction[T Float](x T, phases Phases[T], sigma, massFlux, g T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `sigma` | `T` | N/m | the surface tension of the liquid | More than 0. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
| `g` | `T` | m/s² | the acceleration of gravity | More than 0 (9.81 on Earth). |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.RouhaniAxelssonVoidFraction(0.1, phases, 0.0589, 300.0, 9.81)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.89483
```

- **Method:** It uses the drift-flux relation with the spread and the drift speed of Rouhani and Axelsson, in the form of Steiner.

### `GregoryScottVoidFraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

- **Call:** `func GregoryScottVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.GregoryScottVoidFraction(0.1, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.835647
```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.19 and no drift.

### `NicklinWilkesDavidsonVoidFraction`

- **In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

- **Call:** `func NicklinWilkesDavidsonVoidFraction[T Float](x T, phases Phases[T], massFlux, diameter, g T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
| `diameter` | `T` | m | the inside diameter of the pipe | More than 0. |
| `g` | `T` | m/s² | the acceleration of gravity | More than 0. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.NicklinWilkesDavidsonVoidFraction(0.1, phases, 300.0, 0.025, 9.81)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.82632
```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.2 and a drift speed that comes from the pipe diameter.

### `DixVoidFraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

- **Call:** `func DixVoidFraction[T Float](x T, phases Phases[T], sigma, massFlux, g T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `sigma` | `T` | N/m | the surface tension of the liquid | More than 0. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
| `g` | `T` | m/s² | the acceleration of gravity | More than 0. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.DixVoidFraction(0.1, phases, 0.0589, 300.0, 9.81)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.914931
```

- **Method:** It uses the drift-flux relation of Dix.

### `RouhaniAxelsson2VoidFraction`

- **In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

- **Call:** `func RouhaniAxelsson2VoidFraction[T Float](x T, phases Phases[T], sigma, massFlux, diameter, g T) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |
| `sigma` | `T` | N/m | the surface tension of the liquid | More than 0. |
| `massFlux` | `T` | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
| `diameter` | `T` | m | the inside diameter of the pipe | More than 0. |
| `g` | `T` | m/s² | the acceleration of gravity | More than 0. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.RouhaniAxelsson2VoidFraction(0.1, phases, 0.0589, 300.0, 0.025, 9.81)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.808672
```

- **Method:** It uses the drift-flux relation of Rouhani and Axelsson, form II.

### `ZiviVoidFraction`

- **In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

- **Call:** `func ZiviVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.ZiviVoidFraction(0.1, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.938366
```

- **Method:** It uses the slip ratio of Zivi, the cube root of the density ratio.

### `ChisholmVoidFraction`

- **In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

- **Call:** `func ChisholmVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.ChisholmVoidFraction(0.1, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.933478
```

- **Method:** It uses the slip ratio of Chisholm, which depends on the quality and the density ratio.

### `SmithVoidFraction`

- **In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

- **Call:** `func SmithVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.SmithVoidFraction(0.1, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.938807
```

- **Method:** It uses the slip ratio of Smith, with the constant `SMITH_K` (0.4).

### `ArmandVoidFraction`

- **In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

- **Call:** `func ArmandVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.ArmandVoidFraction(0.1, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.828352
```

- **Method:** It multiplies the homogeneous void fraction by 0.833.

### `LockhartMartinelliVoidFraction`

- **In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

- **Call:** `func LockhartMartinelliVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type, for example at quality 0 (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.LockhartMartinelliVoidFraction(0.1, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.906051
```

- **Method:** It uses a power-law fit of the Lockhart-Martinelli parameter.

### `FauskeVoidFraction`

- **In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

- **Call:** `func FauskeVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.FauskeVoidFraction(0.1, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.816511
```

- **Method:** It uses the slip ratio of Fauske, the square root of the density ratio.

### `HuqLothVoidFraction`

- **In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

- **Call:** `func HuqLothVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.HuqLothVoidFraction(0.1, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.93479
```

- **Method:** It uses the formula of Huq and Loth.

### `BaroczyVoidFraction`

- **In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

- **Call:** `func BaroczyVoidFraction[T Float](x T, phases Phases[T]) (T, error)`. `T` is `float32` or `float64`. Go finds `T` from the arguments, so a call with `float32` values uses single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | 1 | the quality | From 0 to 1, both included. |
| `phases` | `Phases[T]` | none | the densities and viscosities of the two phases | Made by `NewPhases`. |

- **Result:** The void fraction, no unit, from 0 to 1. It is the first value of the pair `(T, error)`.

- **Errors:** An input is not finite or is outside the range above (`*InvalidInputError`, which matches `ErrInvalidInput`). The result is too big for the number type, for example at quality 0 (`*NoValueError`, which matches `ErrNoValue`). Test the error with `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`. When an error happens, the first value is the zero value: do not use it.

- **Example:**

```go
phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
result, err := fluidtwophase.BaroczyVoidFraction(0.1, phases)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", result)
```

```text
0.940681
```

- **Method:** It uses the power-law formula of Baroczy.

## Errors

Every function gives `(T, error)`. The error is `nil` when the call works. Two kinds of error exist:

- `*InvalidInputError` has the fields `Name` and `Reason`. `Name` is the first input that is wrong, such as `x` or `mu_gas`. It matches `ErrInvalidInput`.
- `*NoValueError` has the field `Reason`. It means that the inputs are good, but the result has no finite value. It also means that a drift-flux void fraction has no quality from 0 to 1. It matches `ErrNoValue`.

Use `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)` to find the kind. This also works for a wrapped error. Use `errors.As` with `*fluidtwophase.InvalidInputError` or `*fluidtwophase.NoValueError` to read the fields. The quick start above shows both.

The text of an error has this form:

```text
invalid input {name}: {reason}
no value: {reason}
```

## Number types

The functions take the type set `Float`, which is `~float32 | ~float64`. A type that you define on `float32` or `float64` also works. All number arguments of one call must have the same type. A call with `float32` values gives a `float32` result:

```go
phases, err := fluidtwophase.NewPhases(float32(958.35), 0.5975, 0.000282, 1.227e-05)
if err != nil {
	panic(err)
}
alpha, err := fluidtwophase.HomogeneousVoidFraction(float32(0.1), phases)
if err != nil {
	panic(err)
}
fmt.Printf("%T %.7g\n", alpha, alpha)
```

```text
float32 0.9944201
```

Go computes some functions of `float32` (such as powers and roots) in `float64` and then rounds the result back to `float32`. The results can differ from the Rust crate in the last bits.

## Accuracy

Each Go function was compared with checked reference values, for `float64` and for `float32`. Every result stays inside the tolerance of its reference row. The tolerance is the same as for the Rust crate. The Go results can differ from the Rust results in the last bits, because Go uses other code for powers, roots and logarithms. The package does not promise bit-identical results. The Go results also pass tests on the end points of each range, on the order of the results and on the inverse functions.

## Release notes

The newest release is first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/CHANGELOG.md).

- **Unreleased:** This page, with a section for every function.
- **0.1.1 (2026-12-12):** The Go package is in the repository. It has all 47 functions, for `float32` and `float64`, and error types that work with `errors.Is` and `errors.As`. The Go package is not released: `go get` does not work yet. Build it from a checkout, as the Install section shows. This release has more functions than 0.1.0: the correlations of Fauske, Huq and Loth, Baroczy, Gregory and Scott, Nicklin, Wilkes and Davidson, Dix, Rouhani and Axelsson II, the Chisholm B method, Gronnerud, and the acceleration pressure change.
- **0.1.0 (2026-12-08):** The first release was the Rust crate only. It had no Go package.

## Help

If you find a fault or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-fluid-twophase/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

These notes are for people who work on the Go package.

- The Go functions follow the steps of the Rust code and use the same argument order. A `Phases[T]` takes the place of the Rust `Phases<T>`.
- Products that feed a sum are written `T(x*y) + z`. The conversion rounds the product to `T`, so no processor fuses the product and the sum (FMA). NaN payloads are not always kept.
- The Go tests replay the reference tables of the repository (`values.tsv`, `values_f32.tsv` and the tables in `tests/data/`) and check row tolerances, error kinds, argument names, end points, monotonic behaviour and inverses.
- The test `TestReadmeExamplesRun` in `go/docs_test.go` runs every Go example of this page and compares its output with the text block after it.
- The optional package `fluidtwophasecgo` (folder `go/cgo/`) returns the Rust results through the C library. It needs cgo and a C compiler. It covers 31 flow functions and the phase constructor in both precisions. [docs/go.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/go.md) has its build steps, its list of functions and its timings.
- [docs/go.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/go.md) also lists the full gate commands and the map from the Rust names to the Go names.
