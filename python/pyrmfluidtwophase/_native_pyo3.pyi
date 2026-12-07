# Copyright (c) 2026 Kevin J. Rice
# Stubs of the compiled module pyrmfluidtwophase._native_pyo3.
# The functions and the error classes have the stubs of the ctypes package (same names, bases,
# parameters and defaults); a phases argument is any object with the fields of
# pyrmfluidtwophase.Phases.

from pyrmfluidtwophase import *

POSITION_BASE: int
FIELDS: tuple[str, ...]
ABI3: str
CLASSES: dict[int, type[FluidTwophaseError]]

def raise_for_status(status: int, name: str, reason: str) -> None: ...
def check_phases(rho_liquid: float, rho_gas: float, mu_liquid: float, mu_gas: float) -> None: ...
