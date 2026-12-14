package Math::RiceMath::FluidTwophase;
use strict;
use warnings;
use Exporter 'import';
use Math::RiceMath::FluidTwophase::FFI;
our $VERSION = 'v0.1.1';
our @EXPORT_OK;
my $ffi       = Math::RiceMath::FluidTwophase::FFI::load();
my @functions = map { [ split /\s+/x ] } split /\n/x, <<'FUNCTIONS';
slip_void_fraction rm_fluidtwophase_slip_void_fraction x phases slip
homogeneous_void_fraction rm_fluidtwophase_homogeneous_void_fraction x phases
homogeneous_density rm_fluidtwophase_homogeneous_density x phases
mcadams_viscosity rm_fluidtwophase_mcadams_viscosity x phases
lockhart_martinelli_xtt rm_fluidtwophase_lockhart_martinelli_xtt x phases
martinelli_parameter rm_fluidtwophase_martinelli_parameter dp_liquid dp_gas
chisholm_liquid_multiplier rm_fluidtwophase_chisholm_liquid_multiplier martinelli c
chisholm_gas_multiplier rm_fluidtwophase_chisholm_gas_multiplier martinelli c
lockhart_martinelli_gradient rm_fluidtwophase_lockhart_martinelli_gradient dp_liquid dp_gas c
chisholm_b_coefficient rm_fluidtwophase_chisholm_b_coefficient gamma mass_flux
chisholm_b_multiplier rm_fluidtwophase_chisholm_b_multiplier x dp_liquid_only dp_gas_only mass_flux
chisholm_b_gradient rm_fluidtwophase_chisholm_b_gradient x dp_liquid_only dp_gas_only mass_flux
drift_flux_quality rm_fluidtwophase_drift_flux_quality alpha phases mass_flux c0 drift_velocity
total_superficial_velocity rm_fluidtwophase_total_superficial_velocity x phases mass_flux
superficial_gas_velocity rm_fluidtwophase_superficial_gas_velocity x phases mass_flux
superficial_liquid_velocity rm_fluidtwophase_superficial_liquid_velocity x phases mass_flux
equilibrium_quality rm_fluidtwophase_equilibrium_quality enthalpy h_liquid h_gas
slip_quality rm_fluidtwophase_slip_quality alpha phases slip
slip_ratio rm_fluidtwophase_slip_ratio x alpha phases
friedel_multiplier rm_fluidtwophase_friedel_multiplier x phases sigma mass_flux diameter f_liquid_only f_gas_only g
two_phase_froude_number rm_fluidtwophase_two_phase_froude_number mass_flux density diameter g
two_phase_weber_number rm_fluidtwophase_two_phase_weber_number mass_flux density diameter sigma
friction_gradient rm_fluidtwophase_friction_gradient darcy_f mass_flux diameter density
muller_steinhagen_heck_gradient rm_fluidtwophase_muller_steinhagen_heck_gradient x dp_liquid_only dp_gas_only
gronnerud_multiplier rm_fluidtwophase_gronnerud_multiplier x phases mass_flux diameter g
gronnerud_gradient rm_fluidtwophase_gronnerud_gradient x phases dp_liquid_only mass_flux diameter g
void_weighted_density rm_fluidtwophase_void_weighted_density alpha phases
momentum_density rm_fluidtwophase_momentum_density x alpha phases
acceleration_pressure_change rm_fluidtwophase_acceleration_pressure_change mass_flux x_in alpha_in phases_in x_out alpha_out phases_out
homogeneous_acceleration_pressure_change rm_fluidtwophase_homogeneous_acceleration_pressure_change mass_flux x_in phases_in x_out phases_out
hydrostatic_gradient rm_fluidtwophase_hydrostatic_gradient alpha phases g sin_angle
gas_velocity rm_fluidtwophase_gas_velocity x alpha phases mass_flux
liquid_velocity rm_fluidtwophase_liquid_velocity x alpha phases mass_flux
drift_flux_void_fraction rm_fluidtwophase_drift_flux_void_fraction x phases mass_flux c0 drift_velocity
rouhani_axelsson_void_fraction rm_fluidtwophase_rouhani_axelsson_void_fraction x phases sigma mass_flux g
gregory_scott_void_fraction rm_fluidtwophase_gregory_scott_void_fraction x phases
nicklin_wilkes_davidson_void_fraction rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction x phases mass_flux diameter g
dix_void_fraction rm_fluidtwophase_dix_void_fraction x phases sigma mass_flux g
rouhani_axelsson_2_void_fraction rm_fluidtwophase_rouhani_axelsson_2_void_fraction x phases sigma mass_flux diameter g
zivi_void_fraction rm_fluidtwophase_zivi_void_fraction x phases
chisholm_void_fraction rm_fluidtwophase_chisholm_void_fraction x phases
smith_void_fraction rm_fluidtwophase_smith_void_fraction x phases
armand_void_fraction rm_fluidtwophase_armand_void_fraction x phases
lockhart_martinelli_void_fraction rm_fluidtwophase_lockhart_martinelli_void_fraction x phases
fauske_void_fraction rm_fluidtwophase_fauske_void_fraction x phases
huq_loth_void_fraction rm_fluidtwophase_huq_loth_void_fraction x phases
baroczy_void_fraction rm_fluidtwophase_baroczy_void_fraction x phases
FUNCTIONS

