package main;
use strict;
use warnings;
use Carp qw(croak);
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use Test2::V0;
use Math::RiceMath::FluidTwophase::FFI;
use version ();

my $loader = 'Math::RiceMath::FluidTwophase::FFI';
# Given a platform, when filenames are selected, then its native suffix is used.
is( [ $loader->can('_library_names')->('MSWin32') ],
    [qw(ricemath_fluid_twophase_capi.dll libricemath_fluid_twophase_capi.dll)], 'Windows names' );
is( [ $loader->can('_library_names')->('darwin') ],
    ['libricemath_fluid_twophase_capi.dylib'], 'macOS name' );
is( [ $loader->can('_library_names')->('linux') ],
    ['libricemath_fluid_twophase_capi.so'], 'Linux name' );

# Given an explicit missing override, when resolved, then no fallback masks the error.
{
    local $ENV{RICEMATH_FLUIDTWOPHASE_LIB} = 'missing-smoke-library';
    my $error = dies { Math::RiceMath::FluidTwophase::FFI::load() };
    isa_ok( $error, ['Math::RiceMath::FluidTwophase::Error::LibraryNotFound'] );
    like( "$error", qr/RICEMATH_FLUIDTWOPHASE_LIB=missing-smoke-library/x, 'override is named' );
    like( "$error", qr{https://github[.]com/ricemath/ricemath-fluid-twophase/releases}x,
        'prebuilt archive location is named' );
}

# Given a bare CPAN host, when the native library is absent, then only live calls skip.
my $path;
my $missing = dies { $path = Math::RiceMath::FluidTwophase::FFI::_find_library() };
SKIP: {
    if ($missing) {
        isa_ok( $missing, ['Math::RiceMath::FluidTwophase::Error::LibraryNotFound'] );
        diag "$missing";
        skip 'native library is not installed', 4;
    }
    require Math::RiceMath::FluidTwophase;
    ok( version::is_strict($Math::RiceMath::FluidTwophase::VERSION), 'strict v-string version' );
    my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.00001 };
    is( Math::RiceMath::FluidTwophase::homogeneous_density(0, $phases),
        $phases->{rho_liquid}, 'liquid endpoint density' );
    is( Math::RiceMath::FluidTwophase::homogeneous_void_fraction(1, $phases),
        1, 'gas endpoint void fraction' );
    is( Math::RiceMath::FluidTwophase::equilibrium_quality(10, 10, 20),
        0, 'liquid endpoint quality' );
}
done_testing;
1;
