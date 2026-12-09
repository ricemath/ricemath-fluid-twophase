# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/pyo3_errors.feature: the pyo3 module and the ctypes error classes.

The gate step "Python: pyo3" sets RICEMATH_FLUID_TWOPHASE_PYO3_DIR to the folder of the built
module; without it the tests are skipped.
"""

import importlib
import json
import os
import re
from pathlib import Path

import pyrmathfluidtwophase
import pytest
from pyrmathfluidtwophase import _errors
from pyrmathfluidtwophase._native import Detail

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
PYO3_DIR = os.environ.get("RICEMATH_FLUID_TWOPHASE_PYO3_DIR")
if not PYO3_DIR:
    pytest.skip("RICEMATH_FLUID_TWOPHASE_PYO3_DIR is not set", allow_module_level=True)
pyrmathfluidtwophase.__path__.append(PYO3_DIR)
native = importlib.import_module("pyrmathfluidtwophase._native_pyo3")

CLASS_NAMES = (
    "FluidTwophaseError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
STATUS_ATTRIBUTES = ("status", "kind", "kind_name", "name", "reason", "position")


def detail(name: str, reason: str) -> Detail:
    """Return a C detail struct with a field name and a reason."""
    value = Detail()
    value.field = name.encode()
    value.reason = reason.encode()
    return value


def ctypes_error(status: int, name: str, reason: str) -> _errors.FluidTwophaseError:
    """Return the exception that the ctypes layer raises for a status."""
    with pytest.raises(_errors.FluidTwophaseError) as caught:
        _errors.check(status, detail(name, reason))
    return caught.value


def pyo3_error(status: int, name: str, reason: str) -> Exception:
    """Return the exception that the pyo3 module raises for a status."""
    with pytest.raises(native.FluidTwophaseError) as caught:
        native.raise_for_status(status, name, reason)
    return caught.value


def assert_same_error(left: Exception, right: Exception) -> None:
    """Check the class name, the message and the status attributes of two exceptions."""
    assert type(left).__name__ == type(right).__name__
    assert str(left) == str(right)
    for attribute in STATUS_ATTRIBUTES:
        assert getattr(left, attribute) == getattr(right, attribute), attribute
    for field in _errors.FIELDS:
        assert getattr(left, field) is None
        assert getattr(right, field) is None


def test_pyo3_package_is_outside_the_root_workspace() -> None:
    """Scenario: pyo3 package is outside the root workspace."""
    # The gate step writes the output of `cargo metadata --no-deps` at the root to this file.
    path = Path(os.environ.get("RICEMATH_FLUID_TWOPHASE_METADATA", "target/pyo3/metadata.json"))
    metadata = json.loads((path if path.is_absolute() else ROOT / path).read_text(encoding="utf-8"))
    manifests = [package["manifest_path"] for package in metadata["packages"]]
    assert manifests
    assert not [path for path in manifests if Path(path).parent == PACKAGE]
    assert not [member for member in metadata["workspace_members"] if "pyo3" in member]
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    lines = [line for line in text.splitlines() if "python/pyo3" in line]
    assert lines == ['exclude = ["python/pyo3"]']
    workspace = text.split("\n[workspace]\n", 1)[1].split("\n[", 1)[0]
    assert 'exclude = ["python/pyo3"]' in workspace.splitlines()


def test_compiled_module_imports() -> None:
    """Scenario: compiled module imports."""
    assert native.__name__ == "pyrmathfluidtwophase._native_pyo3"
    assert native.ABI3 == "abi3-py311"
    file_name = Path(native.__file__).name
    assert file_name.startswith("_native_pyo3.")
    assert ".abi3." in file_name


def test_error_classes_match_the_ctypes_layer() -> None:
    """Scenario: error classes match the ctypes layer."""
    assert native.POSITION_BASE == _errors.POSITION_BASE
    assert native.FIELDS == _errors.FIELDS
    assert {k.name: int(k) for k in native.ErrorKind} == {k.name: int(k) for k in _errors.ErrorKind}
    assert {int(k): c.__name__ for k, c in native.CLASSES.items()} == {
        int(k): c.__name__ for k, c in _errors.CLASSES.items()
    }
    for name in CLASS_NAMES:
        mine, theirs = getattr(native, name), getattr(_errors, name)
        assert mine.__name__ == theirs.__name__ == name
        assert mine.__module__ == "pyrmathfluidtwophase._native_pyo3"
        assert [b.__name__ for b in mine.__bases__] == [b.__name__ for b in theirs.__bases__]
        assert [b.__name__ for b in mine.__mro__] == [b.__name__ for b in theirs.__mro__]
    for kind in _errors.ErrorKind:
        status = int(kind) + _errors.POSITION_BASE
        left, right = ctypes_error(status, "x", "why"), pyo3_error(status, "x", "why")
        assert sorted(vars(left)) == sorted(vars(right))
        assert left.status == right.status == status


@pytest.mark.parametrize("kind", [1, 2, 3, 4, 5, 6, 255])
@pytest.mark.parametrize("position", [None, 0, 1, 4])
def test_status_maps_to_the_same_error_class(kind: int, position: int | None) -> None:
    """Scenario: status maps to the same error class (each kind, with and without a position)."""
    status = kind if position is None else kind + _errors.POSITION_BASE * (position + 1)
    left = ctypes_error(status, "mass_flux", "is negative")
    right = pyo3_error(status, "mass_flux", "is negative")
    assert_same_error(left, right)
    expected = _errors.CLASSES.get(kind, _errors.FluidTwophaseError).__name__
    assert type(right).__name__ == expected
    assert type(right) is native.CLASSES.get(kind, native.FluidTwophaseError)
    assert native.raise_for_status(0, "", "") is None


def test_status_maps_to_the_same_error_class_for_a_core_error() -> None:
    """Scenario: status maps to the same error class (a Rust core error, argument `phases`)."""
    with pytest.raises(native.InvalidInputError) as caught:
        native.check_phases(-1.0, 1.0, 1.0e-3, 1.0e-5)
    right = caught.value
    assert isinstance(right, ValueError)
    assert right.status == 1 + _errors.POSITION_BASE
    assert right.position == 0
    assert right.name == "rho_liquid"
    left = ctypes_error(right.status, right.name, right.reason)
    assert_same_error(left, right)
    assert native.check_phases(1000.0, 1.0, 1.0e-3, 1.0e-5) is None


def test_no_numpy_crate_and_no_unsafe() -> None:
    """Scenario: no numpy crate and no unsafe."""
    for name in ("Cargo.toml", "Cargo.lock"):
        text = (PACKAGE / name).read_text(encoding="utf-8")
        assert not re.search(r'^(name = "numpy"|numpy\s*=)', text, re.MULTILINE), name
    sources = sorted((PACKAGE / "src").rglob("*.rs"))
    assert sources
    for source in sources:
        assert not re.search(r"\bunsafe\b", source.read_text(encoding="utf-8")), source


def test_gate_runs_the_pyo3_step() -> None:
    """Scenario: gate runs the pyo3 step (the gate itself is not run again from here)."""
    gate = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8")
    start = gate.index('step "Python: pyo3')
    end = gate.index("step ", start + 1)
    body = gate[start:end]
    assert "maturin build" in body
    assert "python/pyo3/Cargo.toml" in body
    assert "python/tests/test_bdd_pyo3_errors.py" in body
    assert gate.rstrip().splitlines()[-1] == "printf '\\nGATE GREEN\\n'"
