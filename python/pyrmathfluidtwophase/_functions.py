# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table."""

import ctypes
import inspect
from collections.abc import Callable
from typing import cast

from ._errors import check
from ._native import PHASES, PREFIX, PROTOTYPES, REAL, Detail, load
from ._phases import Phases
from ._uncertain import propagate

# name -> parameter names in C order (the names of the Rust functions).
TABLE: dict[str, str] = {
    "slip_void_fraction": "x phases slip",
    "homogeneous_void_fraction": "x phases",
    "homogeneous_density": "x phases",
    "mcadams_viscosity": "x phases",
    "lockhart_martinelli_xtt": "x phases",
    "martinelli_parameter": "dp_liquid dp_gas",
    "chisholm_liquid_multiplier": "martinelli c",
    "chisholm_gas_multiplier": "martinelli c",
    "lockhart_martinelli_gradient": "dp_liquid dp_gas c",
    "chisholm_b_coefficient": "gamma mass_flux",
    "chisholm_b_multiplier": "x dp_liquid_only dp_gas_only mass_flux",
    "chisholm_b_gradient": "x dp_liquid_only dp_gas_only mass_flux",
    "drift_flux_quality": "alpha phases mass_flux c0 drift_velocity",
    "total_superficial_velocity": "x phases mass_flux",
    "superficial_gas_velocity": "x phases mass_flux",
    "superficial_liquid_velocity": "x phases mass_flux",
    "equilibrium_quality": "enthalpy h_liquid h_gas",
    "slip_quality": "alpha phases slip",
    "slip_ratio": "x alpha phases",
    "friedel_multiplier": "x phases sigma mass_flux diameter f_liquid_only f_gas_only g",
    "two_phase_froude_number": "mass_flux density diameter g",
    "two_phase_weber_number": "mass_flux density diameter sigma",
    "friction_gradient": "darcy_f mass_flux diameter density",
    "muller_steinhagen_heck_gradient": "x dp_liquid_only dp_gas_only",
    "gronnerud_multiplier": "x phases mass_flux diameter g",
    "gronnerud_gradient": "x phases dp_liquid_only mass_flux diameter g",
    "void_weighted_density": "alpha phases",
    "momentum_density": "x alpha phases",
    "acceleration_pressure_change": "mass_flux x_in alpha_in phases_in x_out alpha_out phases_out",
    "homogeneous_acceleration_pressure_change": "mass_flux x_in phases_in x_out phases_out",
    "hydrostatic_gradient": "alpha phases g sin_angle",
    "gas_velocity": "x alpha phases mass_flux",
    "liquid_velocity": "x alpha phases mass_flux",
    "drift_flux_void_fraction": "x phases mass_flux c0 drift_velocity",
    "rouhani_axelsson_void_fraction": "x phases sigma mass_flux g",
    "gregory_scott_void_fraction": "x phases",
    "nicklin_wilkes_davidson_void_fraction": "x phases mass_flux diameter g",
    "dix_void_fraction": "x phases sigma mass_flux g",
    "rouhani_axelsson_2_void_fraction": "x phases sigma mass_flux diameter g",
    "zivi_void_fraction": "x phases",
    "chisholm_void_fraction": "x phases",
    "smith_void_fraction": "x phases",
    "armand_void_fraction": "x phases",
    "lockhart_martinelli_void_fraction": "x phases",
    "fauske_void_fraction": "x phases",
    "huq_loth_void_fraction": "x phases",
    "baroczy_void_fraction": "x phases",
}
# Expansion functions supplement the release 0.1 table above.
TABLE.update(
    {
        "thom_void_fraction": "x gamma",
        "thom_boiling_superheat": "heat_flux pressure",
        "cooper_pool_boiling_htc": "p_r roughness_um molar_mass heat_flux",
        "chen_enhancement_factor": "x_tt",
        "chen_suppression_factor": "re_tp",
        "nusselt_vertical_condensation_htc": (
            "rho_liquid rho_gas mu_liquid k_liquid h_fg g length delta_t"
        ),
        "shah_condensation_htc": "h_liquid x p_r",
        "critical_pressure_ratio_leung": "w",
        "critical_mass_flux_leung": "w p0 rho0",
        "critical_slip_ratio_fauske": "rho_liquid rho_gas",
        "critical_slip_ratio_moody": "rho_liquid rho_gas",
        "fitting_multiplier_homogeneous": "x rho_liquid rho_gas",
        "fitting_multiplier_chisholm": "x rho_liquid rho_gas b",
    }
)
# Register additional C signatures before the factory loads the library.
PROTOTYPES.update(
    {
        name: "".join("p" if n.startswith("phases") else "d" for n in args.split())
        for name, args in TABLE.items()
    },
)


def _argument(kind: str, value: object, suffix: str) -> object:
    """Convert one Python argument to the C value of its kind."""
    if kind == "d":
        return REAL[suffix](value)
    if not isinstance(value, Phases):
        message = f"expected Phases, got {type(value).__name__}"
        raise TypeError(message)
    fields = (value.rho_liquid, value.rho_gas, value.mu_liquid, value.mu_gas)
    return ctypes.byref(PHASES[suffix](*fields))


def _make(name: str, suffix: str) -> Callable[..., float]:
    """Make the function `name` (or its `_f32` twin) over the C function."""
    names = TABLE[name].split()
    kinds = PROTOTYPES[name]
    function = getattr(load(), PREFIX + name + suffix)
    real = REAL[suffix]
    parameters = [
        inspect.Parameter(
            n,
            inspect.Parameter.POSITIONAL_OR_KEYWORD,
            annotation=Phases if k == "p" else float,
        )
        for n, k in zip(names, kinds, strict=True)
    ]
    signature = inspect.Signature(parameters, return_annotation=float)

    def call(*args: object, **kwargs: object) -> float:
        bound = signature.bind(*args, **kwargs).arguments
        try:
            values = [_argument(k, bound[n], suffix) for n, k in zip(names, kinds, strict=True)]
        except TypeError as error:
            # Only a failed plain number check looks for `nominal` and `std_dev`.
            return cast("float", propagate(name, suffix, (names, kinds), bound, error))
        out = real()
        detail = Detail()
        check(function(*values, ctypes.byref(out), ctypes.byref(detail)), detail)
        return out.value

    precision = "32-bit" if suffix else "64-bit"
    attributes = {
        "__name__": name + suffix,
        "__qualname__": name + suffix,
        "__doc__": f"Call `{PREFIX}{name}{suffix}` ({precision}); raise `FluidTwophaseError`.",
        "__signature__": signature,
    }
    for key, value in attributes.items():
        setattr(call, key, value)
    return call


FUNCTIONS: dict[str, Callable[..., float]] = {
    name + suffix: _make(name, suffix) for name in TABLE for suffix in ("", "_f32")
}
