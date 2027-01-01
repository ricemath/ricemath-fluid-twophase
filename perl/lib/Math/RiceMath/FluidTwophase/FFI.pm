package Math::RiceMath::FluidTwophase::FFI;
use strict;
use warnings;

use Carp           ();
use File::Basename qw(dirname);
use Scalar::Util   ();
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

sub library_names {
    my ($platform) = @_;
    return qw(ricemath_fluid_twophase_capi.dll libricemath_fluid_twophase_capi.dll)
        if $platform eq 'MSWin32';
    return ('libricemath_fluid_twophase_capi.dylib') if $platform eq 'darwin';
    return ('libricemath_fluid_twophase_capi.so');
}

sub _first_library {
    my ( $directories, $names ) = @_;
    for my $directory ( @{$directories} ) {
        next if ref $directory || !defined $directory || !length $directory;
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $directory, $name );
            return File::Spec->rel2abs($path) if -f $path;
        }
    }
    return;
}

sub alien_library {
    my $path;
    my $available = eval {
        require Alien::RiceMath;
        my @libraries = Alien::RiceMath->dynamic_libs;
        ($path) = grep { defined && !ref && -f } @libraries;
        1;
    };
    return $path if $available && defined $path;
    return;
}

sub checklib_library {
    my $path;
    my $available = eval {
        require FFI::CheckLib;
        $path = FFI::CheckLib::find_lib( lib => 'ricemath_fluid_twophase_capi' );
        1;
    };
    return $path if $available && defined $path && -f $path;
    return;
}

