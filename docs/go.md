# Go API

The pure Go library in `go/` ports all 47 public flow functions of the Rust crate. The package is `fluidtwophase`, uses
only the standard library, and requires Go 1.24 or newer. Install it from the module proxy with `go get ricemath.com/fluid-twophase@latest`.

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
| 9 (cgo package) | Done |

## Use

Install the module from the module proxy. Read [go/README.md](../go/README.md) for the full page.

```sh
go get ricemath.com/fluid-twophase@latest
```

Then write the import line:

```go
import fluidtwophase "ricemath.com/fluid-twophase"
```

## API

Functions accept the type set `Float` (`~float32 | ~float64`), including user-defined types.
Functions return `(T, error)`; `NewPhases` returns `(Phases[T], error)`. Check errors before using results.
Arguments follow Rust order; pass `Phases[T]` where Rust takes `Phases<T>`.

Use consistent units per call. SI units below: density kg/m³, viscosity Pa s, mass flux kg/(m² s),
diameter m, surface tension N/m, gravity m/s², drift velocity m/s, pressure gradient Pa/m and enthalpy J/kg.
Quality `x`, void fraction `alpha`, slip ratio, friction factors, multipliers, `c`, `c0` and `sinAngle`
are dimensionless (result unit 1). Correlation validity ranges are unchecked; see the repository specs.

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
| `slip_void_fraction_u`, `slip_void_fraction_propagate` | `SlipVoidFractionU`, `SlipVoidFractionPropagate` |
| `homogeneous_void_fraction_u`, `homogeneous_void_fraction_propagate` | `HomogeneousVoidFractionU`, `HomogeneousVoidFractionPropagate` |
| `homogeneous_density_u`, `homogeneous_density_propagate` | `HomogeneousDensityU`, `HomogeneousDensityPropagate` |
| `mcadams_viscosity_u`, `mcadams_viscosity_propagate` | `McadamsViscosityU`, `McadamsViscosityPropagate` |
| `lockhart_martinelli_xtt_u`, `lockhart_martinelli_xtt_propagate` | `LockhartMartinelliXttU`, `LockhartMartinelliXttPropagate` |
| `VERSION` | `Version` |

## Errors

Use `errors.Is(err, fluidtwophase.ErrInvalidInput)` or `errors.Is(err, fluidtwophase.ErrNoValue)`
to classify errors, including wrapped errors. Use `errors.As` with `*InvalidInputError` or `*NoValueError`
to read exported fields. Both types implement `error` and `Is`; the example shows both operations.

The error texts match Rust's `Display`:

```text
invalid input {name}: {reason}
no value: {reason}
```

`InvalidInputError.Name` identifies the first invalid Rust argument, such as `x` or `mu_gas`.
`NoValueError` describes a nonfinite result, overflow or a drift-flux void fraction with no quality in [0, 1].

## Results and bits

The Go functions take the steps of the Rust code. The transcendental functions in Go's `math` package use different
algorithms from Rust's `libm`, and Go computes the `float32` transcendental operations in `float64` before converting
back. Results can differ from Rust in the last bits: they are not guaranteed bit-identical. The Go tests hold every
successful fixture result within the tolerance of its fixture row, with the same bounds as the Rust tests.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product to T, so no architecture
fuses the product and sum into an FMA (fused multiply-add). NaN payloads are not generally preserved.

## Tests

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

## Example

The marked bodies from [example_test.go](../go/example_test.go) go inside a function;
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

## Uncertainty

Each plain function has a `U` form that takes a `Measured` value (a value and its standard deviation) for each input
and returns a `Result` with the value, `StdDev` and `Gradient`. `Exact(v)` is a number with standard deviation 0.
The slice form `<Name>Propagate` also takes a correlation matrix.

The table shows the plain call and the corresponding `U` call. Plain calls do not change: their signatures, results
and errors are the same as before. The `U` call gives the same nominal value, bit for bit, and adds the standard deviation.

| Plain call | `U` call |
|---|---|
| `FrictionGradient(f, g, d, rho)` | `FrictionGradientU(f, g, d, rho)` with `Measured[T]` arguments |
| `SlipVoidFraction(x, phases, s)` | `SlipVoidFractionU(x, phases, s)` with `MeasuredPhases[T]` |

```go
plain, err := fluidtwophase.FrictionGradient(0.02, 300.0, 0.05, 40.0)
if err != nil {
	panic(err)
}
res, err := fluidtwophase.FrictionGradientU(
	fluidtwophase.Exact(0.02),
	fluidtwophase.Exact(300.0),
	fluidtwophase.Exact(0.05),
	fluidtwophase.Measured[float64]{Value: 40.0, StdDev: 2.0},
)
if err != nil {
	panic(err)
}
fmt.Printf("same nominal value: %t\n", res.Value == plain)
fmt.Printf("has std_dev: %t\n", res.StdDev > 0)
```

<!-- expected output of go/example_uncertain_test.go -->
```text
same nominal value: true
has std_dev: true
```

## cgo package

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
