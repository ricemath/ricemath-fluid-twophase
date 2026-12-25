# Copyright (c) 2026 Kevin J. Rice
# pyright: reportOverlappingOverload=false
import enum
from builtins import float as _r
from typing import Protocol, overload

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

class Measured(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

class NearLimitWarning(UserWarning): ...

class Unavailable:
    value: None
    unavailable: dict[str, str]
    def __init__(self, value: None, unavailable: dict[str, str]) -> None: ...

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

@overload
def slip_void_fraction(x: float, phases: Phases, slip: float) -> float: ...
@overload
def slip_void_fraction(
    x: float | Measured, phases: Phases, slip: float | Measured
) -> Measured | Unavailable: ...
@overload
def slip_void_fraction_f32(x: float, phases: Phases, slip: float) -> float: ...
@overload
def slip_void_fraction_f32(
    x: float | Measured, phases: Phases, slip: float | Measured
) -> Measured | Unavailable: ...
@overload
def homogeneous_void_fraction(x: float, phases: Phases) -> float: ...
@overload
def homogeneous_void_fraction(
    x: float | Measured, phases: Phases
) -> Measured | Unavailable: ...
@overload
def homogeneous_void_fraction_f32(x: float, phases: Phases) -> float: ...
@overload
def homogeneous_void_fraction_f32(
    x: float | Measured, phases: Phases
) -> Measured | Unavailable: ...
@overload
def homogeneous_density(x: float, phases: Phases) -> float: ...
@overload
def homogeneous_density(
    x: float | Measured, phases: Phases
) -> Measured | Unavailable: ...
@overload
def homogeneous_density_f32(x: float, phases: Phases) -> float: ...
@overload
def homogeneous_density_f32(
    x: float | Measured, phases: Phases
) -> Measured | Unavailable: ...
@overload
def mcadams_viscosity(x: float, phases: Phases) -> float: ...
@overload
def mcadams_viscosity(
    x: float | Measured, phases: Phases
) -> Measured | Unavailable: ...
@overload
def mcadams_viscosity_f32(x: float, phases: Phases) -> float: ...
@overload
def mcadams_viscosity_f32(
    x: float | Measured, phases: Phases
) -> Measured | Unavailable: ...
@overload
def lockhart_martinelli_xtt(x: float, phases: Phases) -> float: ...
@overload
def lockhart_martinelli_xtt(
    x: float | Measured, phases: Phases
) -> Measured | Unavailable: ...
@overload
def lockhart_martinelli_xtt_f32(x: float, phases: Phases) -> float: ...
@overload
def lockhart_martinelli_xtt_f32(
    x: float | Measured, phases: Phases
) -> Measured | Unavailable: ...
@overload
def martinelli_parameter(dp_liquid: float, dp_gas: float) -> float: ...
@overload
def martinelli_parameter(
    dp_liquid: float | Measured, dp_gas: float | Measured
) -> Measured | Unavailable: ...
@overload
def martinelli_parameter_f32(dp_liquid: float, dp_gas: float) -> float: ...
@overload
def martinelli_parameter_f32(
    dp_liquid: float | Measured, dp_gas: float | Measured
) -> Measured | Unavailable: ...
@overload
def chisholm_liquid_multiplier(martinelli: float, c: float) -> float: ...
@overload
def chisholm_liquid_multiplier(
    martinelli: float | Measured, c: float | Measured
) -> Measured | Unavailable: ...
@overload
def chisholm_liquid_multiplier_f32(martinelli: float, c: float) -> float: ...
@overload
def chisholm_liquid_multiplier_f32(
    martinelli: float | Measured, c: float | Measured
) -> Measured | Unavailable: ...
@overload
def chisholm_gas_multiplier(martinelli: float, c: float) -> float: ...
@overload
def chisholm_gas_multiplier(
    martinelli: float | Measured, c: float | Measured
) -> Measured | Unavailable: ...
@overload
def chisholm_gas_multiplier_f32(martinelli: float, c: float) -> float: ...
@overload
def chisholm_gas_multiplier_f32(
    martinelli: float | Measured, c: float | Measured
) -> Measured | Unavailable: ...
@overload
def lockhart_martinelli_gradient(dp_liquid: float, dp_gas: float, c: float) -> float: ...
@overload
def lockhart_martinelli_gradient(
    dp_liquid: float | Measured, dp_gas: float | Measured, c: float | Measured
) -> Measured | Unavailable: ...
@overload
def lockhart_martinelli_gradient_f32(dp_liquid: float, dp_gas: float, c: float) -> float: ...
@overload
def lockhart_martinelli_gradient_f32(
    dp_liquid: float | Measured, dp_gas: float | Measured, c: float | Measured
) -> Measured | Unavailable: ...
@overload
def chisholm_b_coefficient(gamma: float, mass_flux: float) -> float: ...
@overload
def chisholm_b_coefficient(
    gamma: float | Measured, mass_flux: float | Measured
) -> Measured | Unavailable: ...
@overload
def chisholm_b_coefficient_f32(gamma: float, mass_flux: float) -> float: ...
@overload
def chisholm_b_coefficient_f32(
    gamma: float | Measured, mass_flux: float | Measured
) -> Measured | Unavailable: ...
@overload
def chisholm_b_multiplier(
    x: float,
    dp_liquid_only: float,
    dp_gas_only: float,
    mass_flux: float,
) -> float: ...
@overload
def chisholm_b_multiplier(
    x: float | Measured,
    dp_liquid_only: float | Measured,
    dp_gas_only: float | Measured,
    mass_flux: float | Measured,
) -> Measured | Unavailable: ...
@overload
def chisholm_b_multiplier_f32(
    x: float,
    dp_liquid_only: float,
    dp_gas_only: float,
    mass_flux: float,
) -> float: ...
@overload
def chisholm_b_multiplier_f32(
    x: float | Measured,
    dp_liquid_only: float | Measured,
    dp_gas_only: float | Measured,
    mass_flux: float | Measured,
) -> Measured | Unavailable: ...
@overload
def chisholm_b_gradient(
    x: float,
    dp_liquid_only: float,
    dp_gas_only: float,
    mass_flux: float,
) -> float: ...
@overload
def chisholm_b_gradient(
    x: float | Measured,
    dp_liquid_only: float | Measured,
    dp_gas_only: float | Measured,
    mass_flux: float | Measured,
) -> Measured | Unavailable: ...
@overload
def chisholm_b_gradient_f32(
    x: float,
    dp_liquid_only: float,
    dp_gas_only: float,
    mass_flux: float,
) -> float: ...
@overload
def chisholm_b_gradient_f32(
    x: float | Measured,
    dp_liquid_only: float | Measured,
    dp_gas_only: float | Measured,
    mass_flux: float | Measured,
) -> Measured | Unavailable: ...
@overload
def drift_flux_quality(
    alpha: float,
    phases: Phases,
    mass_flux: float,
    c0: float,
    drift_velocity: float,
) -> float: ...
@overload
def drift_flux_quality(
    alpha: float | Measured,
    phases: Phases,
    mass_flux: float | Measured,
    c0: float | Measured,
    drift_velocity: float | Measured,
) -> Measured | Unavailable: ...
@overload
def drift_flux_quality_f32(
    alpha: float,
    phases: Phases,
    mass_flux: float,
    c0: float,
    drift_velocity: float,
) -> float: ...
@overload
def drift_flux_quality_f32(
    alpha: float | Measured,
    phases: Phases,
    mass_flux: float | Measured,
    c0: float | Measured,
    drift_velocity: float | Measured,
) -> Measured | Unavailable: ...
@overload
def total_superficial_velocity(x: float, phases: Phases, mass_flux: float) -> float: ...
@overload
def total_superficial_velocity(
    x: float | Measured, phases: Phases, mass_flux: float | Measured
) -> Measured | Unavailable: ...
@overload
def total_superficial_velocity_f32(x: float, phases: Phases, mass_flux: float) -> float: ...
@overload
def total_superficial_velocity_f32(
    x: float | Measured, phases: Phases, mass_flux: float | Measured
) -> Measured | Unavailable: ...
@overload
def superficial_gas_velocity(x: float, phases: Phases, mass_flux: float) -> float: ...
@overload
def superficial_gas_velocity(
    x: float | Measured, phases: Phases, mass_flux: float | Measured
) -> Measured | Unavailable: ...
@overload
def superficial_gas_velocity_f32(x: float, phases: Phases, mass_flux: float) -> float: ...
@overload
def superficial_gas_velocity_f32(
    x: float | Measured, phases: Phases, mass_flux: float | Measured
) -> Measured | Unavailable: ...
@overload
def superficial_liquid_velocity(x: float, phases: Phases, mass_flux: float) -> float: ...
@overload
def superficial_liquid_velocity(
    x: float | Measured, phases: Phases, mass_flux: float | Measured
) -> Measured | Unavailable: ...
@overload
def superficial_liquid_velocity_f32(x: float, phases: Phases, mass_flux: float) -> float: ...
@overload
def superficial_liquid_velocity_f32(
    x: float | Measured, phases: Phases, mass_flux: float | Measured
) -> Measured | Unavailable: ...
@overload
def equilibrium_quality(enthalpy: float, h_liquid: float, h_gas: float) -> float: ...
@overload
def equilibrium_quality(
    enthalpy: float | Measured, h_liquid: float | Measured, h_gas: float | Measured
) -> Measured | Unavailable: ...
@overload
def equilibrium_quality_f32(enthalpy: float, h_liquid: float, h_gas: float) -> float: ...
@overload
def equilibrium_quality_f32(
    enthalpy: float | Measured, h_liquid: float | Measured, h_gas: float | Measured
) -> Measured | Unavailable: ...
@overload
def slip_quality(alpha: float, phases: Phases, slip: float) -> float: ...
@overload
def slip_quality(
    alpha: float | Measured, phases: Phases, slip: float | Measured
) -> Measured | Unavailable: ...
@overload
def slip_quality_f32(alpha: float, phases: Phases, slip: float) -> float: ...
@overload
def slip_quality_f32(
    alpha: float | Measured, phases: Phases, slip: float | Measured
) -> Measured | Unavailable: ...
@overload
def slip_ratio(x: float, alpha: float, phases: Phases) -> float: ...
@overload
def slip_ratio(
    x: float | Measured, alpha: float | Measured, phases: Phases
) -> Measured | Unavailable: ...
@overload
def slip_ratio_f32(x: float, alpha: float, phases: Phases) -> float: ...
@overload
def slip_ratio_f32(
    x: float | Measured, alpha: float | Measured, phases: Phases
) -> Measured | Unavailable: ...
@overload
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
@overload
def friedel_multiplier(
    x: float | Measured,
    phases: Phases,
    sigma: float | Measured,
    mass_flux: float | Measured,
    diameter: float | Measured,
    f_liquid_only: float | Measured,
    f_gas_only: float | Measured,
    g: float | Measured,
) -> Measured | Unavailable: ...
@overload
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
@overload
def friedel_multiplier_f32(
    x: float | Measured,
    phases: Phases,
    sigma: float | Measured,
    mass_flux: float | Measured,
    diameter: float | Measured,
    f_liquid_only: float | Measured,
    f_gas_only: float | Measured,
    g: float | Measured,
) -> Measured | Unavailable: ...
@overload
def two_phase_froude_number(
    mass_flux: float,
    density: float,
    diameter: float,
    g: float,
) -> float: ...
@overload
def two_phase_froude_number(
    mass_flux: float | Measured,
    density: float | Measured,
    diameter: float | Measured,
    g: float | Measured,
) -> Measured | Unavailable: ...
@overload
def two_phase_froude_number_f32(
    mass_flux: float,
    density: float,
    diameter: float,
    g: float,
) -> float: ...
@overload
def two_phase_froude_number_f32(
    mass_flux: float | Measured,
    density: float | Measured,
    diameter: float | Measured,
    g: float | Measured,
) -> Measured | Unavailable: ...
@overload
def two_phase_weber_number(
    mass_flux: float,
    density: float,
    diameter: float,
    sigma: float,
) -> float: ...
@overload
def two_phase_weber_number(
    mass_flux: float | Measured,
    density: float | Measured,
    diameter: float | Measured,
    sigma: float | Measured,
) -> Measured | Unavailable: ...
@overload
def two_phase_weber_number_f32(
    mass_flux: float,
    density: float,
    diameter: float,
    sigma: float,
) -> float: ...
@overload
def two_phase_weber_number_f32(
    mass_flux: float | Measured,
    density: float | Measured,
    diameter: float | Measured,
    sigma: float | Measured,
) -> Measured | Unavailable: ...
@overload
def friction_gradient(darcy_f: _r, mass_flux: _r, diameter: _r, density: _r) -> _r: ...
@overload
def friction_gradient(
    darcy_f: _r | Measured,
    mass_flux: _r | Measured,
    diameter: _r | Measured,
    density: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def friction_gradient_f32(darcy_f: _r, mass_flux: _r, diameter: _r, density: _r) -> _r: ...
@overload
def friction_gradient_f32(
    darcy_f: _r | Measured,
    mass_flux: _r | Measured,
    diameter: _r | Measured,
    density: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def muller_steinhagen_heck_gradient(x: _r, dp_liquid_only: _r, dp_gas_only: _r) -> _r: ...
@overload
def muller_steinhagen_heck_gradient(
    x: _r | Measured, dp_liquid_only: _r | Measured, dp_gas_only: _r | Measured
) -> Measured | Unavailable: ...
@overload
def muller_steinhagen_heck_gradient_f32(x: _r, dp_liquid_only: _r, dp_gas_only: _r) -> _r: ...
@overload
def muller_steinhagen_heck_gradient_f32(
    x: _r | Measured, dp_liquid_only: _r | Measured, dp_gas_only: _r | Measured
) -> Measured | Unavailable: ...
@overload
def gronnerud_multiplier(x: _r, phases: Phases, mass_flux: _r, diameter: _r, g: _r) -> _r: ...
@overload
def gronnerud_multiplier(
    x: _r | Measured,
    phases: Phases,
    mass_flux: _r | Measured,
    diameter: _r | Measured,
    g: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def gronnerud_multiplier_f32(x: _r, phases: Phases, mass_flux: _r, diameter: _r, g: _r) -> _r: ...
@overload
def gronnerud_multiplier_f32(
    x: _r | Measured,
    phases: Phases,
    mass_flux: _r | Measured,
    diameter: _r | Measured,
    g: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def gronnerud_gradient(
    x: _r,
    phases: Phases,
    dp_liquid_only: _r,
    mass_flux: _r,
    diameter: _r,
    g: _r,
) -> _r: ...
@overload
def gronnerud_gradient(
    x: _r | Measured,
    phases: Phases,
    dp_liquid_only: _r | Measured,
    mass_flux: _r | Measured,
    diameter: _r | Measured,
    g: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def gronnerud_gradient_f32(
    x: _r,
    phases: Phases,
    dp_liquid_only: _r,
    mass_flux: _r,
    diameter: _r,
    g: _r,
) -> _r: ...
@overload
def gronnerud_gradient_f32(
    x: _r | Measured,
    phases: Phases,
    dp_liquid_only: _r | Measured,
    mass_flux: _r | Measured,
    diameter: _r | Measured,
    g: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def void_weighted_density(alpha: _r, phases: Phases) -> _r: ...
@overload
def void_weighted_density(alpha: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def void_weighted_density_f32(alpha: _r, phases: Phases) -> _r: ...
@overload
def void_weighted_density_f32(alpha: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def momentum_density(x: _r, alpha: _r, phases: Phases) -> _r: ...
@overload
def momentum_density(
    x: _r | Measured, alpha: _r | Measured, phases: Phases
) -> Measured | Unavailable: ...
@overload
def momentum_density_f32(x: _r, alpha: _r, phases: Phases) -> _r: ...
@overload
def momentum_density_f32(
    x: _r | Measured, alpha: _r | Measured, phases: Phases
) -> Measured | Unavailable: ...
@overload
def acceleration_pressure_change(
    mass_flux: _r,
    x_in: _r,
    alpha_in: _r,
    phases_in: Phases,
    x_out: _r,
    alpha_out: _r,
    phases_out: Phases,
) -> _r: ...
@overload
def acceleration_pressure_change(
    mass_flux: _r | Measured,
    x_in: _r | Measured,
    alpha_in: _r | Measured,
    phases_in: Phases,
    x_out: _r | Measured,
    alpha_out: _r | Measured,
    phases_out: Phases,
) -> Measured | Unavailable: ...
@overload
def acceleration_pressure_change_f32(
    mass_flux: _r,
    x_in: _r,
    alpha_in: _r,
    phases_in: Phases,
    x_out: _r,
    alpha_out: _r,
    phases_out: Phases,
) -> _r: ...
@overload
def acceleration_pressure_change_f32(
    mass_flux: _r | Measured,
    x_in: _r | Measured,
    alpha_in: _r | Measured,
    phases_in: Phases,
    x_out: _r | Measured,
    alpha_out: _r | Measured,
    phases_out: Phases,
) -> Measured | Unavailable: ...
@overload
def homogeneous_acceleration_pressure_change(
    mass_flux: _r,
    x_in: _r,
    phases_in: Phases,
    x_out: _r,
    phases_out: Phases,
) -> _r: ...
@overload
def homogeneous_acceleration_pressure_change(
    mass_flux: _r | Measured,
    x_in: _r | Measured,
    phases_in: Phases,
    x_out: _r | Measured,
    phases_out: Phases,
) -> Measured | Unavailable: ...
@overload
def homogeneous_acceleration_pressure_change_f32(
    mass_flux: _r,
    x_in: _r,
    phases_in: Phases,
    x_out: _r,
    phases_out: Phases,
) -> _r: ...
@overload
def homogeneous_acceleration_pressure_change_f32(
    mass_flux: _r | Measured,
    x_in: _r | Measured,
    phases_in: Phases,
    x_out: _r | Measured,
    phases_out: Phases,
) -> Measured | Unavailable: ...
@overload
def hydrostatic_gradient(alpha: _r, phases: Phases, g: _r, sin_angle: _r) -> _r: ...
@overload
def hydrostatic_gradient(
    alpha: _r | Measured, phases: Phases, g: _r | Measured, sin_angle: _r | Measured
) -> Measured | Unavailable: ...
@overload
def hydrostatic_gradient_f32(alpha: _r, phases: Phases, g: _r, sin_angle: _r) -> _r: ...
@overload
def hydrostatic_gradient_f32(
    alpha: _r | Measured, phases: Phases, g: _r | Measured, sin_angle: _r | Measured
) -> Measured | Unavailable: ...
@overload
def gas_velocity(x: _r, alpha: _r, phases: Phases, mass_flux: _r) -> _r: ...
@overload
def gas_velocity(
    x: _r | Measured, alpha: _r | Measured, phases: Phases, mass_flux: _r | Measured
) -> Measured | Unavailable: ...
@overload
def gas_velocity_f32(x: _r, alpha: _r, phases: Phases, mass_flux: _r) -> _r: ...
@overload
def gas_velocity_f32(
    x: _r | Measured, alpha: _r | Measured, phases: Phases, mass_flux: _r | Measured
) -> Measured | Unavailable: ...
@overload
def liquid_velocity(x: _r, alpha: _r, phases: Phases, mass_flux: _r) -> _r: ...
@overload
def liquid_velocity(
    x: _r | Measured, alpha: _r | Measured, phases: Phases, mass_flux: _r | Measured
) -> Measured | Unavailable: ...
@overload
def liquid_velocity_f32(x: _r, alpha: _r, phases: Phases, mass_flux: _r) -> _r: ...
@overload
def liquid_velocity_f32(
    x: _r | Measured, alpha: _r | Measured, phases: Phases, mass_flux: _r | Measured
) -> Measured | Unavailable: ...
@overload
def drift_flux_void_fraction(
    x: _r,
    phases: Phases,
    mass_flux: _r,
    c0: _r,
    drift_velocity: _r,
) -> _r: ...
@overload
def drift_flux_void_fraction(
    x: _r | Measured,
    phases: Phases,
    mass_flux: _r | Measured,
    c0: _r | Measured,
    drift_velocity: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def drift_flux_void_fraction_f32(
    x: _r,
    phases: Phases,
    mass_flux: _r,
    c0: _r,
    drift_velocity: _r,
) -> _r: ...
@overload
def drift_flux_void_fraction_f32(
    x: _r | Measured,
    phases: Phases,
    mass_flux: _r | Measured,
    c0: _r | Measured,
    drift_velocity: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def rouhani_axelsson_void_fraction(
    x: _r,
    phases: Phases,
    sigma: _r,
    mass_flux: _r,
    g: _r,
) -> _r: ...
@overload
def rouhani_axelsson_void_fraction(
    x: _r | Measured,
    phases: Phases,
    sigma: _r | Measured,
    mass_flux: _r | Measured,
    g: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def rouhani_axelsson_void_fraction_f32(
    x: _r,
    phases: Phases,
    sigma: _r,
    mass_flux: _r,
    g: _r,
) -> _r: ...
@overload
def rouhani_axelsson_void_fraction_f32(
    x: _r | Measured,
    phases: Phases,
    sigma: _r | Measured,
    mass_flux: _r | Measured,
    g: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def gregory_scott_void_fraction(x: _r, phases: Phases) -> _r: ...
@overload
def gregory_scott_void_fraction(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def gregory_scott_void_fraction_f32(x: _r, phases: Phases) -> _r: ...
@overload
def gregory_scott_void_fraction_f32(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def nicklin_wilkes_davidson_void_fraction(
    x: _r,
    phases: Phases,
    mass_flux: _r,
    diameter: _r,
    g: _r,
) -> _r: ...
@overload
def nicklin_wilkes_davidson_void_fraction(
    x: _r | Measured,
    phases: Phases,
    mass_flux: _r | Measured,
    diameter: _r | Measured,
    g: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def nicklin_wilkes_davidson_void_fraction_f32(
    x: _r,
    phases: Phases,
    mass_flux: _r,
    diameter: _r,
    g: _r,
) -> _r: ...
@overload
def nicklin_wilkes_davidson_void_fraction_f32(
    x: _r | Measured,
    phases: Phases,
    mass_flux: _r | Measured,
    diameter: _r | Measured,
    g: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def dix_void_fraction(x: _r, phases: Phases, sigma: _r, mass_flux: _r, g: _r) -> _r: ...
@overload
def dix_void_fraction(
    x: _r | Measured,
    phases: Phases,
    sigma: _r | Measured,
    mass_flux: _r | Measured,
    g: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def dix_void_fraction_f32(x: _r, phases: Phases, sigma: _r, mass_flux: _r, g: _r) -> _r: ...
@overload
def dix_void_fraction_f32(
    x: _r | Measured,
    phases: Phases,
    sigma: _r | Measured,
    mass_flux: _r | Measured,
    g: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def rouhani_axelsson_2_void_fraction(
    x: _r,
    phases: Phases,
    sigma: _r,
    mass_flux: _r,
    diameter: _r,
    g: _r,
) -> _r: ...
@overload
def rouhani_axelsson_2_void_fraction(
    x: _r | Measured,
    phases: Phases,
    sigma: _r | Measured,
    mass_flux: _r | Measured,
    diameter: _r | Measured,
    g: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def rouhani_axelsson_2_void_fraction_f32(
    x: _r,
    phases: Phases,
    sigma: _r,
    mass_flux: _r,
    diameter: _r,
    g: _r,
) -> _r: ...
@overload
def rouhani_axelsson_2_void_fraction_f32(
    x: _r | Measured,
    phases: Phases,
    sigma: _r | Measured,
    mass_flux: _r | Measured,
    diameter: _r | Measured,
    g: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def zivi_void_fraction(x: _r, phases: Phases) -> _r: ...
@overload
def zivi_void_fraction(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def zivi_void_fraction_f32(x: _r, phases: Phases) -> _r: ...
@overload
def zivi_void_fraction_f32(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def chisholm_void_fraction(x: _r, phases: Phases) -> _r: ...
@overload
def chisholm_void_fraction(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def chisholm_void_fraction_f32(x: _r, phases: Phases) -> _r: ...
@overload
def chisholm_void_fraction_f32(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def smith_void_fraction(x: _r, phases: Phases) -> _r: ...
@overload
def smith_void_fraction(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def smith_void_fraction_f32(x: _r, phases: Phases) -> _r: ...
@overload
def smith_void_fraction_f32(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def armand_void_fraction(x: _r, phases: Phases) -> _r: ...
@overload
def armand_void_fraction(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def armand_void_fraction_f32(x: _r, phases: Phases) -> _r: ...
@overload
def armand_void_fraction_f32(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def lockhart_martinelli_void_fraction(x: _r, phases: Phases) -> _r: ...
@overload
def lockhart_martinelli_void_fraction(
    x: _r | Measured, phases: Phases
) -> Measured | Unavailable: ...
@overload
def lockhart_martinelli_void_fraction_f32(x: _r, phases: Phases) -> _r: ...
@overload
def lockhart_martinelli_void_fraction_f32(
    x: _r | Measured, phases: Phases
) -> Measured | Unavailable: ...
@overload
def fauske_void_fraction(x: _r, phases: Phases) -> _r: ...
@overload
def fauske_void_fraction(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def fauske_void_fraction_f32(x: _r, phases: Phases) -> _r: ...
@overload
def fauske_void_fraction_f32(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def huq_loth_void_fraction(x: _r, phases: Phases) -> _r: ...
@overload
def huq_loth_void_fraction(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def huq_loth_void_fraction_f32(x: _r, phases: Phases) -> _r: ...
@overload
def huq_loth_void_fraction_f32(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def baroczy_void_fraction(x: _r, phases: Phases) -> _r: ...
@overload
def baroczy_void_fraction(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def baroczy_void_fraction_f32(x: _r, phases: Phases) -> _r: ...
@overload
def baroczy_void_fraction_f32(x: _r | Measured, phases: Phases) -> Measured | Unavailable: ...
@overload
def thom_void_fraction(x: _r, gamma: _r) -> _r: ...
@overload
def thom_void_fraction(x: _r | Measured, gamma: _r | Measured) -> Measured | Unavailable: ...
@overload
def thom_void_fraction_f32(x: _r, gamma: _r) -> _r: ...
@overload
def thom_void_fraction_f32(x: _r | Measured, gamma: _r | Measured) -> Measured | Unavailable: ...
@overload
def thom_boiling_superheat(heat_flux: _r, pressure: _r) -> _r: ...
@overload
def thom_boiling_superheat(
    heat_flux: _r | Measured, pressure: _r | Measured
) -> Measured | Unavailable: ...
@overload
def thom_boiling_superheat_f32(heat_flux: _r, pressure: _r) -> _r: ...
@overload
def thom_boiling_superheat_f32(
    heat_flux: _r | Measured, pressure: _r | Measured
) -> Measured | Unavailable: ...
@overload
def cooper_pool_boiling_htc(p_r: _r, roughness_um: _r, molar_mass: _r, heat_flux: _r) -> _r: ...
@overload
def cooper_pool_boiling_htc(
    p_r: _r | Measured,
    roughness_um: _r | Measured,
    molar_mass: _r | Measured,
    heat_flux: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def cooper_pool_boiling_htc_f32(p_r: _r, roughness_um: _r, molar_mass: _r, heat_flux: _r) -> _r: ...
@overload
def cooper_pool_boiling_htc_f32(
    p_r: _r | Measured,
    roughness_um: _r | Measured,
    molar_mass: _r | Measured,
    heat_flux: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def chen_enhancement_factor(x_tt: _r) -> _r: ...
@overload
def chen_enhancement_factor(x_tt: _r | Measured) -> Measured | Unavailable: ...
@overload
def chen_enhancement_factor_f32(x_tt: _r) -> _r: ...
@overload
def chen_enhancement_factor_f32(x_tt: _r | Measured) -> Measured | Unavailable: ...
@overload
def chen_suppression_factor(re_tp: _r) -> _r: ...
@overload
def chen_suppression_factor(re_tp: _r | Measured) -> Measured | Unavailable: ...
@overload
def chen_suppression_factor_f32(re_tp: _r) -> _r: ...
@overload
def chen_suppression_factor_f32(re_tp: _r | Measured) -> Measured | Unavailable: ...
@overload
def nusselt_vertical_condensation_htc(
    rho_liquid: _r,
    rho_gas: _r,
    mu_liquid: _r,
    k_liquid: _r,
    h_fg: _r,
    g: _r,
    length: _r,
    delta_t: _r,
) -> _r: ...
@overload
def nusselt_vertical_condensation_htc(
    rho_liquid: _r | Measured,
    rho_gas: _r | Measured,
    mu_liquid: _r | Measured,
    k_liquid: _r | Measured,
    h_fg: _r | Measured,
    g: _r | Measured,
    length: _r | Measured,
    delta_t: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def nusselt_vertical_condensation_htc_f32(
    rho_liquid: _r,
    rho_gas: _r,
    mu_liquid: _r,
    k_liquid: _r,
    h_fg: _r,
    g: _r,
    length: _r,
    delta_t: _r,
) -> _r: ...
@overload
def nusselt_vertical_condensation_htc_f32(
    rho_liquid: _r | Measured,
    rho_gas: _r | Measured,
    mu_liquid: _r | Measured,
    k_liquid: _r | Measured,
    h_fg: _r | Measured,
    g: _r | Measured,
    length: _r | Measured,
    delta_t: _r | Measured,
) -> Measured | Unavailable: ...
@overload
def shah_condensation_htc(h_liquid: _r, x: _r, p_r: _r) -> _r: ...
@overload
def shah_condensation_htc(
    h_liquid: _r | Measured, x: _r | Measured, p_r: _r | Measured
) -> Measured | Unavailable: ...
@overload
def shah_condensation_htc_f32(h_liquid: _r, x: _r, p_r: _r) -> _r: ...
@overload
def shah_condensation_htc_f32(
    h_liquid: _r | Measured, x: _r | Measured, p_r: _r | Measured
) -> Measured | Unavailable: ...
@overload
def critical_pressure_ratio_leung(w: _r) -> _r: ...
@overload
def critical_pressure_ratio_leung(w: _r | Measured) -> Measured | Unavailable: ...
@overload
def critical_pressure_ratio_leung_f32(w: _r) -> _r: ...
@overload
def critical_pressure_ratio_leung_f32(w: _r | Measured) -> Measured | Unavailable: ...
@overload
def critical_mass_flux_leung(w: _r, p0: _r, rho0: _r) -> _r: ...
@overload
def critical_mass_flux_leung(
    w: _r | Measured, p0: _r | Measured, rho0: _r | Measured
) -> Measured | Unavailable: ...
@overload
def critical_mass_flux_leung_f32(w: _r, p0: _r, rho0: _r) -> _r: ...
@overload
def critical_mass_flux_leung_f32(
    w: _r | Measured, p0: _r | Measured, rho0: _r | Measured
) -> Measured | Unavailable: ...
@overload
def critical_slip_ratio_fauske(rho_liquid: _r, rho_gas: _r) -> _r: ...
@overload
def critical_slip_ratio_fauske(
    rho_liquid: _r | Measured, rho_gas: _r | Measured
) -> Measured | Unavailable: ...
@overload
def critical_slip_ratio_fauske_f32(rho_liquid: _r, rho_gas: _r) -> _r: ...
@overload
def critical_slip_ratio_fauske_f32(
    rho_liquid: _r | Measured, rho_gas: _r | Measured
) -> Measured | Unavailable: ...
@overload
def critical_slip_ratio_moody(rho_liquid: _r, rho_gas: _r) -> _r: ...
@overload
def critical_slip_ratio_moody(
    rho_liquid: _r | Measured, rho_gas: _r | Measured
) -> Measured | Unavailable: ...
@overload
def critical_slip_ratio_moody_f32(rho_liquid: _r, rho_gas: _r) -> _r: ...
@overload
def critical_slip_ratio_moody_f32(
    rho_liquid: _r | Measured, rho_gas: _r | Measured
) -> Measured | Unavailable: ...
@overload
def fitting_multiplier_homogeneous(x: _r, rho_liquid: _r, rho_gas: _r) -> _r: ...
@overload
def fitting_multiplier_homogeneous(
    x: _r | Measured, rho_liquid: _r | Measured, rho_gas: _r | Measured
) -> Measured | Unavailable: ...
@overload
def fitting_multiplier_homogeneous_f32(x: _r, rho_liquid: _r, rho_gas: _r) -> _r: ...
@overload
def fitting_multiplier_homogeneous_f32(
    x: _r | Measured, rho_liquid: _r | Measured, rho_gas: _r | Measured
) -> Measured | Unavailable: ...
@overload
def fitting_multiplier_chisholm(x: _r, rho_liquid: _r, rho_gas: _r, b: _r) -> _r: ...
@overload
def fitting_multiplier_chisholm(
    x: _r | Measured, rho_liquid: _r | Measured, rho_gas: _r | Measured, b: _r | Measured
) -> Measured | Unavailable: ...
@overload
def fitting_multiplier_chisholm_f32(x: _r, rho_liquid: _r, rho_gas: _r, b: _r) -> _r: ...
@overload
def fitting_multiplier_chisholm_f32(
    x: _r | Measured, rho_liquid: _r | Measured, rho_gas: _r | Measured, b: _r | Measured
) -> Measured | Unavailable: ...
