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

## C number forms

The C functions with endings `_ratio` and `_i64` are left out when their plain C function exists:
the forms of this language come with its own task. Plain and single precision calls remain covered.

## Functions

@FUNCTIONS@

### `fluidtwophase_version`

Call `fluidtwophase_version()` with no inputs to get the version of the C library as text.

### `fluidtwophase_error_kind`

Call `fluidtwophase_error_kind(status)` with an error status code to get its kind as text, such as `invalid_input` or `no_value`.

## Uncertain inputs

A scalar input of a calculation may be an uncertain object instead of a number. The object has a numeric `nominal` and `std_dev`, read through the accessors `nominal()` and `std_dev()` of your own code, and the arithmetic operators of its class. If the class has a `covariance(a, b)` accessor, the correlations come from it. The package imports no uncertainty package. The function is called once for the nominal value and the C library gives the full gradient. The result is the nominal value plus the gradient times the deviations, with your operators.

Plain and uncertain calls side by side (the functions `homogeneous_void_fraction`, `homogeneous_density`, `mcadams_viscosity`, `lockhart_martinelli_xtt` and `slip_void_fraction` take plain numbers only). A plain call does not change: it returns the same number, bit for bit.

```r
nominal <- function(x, ...) UseMethod("nominal")
nominal.unc <- function(x, ...) x$nominal
std_dev <- function(x, ...) UseMethod("std_dev")
std_dev.unc <- function(x, ...) x$std_dev
Ops.unc <- function(e1, e2) {
  v <- function(a) if (inherits(a, "unc")) a$nominal else a
  s <- function(a) if (inherits(a, "unc")) a$std_dev else 0
  if (.Generic == "+") return(structure(list(nominal = v(e1) + v(e2), std_dev = sqrt(s(e1)^2 + s(e2)^2)), class = "unc"))
  if (.Generic == "-") return(structure(list(nominal = v(e1) - v(e2), std_dev = sqrt(s(e1)^2 + s(e2)^2)), class = "unc"))
  if (.Generic == "*") return(structure(list(nominal = v(e1) * v(e2),
    std_dev = sqrt((v(e2) * s(e1))^2 + (v(e1) * s(e2))^2)), class = "unc"))
  stop("not supported")
}
water_air <- phases(998.2, 1.204, 0.001002, 1.81e-05)
plain <- zivi_void_fraction(0.01, water_air)
x <- structure(list(nominal = 0.01, std_dev = 0.001), class = "unc")
measured <- zivi_void_fraction(x, water_air)
c(plain = plain, nominal = measured$nominal)
```

An input at a limit of its range gives the result and a warning of the class `fluidtwophase_near_limit`. A jump with no value gives `NA` and the field `unavailable` names the reason. An uncertain element inside a vector gives an error of the class `fluidtwophase_type_error`. A bad `std_dev` gives a `fluidtwophase_error` that names `std_dev`.

## Release notes

### 0.1.1

First R package.

@FOOTER@
