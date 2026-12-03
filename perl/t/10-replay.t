package main;
use strict;
use warnings;
use Test2::V0;
use File::Basename qw(dirname);
use File::Spec;
use lib File::Spec->catdir( dirname(__FILE__), q{lib} );
use Replay;

# Given no input variable, loading must fail with the variable named.
{
    local $ENV{RICEMATH_FLUID_TWOPHASE_RESULTS};
    delete $ENV{RICEMATH_FLUID_TWOPHASE_RESULTS};
    like(
        dies { Replay::read_results() },
        qr/RICEMATH_FLUID_TWOPHASE_RESULTS/x,
        q{missing results variable fails explicitly}
    );
}

# Given the native stream, every R line must match through the public Perl subs.
my ( $rows, $end ) = Replay::read_results();
require Math::RiceMath::FluidTwophase;
my ( %seen, %counts );
my $differences = 0;
for my $row ( @{$rows} ) {
    $seen{ $row->{precision} }{ $row->{function} }++;
    $counts{ $row->{precision} }++;
    my $problem = Replay::compare_call($row);
    next if !defined $problem;
    note("$row->{label} $row->{precision} function $row->{function}: $problem")
        if ++$differences <= 10;
}
note(
    scalar( @{$rows} )
        . " replayed lines; f64=$counts{f64}, f32=$counts{f32}; $differences differences" );
is( $differences, 0, q{all result bits, status codes and detail fields equal Rust} );

# Given a complete stream, its count equals END and each precision covers every function.
ok( @{$rows} > 0, q{stream has R lines} );
is( scalar @{$rows}, $end, q{R count equals END} );
my @names = Replay::function_names();
for my $precision (qw(f64 f32)) {
    for my $id ( 0 .. $#names ) {
        ok( $seen{$precision}{$id}, "$precision $names[$id] has a line" );
        my $name = $names[$id] . ( $precision eq q{f32} ? q{_f32} : q{} );
        ok( Math::RiceMath::FluidTwophase->can($name), "$name is public" );
    }
}
my @public = sort @Math::RiceMath::FluidTwophase::EXPORT_OK;
my @mapped = sort map { ( $_, $_ . q{_f32} ) } @names;
is( \@mapped, \@public, q{table covers precisely the public numeric API} );
done_testing;
1;
