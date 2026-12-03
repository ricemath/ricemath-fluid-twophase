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
        expect(ok=name + suffix in package.__all__, what=name)
        expect(ok=callable(getattr(package, name + suffix)), what=name)


# Captured from one run of the Rust core at these inputs using to_bits().
# f32 inputs round to f32; tests pack results with struct.pack("<f", value).
BITS = [
    ("friction_gradient", 0, "4049000000000000", "42480000"),
    ("friction_gradient", 1, "405aaaaaaaaaaaaa", "42d55556"),
    ("muller_steinhagen_heck_gradient", 0, "4070369c243a8f58", "4381b4e1"),
    ("muller_steinhagen_heck_gradient", 1, "40733f2323a3b069", "4399f919"),
    ("gronnerud_multiplier", 0, "4064827385ff1b52", "4324139d"),
    ("gronnerud_multiplier", 1, "4062150db239be5b", "4310a86e"),
    ("gronnerud_gradient", 0, "40d005ea40af4d58", "46802f53"),
    ("gronnerud_gradient", 1, "40d530ac0cdbab13", "46a98561"),
    ("void_weighted_density", 0, "40790b851eb851ec", "43c85c28"),
    ("void_weighted_density", 1, "40579fffffffffff", "42bd0003"),
    ("momentum_density", 0, "401fb07f5dc0033e", "40fd83fc"),
    ("momentum_density", 1, "402874de9bd37a6f", "4143a6f4"),
    ("acceleration_pressure_change", 0, "c0c5b3e71c71c71e", "c62d9f34"),
    ("acceleration_pressure_change", 1, "40dbc78e38e38e36", "46de3c70"),
    ("homogeneous_acceleration_pressure_change", 0, "c0dfccf8e38e38e7", "c6fe67c6"),
    ("homogeneous_acceleration_pressure_change", 1, "40f45a38e38e38e4", "47a2d1c7"),
    ("hydrostatic_gradient", 0, "40aeb3710b1feeb3", "45759b87"),
    ("hydrostatic_gradient", 1, "c07cf85c28f5c28f", "c3e7c2e6"),
    ("gas_velocity", 0, "406a0aaaaaaaaaab", "43505555"),
    ("gas_velocity", 1, "405aaaaaaaaaaaab", "42d55556"),
    ("liquid_velocity", 0, "3fec000000000000", "3f600001"),
    ("liquid_velocity", 1, "400c71c71c71c71e", "40638e34"),
    ("drift_flux_void_fraction", 0, "3fea931528579fab", "3f5498a8"),
    ("drift_flux_void_fraction", 1, "3fecedd14e76391b", "3f676e88"),
    ("rouhani_axelsson_void_fraction", 0, "3fed690055713871", "3f6b4803"),
    ("rouhani_axelsson_void_fraction", 1, "3fee65e9a6a6daea", "3f732f4e"),
    ("gregory_scott_void_fraction", 0, "3fead0cfe85f0e9b", "3f56867e"),
    ("gregory_scott_void_fraction", 1, "3feacaa19b438be1", "3f56550c"),
    ("nicklin_wilkes_davidson_void_fraction", 0, "3fea8c8817a46edc", "3f54643f"),
    ("nicklin_wilkes_davidson_void_fraction", 1, "3fea7d2541d7ad3f", "3f53e929"),
    ("dix_void_fraction", 0, "3fee60f1a2025041", "3f73078b"),
    ("dix_void_fraction", 1, "3feebf034e248837", "3f75f81b"),
    ("rouhani_axelsson_2_void_fraction", 0, "3feb59e92bfc5e0d", "3f5acf49"),
    ("rouhani_axelsson_2_void_fraction", 1, "3fed60918ef5e7e5", "3f6b048c"),
    ("zivi_void_fraction", 0, "3fef2db0bc18c7e2", "3f796d86"),
    ("zivi_void_fraction", 1, "3fef5832dbbff6f3", "3f7ac197"),
    ("chisholm_void_fraction", 0, "3feea43c2cd52d82", "3f7521e2"),
    ("chisholm_void_fraction", 1, "3feecfd5da9f059d", "3f767eaf"),
    ("smith_void_fraction", 0, "3feee3319823175c", "3f77198c"),
    ("smith_void_fraction", 1, "3fef20ef831d3ebf", "3f79077c"),
    ("armand_void_fraction", 0, "3fea94e1e0583a00", "3f54a70f"),
    ("armand_void_fraction", 1, "3fea8ec1637d9014", "3f54760b"),
    ("lockhart_martinelli_void_fraction", 0, "3fee26e48f1bde1f", "3f713725"),
    ("lockhart_martinelli_void_fraction", 1, "3feea372c0456442", "3f751b96"),
    ("fauske_void_fraction", 0, "3fed9b5df74bea5e", "3f6cdaef"),
    ("fauske_void_fraction", 1, "3fee7c34b54db4f8", "3f73e1a5"),
    ("huq_loth_void_fraction", 0, "3feed51dee498fe1", "3f76a8f0"),
    ("huq_loth_void_fraction", 1, "3fef3585ed16099c", "3f79ac2e"),
    ("baroczy_void_fraction", 0, "3feeae0a89cb9e5f", "3f757055"),
    ("baroczy_void_fraction", 1, "3feebde4476dfa32", "3f75ef22"),
]


