# Copyright (c) 2026 Kevin J. Rice
"""Load the C library and mirror its structs and prototypes with ctypes."""

import ctypes
import functools
import importlib.util
import os
import sys
from pathlib import Path

ENVIRONMENT = "RICEMATH_FLUID_TWOPHASE_LIB"
PREFIX = "rm_fluidtwophase_"
ROOT = Path(__file__).resolve().parents[2]
BUNDLED = Path(__file__).resolve().parent / "_lib"

# C argument kinds before the outputs: "d" a real number, "p" a pointer to the phases struct.
# The outputs (a pointer to one real number, then `detail`) follow every entry.
# The order is the export order of capi/src/lib.rs.
PROTOTYPES: dict[str, str] = {
    "homogeneous_void_fraction": "dp",
    "homogeneous_density": "dp",
    "mcadams_viscosity": "dp",
    "lockhart_martinelli_xtt": "dp",
    "slip_void_fraction": "dpd",
    "zivi_void_fraction": "dp",
    "chisholm_void_fraction": "dp",
    "smith_void_fraction": "dp",
    "armand_void_fraction": "dp",
    "lockhart_martinelli_void_fraction": "dp",
    "martinelli_parameter": "dd",
    "chisholm_liquid_multiplier": "dd",
    "chisholm_gas_multiplier": "dd",
    "lockhart_martinelli_gradient": "ddd",
    "equilibrium_quality": "ddd",
    "two_phase_froude_number": "dddd",
    "two_phase_weber_number": "dddd",
    "friction_gradient": "dddd",
    "muller_steinhagen_heck_gradient": "ddd",
    "superficial_gas_velocity": "dpd",
    "superficial_liquid_velocity": "dpd",
    "slip_quality": "dpd",
    "slip_ratio": "ddp",
    "friedel_multiplier": "dpdddddd",
    "void_weighted_density": "dp",
    "momentum_density": "ddp",
    "hydrostatic_gradient": "dpdd",
    "gas_velocity": "ddpd",
    "liquid_velocity": "ddpd",
    "drift_flux_void_fraction": "dpddd",
    "rouhani_axelsson_void_fraction": "dpddd",
    "chisholm_b_coefficient": "dd",
    "chisholm_b_multiplier": "dddd",
    "chisholm_b_gradient": "dddd",
    "drift_flux_quality": "dpddd",
    "total_superficial_velocity": "dpd",
}
# The fixed functions: name -> (argument types, result type).
FIXED = {
    "error_kind": ([ctypes.c_int32], ctypes.c_int32),
    "error_kind_name": ([ctypes.c_int32], ctypes.c_char_p),
    "version": ([], ctypes.c_char_p),
}


class LibraryNotFoundError(OSError):
    """The C library is in none of the four places that `load` looks at."""


class Detail(ctypes.Structure):
    """Mirror of `rm_fluidtwophase_error_detail`."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


def phases_struct(real: type) -> type[ctypes.Structure]:
    """Return the phases struct for `ctypes.c_double` or `ctypes.c_float`."""

    class Phases(ctypes.Structure):
        """Mirror of `rm_fluidtwophase_phases` (or its `_f32` twin)."""

        _fields_ = tuple((name, real) for name in ("rho_liquid", "rho_gas", "mu_liquid", "mu_gas"))

    return Phases


PHASES = {"": phases_struct(ctypes.c_double), "_f32": phases_struct(ctypes.c_float)}
REAL = {"": ctypes.c_double, "_f32": ctypes.c_float}


def library_name() -> str:
    """Return the file name of the C library on this platform."""
    if sys.platform == "darwin":
        return "libricemath_fluid_twophase_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_fluid_twophase_capi.dll"
    return "libricemath_fluid_twophase_capi.so"


def module_file() -> Path | None:
    """Return the file of the pyo3 module, found without an import, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    if spec is None or spec.origin is None:
        return None
    return Path(spec.origin)


def library_path() -> Path:
    """Return the first existing place: the environment, `_lib/`, the build path, the module file.

    When no place holds a file, return the build path, which the error text names with the others.
    """
    named = os.environ.get(ENVIRONMENT)
    if named:
        return Path(named)
    bundled = BUNDLED / library_name()
    if bundled.is_file():
        return bundled
    built = ROOT / "target" / "release" / library_name()
    if built.is_file():
        return built
    module = module_file()
    if module is not None and module.is_file():
        return module
    return built


@functools.cache
def load() -> ctypes.CDLL:
    """Load the library and set the type of every function."""
    path = library_path()
    if not path.is_file():
        msg = (
            f"library not found at {path}; set {ENVIRONMENT} to a path, "
            f"or install a wheel that holds {BUNDLED / library_name()}, "
            f"or build it to {ROOT / 'target' / 'release'}, "
            f"or install the module file {module_file()}"
        )
        raise LibraryNotFoundError(msg)
    lib = ctypes.CDLL(str(path))
    for suffix, real in REAL.items():
        phases = ctypes.POINTER(PHASES[suffix])
        for name, kinds in PROTOTYPES.items():
            function = getattr(lib, PREFIX + name + suffix)
            inputs = [real if kind == "d" else phases for kind in kinds]
            function.argtypes = [*inputs, ctypes.POINTER(real), ctypes.POINTER(Detail)]
            function.restype = ctypes.c_int32
    for name, (arguments, result) in FIXED.items():
        function = getattr(lib, PREFIX + name)
        function.argtypes = arguments
        function.restype = result
    return lib
