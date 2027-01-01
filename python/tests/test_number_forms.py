# Copyright (c) 2026 Kevin J. Rice
"""Type dispatch and coverage of the Python number forms."""

import ast
import csv
import dataclasses
import operator
import subprocess
import sys
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path
from typing import Any

import numpy as np
import pyrmathfluidtwophase as fluid
import pytest
from pyrmathfluidtwophase._number_forms import FORMS


def test_exact_result() -> None:
    """Given rational inputs, when an exact form runs, then it returns a Fraction."""
    result = fluid.equilibrium_quality(Fraction(3), Fraction(2), Fraction(4))
    assert isinstance(result, Fraction)
    assert result == Fraction(1, 2)


def test_large_integer_is_refused() -> None:
    """Given 2^53+1, when rounding is required, then it is refused."""
    with pytest.raises((ValueError, OverflowError)):
        fluid.martinelli_parameter(2**53 + 1, 1)


def test_bool_is_refused() -> None:
    """Given a bool, when a real argument is required, then it is refused."""
    with pytest.raises(TypeError):
        fluid.martinelli_parameter(dp_liquid=True, dp_gas=1.0)


ROOT = Path(__file__).resolve().parents[2]


def _arguments(
    name: str, convert: Callable[[Any], float | int | Fraction | np.float32]
) -> list[object]:
    """Convert the shared index example, including each real field of a phase record."""
    params, _, _, example = FORMS[name]
    arguments: list[object] = [
        fluid.Phases(*(convert(v) for v in value)) if phase else convert(value)
        for value, (_, phase) in zip(example, params, strict=True)
    ]
    return arguments


@pytest.mark.parametrize("name", FORMS)
def test_float_example(name: str) -> None:
    """Given the index example, when plain floats run, then the old backend bits remain."""
    function = getattr(fluid, name)
    args = _arguments(name, float)
    assert function(*args) == function.__wrapped__(*args)


@pytest.mark.parametrize("name", FORMS)
def test_fraction_example(name: str) -> None:
    """Given each listed ratio form, when its example runs, then it agrees with plain or exact."""
    function = getattr(fluid, name)
    params, ratio, _, _ = FORMS[name]
    args = _arguments(name, lambda v: Fraction(str(v)))
    if ratio == "-":
        with pytest.raises(TypeError, match="no ratio form"):
            function(*args)
        return
    result = function(*args)
    expected = function(*_arguments(name, float))
    assert float(result) == pytest.approx(expected, rel=2e-14)
    assert isinstance(result, Fraction if ratio == "exact" else float)
    if ratio == "exact":
        with (ROOT / "docs/number-forms.tsv").open() as stream:
            row = next(r for r in csv.DictReader(stream, delimiter="\t") if r["function"] == name)
        variables = dict(zip((p for p, _ in params), args, strict=True))
        assert result == _evaluate(ast.parse(row["formula"], mode="eval").body, variables)
    # Passing exact values as keywords must use the same dispatch path.
    assert function(**dict(zip((p for p, _ in params), args, strict=True))) == result


@pytest.mark.parametrize("name", FORMS)
def test_integer_example(name: str) -> None:
    """Given the example as integer ratios, when called, then integer dispatch is exercised."""
    ratio = FORMS[name][1]
    if ratio == "-":
        return
    # Integral example components become ints; other components remain exact fractions.
    args = _arguments(name, lambda v: int(v) if v == int(v) else Fraction(str(v)))
    assert getattr(fluid, name)(*args) == getattr(fluid, name)(
        *_arguments(name, lambda v: Fraction(str(v)))
    )


@pytest.mark.parametrize("name", FORMS)
def test_float32_example(name: str) -> None:
    """Given numpy.float32 arguments, when called, then the existing f32 form is selected."""
    args = _arguments(name, np.float32)
    assert getattr(fluid, name)(*args) == getattr(fluid, name + "_f32")(*args)


