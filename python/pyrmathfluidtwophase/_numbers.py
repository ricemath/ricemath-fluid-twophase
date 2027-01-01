# Copyright (c) 2026 Kevin J. Rice
"""Select number forms for both backends without importing numpy."""

import ctypes
import functools
import inspect
import math
import sys
from collections.abc import Callable
from fractions import Fraction
from typing import cast

from ._errors import check
from ._native import PREFIX, Detail, load
from ._number_forms import FORMS
from ._phases import Phases


class _Ratio(ctypes.Structure):
    """Signed 64-bit numerator and denominator of the C ratio ABI."""

    num: int
    den: int

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


class _RatioPhases(ctypes.Structure):
    """The four phase properties in the C ratio ABI."""

    _fields_ = tuple((field, _Ratio) for field in ("rho_liquid", "rho_gas", "mu_liquid", "mu_gas"))


def _float32(value: object) -> bool:
    """Recognize numpy's scalar only when numpy is already imported."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _nearest(value: object) -> object:
    """Convert exact numbers with no silent loss of an integer."""
    if isinstance(value, bool):
        message = "bool is not a real argument"
        raise TypeError(message)
    if isinstance(value, (int, Fraction)):
        result = float(value)
        if not math.isfinite(result) or (value == int(value) and int(result) != value):
            message = "integer is not held exactly by float"
            raise ValueError(message)
        return result
    return value


def _ratio(value: object) -> _Ratio:
    """Check the integer widths before crossing the C boundary."""
    if not isinstance(value, (int, float, Fraction)):
        message = "expected a real ratio argument"
        raise TypeError(message)
    exact = Fraction(value)
    if not -(2**63) <= exact.numerator < 2**63 or not 0 < exact.denominator < 2**63:
        message = "ratio does not fit signed 64-bit numerator and denominator"
        raise OverflowError(message)
    return _Ratio(exact.numerator, exact.denominator)


def _ratio_argument(value: object, *, phase: bool) -> object:
    """Build a scalar or phase argument, checking its ratio widths."""
    if not phase:
        return _ratio(value)
    if not isinstance(value, Phases):
        message = f"expected Phases, got {type(value).__name__}"
        raise TypeError(message)
    # The shortest decimal representation round-trips to the same double in C.
    fields = [
        Fraction(str(float(v))) if isinstance(v, float) or _float32(v) else v
        for v in vars(value).values()
    ]
    return ctypes.byref(_RatioPhases(*(_ratio(v) for v in fields)))


def _ratio_call(name: str, values: list[object]) -> float | Fraction:
    """Call the indexed C ratio form and preserve its exact or rounded result type."""
    params, ratio, _, _ = FORMS[name]
    result = _Ratio if ratio == "exact" else ctypes.c_double
    function = getattr(load(), PREFIX + name + "_ratio")
    function.argtypes = [
        *(ctypes.POINTER(_RatioPhases) if phase else _Ratio for _, phase in params),
        ctypes.POINTER(result),
        ctypes.POINTER(Detail),
    ]
    function.restype = ctypes.c_int32
    out, detail = result(), Detail()
    arguments = [_ratio_argument(v, phase=p) for v, (_, p) in zip(values, params, strict=True)]
    status = function(*arguments, ctypes.byref(out), ctypes.byref(detail))
    assert __package__ is not None
    package = sys.modules[__package__]
    if status and package.BACKEND == "pyo3":
        sys.modules[__package__ + "._native_pyo3"].raise_for_status(
            status, detail.field.decode(), detail.reason.decode()
        )
    check(status, detail)
    if isinstance(out, _Ratio):
        return Fraction(out.num, out.den)
    return out.value


def _wrap(name: str, plain: Callable, single: Callable, *, explicit: bool = False) -> Callable:
    """Add dispatch to an existing name, retaining its call signature."""
    params, ratio, f32, _ = FORMS[name]
    signature = inspect.signature(plain)

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        values = [bound[p] for p, _ in params]
        scalars = [v for v, (_, phase) in zip(values, params, strict=True) if not phase]
        fields = [
            field
            for value, (_, phase) in zip(values, params, strict=True)
            if phase and isinstance(value, Phases)
            for field in vars(value).values()
        ]
        if any(isinstance(v, bool) for v in [*scalars, *fields]):
            message = "bool is not a real argument"
            raise TypeError(message)
        if not explicit and f32 != "-" and all(_float32(v) for v in [*scalars, *fields]):
            return single(*args, **kwargs)
        exact = all(isinstance(v, (int, Fraction)) for v in scalars)
        if exact and not explicit:
            if ratio == "-":
                message = f"{name} has no ratio form; see Number types"
                raise TypeError(message)
            return _ratio_call(name, values)
        converted = [
            Phases(*(cast("float", _nearest(v)) for v in vars(value).values()))
            if phase and isinstance(value, Phases)
            else _nearest(value)
            for value, (_, phase) in zip(values, params, strict=True)
        ]
        return plain(*converted)

    return call


def _install(functions: dict[str, Callable]) -> dict[str, Callable]:
    """Wrap existing plain names; keep every explicit precision name unchanged."""
    wrapped = {}
    for name, function in functions.items():
        if name in FORMS:
            wrapped[name] = _wrap(name, function, functions[name + "_f32"])
        elif name.endswith("_f32") and name.removesuffix("_f32") in FORMS:
            wrapped[name] = _wrap(name.removesuffix("_f32"), function, function, explicit=True)
        else:
            wrapped[name] = function
    return wrapped
