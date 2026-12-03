# Copyright (c) 2026 Kevin J. Rice
"""Part 2: exact Rust bits and call-specific C error details."""

import struct

import pytest
import ricemath_fluid_twophase as package
from ricemath_fluid_twophase import InvalidInputError, Phases

PHASES = {"P": Phases(1000.0, 1.2, 1e-3, 1e-5), "Q": Phases(900.0, 5.0, 8e-4, 2e-5)}
INPUTS = {
    "friction_gradient": ("0.02 500 0.05 1000", "0.03 800 0.1 900"),
    "muller_steinhagen_heck_gradient": ("0.3 100 400", "0.6 150 300"),
    "gronnerud_multiplier": ("0.3 P 500 0.05 9.80665", "0.6 Q 800 0.1 9.81"),
    "gronnerud_gradient": ("0.3 P 100 500 0.05 9.80665", "0.6 Q 150 800 0.1 9.81"),
    "void_weighted_density": ("0.6 P", "0.9 Q"),
    "momentum_density": ("0.3 0.6 P", "0.6 0.9 Q"),
    "acceleration_pressure_change": ("500 0.3 0.6 P 0.6 0.9 Q", "800 0.6 0.9 Q 0.3 0.6 P"),
    "homogeneous_acceleration_pressure_change": ("500 0.3 P 0.6 Q", "800 0.6 Q 0.3 P"),
    "hydrostatic_gradient": ("0.6 P 9.80665 1", "0.9 Q 9.81 -0.5"),
    "gas_velocity": ("0.3 0.6 P 500", "0.6 0.9 Q 800"),
    "liquid_velocity": ("0.3 0.6 P 500", "0.6 0.9 Q 800"),
    "drift_flux_void_fraction": ("0.3 P 500 1.2 0.1", "0.6 Q 800 1.1 0.2"),
    "rouhani_axelsson_void_fraction": ("0.3 P 0.0589 500 9.80665", "0.6 Q 0.07 800 9.81"),
    "gregory_scott_void_fraction": ("0.3 P", "0.6 Q"),
    "nicklin_wilkes_davidson_void_fraction": ("0.3 P 500 0.05 9.80665", "0.6 Q 800 0.1 9.81"),
    "dix_void_fraction": ("0.3 P 0.0589 500 9.80665", "0.6 Q 0.07 800 9.81"),
    "rouhani_axelsson_2_void_fraction": (
        "0.3 P 0.0589 500 0.05 9.80665",
        "0.6 Q 0.07 800 0.1 9.81",
    ),
    "zivi_void_fraction": ("0.3 P", "0.6 Q"),
    "chisholm_void_fraction": ("0.3 P", "0.6 Q"),
    "smith_void_fraction": ("0.3 P", "0.6 Q"),
    "armand_void_fraction": ("0.3 P", "0.6 Q"),
    "lockhart_martinelli_void_fraction": ("0.3 P", "0.6 Q"),
    "fauske_void_fraction": ("0.3 P", "0.6 Q"),
    "huq_loth_void_fraction": ("0.3 P", "0.6 Q"),
    "baroczy_void_fraction": ("0.3 P", "0.6 Q"),
}


@pytest.mark.parametrize("name", INPUTS)
def test_exports(name: str) -> None:
    """Given the package, both precisions are public and callable."""
    for suffix in ("", "_f32"):
        assert name + suffix in package.__all__
        assert callable(getattr(package, name + suffix))
