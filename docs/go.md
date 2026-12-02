# Go API

The pure Go library in `go/` ports all 47 public flow functions of the Rust
crate. The package is `fluidtwophase`, uses only the standard library, and
requires Go 1.24 or newer. It is not published.

## Status

| Go part | Status |
|---|---|
| 1 | Done |
| 2 | Done |
| 3 | Done |
| 4 | Done |
| 5 | Done |
| 6 | Done |
| 7 | Done |
| 8 (document and checked examples) | Done |
| 9 (cgo package) | Planned |

## Use

Clone the repository and use the module path
`github.com/ricemath/ricemath-fluid-twophase-rust/go`. In your application's
`go.mod`, require a local placeholder version and replace it with the cloned
module directory (adjust the relative path):

```go
require github.com/ricemath/ricemath-fluid-twophase-rust/go v0.0.0

replace github.com/ricemath/ricemath-fluid-twophase-rust/go => ../ricemath-fluid-twophase-rust/go
```

Import the package as follows:

```go
import fluidtwophase "github.com/ricemath/ricemath-fluid-twophase-rust/go"
```

Construct properties with `NewPhases(rhoLiquid, rhoGas, muLiquid, muGas)`.
Each property must be finite and positive, checked in argument order, then
`rhoGas < rhoLiquid` and `muGas <= muLiquid` are checked. Equal viscosities are
allowed. Properties are stored unchanged and exposed through `RhoLiquid`,
`RhoGas`, `MuLiquid` and `MuGas`. The zero value of `Phases` is invalid.

## API

Functions are generic over the type set `Float` (`~float32 | ~float64`), which
also accepts user-defined types with those underlying types. Choose precision
with typed arguments or an explicit type argument, such as
`NewPhases[float32](958.35, 0.5975, 0.000282, 1.227e-05)`.
Functions return `(T, error)`; the constructor returns `(Phases[T], error)`.
Check the error before using the result. Arguments follow the Rust order;
pass the constructed `Phases[T]` value where Rust takes `Phases<T>`.

Use one consistent unit set per call. The table uses SI: densities kg/m³,
dynamic viscosities Pa s, mass flux kg/(m² s), diameter m, surface tension N/m,
gravity m/s², drift velocity m/s, pressure gradients Pa/m and enthalpies J/kg.
Quality `x`, gas void fraction `alpha`, slip ratio, friction factors, multipliers,
`c`, `c0` and `sinAngle` are dimensionless. The dimensionless result is marked 1.
Correlation validity ranges are not checked; see the repository specs for the
range notes and validation limits.

| Rust function | Go function | Result (SI) |
|---|---|---|
| `slip_void_fraction` | `SlipVoidFraction` | 1 |
| `homogeneous_void_fraction` | `HomogeneousVoidFraction` | 1 |
| `homogeneous_density` | `HomogeneousDensity` | kg/m³ |
| `mcadams_viscosity` | `McadamsViscosity` | Pa s |
| `lockhart_martinelli_xtt` | `LockhartMartinelliXtt` | 1 |
| `martinelli_parameter` | `MartinelliParameter` | 1 |
| `chisholm_liquid_multiplier` | `ChisholmLiquidMultiplier` | 1 |
| `chisholm_gas_multiplier` | `ChisholmGasMultiplier` | 1 |
| `lockhart_martinelli_gradient` | `LockhartMartinelliGradient` | Pa/m |
| `chisholm_b_coefficient` | `ChisholmBCoefficient` | 1 |
| `chisholm_b_multiplier` | `ChisholmBMultiplier` | 1 |
| `chisholm_b_gradient` | `ChisholmBGradient` | Pa/m |
| `drift_flux_quality` | `DriftFluxQuality` | 1 |
| `total_superficial_velocity` | `TotalSuperficialVelocity` | m/s |
| `superficial_gas_velocity` | `SuperficialGasVelocity` | m/s |
| `superficial_liquid_velocity` | `SuperficialLiquidVelocity` | m/s |
| `equilibrium_quality` | `EquilibriumQuality` | 1 |
| `slip_quality` | `SlipQuality` | 1 |
| `slip_ratio` | `SlipRatio` | 1 |
| `friedel_multiplier` | `FriedelMultiplier` | 1 |
| `two_phase_froude_number` | `TwoPhaseFroudeNumber` | 1 |
| `two_phase_weber_number` | `TwoPhaseWeberNumber` | 1 |
| `friction_gradient` | `FrictionGradient` | Pa/m |
| `muller_steinhagen_heck_gradient` | `MullerSteinhagenHeckGradient` | Pa/m |
| `gronnerud_multiplier` | `GronnerudMultiplier` | 1 |
| `gronnerud_gradient` | `GronnerudGradient` | Pa/m |
| `void_weighted_density` | `VoidWeightedDensity` | kg/m³ |
| `momentum_density` | `MomentumDensity` | kg/m³ |
| `acceleration_pressure_change` | `AccelerationPressureChange` | Pa |
| `homogeneous_acceleration_pressure_change` | `HomogeneousAccelerationPressureChange` | Pa |
| `hydrostatic_gradient` | `HydrostaticGradient` | Pa/m |
| `gas_velocity` | `GasVelocity` | m/s |
| `liquid_velocity` | `LiquidVelocity` | m/s |
| `drift_flux_void_fraction` | `DriftFluxVoidFraction` | 1 |
| `rouhani_axelsson_void_fraction` | `RouhaniAxelssonVoidFraction` | 1 |
| `gregory_scott_void_fraction` | `GregoryScottVoidFraction` | 1 |
| `nicklin_wilkes_davidson_void_fraction` | `NicklinWilkesDavidsonVoidFraction` | 1 |
| `dix_void_fraction` | `DixVoidFraction` | 1 |
| `rouhani_axelsson_2_void_fraction` | `RouhaniAxelsson2VoidFraction` | 1 |
| `zivi_void_fraction` | `ZiviVoidFraction` | 1 |
| `chisholm_void_fraction` | `ChisholmVoidFraction` | 1 |
| `smith_void_fraction` | `SmithVoidFraction` | 1 |
| `armand_void_fraction` | `ArmandVoidFraction` | 1 |
| `lockhart_martinelli_void_fraction` | `LockhartMartinelliVoidFraction` | 1 |
| `fauske_void_fraction` | `FauskeVoidFraction` | 1 |
| `huq_loth_void_fraction` | `HuqLothVoidFraction` | 1 |
| `baroczy_void_fraction` | `BaroczyVoidFraction` | 1 |

