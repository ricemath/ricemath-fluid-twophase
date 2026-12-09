# Copyright (c) 2026 Kevin J. Rice
"""Time one call through the ctypes layer and through the pyo3 module (docs/python.md).

Run from the repository root after the gate step "Python: pyo3" extracted the module:
PYTHONPATH=python RICEMATH_FLUID_TWOPHASE_LIB=target/release/libricemath_fluid_twophase_capi.so
python3 python/examples/call_overhead.py target/pyo3/pkg
"""

import importlib
import sys
import timeit

import pyrmathfluidtwophase as ctypes_layer

CALLS = 200_000
REPEATS = 5


def main() -> None:
    """Print the best time per call of each route, in nanoseconds."""
    ctypes_layer.__path__.append(sys.argv[1])
    pyo3 = importlib.import_module("pyrmathfluidtwophase._native_pyo3")
    phases = ctypes_layer.Phases(998.0, 1.2, 1.0e-3, 1.8e-5)
    routes = (
        ("ctypes f64", ctypes_layer.homogeneous_void_fraction),
        ("pyo3 f64", pyo3.homogeneous_void_fraction),
        ("ctypes f32", ctypes_layer.homogeneous_void_fraction_f32),
        ("pyo3 f32", pyo3.homogeneous_void_fraction_f32),
    )
    for label, function in routes:
        best = min(timeit.repeat(lambda f=function: f(0.3, phases), number=CALLS, repeat=REPEATS))
        sys.stdout.write(f"{label}: {best / CALLS * 1e9:.0f} ns per call\n")
    sys.stdout.write(f"Python {sys.version.split()[0]}\n")


if __name__ == "__main__":
    main()
