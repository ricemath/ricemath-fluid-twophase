# Copyright (c) 2026 Kevin J. Rice
# Stubs of the compiled module pyrmfluidtwophase._native_pyo3.
# The functions have the stubs of the ctypes package (same names, parameters and defaults); a
# phases argument is any object with the fields of pyrmfluidtwophase.Phases.

import enum

from pyrmfluidtwophase import *  # noqa: F403

POSITION_BASE: int
FIELDS: tuple[str, ...]
ABI3: str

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
    def __init__(self, status: int, kind: int, kind_name: str, name: str, reason: str) -> None: ...

class InvalidInputError(FluidTwophaseError, ValueError): ...
class NoValueError(FluidTwophaseError, ArithmeticError): ...
class NullPointerError(FluidTwophaseError, ValueError): ...
class PanicError(FluidTwophaseError): ...
class UnknownError(FluidTwophaseError): ...

CLASSES: dict[int, type[FluidTwophaseError]]

def raise_for_status(status: int, name: str, reason: str) -> None: ...
def check_phases(rho_liquid: float, rho_gas: float, mu_liquid: float, mu_gas: float) -> None: ...
