# fluidtwophase: two-phase flow in R

@LANGUAGES@

This library does calculations for a gas and a liquid that flow together in a pipe. It tells you how much of the pipe the gas fills, how fast each part moves, and how much pressure the flow loses. You give it the density and viscosity of each part and a few facts about the flow. It gives you a number, or an error that names the input that is wrong.

The source folder of this package is https://github.com/ricemath/ricemath-fluid-twophase/tree/main/r .

## Install

You need R, a C compiler and Rust, on Linux. Get the source of the library, then run these two commands in its top folder:

```sh
cargo build --release -p ricemath-fluid-twophase-capi
LIB="$PWD/target/release"
PKG_CPPFLAGS="-I$PWD/capi/include" \
PKG_LIBS="-L$LIB -Wl,-rpath,$LIB -lricemath_fluid_twophase_capi" \
R CMD INSTALL r
```

## Example

Water and air flow in a pipe. 1 percent of the mass is air. How much of the pipe cross-section does the air fill?

<!-- example -->
```r
library(fluidtwophase)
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

Each calculation function also takes `single = TRUE`. It then calculates with 32-bit numbers. The constructor `phases` and the two library-information functions do not take this argument.

## Errors

A bad input of a calculation gives an R error of the class `fluidtwophase_error`. Your R session goes on. The error value holds `status`, `field` (the name of the wrong input) and `reason`. The function `phases` only collects the four numbers. They are checked when a calculation uses them.

```r
result <- tryCatch(
  homogeneous_void_fraction(2, water_air),
  fluidtwophase_error = function(e) e
)
fluidtwophase_error_kind(result$status)  # "invalid_input"
result$field                             # "x"
```

The kind `invalid_input` means that an input is outside its range. The kind `no_value` means that the inputs are in range but there is no number to give. A value of the wrong shape, for example two numbers for `x`, is a plain R error. `fluidtwophase_version()` gives the version of the library.

## Functions

@FUNCTIONS@

### `fluidtwophase_version`

Call `fluidtwophase_version()` with no inputs to get the version of the C library as text.

### `fluidtwophase_error_kind`

Call `fluidtwophase_error_kind(status)` with an error status code to get its kind as text, such as `invalid_input` or `no_value`.

## Release notes

### 0.1.1

First R package.

@FOOTER@
