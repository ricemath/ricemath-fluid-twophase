package Math::RiceMath::FluidTwophase;
use strict;
use warnings;
use Exporter 'import';
use Math::RiceMath::FluidTwophase::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
my $ffi = Math::RiceMath::FluidTwophase::FFI::load();
my @functions = (
    ['slip_void_fraction', 'rm_fluidtwophase_slip_void_fraction', [qw(x phases slip)]],
    ['homogeneous_void_fraction', 'rm_fluidtwophase_homogeneous_void_fraction', [qw(x phases)]],
    ['homogeneous_density', 'rm_fluidtwophase_homogeneous_density', [qw(x phases)]],
    ['mcadams_viscosity', 'rm_fluidtwophase_mcadams_viscosity', [qw(x phases)]],
    ['lockhart_martinelli_xtt', 'rm_fluidtwophase_lockhart_martinelli_xtt', [qw(x phases)]],
    ['martinelli_parameter', 'rm_fluidtwophase_martinelli_parameter', [qw(dp_liquid dp_gas)]],
    ['chisholm_liquid_multiplier', 'rm_fluidtwophase_chisholm_liquid_multiplier', [qw(martinelli c)]],
    ['chisholm_gas_multiplier', 'rm_fluidtwophase_chisholm_gas_multiplier', [qw(martinelli c)]],
    ['lockhart_martinelli_gradient', 'rm_fluidtwophase_lockhart_martinelli_gradient', [qw(dp_liquid dp_gas c)]],
    ['chisholm_b_coefficient', 'rm_fluidtwophase_chisholm_b_coefficient', [qw(gamma mass_flux)]],
    ['chisholm_b_multiplier', 'rm_fluidtwophase_chisholm_b_multiplier', [qw(x dp_liquid_only dp_gas_only mass_flux)]],
    ['chisholm_b_gradient', 'rm_fluidtwophase_chisholm_b_gradient', [qw(x dp_liquid_only dp_gas_only mass_flux)]],
    ['drift_flux_quality', 'rm_fluidtwophase_drift_flux_quality', [qw(alpha phases mass_flux c0 drift_velocity)]],
    ['total_superficial_velocity', 'rm_fluidtwophase_total_superficial_velocity', [qw(x phases mass_flux)]],
    ['superficial_gas_velocity', 'rm_fluidtwophase_superficial_gas_velocity', [qw(x phases mass_flux)]],
    ['superficial_liquid_velocity', 'rm_fluidtwophase_superficial_liquid_velocity', [qw(x phases mass_flux)]],
    ['equilibrium_quality', 'rm_fluidtwophase_equilibrium_quality', [qw(enthalpy h_liquid h_gas)]],
    ['slip_quality', 'rm_fluidtwophase_slip_quality', [qw(alpha phases slip)]],
    ['slip_ratio', 'rm_fluidtwophase_slip_ratio', [qw(x alpha phases)]],
    ['friedel_multiplier', 'rm_fluidtwophase_friedel_multiplier', [qw(x phases sigma mass_flux diameter f_liquid_only f_gas_only g)]],
    ['two_phase_froude_number', 'rm_fluidtwophase_two_phase_froude_number', [qw(mass_flux density diameter g)]],
    ['two_phase_weber_number', 'rm_fluidtwophase_two_phase_weber_number', [qw(mass_flux density diameter sigma)]],
);
for my $row (@functions) {
    my ($name, $c_name, $arguments) = @{$row};
    for my $small (0, 1) {
        my $suffix = $small ? '_f32' : q{};
        Math::RiceMath::FluidTwophase::FFI::attach($ffi, $name . $suffix,
            $c_name . $suffix, $arguments, $small);
        push @EXPORT_OK, $name . $suffix;
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::FluidTwophase - Two-phase flow correlations over the C library

=head1 SYNOPSIS

    use Math::RiceMath::FluidTwophase qw(homogeneous_density);
    my $rho = homogeneous_density(0.3, {
        rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.00001,
    });

=head1 DESCRIPTION

Functions follow the Rust argument order and use consistent units. Pass phases
as a hash reference with rho_liquid, rho_gas, mu_liquid and mu_gas. Results are
numbers; the _f32 functions round inputs and results to single precision.
Nothing is exported by default. All functions below may be imported explicitly.

=head1 FUNCTIONS

=head2 slip_void_fraction (x, phases, slip)

Returns the C library result for C<slip_void_fraction> in double precision.

=head2 slip_void_fraction_f32 (x, phases, slip)

Returns the C library result for C<slip_void_fraction> in single precision.

=head2 homogeneous_void_fraction (x, phases)

Returns the C library result for C<homogeneous_void_fraction> in double precision.

=head2 homogeneous_void_fraction_f32 (x, phases)

Returns the C library result for C<homogeneous_void_fraction> in single precision.

=head2 homogeneous_density (x, phases)

Returns the C library result for C<homogeneous_density> in double precision.

=head2 homogeneous_density_f32 (x, phases)

Returns the C library result for C<homogeneous_density> in single precision.

=head2 mcadams_viscosity (x, phases)

Returns the C library result for C<mcadams_viscosity> in double precision.

=head2 mcadams_viscosity_f32 (x, phases)

Returns the C library result for C<mcadams_viscosity> in single precision.

=head2 lockhart_martinelli_xtt (x, phases)

Returns the C library result for C<lockhart_martinelli_xtt> in double precision.

=head2 lockhart_martinelli_xtt_f32 (x, phases)

Returns the C library result for C<lockhart_martinelli_xtt> in single precision.

=head2 martinelli_parameter (dp_liquid, dp_gas)

Returns the C library result for C<martinelli_parameter> in double precision.

=head2 martinelli_parameter_f32 (dp_liquid, dp_gas)

Returns the C library result for C<martinelli_parameter> in single precision.

=head2 chisholm_liquid_multiplier (martinelli, c)

Returns the C library result for C<chisholm_liquid_multiplier> in double precision.

=head2 chisholm_liquid_multiplier_f32 (martinelli, c)

Returns the C library result for C<chisholm_liquid_multiplier> in single precision.

=head2 chisholm_gas_multiplier (martinelli, c)

Returns the C library result for C<chisholm_gas_multiplier> in double precision.

=head2 chisholm_gas_multiplier_f32 (martinelli, c)

Returns the C library result for C<chisholm_gas_multiplier> in single precision.

=head2 lockhart_martinelli_gradient (dp_liquid, dp_gas, c)

Returns the C library result for C<lockhart_martinelli_gradient> in double precision.

=head2 lockhart_martinelli_gradient_f32 (dp_liquid, dp_gas, c)

Returns the C library result for C<lockhart_martinelli_gradient> in single precision.

=head2 chisholm_b_coefficient (gamma, mass_flux)

Returns the C library result for C<chisholm_b_coefficient> in double precision.

=head2 chisholm_b_coefficient_f32 (gamma, mass_flux)

Returns the C library result for C<chisholm_b_coefficient> in single precision.

=head2 chisholm_b_multiplier (x, dp_liquid_only, dp_gas_only, mass_flux)

Returns the C library result for C<chisholm_b_multiplier> in double precision.

=head2 chisholm_b_multiplier_f32 (x, dp_liquid_only, dp_gas_only, mass_flux)

Returns the C library result for C<chisholm_b_multiplier> in single precision.

=head2 chisholm_b_gradient (x, dp_liquid_only, dp_gas_only, mass_flux)

Returns the C library result for C<chisholm_b_gradient> in double precision.

=head2 chisholm_b_gradient_f32 (x, dp_liquid_only, dp_gas_only, mass_flux)

Returns the C library result for C<chisholm_b_gradient> in single precision.

=head2 drift_flux_quality (alpha, phases, mass_flux, c0, drift_velocity)

Returns the C library result for C<drift_flux_quality> in double precision.

=head2 drift_flux_quality_f32 (alpha, phases, mass_flux, c0, drift_velocity)

Returns the C library result for C<drift_flux_quality> in single precision.

=head2 total_superficial_velocity (x, phases, mass_flux)

Returns the C library result for C<total_superficial_velocity> in double precision.

=head2 total_superficial_velocity_f32 (x, phases, mass_flux)

Returns the C library result for C<total_superficial_velocity> in single precision.

=head2 superficial_gas_velocity (x, phases, mass_flux)

Returns the C library result for C<superficial_gas_velocity> in double precision.

=head2 superficial_gas_velocity_f32 (x, phases, mass_flux)

Returns the C library result for C<superficial_gas_velocity> in single precision.

=head2 superficial_liquid_velocity (x, phases, mass_flux)

Returns the C library result for C<superficial_liquid_velocity> in double precision.

=head2 superficial_liquid_velocity_f32 (x, phases, mass_flux)

Returns the C library result for C<superficial_liquid_velocity> in single precision.

=head2 equilibrium_quality (enthalpy, h_liquid, h_gas)

Returns the C library result for C<equilibrium_quality> in double precision.

=head2 equilibrium_quality_f32 (enthalpy, h_liquid, h_gas)

Returns the C library result for C<equilibrium_quality> in single precision.

=head2 slip_quality (alpha, phases, slip)

Returns the C library result for C<slip_quality> in double precision.

=head2 slip_quality_f32 (alpha, phases, slip)

Returns the C library result for C<slip_quality> in single precision.

=head2 slip_ratio (x, alpha, phases)

Returns the C library result for C<slip_ratio> in double precision.

=head2 slip_ratio_f32 (x, alpha, phases)

Returns the C library result for C<slip_ratio> in single precision.

=head2 friedel_multiplier (x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g)

Returns the C library result for C<friedel_multiplier> in double precision.

=head2 friedel_multiplier_f32 (x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g)

Returns the C library result for C<friedel_multiplier> in single precision.

=head2 two_phase_froude_number (mass_flux, density, diameter, g)

Returns the C library result for C<two_phase_froude_number> in double precision.

=head2 two_phase_froude_number_f32 (mass_flux, density, diameter, g)

Returns the C library result for C<two_phase_froude_number> in single precision.

=head2 two_phase_weber_number (mass_flux, density, diameter, sigma)

Returns the C library result for C<two_phase_weber_number> in double precision.

=head2 two_phase_weber_number_f32 (mass_flux, density, diameter, sigma)

Returns the C library result for C<two_phase_weber_number> in single precision.

=head1 ERRORS

A nonzero C status throws a Math::RiceMath::FluidTwophase::Error subclass:
InvalidInput, NoValue, NullPointer, Panic or UnknownError. Each object provides
status, kind, kind_name, field, reason and position; optional numeric details
are present only when set by C. Stringification returns a readable message.
LibraryNotFound names the environment override and repository library path.
Each invocation uses a separate caller-owned detail record.

=head1 LICENSE

MIT OR Apache-2.0

=cut
