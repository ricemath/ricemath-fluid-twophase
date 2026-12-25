# Copyright (c) 2026 Kevin J. Rice
"""Uncertain arguments: one call to the C `_propagate` function, then the caller's operators.

Only a failed plain number check reaches this module, so plain calls never import or probe
anything here. An uncertain value is any object with numeric `nominal` and `std_dev` attributes.
An optional method `covariance(other)` supplies the correlations. No uncertainty package is
imported.
"""

import ctypes
import dataclasses
import math
import warnings
from collections.abc import Callable

from ._errors import check
from ._native import PREFIX, REAL, Detail, load
from ._phases import Phases

KIND_NEAR_LIMIT = 1
KIND_UNAVAILABLE = 2
STATUS_UNAVAILABLE = 6
KIND_MASK = 255
POSITION_BASE = 256
PHASE_FIELDS = ("rho_liquid", "rho_gas", "mu_liquid", "mu_gas")


class NearLimitWarning(UserWarning):
    """An input is at a limit or corner of the validity range; the value and gradient hold."""


@dataclasses.dataclass(frozen=True)
class Unavailable:
    """A result with no value: `value` is None and `unavailable` maps the field to its reason."""

    value: None
    unavailable: dict[str, str]


_CONFIGURED: set[str] = set()


class _Measured:
    """Reads an attribute of an uncertain object that has already been checked."""

    @staticmethod
    def read(value: object, name: str) -> object:
        return value.__getattribute__(name)


def _function(name: str, suffix: str) -> Callable[..., int]:
    """Return the C `_propagate` function, with its argument types set once."""
    lib = load()
    full = f"{PREFIX}{name}_propagate{suffix}"
    function = getattr(lib, full)
    if full not in _CONFIGURED:
        pointer = ctypes.POINTER(REAL[suffix])
        function.argtypes = [
            pointer,
            pointer,
            pointer,
            pointer,
            pointer,
            ctypes.POINTER(ctypes.c_int32),
            pointer,
            ctypes.POINTER(Detail),
        ]
        function.restype = ctypes.c_int32
        _CONFIGURED.add(full)
    note_text = lib.rm_fluidtwophase_note_text
    note_text.argtypes = [ctypes.c_int32]
    note_text.restype = ctypes.c_char_p
    return function


def _flatten(names: list[str], kinds: str, bound: dict[str, object]) -> list[tuple[str, object]]:
    """Return the inputs in plain order: each phases argument as its four fields."""
    flat: list[tuple[str, object]] = []
    for name, kind in zip(names, kinds, strict=True):
        value = bound[name]
        if kind == "d":
            flat.append((name, value))
        elif isinstance(value, Phases):
            flat.extend((f"{name}.{field}", getattr(value, field)) for field in PHASE_FIELDS)
        else:
            message = f"expected Phases, got {type(value).__name__}"
            raise TypeError(message)
    return flat


def _number(label: str, what: str, value: object) -> float:
    """Return `value` as a float or raise a TypeError that names the input."""
    try:
        return float(value)  # type: ignore[arg-type]
    except (TypeError, ValueError):
        message = f"{what} of {label} is not a number: {value!r}"
        raise TypeError(message) from None


def _correlation(items: list[object | None], sigma: list[float]) -> list[float] | None:
    """Return the row-major correlation matrix from `covariance`, or None when independent."""
    count = len(items)
    matrix = [0.0] * (count * count)
    found = False
    for i in range(count):
        matrix[i * count + i] = 1.0
    for i in range(count):
        for j in range(i + 1, count):
            a, b = items[i], items[j]
            if a is None or b is None or sigma[i] <= 0.0 or sigma[j] <= 0.0:
                continue
            covariance = getattr(a, "covariance", None)
            if a is b:
                rho = 1.0
            elif callable(covariance):
                rho = _number("covariance", "value", covariance(b)) / (sigma[i] * sigma[j])
            else:
                continue
            rho = max(-1.0, min(1.0, rho))
            if rho != 0.0:
                found = True
            matrix[i * count + j] = matrix[j * count + i] = rho
    return matrix if found else None


def _collect(
    suffix: str, flat: list[tuple[str, object]], error: TypeError
) -> tuple[list[float], list[float], list[object | None]]:
    """Split the arguments into nominals, deviations and uncertain objects."""
    real = REAL[suffix]
    nominal: list[float] = []
    sigma: list[float] = []
    items: list[object | None] = []
    for label, value in flat:
        try:
            real(value)
        except TypeError:
            if not (hasattr(value, "nominal") and hasattr(value, "std_dev")):
                raise error from None
            nominal.append(_number(label, "nominal", _Measured.read(value, "nominal")))
            sigma.append(_number(label, "std_dev", _Measured.read(value, "std_dev")))
            items.append(value)
        else:
            nominal.append(float(value))  # type: ignore[arg-type]
            sigma.append(0.0)
            items.append(None)
    if all(item is None for item in items):
        raise error
    return nominal, sigma, items


def _call(
    name: str,
    suffix: str,
    columns: tuple[list[float], list[float], list[object | None]],
) -> tuple[int, float, int, object, Detail]:
    """Call the C function; return status, value, note, gradient and detail."""
    nominal, sigma, items = columns
    real = REAL[suffix]
    count = len(nominal)
    function = _function(name, suffix)
    matrix = _correlation(items, sigma)
    array = real * count
    corr = None if matrix is None else (real * (count * count))(*matrix)
    out_value, out_std, note = real(), real(), ctypes.c_int32()
    gradient = array()
    detail = Detail()
    status = function(
        array(*nominal),
        array(*sigma),
        corr,
        ctypes.byref(out_value),
        ctypes.byref(out_std),
        ctypes.byref(note),
        gradient,
        ctypes.byref(detail),
    )
    return status, out_value.value, note.value, gradient, detail


def propagate(
    name: str,
    suffix: str,
    layout: tuple[list[str], str],
    bound: dict[str, object],
    error: TypeError,
) -> object:
    """Evaluate `name` for uncertain arguments; raise `error` when no argument is uncertain."""
    if not hasattr(load(), f"{PREFIX}{name}_propagate{suffix}"):
        raise error  # the C library has no measured form of this function
    flat = _flatten(*layout, bound)
    columns = _collect(suffix, flat, error)
    items = columns[2]
    count = len(flat)
    status, value, note, gradient, detail = _call(name, suffix, columns)
    labels = [label for label, _ in flat]
    if status == STATUS_UNAVAILABLE:
        return Unavailable(None, {"value": detail.reason.decode() or "unavailable"})
    check(status, detail)
    kind = note & KIND_MASK
    position = note // POSITION_BASE - 1
    if kind == KIND_UNAVAILABLE:
        text = load().rm_fluidtwophase_note_text(note).decode()
        return Unavailable(None, {"value": text})
    if kind == KIND_NEAR_LIMIT:
        where = labels[position] if 0 <= position < count else "an input"
        message = f"{name}: input {where} is at a limit or corner of its validity range"
        warnings.warn(message, NearLimitWarning, stacklevel=4)
    terms = [
        gradient[i] * (items[i] - items[i].nominal)  # type: ignore[attr-defined,operator]
        for i in range(count)
        if items[i] is not None
    ]
    if math.isnan(value):
        return Unavailable(None, {"value": "value is not a number"})
    return value + sum(terms)  # type: ignore[call-overload]
