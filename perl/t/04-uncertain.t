package main;
use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use Test2::V0;

BEGIN {
    require File::Basename;
    require File::Spec;
    my $root = File::Spec->catdir( File::Basename::dirname(__FILE__), '..', '..' );
    skip_all('repository checkout required') if !-e File::Spec->catfile( $root, '.git' );
}

BEGIN {
    my $have = eval { require FFI::Platypus; FFI::Platypus->VERSION('2.00'); 1 };
    skip_all('FFI::Platypus 2.00 is not installed') if !$have;
}
use Math::RiceMath::FluidTwophase ();

my $root        = File::Spec->rel2abs( dirname(__FILE__) . '/../..' );
my @phase_names = qw(rho_liquid rho_gas mu_liquid mu_gas);

# Rebuild the plain argument list of a function from the flat inputs of a reference row.
sub plain_arguments {
    my ( $name, @flat ) = @_;
    my @arguments;
    for my $kind ( @{ $Math::RiceMath::FluidTwophase::ARGUMENTS{$name} } ) {
        if ( $kind =~ /\Aphases/x ) {
            my %phases;
            @phases{@phase_names} = splice @flat, 0, 4;
            push @arguments, \%phases;
        }
        else { push @arguments, shift @flat }
    }
    return @arguments;
}

sub measured_phases {
    my ( $phases, $fraction ) = @_;
    return {
        map { $_ => { value => $phases->{$_}, std_dev => abs( $phases->{$_} ) * $fraction } }
            keys %{$phases}
    };
}

sub measured_call {
    my ( $fraction, @arguments ) = @_;
    return map {
        ref $_ ? measured_phases( $_, $fraction ) : { value => $_, std_dev => abs($_) * $fraction }
    } @arguments;
}

# Read the reference rows made by the oracle.
my @rows;
open my $handle, '<', "$root/tests/data/uncertain_reference.tsv"
    or croak "cannot open reference: $!";
my @lines = <$handle>;
close $handle or croak "cannot close reference: $!";
for my $line (@lines) {
    chomp $line;
    next if $line =~ /\A\#/x || !length $line;
    my ( $name, $n, @rest ) = split /\t/x, $line;
    push @rows,
        {
        name   => $name,
        n      => $n,
        inputs => [ @rest[ 0 .. $n - 1 ] ],
        value  => $rest[$n],
        grad   => [ @rest[ $n + 1 .. $n + $n ] ]
        };
}
ok( scalar @rows, 'reference rows read' );

# Scenario Perl reference calculations and Perl independent variance.
for my $row (@rows) {
    my $name     = $row->{name};
    my @plain    = plain_arguments( $name, @{ $row->{inputs} } );
    my $plain    = Math::RiceMath::FluidTwophase->can($name)->(@plain);
    my @flat_in  = @{ $row->{inputs} };
    my @measured = measured_call( 0.01, @plain );
    my $got      = Math::RiceMath::FluidTwophase->can($name)->(@measured);
    is( pack( 'd', $got->{value} ), pack( 'd', $plain ),
        "$name nominal bits match the plain call" );
    my @gradient = @{ $got->{gradient} };
    is( scalar @gradient, $row->{n}, "$name gradient has one entry per input" );
    my $variance = 0;

    for my $i ( 0 .. $#gradient ) {
        my $want  = $row->{grad}[$i];
        my $scale = abs($want) > 1e-12 ? abs($want) : 1e-12;
        ok( abs( $gradient[$i] - $want ) <= 1e-6 * $scale + 1e-12,
            "$name gradient $i matches the reference"
        ) or diag("got $gradient[$i] want $want");
        my $deviation = abs( $flat_in[$i] ) * 0.01;
        $variance += ( $gradient[$i] * $deviation )**2;
    }
    my $tolerance = 1e-9 * ( $variance ? sqrt $variance : 1 );
    ok( abs( $got->{std_dev} - sqrt $variance ) <= $tolerance,
        "$name std_dev is the independent variance"
    ) or diag( "got $got->{std_dev} want " . sqrt $variance );

    # All-exact calls give zero deviation.
    my @exact_arguments
        = map { ref $_ ? measured_phases( $_, 0 ) : { value => $_, std_dev => 0 } } @plain;
    my $zero = Math::RiceMath::FluidTwophase->can($name)->(@exact_arguments);
    is( $zero->{std_dev}, 0, "$name all-exact call has zero deviation" );
}

# Scenario Perl invalid inputs.
{
    my @arguments = plain_arguments( $rows[0]{name}, @{ $rows[0]{inputs} } );
    my $function  = Math::RiceMath::FluidTwophase->can( $rows[0]{name} );
    my $uncertain = bless { value => 1 }, 'Math::RiceMath::Uncertain';
    my $error     = dies { $function->( $uncertain, @arguments[ 1 .. $#arguments ] ) };
    like( "$error", qr/correlations\ would\ be\ lost/x, 'Uncertain object is refused' );
    for my $bad ( -1, 9**9**9, -sin( 9**9**9 ) ) {
        my @call  = @arguments;
        my $first = $bad == $bad ? $bad : 'nan';
        $call[0] = { value => $arguments[0], std_dev => $bad };
        my $failure = dies { $function->(@call) };
        ok( defined $failure, "std_dev $first is refused" );
        like( "$failure", qr/std_dev/x, 'the error names std_dev' ) if defined $failure;
    }
}

# Scenario Perl corners and jumps (seams from docs/uncertainty-scope.md).
{
    my @warnings;
    local $SIG{__WARN__} = sub { push @warnings, @_ };
    my $corner = Math::RiceMath::FluidTwophase::chisholm_b_coefficient( 5.0,
        { value => 500.0, std_dev => 10 } );
    ok( $corner->{std_dev} > 0,                   'corner gives a deviation' );
    ok( scalar( grep {/near_limit/x} @warnings ), 'corner warns near_limit' );
    my $error = dies {
        Math::RiceMath::FluidTwophase::chisholm_b_coefficient( { value => 9.5, std_dev => 0.5 },
            300.0 )
    };
    ok( defined $error, 'jump with no output left is an error' );
    like( "$error", qr/unavailable|jump|seam/xi, 'the error gives the reason' );
}

# Scenario Perl invalid input in the five functions of module basic.
{
    my %phases
        = ( rho_liquid => 958.35, rho_gas => 0.5975, mu_liquid => 2.82e-4, mu_gas => 1.227e-5 );
    my $measured = measured_phases( \%phases, 0.01 );
    for my $name (
        qw(slip_void_fraction homogeneous_void_fraction homogeneous_density
        mcadams_viscosity lockhart_martinelli_xtt)
        )
    {
        my @call = ( { value => 1.5, std_dev => 0.01 }, $measured );
        push @call, { value => 2, std_dev => 0.1 } if $name eq 'slip_void_fraction';
        my $failure = dies { Math::RiceMath::FluidTwophase->can($name)->(@call) };
        ok( defined $failure, "$name refuses x above 1 with an uncertain input" );
    }
}

done_testing;
1;
