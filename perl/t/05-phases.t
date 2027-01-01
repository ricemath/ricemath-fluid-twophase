package main;
use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use Test2::V0;
use Math::RiceMath::FluidTwophase qw(phases_new);

my @fields = qw(rho_liquid rho_gas mu_liquid mu_gas);
my $data = File::Spec->catfile( dirname(__FILE__), '..', '..', 'tests', 'data', 'void_slip_2.tsv' );
skip_all('repository phase inputs required') if !-f $data;
open my $fh, '<', $data or croak "cannot open phase inputs: $!";
my @lines = <$fh>;
close $fh;
my $count = 0;

# Given generated phase inputs, construction preserves each field and produces usable properties.
for my $line (@lines) {
    next if $line =~ /\A\s*\#/x;
    my @columns = split /\t/x, $line;
    next if @columns < 3;
    my @args = split /\s+/x, $columns[1];
    next if @args != 5;
    my @values = @args[ 1 .. 4 ];
    my $phases = phases_new(@values);
    is( [ @{$phases}{@fields} ], [ map { 0 + $_ } @values ], 'constructor preserves phase fields' );
    my $direct = { map { $fields[$_] => $values[$_] } 0 .. $#fields };
    is( Math::RiceMath::FluidTwophase::homogeneous_density( $args[0], $phases ),
        Math::RiceMath::FluidTwophase::homogeneous_density( $args[0], $direct ),
        'constructed properties replay the plain call'
    );

    # Given invalid properties, the C constructor supplies the field and argument position.
    for my $index ( 0 .. $#fields ) {
        my @bad = @values;
        $bad[$index] = 0;
        my $error = dies { phases_new(@bad) };
        isa_ok( $error, ['Math::RiceMath::FluidTwophase::Error::InvalidInput'] );
        is( $error->field,    $fields[$index], 'invalid field' );
        is( $error->position, $index,          'C argument position' );
    }
    for my $index ( 1, 3 ) {
        my @bad = @values;
        $bad[$index] = $values[ $index - 1 ] * 2;
        my $error = dies { phases_new(@bad) };
        isa_ok( $error, ['Math::RiceMath::FluidTwophase::Error::InvalidInput'] );
        is( $error->field, $fields[$index], 'phase ordering checked' );
    }
    last if ++$count >= 8;
}
ok( $count > 0, 'replayed generated phase inputs' );
done_testing;
1;
