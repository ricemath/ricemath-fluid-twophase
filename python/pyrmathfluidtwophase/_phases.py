# Copyright (c) 2026 Kevin J. Rice
"""The Phases record: in a module of its own, so the pyo3 route does not load the C library."""

import dataclasses


@dataclasses.dataclass(frozen=True)
class Phases:
    """Liquid and gas properties (SI: kg/m³ and Pa s); each call checks them."""

    rho_liquid: float
    rho_gas: float
    mu_liquid: float
    mu_gas: float
