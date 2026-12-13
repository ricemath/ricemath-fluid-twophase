import importlib.util
import pathlib
import re

spec = importlib.util.spec_from_file_location("cp", "tools/check_pages.py")
cp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cp)
B = cp.BASE
old = pathlib.Path("docs/perl.md").read_text()
ft = pathlib.Path("docs/pages/functions.md").read_text()
desc = re.search(r"## In plain words\n\n(.*?)\n\n", ft, re.S).group(1)
secs = pathlib.Path("docs/worker-notes/secs.md").read_text()
secs = secs.replace(
    "| the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more. | none |",
    "| the distribution parameter. It tells how the gas spreads over the cross-section | 1 or more. |")
secs = secs.replace("| `c0` | number | see meaning |", "| `c0` | number | none |")
idx = pathlib.Path("docs/worker-notes/idx.md").read_text()
example_block = re.search(r"(```perl\n# Copyright.*?```\n\n<!-- expected output.*?```\n)", old, re.S).group(1)
tech = old.split("## Why this route", 1)[1].split("## Setup", 1)[0]
lint = old.split("## Lint and tests", 1)[1].split("## Example", 1)[0]
lint = lint.replace("[c-api.md](c-api.md)", f"[c-api.md]({B}docs/c-api.md)")
tech = tech.replace("[c-api.md](c-api.md)", f"[C guide]({B}docs/c-api.md)")

PHL = "my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };"
page = f"""# Math::RiceMath::FluidTwophase, for Perl

{cp.LANGUAGES}

{desc}

This page is for Perl. The module `Math::RiceMath::FluidTwophase` calls the library through a C library. Each function has its own section below, with its inputs, result, errors and an example.

## Install

The module is in this repository. It is not on CPAN, so `cpan` and `cpanm` cannot fetch it. Build it from a checkout.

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
{PHL}
printf "void fraction: %.6f\\n", homogeneous_void_fraction( 0.01, $phases );
```

```text
void fraction: 0.909918
```

This program shows an error. The quality `-0.1` is not valid, so the call throws an exception. The program catches it with `eval`.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(homogeneous_void_fraction);
{PHL}
my $ok = eval {{ homogeneous_void_fraction( -0.1, $phases ); 1 }};
if ( !$ok ) {{
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::FluidTwophase::Error');
    printf "caught %s: field=%s position=%d\\n", $error->kind_name, $error->field, $error->position;
}}
```

```text
caught invalid_input: field=x position=0
```

## Functions

Every function is also in a single-precision form with the suffix `_f32`. Pass the arguments by position, in the order of the table. Each name links to its section.

| Function | Arguments |
|---|---|
{idx}

### The phases hash

Many functions take `phases`. It is a hash reference with all four keys: `rho_liquid` and `rho_gas` (densities, kg/m³), and `mu_liquid` and `mu_gas` (dynamic viscosities, Pa s). Each value must be finite and more than 0. The gas density must be less than the liquid density. The gas viscosity must not be more than the liquid viscosity. The functions `acceleration_pressure_change` and `homogeneous_acceleration_pressure_change` take two such hashes, `phases_in` and `phases_out`.

Use one consistent unit system. The examples use SI units. These values have no unit: `x` (the gas share of the mass flow), `alpha` (the gas share of the cross-section), `slip` (the gas speed divided by the liquid speed), friction factors, `martinelli`, `gamma`, `c`, `c0` and `sin_angle`. `mass_flux` is in kg/(m² s). `diameter` is in m. `sigma` is in N/m. `g` is in m/s². `density` is in kg/m³. `drift_velocity` is in m/s. The `dp_*` values are in Pa/m. Enthalpies are in J/kg. Chisholm `c` is 20 (turbulent liquid, turbulent gas), 12 (viscous liquid, turbulent gas), 10 (turbulent liquid, viscous gas) or 5 (viscous liquid, viscous gas). Smith uses the constant 0.4 inside.

The functions do not check the published range of each correlation. Outside that range, the result is an extrapolation. `slip_ratio` needs `x` and `alpha` strictly between 0 and 1. `momentum_density`, `gas_velocity` and `liquid_velocity` need `alpha` strictly between 0 and 1. `equilibrium_quality` can give a value outside 0 to 1.

Not in this language: none.

{secs}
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

The results were compared with an independent high-precision calculation (mpmath at 70 digits) and with independent numpy and `fluids` calculations. The comparison has 3,578 cases for each number type, for 31 functions. The report gives each error in units of the machine epsilon times a scale for the case. The largest error is 7.2 for `f64` and 20.9 for `f32`. This is not a percentage. It is not a claim about accuracy against measured data. Read the [validation report]({B}docs/validation-report.json).

## Full example

This script is in [perl/examples/example.pl]({B}perl/examples/example.pl). It calls five functions, one of them in single precision, and it catches an invalid quality. A test runs the script and compares its output with the block after it.

{example_block}
## Release notes

Newest first. These notes list what a Perl user can see. The full list is in the [CHANGELOG]({B}CHANGELOG.md).

### Unreleased

- This page now has a section for every function, with plain words, inputs, result, errors and an example.

### 0.1.1 (2026-12-12)

- The Perl module `Math::RiceMath::FluidTwophase` is in this repository. Build it from a checkout, as shown in [Install](#install). It is not on CPAN.
- More functions than in 0.1.0: the correlations of Fauske, Huq and Loth, Baroczy, Gregory and Scott, Nicklin, Wilkes and Davidson, Dix, Rouhani and Axelsson II, the Chisholm B method, Gronnerud, and the acceleration pressure change.

### 0.1.0 (2026-12-08)

- First release of the library (Rust crate, 0.1.0). It has the homogeneous model, void fraction, friction, separated-flow and flow-quantity functions, in `f32` and `f64`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-twophase/issues).

## Technical notes

These notes are for people who work on the binding.
{tech}
{lint}
{cp.FOOTER}
"""
page = page.replace("Not in this language: none.\n\n", "")
pathlib.Path("docs/perl.md").write_text(page)
