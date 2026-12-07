# Copyright (c) 2026 Kevin J. Rice
"""Pure-Python ctypes binding of the ricemath fluid two-phase C library."""

from ._errors import (
    ErrorKind,
    FluidTwophaseError,
    InvalidInputError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)
from ._functions import FUNCTIONS, Phases
from ._native import LibraryNotFoundError, load

__version__ = load().rm_fluidtwophase_version().decode()
__all__ = [
    "ErrorKind",
    "FluidTwophaseError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Phases",
    "UnknownError",
    "__version__",
]
# The functions are made at import time, so their names join the module and `__all__` here.
globals().update(FUNCTIONS)
globals()["__all__"] = [*__all__, *FUNCTIONS]
