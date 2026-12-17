# ricemathfluidtwophase: two-phase flow in R

@LANGUAGES@

This library does calculations for a gas and a liquid that flow together in a pipe. It tells you how much of the pipe the gas fills, how fast each part moves, and how much pressure the flow loses. You give it the density and viscosity of each part and a few facts about the flow. It gives you a number, or an error that names the input that is wrong.

The source folder of this package is https://github.com/ricemath/ricemath-fluid-twophase/tree/main/r .

## Install

You need R, a C compiler, GNU make and Rust. Get the source of the library, then run these two commands in its top folder:

```sh
cargo build --release -p ricemath-fluid-twophase-capi
R CMD INSTALL r
```

## Example

Water and air flow in a pipe. 1 percent of the mass is air. How much of the pipe cross-section does the air fill?

<!-- example -->
```r
library(ricemathfluidtwophase)
water_air <- phases(998.2, 1.204, 0.001002, 1.81e-05)
alpha <- homogeneous_void_fraction(0.01, water_air)
cat(sprintf("%.4f\n", alpha))
```

Output:

<!-- output -->
```text
0.8933
```

Each input is one number. Use consistent units, for example SI units.

A function whose name ends in `_f32` calculates with 32-bit numbers. For it, make the phases with `phases_f32`.

## Errors

A bad input gives an R error of the class `fluidtwophase_error`. R does not stop your session. The message gives the kind of the fault and the name of the wrong input. The error value holds `status`, `kind`, `field` and `reason`.

```r
result <- tryCatch(
  homogeneous_void_fraction(2, water_air),
  fluidtwophase_error = function(e) e
)
result$kind   # "invalid_input"
result$field  # "x"
```

The kind `invalid_input` means that an input is outside its range. The kind `no_value` means that the inputs are in range but there is no number to give. `error_kind(status)` and `error_kind_name(status)` read a status code. `library_version()` gives the version of the library.

## Functions

@FUNCTIONS@

## Release notes

### 0.1.1

First R package.

@FOOTER@
