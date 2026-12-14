# Math::RiceMath::FluidTwophase

Calculate gas-liquid two-phase flow in pipes.
The module provides void fractions, mixture properties, pressure gradients,
phase velocities, quality, and slip ratios.
It calls the C library with FFI::Platypus 2.00 or later.
Use Perl 5.20 or later with double-precision numbers.

Get the C library for your platform from the
[prebuilt archives](https://github.com/ricemath/ricemath-fluid-twophase/releases).
Extract the archive.
Set `RICEMATH_FLUIDTWOPHASE_LIB` to the full path of its shared library.
Linux uses `.so`. macOS uses `.dylib`. Windows uses `.dll`.

Install the Perl module from CPAN when the release is available:

```sh
cpanm Math::RiceMath::FluidTwophase
```

The loader checks the environment override first.
It also accepts the old name `RICEMATH_FLUID_TWOPHASE_LIB`.
A missing explicit path causes an error.
It then checks optional `Alien::RiceMath`, installed share directories,
optional `FFI::CheckLib`, system library paths, and the repository build.
The optional modules are not required dependencies.
The Perl distribution does not include a native library.

```perl
use strict;
use warnings;
use Math::RiceMath::FluidTwophase qw(homogeneous_void_fraction);
my $phases = {
    rho_liquid => 1000, rho_gas => 1,
    mu_liquid => 0.001, mu_gas => 0.000018,
};
printf "void fraction: %.6f\n", homogeneous_void_fraction(0.01, $phases);
```

See the [Perl guide](https://github.com/ricemath/ricemath-fluid-twophase/blob/HEAD/docs/perl.md)
for all functions and errors.

Licensed under MIT OR Apache-2.0. See LICENSE.
