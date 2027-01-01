# ricemath-fluid-twophase, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/vb/README.md)

This library does calculations for a gas and a liquid that flow together in a pipe. Steam and water in a boiler tube are one example. Air and water in a pipe are another. Engineers must know how much of the pipe the gas fills, how fast each part moves, and how much pressure the flow loses. These numbers decide the size of pumps and pipes. You give the library the density and viscosity of each part and a few facts about the flow. It gives you a number, or an error that names the input that is wrong. For example: 1 percent of the mass of a flow of water and air is air. You ask how much of the pipe cross-section the air fills. The library answers 0.91. So the air fills 91 percent of the pipe, although it is only 1 percent of the mass.

This page is for C programmers. The library is a static or shared library with a C header. It has no formulas of its own: it calls the Rust crate `ricemath-fluid-twophase`. Each result has the same bits as the Rust result at the same precision. The header also works in C++.

## Install

Build the C library from the repository source:

```sh
cargo build --release -p ricemath-fluid-twophase-capi
```

- Needs: a C99 compiler and a Rust toolchain (version 1.85 or newer).
- Platform: Linux is the tested platform. A bare-metal build for ARM Cortex-M (`thumbv7em-none-eabihf`) is also tested (see Technical notes).
- Output: `target/release/libricemath_fluid_twophase_capi.a` (static) and `target/release/libricemath_fluid_twophase_capi.so` (shared).
- Header: [ricemath_fluidtwophase.h](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/capi/include/ricemath_fluidtwophase.h).

Import line, in your C file:

```c
#include "ricemath_fluidtwophase.h"
```

Compile and link `prog.c` with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_fluid_twophase_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library names itself, not its build folder: on Linux its SONAME is `libricemath_fluid_twophase_capi.so`, and on macOS its install name is `@rpath/libricemath_fluid_twophase_capi.dylib`. A program finds it through the rpath or a standard folder where it is installed, not through the build folder.

## Prebuilt archives

