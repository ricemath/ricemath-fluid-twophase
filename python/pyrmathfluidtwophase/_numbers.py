# Copyright (c) 2026 Kevin J. Rice
"""Select number forms for both backends without importing numpy."""

import ctypes
import functools
import inspect
import math
import sys
from collections.abc import Callable
from fractions import Fraction

from ._errors import check
from ._native import PREFIX, Detail, load
from ._number_forms import FORMS
from ._phases import Phases


class _Ratio(ctypes.Structure):
    """Signed 64-bit numerator and denominator of the C ratio ABI."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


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
    exact = Fraction(value)
    if not -(2**63) <= exact.numerator < 2**63 or not 0 < exact.denominator < 2**63:
        message = "ratio does not fit signed 64-bit numerator and denominator"
        raise OverflowError(message)
    return _Ratio(exact.numerator, exact.denominator)


def _exact_call(name: str, values: list[object]) -> Fraction:
    """Call an exact scalar C form and return its reduced rational result."""
    function = getattr(load(), PREFIX + name + "_ratio")
    function.argtypes = [*([_Ratio] * len(values)), ctypes.POINTER(_Ratio), ctypes.POINTER(Detail)]
    function.restype = ctypes.c_int32
    out, detail = _Ratio(), Detail()
    status = function(*(_ratio(v) for v in values), ctypes.byref(out), ctypes.byref(detail))
    package = sys.modules[__package__]
    if status and package.BACKEND == "pyo3":
        sys.modules[__package__ + "._native_pyo3"].raise_for_status(
            status, detail.field.decode(), detail.reason.decode()
        )
    check(status, detail)
    return Fraction(out.num, out.den)


def _wrap(name: str, plain: Callable, single: Callable) -> Callable:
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
        if f32 != "-" and all(_float32(v) for v in [*scalars, *fields]):
            return single(*args, **kwargs)
        exact = any(isinstance(v, (int, Fraction)) for v in scalars)
        mixed = any(isinstance(v, float) or _float32(v) for v in scalars)
        if exact and not mixed and ratio == "exact":
            return _exact_call(name, values)
        if exact and not mixed and ratio == "-":
            message = f"{name} has no ratio form; see Number types"
            raise TypeError(message)
        converted = [
            Phases(*(_nearest(v) for v in vars(value).values()))
            if phase and isinstance(value, Phases)
            else _nearest(value)
            for value, (_, phase) in zip(values, params, strict=True)
        ]
        return plain(*converted)

    return call


def _install(functions: dict[str, Callable]) -> dict[str, Callable]:
    """Wrap existing plain names; keep every explicit precision name unchanged."""
    return {
        name: _wrap(name, function, functions[name + "_f32"]) if name in FORMS else function
        for name, function in functions.items()
    }
