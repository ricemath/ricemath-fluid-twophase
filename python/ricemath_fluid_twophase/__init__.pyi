# Copyright (c) 2026 Kevin J. Rice
import enum

__version__: str

class ErrorKind(enum.IntEnum):
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5

class FluidTwophaseError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None
    def __init__(self, status: int, detail: object) -> None: ...

class InvalidInputError(FluidTwophaseError, ValueError): ...
class NoValueError(FluidTwophaseError, ArithmeticError): ...
class NullPointerError(FluidTwophaseError, ValueError): ...
class PanicError(FluidTwophaseError): ...
class UnknownError(FluidTwophaseError): ...
class LibraryNotFoundError(OSError): ...

class Phases:
    rho_liquid: float
    rho_gas: float
    mu_liquid: float
    mu_gas: float
    def __init__(
        self,
        rho_liquid: float,
        rho_gas: float,
        mu_liquid: float,
        mu_gas: float,
    ) -> None: ...

def slip_void_fraction(x: float, phases: Phases, slip: float) -> float: ...
def slip_void_fraction_f32(x: float, phases: Phases, slip: float) -> float: ...
def homogeneous_void_fraction(x: float, phases: Phases) -> float: ...
def homogeneous_void_fraction_f32(x: float, phases: Phases) -> float: ...
def homogeneous_density(x: float, phases: Phases) -> float: ...
def homogeneous_density_f32(x: float, phases: Phases) -> float: ...
def mcadams_viscosity(x: float, phases: Phases) -> float: ...
def mcadams_viscosity_f32(x: float, phases: Phases) -> float: ...
def lockhart_martinelli_xtt(x: float, phases: Phases) -> float: ...
def lockhart_martinelli_xtt_f32(x: float, phases: Phases) -> float: ...
def martinelli_parameter(dp_liquid: float, dp_gas: float) -> float: ...
def martinelli_parameter_f32(dp_liquid: float, dp_gas: float) -> float: ...
def chisholm_liquid_multiplier(martinelli: float, c: float) -> float: ...
def chisholm_liquid_multiplier_f32(martinelli: float, c: float) -> float: ...
def chisholm_gas_multiplier(martinelli: float, c: float) -> float: ...
def chisholm_gas_multiplier_f32(martinelli: float, c: float) -> float: ...
def lockhart_martinelli_gradient(dp_liquid: float, dp_gas: float, c: float) -> float: ...
def lockhart_martinelli_gradient_f32(dp_liquid: float, dp_gas: float, c: float) -> float: ...
def chisholm_b_coefficient(gamma: float, mass_flux: float) -> float: ...
def chisholm_b_coefficient_f32(gamma: float, mass_flux: float) -> float: ...
def chisholm_b_multiplier(
    x: float,
    dp_liquid_only: float,
    dp_gas_only: float,
    mass_flux: float,
) -> float: ...
def chisholm_b_multiplier_f32(
    x: float,
    dp_liquid_only: float,
    dp_gas_only: float,
    mass_flux: float,
) -> float: ...
def chisholm_b_gradient(
    x: float,
    dp_liquid_only: float,
    dp_gas_only: float,
    mass_flux: float,
) -> float: ...
def chisholm_b_gradient_f32(
    x: float,
    dp_liquid_only: float,
    dp_gas_only: float,
    mass_flux: float,
) -> float: ...
def drift_flux_quality(
    alpha: float,
    phases: Phases,
    mass_flux: float,
    c0: float,
    drift_velocity: float,
) -> float: ...
def drift_flux_quality_f32(
    alpha: float,
    phases: Phases,
    mass_flux: float,
    c0: float,
    drift_velocity: float,
) -> float: ...
def total_superficial_velocity(x: float, phases: Phases, mass_flux: float) -> float: ...
def total_superficial_velocity_f32(x: float, phases: Phases, mass_flux: float) -> float: ...
def superficial_gas_velocity(x: float, phases: Phases, mass_flux: float) -> float: ...
def superficial_gas_velocity_f32(x: float, phases: Phases, mass_flux: float) -> float: ...
def superficial_liquid_velocity(x: float, phases: Phases, mass_flux: float) -> float: ...
def superficial_liquid_velocity_f32(x: float, phases: Phases, mass_flux: float) -> float: ...
def equilibrium_quality(enthalpy: float, h_liquid: float, h_gas: float) -> float: ...
def equilibrium_quality_f32(enthalpy: float, h_liquid: float, h_gas: float) -> float: ...
def slip_quality(alpha: float, phases: Phases, slip: float) -> float: ...
def slip_quality_f32(alpha: float, phases: Phases, slip: float) -> float: ...
def slip_ratio(x: float, alpha: float, phases: Phases) -> float: ...
def slip_ratio_f32(x: float, alpha: float, phases: Phases) -> float: ...
def friedel_multiplier(
    x: float,
    phases: Phases,
    sigma: float,
    mass_flux: float,
    diameter: float,
    f_liquid_only: float,
    f_gas_only: float,
    g: float,
) -> float: ...
def friedel_multiplier_f32(
    x: float,
    phases: Phases,
    sigma: float,
    mass_flux: float,
    diameter: float,
    f_liquid_only: float,
    f_gas_only: float,
    g: float,
) -> float: ...
def two_phase_froude_number(
    mass_flux: float,
    density: float,
    diameter: float,
    g: float,
) -> float: ...
def two_phase_froude_number_f32(
    mass_flux: float,
    density: float,
    diameter: float,
    g: float,
) -> float: ...
def two_phase_weber_number(
    mass_flux: float,
    density: float,
    diameter: float,
    sigma: float,
) -> float: ...
def two_phase_weber_number_f32(
    mass_flux: float,
    density: float,
    diameter: float,
    sigma: float,
) -> float: ...
def friction_gradient(
    darcy_f: float,
    mass_flux: float,
    diameter: float,
    density: float,
) -> float: ...
def friction_gradient_f32(
    darcy_f: float,
    mass_flux: float,
    diameter: float,
    density: float,
) -> float: ...
def muller_steinhagen_heck_gradient(
    x: float,
    dp_liquid_only: float,
    dp_gas_only: float,
) -> float: ...
def muller_steinhagen_heck_gradient_f32(
    x: float,
    dp_liquid_only: float,
    dp_gas_only: float,
) -> float: ...
def gronnerud_multiplier(
    x: float,
    phases: Phases,
    mass_flux: float,
    diameter: float,
    g: float,
) -> float: ...
def gronnerud_multiplier_f32(
    x: float,
    phases: Phases,
    mass_flux: float,
    diameter: float,
    g: float,
) -> float: ...
def gronnerud_gradient(
    x: float,
    phases: Phases,
    dp_liquid_only: float,
    mass_flux: float,
    diameter: float,
    g: float,
) -> float: ...
def gronnerud_gradient_f32(
    x: float,
    phases: Phases,
    dp_liquid_only: float,
    mass_flux: float,
    diameter: float,
    g: float,
) -> float: ...
def void_weighted_density(alpha: float, phases: Phases) -> float: ...
def void_weighted_density_f32(alpha: float, phases: Phases) -> float: ...
def momentum_density(x: float, alpha: float, phases: Phases) -> float: ...
def momentum_density_f32(x: float, alpha: float, phases: Phases) -> float: ...
def acceleration_pressure_change(
    mass_flux: float,
    x_in: float,
    alpha_in: float,
    phases_in: Phases,
    x_out: float,
    alpha_out: float,
    phases_out: Phases,
) -> float: ...
def acceleration_pressure_change_f32(
    mass_flux: float,
    x_in: float,
    alpha_in: float,
    phases_in: Phases,
    x_out: float,
    alpha_out: float,
    phases_out: Phases,
) -> float: ...
def homogeneous_acceleration_pressure_change(
    mass_flux: float,
    x_in: float,
    phases_in: Phases,
    x_out: float,
    phases_out: Phases,
) -> float: ...
def homogeneous_acceleration_pressure_change_f32(
    mass_flux: float,
    x_in: float,
    phases_in: Phases,
    x_out: float,
    phases_out: Phases,
) -> float: ...
def hydrostatic_gradient(alpha: float, phases: Phases, g: float, sin_angle: float) -> float: ...
def hydrostatic_gradient_f32(alpha: float, phases: Phases, g: float, sin_angle: float) -> float: ...
def gas_velocity(x: float, alpha: float, phases: Phases, mass_flux: float) -> float: ...
def gas_velocity_f32(x: float, alpha: float, phases: Phases, mass_flux: float) -> float: ...
def liquid_velocity(x: float, alpha: float, phases: Phases, mass_flux: float) -> float: ...
def liquid_velocity_f32(x: float, alpha: float, phases: Phases, mass_flux: float) -> float: ...
def drift_flux_void_fraction(
    x: float,
    phases: Phases,
    mass_flux: float,
    c0: float,
    drift_velocity: float,
) -> float: ...
def drift_flux_void_fraction_f32(
    x: float,
    phases: Phases,
    mass_flux: float,
    c0: float,
    drift_velocity: float,
) -> float: ...
def rouhani_axelsson_void_fraction(
    x: float,
    phases: Phases,
    sigma: float,
    mass_flux: float,
    g: float,
) -> float: ...
def rouhani_axelsson_void_fraction_f32(
    x: float,
    phases: Phases,
    sigma: float,
    mass_flux: float,
    g: float,
) -> float: ...
def gregory_scott_void_fraction(x: float, phases: Phases) -> float: ...
def gregory_scott_void_fraction_f32(x: float, phases: Phases) -> float: ...
def nicklin_wilkes_davidson_void_fraction(
    x: float,
    phases: Phases,
    mass_flux: float,
    diameter: float,
    g: float,
) -> float: ...
def nicklin_wilkes_davidson_void_fraction_f32(
    x: float,
    phases: Phases,
    mass_flux: float,
    diameter: float,
    g: float,
) -> float: ...
def dix_void_fraction(
    x: float,
    phases: Phases,
    sigma: float,
    mass_flux: float,
    g: float,
) -> float: ...
def dix_void_fraction_f32(
    x: float,
    phases: Phases,
    sigma: float,
    mass_flux: float,
    g: float,
) -> float: ...
def rouhani_axelsson_2_void_fraction(
    x: float,
    phases: Phases,
    sigma: float,
    mass_flux: float,
    diameter: float,
    g: float,
) -> float: ...
def rouhani_axelsson_2_void_fraction_f32(
    x: float,
    phases: Phases,
    sigma: float,
    mass_flux: float,
    diameter: float,
    g: float,
) -> float: ...
def zivi_void_fraction(x: float, phases: Phases) -> float: ...
def zivi_void_fraction_f32(x: float, phases: Phases) -> float: ...
def chisholm_void_fraction(x: float, phases: Phases) -> float: ...
def chisholm_void_fraction_f32(x: float, phases: Phases) -> float: ...
def smith_void_fraction(x: float, phases: Phases) -> float: ...
def smith_void_fraction_f32(x: float, phases: Phases) -> float: ...
def armand_void_fraction(x: float, phases: Phases) -> float: ...
def armand_void_fraction_f32(x: float, phases: Phases) -> float: ...
def lockhart_martinelli_void_fraction(x: float, phases: Phases) -> float: ...
def lockhart_martinelli_void_fraction_f32(x: float, phases: Phases) -> float: ...
def fauske_void_fraction(x: float, phases: Phases) -> float: ...
def fauske_void_fraction_f32(x: float, phases: Phases) -> float: ...
def huq_loth_void_fraction(x: float, phases: Phases) -> float: ...
def huq_loth_void_fraction_f32(x: float, phases: Phases) -> float: ...
def baroczy_void_fraction(x: float, phases: Phases) -> float: ...
def baroczy_void_fraction_f32(x: float, phases: Phases) -> float: ...
