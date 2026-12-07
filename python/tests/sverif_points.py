# Copyright (c) 2026 Kevin J. Rice
"""SVERIF D5.9, D5.10, D5.13 in Python: fresh points and one error call per kind.

Run as a script (not a pytest module): the 20 fresh oracle points of each function go through the
package in f64 and f32 within the fixture tolerance factors; a bad input and a NoValue input raise
the error kinds 1 and 2; the status check of the package raises the class of kinds 3 to 5.
"""

import math
import sys
from collections.abc import Callable
from pathlib import Path

import ricemath_fluid_twophase as package
from ricemath_fluid_twophase import (
    FluidTwophaseError,
    InvalidInputError,
    NoValueError,
    Phases,
    _errors,
    _functions,
    _native,
)

EPS = {"": 2.0**-52, "_f32": 2.0**-23}
PER_FUNCTION = 20
FUNCTION_COUNT = 47
PHASE_VALUES = 4


def group(name: str, values: list[float]) -> list[object]:
    """Group the flat values into the arguments of `name` (a Phases takes four values)."""
    args: list[object] = []
    position = 0
    for parameter in _functions.TABLE[name].split():
        if parameter.startswith("phases"):
            args.append(Phases(*values[position : position + PHASE_VALUES]))
            position += PHASE_VALUES
        else:
            args.append(values[position])
            position += 1
    return args


def fresh(path: Path) -> tuple[int, list[float]]:
    """Check every fresh row; return the row count and the first homogeneous_void_fraction row."""
    counts: dict[str, int] = {}
    failures: list[str] = []
    base: list[float] = []
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith(("#", "function\t")):
            continue
        name, text, o64, o32, k64, k32 = line.split("\t")[:6]
        values = [float(v) for v in text.split(" ")]
        if name == "homogeneous_void_fraction" and not base:
            base = values
        counts[name] = counts.get(name, 0) + 1
        for suffix, oracle, k in (("", o64, k64), ("_f32", o32, k32)):
            o = float(oracle)
            try:
                y = getattr(package, name + suffix)(*group(name, values))
            except FluidTwophaseError as error:
                failures.append(f"{name}{suffix} {text}: {error}")
                continue
            if not abs(y - o) <= float(k) * EPS[suffix] * abs(o):
                failures.append(f"{name}{suffix} {text}: got {y}, oracle {o}")
    if len(counts) != FUNCTION_COUNT or set(counts.values()) != {PER_FUNCTION}:
        failures.append(f"fresh points per function: {counts}")
    if failures:
        sys.exit("python sverif: " + "\n".join(failures[:20]))
    return sum(counts.values()), base


def raised(call: Callable[[], object]) -> FluidTwophaseError | None:
    """Return the package error of `call`, or None when it returns."""
    try:
        call()
    except FluidTwophaseError as error:
        return error
    return None


def expect(condition: object, message: str) -> None:
    """Stop with `message` when `condition` is false."""
    if not condition:
        sys.exit(f"python sverif: {message}")


def error_calls(base: list[float]) -> None:
    """One call per error kind, in f64 and f32."""
    bad = group("homogeneous_void_fraction", [math.nan, *base[1:]])
    no_value = group("lockhart_martinelli_xtt", [0.0, *base[1:]])
    for suffix in EPS:
        hvf = getattr(package, "homogeneous_void_fraction" + suffix)
        xtt = getattr(package, "lockhart_martinelli_xtt" + suffix)
        error = raised(lambda f=hvf: f(*bad))
        expect(
            isinstance(error, InvalidInputError)
            and error.kind == _errors.ErrorKind.INVALID_INPUT
            and error.name == "x",
            f"NaN quality{suffix}: {error!r}",
        )
        error = raised(lambda f=xtt: f(*no_value))
        expect(
            isinstance(error, NoValueError) and error.kind == _errors.ErrorKind.NO_VALUE,
            f"zero quality Xtt{suffix}: {error!r}",
        )
    for kind in (
        _errors.ErrorKind.NULL_POINTER,
        _errors.ErrorKind.PANIC,
        _errors.ErrorKind.UNKNOWN_ERROR,
    ):
        error = raised(lambda k=kind: _errors.check(int(k), _native.Detail()))
        expect(error is not None and error.kind == kind, f"status {int(kind)}: {error!r}")


def main() -> None:
    """Run the fresh points and the error calls."""
    default = Path(__file__).resolve().parents[2] / "tests/sverif/generated/fresh_points.tsv"
    path = Path(sys.argv[1]) if len(sys.argv) > 1 else default
    count, base = fresh(path)
    error_calls(base)
    print(f"python sverif: {count} fresh points in f64 and f32 within k; error kinds 1 to 5")


if __name__ == "__main__":
    main()
