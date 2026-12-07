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
globals().update(FUNCTIONS)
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
__all__ += list(FUNCTIONS)
