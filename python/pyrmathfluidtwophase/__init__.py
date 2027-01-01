# Copyright (c) 2026 Kevin J. Rice
"""Two-phase flow correlations: the compiled pyo3 module when present, else the ctypes layer.

The wheel holds the compiled module `pyrmathfluidtwophase._native_pyo3`, so an installed package
uses it. A source checkout without that module uses the ctypes layer over the C library. Both
routes give the same public names, signatures, error classes and bits.
"""

import importlib
import types

from ._native import LibraryNotFoundError
from ._phases import Phases
from ._uncertain import NearLimitWarning, Unavailable

# The compiled module is only in a built wheel, so it is found at run time, not from source.
_native_pyo3: types.ModuleType | None
try:
    _native_pyo3 = importlib.import_module(f"{__name__}._native_pyo3")
except ImportError:
    _native_pyo3 = None

# The names of the pyo3 module that are helpers, not functions of the ctypes package.
_OWN_FUNCTIONS = frozenset({"raise_for_status", "check_phases"})

if _native_pyo3 is not None:
    from importlib import metadata as _metadata

    ErrorKind = _native_pyo3.ErrorKind
    FluidTwophaseError = _native_pyo3.FluidTwophaseError
    InvalidInputError = _native_pyo3.InvalidInputError
    NoValueError = _native_pyo3.NoValueError
    NullPointerError = _native_pyo3.NullPointerError
    PanicError = _native_pyo3.PanicError
    UnknownError = _native_pyo3.UnknownError
    FUNCTIONS = {
        name: value
        for name, value in vars(_native_pyo3).items()
        if isinstance(value, types.BuiltinFunctionType) and name not in _OWN_FUNCTIONS
    }
    try:
        __version__ = _metadata.version("pyrmathfluidtwophase")
    except _metadata.PackageNotFoundError:
        __version__ = "0+unknown"
    BACKEND = "pyo3"
else:
    from ._errors import (
        ErrorKind,
        FluidTwophaseError,
        InvalidInputError,
        NoValueError,
        NullPointerError,
        PanicError,
        UnknownError,
    )
    from ._functions import FUNCTIONS
    from ._native import load

    __version__ = load().rm_fluidtwophase_version().decode()
    BACKEND = "ctypes"

__all__ = [
    "ErrorKind",
    "FluidTwophaseError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Phases",
    "Unavailable",
    "UnknownError",
    "__version__",
]
from ._numbers import _install

FUNCTIONS = _install(FUNCTIONS)

# The functions join the module and `__all__` here, from the route in use.
globals().update(FUNCTIONS)
globals()["__all__"] = [*__all__, *FUNCTIONS]