sub find_library {
    my ( $platform, $root ) = @_;
    $platform //= $^O;
    if ( !defined $root ) {
        $root = File::Spec->rel2abs( dirname(__FILE__) );
        $root = dirname($root) for 1 .. 5;
    }
    my @names   = library_names($platform);
    my $default = File::Spec->catfile( $root, 'target', 'release', $names[0] );

    # The old spelling remains supported for existing applications.
    for my $variable (qw(RICEMATH_FLUIDTWOPHASE_LIB RICEMATH_FLUID_TWOPHASE_LIB)) {
        my $override = $ENV{$variable};
        next                                  if !defined $override || !length $override;
        return File::Spec->rel2abs($override) if -f $override;
        Math::RiceMath::FluidTwophase::Error::LibraryNotFound->throw(
            message => "Library not found: $variable=$override; repository default=$default; "
                . 'get prebuilt archives at https://github.com/ricemath/ricemath-fluid-twophase/releases'
        );
    }
    my $path = alien_library();
    return $path if defined $path;
    my @shares
        = map { File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-FluidTwophase' ) }
        grep { !ref } @INC;
    $path = _first_library( \@shares, \@names );
    return $path if defined $path;
    $path = checklib_library();
    return $path if defined $path;
    my @variables   = $platform eq 'MSWin32' ? ('PATH') : qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
    my $separator   = $platform eq 'MSWin32' ? qr/;/x   : qr/:/x;
    my @directories = map { split $separator, $ENV{$_} // q{} } @variables;
    push @directories, qw(/usr/local/lib /usr/lib /opt/homebrew/lib);
    $path = _first_library( \@directories, \@names );
    return $path if defined $path;
    $path = _first_library( [ File::Spec->catdir( $root, 'target', 'release' ) ], \@names );
    return $path if defined $path;
    return Math::RiceMath::FluidTwophase::Error::LibraryNotFound->throw(
              message => 'Library not found: set RICEMATH_FLUIDTWOPHASE_LIB to '
            . join( ' or ', @names )
            . "; repository default=$default; "
            . 'get prebuilt archives at https://github.com/ricemath/ricemath-fluid-twophase/releases'
    );
}

sub load {
    my $path = find_library();
    _define_records();
    my $ffi = FFI::Platypus->new( api => 2 );
    $ffi->lib($path);
    return $ffi;
}

my @phase_fields = qw(rho_liquid rho_gas mu_liquid mu_gas);

sub _invalid {
    my (%fields) = @_;
    return Math::RiceMath::FluidTwophase::Error::InvalidInput->throw(
        status    => 1,
        kind      => 1,
        kind_name => 'invalid_input',
        %fields
    );
}

# Split one argument into (value, std_dev). Only a nonnumeric argument is inspected.
sub _split_measured {
    my ( $item, $name ) = @_;
    return ( $item, 0 ) if !ref $item;
    _invalid(
        field  => $name,
        reason => "RiceMath Uncertain object for $name refused: its correlations would be lost; "
            . 'pass { value => ..., std_dev => ... } and use the gradient for correlated inputs'
    ) if Scalar::Util::blessed($item);
    _invalid(
        field  => $name,
        reason => "$name must be a number or { value => ..., std_dev => ... }"
    ) if ref $item ne 'HASH' || !exists $item->{value};
    return ( $item->{value}, $item->{std_dev} // 0 );
}

# Flatten the arguments in plain order: values, deviations and input names.
sub _flatten {
    my ( $arguments, $values ) = @_;
    my ( @v, @s, @names );
    for my $i ( 0 .. $#{$arguments} ) {
        my $kind = $arguments->[$i];
        my $item = $values->[$i];
        if ( $kind =~ /\Aphases(_.*)?\z/x ) {
            my $suffix = $1 // q{};
            _invalid( field => $kind, reason => "$kind must be a hash reference" )
                if ref $item ne 'HASH';
            for my $field (@phase_fields) {
                my $name = $field . $suffix;
                _invalid( field => $name, reason => "$name is missing" ) if !exists $item->{$field};
                my ( $x, $d ) = _split_measured( $item->{$field}, $name );
                push @v,     $x;
                push @s,     $d;
                push @names, $name;
            }
        }
        else {
            my ( $x, $d ) = _split_measured( $item, $kind );
            push @v,     $x;
            push @s,     $d;
            push @names, $kind;
        }
    }
    return ( \@v, \@s, \@names );
}

sub _has_measured {
    my ( $arguments, $values ) = @_;
    for my $i ( 0 .. $#{$arguments} ) {
        my $item = $values->[$i];
        if ( $arguments->[$i] =~ /\Aphases/x ) {
            return 1 if ref $item eq 'HASH' && grep {ref} values %{$item};
        }
        elsif ( ref $item ) {
            return 1;
        }
    }
    return 0;
}

sub _note_warning {
    my ( $note, $names ) = @_;
    return if !$note;
    my $kind     = $note % 256;
    my $position = int( $note / 256 );
    my $input    = $position  ? $names->[ $position - 1 ] : undef;
    my $label    = $kind == 1 ? 'near_limit'              : 'unavailable';
    return { kind => $label, input => $input };
}

sub _attach_phases {
    my ($ffi) = @_;
    $ffi->attach(
        [ 'rm_fluidtwophase_phases_new' => 'Math::RiceMath::FluidTwophase::phases_new' ],
        [   ('double') x 4,
            'record(Math::RiceMath::FluidTwophase::FFI::Phases)*',
            'record(Math::RiceMath::FluidTwophase::FFI::Detail)*'
        ],
        'sint32',
        sub {
            my ( $native, @values ) = @_;
            my $out    = Math::RiceMath::FluidTwophase::FFI::Phases->new;
            my $detail = Math::RiceMath::FluidTwophase::FFI::Detail->new;
            my $status = $native->( @values, $out, $detail );
            Math::RiceMath::FluidTwophase::Error->from_detail($detail) if $status;
            return { map { $_ => $out->$_() } qw(rho_liquid rho_gas mu_liquid mu_gas) };
        }
    );
    return;
}

sub attach {
    my ( $ffi, $name, $c_name, $arguments, $small ) = @_;
    return _attach_phases($ffi) if $name eq 'phases_new';
    my $scalar      = $small ? 'float' : 'double';
    my $phase_class = __PACKAGE__ . ( $small ? '::PhasesF32' : '::Phases' );
    my @types       = map { /\Aphases/x ? "record($phase_class)*" : $scalar } @{$arguments};
    my $detail_type = 'record(Math::RiceMath::FluidTwophase::FFI::Detail)*';
    my $propagate;
    if ( $ffi->find_symbol( $c_name . '_propagate' ) ) {
        my $count = 0;
        $count += /\Aphases/x ? 4 : 1 for @{$arguments};
        my $fixed = $small ? 'float' : 'double';
        $ffi->attach(
            [ $c_name . '_propagate' => "Math::RiceMath::FluidTwophase::_propagate_$name" ],
            [   "${fixed}[$count]", "${fixed}[$count]", 'opaque',           "$fixed*",
                "$fixed*",          'sint32*',          "${fixed}[$count]", $detail_type
            ],
            'sint32'
        );
        $propagate = $count;
    }
    my $propagate_name = "Math::RiceMath::FluidTwophase::_propagate_$name";
    $ffi->attach(
        [ $c_name => "Math::RiceMath::FluidTwophase::$name" ],
        [ @types, "$scalar*", $detail_type ],
        'sint32',
        sub {
            my ( $native, @values ) = @_;
            if ( _has_measured( $arguments, \@values ) ) {
                return _measured_call( $name, $propagate_name, $arguments, \@values, $propagate );
            }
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

sub _measured_call {
    my ( $name, $propagate_name, $arguments, $values, $count ) = @_;
    my ( $v, $s, $names ) = _flatten( $arguments, $values );
    _invalid( field => $name, reason => "$name has no form for inputs with an uncertainty" )
        if !defined $count;
    my ( $value, $std_dev, $note ) = ( 0, 0, 0 );
    my $grad   = [ (0) x $count ];
    my $detail = Math::RiceMath::FluidTwophase::FFI::Detail->new;
    my $native = \&{$propagate_name};
    my $status = $native->( $v, $s, undef, \$value, \$std_dev, \$note, $grad, $detail );

    if ($status) {
        Math::RiceMath::FluidTwophase::Error->from_detail($detail) if $status != 6;
        my $reason = $detail->reason;
        $reason =~ s/\x00.*\z//sx;
        Math::RiceMath::FluidTwophase::Error::NoValue->throw(
            status    => $status,
            kind      => $status,
            kind_name => 'unavailable',
            field     => $name,
            reason    => length $reason ? $reason : 'unavailable: a nearby seam is a jump',
        );
    }
    my $warning = _note_warning( $note, $names );
    Carp::carp( 'near_limit: ' . ( $warning->{input} // $name ) )
        if $warning && $warning->{kind} eq 'near_limit';
    return {
        value       => $value,
        std_dev     => $std_dev,
        gradient    => $grad,
        warnings    => $warning ? [$warning] : [],
        unavailable => {},
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::FluidTwophase::FFI - Internal Platypus loader and C records

=head1 DESCRIPTION

Loads RICEMATH_FLUIDTWOPHASE_LIB when set. The legacy spelling
RICEMATH_FLUID_TWOPHASE_LIB is also accepted. Then searches Alien::RiceMath,
installed share directories, FFI::CheckLib, system paths and target/release.
Supports Linux .so, macOS .dylib and Windows .dll libraries. Each call owns its phase and detail records.
The phase records follow the C header; the shared error detail is 208 bytes.

=cut