| Rust type, method, variant or constant | Go name |
|---|---|
| `Float` (`f32`, `f64`) | `Float` (`float32`, `float64`) |
| `Phases<T>` | `Phases[T]` |
| `Phases::new` | `NewPhases` |
| `Phases::rho_liquid` | `Phases.RhoLiquid` |
| `Phases::rho_gas` | `Phases.RhoGas` |
| `Phases::mu_liquid` | `Phases.MuLiquid` |
| `Phases::mu_gas` | `Phases.MuGas` |
| `Error` | `error` with the concrete types below |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError { Name, Reason }`, `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError { Reason }`, `ErrNoValue` |
| `CHISHOLM_C_TT` | `ChisholmCTT` (20) |
| `CHISHOLM_C_VT` | `ChisholmCVT` (12) |
| `CHISHOLM_C_TV` | `ChisholmCTV` (10) |
| `CHISHOLM_C_VV` | `ChisholmCVV` (5) |

`Version` is the Go library version. Smith's K = 0.4 is internal to the Go
implementation. In Chisholm's suffixes, the first letter describes liquid flow
and the second gas flow: T is turbulent and V is viscous (laminar).

## Errors

The two sentinels are `ErrInvalidInput` and `ErrNoValue`. Use
`errors.Is(err, fluidtwophase.ErrInvalidInput)` or
`errors.Is(err, fluidtwophase.ErrNoValue)` to classify an error, including one
wrapped by a caller. Use `errors.As` with a `*InvalidInputError` or
`*NoValueError` target to read its exported fields. The example below shows both
operations. These types implement `error` and `Is`.

The error texts match Rust's `Display`:

```text
invalid input {name}: {reason}
no value: {reason}
```

`InvalidInputError.Name` identifies the Rust argument, such as `x` or `mu_gas`.
Checks report the first invalid argument in the function's documented order.
`NoValueError` describes a quantity with no finite value, including overflow
or a drift-flux void fraction for which no quality in [0, 1] exists.

## Results and bits

The Go functions take the steps of the Rust code. The transcendental functions
in Go's `math` package use different algorithms from Rust's `libm`, and Go
computes the `float32` transcendental operations in `float64` before converting
back. Results can differ from Rust in the last bits: they are not guaranteed
bit-identical. The Go tests hold every successful fixture result within the
tolerance of its fixture row, with the same bounds as the Rust tests.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds
the product to T, so no architecture fuses the product and sum into an FMA
(fused multiply-add). NaN payloads are not generally preserved.

## Tests

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv` and the
additional tables in `tests/data/`: `chisholm_b.tsv`, `flow_2.tsv`,
`gronnerud.tsv`, `void_drift_2.tsv`, `void_slip_2.tsv` and each matching
`_f32.tsv` table. They check successful results against the row tolerances,
error kinds and argument names, endpoints, monotonicity and inverse relations.
The tables are shared with Rust; do not edit them by hand.

From the repository root, run the full gate:

```sh
nice -n 10 tools/gate.sh
```

The Go steps of the gate run the following commands (from `go/`, except where
noted). Optional lint tools run when installed. The gate sets `GOTOOLCHAIN=local`,
`GOPROXY=off` and `GOWORK=off`, and checks that there is no `require` in the
library's `go.mod` and no `go.sum`.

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

The race detector uses a C compiler; without one the gate runs the tests and
benchmarks with `CGO_ENABLED=0` and skips the race detector. The cross builds
include big-endian linux/s390x. To run just the examples and document checks:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

## Example

The marked bodies below come from [example_test.go](../go/example_test.go).
Use these statements inside a function, importing `fmt`, `errors` and
`fluidtwophase` at package level.
The first example uses the first successful `slip_void_fraction` row of
`values.tsv`: quality zero gives zero gas void fraction. The error example
uses the first `homogeneous_void_fraction` error row, with quality -0.1.
The other checked examples use the first successful row of their function in
`values.tsv`, except `DriftFluxQuality`, whose rows are in `tests/data/flow_2.tsv`.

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
