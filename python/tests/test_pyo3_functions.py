# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 functions against the ctypes functions: names, signatures, bits, errors, GIL, stubs.

The gate step "Python: pyo3" sets RICEMATH_FLUID_TWOPHASE_PYO3_DIR to the folder of the built
module; without it the tests are skipped.
"""

import array
import ast
import importlib
import inspect
import os
import struct
import sys
import threading
import time
from collections.abc import Callable
from pathlib import Path

import pyrmfluidtwophase
import pytest
from pyrmfluidtwophase import _errors
from pyrmfluidtwophase._functions import FUNCTIONS, TABLE, Phases

PYO3_DIR = os.environ.get("RICEMATH_FLUID_TWOPHASE_PYO3_DIR")
if not PYO3_DIR:
    pytest.skip("RICEMATH_FLUID_TWOPHASE_PYO3_DIR is not set", allow_module_level=True)
pyrmfluidtwophase.__path__.append(PYO3_DIR)
native = importlib.import_module("pyrmfluidtwophase._native_pyo3")

STUBS = Path(pyrmfluidtwophase.__file__).resolve().parent / "_native_pyo3.pyi"
# The names of the module that are not functions of the ctypes package (part a).
OWN_FUNCTIONS = {"raise_for_status", "check_phases"}
SUFFIXES = ("", "_f32")
WATER_AIR = Phases(998.0, 1.2, 1.0e-3, 1.8e-5)
STEAM = Phases(740.0, 36.0, 9.0e-5, 1.9e-5)
BAD_PHASES = Phases(-1.0, 1.2, 1.0e-3, 1.8e-5)
# A test input for each parameter name (no fixture: any value in or out of the domain serves,
# because each case compares the two layers).
VALUES = {
    "x": 0.3,
    "x_in": 0.1,
    "x_out": 0.4,
    "alpha": 0.6,
    "alpha_in": 0.5,
    "alpha_out": 0.8,
    "slip": 1.5,
    "c": 20.0,
    "c0": 1.1,
    "drift_velocity": 0.2,
    "martinelli": 0.7,
    "gamma": 5.0,
    "mass_flux": 500.0,
    "diameter": 0.05,
    "g": 9.81,
    "sigma": 0.07,
    "sin_angle": 1.0,
    "density": 300.0,
    "darcy_f": 0.02,
    "dp_liquid": 100.0,
    "dp_gas": 30.0,
    "dp_liquid_only": 100.0,
    "dp_gas_only": 3000.0,
    "f_liquid_only": 0.02,
    "f_gas_only": 0.025,
    "enthalpy": 1.5e6,
    "h_liquid": 1.0e6,
    "h_gas": 2.7e6,
    "phases": WATER_AIR,
    "phases_in": WATER_AIR,
    "phases_out": STEAM,
}
NAMES = sorted(FUNCTIONS)


def outcome(function: Callable[..., float], *args: object) -> tuple[str, object]:
    """Return ("bits", the 64-bit pattern) or ("error", class name, status)."""
    try:
        value = function(*args)
    except _errors.FluidTwophaseError as error:
        return ("error", (type(error).__name__, error.status, error.name, error.reason))
    except native.FluidTwophaseError as error:
        return ("error", (type(error).__name__, error.status, error.name, error.reason))
    except TypeError as error:
        return ("error", (type(error).__name__,))
    return ("bits", struct.pack("<d", value))


def arguments(name: str, **changes: object) -> list[object]:
    """Return the test arguments of the function `name`, with some names changed."""
    base = name.removesuffix("_f32")
    return [changes.get(n, VALUES[n]) for n in TABLE[base].split()]


def shape(function: Callable[..., float]) -> list[tuple[str, object, object]]:
    """Return the name, kind and default of each parameter."""
    parameters = inspect.signature(function).parameters.values()
    return [(p.name, p.kind, p.default) for p in parameters]


def test_public_names_and_signatures_match() -> None:
    """Each public function exists in both layers, with the same parameters and defaults."""
    module_functions = {
        n for n in dir(native) if not n.startswith("_") and inspect.isbuiltin(getattr(native, n))
    }
    assert module_functions - OWN_FUNCTIONS == set(FUNCTIONS)
    for name in NAMES:
        assert shape(getattr(native, name)) == shape(FUNCTIONS[name]), name


def test_f64_and_f32_forms_exist() -> None:
    """Each function of the ctypes package has its f64 and f32 forms in the module."""
    for base in TABLE:
        for suffix in SUFFIXES:
            assert base + suffix in FUNCTIONS
            assert callable(getattr(native, base + suffix))


@pytest.mark.parametrize("name", NAMES)
def test_inputs_give_equal_bits(name: str) -> None:
    """The same inputs give the same bits (or the same error) in both layers."""
    args = arguments(name)
    assert outcome(getattr(native, name), *args) == outcome(FUNCTIONS[name], *args)


def test_most_functions_return_a_value() -> None:
    """The test inputs reach the math of most functions, not only the checks."""
    values = sum(outcome(getattr(native, n), *arguments(n))[0] == "bits" for n in NAMES)
    assert values >= len(NAMES) * 3 // 4


@pytest.mark.parametrize("name", NAMES)
def test_invalid_input_raises_the_ctypes_error(name: str) -> None:
    """A property outside its domain, or a NaN first input, raises the same class and status."""
    first = TABLE[name.removesuffix("_f32")].split()[0]
    cases = [arguments(name, **{first: float("nan")})]
    phases = [n for n in TABLE[name.removesuffix("_f32")].split() if n.startswith("phases")]
    cases += [arguments(name, **{p: BAD_PHASES}) for p in phases]
    for args in cases:
        left = outcome(getattr(native, name), *args)
        right = outcome(FUNCTIONS[name], *args)
        assert left == right, (name, args)


@pytest.mark.parametrize(
    "bad",
    [array.array("d", [0.3]), array.array("f", [0.3]), b"", bytearray(), memoryview(b"")],
)
def test_buffer_inputs_raise_the_ctypes_error_class(bad: object) -> None:
    """The ctypes package has no slice input: a buffer in a real or a phases input is a TypeError
    in both layers."""
    for name in ("homogeneous_density", "homogeneous_density_f32", "martinelli_parameter"):
        for position in range(len(arguments(name))):
            args = arguments(name)
            args[position] = bad
            assert outcome(getattr(native, name), *args) == ("error", ("TypeError",))
            assert outcome(FUNCTIONS[name], *args) == ("error", ("TypeError",))


def test_no_slice_parameter_and_no_default() -> None:
    """No function of the ctypes package takes a slice or has a default; the module matches."""
    for name in NAMES:
        for parameter in inspect.signature(FUNCTIONS[name]).parameters.values():
            assert parameter.annotation in {float, Phases}
            assert parameter.default is inspect.Parameter.empty
        assert all(d is inspect.Parameter.empty for _, _, d in shape(getattr(native, name)))


def test_keyword_arguments_match() -> None:
    """Calls by keyword give the same bits in both layers."""
    for name in NAMES:
        keywords = dict(zip(TABLE[name.removesuffix("_f32")].split(), arguments(name), strict=True))
        left = struct.pack("<d", getattr(native, name)(**keywords))
        right = struct.pack("<d", FUNCTIONS[name](**keywords))
        assert left == right, name


def test_gil_is_released_around_pure_math() -> None:
    """With no forced thread switch, a second thread runs only while a call releases the GIL."""
    started = threading.Event()
    ran = threading.Event()

    def other() -> None:
        started.set()
        ran.set()

    interval = sys.getswitchinterval()
    sys.setswitchinterval(1000.0)
    try:
        worker = threading.Thread(target=other)
        worker.start()
        deadline = time.monotonic() + 20.0
        calls = 0
        while not ran.is_set() and time.monotonic() < deadline:
            native.homogeneous_density(0.3, WATER_AIR)
            calls += 1
    finally:
        sys.setswitchinterval(interval)
    worker.join(5.0)
    assert ran.is_set(), f"the other thread did not run in {calls} calls"


def test_stubs_match_the_module() -> None:
    """Each public function of the module has a stub with the same parameters and defaults."""
    tree = ast.parse(STUBS.read_text())
    stubs = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
    for name in sorted(set(FUNCTIONS) | OWN_FUNCTIONS):
        assert name in stubs, name
        stub = stubs[name].args
        assert not stub.defaults
        assert not stub.kw_defaults
        assert [a.arg for a in stub.args] == [p[0] for p in shape(getattr(native, name))], name
