# Math::RiceMath::FluidTwophase, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/vb/README.md)

This library does calculations for a gas and a liquid that flow together in a pipe. Steam and water in a boiler tube are one example. Air and water in a pipe are another. Engineers must know how much of the pipe the gas fills, how fast each part moves, and how much pressure the flow loses. These numbers decide the size of pumps and pipes. You give the library the density and viscosity of each part and a few facts about the flow. It gives you a number, or an error that names the input that is wrong. For example: 1 percent of the mass of a flow of water and air is air. You ask how much of the pipe cross-section the air fills. The library answers 0.91. So the air fills 91 percent of the pipe, although it is only 1 percent of the mass.

This page is for Perl. The module `Math::RiceMath::FluidTwophase` calls the library through a C library. Each function has its own section below, with its inputs, result, errors and an example.

## Install

The module is on CPAN: [Math::RiceMath::FluidTwophase](https://metacpan.org/pod/Math::RiceMath::FluidTwophase). Install it with `cpanm`. The module does not include the C library. Get the C library first, as shown in the first step below.

```sh
cpanm Math::RiceMath::FluidTwophase
```

1. Get the prebuilt C library. Download the archive for your platform from [the releases page](https://github.com/ricemath/ricemath-fluid-twophase/releases). Unpack it. Then set `RICEMATH_FLUIDTWOPHASE_LIB` to the absolute path of `libricemath_fluid_twophase_capi.so` (Linux) or `libricemath_fluid_twophase_capi.dylib` (macOS). You can also install the library in a system library directory instead.
2. Run `cpanm Math::RiceMath::FluidTwophase`.

To build the module from a checkout instead, follow the steps below.

- **Supported versions:** Perl 5.20 or later, with FFI::Platypus 2.00 or later. Use a Perl with double-precision numbers.
- **Supported platforms:** Linux and macOS. On Windows, set the library path yourself (see below).
- **Tools:** a Rust toolchain (to build the C library), and `Test2::V0` if you want to run the tests.

1. Install FFI::Platypus 2.00 or later with your usual Perl package manager.
2. From the repository root, build the shared C library, then run the example:

```sh
cargo build --release -p ricemath-fluid-twophase-capi
perl -I perl/lib perl/examples/example.pl
```

3. Import the functions that you need. Nothing is exported by default:

```perl
use Math::RiceMath::FluidTwophase qw(homogeneous_void_fraction);
```

The module looks for `target/release/libricemath_fluid_twophase_capi.so` (Linux) or `target/release/libricemath_fluid_twophase_capi.dylib` (macOS) in the checkout. To use another build, set `RICEMATH_FLUID_TWOPHASE_LIB` to the absolute path of the shared library before you import the module. If the file is missing, the import throws `Math::RiceMath::FluidTwophase::Error::LibraryNotFound`.

To install the module into your Perl, with the C library already built:

```sh
cd perl
perl Makefile.PL
make
make install
```

The installed module does not include the C library. After you install it, set `RICEMATH_FLUID_TWOPHASE_LIB`.

## Quick start

This program gets a result. The gas is 1 percent of the mass of the flow. The program asks how much of the pipe the gas fills.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(homogeneous_void_fraction);
my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
printf "void fraction: %.6f\n", homogeneous_void_fraction( 0.01, $phases );
```

```text
void fraction: 0.909918
```

This program shows an error. The quality `-0.1` is not valid, so the call throws an exception. The program catches it with `eval`.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(homogeneous_void_fraction);
my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
my $ok = eval { homogeneous_void_fraction( -0.1, $phases ); 1 };
if ( !$ok ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::FluidTwophase::Error');
    printf "caught %s: field=%s position=%d\n", $error->kind_name, $error->field, $error->position;
}
```

```text
caught invalid_input: field=x position=0
```

## Functions

| Function | Result |
| --- | --- |
| [`phases_new`](#phases_new) | Checked phase properties as a hash reference |

Every function is also in a single-precision form with the suffix `_f32`. Pass the arguments by position, in the order of the table. Each name links to its section.

| Function | Arguments |
|---|---|
| [`slip_void_fraction`](#slip_void_fraction) | x, phases, slip |
| [`homogeneous_void_fraction`](#homogeneous_void_fraction) | x, phases |
| [`homogeneous_density`](#homogeneous_density) | x, phases |
| [`mcadams_viscosity`](#mcadams_viscosity) | x, phases |
| [`lockhart_martinelli_xtt`](#lockhart_martinelli_xtt) | x, phases |
| [`martinelli_parameter`](#martinelli_parameter) | dp_liquid, dp_gas |
| [`chisholm_liquid_multiplier`](#chisholm_liquid_multiplier) | martinelli, c |
| [`chisholm_gas_multiplier`](#chisholm_gas_multiplier) | martinelli, c |
| [`lockhart_martinelli_gradient`](#lockhart_martinelli_gradient) | dp_liquid, dp_gas, c |
| [`chisholm_b_coefficient`](#chisholm_b_coefficient) | gamma, mass_flux |
| [`chisholm_b_multiplier`](#chisholm_b_multiplier) | x, dp_liquid_only, dp_gas_only, mass_flux |
| [`chisholm_b_gradient`](#chisholm_b_gradient) | x, dp_liquid_only, dp_gas_only, mass_flux |
| [`drift_flux_quality`](#drift_flux_quality) | alpha, phases, mass_flux, c0, drift_velocity |
| [`total_superficial_velocity`](#total_superficial_velocity) | x, phases, mass_flux |
| [`superficial_gas_velocity`](#superficial_gas_velocity) | x, phases, mass_flux |
| [`superficial_liquid_velocity`](#superficial_liquid_velocity) | x, phases, mass_flux |
| [`equilibrium_quality`](#equilibrium_quality) | enthalpy, h_liquid, h_gas |
| [`slip_quality`](#slip_quality) | alpha, phases, slip |
| [`slip_ratio`](#slip_ratio) | x, alpha, phases |
| [`friedel_multiplier`](#friedel_multiplier) | x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g |
| [`two_phase_froude_number`](#two_phase_froude_number) | mass_flux, density, diameter, g |
| [`two_phase_weber_number`](#two_phase_weber_number) | mass_flux, density, diameter, sigma |
| [`friction_gradient`](#friction_gradient) | darcy_f, mass_flux, diameter, density |
| [`muller_steinhagen_heck_gradient`](#muller_steinhagen_heck_gradient) | x, dp_liquid_only, dp_gas_only |
| [`gronnerud_multiplier`](#gronnerud_multiplier) | x, phases, mass_flux, diameter, g |
| [`gronnerud_gradient`](#gronnerud_gradient) | x, phases, dp_liquid_only, mass_flux, diameter, g |
| [`void_weighted_density`](#void_weighted_density) | alpha, phases |
| [`momentum_density`](#momentum_density) | x, alpha, phases |
| [`acceleration_pressure_change`](#acceleration_pressure_change) | mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out |
| [`homogeneous_acceleration_pressure_change`](#homogeneous_acceleration_pressure_change) | mass_flux, x_in, phases_in, x_out, phases_out |
| [`hydrostatic_gradient`](#hydrostatic_gradient) | alpha, phases, g, sin_angle |
| [`gas_velocity`](#gas_velocity) | x, alpha, phases, mass_flux |
| [`liquid_velocity`](#liquid_velocity) | x, alpha, phases, mass_flux |
| [`drift_flux_void_fraction`](#drift_flux_void_fraction) | x, phases, mass_flux, c0, drift_velocity |
| [`rouhani_axelsson_void_fraction`](#rouhani_axelsson_void_fraction) | x, phases, sigma, mass_flux, g |
| [`gregory_scott_void_fraction`](#gregory_scott_void_fraction) | x, phases |
| [`nicklin_wilkes_davidson_void_fraction`](#nicklin_wilkes_davidson_void_fraction) | x, phases, mass_flux, diameter, g |
| [`dix_void_fraction`](#dix_void_fraction) | x, phases, sigma, mass_flux, g |
| [`rouhani_axelsson_2_void_fraction`](#rouhani_axelsson_2_void_fraction) | x, phases, sigma, mass_flux, diameter, g |
| [`zivi_void_fraction`](#zivi_void_fraction) | x, phases |
| [`chisholm_void_fraction`](#chisholm_void_fraction) | x, phases |
| [`smith_void_fraction`](#smith_void_fraction) | x, phases |
| [`armand_void_fraction`](#armand_void_fraction) | x, phases |
| [`lockhart_martinelli_void_fraction`](#lockhart_martinelli_void_fraction) | x, phases |
| [`fauske_void_fraction`](#fauske_void_fraction) | x, phases |
| [`huq_loth_void_fraction`](#huq_loth_void_fraction) | x, phases |
| [`baroczy_void_fraction`](#baroczy_void_fraction) | x, phases |

### The phases hash

Many functions take `phases`. It is a hash reference with all four keys: `rho_liquid` and `rho_gas` (densities, kg/m³), and `mu_liquid` and `mu_gas` (dynamic viscosities, Pa s). Each value must be finite and more than 0. The gas density must be less than the liquid density. The gas viscosity must not be more than the liquid viscosity. The functions `acceleration_pressure_change` and `homogeneous_acceleration_pressure_change` take two such hashes, `phases_in` and `phases_out`.

Use one consistent unit system. The examples use SI units. These values have no unit: `x` (the gas share of the mass flow), `alpha` (the gas share of the cross-section), `slip` (the gas speed divided by the liquid speed), friction factors, `martinelli`, `gamma`, `c`, `c0` and `sin_angle`. `mass_flux` is in kg/(m² s). `diameter` is in m. `sigma` is in N/m. `g` is in m/s². `density` is in kg/m³. `drift_velocity` is in m/s. The `dp_*` values are in Pa/m. Enthalpies are in J/kg. Chisholm `c` is 20 (turbulent liquid, turbulent gas), 12 (viscous liquid, turbulent gas), 10 (turbulent liquid, viscous gas) or 5 (viscous liquid, viscous gas). Smith uses the constant 0.4 inside.

The functions do not check the published range of each correlation. Outside that range, the result is an extrapolation. `slip_ratio` needs `x` and `alpha` strictly between 0 and 1. `momentum_density`, `gas_velocity` and `liquid_velocity` need `alpha` strictly between 0 and 1. `equilibrium_quality` can give a value outside 0 to 1.

| [`thom_void_fraction`](#thom_void_fraction) | `thom_void_fraction(x, gamma)` |
| [`thom_boiling_superheat`](#thom_boiling_superheat) | `thom_boiling_superheat(heat_flux, pressure)` |
| [`cooper_pool_boiling_htc`](#cooper_pool_boiling_htc) | `cooper_pool_boiling_htc(p_r, roughness_um, molar_mass, heat_flux)` |
| [`chen_enhancement_factor`](#chen_enhancement_factor) | `chen_enhancement_factor(x_tt)` |
| [`chen_suppression_factor`](#chen_suppression_factor) | `chen_suppression_factor(re_tp)` |
| [`nusselt_vertical_condensation_htc`](#nusselt_vertical_condensation_htc) | `nusselt_vertical_condensation_htc(rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t)` |
| [`shah_condensation_htc`](#shah_condensation_htc) | `shah_condensation_htc(h_liquid, x, p_r)` |
| [`critical_pressure_ratio_leung`](#critical_pressure_ratio_leung) | `critical_pressure_ratio_leung(w)` |
| [`critical_mass_flux_leung`](#critical_mass_flux_leung) | `critical_mass_flux_leung(w, p0, rho0)` |
| [`critical_slip_ratio_fauske`](#critical_slip_ratio_fauske) | `critical_slip_ratio_fauske(rho_liquid, rho_gas)` |
| [`critical_slip_ratio_moody`](#critical_slip_ratio_moody) | `critical_slip_ratio_moody(rho_liquid, rho_gas)` |
| [`fitting_multiplier_homogeneous`](#fitting_multiplier_homogeneous) | `fitting_multiplier_homogeneous(x, rho_liquid, rho_gas)` |
| [`fitting_multiplier_chisholm`](#fitting_multiplier_chisholm) | `fitting_multiplier_chisholm(x, rho_liquid, rho_gas, b)` |

### `slip_void_fraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

- **Call:** `Math::RiceMath::FluidTwophase::slip_void_fraction(x, phases, slip)`. The `slip_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `slip` | number | none | the slip ratio | More than 0. |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`, with the name of the first bad input). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(slip_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", slip_void_fraction(0.1, $phases, 2);
  ```

  ```text
  0.982318
  ```

- **Method:** It balances the mass flow of each phase with the area that each phase fills.

### `homogeneous_void_fraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

- **Call:** `Math::RiceMath::FluidTwophase::homogeneous_void_fraction(x, phases)`. The `homogeneous_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(homogeneous_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", homogeneous_void_fraction(0.1, $phases);
  ```

  ```text
  0.991080
  ```

- **Method:** It is the slip formula with a slip ratio of 1.

### `homogeneous_density`

- **In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

- **Call:** `Math::RiceMath::FluidTwophase::homogeneous_density(x, phases)`. The `homogeneous_density_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The mixture density, in the density unit of `phases` (for example kg/m³).
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(homogeneous_density);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", homogeneous_density(0.1, $phases);
  ```

  ```text
  9.910803
  ```

- **Method:** It adds the volume of the gas and the volume of the liquid for one kilogram of mixture.

### `mcadams_viscosity`

- **In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

- **Call:** `Math::RiceMath::FluidTwophase::mcadams_viscosity(x, phases)`. The `mcadams_viscosity_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(mcadams_viscosity);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", mcadams_viscosity(0.1, $phases);
  ```

  ```text
  0.000155
  ```

- **Method:** It uses the average of McAdams, which weights the viscosities by the mass shares.

### `lockhart_martinelli_xtt`

- **In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

- **Call:** `Math::RiceMath::FluidTwophase::lockhart_martinelli_xtt(x, phases)`. The `lockhart_martinelli_xtt_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | More than 0 and not more than 1. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The Lockhart-Martinelli parameter `Xtt`, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The quality is 0, or the result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(lockhart_martinelli_xtt);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", lockhart_martinelli_xtt(0.1, $phases);
  ```

  ```text
  0.341422
  ```

- **Method:** It uses the power-law form of Lockhart and Martinelli for turbulent liquid and turbulent gas.


### `martinelli_parameter`

- **In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

- **Call:** `Math::RiceMath::FluidTwophase::martinelli_parameter(dp_liquid, dp_gas)`. The `martinelli_parameter_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp_liquid` | number | Pa/m | the friction pressure gradient of the liquid alone | 0 or more. |
  | `dp_gas` | number | the same unit | the friction pressure gradient of the gas alone | More than 0. |

- **Result:** A Perl number. The Martinelli parameter, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(martinelli_parameter);
  printf "%.6f\n", martinelli_parameter(100, 200);
  ```

  ```text
  0.707107
  ```

- **Method:** It divides the square root of the liquid gradient by the square root of the gas gradient.

### `chisholm_liquid_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

- **Call:** `Math::RiceMath::FluidTwophase::chisholm_liquid_multiplier(martinelli, c)`. The `chisholm_liquid_multiplier_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `martinelli` | number | none | the Martinelli parameter | More than 0. |
  | `c` | number | none | the Chisholm constant | 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5). |

- **Result:** A Perl number. The liquid multiplier, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(chisholm_liquid_multiplier);
  printf "%.6f\n", chisholm_liquid_multiplier(1.5, 20);
  ```

  ```text
  14.777778
  ```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `chisholm_gas_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

- **Call:** `Math::RiceMath::FluidTwophase::chisholm_gas_multiplier(martinelli, c)`. The `chisholm_gas_multiplier_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `martinelli` | number | none | the Martinelli parameter | 0 or more. |
  | `c` | number | none | the Chisholm constant | 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`. |

- **Result:** A Perl number. The gas multiplier, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(chisholm_gas_multiplier);
  printf "%.6f\n", chisholm_gas_multiplier(1.5, 20);
  ```

  ```text
  33.250000
  ```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `lockhart_martinelli_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

- **Call:** `Math::RiceMath::FluidTwophase::lockhart_martinelli_gradient(dp_liquid, dp_gas, c)`. The `lockhart_martinelli_gradient_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp_liquid` | number | Pa/m | the friction pressure gradient of the liquid alone | 0 or more. |
  | `dp_gas` | number | the same unit | the friction pressure gradient of the gas alone | 0 or more. |
  | `c` | number | none | the Chisholm constant | 0 or more. |

- **Result:** A Perl number. The two-phase friction pressure gradient, in the unit of the inputs.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(lockhart_martinelli_gradient);
  printf "%.6f\n", lockhart_martinelli_gradient(100, 200, 20);
  ```

  ```text
  3128.427125
  ```

- **Method:** It uses the Lockhart-Martinelli method with the constant of Chisholm.

### `chisholm_b_coefficient`

- **In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

- **Call:** `Math::RiceMath::FluidTwophase::chisholm_b_coefficient(gamma, mass_flux)`. The `chisholm_b_coefficient_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the square root of the gas-only gradient divided by the square root of the liquid-only gradient | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |

- **Result:** A Perl number. The coefficient B, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(chisholm_b_coefficient);
  printf "%.6f\n", chisholm_b_coefficient(5, 100);
  ```

  ```text
  4.800000
  ```

- **Method:** It picks a formula from ranges of `gamma` and of the mass flux.

### `chisholm_b_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

- **Call:** `Math::RiceMath::FluidTwophase::chisholm_b_multiplier(x, dp_liquid_only, dp_gas_only, mass_flux)`. The `chisholm_b_multiplier_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `dp_liquid_only` | number | Pa/m | the friction pressure gradient when all the flow is liquid | More than 0. |
  | `dp_gas_only` | number | the same unit | the friction pressure gradient when all the flow is gas | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |

- **Result:** A Perl number. The multiplier, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(chisholm_b_multiplier);
  printf "%.6f\n", chisholm_b_multiplier(0.1, 100, 200, 100);
  ```

  ```text
  1.601501
  ```

- **Method:** It uses the B method of Chisholm with an exponent of 0.25.

### `chisholm_b_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

- **Call:** `Math::RiceMath::FluidTwophase::chisholm_b_gradient(x, dp_liquid_only, dp_gas_only, mass_flux)`. The `chisholm_b_gradient_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `dp_liquid_only` | number | Pa/m | the friction pressure gradient when all the flow is liquid | More than 0. |
  | `dp_gas_only` | number | the same unit | the friction pressure gradient when all the flow is gas | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |

- **Result:** A Perl number. The two-phase friction pressure gradient, in the unit of the inputs.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(chisholm_b_gradient);
  printf "%.6f\n", chisholm_b_gradient(0.1, 100, 200, 100);
  ```

  ```text
  160.150126
  ```

- **Method:** It multiplies the liquid-only gradient by the Chisholm B multiplier.

### `drift_flux_quality`

- **In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

- **Call:** `Math::RiceMath::FluidTwophase::drift_flux_quality(alpha, phases, mass_flux, c0, drift_velocity)`. The `drift_flux_quality_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | none | the void fraction | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `c0` | number | none | the distribution parameter | 1 or more. |
  | `drift_velocity` | number | m/s | the speed at which the gas rises through the liquid | 0 or more. |

- **Result:** A Perl number. The quality, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). No quality gives that void fraction, or the quality would be more than 1 (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(drift_flux_quality);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", drift_flux_quality(0.5, $phases, 100, 1.2, 0.2);
  ```

  ```text
  0.003994
  ```

- **Method:** It solves the drift-flux relation for the quality.


### `total_superficial_velocity`

- **In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

- **Call:** `Math::RiceMath::FluidTwophase::total_superficial_velocity(x, phases, mass_flux)`. The `total_superficial_velocity_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** A Perl number. The total superficial velocity, in m/s.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(total_superficial_velocity);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", total_superficial_velocity(0.1, $phases, 100);
  ```

  ```text
  10.090000
  ```

- **Method:** It adds the two superficial velocities.

### `superficial_gas_velocity`

- **In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `Math::RiceMath::FluidTwophase::superficial_gas_velocity(x, phases, mass_flux)`. The `superficial_gas_velocity_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** A Perl number. The superficial gas velocity, in m/s.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(superficial_gas_velocity);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", superficial_gas_velocity(0.1, $phases, 100);
  ```

  ```text
  10.000000
  ```

- **Method:** It divides the gas mass flux by the gas density.

### `superficial_liquid_velocity`

- **In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `Math::RiceMath::FluidTwophase::superficial_liquid_velocity(x, phases, mass_flux)`. The `superficial_liquid_velocity_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** A Perl number. The superficial liquid velocity, in m/s.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(superficial_liquid_velocity);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", superficial_liquid_velocity(0.1, $phases, 100);
  ```

  ```text
  0.090000
  ```

- **Method:** It divides the liquid mass flux by the liquid density.

### `equilibrium_quality`

- **In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

- **Call:** `Math::RiceMath::FluidTwophase::equilibrium_quality(enthalpy, h_liquid, h_gas)`. The `equilibrium_quality_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `enthalpy` | number | J/kg | the enthalpy of the mixture | Any finite number. |
  | `h_liquid` | number | J/kg | the enthalpy of the liquid | Any finite number. |
  | `h_gas` | number | J/kg | the enthalpy of the gas | It must be more than `h_liquid`. |

- **Result:** A Perl number. The quality, no unit. It is not limited to the range 0 to 1.
- **Errors:** An input is not finite (`InvalidInput`). `h_gas` is not more than `h_liquid`, or the result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(equilibrium_quality);
  printf "%.6f\n", equilibrium_quality(1500000.0, 1000000.0, 2500000.0);
  ```

  ```text
  0.333333
  ```

- **Method:** It places the enthalpy between the liquid value and the gas value.

### `slip_quality`

- **In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

- **Call:** `Math::RiceMath::FluidTwophase::slip_quality(alpha, phases, slip)`. The `slip_quality_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | none | the void fraction | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `slip` | number | none | the slip ratio | More than 0. |

- **Result:** A Perl number. The quality, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(slip_quality);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", slip_quality(0.5, $phases, 2);
  ```

  ```text
  0.001996
  ```

- **Method:** It solves the slip formula for the quality.

### `slip_ratio`

- **In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

- **Call:** `Math::RiceMath::FluidTwophase::slip_ratio(x, alpha, phases)`. The `slip_ratio_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | More than 0 and less than 1. |
  | `alpha` | number | none | the void fraction | More than 0 and less than 1. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The slip ratio, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(slip_ratio);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", slip_ratio(0.1, 0.5, $phases);
  ```

  ```text
  111.111111
  ```

- **Method:** It compares the mass flows and the areas of the two phases.


### `friedel_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

- **Call:** `Math::RiceMath::FluidTwophase::friedel_multiplier(x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g)`. The `friedel_multiplier_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `sigma` | number | N/m | the surface tension of the liquid | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `f_liquid_only` | number | none | the friction factor when all the flow is liquid | More than 0. |
  | `f_gas_only` | number | none | the friction factor when all the flow is gas | More than 0. Use the same type of factor (Darcy or Fanning) as for the liquid. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |

- **Result:** A Perl number. The multiplier, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(friedel_multiplier);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", friedel_multiplier(0.1, $phases, 0.07, 100, 0.05, 0.02, 0.03, 9.81);
  ```

  ```text
  96.902743
  ```

- **Method:** It uses the correlation of Friedel.

### `two_phase_froude_number`

- **In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

- **Call:** `Math::RiceMath::FluidTwophase::two_phase_froude_number(mass_flux, density, diameter, g)`. The `two_phase_froude_number_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |
  | `density` | number | kg/m³ | the density of the mixture | More than 0. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |

- **Result:** A Perl number. The Froude number, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(two_phase_froude_number);
  printf "%.6f\n", two_phase_froude_number(100, 500, 0.05, 9.81);
  ```

  ```text
  0.081549
  ```

- **Method:** It divides the square of the mass flux by gravity, diameter and the square of the density.

### `two_phase_weber_number`

- **In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

- **Call:** `Math::RiceMath::FluidTwophase::two_phase_weber_number(mass_flux, density, diameter, sigma)`. The `two_phase_weber_number_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |
  | `density` | number | kg/m³ | the density of the mixture | More than 0. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `sigma` | number | N/m | the surface tension of the liquid | More than 0. |

- **Result:** A Perl number. The Weber number, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(two_phase_weber_number);
  printf "%.6f\n", two_phase_weber_number(100, 500, 0.05, 0.07);
  ```

  ```text
  14.285714
  ```

- **Method:** It divides the square of the mass flux times the diameter by surface tension and density.

### `friction_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

- **Call:** `Math::RiceMath::FluidTwophase::friction_gradient(darcy_f, mass_flux, diameter, density)`. The `friction_gradient_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `darcy_f` | number | none | the Darcy friction factor | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the mass flow for each unit of pipe cross-section | 0 or more. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `density` | number | kg/m³ | the density of the fluid | More than 0. |

- **Result:** A Perl number. The friction pressure gradient, in Pa/m.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(friction_gradient);
  printf "%.6f\n", friction_gradient(0.02, 100, 0.05, 500);
  ```

  ```text
  4.000000
  ```

- **Method:** It uses the Darcy-Weisbach equation.

### `muller_steinhagen_heck_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

- **Call:** `Math::RiceMath::FluidTwophase::muller_steinhagen_heck_gradient(x, dp_liquid_only, dp_gas_only)`. The `muller_steinhagen_heck_gradient_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `dp_liquid_only` | number | Pa/m | the friction pressure gradient when all the flow is liquid | 0 or more. |
  | `dp_gas_only` | number | the same unit | the friction pressure gradient when all the flow is gas | 0 or more. |

- **Result:** A Perl number. The two-phase friction pressure gradient, in the unit of the inputs.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(muller_steinhagen_heck_gradient);
  printf "%.6f\n", muller_steinhagen_heck_gradient(0.1, 100, 200);
  ```

  ```text
  116.058726
  ```

- **Method:** It uses the interpolation of Muller-Steinhagen and Heck.

### `gronnerud_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

- **Call:** `Math::RiceMath::FluidTwophase::gronnerud_multiplier(x, phases, mass_flux, diameter, g)`. The `gronnerud_multiplier_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |

- **Result:** A Perl number. The multiplier, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(gronnerud_multiplier);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", gronnerud_multiplier(0.1, $phases, 100, 0.05, 9.81);
  ```

  ```text
  24.539058
  ```

- **Method:** It uses the correlation of Gronnerud. The function does not check the range of the source data.

### `gronnerud_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

- **Call:** `Math::RiceMath::FluidTwophase::gronnerud_gradient(x, phases, dp_liquid_only, mass_flux, diameter, g)`. The `gronnerud_gradient_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `dp_liquid_only` | number | Pa/m | the friction pressure gradient when all the flow is liquid | 0 or more. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |

- **Result:** A Perl number. The two-phase friction pressure gradient, in the unit of `dp_liquid_only`.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(gronnerud_gradient);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", gronnerud_gradient(0.1, $phases, 100, 100, 0.05, 9.81);
  ```

  ```text
  2453.905850
  ```

- **Method:** It multiplies the liquid-only gradient by the Gronnerud multiplier.


### `void_weighted_density`

- **In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

- **Call:** `Math::RiceMath::FluidTwophase::void_weighted_density(alpha, phases)`. The `void_weighted_density_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | none | the void fraction | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The density, in the density unit of `phases`.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(void_weighted_density);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", void_weighted_density(0.5, $phases);
  ```

  ```text
  500.500000
  ```

- **Method:** It weights the two densities by the area share of each phase.

### `momentum_density`

- **In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

- **Call:** `Math::RiceMath::FluidTwophase::momentum_density(x, alpha, phases)`. The `momentum_density_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `alpha` | number | none | the void fraction | More than 0 and less than 1. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The density, in the density unit of `phases`.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(momentum_density);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", momentum_density(0.1, 0.5, $phases);
  ```

  ```text
  46.253469
  ```

- **Method:** It uses the momentum balance of the separated-flow model.

### `acceleration_pressure_change`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

- **Call:** `Math::RiceMath::FluidTwophase::acceleration_pressure_change(mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out)`. The `acceleration_pressure_change_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `x_in` | number | none | the quality at the inlet | From 0 to 1, both included. |
  | `alpha_in` | number | none | the void fraction at the inlet | More than 0 and less than 1. |
  | `phases_in` | hash reference | kg/m³ and Pa s | the phase properties at the inlet | All four keys. See [The phases hash](#the-phases-hash). |
  | `x_out` | number | none | the quality at the outlet | From 0 to 1, both included. |
  | `alpha_out` | number | none | the void fraction at the outlet | More than 0 and less than 1. |
  | `phases_out` | hash reference | kg/m³ and Pa s | the phase properties at the outlet | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The pressure change, in Pa.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(acceleration_pressure_change);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", acceleration_pressure_change(100, 0.1, 0.4, $phases, 0.3, 0.6, $phases);
  ```

  ```text
  1248.750000
  ```

- **Method:** It takes the change of the momentum flux between the outlet and the inlet.

### `homogeneous_acceleration_pressure_change`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

- **Call:** `Math::RiceMath::FluidTwophase::homogeneous_acceleration_pressure_change(mass_flux, x_in, phases_in, x_out, phases_out)`. The `homogeneous_acceleration_pressure_change_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `x_in` | number | none | the quality at the inlet | From 0 to 1, both included. |
  | `phases_in` | hash reference | kg/m³ and Pa s | the phase properties at the inlet | All four keys. See [The phases hash](#the-phases-hash). |
  | `x_out` | number | none | the quality at the outlet | From 0 to 1, both included. |
  | `phases_out` | hash reference | kg/m³ and Pa s | the phase properties at the outlet | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The pressure change, in Pa.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(homogeneous_acceleration_pressure_change);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", homogeneous_acceleration_pressure_change(100, 0.1, $phases, 0.3, $phases);
  ```

  ```text
  1998.000000
  ```

- **Method:** It takes the change of the momentum flux with the homogeneous density.

### `hydrostatic_gradient`

- **In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

- **Call:** `Math::RiceMath::FluidTwophase::hydrostatic_gradient(alpha, phases, g, sin_angle)`. The `hydrostatic_gradient_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | none | the void fraction | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |
  | `sin_angle` | number | none | the sine of the angle of the pipe above horizontal | From -1 (straight down) to 1 (straight up). |

- **Result:** A Perl number. The pressure gradient, in Pa/m.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(hydrostatic_gradient);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", hydrostatic_gradient(0.5, $phases, 9.81, 1);
  ```

  ```text
  4909.905000
  ```

- **Method:** It multiplies the mixture density by gravity and by the sine of the angle.

### `gas_velocity`

- **In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

- **Call:** `Math::RiceMath::FluidTwophase::gas_velocity(x, alpha, phases, mass_flux)`. The `gas_velocity_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `alpha` | number | none | the void fraction | More than 0 and less than 1. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** A Perl number. The gas speed, in m/s.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(gas_velocity);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", gas_velocity(0.1, 0.5, $phases, 100);
  ```

  ```text
  20.000000
  ```

- **Method:** It divides the gas mass flux by the gas density and by the area share of the gas.

### `liquid_velocity`

- **In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

- **Call:** `Math::RiceMath::FluidTwophase::liquid_velocity(x, alpha, phases, mass_flux)`. The `liquid_velocity_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `alpha` | number | none | the void fraction | More than 0 and less than 1. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** A Perl number. The liquid speed, in m/s.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(liquid_velocity);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", liquid_velocity(0.1, 0.5, $phases, 100);
  ```

  ```text
  0.180000
  ```

- **Method:** It divides the liquid mass flux by the liquid density and by the area share of the liquid.

### `drift_flux_void_fraction`

- **In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

- **Call:** `Math::RiceMath::FluidTwophase::drift_flux_void_fraction(x, phases, mass_flux, c0, drift_velocity)`. The `drift_flux_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `c0` | number | none | the distribution parameter. It tells how the gas spreads over the cross-section | 1 or more. |
  | `drift_velocity` | number | m/s | the speed at which the gas rises through the liquid | 0 or more. |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(drift_flux_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", drift_flux_void_fraction(0.1, $phases, 100, 1.2, 0.2);
  ```

  ```text
  0.812480
  ```

- **Method:** It uses the drift-flux relation of Zuber and Findlay.

### `rouhani_axelsson_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

- **Call:** `Math::RiceMath::FluidTwophase::rouhani_axelsson_void_fraction(x, phases, sigma, mass_flux, g)`. The `rouhani_axelsson_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `sigma` | number | N/m | the surface tension of the liquid | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0 (9.81 on Earth). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(rouhani_axelsson_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", rouhani_axelsson_void_fraction(0.1, $phases, 0.07, 100, 9.81);
  ```

  ```text
  0.880934
  ```

- **Method:** It uses the drift-flux relation with the spread and the drift speed of Rouhani and Axelsson, in the form of Steiner.

### `gregory_scott_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

- **Call:** `Math::RiceMath::FluidTwophase::gregory_scott_void_fraction(x, phases)`. The `gregory_scott_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(gregory_scott_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", gregory_scott_void_fraction(0.1, $phases);
  ```

  ```text
  0.832841
  ```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.19 and no drift.

### `nicklin_wilkes_davidson_void_fraction`

- **In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

- **Call:** `Math::RiceMath::FluidTwophase::nicklin_wilkes_davidson_void_fraction(x, phases, mass_flux, diameter, g)`. The `nicklin_wilkes_davidson_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(nicklin_wilkes_davidson_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", nicklin_wilkes_davidson_void_fraction(0.1, $phases, 100, 0.05, 9.81);
  ```

  ```text
  0.809512
  ```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.2 and a drift speed that comes from the pipe diameter.

### `dix_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

- **Call:** `Math::RiceMath::FluidTwophase::dix_void_fraction(x, phases, sigma, mass_flux, g)`. The `dix_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `sigma` | number | N/m | the surface tension of the liquid | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(dix_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", dix_void_fraction(0.1, $phases, 0.07, 100, 9.81);
  ```

  ```text
  0.876215
  ```

- **Method:** It uses the drift-flux relation of Dix.

### `rouhani_axelsson_2_void_fraction`

- **In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

- **Call:** `Math::RiceMath::FluidTwophase::rouhani_axelsson_2_void_fraction(x, phases, sigma, mass_flux, diameter, g)`. The `rouhani_axelsson_2_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `sigma` | number | N/m | the surface tension of the liquid | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(rouhani_axelsson_2_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", rouhani_axelsson_2_void_fraction(0.1, $phases, 0.07, 100, 0.05, 9.81);
  ```

  ```text
  0.663644
  ```

- **Method:** It uses the drift-flux relation of Rouhani and Axelsson, form II.

### `zivi_void_fraction`

- **In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

- **Call:** `Math::RiceMath::FluidTwophase::zivi_void_fraction(x, phases)`. The `zivi_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(zivi_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", zivi_void_fraction(0.1, $phases);
  ```

  ```text
  0.917431
  ```

- **Method:** It uses the slip ratio of Zivi, the cube root of the density ratio.

### `chisholm_void_fraction`

- **In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

- **Call:** `Math::RiceMath::FluidTwophase::chisholm_void_fraction(x, phases)`. The `chisholm_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(chisholm_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", chisholm_void_fraction(0.1, $phases);
  ```

  ```text
  0.917091
  ```

- **Method:** It uses the slip ratio of Chisholm, which depends on the quality and the density ratio.

### `smith_void_fraction`

- **In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

- **Call:** `Math::RiceMath::FluidTwophase::smith_void_fraction(x, phases)`. The `smith_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(smith_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", smith_void_fraction(0.1, $phases);
  ```

  ```text
  0.923053
  ```

- **Method:** It uses the slip ratio of Smith, with the constant `SMITH_K` (0.4).

### `armand_void_fraction`

- **In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

- **Call:** `Math::RiceMath::FluidTwophase::armand_void_fraction(x, phases)`. The `armand_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(armand_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", armand_void_fraction(0.1, $phases);
  ```

  ```text
  0.825570
  ```

- **Method:** It multiplies the homogeneous void fraction by 0.833.

### `lockhart_martinelli_void_fraction`

- **In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

- **Call:** `Math::RiceMath::FluidTwophase::lockhart_martinelli_void_fraction(x, phases)`. The `lockhart_martinelli_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number, for example at quality 0 (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(lockhart_martinelli_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", lockhart_martinelli_void_fraction(0.1, $phases);
  ```

  ```text
  0.884521
  ```

- **Method:** It uses a power-law fit of the Lockhart-Martinelli parameter.

### `fauske_void_fraction`

- **In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

- **Call:** `Math::RiceMath::FluidTwophase::fauske_void_fraction(x, phases)`. The `fauske_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(fauske_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", fauske_void_fraction(0.1, $phases);
  ```

  ```text
  0.778449
  ```

- **Method:** It uses the slip ratio of Fauske, the square root of the density ratio.

### `huq_loth_void_fraction`

- **In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

- **Call:** `Math::RiceMath::FluidTwophase::huq_loth_void_fraction(x, phases)`. The `huq_loth_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(huq_loth_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", huq_loth_void_fraction(0.1, $phases);
  ```

  ```text
  0.918143
  ```

- **Method:** It uses the formula of Huq and Loth.

### `baroczy_void_fraction`

- **In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

- **Call:** `Math::RiceMath::FluidTwophase::baroczy_void_fraction(x, phases)`. The `baroczy_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number, for example at quality 0 (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(baroczy_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", baroczy_void_fraction(0.1, $phases);
  ```

  ```text
  0.912283
  ```

- **Method:** It uses the power-law formula of Baroczy.


### `thom_void_fraction`

Estimate void fraction from quality and a supplied Thom factor.
Call `thom_void_fraction(x, gamma)`; `thom_void_fraction_f32` uses the same inputs in f32.
Inputs: x in [0, 1]; gamma > 0; both dimensionless. All inputs must be finite.
Result: A `float`: void fraction, dimensionless.
Errors: `InvalidInput` for an input outside its domain; `NoValue` for a nonfinite result.
Method: Thom analytical form; no pressure table is supplied. Published validity ranges are not checked.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(thom_void_fraction);
printf "%.6g\n", thom_void_fraction(0.5, 1.0);
```

```text
0.5
```

### `thom_boiling_superheat`

Estimate wall superheat for nucleate boiling of water.
Call `thom_boiling_superheat(heat_flux, pressure)`; `thom_boiling_superheat_f32` uses the same inputs in f32.
Inputs: heat_flux >= 0 in W/m²; pressure >= 0 in Pa. All inputs must be finite.
Result: A `float`: wall superheat in K.
Errors: `InvalidInput` for an input outside its domain; `NoValue` for a nonfinite result.
Method: Thom water boiling correlation. Published validity ranges are not checked.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(thom_boiling_superheat);
printf "%.6g\n", thom_boiling_superheat(0.0, 1e6);
```

```text
0
```

### `cooper_pool_boiling_htc`

Estimate the pool boiling heat transfer coefficient.
Call `cooper_pool_boiling_htc(p_r, roughness_um, molar_mass, heat_flux)`; `cooper_pool_boiling_htc_f32` uses the same inputs in f32.
Inputs: 0 < p_r < 1; roughness_um > 0 in micrometres; molar_mass > 0 in g/mol; heat_flux > 0 in W/m². All inputs must be finite.
Result: A `float`: heat transfer coefficient in W/(m² K).
Errors: `InvalidInput` for an input outside its domain; `NoValue` for a nonfinite result.
Method: Cooper pool boiling correlation. Published validity ranges are not checked.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(cooper_pool_boiling_htc);
printf "%.6g\n", cooper_pool_boiling_htc(0.1, 1.0, 18.015, 5e4);
```

```text
13831.1
```

### `chen_enhancement_factor`

Find the convective enhancement factor for Chen boiling.
Call `chen_enhancement_factor(x_tt)`; `chen_enhancement_factor_f32` uses the same inputs in f32.
Inputs: x_tt > 0, dimensionless Martinelli parameter. All inputs must be finite.
Result: A `float`: enhancement factor, dimensionless.
Errors: `InvalidInput` for an input outside its domain; `NoValue` for a nonfinite result.
Method: Chen enhancement factor, equal to one when 1/x_tt <= 0.1. Published validity ranges are not checked.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(chen_enhancement_factor);
printf "%.6g\n", chen_enhancement_factor(25.0);
```

```text
1
```

### `chen_suppression_factor`

Find the suppression factor for Chen boiling.
Call `chen_suppression_factor(re_tp)`; `chen_suppression_factor_f32` uses the same inputs in f32.
Inputs: re_tp >= 0, dimensionless two-phase Reynolds number already scaled by the caller. All inputs must be finite.
Result: A `float`: suppression factor, dimensionless.
Errors: `InvalidInput` for an input outside its domain; `NoValue` for a nonfinite result.
Method: Chen suppression correlation. Published validity ranges are not checked.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(chen_suppression_factor);
printf "%.6g\n", chen_suppression_factor(0.0);
```

```text
1
```

### `nusselt_vertical_condensation_htc`

Estimate heat transfer through a laminar condensate film on a vertical plate.
Call `nusselt_vertical_condensation_htc(rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t)`; `nusselt_vertical_condensation_htc_f32` uses the same inputs in f32.
Inputs: rho_liquid > rho_gas > 0 in kg/m³; mu_liquid > 0 in Pa s; k_liquid > 0 in W/(m K); h_fg > 0 in J/kg; g > 0 in m/s²; length > 0 in m; delta_t > 0 in K. All inputs must be finite.
Result: A `float`: heat transfer coefficient in W/(m² K).
Errors: `InvalidInput` for an input outside its domain; `NoValue` for a nonfinite result.
Method: Nusselt laminar film model; vapour shear and film Reynolds number are not checked. Published validity ranges are not checked.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(nusselt_vertical_condensation_htc);
printf "%.6g\n", nusselt_vertical_condensation_htc(
        958.35, 0.5975, 2.82e-4, 0.679, 2.257e6, 9.80665, 1.0, 10.0
    );
```

```text
6498.44
```

### `shah_condensation_htc`

Estimate the heat transfer coefficient during in-tube condensation.
Call `shah_condensation_htc(h_liquid, x, p_r)`; `shah_condensation_htc_f32` uses the same inputs in f32.
Inputs: h_liquid >= 0 in W/(m² K); x in [0, 1]; 0 < p_r < 1, dimensionless reduced pressure. All inputs must be finite.
Result: A `float`: heat transfer coefficient in W/(m² K).
Errors: `InvalidInput` for an input outside its domain; `NoValue` for a nonfinite result.
Method: Shah condensation correlation. Published validity ranges are not checked.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(shah_condensation_htc);
printf "%.6g\n", shah_condensation_htc(500.0, 0.0, 0.2);
```

```text
500
```

### `critical_pressure_ratio_leung`

Find the critical to stagnation pressure ratio.
Call `critical_pressure_ratio_leung(w)`; `critical_pressure_ratio_leung_f32` uses the same inputs in f32.
Inputs: w > 0, dimensionless omega parameter. All inputs must be finite.
Result: A `float`: pressure ratio, dimensionless.
Errors: `InvalidInput` for an input outside its domain; `NoValue` for a nonfinite result.
Method: Leung omega model, solved by bisection. Published validity ranges are not checked.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(critical_pressure_ratio_leung);
printf "%.6g\n", critical_pressure_ratio_leung(1.0);
```

```text
0.606531
```

### `critical_mass_flux_leung`

Estimate critical mass flux from the omega model.
Call `critical_mass_flux_leung(w, p0, rho0)`; `critical_mass_flux_leung_f32` uses the same inputs in f32.
Inputs: w > 0, dimensionless; p0 > 0 in Pa; rho0 > 0 in kg/m³. All inputs must be finite.
Result: A `float`: mass flux in kg/(m² s).
Errors: `InvalidInput` for an input outside its domain; `NoValue` for a nonfinite result.
Method: Leung omega model using the critical pressure ratio. Published validity ranges are not checked.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(critical_mass_flux_leung);
printf "%.6g\n", critical_mass_flux_leung(1.0, 1e6, 800.0);
```

```text
17155.3
```

### `critical_slip_ratio_fauske`

Estimate critical slip using the square root of the density ratio.
Call `critical_slip_ratio_fauske(rho_liquid, rho_gas)`; `critical_slip_ratio_fauske_f32` uses the same inputs in f32.
Inputs: rho_liquid >= rho_gas > 0, both in kg/m³. All inputs must be finite.
Result: A `float`: slip ratio, dimensionless.
Errors: `InvalidInput` for an input outside its domain; `NoValue` for a nonfinite result.
Method: Fauske density-ratio exponent 1/2. Published validity ranges are not checked.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(critical_slip_ratio_fauske);
printf "%.6g\n", critical_slip_ratio_fauske(1000.0, 10.0);
```

```text
10
```

### `critical_slip_ratio_moody`

Estimate critical slip using the cube root of the density ratio.
Call `critical_slip_ratio_moody(rho_liquid, rho_gas)`; `critical_slip_ratio_moody_f32` uses the same inputs in f32.
Inputs: rho_liquid >= rho_gas > 0, both in kg/m³. All inputs must be finite.
Result: A `float`: slip ratio, dimensionless.
Errors: `InvalidInput` for an input outside its domain; `NoValue` for a nonfinite result.
Method: Moody density-ratio exponent 1/3. Published validity ranges are not checked.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(critical_slip_ratio_moody);
printf "%.6g\n", critical_slip_ratio_moody(1.0, 1.0);
```

```text
1
```

### `fitting_multiplier_homogeneous`

Estimate a two-phase fitting pressure multiplier.
Call `fitting_multiplier_homogeneous(x, rho_liquid, rho_gas)`; `fitting_multiplier_homogeneous_f32` uses the same inputs in f32.
Inputs: x in [0, 1], dimensionless; rho_liquid >= rho_gas > 0 in kg/m³. All inputs must be finite.
Result: A `float`: pressure multiplier, dimensionless.
Errors: `InvalidInput` for an input outside its domain; `NoValue` for a nonfinite result.
Method: Homogeneous fitting model. Published validity ranges are not checked.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(fitting_multiplier_homogeneous);
printf "%.6g\n", fitting_multiplier_homogeneous(0.0, 1000.0, 1.0);
```

```text
1
```

### `fitting_multiplier_chisholm`

Estimate a fitting pressure multiplier with a supplied Chisholm coefficient.
Call `fitting_multiplier_chisholm(x, rho_liquid, rho_gas, b)`; `fitting_multiplier_chisholm_f32` uses the same inputs in f32.
Inputs: x in [0, 1]; rho_liquid >= rho_gas > 0 in kg/m³; b >= 0, dimensionless. All inputs must be finite.
Result: A `float`: pressure multiplier, dimensionless.
Errors: `InvalidInput` for an input outside its domain; `NoValue` for a nonfinite result.
Method: Chisholm B-form fitting model; the caller supplies b. Published validity ranges are not checked.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(fitting_multiplier_chisholm);
printf "%.6g\n", fitting_multiplier_chisholm(1.0, 1000.0, 1.0, 5.0);
```

```text
1000
```

## Uncertain inputs

Plain calls do not change. A call with numbers returns a number, as before. The same function also
accepts a measured input: a hash reference `{ value => ..., std_dev => ... }`. You can mix numbers and
records in argument order. A number is exact (its deviation is 0). Each of the four `phases` values can
be a record too.

Plain call and call with an uncertainty, side by side:

```perl
use Math::RiceMath::FluidTwophase qw(zivi_void_fraction);

# Plain call: returns a number.
my $plain = zivi_void_fraction( 0.3,
    { rho_liquid => 1000, rho_gas => 1.2, mu_liquid => 1e-3, mu_gas => 1e-5 } );
# 0.9743274377599358

# Same call with an uncertainty: returns a hash reference.
my $r = zivi_void_fraction(
    { value => 0.3, std_dev => 0.01 },
    {   rho_liquid => { value => 1000, std_dev => 5 },
        rho_gas    => { value => 1.2,  std_dev => 0.06 },
        mu_liquid  => 1e-3,
        mu_gas     => 1e-5,
    }
);
# $r->{value}     0.9743274377599358 (the bits of the plain call)
# $r->{std_dev}   0.0014563337840676845
# $r->{gradient}  [0.11911181803854418, 0.00001667565452539618, -0.013896378771163485, 0, 0]
```

The result has `value`, `std_dev`, `gradient`, `warnings` and `unavailable`. `gradient` has one partial
derivative for each input in the order of the plain call (the four `phases` values count as four), also
for an exact input. `std_dev` keeps the unit of the value. A temperature deviation is a difference.

**The inputs are independent.** The module treats each record as its own, unrelated measurement:
the variance is the sum of the squares of each gradient entry times its deviation. The module takes no
correlation. A RiceMath `Uncertain` object is refused with an error, because its correlations would be
lost. If two inputs are correlated, use the gradient `g`, the deviations `s` and your correlation
matrix `C`: the variance is the sum over all `i` and `j` of `g[i] * g[j] * s[i] * s[j] * C[i][j]`.

```perl
# rho_liquid and rho_gas (entries 1 and 2) have a correlation of 0.5.
my @s = ( 0.01, 5, 0.06, 0, 0 );
my $variance = 0;
for my $i ( 0 .. 4 ) {
    for my $j ( 0 .. 4 ) {
        my $c = $i == $j ? 1 : ( $i + $j == 3 && $i * $j == 2 ) ? 0.5 : 0;
        $variance += $r->{gradient}[$i] * $r->{gradient}[$j] * $s[$i] * $s[$j] * $c;
    }
}
my $std_dev = sqrt $variance;
# 0.0014322669887818782
```

Errors and notes:

- A negative, infinite or NaN `std_dev` dies with an `InvalidInput` error. The reason names `std_dev`.
- A nominal value out of range dies with the same error as the plain call.
- If the nominal value is valid but its interval of two standard deviations leaves the range, or the
  value is near a formula seam, the full result comes back and `carp` prints `near_limit: input`.
  `warnings` holds `{ kind => 'near_limit', input => ... }`.
- Near a formula seam with a small step (at most 0.01 times the largest deviation of the output),
  the module compares all side combinations and widens `std_dev`. Near a seam with a larger step,
  the function dies with the reason in the error, because no output is left.
- `slip_void_fraction`, `homogeneous_void_fraction`, `homogeneous_density`, `mcadams_viscosity` and
  `lockhart_martinelli_xtt` take numbers only. A record for them dies with an `InvalidInput` error.

### `phases_new`

Import `phases_new` and call
`my $phases = phases_new($rho_liquid, $rho_gas, $mu_liquid, $mu_gas);`.
The result is a hash reference in the same shape as a plain phase argument.
The C constructor checks finite positive properties, gas density below liquid
density, and gas viscosity at most liquid viscosity. Invalid input throws the
usual typed C error with its property field and argument position.
This constructor uses double precision.

## Errors

A failed call throws an object. Its class is under `Math::RiceMath::FluidTwophase::Error::`, and all classes derive from `Math::RiceMath::FluidTwophase::Error`. Catch it with `eval`. Save `$@` at once. Check `ref` and `->isa` before you use the fields. Rethrow an exception that you do not expect. A badly formed `phases` argument (for example a missing key) can cause a plain Perl error before the C call.

| Class (after `Error::`) | Meaning |
|---|---|
| `InvalidInput` | An input is not finite, or it fails a range check. |
| `NoValue` | The inputs are good, but the result has no finite value (for example an overflow, or `lockhart_martinelli_xtt` at quality 0). |
| `NullPointer` | A required C pointer was null. |
| `Panic` | The C library caught an internal panic. |
| `UnknownError` | The status code is not known. |
| `LibraryNotFound` | The shared library file was not found when the module loaded. |

Fields of an error from a call:

- `status`: the full status code.
- `kind`: the low eight bits of `status`.
- `kind_name`: the kind as text, for example `invalid_input`.
- `field`: the name of the bad input. For a value inside a `phases` hash, `position` is the argument and `field` is the key.
- `reason`: a short cause in words.
- `position`: the zero-based index of the argument, or `undef` when no argument is named.
- `expected`, `found`, `index`, `expected_value`, `found_value`: extra detail. Each is `undef` unless the library sets it.
- `message`: readable text. The object also gives this text when you print it.

A `LibraryNotFound` error has a message only. Each call has its own detail record, so the library keeps no error state between calls.

## Number types

- The functions without a suffix calculate in 64-bit floating point (`f64`).
- The `_f32` functions round all real inputs, and the phase values, to 32-bit floating point. They calculate in 32 bits. They widen the result to a Perl number. Expect about 7 decimal digits.
- A Perl number is a 64-bit float in a normal Perl. Use such a Perl, so that the results keep their precision.
- The inputs and results are Perl numbers. No object type is needed.

## Accuracy

The results were compared with an independent high-precision calculation (mpmath at 70 digits) and with independent numpy and `fluids` calculations. The comparison has 3,578 cases for each number type, for the first 31 functions of the report. The report gives each error in units of the machine epsilon times a scale for the case. The largest error is 13.0 for `f64` and 26.3 for `f32`. This is not a percentage. It is not a claim about accuracy against measured data. Read the [validation report](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/validation-report.json).

## Full example

This script is in [perl/examples/example.pl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/perl/examples/example.pl). It calls five functions, one of them in single precision, and it catches an invalid quality. A test runs the script and compares its output with the block after it.

```perl
# Copyright (c) 2026 Kevin J. Rice
package main;
use strict;
use warnings;
use Carp                          qw(croak);
use Math::RiceMath::FluidTwophase qw(
    homogeneous_void_fraction zivi_void_fraction friction_gradient
    hydrostatic_gradient superficial_gas_velocity_f32
);

# Illustrative SI properties: densities in kg/m^3, dynamic viscosities in Pa s.
my $phases  = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
my $quality = 0.01;
printf "homogeneous void fraction: %.6f\n", homogeneous_void_fraction( $quality, $phases );
printf "Zivi void fraction: %.6f\n",        zivi_void_fraction( $quality, $phases );
printf "friction gradient: %.6f Pa/m\n",    friction_gradient( 0.02, 100, 0.05, 1000 );
printf "hydrostatic gradient: %.6f Pa/m\n", hydrostatic_gradient( 0.5, $phases, 9.81, 1 );
printf "superficial gas velocity (f32): %.6f m/s\n",
    superficial_gas_velocity_f32( $quality, $phases, 100 );

my $ok = eval { homogeneous_void_fraction( -0.1, $phases ); 1 };
if ( !$ok ) {
    my $error = $@;
    croak $error
        if !ref $error || !$error->isa('Math::RiceMath::FluidTwophase::Error::InvalidInput');
    printf "caught %s: field=%s position=%d\n", $error->kind_name, $error->field, $error->position;
}
1;
```

<!-- expected output of perl/examples/example.pl -->
```text
homogeneous void fraction: 0.909918
Zivi void fraction: 0.502513
friction gradient: 2.000000 Pa/m
hydrostatic gradient: 4909.905000 Pa/m
superficial gas velocity (f32): 1.000000 m/s
caught invalid_input: field=x position=0
```

Not in this language: homogeneous_void_fraction_batch, homogeneous_density_batch, mcadams_viscosity_batch, slip_void_fraction_batch, batch_kernel (the batch functions are in the Rust library only).

## Release notes

Newest first. These notes list what a Perl user can see. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/CHANGELOG.md).

### Unreleased

- This page now has a section for every function, with plain words, inputs, result, errors and an example.

### 0.1.1 (2026-12-12)

- The Perl module `Math::RiceMath::FluidTwophase` is on CPAN. Install it with `cpanm Math::RiceMath::FluidTwophase`, as shown in [Install](#install). You can also build it from a checkout.
- More functions than in 0.1.0: the correlations of Fauske, Huq and Loth, Baroczy, Gregory and Scott, Nicklin, Wilkes and Davidson, Dix, Rouhani and Axelsson II, the Chisholm B method, Gronnerud, and the acceleration pressure change.

### 0.1.0 (2026-12-08)

- First release of the library (Rust crate, 0.1.0). It has the homogeneous model, void fraction, friction, separated-flow and flow-quantity functions, in `f32` and `f64`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-twophase/issues).

## Technical notes

These notes are for people who work on the binding.


FFI::Platypus calls the existing C library without a Perl XS extension or a
Perl implementation of the correlations. The C library calls the Rust core,
including its input checks and libm arithmetic. Properties remain inputs;
no fluid-property package is required. See [C guide](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) for the C boundary.




Run the project gate from the repository root:

```sh
tools/gate.sh
```

The Perl steps run `perl -Iperl/lib -c` on all Perl files, `podchecker` on the
modules when available, `perlcritic --profile perl/.perlcriticrc` (severity 3),
and `perltidy --profile=perl/.perltidyrc -st` with an unchanged-output check.
Optional tools are used when installed; prove needs FFI::Platypus and Test2::V0.
The gate builds the release C library and generates fixture results before running:

```sh
RICEMATH_FLUID_TWOPHASE_LIB="$PWD/target/release/libricemath_fluid_twophase_capi.so" RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
```

A lint exception must use `## no critic (Policy::Name) -- reason` with a named
policy and a specific reason. Do not use an unrestricted suppression.
`20-docs.t` checks every exported name, the example's exact source and each output
line. `21-dist.t` copies the distribution to a temporary directory outside the
checkout, checks the manifest, and runs `perl Makefile.PL`, `make distcheck` and
`make dist`. It checks for a nonempty tarball, cleans up the temporary copy and
skips with a reason when make is missing. The commands have a 45-second bound.
This is a local packaging check, with no upload.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