Get the archives from [GitHub Releases](https://github.com/ricemath/ricemath-fluid-twophase/releases).
The workflow builds 10 archives. The normal archive of each target is built for the baseline processor. Use it unless you know the processor level of every machine that runs your program.

| Archive | Target | Level | Archive type |
|---|---|---|---|
| `ricemath-fluid-twophase-capi-<version>-x86_64-unknown-linux-gnu` (normal, recommended) | `x86_64-unknown-linux-gnu` | baseline | `.tar.gz` |
| `ricemath-fluid-twophase-capi-<version>-aarch64-unknown-linux-gnu` (normal, recommended) | `aarch64-unknown-linux-gnu` | baseline | `.tar.gz` |
| `ricemath-fluid-twophase-capi-<version>-x86_64-apple-darwin` (normal, recommended) | `x86_64-apple-darwin` | baseline | `.tar.gz` |
| `ricemath-fluid-twophase-capi-<version>-aarch64-apple-darwin` (normal, recommended) | `aarch64-apple-darwin` | baseline | `.tar.gz` |
| `ricemath-fluid-twophase-capi-<version>-x86_64-pc-windows-msvc` (normal, recommended) | `x86_64-pc-windows-msvc` | baseline | `.zip` |
| `ricemath-fluid-twophase-capi-<version>-aarch64-pc-windows-msvc` (normal, recommended) | `aarch64-pc-windows-msvc` | baseline | `.zip` |
| `ricemath-fluid-twophase-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | `x86_64-unknown-linux-gnu` | `x86-64-v3` | `.tar.gz` |
| `ricemath-fluid-twophase-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | `x86_64-unknown-linux-gnu` | `x86-64-v4` | `.tar.gz` |
| `ricemath-fluid-twophase-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | `x86_64-pc-windows-msvc` | `x86-64-v3` | `.zip` |
| `ricemath-fluid-twophase-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | `x86_64-pc-windows-msvc` | `x86-64-v4` | `.zip` |

The level archives are built with `-C target-cpu=<level> -C target-feature=-fma`, so no fused multiply-add changes a result bit.
Each one is replayed against the baseline results before release. If the build machine has no `x86-64-v4` processor, the archive is built and not run, and the release text says so.

To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end shows `x86-64-v2`, `x86-64-v3` or `x86-64-v4` with `(supported, searched)`.
A program stops with an illegal instruction on a processor below the level of its archive.

The archive name is `ricemath-fluid-twophase-capi-<version>-<target>.tar.gz`, and for a level archive `ricemath-fluid-twophase-capi-<version>-<target>-<level>.tar.gz`.
Windows uses `.zip` in the same way.
Each archive has a folder with the same name, without the archive extension.
The folder has `include/ricemath_fluidtwophase.h`, shared and static libraries in `lib/`, and `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
On Windows, `lib/` also has the DLL import library (`.dll.lib`).

Download `SHA256SUMS.txt` and all 10 archives from the same release into one folder.
Run this command in that folder with a SHA256 tool:

```sh
sha256sum -c SHA256SUMS.txt
```

Each file must show `OK`.
Extract the archive for your target after the check passes.
Use its `include/` and `lib/` folders to compile and link your program.
A Rust toolchain is not needed to use an archive.
Linux GNU archives need a compatible glibc system.
The Linux builds use Ubuntu 24.04.
The macOS builds use macOS 14.
The Windows builds use the MSVC toolchain.

Tag pushes with `v<version>` or `c-v<version>` attach the archives and checksums to a release.
The tag version must match both Rust package versions.
A manual workflow run builds test artifacts only.
It does not create or change a release.

## Quick start

This setup makes the phase properties of water and steam at 1 bar. Every example in the function sections uses it: the example code replaces the comment line.

<!-- example setup -->
```c
#include "ricemath_fluidtwophase.h"
#include <stdio.h>

int main(void) {
    rm_fluidtwophase_phases phases;
    rm_fluidtwophase_phases_new(958.35, 0.5975, 2.82e-4, 1.227e-5, &phases, NULL);
    /* the code of the example goes here */
    return 0;
}
```

A complete program that gets a result:

```c
#include "ricemath_fluidtwophase.h"
#include <stdio.h>

int main(void) {
    rm_fluidtwophase_phases phases;
    rm_fluidtwophase_phases_new(958.35, 0.5975, 2.82e-4, 1.227e-5, &phases, NULL);
    double out;
    if (rm_fluidtwophase_zivi_void_fraction(0.1, &phases, &out, NULL) == 0) {
        printf("%.15g\n", out);
    }
    return 0;
}
```

```text
0.938365521399099
```

A complete program that shows an error. Here the quality `x` is 1.5, which is more than 1:

```c
#include "ricemath_fluidtwophase.h"
#include <stdio.h>

int main(void) {
    rm_fluidtwophase_phases phases;
    rm_fluidtwophase_error_detail detail;
    double out;
    int32_t code;
    rm_fluidtwophase_phases_new(958.35, 0.5975, 2.82e-4, 1.227e-5, &phases, NULL);
    code = rm_fluidtwophase_zivi_void_fraction(1.5, &phases, &out, &detail);
    if (code != 0) {
        printf("status %d, kind %s, argument %d, field %s, reason: %s\n", (int)code,
               rm_fluidtwophase_error_kind_name(code), (int)(code / 256 - 1), detail.field, detail.reason);
    }
    return 0;
}
```

```text
status 257, kind invalid_input, argument 0, field x, reason: outside its interval
```

## Functions

Each function returns an `int32_t` status. 0 means success. Any other value is an error (see Errors). The function writes its result to `*out`, only on success. All functions use one set of units that you choose. This page uses SI units.

- `x` is the gas mass quality, `alpha` the gas volume fraction and `slip` the gas to liquid velocity ratio. They have no unit, as have `martinelli`, `c`, `c0`, the friction factors and `sin_angle`.
- `mass_flux` is in kg/(m² s), `diameter` in m, `sigma` in N/m, `g` in m/s², `density` in kg/m³, `drift_velocity` in m/s, all `dp_*` in Pa/m and all enthalpies in J/kg.
- Each example uses `phases` made by `rm_fluidtwophase_phases_new(958.35, 0.5975, 2.82e-4, 1.227e-5, &phases, NULL)`: water and steam at 1 atm.
- The call `rm_fluidtwophase_<function>` takes `double`. The call `rm_fluidtwophase_<function>_f32` takes `float`.

Memory and pointers:

- You own all memory. The library does not allocate memory and keeps no state.
- `out` must not be null. It must point to writable memory of the right type. On error, `*out` does not change.
- `detail` may be null. If it is not null, it must not overlap another argument.
- A `phases` pointer must not be null. The library checks the phase values again in each call, also for a struct that you filled by hand.
- Strings that the library returns (`rm_fluidtwophase_version` and `rm_fluidtwophase_error_kind_name`) are static. Do not change or free them.
- Calls may run at the same time in several threads, if each call has its own `out` and `detail`.

| Function | Arguments before `out, detail` | Result unit |
|---|---|---|
| [`phases_new`](#phases_new) | rho_liquid, rho_gas, mu_liquid, mu_gas | struct |
| [`homogeneous_void_fraction`](#homogeneous_void_fraction) | x, phases | unitless |
| [`homogeneous_density`](#homogeneous_density) | x, phases | kg/m³ |
| [`mcadams_viscosity`](#mcadams_viscosity) | x, phases | Pa s |
| [`lockhart_martinelli_xtt`](#lockhart_martinelli_xtt) | x, phases | unitless |
| [`slip_void_fraction`](#slip_void_fraction) | x, phases, slip | unitless |
| [`zivi_void_fraction`](#zivi_void_fraction) | x, phases | unitless |
| [`chisholm_void_fraction`](#chisholm_void_fraction) | x, phases | unitless |
| [`smith_void_fraction`](#smith_void_fraction) | x, phases | unitless |
| [`armand_void_fraction`](#armand_void_fraction) | x, phases | unitless |
| [`lockhart_martinelli_void_fraction`](#lockhart_martinelli_void_fraction) | x, phases | unitless |
| [`martinelli_parameter`](#martinelli_parameter) | dp_liquid, dp_gas | unitless |
| [`chisholm_liquid_multiplier`](#chisholm_liquid_multiplier) | martinelli, c | unitless |
| [`chisholm_gas_multiplier`](#chisholm_gas_multiplier) | martinelli, c | unitless |
| [`lockhart_martinelli_gradient`](#lockhart_martinelli_gradient) | dp_liquid, dp_gas, c | Pa/m |
| [`equilibrium_quality`](#equilibrium_quality) | enthalpy, h_liquid, h_gas | unitless |
| [`two_phase_froude_number`](#two_phase_froude_number) | mass_flux, density, diameter, g | unitless |
| [`two_phase_weber_number`](#two_phase_weber_number) | mass_flux, density, diameter, sigma | unitless |
| [`friction_gradient`](#friction_gradient) | darcy_f, mass_flux, diameter, density | Pa/m |
| [`muller_steinhagen_heck_gradient`](#muller_steinhagen_heck_gradient) | x, dp_liquid_only, dp_gas_only | Pa/m |
| [`superficial_gas_velocity`](#superficial_gas_velocity) | x, phases, mass_flux | m/s |
| [`superficial_liquid_velocity`](#superficial_liquid_velocity) | x, phases, mass_flux | m/s |
| [`slip_quality`](#slip_quality) | alpha, phases, slip | unitless |
| [`slip_ratio`](#slip_ratio) | x, alpha, phases | unitless |
| [`friedel_multiplier`](#friedel_multiplier) | x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g | unitless |
| [`void_weighted_density`](#void_weighted_density) | alpha, phases | kg/m³ |
| [`momentum_density`](#momentum_density) | x, alpha, phases | kg/m³ |
| [`hydrostatic_gradient`](#hydrostatic_gradient) | alpha, phases, g, sin_angle | Pa/m (signed) |
| [`gas_velocity`](#gas_velocity) | x, alpha, phases, mass_flux | m/s |
| [`liquid_velocity`](#liquid_velocity) | x, alpha, phases, mass_flux | m/s |
| [`drift_flux_void_fraction`](#drift_flux_void_fraction) | x, phases, mass_flux, c0, drift_velocity | unitless |
| [`rouhani_axelsson_void_fraction`](#rouhani_axelsson_void_fraction) | x, phases, sigma, mass_flux, g | unitless |
| [`chisholm_b_coefficient`](#chisholm_b_coefficient) | gamma, mass_flux | unitless |
| [`chisholm_b_multiplier`](#chisholm_b_multiplier) | x, dp_liquid_only, dp_gas_only, mass_flux | unitless |
| [`chisholm_b_gradient`](#chisholm_b_gradient) | x, dp_liquid_only, dp_gas_only, mass_flux | Pa/m |
| [`drift_flux_quality`](#drift_flux_quality) | alpha, phases, mass_flux, c0, drift_velocity | unitless |
| [`total_superficial_velocity`](#total_superficial_velocity) | x, phases, mass_flux | m/s |
| [`gronnerud_multiplier`](#gronnerud_multiplier) | x, phases, mass_flux, diameter, g | unitless |
| [`gronnerud_gradient`](#gronnerud_gradient) | x, phases, dp_liquid_only, mass_flux, diameter, g | Pa/m |
| [`acceleration_pressure_change`](#acceleration_pressure_change) | mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out | Pa |
| [`homogeneous_acceleration_pressure_change`](#homogeneous_acceleration_pressure_change) | mass_flux, x_in, phases_in, x_out, phases_out | Pa |
| [`gregory_scott_void_fraction`](#gregory_scott_void_fraction) | x, phases | unitless |
| [`nicklin_wilkes_davidson_void_fraction`](#nicklin_wilkes_davidson_void_fraction) | x, phases, mass_flux, diameter, g | unitless |
| [`dix_void_fraction`](#dix_void_fraction) | x, phases, sigma, mass_flux, g | unitless |
| [`rouhani_axelsson_2_void_fraction`](#rouhani_axelsson_2_void_fraction) | x, phases, sigma, mass_flux, diameter, g | unitless |
| [`fauske_void_fraction`](#fauske_void_fraction) | x, phases | unitless |
| [`huq_loth_void_fraction`](#huq_loth_void_fraction) | x, phases | unitless |
| [`baroczy_void_fraction`](#baroczy_void_fraction) | x, phases | unitless |

The functions `rm_fluidtwophase_error_kind`, `rm_fluidtwophase_error_kind_name` and `rm_fluidtwophase_version` have no `out` and no `detail`. They are in the Errors section.

### `phases_new`

- **In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_phases_new(double rho_liquid, double rho_gas, double mu_liquid, double mu_gas, rm_fluidtwophase_phases *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_phases_new_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho_liquid` | `double` | kg/m³ | The density of the liquid | More than 0. |
  | `rho_gas` | `double` | kg/m³ | The density of the gas | More than 0 and less than `rho_liquid`. |
  | `mu_liquid` | `double` | Pa s | The dynamic viscosity of the liquid | More than 0. |
  | `mu_gas` | `double` | Pa s | The dynamic viscosity of the gas | More than 0 and not more than `mu_liquid`. |
  | `out` | `rm_fluidtwophase_phases *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** A `rm_fluidtwophase_phases` struct, written to `*out`. Its fields are `rho_liquid` (kg/m³), `rho_gas` (kg/m³), `mu_liquid` (Pa s) and `mu_gas` (Pa s), all `double`. The function itself returns the status code (`int32_t`, 0 is success).
- **Errors:**
  - Cause: A number is not finite or is 0 or less (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The gas density is not less than the liquid density. The gas viscosity is more than the liquid viscosity.
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  rm_fluidtwophase_phases air_water;
  if (rm_fluidtwophase_phases_new(998.0, 1.2, 1.0e-3, 1.8e-5, &air_water, NULL) == 0) {
      printf("%g %g %g %g\n", air_water.rho_liquid, air_water.rho_gas,
             air_water.mu_liquid, air_water.mu_gas);
  }
  ```

  ```text
  998 1.2 0.001 1.8e-05
  ```

- **Method:** It checks each number and stores it without change.

### `homogeneous_void_fraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_homogeneous_void_fraction(double x, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_homogeneous_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_homogeneous_void_fraction(0.1, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.994420103193071
  ```

- **Method:** It is the slip formula with a slip ratio of 1.

### `homogeneous_density`

- **In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_homogeneous_density(double x, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_homogeneous_density_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The mixture density, in the density unit of `phases` (for example kg/m³).
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_homogeneous_density(0.1, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  5.9416601165786
  ```

- **Method:** It adds the volume of the gas and the volume of the liquid for one kilogram of mixture.

### `mcadams_viscosity`

- **In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_mcadams_viscosity(double x, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_mcadams_viscosity_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_mcadams_viscosity(0.1, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  8.8172158091889e-05
  ```

- **Method:** It uses the average of McAdams, which weights the viscosities by the mass shares.

### `lockhart_martinelli_xtt`

- **In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

- **Call:**

  ```c
  int32_t rm_fluidtwophase_lockhart_martinelli_xtt(double x, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_lockhart_martinelli_xtt_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | More than 0 and not more than 1. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The Lockhart-Martinelli parameter `Xtt`, no unit.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The quality is 0, or the result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_lockhart_martinelli_xtt(0.1, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.246811615256008
  ```

- **Method:** It uses the power-law form of Lockhart and Martinelli for turbulent liquid and turbulent gas.

### `slip_void_fraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_slip_void_fraction(double x, const rm_fluidtwophase_phases *phases, double slip, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_slip_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `slip` | `double` | none | The slip ratio | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`, with the name of the first bad input). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_slip_void_fraction(0.1, &phases, 2.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.988902131347996
  ```

- **Method:** It balances the mass flow of each phase with the area that each phase fills.

### `zivi_void_fraction`

- **In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_zivi_void_fraction(double x, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_zivi_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_zivi_void_fraction(0.1, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.938365521399099
  ```

- **Method:** It uses the slip ratio of Zivi, the cube root of the density ratio.

### `chisholm_void_fraction`

- **In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_chisholm_void_fraction(double x, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_chisholm_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_chisholm_void_fraction(0.1, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.933477537864578
  ```

- **Method:** It uses the slip ratio of Chisholm, which depends on the quality and the density ratio.

### `smith_void_fraction`

- **In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_smith_void_fraction(double x, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_smith_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_smith_void_fraction(0.1, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.93880683504595
  ```

- **Method:** It uses the slip ratio of Smith, with the constant `SMITH_K` (0.4).

### `armand_void_fraction`

- **In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_armand_void_fraction(double x, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_armand_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_armand_void_fraction(0.1, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.828351945959828
  ```

- **Method:** It multiplies the homogeneous void fraction by 0.833.

### `lockhart_martinelli_void_fraction`

- **In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_lockhart_martinelli_void_fraction(double x, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_lockhart_martinelli_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type, for example at quality 0 (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_lockhart_martinelli_void_fraction(0.1, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.906051375244252
  ```

- **Method:** It uses a power-law fit of the Lockhart-Martinelli parameter.

### `martinelli_parameter`

- **In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_martinelli_parameter(double dp_liquid, double dp_gas, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_martinelli_parameter_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp_liquid` | `double` | Pa/m | The friction pressure gradient of the liquid alone | 0 or more. |
  | `dp_gas` | `double` | the same unit | The friction pressure gradient of the gas alone | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The Martinelli parameter, no unit.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_martinelli_parameter(2000.0, 500.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  2
  ```

- **Method:** It divides the square root of the liquid gradient by the square root of the gas gradient.

### `chisholm_liquid_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_chisholm_liquid_multiplier(double martinelli, double c, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_chisholm_liquid_multiplier_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `martinelli` | `double` | none | The Martinelli parameter | More than 0. |
  | `c` | `double` | none | The Chisholm constant | 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5). |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The liquid multiplier, no unit.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_chisholm_liquid_multiplier(0.5, 20.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  45
  ```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `chisholm_gas_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_chisholm_gas_multiplier(double martinelli, double c, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_chisholm_gas_multiplier_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `martinelli` | `double` | none | The Martinelli parameter | 0 or more. |
  | `c` | `double` | none | The Chisholm constant | 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The gas multiplier, no unit.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_chisholm_gas_multiplier(0.5, 20.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  11.25
  ```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `lockhart_martinelli_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_lockhart_martinelli_gradient(double dp_liquid, double dp_gas, double c, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_lockhart_martinelli_gradient_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp_liquid` | `double` | Pa/m | The friction pressure gradient of the liquid alone | 0 or more. |
  | `dp_gas` | `double` | the same unit | The friction pressure gradient of the gas alone | 0 or more. |
  | `c` | `double` | none | The Chisholm constant | 0 or more. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The two-phase friction pressure gradient, in the unit of the inputs.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_lockhart_martinelli_gradient(2000.0, 500.0, 20.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  22500
  ```

- **Method:** It uses the Lockhart-Martinelli method with the constant of Chisholm.

### `equilibrium_quality`

- **In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_equilibrium_quality(double enthalpy, double h_liquid, double h_gas, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_equilibrium_quality_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `enthalpy` | `double` | J/kg | The enthalpy of the mixture | Any finite number. |
  | `h_liquid` | `double` | J/kg | The enthalpy of the liquid | Any finite number. |
  | `h_gas` | `double` | J/kg | The enthalpy of the gas | It must be more than `h_liquid`. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The quality, no unit. It is not limited to the range 0 to 1.
- **Errors:**
  - Cause: An input is not finite (`RM_FLUIDTWOPHASE_INVALID_INPUT`). `h_gas` is not more than `h_liquid`, or the result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_equilibrium_quality(500000.0, 419000.0, 2676000.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.0358883473637572
  ```

- **Method:** It places the enthalpy between the liquid value and the gas value.

### `two_phase_froude_number`

- **In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_two_phase_froude_number(double mass_flux, double density, double diameter, double g, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_two_phase_froude_number_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | 0 or more. |
  | `density` | `double` | kg/m³ | The density of the mixture | More than 0. |
  | `diameter` | `double` | m | The inside diameter of the pipe | More than 0. |
  | `g` | `double` | m/s² | The acceleration of gravity | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The Froude number, no unit.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_two_phase_froude_number(500.0, 500.0, 0.05, 9.80665, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  2.03943242595586
  ```

- **Method:** It divides the square of the mass flux by gravity, diameter and the square of the density.

### `two_phase_weber_number`

- **In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_two_phase_weber_number(double mass_flux, double density, double diameter, double sigma, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_two_phase_weber_number_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | 0 or more. |
  | `density` | `double` | kg/m³ | The density of the mixture | More than 0. |
  | `diameter` | `double` | m | The inside diameter of the pipe | More than 0. |
  | `sigma` | `double` | N/m | The surface tension of the liquid | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The Weber number, no unit.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_two_phase_weber_number(500.0, 500.0, 0.05, 0.0589, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  424.448217317487
  ```

- **Method:** It divides the square of the mass flux times the diameter by surface tension and density.

### `friction_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_friction_gradient(double darcy_f, double mass_flux, double diameter, double density, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_friction_gradient_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `darcy_f` | `double` | none | The Darcy friction factor | More than 0. |
  | `mass_flux` | `double` | kg/(m² s) | The mass flow for each unit of pipe cross-section | 0 or more. |
  | `diameter` | `double` | m | The inside diameter of the pipe | More than 0. |
  | `density` | `double` | kg/m³ | The density of the fluid | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The friction pressure gradient, in Pa/m.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_friction_gradient(0.02, 500.0, 0.05, 500.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  100
  ```

- **Method:** It uses the Darcy-Weisbach equation.

### `muller_steinhagen_heck_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_muller_steinhagen_heck_gradient(double x, double dp_liquid_only, double dp_gas_only, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_muller_steinhagen_heck_gradient_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `dp_liquid_only` | `double` | Pa/m | The friction pressure gradient when all the flow is liquid | 0 or more. |
  | `dp_gas_only` | `double` | the same unit | The friction pressure gradient when all the flow is gas | 0 or more. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The two-phase friction pressure gradient, in the unit of the inputs.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_muller_steinhagen_heck_gradient(0.1, 2000.0, 500.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  1641.83195382957
  ```

- **Method:** It uses the interpolation of Muller-Steinhagen and Heck.

### `superficial_gas_velocity`

- **In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_superficial_gas_velocity(double x, const rm_fluidtwophase_phases *phases, double mass_flux, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_superficial_gas_velocity_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | 0 or more. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The superficial gas velocity, in m/s.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_superficial_gas_velocity(0.1, &phases, 500.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  83.6820083682008
  ```

- **Method:** It divides the gas mass flux by the gas density.

### `superficial_liquid_velocity`

- **In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_superficial_liquid_velocity(double x, const rm_fluidtwophase_phases *phases, double mass_flux, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_superficial_liquid_velocity_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | 0 or more. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The superficial liquid velocity, in m/s.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_superficial_liquid_velocity(0.1, &phases, 500.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.469557051181719
  ```

- **Method:** It divides the liquid mass flux by the liquid density.

### `slip_quality`

- **In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_slip_quality(double alpha, const rm_fluidtwophase_phases *phases, double slip, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_slip_quality_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `double` | none | The void fraction | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `slip` | `double` | none | The slip ratio | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The quality, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_slip_quality(0.9, &phases, 2.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.0110978686520037
  ```

- **Method:** It solves the slip formula for the quality.

### `slip_ratio`

- **In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_slip_ratio(double x, double alpha, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_slip_ratio_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | More than 0 and less than 1. |
  | `alpha` | `double` | none | The void fraction | More than 0 and less than 1. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The slip ratio, no unit.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_slip_ratio(0.1, 0.9, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  19.8016426468309
  ```

- **Method:** It compares the mass flows and the areas of the two phases.

### `friedel_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_friedel_multiplier(double x, const rm_fluidtwophase_phases *phases, double sigma, double mass_flux, double diameter, double f_liquid_only, double f_gas_only, double g, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_friedel_multiplier_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `sigma` | `double` | N/m | The surface tension of the liquid | More than 0. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | `double` | m | The inside diameter of the pipe | More than 0. |
  | `f_liquid_only` | `double` | none | The friction factor when all the flow is liquid | More than 0. |
  | `f_gas_only` | `double` | none | The friction factor when all the flow is gas | More than 0. Use the same type of factor (Darcy or Fanning) as for the liquid. |
  | `g` | `double` | m/s² | The acceleration of gravity | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The multiplier, no unit.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_friedel_multiplier(0.1, &phases, 0.0589, 500.0, 0.05, 0.02, 0.025, 9.80665, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  125.160406724818
  ```

- **Method:** It uses the correlation of Friedel.

### `void_weighted_density`

- **In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_void_weighted_density(double alpha, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_void_weighted_density_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `double` | none | The void fraction | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The density, in the density unit of `phases`.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_void_weighted_density(0.9, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  96.37275
  ```

- **Method:** It weights the two densities by the area share of each phase.

### `momentum_density`

- **In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_momentum_density(double x, double alpha, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_momentum_density_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `alpha` | `double` | none | The void fraction | More than 0 and less than 1. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The density, in the density unit of `phases`.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_momentum_density(0.1, 0.9, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  36.9712709233443
  ```

- **Method:** It uses the momentum balance of the separated-flow model.

### `hydrostatic_gradient`

- **In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_hydrostatic_gradient(double alpha, const rm_fluidtwophase_phases *phases, double g, double sin_angle, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_hydrostatic_gradient_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `double` | none | The void fraction | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `g` | `double` | m/s² | The acceleration of gravity | More than 0. |
  | `sin_angle` | `double` | none | The sine of the angle of the pipe above horizontal | From -1 (straight down) to 1 (straight up). |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The pressure gradient, in Pa/m.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_hydrostatic_gradient(0.9, &phases, 9.80665, 1.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  945.0938287875
  ```

- **Method:** It multiplies the mixture density by gravity and by the sine of the angle.

### `gas_velocity`

- **In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_gas_velocity(double x, double alpha, const rm_fluidtwophase_phases *phases, double mass_flux, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_gas_velocity_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `alpha` | `double` | none | The void fraction | More than 0 and less than 1. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | 0 or more. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The gas speed, in m/s.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_gas_velocity(0.1, 0.9, &phases, 500.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  92.9800092980009
  ```

- **Method:** It divides the gas mass flux by the gas density and by the area share of the gas.

### `liquid_velocity`

- **In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_liquid_velocity(double x, double alpha, const rm_fluidtwophase_phases *phases, double mass_flux, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_liquid_velocity_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `alpha` | `double` | none | The void fraction | More than 0 and less than 1. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | 0 or more. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The liquid speed, in m/s.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_liquid_velocity(0.1, 0.9, &phases, 500.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  4.69557051181719
  ```

- **Method:** It divides the liquid mass flux by the liquid density and by the area share of the liquid. ---

### `drift_flux_void_fraction`

- **In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_drift_flux_void_fraction(double x, const rm_fluidtwophase_phases *phases, double mass_flux, double c0, double drift_velocity, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_drift_flux_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | More than 0. |
  | `c0` | `double` | none | The distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more | - |
  | `drift_velocity` | `double` | m/s | The speed at which the gas rises through the liquid | 0 or more. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_drift_flux_void_fraction(0.1, &phases, 500.0, 1.13, 0.2, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.878170784303729
  ```

- **Method:** It uses the drift-flux relation of Zuber and Findlay.

### `rouhani_axelsson_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_rouhani_axelsson_void_fraction(double x, const rm_fluidtwophase_phases *phases, double sigma, double mass_flux, double g, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_rouhani_axelsson_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `sigma` | `double` | N/m | The surface tension of the liquid | More than 0. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | More than 0. |
  | `g` | `double` | m/s² | The acceleration of gravity | More than 0 (9.81 on Earth). |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_rouhani_axelsson_void_fraction(0.1, &phases, 0.0589, 500.0, 9.80665, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.895892471992637
  ```

- **Method:** It uses the drift-flux relation with the spread and the drift speed of Rouhani and Axelsson, in the form of Steiner.

### `chisholm_b_coefficient`

- **In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_chisholm_b_coefficient(double gamma, double mass_flux, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_chisholm_b_coefficient_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` | none | The square root of the gas-only gradient divided by the square root of the liquid-only gradient | More than 0. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The coefficient B, no unit.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_chisholm_b_coefficient(2.0, 500.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  4.8
  ```

- **Method:** It picks a formula from ranges of `gamma` and of the mass flux.

### `chisholm_b_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_chisholm_b_multiplier(double x, double dp_liquid_only, double dp_gas_only, double mass_flux, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_chisholm_b_multiplier_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `dp_liquid_only` | `double` | Pa/m | The friction pressure gradient when all the flow is liquid | More than 0. |
  | `dp_gas_only` | `double` | the same unit | The friction pressure gradient when all the flow is gas | More than 0. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The multiplier, no unit.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_chisholm_b_multiplier(0.1, 2000.0, 500.0, 500.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.548874054267229
  ```

- **Method:** It uses the B method of Chisholm with an exponent of 0.25.

### `chisholm_b_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_chisholm_b_gradient(double x, double dp_liquid_only, double dp_gas_only, double mass_flux, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_chisholm_b_gradient_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `dp_liquid_only` | `double` | Pa/m | The friction pressure gradient when all the flow is liquid | More than 0. |
  | `dp_gas_only` | `double` | the same unit | The friction pressure gradient when all the flow is gas | More than 0. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The two-phase friction pressure gradient, in the unit of the inputs.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_chisholm_b_gradient(0.1, 2000.0, 500.0, 500.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  1097.74810853446
  ```

- **Method:** It multiplies the liquid-only gradient by the Chisholm B multiplier.

### `drift_flux_quality`

- **In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_drift_flux_quality(double alpha, const rm_fluidtwophase_phases *phases, double mass_flux, double c0, double drift_velocity, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_drift_flux_quality_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `double` | none | The void fraction | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | More than 0. |
  | `c0` | `double` | none | The distribution parameter | 1 or more. |
  | `drift_velocity` | `double` | m/s | The speed at which the gas rises through the liquid | 0 or more. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The quality, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). No quality gives that void fraction, or the quality would be more than 1 (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_drift_flux_quality(0.5, &phases, 500.0, 1.13, 0.2, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.00108362614709086
  ```

- **Method:** It solves the drift-flux relation for the quality.

### `total_superficial_velocity`

- **In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_total_superficial_velocity(double x, const rm_fluidtwophase_phases *phases, double mass_flux, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_total_superficial_velocity_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | 0 or more. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The total superficial velocity, in m/s.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_total_superficial_velocity(0.1, &phases, 500.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  84.1515654193825
  ```

- **Method:** It adds the two superficial velocities.

### `gronnerud_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_gronnerud_multiplier(double x, const rm_fluidtwophase_phases *phases, double mass_flux, double diameter, double g, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_gronnerud_multiplier_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | `double` | m | The inside diameter of the pipe | More than 0. |
  | `g` | `double` | m/s² | The acceleration of gravity | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The multiplier, no unit.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_gronnerud_multiplier(0.1, &phases, 500.0, 0.05, 9.80665, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  101.412749832918
  ```

- **Method:** It uses the correlation of Gronnerud. The function does not check the range of the source data.

### `gronnerud_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_gronnerud_gradient(double x, const rm_fluidtwophase_phases *phases, double dp_liquid_only, double mass_flux, double diameter, double g, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_gronnerud_gradient_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `dp_liquid_only` | `double` | Pa/m | The friction pressure gradient when all the flow is liquid | 0 or more. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | `double` | m | The inside diameter of the pipe | More than 0. |
  | `g` | `double` | m/s² | The acceleration of gravity | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The two-phase friction pressure gradient, in the unit of `dp_liquid_only`.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_gronnerud_gradient(0.1, &phases, 2000.0, 500.0, 0.05, 9.80665, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  202825.499665836
  ```

- **Method:** It multiplies the liquid-only gradient by the Gronnerud multiplier.

### `acceleration_pressure_change`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_acceleration_pressure_change(double mass_flux, double x_in, double alpha_in, const rm_fluidtwophase_phases *phases_in, double x_out, double alpha_out, const rm_fluidtwophase_phases *phases_out, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_acceleration_pressure_change_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | More than 0. |
  | `x_in` | `double` | none | The quality at the inlet | From 0 to 1, both included. |
  | `alpha_in` | `double` | none | The void fraction at the inlet | More than 0 and less than 1. |
  | `phases_in` | `const rm_fluidtwophase_phases *` | none | The phase properties at the inlet | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `x_out` | `double` | none | The quality at the outlet | From 0 to 1, both included. |
  | `alpha_out` | `double` | none | The void fraction at the outlet | More than 0 and less than 1. |
  | `phases_out` | `const rm_fluidtwophase_phases *` | none | The phase properties at the outlet | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The pressure change, in Pa.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_acceleration_pressure_change(500.0, 0.05, 0.5, &phases, 0.2, 0.8, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  19192.358597511
  ```

- **Method:** It takes the change of the momentum flux between the outlet and the inlet.

### `homogeneous_acceleration_pressure_change`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_homogeneous_acceleration_pressure_change(double mass_flux, double x_in, const rm_fluidtwophase_phases *phases_in, double x_out, const rm_fluidtwophase_phases *phases_out, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_homogeneous_acceleration_pressure_change_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | More than 0. |
  | `x_in` | `double` | none | The quality at the inlet | From 0 to 1, both included. |
  | `phases_in` | `const rm_fluidtwophase_phases *` | none | The phase properties at the inlet | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `x_out` | `double` | none | The quality at the outlet | From 0 to 1, both included. |
  | `phases_out` | `const rm_fluidtwophase_phases *` | none | The phase properties at the outlet | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The pressure change, in Pa.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_homogeneous_acceleration_pressure_change(500.0, 0.05, &phases, 0.2, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  62722.3765218855
  ```

- **Method:** It takes the change of the momentum flux with the homogeneous density.

### `gregory_scott_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_gregory_scott_void_fraction(double x, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_gregory_scott_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_gregory_scott_void_fraction(0.1, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.835647145540396
  ```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.19 and no drift.

### `nicklin_wilkes_davidson_void_fraction`

- **In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction(double x, const rm_fluidtwophase_phases *phases, double mass_flux, double diameter, double g, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | `double` | m | The inside diameter of the pipe | More than 0. |
  | `g` | `double` | m/s² | The acceleration of gravity | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction(0.1, &phases, 500.0, 0.05, 9.80665, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.8266770733193
  ```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.2 and a drift speed that comes from the pipe diameter.

### `dix_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_dix_void_fraction(double x, const rm_fluidtwophase_phases *phases, double sigma, double mass_flux, double g, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_dix_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `sigma` | `double` | N/m | The surface tension of the liquid | More than 0. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | More than 0. |
  | `g` | `double` | m/s² | The acceleration of gravity | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_dix_void_fraction(0.1, &phases, 0.0589, 500.0, 9.80665, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.917971095340532
  ```

- **Method:** It uses the drift-flux relation of Dix.

### `rouhani_axelsson_2_void_fraction`

- **In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_rouhani_axelsson_2_void_fraction(double x, const rm_fluidtwophase_phases *phases, double sigma, double mass_flux, double diameter, double g, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_rouhani_axelsson_2_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `sigma` | `double` | N/m | The surface tension of the liquid | More than 0. |
  | `mass_flux` | `double` | kg/(m² s) | The total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | `double` | m | The inside diameter of the pipe | More than 0. |
  | `g` | `double` | m/s² | The acceleration of gravity | More than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_rouhani_axelsson_2_void_fraction(0.1, &phases, 0.0589, 500.0, 0.05, 9.80665, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.821489328869987
  ```

- **Method:** It uses the drift-flux relation of Rouhani and Axelsson, form II.

### `fauske_void_fraction`

- **In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_fauske_void_fraction(double x, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_fauske_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_fauske_void_fraction(0.1, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.816510518152942
  ```

- **Method:** It uses the slip ratio of Fauske, the square root of the density ratio.

### `huq_loth_void_fraction`

- **In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_huq_loth_void_fraction(double x, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_huq_loth_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_huq_loth_void_fraction(0.1, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.93478994112645
  ```

- **Method:** It uses the formula of Huq and Loth.

### `baroczy_void_fraction`

- **In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_baroczy_void_fraction(double x, const rm_fluidtwophase_phases *phases, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_baroczy_void_fraction_f32` takes `float` in place of `double`, and `rm_fluidtwophase_phases_f32` in place of `rm_fluidtwophase_phases`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `phases` | `const rm_fluidtwophase_phases *` | none | The densities and viscosities of the two phases | Not null. Made by `rm_fluidtwophase_phases_new`; checked again in each call. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type, for example at quality 0 (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` or a required pointer is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_baroczy_void_fraction(0.1, &phases, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.940681058513326
  ```

- **Method:** It uses the power-law formula of Baroczy.

### `thom_void_fraction`

- **In plain words:** Estimates the gas area share from the gas mass share and a supplied coefficient.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_thom_void_fraction(double x, double gamma, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_thom_void_fraction_f32` takes `float` in place of `double`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `gamma` | `double` | none | The coefficient of Thom | Finite and more than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The void fraction, no unit, from 0 to 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_thom_void_fraction(0.1, 5.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.357142857142857
  ```

### `thom_boiling_superheat`

- **In plain words:** Estimates how much hotter a water-boiling wall is than the boiling temperature.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_thom_boiling_superheat(double heat_flux, double pressure, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_thom_boiling_superheat_f32` takes `float` in place of `double`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `heat_flux` | `double` | W/m² | The heat flow for each unit of area | Finite, 0 or more. |
  | `pressure` | `double` | Pa | The pressure | Finite, 0 or more. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The wall superheat, in K.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_thom_boiling_superheat(100000.0, 7000000.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  3.20358214579494
  ```

### `cooper_pool_boiling_htc`

- **In plain words:** Estimates how readily a boiling pool transfers heat from a heated surface.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_cooper_pool_boiling_htc(double p_r, double roughness_um, double molar_mass, double heat_flux, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_cooper_pool_boiling_htc_f32` takes `float` in place of `double`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p_r` | `double` | none | The reduced pressure | Finite, more than 0 and less than 1. |
  | `roughness_um` | `double` | µm | The roughness of the surface | Finite and more than 0. |
  | `molar_mass` | `double` | g/mol | The molar mass | Finite and more than 0. |
  | `heat_flux` | `double` | W/m² | The heat flow for each unit of area | Finite and more than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The heat transfer coefficient, in W/(m² K).
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_cooper_pool_boiling_htc(0.1, 1.0, 18.015, 100000.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  22006.2253662142
  ```

### `chen_enhancement_factor`

- **In plain words:** Estimates the factor used to increase the moving-liquid part of a boiling heat transfer estimate.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_chen_enhancement_factor(double x_tt, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_chen_enhancement_factor_f32` takes `float` in place of `double`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x_tt` | `double` | none | The Martinelli parameter | Finite and more than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The enhancement factor, no unit, 1 or more.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_chen_enhancement_factor(0.5, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  4.21671435995529
  ```

### `chen_suppression_factor`

- **In plain words:** Estimates how much moving flow reduces the bubble-forming part of a boiling heat transfer estimate.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_chen_suppression_factor(double re_tp, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_chen_suppression_factor_f32` takes `float` in place of `double`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re_tp` | `double` | none | The two-phase Reynolds number, already scaled by the enhancement factor to the power 1.25 | Finite, 0 or more. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The suppression factor, no unit. Input 0 gives 1.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_chen_suppression_factor(50000.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.556791532898835
  ```

### `nusselt_vertical_condensation_htc`

- **In plain words:** Estimates heat transfer through a liquid film formed when vapour condenses on a vertical plate.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_nusselt_vertical_condensation_htc(double rho_liquid, double rho_gas, double mu_liquid, double k_liquid, double h_fg, double g, double length, double delta_t, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_nusselt_vertical_condensation_htc_f32` takes `float` in place of `double`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho_liquid` | `double` | kg/m³ | The density of the liquid | Finite and more than 0. More than `rho_gas`. |
  | `rho_gas` | `double` | kg/m³ | The density of the gas | Finite and more than 0. |
  | `mu_liquid` | `double` | Pa s | The viscosity of the liquid | Finite and more than 0. |
  | `k_liquid` | `double` | W/(m K) | The thermal conductivity of the liquid | Finite and more than 0. |
  | `h_fg` | `double` | J/kg | The latent heat | Finite and more than 0. |
  | `g` | `double` | m/s² | The gravity | Finite and more than 0. |
  | `length` | `double` | m | The height of the plate | Finite and more than 0. |
  | `delta_t` | `double` | K | The wall subcooling | Finite and more than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The mean heat transfer coefficient, in W/(m² K).
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_nusselt_vertical_condensation_htc(958.35, 0.5975, 0.000282, 0.68, 2257000.0, 9.81, 1.0, 10.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  6506.1729269369
  ```

### `shah_condensation_htc`

- **In plain words:** Estimates heat transfer during condensation inside a tube from a liquid-only reference coefficient.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_shah_condensation_htc(double h_liquid, double x, double p_r, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_shah_condensation_htc_f32` takes `float` in place of `double`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `h_liquid` | `double` | W/(m² K) | The coefficient for the whole flow as liquid | Finite, 0 or more. |
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `p_r` | `double` | none | The reduced pressure | Finite, more than 0 and less than 1. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The heat transfer coefficient, in W/(m² K).
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_shah_condensation_htc(5000.0, 0.3, 0.1, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  21754.5318338906
  ```

### `critical_pressure_ratio_leung`

- **In plain words:** Estimates critical pressure divided by upstream reference pressure from a supplied flow parameter.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_critical_pressure_ratio_leung(double w, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_critical_pressure_ratio_leung_f32` takes `float` in place of `double`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `w` | `double` | none | The omega parameter | Finite and more than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The critical pressure ratio, no unit.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_critical_pressure_ratio_leung(2.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.69250406645275
  ```

### `critical_mass_flux_leung`

- **In plain words:** Estimates the limiting mass flow per pipe area from upstream properties and the supplied omega parameter.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_critical_mass_flux_leung(double w, double p0, double rho0, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_critical_mass_flux_leung_f32` takes `float` in place of `double`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `w` | `double` | none | The omega parameter | Finite and more than 0. |
  | `p0` | `double` | Pa | The stagnation pressure | Finite and more than 0. |
  | `rho0` | `double` | kg/m³ | The stagnation density | Finite and more than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The critical mass flux, in kg/(m² s).
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_critical_mass_flux_leung(2.0, 1000000.0, 500.0, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  10949.4506945964
  ```

### `critical_slip_ratio_fauske`

- **In plain words:** Estimates gas speed divided by liquid speed for the Fauske critical-flow model.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_critical_slip_ratio_fauske(double rho_liquid, double rho_gas, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_critical_slip_ratio_fauske_f32` takes `float` in place of `double`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho_liquid` | `double` | kg/m³ | The density of the liquid | Finite and more than 0. Not less than `rho_gas`. |
  | `rho_gas` | `double` | kg/m³ | The density of the gas | Finite and more than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The slip ratio, no unit, 1 or more.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_critical_slip_ratio_fauske(958.35, 0.5975, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  40.049133004265
  ```

### `critical_slip_ratio_moody`

- **In plain words:** Estimates gas speed divided by liquid speed for the Moody critical-flow model.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_critical_slip_ratio_moody(double rho_liquid, double rho_gas, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_critical_slip_ratio_moody_f32` takes `float` in place of `double`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho_liquid` | `double` | kg/m³ | The density of the liquid | Finite and more than 0. Not less than `rho_gas`. |
  | `rho_gas` | `double` | kg/m³ | The density of the gas | Finite and more than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The slip ratio, no unit, 1 or more.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_critical_slip_ratio_moody(958.35, 0.5975, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  11.7056467115626
  ```

### `fitting_multiplier_homogeneous`

- **In plain words:** Estimates a local fitting-loss multiplier when both phases move at one speed.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_fitting_multiplier_homogeneous(double x, double rho_liquid, double rho_gas, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_fitting_multiplier_homogeneous_f32` takes `float` in place of `double`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `rho_liquid` | `double` | kg/m³ | The density of the liquid | Finite and more than 0. Not less than `rho_gas`. |
  | `rho_gas` | `double` | kg/m³ | The density of the gas | Finite and more than 0. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The fitting-loss multiplier, no unit.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_fitting_multiplier_homogeneous(0.1, 958.35, 0.5975, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  161.293305439331
  ```

### `fitting_multiplier_chisholm`

- **In plain words:** Estimates a local fitting-loss multiplier from quality, densities and a coefficient you supply.

- **Call:**

  ```c
  int32_t rm_fluidtwophase_fitting_multiplier_chisholm(double x, double rho_liquid, double rho_gas, double b, double *out, rm_fluidtwophase_error_detail *detail);
  ```

  Single precision: `rm_fluidtwophase_fitting_multiplier_chisholm_f32` takes `float` in place of `double`.
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | The quality | From 0 to 1, both included. |
  | `rho_liquid` | `double` | kg/m³ | The density of the liquid | Finite and more than 0. Not less than `rho_gas`. |
  | `rho_gas` | `double` | kg/m³ | The density of the gas | Finite and more than 0. |
  | `b` | `double` | none | The coefficient that you supply | Finite, 0 or more. |
  | `out` | `double *` | see Result | Where the function writes the result. | Not null. Left unchanged on error. |
  | `detail` | `rm_fluidtwophase_error_detail *` | none | Optional error details. | May be null. You own the memory. |

- **Result:** The status code (`int32_t`, 0 is success). On success, `*out` (`double`) holds the value. The fitting-loss multiplier, no unit.
- **Errors:**
  - Cause: An input is not finite or is outside the range above (`RM_FLUIDTWOPHASE_INVALID_INPUT`). The result is too big for the number type (`RM_FLUIDTWOPHASE_NO_VALUE`).
  - Correct: read `detail->field` and `detail->reason`, and the argument position `code / 256 - 1`, then change that input.
  - `RM_FLUIDTWOPHASE_NULL_POINTER`: `out` is null. Pass a valid pointer.
- **Example:**

  ```c
  double out;
  if (rm_fluidtwophase_fitting_multiplier_chisholm(0.1, 958.35, 0.5975, 1.5, &out, NULL) == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  233.425292887029
  ```

## Uncertainty propagation

Include `ricemath_fluid_twophase_uncertain.h` (it includes the plain header, which does not change). Each function with an uncertain form has `rm_fluidtwophase_<name>_propagate` and `rm_fluidtwophase_<name>_propagate_f32`. The five functions of the basic module (`slip_void_fraction`, `homogeneous_void_fraction`, `homogeneous_density`, `mcadams_viscosity`, `lockhart_martinelli_xtt`) have them too. Only `phases_new` has no such form; it makes the input record.

- `values` and `std_devs` hold the N real inputs in the order of the plain call. A phases struct counts as its four fields. A standard deviation is not negative, not infinite and not NaN.
- `corr` is NULL (independent inputs) or N times N numbers, row-major, symmetric, with a diagonal of 1.
- `out_value`, `out_std_dev` and `out_note` get one number each. `out_grad` is NULL or gets N partial derivatives, also of exact inputs.
- `out_note` is 0, or `kind + 256 * (input position + 1)`. Kind 1 is `near_limit`: an input is within two standard deviations of a limit, or a seam is near. Kind 2 is `unavailable`. A call with a note returns status 0. `rm_fluidtwophase_note_text(note)` gives a static text.
- A jump at a seam leaves no output: the status is `RM_FLUIDTWOPHASE_UNAVAILABLE` (6). A bad `std_dev` is kind 1 at argument 2 with field `std_dev`. A bad `corr` is kind 1 at argument 3.
- After any status other than 0, no output buffer is written.

## Errors

Success is 0. For an error, the status is `kind + 256 * (k + 1)`, where `k` is the zero-based position of the bad argument. If no argument is named, the status is the bare `kind`. To get `k`, use `code / 256 - 1`. For example, a bad `x` at position 0 gives 257. A bad viscosity inside `phases` at position 1 gives 513.

| Macro (prefix `RM_FLUIDTWOPHASE_`) | Kind | Stable name | Meaning |
|---|---|---|---|
| `OK` | 0 | `ok` | Success |
| `INVALID_INPUT` | 1 | `invalid_input` | Core input check failed |
| `NO_VALUE` | 2 | `no_value` | No finite result, including overflow |
| `NULL_POINTER` | 3 | `null_pointer` | Required pointer is null |
| `PANIC` | 4 | `panic` | Internal panic caught with std |
| `UNKNOWN_ERROR` | 5 | `unknown_error` | Unrecognized core error variant |

- `rm_fluidtwophase_error_kind(code)` gives the kind (the low eight bits of the status).
- `rm_fluidtwophase_error_kind_name(code)` gives the stable name of the kind. It gives `unknown` for other kinds.
- `rm_fluidtwophase_version()` gives the version of the library as a static string.

To read the detail, give a pointer to a `rm_fluidtwophase_error_detail` as the last argument. You own it. It is 208 bytes on every supported target:

| Field | C type | Byte offset |
|---|---|---|
| `code` | int32_t | 0 |
| `set` | uint32_t | 4 |
| `expected` | uint64_t | 8 |
| `found` | uint64_t | 16 |
| `index` | uint64_t | 24 |
| `expected_value` | double | 32 |
| `found_value` | double | 40 |
| `field` | char[32] | 48 |
| `reason` | char[128] | 80 |

- `code` is equal to the returned status.
- `field` is the name of the bad input in the core library (for example `mu_gas`). The status gives the C argument (for example `phases`).
- `reason` says why the call failed. Both strings are NUL-terminated UTF-8.
- The bits of `set` are `RM_FLUIDTWOPHASE_DETAIL_EXPECTED` (1), `RM_FLUIDTWOPHASE_DETAIL_FOUND` (2), `RM_FLUIDTWOPHASE_DETAIL_INDEX` (4), `RM_FLUIDTWOPHASE_DETAIL_EXPECTED_VALUE` (8) and `RM_FLUIDTWOPHASE_DETAIL_FOUND_VALUE` (16). No error sets a bit today. So `set` and the numeric fields are 0.
- After a successful call, all of `detail` is 0.

## Number types

Names ending in `_ratio` take `rm_ratio { int64_t num; int64_t den; }` for each
real number. The denominator must be nonzero. Names ending in `_i64` take
`int64_t` instead, including the phase fields in `rm_fluidtwophase_phases_i64`.
An `int32_t` fits in this form without loss. C silently converts an `int64_t` to
`double`, even above 2^53, so the explicit integer form is necessary to detect
loss. Rounded forms reject integers that a double cannot hold exactly, including
2^53 + 1. Noninteger ratios are rounded once to double.

The result type follows [the number-form index](number-forms.tsv). An exact form
writes a reduced `rm_ratio`. It uses a negative denominator when that sign
choice lets the result fit; if neither sign fits in `int64_t`, it gives `no_value`. A rounded form writes `double`. No result is written on failure.
Phase records for ratio calls use `rm_fluidtwophase_phases_ratio`; their four
ratio fields are checked and converted to double without allocation.

For example, these calls all return status 0:

```c
float small;
double rounded;
rm_ratio exact;
rm_fluidtwophase_martinelli_parameter_f32(4.0f, 1.0f, &small, NULL); /* 2 */
rm_fluidtwophase_martinelli_parameter_ratio((rm_ratio){4, 1},
    (rm_ratio){1, 1}, &rounded, NULL); /* 2 */
rm_fluidtwophase_equilibrium_quality_i64(1, 0, 3, &exact, NULL); /* {1, 3} */
rm_fluidtwophase_equilibrium_quality_ratio((rm_ratio){1, 1},
    (rm_ratio){0, 1}, (rm_ratio){3, 1}, &exact, NULL); /* {1, 3} */
```

[Functions without additional forms and their reasons](c-number-form-omissions.md)
are checked against the same index. Lists, arrays and structures without an
existing scalar C adapter keep their present forms.


- Double precision: `double`, with `rm_fluidtwophase_phases`. Names have no suffix.
- Single precision: `float`, with `rm_fluidtwophase_phases_f32`. Names end in `_f32`.
- The status is `int32_t`. The `rm_fluidtwophase_error_detail` struct is the same for both precisions.

Both phase structs have four fields in this order:

| Field | Meaning | SI unit |
|---|---|---|
| `rho_liquid` | Liquid density | kg/m³ |
| `rho_gas` | Gas density | kg/m³ |
| `mu_liquid` | Liquid dynamic viscosity | Pa s |
| `mu_gas` | Gas dynamic viscosity | Pa s |

The constants are macros without a unit:

| Macro (prefix `RM_FLUIDTWOPHASE_`) | Value |
|---|---|
| `CHISHOLM_C_TT` | 20 |
| `CHISHOLM_C_VT` | 12 |
| `CHISHOLM_C_TV` | 10 |
| `CHISHOLM_C_VV` | 5 |
| `SMITH_K` | 0.4 |

For the Chisholm constants, the first letter describes the liquid flow and the second letter the gas flow. T is turbulent. V is viscous (laminar).

Example of a single precision call, with the values of the Quick start:

```c
#include "ricemath_fluidtwophase.h"
#include <stdio.h>

int main(void) {
    rm_fluidtwophase_phases_f32 phases;
    float out;
    rm_fluidtwophase_phases_new_f32(958.35f, 0.5975f, 2.82e-4f, 1.227e-5f, &phases, NULL);
    if (rm_fluidtwophase_zivi_void_fraction_f32(0.1f, &phases, &out, NULL) == 0) {
        printf("%.6g\n", (double)out);
    }
    return 0;
}
```

```text
0.938366
```

## Accuracy

The file [validation-report.json](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/validation-report.json) lists each function that has reference rows, in `f64` and, where there are `f32` reference rows, in `f32`. Each function was compared with values from independent calculations at high precision. For 3,578 cases of each precision, the C library gives the same result as the Rust crate, bit for bit.

The report gives the largest error of each function as a multiple of the machine epsilon, scaled by the size of the case. The largest value is 13.04 for `double` and 26.33 for `float` (both `drift_flux_quality`). This is a check against calculations, not against measured flows. No comparison with measured void fractions or pressure drops exists.

Not in this language: homogeneous_void_fraction_batch, homogeneous_density_batch, mcadams_viscosity_batch, slip_void_fraction_batch, batch_kernel (the batch functions are in the Rust library only).

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/CHANGELOG.md).

- **Unreleased:** plain-language pages for the library and for every function.
- **0.1.1 (2026-12-12):** the C library is new in this repository. It has a static and a shared library, a static library without the standard library, a header file, every function in `double` and `float`, and optional error details that you own. It has more functions than 0.1.0: Fauske, Huq and Loth, Baroczy, Gregory and Scott, Nicklin, Wilkes and Davidson, Dix, Rouhani and Axelsson II, the Chisholm B method, Gronnerud and the acceleration pressure change. The C library is built from the source in this repository.
- **0.1.0 (2026-12-08):** first release of the Rust crate. It had no C library.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-twophase/issues).

## Measured calls (`_u` and `_f32_u`)

The optional header `ricemath_fluid_twophase_uncertain.h` also declares
`rm_fluid_twophase_<name>_u` (double) and `rm_fluid_twophase_<name>_f32_u` (float) for every function
that has a `_propagate` form. The parameter order is the plain order. Each real input is an
`rm_measured` (`value`, `std_dev`); each phases pointer is a `rm_fluid_twophase_phases_u` (or
`_f32_u`) with four `rm_measured` fields; the result is one `rm_measured_out` (`value`, `std_dev`,
`note`); the error detail stays last. The inputs are independent.

Frozen layout: `rm_measured` is 16 bytes (`std_dev` at offset 8; float form 8 bytes, offset 4).
`rm_measured_out` is 24 bytes (`note` at offset 16; float form 12 bytes, offset 8). Each type has its
own include guard (`RM_MEASURED_DEFINED`, `RM_MEASURED_OUT_DEFINED`, `RM_MEASURED_F32_DEFINED`,
`RM_MEASURED_OUT_F32_DEFINED`), so another ricemath header can define the same types.

Always inspect `note`: 0 means nothing to report; otherwise it is kind + 256 * (input position + 1);
use `rm_fluidtwophase_note_text` for the static text. The calls give the same bits as the
`_propagate` calls. On any status other than 0 the output memory is unchanged; a bad `std_dev` gives
kind 1 with the field name `std_dev`. `phases_new` has no
measured form.

## Numbers with an uncertainty

Use the optional header `ricemath_fluid_twophase_uncertain.h` when an input is a measurement with a standard deviation. The release archive holds both headers. The plain header and the plain calls do not change.

The plain call and the measured call of `zivi_void_fraction` side by side:

```c
/* plain: numbers in, number out */
rm_fluidtwophase_zivi_void_fraction(0.1, &p, &plain, NULL);

/* measured: each input has a value and a std_dev; the result has a note */
rm_fluid_twophase_zivi_void_fraction_u(x, &m, &out, NULL);
```

Read `out.note` after every call, also when the status is 0. A note of 0 means nothing to report. Kind 1 is `near_limit`: an input is within two standard deviations of a limit. Kind 2 is `unavailable`: the output has no value. A bad `std_dev` gives an error status and leaves the output unchanged. `rm_fluidtwophase_note_text(note)` gives a static text.

The example is [capi/examples/uncertain.c](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/capi/examples/uncertain.c). The `rm_fluid_twophase_<name>_f32_u` calls do the same in float.

<!-- expected output of capi/examples/uncertain.c -->
```text
plain: 0.938365521399099
measured: 0.938365521399099 +- 0.00642619
measured: note 0 (nothing to report)
near the limit: status=0
near the limit: note kind=1 input=0 text=near_limit: input 1 is within two standard deviations of a limit or a seam
bad std_dev: status=513 kept=1
linked: 0.938365521399099 +- 0.00644672 d/dx=0.642619
linked: note 0 (nothing to report)
```

The lower-level form is `rm_fluidtwophase_zivi_void_fraction_propagate`. It takes the inputs as arrays and an optional `corr` matrix for inputs that are linked. The example ends with this call:

```c
rm_fluidtwophase_zivi_void_fraction_propagate(values, sds, corr, &value, &sd, &note, grad, NULL);
```

## Technical notes

Notes for maintainers.

- The C library in `capi/` is a thin layer over the Rust crate: no formulas, no persistent state, no allocation.
- The header [ricemath_fluidtwophase.h](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/capi/include/ricemath_fluidtwophase.h) is generated from the boundary declarations. The gate checks it with `python3 -I tools/gen_capi.py`.
- For a microcontroller, install the target with Rust's tools, then build a `no_std` static library:

```sh
cargo rustc --release -p ricemath-fluid-twophase-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

- The bare-metal library has a panic handler that loops. Link only one Rust static library into the firmware. Combine Rust components before you make that library. Supply the linker configuration of the target in your application.
- `rm_fluidtwophase_phases_new` and its `_f32` variant check the values in field order: each is finite and positive, then `rho_gas < rho_liquid`, then `mu_gas <= mu_liquid`. Equal viscosities are allowed. Equal densities are not.
- The acceleration functions take separate inlet and outlet phase pointers. The library checks both before the core call. A phase error names the matching pointer position.
- Order of checks: null required pointers in argument order, phase construction, input checks, calculation. The library writes the output only on success. It writes all of `detail` once, after panic capture, then returns. With the standard library, a caught panic gives `PANIC`. Without it, there is no panic capture. Core calculations return errors.
- The gate compiles [capi/examples/example.c](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/capi/examples/example.c) with both libraries and compares the output below. The test `capi/tests/page_examples.rs` runs each example of this page and compares its output with the block after it.

<!-- expected output of capi/examples/example.c -->
```text
homogeneous_void_fraction: 0.994420103193071
zivi_void_fraction: 0.938365521399099
lockhart_martinelli_xtt: 0.246811615256008
friedel_multiplier: 125.160406724818
hydrostatic_gradient: 584.751671174028 Pa/m
zivi_void_fraction_f32: 0.938366
invalid x: code=257 kind=1 name=invalid_input position=0 field=x reason=outside its interval
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
