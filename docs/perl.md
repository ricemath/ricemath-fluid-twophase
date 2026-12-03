# Perl binding

## Status

`Math::RiceMath::FluidTwophase` lives in `perl/`, version 0.1.0.
It is not on CPAN. No CPAN upload or published distribution is provided.
The runtime dependency is FFI::Platypus 2.00 or later; tests use Test2::V0.
Perl 5.20 or later and a separately built shared C library are required.

## Why this route

FFI::Platypus calls the existing C library without a Perl XS extension or a
Perl implementation of the correlations. The C library calls the Rust core,
including its input checks and libm arithmetic. Properties remain inputs;
no fluid-property package is required. See [c-api.md](c-api.md) for the C boundary.

## Setup

Install FFI::Platypus 2.00 or later and Test2::V0 with your usual Perl package
manager. From the repository root, build the shared library and run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-twophase-capi
perl -I perl/lib perl/examples/example.pl
```

The binding loads on import. Its default library path is
`target/release/libricemath_fluid_twophase_capi.so` on Linux and
`target/release/libricemath_fluid_twophase_capi.dylib` on macOS, relative to the
checkout. Set `RICEMATH_FLUID_TWOPHASE_LIB` to an absolute shared-library path
before importing to select another build. A missing file throws
`Math::RiceMath::FluidTwophase::Error::LibraryNotFound`, whose message identifies
the override and the repository default. The loader has no Windows-specific
filename selection; an explicit override is needed there.

For a local Perl installation, with the C library already built:

```sh
cd perl
perl Makefile.PL
make
make test
make install
```

Use an installation prefix appropriate for your Perl environment. After installing,
set `RICEMATH_FLUID_TWOPHASE_LIB` explicitly: the repository-relative default is
intended for a checkout. The distribution does not bundle the Rust shared library.
The repository tests also use the parent checkout and generated Rust results;
run the full test suite through the gate below.

## API

Nothing is exported by default. Import chosen names with
`use Math::RiceMath::FluidTwophase qw(homogeneous_density);`, or call their fully
qualified names. Arguments are positional and follow the order below.
Every function returns a Perl number, or throws an exception on a C error.
Unsuffixed functions compute in f64. Their `_f32` partners round inputs and
phase properties to f32, compute in f32, and widen the result to a Perl number.
Use a Perl configured with double-precision numbers to preserve these results.

Pass `phases` as a hash reference with all four keys: `rho_liquid`, `rho_gas`,
`mu_liquid`, `mu_gas`. In SI these are densities in kg/m³ and dynamic viscosities
in Pa s. Every C call validates finite positive properties, `rho_gas < rho_liquid`
and `mu_gas <= mu_liquid`. Separate inlet and outlet hashes use the same keys.

Use one consistent unit system. The table gives SI examples. `x` is gas mass
quality, `alpha` gas volume fraction, and `slip` gas/liquid velocity ratio.
These, friction factors, `martinelli`, `gamma`, `c`, `c0` and `sin_angle` are
unitless. `mass_flux` is kg/(m² s), `diameter` m, `sigma` N/m, `g` m/s²,
`density` kg/m³, `drift_velocity` m/s, `dp_*` Pa/m, and enthalpies J/kg.
Chisholm's `c` values are 20 (TT), 12 (VT), 10 (TV), 5 (VV); the first letter
is the liquid regime, the second the gas regime (T turbulent, V viscous).
Smith uses K = 0.4 internally. No constants or phase constructor are exported.

Quality and void fraction arguments normally accept [0, 1]. `slip_ratio`
requires both strictly inside (0, 1); `momentum_density`, `gas_velocity` and
`liquid_velocity` require interior alpha. Equilibrium quality can return values
outside [0, 1]. See the [specifications](../spec/) for each function's input
rules. Published correlation validity ranges are not checked; extrapolation
and coefficient limitations are recorded in [PLAN.md](../PLAN.md).

| Function pair | Arguments | Result (SI) |
|---|---|---|
| `slip_void_fraction`, `slip_void_fraction_f32` | x, phases, slip | unitless |
| `homogeneous_void_fraction`, `homogeneous_void_fraction_f32` | x, phases | unitless |
| `homogeneous_density`, `homogeneous_density_f32` | x, phases | kg/m³ |
| `mcadams_viscosity`, `mcadams_viscosity_f32` | x, phases | Pa s |
| `lockhart_martinelli_xtt`, `lockhart_martinelli_xtt_f32` | x, phases | unitless |
| `martinelli_parameter`, `martinelli_parameter_f32` | dp_liquid, dp_gas | unitless |
| `chisholm_liquid_multiplier`, `chisholm_liquid_multiplier_f32` | martinelli, c | unitless |
| `chisholm_gas_multiplier`, `chisholm_gas_multiplier_f32` | martinelli, c | unitless |
| `lockhart_martinelli_gradient`, `lockhart_martinelli_gradient_f32` | dp_liquid, dp_gas, c | Pa/m |
| `chisholm_b_coefficient`, `chisholm_b_coefficient_f32` | gamma, mass_flux | unitless |
| `chisholm_b_multiplier`, `chisholm_b_multiplier_f32` | x, dp_liquid_only, dp_gas_only, mass_flux | unitless |
| `chisholm_b_gradient`, `chisholm_b_gradient_f32` | x, dp_liquid_only, dp_gas_only, mass_flux | Pa/m |
| `drift_flux_quality`, `drift_flux_quality_f32` | alpha, phases, mass_flux, c0, drift_velocity | unitless |
| `total_superficial_velocity`, `total_superficial_velocity_f32` | x, phases, mass_flux | m/s |
| `superficial_gas_velocity`, `superficial_gas_velocity_f32` | x, phases, mass_flux | m/s |
| `superficial_liquid_velocity`, `superficial_liquid_velocity_f32` | x, phases, mass_flux | m/s |
| `equilibrium_quality`, `equilibrium_quality_f32` | enthalpy, h_liquid, h_gas | unitless |
| `slip_quality`, `slip_quality_f32` | alpha, phases, slip | unitless |
| `slip_ratio`, `slip_ratio_f32` | x, alpha, phases | unitless |
| `friedel_multiplier`, `friedel_multiplier_f32` | x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g | unitless |
| `two_phase_froude_number`, `two_phase_froude_number_f32` | mass_flux, density, diameter, g | unitless |
| `two_phase_weber_number`, `two_phase_weber_number_f32` | mass_flux, density, diameter, sigma | unitless |
| `friction_gradient`, `friction_gradient_f32` | darcy_f, mass_flux, diameter, density | Pa/m |
| `muller_steinhagen_heck_gradient`, `muller_steinhagen_heck_gradient_f32` | x, dp_liquid_only, dp_gas_only | Pa/m |
| `gronnerud_multiplier`, `gronnerud_multiplier_f32` | x, phases, mass_flux, diameter, g | unitless |
| `gronnerud_gradient`, `gronnerud_gradient_f32` | x, phases, dp_liquid_only, mass_flux, diameter, g | Pa/m |
| `void_weighted_density`, `void_weighted_density_f32` | alpha, phases | kg/m³ |
| `momentum_density`, `momentum_density_f32` | x, alpha, phases | kg/m³ |
| `acceleration_pressure_change`, `acceleration_pressure_change_f32` | mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out | Pa |
| `homogeneous_acceleration_pressure_change`, `homogeneous_acceleration_pressure_change_f32` | mass_flux, x_in, phases_in, x_out, phases_out | Pa |
| `hydrostatic_gradient`, `hydrostatic_gradient_f32` | alpha, phases, g, sin_angle | Pa/m (signed) |
| `gas_velocity`, `gas_velocity_f32` | x, alpha, phases, mass_flux | m/s |
| `liquid_velocity`, `liquid_velocity_f32` | x, alpha, phases, mass_flux | m/s |
| `drift_flux_void_fraction`, `drift_flux_void_fraction_f32` | x, phases, mass_flux, c0, drift_velocity | unitless |
| `rouhani_axelsson_void_fraction`, `rouhani_axelsson_void_fraction_f32` | x, phases, sigma, mass_flux, g | unitless |
| `gregory_scott_void_fraction`, `gregory_scott_void_fraction_f32` | x, phases | unitless |
| `nicklin_wilkes_davidson_void_fraction`, `nicklin_wilkes_davidson_void_fraction_f32` | x, phases, mass_flux, diameter, g | unitless |
| `dix_void_fraction`, `dix_void_fraction_f32` | x, phases, sigma, mass_flux, g | unitless |
| `rouhani_axelsson_2_void_fraction`, `rouhani_axelsson_2_void_fraction_f32` | x, phases, sigma, mass_flux, diameter, g | unitless |
| `zivi_void_fraction`, `zivi_void_fraction_f32` | x, phases | unitless |
| `chisholm_void_fraction`, `chisholm_void_fraction_f32` | x, phases | unitless |
| `smith_void_fraction`, `smith_void_fraction_f32` | x, phases | unitless |
| `armand_void_fraction`, `armand_void_fraction_f32` | x, phases | unitless |
| `lockhart_martinelli_void_fraction`, `lockhart_martinelli_void_fraction_f32` | x, phases | unitless |
| `fauske_void_fraction`, `fauske_void_fraction_f32` | x, phases | unitless |
| `huq_loth_void_fraction`, `huq_loth_void_fraction_f32` | x, phases | unitless |
| `baroczy_void_fraction`, `baroczy_void_fraction_f32` | x, phases | unitless |

## Errors

A failed C call throws an object derived from
`Math::RiceMath::FluidTwophase::Error`. Catch it with `eval`, save `$@`
immediately, and check `ref` and `->isa` before using its accessors, as in the
example. Unexpected exceptions should be rethrown. A malformed Perl phase
argument can cause a Perl error before the C call.

| Class suffix under `Math::RiceMath::FluidTwophase::Error::` | Meaning |
|---|---|
| `InvalidInput` | Nonfinite input or a failed domain check. |
| `NoValue` | No finite result, including overflow or Xtt at zero quality. |
| `NullPointer` | A required C pointer was null. |
| `Panic` | The std C library caught a Rust panic. |
| `UnknownError` | An unrecognized C status or core error variant. |
| `LibraryNotFound` | The selected shared library file was not found on import. |

C failures expose `status` (the complete code), `kind` (its low eight bits),
`kind_name`, `field`, `reason`, and `position` (zero-based argument index or
`undef` when unnamed). For an error within a phase hash, `position` identifies
the phase argument and `field` names the property. The optional accessors
`expected`, `found`, `index`, `expected_value`, and `found_value` return `undef`
unless the C detail record sets their validity bit. `message` and stringification
give readable text. Library-loading errors provide a message rather than C details.
Each call owns a separate detail record; the library keeps no error state.

## Lint and tests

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

## Example

[perl/examples/example.pl](../perl/examples/example.pl) uses illustrative SI
properties. Its five calls cover the basic, void-slip, gradient, separated-flow
and flow modules; one call uses f32. The final call catches an invalid quality.
The source and the output below are checked by `perl/t/20-docs.t`.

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