for my $row (@functions) {
    my ( $name, $c_name, @arguments ) = @{$row};
    for my $small ( 0, 1 ) {
        my $suffix = $small ? '_f32' : q{};
        Math::RiceMath::FluidTwophase::FFI::attach(
            $ffi,
            $name . $suffix,
            $c_name . $suffix,
            \@arguments, $small
        );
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

Each pair returns the named correlation in double or single precision.

=over 4

=item slip_void_fraction (x, phases, slip), slip_void_fraction_f32 (x, phases, slip)

=item homogeneous_void_fraction (x, phases), homogeneous_void_fraction_f32 (x, phases)

=item homogeneous_density (x, phases), homogeneous_density_f32 (x, phases)

=item mcadams_viscosity (x, phases), mcadams_viscosity_f32 (x, phases)

=item lockhart_martinelli_xtt (x, phases), lockhart_martinelli_xtt_f32 (x, phases)

=item martinelli_parameter (dp_liquid, dp_gas), martinelli_parameter_f32 (dp_liquid, dp_gas)

=item chisholm_liquid_multiplier (martinelli, c), chisholm_liquid_multiplier_f32 (martinelli, c)

=item chisholm_gas_multiplier (martinelli, c), chisholm_gas_multiplier_f32 (martinelli, c)

=item lockhart_martinelli_gradient (dp_liquid, dp_gas, c), lockhart_martinelli_gradient_f32 (dp_liquid, dp_gas, c)

=item chisholm_b_coefficient (gamma, mass_flux), chisholm_b_coefficient_f32 (gamma, mass_flux)

=item chisholm_b_multiplier (x, dp_liquid_only, dp_gas_only, mass_flux), chisholm_b_multiplier_f32 (x, dp_liquid_only, dp_gas_only, mass_flux)

=item chisholm_b_gradient (x, dp_liquid_only, dp_gas_only, mass_flux), chisholm_b_gradient_f32 (x, dp_liquid_only, dp_gas_only, mass_flux)

=item drift_flux_quality (alpha, phases, mass_flux, c0, drift_velocity), drift_flux_quality_f32 (alpha, phases, mass_flux, c0, drift_velocity)

=item total_superficial_velocity (x, phases, mass_flux), total_superficial_velocity_f32 (x, phases, mass_flux)

=item superficial_gas_velocity (x, phases, mass_flux), superficial_gas_velocity_f32 (x, phases, mass_flux)

=item superficial_liquid_velocity (x, phases, mass_flux), superficial_liquid_velocity_f32 (x, phases, mass_flux)

=item equilibrium_quality (enthalpy, h_liquid, h_gas), equilibrium_quality_f32 (enthalpy, h_liquid, h_gas)

=item slip_quality (alpha, phases, slip), slip_quality_f32 (alpha, phases, slip)

=item slip_ratio (x, alpha, phases), slip_ratio_f32 (x, alpha, phases)

=item friedel_multiplier (x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g), friedel_multiplier_f32 (x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g)

=item two_phase_froude_number (mass_flux, density, diameter, g), two_phase_froude_number_f32 (mass_flux, density, diameter, g)

=item two_phase_weber_number (mass_flux, density, diameter, sigma), two_phase_weber_number_f32 (mass_flux, density, diameter, sigma)

=item friction_gradient (darcy_f, mass_flux, diameter, density), friction_gradient_f32 (darcy_f, mass_flux, diameter, density)

=item muller_steinhagen_heck_gradient (x, dp_liquid_only, dp_gas_only), muller_steinhagen_heck_gradient_f32 (x, dp_liquid_only, dp_gas_only)

=item gronnerud_multiplier (x, phases, mass_flux, diameter, g), gronnerud_multiplier_f32 (x, phases, mass_flux, diameter, g)

=item gronnerud_gradient (x, phases, dp_liquid_only, mass_flux, diameter, g), gronnerud_gradient_f32 (x, phases, dp_liquid_only, mass_flux, diameter, g)

=item void_weighted_density (alpha, phases), void_weighted_density_f32 (alpha, phases)

=item momentum_density (x, alpha, phases), momentum_density_f32 (x, alpha, phases)

=item acceleration_pressure_change (mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out), acceleration_pressure_change_f32 (mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out)

=item homogeneous_acceleration_pressure_change (mass_flux, x_in, phases_in, x_out, phases_out), homogeneous_acceleration_pressure_change_f32 (mass_flux, x_in, phases_in, x_out, phases_out)

=item hydrostatic_gradient (alpha, phases, g, sin_angle), hydrostatic_gradient_f32 (alpha, phases, g, sin_angle)

=item gas_velocity (x, alpha, phases, mass_flux), gas_velocity_f32 (x, alpha, phases, mass_flux)

=item liquid_velocity (x, alpha, phases, mass_flux), liquid_velocity_f32 (x, alpha, phases, mass_flux)

=item drift_flux_void_fraction (x, phases, mass_flux, c0, drift_velocity), drift_flux_void_fraction_f32 (x, phases, mass_flux, c0, drift_velocity)

=item rouhani_axelsson_void_fraction (x, phases, sigma, mass_flux, g), rouhani_axelsson_void_fraction_f32 (x, phases, sigma, mass_flux, g)

=item gregory_scott_void_fraction (x, phases), gregory_scott_void_fraction_f32 (x, phases)

=item nicklin_wilkes_davidson_void_fraction (x, phases, mass_flux, diameter, g), nicklin_wilkes_davidson_void_fraction_f32 (x, phases, mass_flux, diameter, g)

=item dix_void_fraction (x, phases, sigma, mass_flux, g), dix_void_fraction_f32 (x, phases, sigma, mass_flux, g)

=item rouhani_axelsson_2_void_fraction (x, phases, sigma, mass_flux, diameter, g), rouhani_axelsson_2_void_fraction_f32 (x, phases, sigma, mass_flux, diameter, g)

=item zivi_void_fraction (x, phases), zivi_void_fraction_f32 (x, phases)

=item chisholm_void_fraction (x, phases), chisholm_void_fraction_f32 (x, phases)

=item smith_void_fraction (x, phases), smith_void_fraction_f32 (x, phases)

=item armand_void_fraction (x, phases), armand_void_fraction_f32 (x, phases)

=item lockhart_martinelli_void_fraction (x, phases), lockhart_martinelli_void_fraction_f32 (x, phases)

=item fauske_void_fraction (x, phases), fauske_void_fraction_f32 (x, phases)

=item huq_loth_void_fraction (x, phases), huq_loth_void_fraction_f32 (x, phases)

=item baroczy_void_fraction (x, phases), baroczy_void_fraction_f32 (x, phases)

=back

=head1 ERRORS

A nonzero C status throws a Math::RiceMath::FluidTwophase::Error subclass:
InvalidInput, NoValue, NullPointer, Panic or UnknownError. Each object provides
status, kind, kind_name, field, reason and position; optional numeric details
are present only when set by C. Stringification returns a readable message.
LibraryNotFound names RICEMATH_FLUIDTWOPHASE_LIB, the platform filename,
and the prebuilt archive URL. The legacy RICEMATH_FLUID_TWOPHASE_LIB override
is also accepted.
Each invocation uses a separate caller-owned detail record.

=head1 LICENSE

MIT OR Apache-2.0

=cut