def test_index_coverage() -> None:
    """Given the shared index, when coverage runs, then every form exists or has a page reason."""
    with (ROOT / "docs/number-forms.tsv").open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    page = (ROOT / "python/README.md").read_text()
    for row in rows:
        name = row["function"]
        if not hasattr(fluid, name):
            number_types = page.split("## Number types", 1)[1].split("## Uncertain values", 1)[0]
            assert f"`{name}`" in number_types
            continue
        assert name in FORMS
        assert FORMS[name][1:3] == [row["ratio"], row["f32"]]
        assert hasattr(fluid, name)
        assert hasattr(fluid, name + "_f32")
        if row["ratio"] == "-":
            assert f"`{name}`" in page
    assert {row["function"] for row in rows} >= FORMS.keys()
    assert not {name + suffix for name in FORMS for suffix in ("_ratio", "_i64")} & set(
        getattr(fluid, "__all__")
    )


@pytest.mark.parametrize("value", [2**53 + 1, Fraction(2**53 + 1)])
def test_mixed_float_rejects_large_integer(value: int | Fraction) -> None:
    """Given a large exact integer beside a float, when called, then rounding is refused."""
    with pytest.raises(ValueError, match="exactly"):
        fluid.equilibrium_quality(value, 0.0, 1.0)


def test_large_exact_integer() -> None:
    """Given 2^53+1 in an exact form, when called, then its exact value survives."""
    assert fluid.equilibrium_quality(2**53 + 1, 0, 1) == Fraction(2**53 + 1)


def test_zero_denominator() -> None:
    """Given a zero denominator, when constructing an input, then Python refuses it."""
    with pytest.raises(ZeroDivisionError):
        fluid.martinelli_parameter(Fraction(1, 0), 1)
    with pytest.raises(ValueError, match="must be greater than h_liquid"):
        fluid.equilibrium_quality(Fraction(3), Fraction(2), Fraction(2))


def test_float32_overflow() -> None:
    """Given a value outside f32, when the explicit f32 form runs, then it is refused."""
    with pytest.raises(fluid.InvalidInputError):
        fluid.martinelli_parameter_f32(1e40, 1.0)


def test_no_numpy_import() -> None:
    """Given an interpreter without numpy, when importing the package, then numpy stays absent."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            ("import sys; import pyrmathfluidtwophase; assert 'numpy' not in sys.modules"),
        ],
        check=False,
        capture_output=True,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr


def test_phase_bool_is_refused() -> None:
    """Given a bool in a phase record, when called, then it is refused."""
    phase = fluid.Phases(rho_liquid=True, rho_gas=0.1, mu_liquid=0.001, mu_gas=0.0001)
    with pytest.raises(TypeError):
        fluid.homogeneous_void_fraction(0.5, phase)


def test_float32_phase_fields() -> None:
    """Given all f32 real fields, when a structure is passed, then its f32 call is used."""
    phase = fluid.Phases(*(np.float32(v) for v in (1000, 1, 0.001, 0.00001)))
    assert dataclasses.is_dataclass(phase)
    assert fluid.homogeneous_void_fraction(np.float32(0.5), phase) == (
        fluid.homogeneous_void_fraction_f32(np.float32(0.5), phase)
    )


def _evaluate(node: ast.AST, variables: dict) -> Fraction:
    """Evaluate the index's elementary rational formula independently of the binding."""
    if isinstance(node, ast.Name):
        return variables[node.id]
    if isinstance(node, ast.Constant):
        assert isinstance(node.value, int)
        return Fraction(node.value)
    assert isinstance(node, ast.BinOp)
    operations = {
        ast.Add: operator.add,
        ast.Sub: operator.sub,
        ast.Mult: operator.mul,
        ast.Div: operator.truediv,
        ast.Pow: operator.pow,
    }
    return operations[type(node.op)](
        _evaluate(node.left, variables), _evaluate(node.right, variables)
    )


def test_explicit_float32_bool_is_refused() -> None:
    """Given a bool, when the explicit f32 form runs, then it is refused too."""
    with pytest.raises(TypeError, match="bool"):
        fluid.martinelli_parameter_f32(dp_liquid=True, dp_gas=1.0)


def test_ratio_width_is_checked() -> None:
    """Given an oversized ratio, when crossing the C boundary, then it cannot wrap."""
    with pytest.raises(OverflowError, match="64-bit"):
        fluid.equilibrium_quality(Fraction(2**64), 0, 1)
