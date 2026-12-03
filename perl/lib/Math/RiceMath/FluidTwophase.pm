package Math::RiceMath::FluidTwophase;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::FluidTwophase - Two-phase flow correlations over the C library

=head1 SYNOPSIS

    use Math::RiceMath::FluidTwophase ();
    print "version $Math::RiceMath::FluidTwophase::VERSION\n";

=head1 DESCRIPTION

This module binds the C library of ricemath-fluid-twophase with FFI::Platypus.
Later versions add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
