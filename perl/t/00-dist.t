package main;

use strict;
use warnings;

use Carp qw(croak);

use Test2::V0;
use File::Find ();

# The test runs from the repository root (prove -I perl/lib -r perl/t).
my $dir  = -d 'perl'      ? 'perl' : '.';
my $root = $dir eq 'perl' ? '.'    : '..';

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            ( my $rel = $File::Find::name ) =~ s{\A\Q$dir\E/}{}x;
            $on_disk{$rel} = 1;
        },
    },
    $dir,
);

open my $fh, '<', "$dir/MANIFEST" or croak "cannot open MANIFEST: $!";
my @listed = grep {length} map {s/\s+\z//rx} <$fh>;
close $fh;
my %listed = map { $_ => 1 } @listed;

is( [ grep { !$listed{$_} } sort keys %on_disk ], [], 'every file of perl/ is in MANIFEST' );
is( [ grep { !-f "$dir/$_" } @listed ],           [], 'every MANIFEST line exists' );

open my $cargo, '<', "$root/Cargo.toml" or croak "cannot open Cargo.toml: $!";
my $version;
while ( my $line = <$cargo> ) {
    if ( $line =~ m{\A version \s* = \s* "([^"]+)"}x ) { $version = $1; last }
}
close $cargo;

require Math::RiceMath::FluidTwophase;
is( $Math::RiceMath::FluidTwophase::VERSION, $version, 'VERSION equals Cargo.toml version' );
ok( Math::RiceMath::FluidTwophase->can('import'), 'the module loads' );

done_testing;

1;
