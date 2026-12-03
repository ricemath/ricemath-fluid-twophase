package Math::RiceMath::FluidTwophase::Error;
use strict;
use warnings;
use overload q{""} => 'message', fallback => 1;

sub status         { return $_[0]->{status} }
sub kind           { return $_[0]->{kind} }
sub kind_name      { return $_[0]->{kind_name} }
sub field          { return $_[0]->{field} }
sub reason         { return $_[0]->{reason} }
sub position       { return $_[0]->{position} }
sub expected       { return $_[0]->{expected} }
sub found          { return $_[0]->{found} }
sub index          { return $_[0]->{index} }
sub expected_value { return $_[0]->{expected_value} }
sub found_value    { return $_[0]->{found_value} }
sub message        { return $_[0]->{message} }

sub throw {
    my ( $class, %fields ) = @_;
    $fields{message} //= join q{: }, grep { defined && length } @fields{qw(kind_name field reason)};
    die bless \%fields, $class;
}

sub from_detail {
    my ( $class, $detail ) = @_;
    my @classes = qw(UnknownError InvalidInput NoValue NullPointer Panic UnknownError);
    my @names   = qw(ok invalid_input no_value null_pointer panic unknown_error);
    my $status  = $detail->code;
    my $kind    = $status % 256;
    my $field   = $detail->field;
    my $reason  = $detail->reason;
    $field  =~ s/\x00.*\z//sx;
    $reason =~ s/\x00.*\z//sx;
    my %fields = (
        status    => $status,
        kind      => $kind,
        kind_name => $names[$kind] // 'unknown',
        field     => $field,
        reason    => $reason,
        position  => $status > 255 ? int( $status / 256 ) - 1 : undef
    );
    my $bit = 1;

    for my $name (qw(expected found index expected_value found_value)) {
        $fields{$name} = $detail->$name() if $detail->set & $bit;
        $bit *= 2;
    }
    return ( $class . '::' . ( $classes[$kind] // 'UnknownError' ) )->throw(%fields);
}

package Math::RiceMath::FluidTwophase::Error::InvalidInput;
use parent -norequire, 'Math::RiceMath::FluidTwophase::Error';

package Math::RiceMath::FluidTwophase::Error::NoValue;
use parent -norequire, 'Math::RiceMath::FluidTwophase::Error';

package Math::RiceMath::FluidTwophase::Error::NullPointer;
use parent -norequire, 'Math::RiceMath::FluidTwophase::Error';

package Math::RiceMath::FluidTwophase::Error::Panic;
use parent -norequire, 'Math::RiceMath::FluidTwophase::Error';

package Math::RiceMath::FluidTwophase::Error::UnknownError;
use parent -norequire, 'Math::RiceMath::FluidTwophase::Error';

package Math::RiceMath::FluidTwophase::Error::LibraryNotFound;
use parent -norequire, 'Math::RiceMath::FluidTwophase::Error';

1;
__END__
=head1 NAME

Math::RiceMath::FluidTwophase::Error - Typed C error details

=head1 DESCRIPTION

Errors stringify to their message. Accessors return status, kind, kind_name,
field, reason and the zero-based position (undef for an unnamed error).
expected, found, index, expected_value and found_value are undef unless their
C detail validity bit is set. throw accepts named fields and throws an object.
InvalidInput, NoValue, NullPointer, Panic and UnknownError correspond to C kinds;
LibraryNotFound reports the attempted library locations.

=cut
