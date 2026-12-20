# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 functions against the ctypes functions: names, signatures, bits, errors, GIL, stubs.

The module is skipped without RICEMATH_FLUID_TWOPHASE_PYO3_DIR, as test_bdd_pyo3_errors.py is.
"""

import array
import ast
import inspect
import struct
import sys
import threading
import time
from collections.abc import Callable
from pathlib import Path

import pyrmathfluidtwophase
import pytest
from pyrmathfluidtwophase import _errors
from pyrmathfluidtwophase._functions import FUNCTIONS, TABLE, Phases

from .test_bdd_pyo3_errors import native

STUBS = Path(pyrmathfluidtwophase.__file__).resolve().parent
# The names of the module that are not functions of the ctypes package (part a).
OWN_FUNCTIONS = {"raise_for_status", "check_phases"}
WATER_AIR = Phases(998.0, 1.2, 1.0e-3, 1.8e-5)
STEAM = Phases(740.0, 36.0, 9.0e-5, 1.9e-5)
BAD_PHASES = Phases(-1.0, 1.2, 1.0e-3, 1.8e-5)
# A test input for each parameter name. No fixture: any value in or out of the domain serves,
# because each case compares the two layers.
NUMBERS = (
    "x=0.3 x_in=0.1 x_out=0.4 alpha=0.6 alpha_in=0.5 alpha_out=0.8 slip=1.5 c=20 c0=1.1 "
    "drift_velocity=0.2 martinelli=0.7 gamma=5 mass_flux=500 diameter=0.05 g=9.81 sigma=0.07 "
    "sin_angle=1 density=300 darcy_f=0.02 dp_liquid=100 dp_gas=30 dp_liquid_only=100 "
    "p_r=0.25 roughness_um=1 molar_mass=18 heat_flux=10000 pressure=1e6 x_tt=0.25 "
    "re_tp=10000 rho_liquid=1000 rho_gas=1.2 mu_liquid=0.001 k_liquid=0.6 h_fg=2.2e6 "
    "length=1 delta_t=10 w=1.5 p0=1e6 rho0=500 b=2 "
    "dp_gas_only=3000 f_liquid_only=0.02 f_gas_only=0.025 enthalpy=1.5e6 h_liquid=1e6 h_gas=2.7e6"
)
VALUES: dict[str, object] = {k: float(v) for k, v in (w.split("=") for w in NUMBERS.split())}
VALUES |= {"phases": WATER_AIR, "phases_in": WATER_AIR, "phases_out": STEAM}
NAMES = sorted(FUNCTIONS)


def outcome(function: Callable[..., float], *args: object, **kwargs: object) -> tuple:
    """Return ("bits", the 64-bit pattern) or ("error", class name, status, name, reason)."""
    try:
        value = function(*args, **kwargs)
    except (_errors.FluidTwophaseError, native.FluidTwophaseError) as e:
        return ("error", (type(e).__name__, e.status, e.name, e.reason))
    except TypeError as e:
        return ("error", (type(e).__name__,))
    return ("bits", struct.pack("<d", value))


def parameters(name: str) -> list[str]:
    """Return the parameter names of the function `name` (f64 or f32)."""
    return TABLE[name.removesuffix("_f32")].split()


def arguments(name: str, **changes: object) -> list[object]:
    """Return the test arguments of the function `name`, with some names changed."""
    return [changes.get(n, VALUES[n]) for n in parameters(name)]


def shape(function: Callable[..., float]) -> list[tuple[str, object, object]]:
    """Return the name, kind and default of each parameter."""
    return [(p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()]


def test_public_names_and_signatures_match() -> None:
    """Each public function exists in both layers, with the same parameters and no defaults."""
    names = {n for n in dir(native) if inspect.isbuiltin(getattr(native, n))}
    assert names - OWN_FUNCTIONS == set(FUNCTIONS)
    for name in NAMES:
        assert shape(getattr(native, name)) == shape(FUNCTIONS[name]), name
        assert all(d is inspect.Parameter.empty for _, _, d in shape(FUNCTIONS[name]))


def test_f64_and_f32_forms_exist() -> None:
    """Each function of the ctypes package has its f64 and f32 forms in the module."""
    for base in TABLE:
        assert {base, base + "_f32"} <= set(FUNCTIONS)
        assert all(callable(getattr(native, base + s)) for s in ("", "_f32"))


@pytest.mark.parametrize("name", NAMES)
def test_inputs_give_equal_bits(name: str) -> None:
    """The same inputs, by position or keyword, give the same bits or error in both layers."""
    args = arguments(name)
    assert outcome(getattr(native, name), *args) == outcome(FUNCTIONS[name], *args)
    keywords = dict(zip(parameters(name), args, strict=True))
    assert outcome(getattr(native, name), **keywords) == outcome(FUNCTIONS[name], **keywords)


def test_most_functions_return_a_value() -> None:
    """The test inputs reach the math of most functions, not only the checks."""
    values = sum(outcome(getattr(native, n), *arguments(n))[0] == "bits" for n in NAMES)
    assert values >= len(NAMES) * 3 // 4


@pytest.mark.parametrize("name", NAMES)
def test_invalid_input_raises_the_ctypes_error(name: str) -> None:
    """A property outside its domain, or a NaN first input, raises the same class and status."""
    cases = [arguments(name, **{parameters(name)[0]: float("nan")})]
    cases += [arguments(name, **{p: BAD_PHASES}) for p in parameters(name) if "phases" in p]
    for args in cases:
        assert outcome(getattr(native, name), *args) == outcome(FUNCTIONS[name], *args), args


@pytest.mark.parametrize(
    "bad", [array.array("d", [0.3]), array.array("f", [0.3]), b"", bytearray(), memoryview(b"")]
)
def test_buffer_inputs_raise_the_ctypes_error_class(bad: object) -> None:
    """A buffer in a real or a phases input is a TypeError in both layers (no slice inputs)."""
    for name in ("homogeneous_density", "homogeneous_density_f32", "martinelli_parameter"):
        for position in range(len(parameters(name))):
            args = arguments(name)
            args[position] = bad
            assert outcome(getattr(native, name), *args) == ("error", ("TypeError",))
            assert outcome(FUNCTIONS[name], *args) == ("error", ("TypeError",))


def test_gil_is_released_around_pure_math() -> None:
    """With no forced thread switch, a second thread runs only while a call releases the GIL."""
    ran = threading.Event()
    interval = sys.getswitchinterval()
    sys.setswitchinterval(1000.0)
    try:
        worker = threading.Thread(target=ran.set)
        worker.start()
        deadline = time.monotonic() + 20.0
        while not ran.is_set() and time.monotonic() < deadline:
            native.homogeneous_density(0.3, WATER_AIR)
    finally:
        sys.setswitchinterval(interval)
    worker.join(5.0)
    assert ran.is_set()


def test_stubs_match_the_module() -> None:
    """Each public function of the module has a stub with the same parameters and defaults."""
    assert "__init__.pyi" in (STUBS / "_native_pyo3.pyi").read_text()
    stubs = {}
    for file in ("__init__.pyi", "_native_pyo3.pyi"):
        tree = ast.parse((STUBS / file).read_text())
        stubs |= {n.name: n.args for n in tree.body if isinstance(n, ast.FunctionDef)}
    for name in sorted(set(FUNCTIONS) | OWN_FUNCTIONS):
        assert not stubs[name].defaults + stubs[name].kw_defaults, name
        assert [a.arg for a in stubs[name].args] == [p[0] for p in shape(getattr(native, name))]
