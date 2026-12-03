package Math::RiceMath::FluidTwophase::FFI;
use strict;
use warnings;

use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::FluidTwophase::Error;

my $records_ready;

# FFI::Platypus is loaded when the library is first used, so the file compiles without it.
sub _define_records {
    return if $records_ready;
    require FFI::Platypus;
    FFI::Platypus->VERSION('2.00');
    require FFI::Platypus::Record;
    my @phase = qw(rho_liquid rho_gas mu_liquid mu_gas);
    my @detail;
    push @detail, 'sint32',     'code',           'uint32',      'set';
    push @detail, 'uint64',     'expected',       'uint64',      'found', 'uint64', 'index';
    push @detail, 'double',     'expected_value', 'double',      'found_value';
    push @detail, 'string(32)', 'field',          'string(128)', 'reason';
    {

        package Math::RiceMath::FluidTwophase::FFI::Phases;    ## no critic (Modules::ProhibitMultiplePackages) -- Record layout binds to the calling package.
        FFI::Platypus::Record::record_layout_1( map { ( 'double', $_ ) } @phase );
    }
    {

        package Math::RiceMath::FluidTwophase::FFI::PhasesF32;    ## no critic (Modules::ProhibitMultiplePackages) -- Record layout binds to the calling package.
        FFI::Platypus::Record::record_layout_1( map { ( 'float', $_ ) } @phase );
    }
    {

        package Math::RiceMath::FluidTwophase::FFI::Detail;       ## no critic (Modules::ProhibitMultiplePackages) -- Record layout binds to the calling package.
        FFI::Platypus::Record::record_layout_1(@detail);
    }
    $records_ready = 1;
    return;
}

sub load {
    _define_records();
    my $root = File::Spec->rel2abs( dirname(__FILE__) );
    $root = dirname($root) for 1 .. 5;
    my $suffix  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $default = File::Spec->catfile( $root, 'target', 'release',
        "libricemath_fluid_twophase_capi.$suffix" );
    my $override = $ENV{RICEMATH_FLUID_TWOPHASE_LIB};
    my $path     = defined $override ? $override : $default;
    if ( !-f $path ) {
        Math::RiceMath::FluidTwophase::Error::LibraryNotFound->throw(
                  message => 'Library not found: RICEMATH_FLUID_TWOPHASE_LIB='
                . ( $override // '(unset)' )
                . "; repository default=$default" );
    }
    my $ffi = FFI::Platypus->new( api => 2 );
    $ffi->lib($path);
    return $ffi;
}

sub attach {
    my ( $ffi, $name, $c_name, $arguments, $small ) = @_;
    my $scalar      = $small ? 'float' : 'double';
    my $phase_class = __PACKAGE__ . ( $small ? '::PhasesF32' : '::Phases' );
    my @types       = map { /\Aphases/x ? "record($phase_class)*" : $scalar } @{$arguments};
    $ffi->attach(
        [ $c_name => "Math::RiceMath::FluidTwophase::$name" ],
        [ @types, "$scalar*", 'record(Math::RiceMath::FluidTwophase::FFI::Detail)*' ],
        'sint32',
        sub {
            my ( $native, @values ) = @_;
            for my $i ( 0 .. $#{$arguments} ) {
                next if $arguments->[$i] !~ /\Aphases/x;
                $values[$i] = $phase_class->new( %{ $values[$i] } );
            }
            my $out    = 0;
            my $detail = Math::RiceMath::FluidTwophase::FFI::Detail->new;
            my $status = $native->( @values, \$out, $detail );
            Math::RiceMath::FluidTwophase::Error->from_detail($detail) if $status;
            return $out;
        }
    );
    return;
}
1;
__END__
=head1 NAME

Math::RiceMath::FluidTwophase::FFI - Internal Platypus loader and C records

=head1 DESCRIPTION

Loads RICEMATH_FLUID_TWOPHASE_LIB when set, otherwise the shared library under
target/release at the repository root. Each call owns its phase and detail records.
The phase records follow the C header; the shared error detail is 208 bytes.

=cut
