package main;
use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use Test2::V0;
use Math::RiceMath::FluidTwophase ();

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path or croak "cannot open $path: $!";
    my $text = do { local $/ = undef; <$handle> };
    close $handle or croak "cannot close $path: $!";
    return $text;
}

# Given the document, when checked, then its source and all exports match the binding.
my $root    = File::Spec->rel2abs( dirname(__FILE__) . '/../..' );
my $page    = read_text("$root/docs/perl.md");
my $script  = read_text("$root/perl/examples/example.pl");
my @sources = $page =~ / ^ ```perl \n (.*?) ^ ``` $ /msgx;
is( \@sources, [$script], 'the Perl block equals the complete example script' );
my ($api) = $page =~ / ^ \#\# \s API \n (.*?) ^ \#\# \s Errors /msgx;
ok( defined $api, 'API table precedes Errors' );

for my $name (@Math::RiceMath::FluidTwophase::EXPORT_OK) {
    like( $api // q{}, qr/ ^ \| [^\n]* ` \Q$name\E ` /mx, "$name has an API table row" );
}

# Given the example, when run, then every output line equals the marked document block.
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my @blocks = $page =~ / \Q$marker\E \n+ ```text \n (.*?) ^ ``` $ /msgx;
is( scalar @blocks, 1, 'exactly one marked expected output block' );
ok( length( $blocks[0] // q{} ), 'expected output is nonempty' );
open my $child, '-|', $^X, '-I', "$root/perl/lib", "$root/perl/examples/example.pl"
    or croak "cannot run example: $!";
my @actual = <$child>;
close $child;
is( $?, 0, 'example exits successfully' );
my @expected = split /(?<=\n)/x, $blocks[0] // q{};
is( scalar @actual, scalar @expected, 'output line count' );

for my $index ( 0 .. $#expected ) {
    is( $actual[$index], $expected[$index], 'example output line ' . ( $index + 1 ) );
}
done_testing;
1;
