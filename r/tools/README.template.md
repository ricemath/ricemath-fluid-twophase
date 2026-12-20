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

Each function, except `phases`, also takes `single = TRUE`. It then calculates with 32-bit numbers.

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

### `thom_void_fraction`

Estimate void fraction from quality and a supplied Thom factor. Call `thom_void_fraction(x, gamma, single = FALSE)`. Inputs: x in [0, 1]; gamma > 0; both dimensionless. All inputs must be finite. Result: A `float`: void fraction, dimensionless. Use `single = TRUE` for f32. Invalid inputs raise `fluidtwophase_error`; nonfinite results raise `no_value`.

### `thom_boiling_superheat`

Estimate wall superheat for nucleate boiling of water. Call `thom_boiling_superheat(heat_flux, pressure, single = FALSE)`. Inputs: heat_flux >= 0 in W/m²; pressure >= 0 in Pa. All inputs must be finite. Result: A `float`: wall superheat in K. Use `single = TRUE` for f32. Invalid inputs raise `fluidtwophase_error`; nonfinite results raise `no_value`.

### `cooper_pool_boiling_htc`

Estimate the pool boiling heat transfer coefficient. Call `cooper_pool_boiling_htc(p_r, roughness_um, molar_mass, heat_flux, single = FALSE)`. Inputs: 0 < p_r < 1; roughness_um > 0 in micrometres; molar_mass > 0 in g/mol; heat_flux > 0 in W/m². All inputs must be finite. Result: A `float`: heat transfer coefficient in W/(m² K). Use `single = TRUE` for f32. Invalid inputs raise `fluidtwophase_error`; nonfinite results raise `no_value`.

### `chen_enhancement_factor`

Find the convective enhancement factor for Chen boiling. Call `chen_enhancement_factor(x_tt, single = FALSE)`. Inputs: x_tt > 0, dimensionless Martinelli parameter. All inputs must be finite. Result: A `float`: enhancement factor, dimensionless. Use `single = TRUE` for f32. Invalid inputs raise `fluidtwophase_error`; nonfinite results raise `no_value`.

### `chen_suppression_factor`

Find the suppression factor for Chen boiling. Call `chen_suppression_factor(re_tp, single = FALSE)`. Inputs: re_tp >= 0, dimensionless two-phase Reynolds number already scaled by the caller. All inputs must be finite. Result: A `float`: suppression factor, dimensionless. Use `single = TRUE` for f32. Invalid inputs raise `fluidtwophase_error`; nonfinite results raise `no_value`.

### `nusselt_vertical_condensation_htc`

Estimate heat transfer through a laminar condensate film on a vertical plate. Call `nusselt_vertical_condensation_htc(rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t, single = FALSE)`. Inputs: rho_liquid > rho_gas > 0 in kg/m³; mu_liquid > 0 in Pa s; k_liquid > 0 in W/(m K); h_fg > 0 in J/kg; g > 0 in m/s²; length > 0 in m; delta_t > 0 in K. All inputs must be finite. Result: A `float`: heat transfer coefficient in W/(m² K). Use `single = TRUE` for f32. Invalid inputs raise `fluidtwophase_error`; nonfinite results raise `no_value`.

### `shah_condensation_htc`

Estimate the heat transfer coefficient during in-tube condensation. Call `shah_condensation_htc(h_liquid, x, p_r, single = FALSE)`. Inputs: h_liquid >= 0 in W/(m² K); x in [0, 1]; 0 < p_r < 1, dimensionless reduced pressure. All inputs must be finite. Result: A `float`: heat transfer coefficient in W/(m² K). Use `single = TRUE` for f32. Invalid inputs raise `fluidtwophase_error`; nonfinite results raise `no_value`.

### `critical_pressure_ratio_leung`

Find the critical to stagnation pressure ratio. Call `critical_pressure_ratio_leung(w, single = FALSE)`. Inputs: w > 0, dimensionless omega parameter. All inputs must be finite. Result: A `float`: pressure ratio, dimensionless. Use `single = TRUE` for f32. Invalid inputs raise `fluidtwophase_error`; nonfinite results raise `no_value`.

### `critical_mass_flux_leung`

Estimate critical mass flux from the omega model. Call `critical_mass_flux_leung(w, p0, rho0, single = FALSE)`. Inputs: w > 0, dimensionless; p0 > 0 in Pa; rho0 > 0 in kg/m³. All inputs must be finite. Result: A `float`: mass flux in kg/(m² s). Use `single = TRUE` for f32. Invalid inputs raise `fluidtwophase_error`; nonfinite results raise `no_value`.

### `critical_slip_ratio_fauske`

Estimate critical slip using the square root of the density ratio. Call `critical_slip_ratio_fauske(rho_liquid, rho_gas, single = FALSE)`. Inputs: rho_liquid >= rho_gas > 0, both in kg/m³. All inputs must be finite. Result: A `float`: slip ratio, dimensionless. Use `single = TRUE` for f32. Invalid inputs raise `fluidtwophase_error`; nonfinite results raise `no_value`.

### `critical_slip_ratio_moody`

Estimate critical slip using the cube root of the density ratio. Call `critical_slip_ratio_moody(rho_liquid, rho_gas, single = FALSE)`. Inputs: rho_liquid >= rho_gas > 0, both in kg/m³. All inputs must be finite. Result: A `float`: slip ratio, dimensionless. Use `single = TRUE` for f32. Invalid inputs raise `fluidtwophase_error`; nonfinite results raise `no_value`.

### `fitting_multiplier_homogeneous`

Estimate a two-phase fitting pressure multiplier. Call `fitting_multiplier_homogeneous(x, rho_liquid, rho_gas, single = FALSE)`. Inputs: x in [0, 1], dimensionless; rho_liquid >= rho_gas > 0 in kg/m³. All inputs must be finite. Result: A `float`: pressure multiplier, dimensionless. Use `single = TRUE` for f32. Invalid inputs raise `fluidtwophase_error`; nonfinite results raise `no_value`.

### `fitting_multiplier_chisholm`

Estimate a fitting pressure multiplier with a supplied Chisholm coefficient. Call `fitting_multiplier_chisholm(x, rho_liquid, rho_gas, b, single = FALSE)`. Inputs: x in [0, 1]; rho_liquid >= rho_gas > 0 in kg/m³; b >= 0, dimensionless. All inputs must be finite. Result: A `float`: pressure multiplier, dimensionless. Use `single = TRUE` for f32. Invalid inputs raise `fluidtwophase_error`; nonfinite results raise `no_value`.


## Release notes

### 0.1.1

First R package.

@FOOTER@