def expect(*, ok: bool, what: object) -> None:
    """Fail the test with a diagnostic unless the condition holds."""
    if not ok:
        pytest.fail(str(what))


@pytest.mark.parametrize(("name", "index", "hex64", "hex32"), BITS)
def test_bits_of_rust_core(name: str, index: int, hex64: str, hex32: str) -> None:
    """Given two states, each precision returns the captured Rust core bits."""
    args = [PHASES[word] if word in PHASES else float(word) for word in INPUTS[name][index].split()]
    for suffix, fmt, expected in (("", "d", hex64), ("_f32", "f", hex32)):
        function = getattr(package, name + suffix)
        value = function(*args)
        expect(ok=struct.pack("<" + fmt, value) == bytes.fromhex(expected)[::-1], what=name)
        keywords = dict(zip(function.__signature__.parameters, args, strict=True))
        expect(ok=function(**keywords) == value, what=name)


BAD_PHASES = Phases(1000.0, 0.0, 1e-3, 1e-5)
ERRORS = [
    ("friction_gradient", (-0.02, 500.0, 0.05, 1000.0), (257, "darcy_f", 0, "must be at least 0")),
    ("momentum_density", (0.3, 2.0, PHASES["P"]), (513, "alpha", 1, "outside its interval")),
    (
        "drift_flux_void_fraction",
        (0.3, PHASES["P"], 0.0, 1.2, 0.1),
        (769, "mass_flux", 2, "must be greater than 0"),
    ),
    (
        "acceleration_pressure_change",
        (500.0, 0.3, 0.6, PHASES["P"], 1.5, 0.9, PHASES["Q"]),
        (1281, "x_out", 4, "outside its interval"),
    ),
    (
        "acceleration_pressure_change",
        (500.0, 0.3, 0.6, BAD_PHASES, 0.6, 0.9, PHASES["Q"]),
        (1025, "rho_gas", 3, "must be greater than 0"),
    ),
    (
        "acceleration_pressure_change",
        (500.0, 0.3, 0.6, PHASES["P"], 0.6, 0.9, BAD_PHASES),
        (1793, "rho_gas", 6, "must be greater than 0"),
    ),
    (
        "homogeneous_acceleration_pressure_change",
        (500.0, 0.3, BAD_PHASES, 0.6, PHASES["Q"]),
        (769, "rho_gas", 2, "must be greater than 0"),
    ),
    (
        "homogeneous_acceleration_pressure_change",
        (500.0, 0.3, PHASES["P"], 0.6, BAD_PHASES),
        (1281, "rho_gas", 4, "must be greater than 0"),
    ),
    ("zivi_void_fraction", (1.5, PHASES["P"]), (257, "x", 0, "outside its interval")),
]


@pytest.mark.parametrize(("name", "args", "expected"), ERRORS)
def test_error_detail(name: str, args: tuple, expected: tuple) -> None:
    """Given invalid input, the exception preserves this call's C details."""
    for suffix in ("", "_f32"):
        with pytest.raises(InvalidInputError) as caught:
            getattr(package, name + suffix)(*args)
        error = caught.value
        expect(ok=(error.status, error.name, error.position, error.reason) == expected, what=error)
        expect(ok=(error.kind, error.kind_name) == (1, "invalid_input"), what=error)
