# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 wheel: import switch, ctypes fallback, wheel contents, workflow, docs and gate step.

Plain pytest (this project has no pytest-bdd). Each test name is a scenario of the task. The gate
step "Python: wheel build" runs this file in the virtual environment of the installed wheel with
RICEMATH_FLUID_TWOPHASE_EXPECT_PYO3=1 and RICEMATH_FLUID_TWOPHASE_WHEEL; the package test step
runs it from the source tree, where the wheel tests are skipped.
"""

import importlib
import inspect
import os
import re
import sys
import types
import typing
import zipfile
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
EXPECT_PYO3 = os.environ.get("RICEMATH_FLUID_TWOPHASE_EXPECT_PYO3") == "1"
WHEEL = os.environ.get("RICEMATH_FLUID_TWOPHASE_WHEEL")
PACKAGE = "pyrmathfluidtwophase"


def summary(package: types.ModuleType) -> dict:
    """Return the route, the public names, the function signatures and the error classes."""
    values = {n: getattr(package, n) for n in package.__all__}
    return {
        "backend": package.BACKEND,
        "names": sorted(values),
        "functions": {
            n: [
                (p.name, str(p.kind), repr(p.default))
                for p in inspect.signature(v).parameters.values()
            ]
            for n, v in values.items()
            if callable(v) and not isinstance(v, type)
        },
        "errors": {
            n: [b.__name__ for b in v.__mro__]
            for n, v in values.items()
            if isinstance(v, type) and issubclass(v, BaseException)
        },
        "module": package.homogeneous_void_fraction.__module__,
    }


def describe(route: str) -> dict:
    """Describe the package as imported (`route` "default") or with no `_native_pyo3` ("ctypes")."""
    if route == "default":
        return summary(importlib.import_module(PACKAGE))
    ours = [k for k in sys.modules if k == PACKAGE or k.startswith(PACKAGE + ".")]
    saved = {k: sys.modules.pop(k) for k in ours}
    try:
        # A None entry in sys.modules makes the import raise ImportError (documented sentinel).
        sys.modules[PACKAGE + "._native_pyo3"] = typing.cast("types.ModuleType", None)
        return summary(importlib.import_module(PACKAGE))
    finally:
        for k in [k for k in sys.modules if k == PACKAGE or k.startswith(PACKAGE + ".")]:
            del sys.modules[k]
        sys.modules.update(saved)


@pytest.mark.skipif(not EXPECT_PYO3, reason="needs the installed wheel (gate wheel step)")
def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, `import pyrmathfluidtwophase` uses `_native_pyo3`."""
    seen = describe("default")
    assert seen["backend"] == "pyo3"
    assert seen["module"] == "pyrmathfluidtwophase._native_pyo3"


def test_fallback_to_the_ctypes_layer() -> None:
    """Given no importable `_native_pyo3`, the ctypes layer is in use."""
    seen = describe("ctypes")
    assert seen["backend"] == "ctypes"
    assert seen["module"] != "pyrmathfluidtwophase._native_pyo3"
    assert "homogeneous_void_fraction" in seen["names"]


@pytest.mark.skipif(not EXPECT_PYO3, reason="needs the installed wheel (gate wheel step)")
def test_public_names_signatures_and_error_classes_match() -> None:
    """Given both routes, each public name exists in both, with the same signature and errors."""
    pyo3 = describe("default")
    ctypes = describe("ctypes")
    assert pyo3["names"] == ctypes["names"]
    assert pyo3["functions"] == ctypes["functions"]
    assert pyo3["errors"] == ctypes["errors"]


@pytest.mark.skipif(not WHEEL, reason="RICEMATH_FLUID_TWOPHASE_WHEEL is not set")
def test_wheel_contents() -> None:
    """Given the built wheel, it holds the pyo3 module and the ctypes layer, tagged abi3."""
    path = Path(str(WHEEL))
    assert "-abi3-" in path.name
    with zipfile.ZipFile(path) as wheel:
        names = wheel.namelist()
        tags = wheel.read(next(n for n in names if n.endswith(".dist-info/WHEEL"))).decode()
    assert [n for n in names if re.fullmatch(r"pyrmathfluidtwophase/_native_pyo3\..*(so|pyd)", n)]
    for layer in ("__init__.py", "_native.py", "_functions.py", "_errors.py", "_phases.py"):
        assert f"pyrmathfluidtwophase/{layer}" in names
    assert re.search(r"^Tag: cp311-abi3-", tags, re.MULTILINE)


def test_workflow_builds_without_publish() -> None:
    """Given wheels.yml, it builds with maturin on nine platforms; only publish publishes."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    assert text.count('"$py/python" -m maturin build --release --locked --out ../wheelhouse') == 1
    assert text.count("python -m maturin build --release --locked --out ../wheelhouse") == 1
    platforms = re.findall(r"\{ name: ([a-z0-9_-]+), os: ([a-z0-9.-]+),", text)
    assert platforms == [
        ("linux-x86_64", "ubuntu-24.04"),
        ("linux-aarch64", "ubuntu-24.04-arm"),
        ("linux-i686", "ubuntu-24.04"),
        ("musllinux-x86_64", "ubuntu-24.04"),
        ("musllinux-aarch64", "ubuntu-24.04-arm"),
        ("macos-x86_64", "macos-15-intel"),
        ("macos-arm64", "macos-15"),
        ("windows-x64", "windows-2025"),
        ("windows-arm64", "windows-11-arm"),
    ]
    code = "\n".join(line.split("#")[0] for line in text.splitlines())
    build_part = code.split("\n  publish:")[0]
    assert "publish" not in build_part.lower()
    assert "id-token" not in build_part
    assert "secrets" not in code


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, it names the compiled module of the wheel and the call overhead."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    assert "The wheel uses the compiled module `pyrmathfluidtwophase._native_pyo3`" in text
    assert "## Call overhead: ctypes vs pyo3" in text


def test_gate_wheel_step_is_not_skipped() -> None:
    """Given tools/gate.sh, its wheel step builds, installs and replays, and prints no SKIPPED."""
    text = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8")
    start = text.index('step "Python: wheel build')
    body = text[start : text.index("\nstep ", start + 1)]
    assert "SKIPPED" not in body
    assert "pip install" in body
    assert "test_replay.py" in body
    assert 'p.BACKEND == "pyo3"' in body
    build = text[text.index('step "Python: pyo3') : start]
    assert "require_tool maturin" in build
    assert "(cd python && " in build
    assert "maturin build" in build
