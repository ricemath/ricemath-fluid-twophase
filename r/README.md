# fluidtwophase for R

R wrappers for the two-phase flow functions of this repository. Each R function calls the C
library of `capi/` (header `capi/include/ricemath_fluidtwophase.h`) through `.Call`. The R package
holds no formulas of its own.

## Build and test

1. Build the C library: `cargo build --release -p ricemath-fluid-twophase-capi`.
2. Run `bash tools/gate.sh` (its R step) from the repository root. It copies `r/` to a new folder under
   `target/r/`, installs the package there and runs the tests in `r/tests/testthat/`.
   You need `R`, `Rscript` and the R package `testthat`
   (for example in `$HOME/.local/rlang/bin`).

The install reads two make variables: `RM_CAPI_INCLUDE` (the folder of the header) and
`RM_CAPI_DIR` (the folder of the shared library). Their defaults point into this repository.

## Use

```r
library(fluidtwophase)
p <- phases(rho_liquid = 958.35, rho_gas = 0.5975, mu_liquid = 2.82e-4, mu_gas = 1.227e-5)
homogeneous_void_fraction(0.1, p)
homogeneous_void_fraction(0.1, p, single = TRUE)   # single-precision entry point
```

Every function of the header has an R function with the same name, without the prefix
`rm_fluidtwophase_`. Arguments have the names of the header. Phase properties go in as one
`phases(...)` value. `fluidtwophase_version()` gives the version of the C library.

## Errors

When the C library rejects the input, the R function stops with an R error of class
`fluidtwophase_error`. It holds `status`, `field` and `reason`. The R session goes on. Use
`tryCatch(..., fluidtwophase_error = function(e) e$status)` to read the status.
`fluidtwophase_error_kind(status)` gives the name of the kind. A value of the wrong shape (for
example a phases value that does not have four numbers) is a plain R error.

## Tests

`tests/testthat/test-replay.R` replays every line of the fixture stream of the repository
(made by the Rust example `fixture_results` from `tests/fixtures/`) and compares the result bits,
the status and the field. It also checks the error cases and that the R function table equals the
C function table.

The functions `phases_new` and `error_kind` of the header are not wrapped one by one: each call
checks its phases itself, and `fluidtwophase_error_kind` covers the kind names.
