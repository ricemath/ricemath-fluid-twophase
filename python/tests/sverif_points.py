# Copyright (c) 2026 Kevin J. Rice
"""SVERIF D5.9, D5.10, D5.13 in Python (a script, not a pytest module).

The 20 fresh oracle points of each function go through the package in f64 and f32 within the
fixture tolerance factors; a bad input and a NoValue input raise the error kinds 1 and 2; the
status check of the package raises the class of kinds 3 to 5.
"""

import math
import sys
from pathlib import Path

import ricemath_fluid_twophase as package
from ricemath_fluid_twophase import FluidTwophaseError, _errors, _native

from tests.test_replay import TABLE, package_arguments

EPS = {"": 2.0**-52, "_f32": 2.0**-23}
KINDS = dict(TABLE)


def kind_of(name: str, values: list[float]) -> tuple[int, str]:
    """Call `name` (with its suffix); return (error kind, argument name), or (0, value)."""
    try:
        value = getattr(package, name)(*package_arguments(KINDS[name.removesuffix("_f32")], values))
    except FluidTwophaseError as error:
        return int(error.kind), error.name
    return 0, repr(value)


def error_calls(base: list[float]) -> list[str]:
    """One call per error kind in f64 and f32 (kinds 1, 2) and by the status check (3 to 5)."""
    failures = []
    for suffix in EPS:
        bad = kind_of("homogeneous_void_fraction" + suffix, [math.nan, *base[1:]])
        no_value = kind_of("lockhart_martinelli_xtt" + suffix, [0.0, *base[1:]])
        if (bad, no_value[0]) != ((1, "x"), 2):
            failures.append(f"error calls{suffix}: {bad} {no_value}")
    for kind in (3, 4, 5):
        try:
            _errors.check(kind, _native.Detail())
            failures.append(f"status {kind} raises nothing")
        except FluidTwophaseError as error:
            if int(error.kind) != kind:
                failures.append(f"status {kind}: {error!r}")
    return failures


def main() -> None:
    """Run the fresh points and the error calls; exit non-zero on the first failures."""
    lines = Path(sys.argv[1]).read_text(encoding="utf-8").splitlines()
    rows = [line.split("\t") for line in lines if not line.startswith(("#", "function\t"))]
    failures = []
    counts = {name: [row[0] for row in rows].count(name) for name in KINDS}
    if set(counts.values()) != {20} or len(rows) != 20 * len(KINDS):
        failures.append(f"fresh points per function: {counts}")
    for name, text, o64, o32, k64, k32, *_ in rows:
        values = [float(v) for v in text.split()]
        for suffix, oracle, k in (("", o64, k64), ("_f32", o32, k32)):
            kind, got = kind_of(name + suffix, values)
            o = float(oracle)
            if kind != 0 or not abs(float(got) - o) <= float(k) * EPS[suffix] * abs(o):
                failures.append(f"{name}{suffix} {text}: kind {kind}, got {got}, oracle {o}")
    failures += error_calls([float(v) for v in rows[0][1].split()])
    if failures:
        sys.exit("python sverif:\n" + "\n".join(failures[:20]))
    print(f"python sverif: {len(rows)} fresh points in f64 and f32 within k; error kinds 1 to 5")


if __name__ == "__main__":
    main()
