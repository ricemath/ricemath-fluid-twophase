# Copyright (c) 2026 Kevin J. Rice
"""SVERIF D5.9, D5.10, D5.13 in Python (a script): fresh points within k, error kinds 1 to 5."""

import math
import struct
import sys
from pathlib import Path

import pyrmathfluidtwophase as package
from pyrmathfluidtwophase import FluidTwophaseError, _errors, _native

from tests.test_replay import BASE_TABLE, package_arguments

EPS = {"": 2.0**-52, "_f32": 2.0**-23}
# This oracle file contains twenty fresh points for each release 0.1 function.
# Expansion fixtures are checked separately by the complete-stream replay.
KINDS = dict(BASE_TABLE)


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


def cancel_scale(name: str, a: list[float]) -> float:
    """Return the scale S of the bound k eps (|o| + S) for dp_gas_only < dp_liquid_only (F5).

    Bounds of spec/gradient.yaml and spec/chisholm_b.yaml; 0 (bound k eps |o|) otherwise.
    """
    msh = name == "muller_steinhagen_heck_gradient"
    if not msh and name not in ("chisholm_b_multiplier", "chisholm_b_gradient"):
        return 0.0
    x, dl, dg = a[0], a[1], a[2]
    if dg >= dl:
        return 0.0
    if msh:
        return (dl + 2.0 * (dl - dg) * x) * (1.0 - x) ** (1.0 / 3.0) + dg * x**3
    gamma = math.sqrt(dg) / math.sqrt(dl)
    kind, value = kind_of("chisholm_b_coefficient", [gamma, a[3]])
    if kind != 0:
        return 0.0
    b = float(value)
    s = 1.0 + (1.0 - gamma * gamma) * (b * (x * (1.0 - x)) ** 0.875 + x**1.75)
    return s * dl if name == "chisholm_b_gradient" else s


def to_f32(value: float) -> float:
    """Return `value` rounded to the nearest f32."""
    return struct.unpack("f", struct.pack("f", value))[0]


def main() -> None:
    """Run the fresh points and the error calls; exit non-zero on the first failures."""
    lines = Path(sys.argv[1]).read_text(encoding="utf-8").splitlines()
    # `d3_` lines are the route O edge rows of tests/sverif.rs (D3.13, D3.16), not fresh points.
    rows = [line.split("\t") for line in lines if not line.startswith(("#", "function\t", "d3_"))]
    failures = []
    counts = {name: [row[0] for row in rows].count(name) for name in KINDS}
    if set(counts.values()) != {20} or len(rows) != 20 * len(KINDS):
        failures.append(f"fresh points per function: {counts}")
    for name, text, o64, o32, k64, k32, *_ in rows:
        values = [float(v) for v in text.split()]
        for suffix, oracle, k in (("", o64, k64), ("_f32", o32, k32)):
            kind, got = kind_of(name + suffix, values)
            o = float(oracle)
            typed = values if suffix == "" else [to_f32(v) for v in values]
            bound = float(k) * EPS[suffix] * (abs(o) + cancel_scale(name, typed))
            if kind != 0 or not abs(float(got) - o) <= bound:
                failures.append(f"{name}{suffix} {text}: kind {kind}, got {got}, oracle {o}")
    failures += error_calls([float(v) for v in rows[0][1].split()])
    if failures:
        sys.exit("python sverif:\n" + "\n".join(failures[:20]))
    print(f"python sverif: {len(rows)} fresh points in f64 and f32 within k; error kinds 1 to 5")


if __name__ == "__main__":
    main()
