# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of tests/features/fluidtwophase_python.feature; offline, with test doubles."""

import ast
import importlib
import inspect
import math
import operator
import os
import re
import subprocess
import sys
import warnings
from collections.abc import Sequence
from pathlib import Path
from typing import ClassVar

import pytest

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "python"))
LIBRARY = ROOT / "target" / "release" / "libricemath_fluid_twophase_capi.so"
os.environ.setdefault("RICEMATH_FLUID_TWOPHASE_LIB", str(LIBRARY))

fluid = importlib.import_module("pyrmathfluidtwophase")
_uncertain = importlib.import_module("pyrmathfluidtwophase._uncertain")
_functions = importlib.import_module("pyrmathfluidtwophase._functions")
FUNCTIONS = _functions.FUNCTIONS
TABLE = _functions.TABLE


if fluid.BACKEND != "ctypes" or not Path(os.environ["RICEMATH_FLUID_TWOPHASE_LIB"]).is_file():
    pytest.skip("needs the ctypes route and the built C library", allow_module_level=True)

PHASES = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
PHASE_FIELDS = ("rho_liquid", "rho_gas", "mu_liquid", "mu_gas")
NO_MEASURED_FORM: set[str] = set()
SCOPED = [name for name in TABLE if name not in NO_MEASURED_FORM]

_ORIGINAL = vars(_uncertain)["_function"]
_OBJ = operator.attrgetter("_obj")


class Base:
    """A source of uncertainty with its own standard deviation."""

    def __init__(self, sigma: float) -> None:
        """Store the standard deviation."""
        self.sigma = sigma


class Lin:
    """An affine form over base variables: the caller's operators for the tests."""

    def __init__(self, nominal: float, terms: dict[Base, float]) -> None:
        """Store the nominal value and the terms."""
        self.nominal = nominal
        self.terms = terms

    @classmethod
    def of(cls, nominal: float, sigma: float) -> "Lin":
        """Return a fresh independent measured value."""
        base = Base(sigma)
        return cls(nominal, {base: 1.0})

    @property
    def std_dev(self) -> float:
        """Return the combined standard deviation."""
        return math.sqrt(sum((c * b.sigma) ** 2 for b, c in self.terms.items()))

    def covariance(self, other: "Lin") -> float:
        """Return the covariance with another form."""
        shared = (b for b in self.terms if b in other.terms)
        return sum(self.terms[b] * other.terms[b] * b.sigma**2 for b in shared)

    def _combine(self, other: object, sign: float) -> "Lin":
        if isinstance(other, Lin):
            terms = dict(self.terms)
            for b, c in other.terms.items():
                terms[b] = terms.get(b, 0.0) + sign * c
            return Lin(self.nominal + sign * other.nominal, terms)
        return Lin(self.nominal + sign * float(other), dict(self.terms))  # type: ignore[arg-type]

    def __add__(self, other: object) -> "Lin":
        """Add a number or another form."""
        return self._combine(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: object) -> "Lin":
        """Subtract a number or another form."""
        return self._combine(other, -1.0)

    def __mul__(self, factor: float) -> "Lin":
        """Scale by a number."""
        return Lin(self.nominal * factor, {b: c * factor for b, c in self.terms.items()})

    __rmul__ = __mul__


class Simple:
    """A value with fixed attributes, for invalid deviations."""

    def __init__(self, nominal: float, std_dev: float) -> None:
        """Store the fixed attributes."""
        self.nominal = nominal
        self.std_dev = std_dev


def _args(name: str, values: Sequence[object]) -> list[object]:
    """Group the flat inputs of a function into its parameters (phases as four fields)."""
    out: list[object] = []
    flat = iter(values)
    for token in TABLE[name].split():
        if token.startswith("phases"):
            out.append(fluid.Phases(*(next(flat) for _ in PHASE_FIELDS)))
        else:
            out.append(next(flat))
    return out


def _reference_rows() -> list[tuple[str, list[float], float, list[float]]]:
    rows = []
    for line in (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines():
        if line.startswith("#") or not line.strip():
            continue
        cells = line.split("\t")
        name, n = cells[0], int(cells[1])
        if name not in FUNCTIONS or name in NO_MEASURED_FORM:
            continue
        numbers = [float(c) for c in cells[2:]]
        rows.append((name, numbers[:n], numbers[n], numbers[n + 1 : 2 * n + 1]))
    return rows


def _measure(name: str, values: list[float], sigmas: list[float]) -> list[object]:
    flat = [Lin.of(v, s) for v, s in zip(values, sigmas, strict=True)]
    return _args_objects(name, flat)


def _args_objects(name: str, flat: Sequence[object]) -> list[object]:
    out: list[object] = []
    items = iter(flat)
    for token in TABLE[name].split():
        if token.startswith("phases"):
            out.append(fluid.Phases(*(next(items) for _ in PHASE_FIELDS)))
        else:
            out.append(next(items))
    return out


def test_unchanged_plain_python_calls() -> None:
    """Given plain numbers, when run, then signature, type and bits are unchanged, no probe."""

    class Plain(float):
        probes: ClassVar[list[str]] = []

        def __getattribute__(self, item: str) -> object:
            if item in {"nominal", "std_dev"}:
                Plain.probes.append(item)
            return super().__getattribute__(item)

    before = set(sys.modules)
    for name in SCOPED:
        function = FUNCTIONS[name]
        parameters = list(inspect.signature(function).parameters)
        assert parameters == TABLE[name].split()
        assert inspect.signature(function).return_annotation is float
    row = _reference_rows()[0]
    name, values = row[0], row[1]
    plain = FUNCTIONS[name](*_args(name, values))
    again = FUNCTIONS[name](*_args(name, [Plain(v) for v in values]))
    assert type(plain) is float
    assert plain.hex() == again.hex()
    assert not Plain.probes
    assert set(sys.modules) - before <= {"pyrmathfluidtwophase._uncertain"}
    with pytest.raises(TypeError, match="real number"):
        FUNCTIONS[name](*_args(name, ["a", *values[1:]]))


def test_python_measured_arguments() -> None:
    """Given measured test objects, when run, then results agree with the reference rows."""
    assert "uncertainties" not in sys.modules
    assert len(_reference_rows()) > 20
    for name, values, value, derivatives in _reference_rows():
        sigmas = [0.01 * abs(v) + 1e-3 for v in values]
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            plain = FUNCTIONS[name](*_args(name, values))
            result = FUNCTIONS[name](*_measure(name, values, sigmas))
            zero = FUNCTIONS[name](*_measure(name, values, [0.0] * len(values)))
        assert result.nominal.hex() == plain.hex(), name
        assert zero.nominal.hex() == plain.hex(), name
        assert zero.std_dev == 0.0, name
        assert math.isclose(plain, value, rel_tol=1e-9, abs_tol=1e-12), name
        expected = math.sqrt(sum((d * s) ** 2 for d, s in zip(derivatives, sigmas, strict=True)))
        assert math.isclose(result.std_dev, expected, rel_tol=1e-6, abs_tol=1e-12), name
    # A plain number mixed with a measured one.
    mixed = fluid.martinelli_parameter(Lin.of(100.0, 5.0), 400.0)
    assert math.isclose(mixed.nominal, 0.5)
    assert mixed.std_dev > 0.0


def _recorder(monkeypatch: pytest.MonkeyPatch) -> list[dict[str, object]]:
    """Wrap the C function: record the corr matrix and the output gradient."""
    calls: list[dict[str, object]] = []
    original = _ORIGINAL

    def spy(name: str, suffix: str) -> object:
        function = original(name, suffix)

        def call(values: object, sds: object, corr: object, *rest: object) -> int:
            status = function(values, sds, corr, *rest)
            count = len(values)  # type: ignore[arg-type]
            calls.append(
                {
                    "corr": None if corr is None else list(corr),  # type: ignore[call-overload]
                    "grad": list(rest[3]),  # type: ignore[call-overload]
                    "count": count,
                },
            )
            return status

        return call

    monkeypatch.setattr(_uncertain, "_function", spy)
    return calls


def test_python_shared_input_cancellation(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given a shared measured input, when subtracted, then the combined derivative is used."""
    calls = _recorder(monkeypatch)
    x = Lin.of(0.2, 0.01)
    first = fluid.zivi_void_fraction(x, PHASES)
    second = fluid.zivi_void_fraction(x, PHASES)
    assert (first - second).std_dev == 0.0
    other = fluid.smith_void_fraction(x, PHASES)
    assert calls[-1]["corr"] is None  # one measured input: no correlation matrix
    gradient_zivi, gradient_smith = calls[0]["grad"][0], calls[-1]["grad"][0]  # type: ignore[index]
    combined = abs(gradient_zivi - gradient_smith) * 0.01
    assert math.isclose((first - other).std_dev, combined, rel_tol=1e-9)
    # Two inputs that share one base: C gets their correlation.
    shared = Lin.of(100.0, 5.0)
    twice = shared * 2.0
    fluid.martinelli_parameter(shared, twice)
    corr = calls[-1]["corr"]
    assert corr is not None
    assert [round(c, 12) for c in corr] == [1.0, 1.0, 1.0, 1.0]  # type: ignore[union-attr]
    # Independent inputs: no matrix.
    fluid.martinelli_parameter(Lin.of(100.0, 5.0), Lin.of(100.0, 5.0))
    assert calls[-1]["corr"] is None


def test_python_binding_errors() -> None:
    """Given bad inputs, when run, then the error class names std_dev or the input."""
    with pytest.raises(fluid.InvalidInputError, match="std_dev"):
        fluid.zivi_void_fraction(Simple(0.3, -1.0), PHASES)
    with pytest.raises(fluid.InvalidInputError, match="std_dev"):
        fluid.zivi_void_fraction(Simple(0.3, math.nan), PHASES)
    with pytest.raises(fluid.InvalidInputError, match="x"):
        fluid.zivi_void_fraction(Lin.of(5.0, 0.1), PHASES)

    class Bad:
        nominal = "a"
        std_dev = 0.1

    class BadSigma:
        nominal = 0.3
        std_dev = "b"

    with pytest.raises(TypeError, match="nominal of x"):
        fluid.zivi_void_fraction(Bad(), PHASES)
    with pytest.raises(TypeError, match="std_dev of x"):
        fluid.zivi_void_fraction(BadSigma(), PHASES)
    with pytest.raises(fluid.InvalidInputError, match="rho_liquid"):
        fluid.zivi_void_fraction(0.3, fluid.Phases(Lin.of(-1.0, 0.1), 1.2, 1e-3, 1e-5))
    # The five functions of module basic take measured inputs; an invalid input is refused.
    for basic in ("homogeneous_density", "homogeneous_void_fraction", "mcadams_viscosity",
                  "lockhart_martinelli_xtt"):
        with pytest.raises(fluid.InvalidInputError, match="x"):
            getattr(fluid, basic)(Lin.of(1.5, 0.01), PHASES)
    with pytest.raises(fluid.InvalidInputError, match="slip"):
        fluid.slip_void_fraction(Lin.of(0.3, 0.01), PHASES, Lin.of(-1.0, 0.1))
    # No batch function exists here.
    with pytest.raises(TypeError):
        fluid.zivi_void_fraction([Lin.of(0.3, 0.01), 0.4], PHASES)  # type: ignore[arg-type]


def test_python_limit_and_corner_warnings() -> None:
    """Given an input at a limit, when run, then NearLimitWarning names it; value kept."""
    assert issubclass(fluid.NearLimitWarning, UserWarning)
    x = Lin.of(0.0, 0.01)
    with pytest.warns(fluid.NearLimitWarning, match="input x"):
        result = fluid.zivi_void_fraction(x, PHASES)
    assert result.nominal == fluid.zivi_void_fraction(0.0, PHASES)
    assert result.std_dev > 0.0


def test_python_unavailable_outputs(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given a jump, when returned or printed, then value is None with a visible reason."""
    original = _ORIGINAL

    def jump(name: str, suffix: str) -> object:
        function = original(name, suffix)

        def call(*arguments: object) -> int:
            status = function(*arguments)
            note = arguments[5]
            _OBJ(note).value = 2 + 256
            return status

        return call

    monkeypatch.setattr(_uncertain, "_function", jump)
    result = fluid.zivi_void_fraction(Lin.of(0.3, 0.01), PHASES)
    assert isinstance(result, fluid.Unavailable)
    assert result.value is None
    assert result.unavailable["value"]
    assert "unavailable" in repr(result)

    def status_six(_name: str, _suffix: str) -> object:
        def call(*arguments: object) -> int:
            detail = _OBJ(arguments[-1])
            detail.reason = b"jump"
            return _uncertain.STATUS_UNAVAILABLE

        return call

    monkeypatch.setattr(_uncertain, "_function", status_six)
    result = fluid.zivi_void_fraction(Lin.of(0.3, 0.01), PHASES)
    assert result.unavailable == {"value": "jump"}


def _stub_pairs() -> dict[str, list[ast.FunctionDef]]:
    tree = ast.parse((ROOT / "python/pyrmathfluidtwophase/__init__.pyi").read_text())
    found: dict[str, list[ast.FunctionDef]] = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            found.setdefault(node.name, []).append(node)
    return found


def test_python_signatures_and_examples() -> None:
    """Given stubs and pages, when checked, then plain first and a later side-by-side section."""
    stubs = _stub_pairs()
    for name in SCOPED:
        for suffix in ("", "_f32"):
            plain, measured = stubs[name + suffix]
            assert [a.arg for a in plain.args.args] == TABLE[name].split()
            assert [a.arg for a in measured.args.args] == TABLE[name].split()
            assert measured.returns is not None
            assert "Measured" in ast.unparse(measured.returns)
            assert "Measured" not in ast.unparse(plain)
    readme = (ROOT / "python/README.md").read_text()
    guide = (ROOT / "docs/python.md").read_text()
    first = readme.index("## Quick start")
    later = readme.index("## Uncertain values")
    assert first < later
    assert not re.search(r"uncertain|std_dev", readme[:later], re.IGNORECASE)
    assert "plain calls do not change" in readme[later:].lower()
    assert "Plain and uncertain calls side by side" in guide
    assert "plain calls do not change" in guide.lower()
    assert guide.index("## API") < guide.index("## Uncertain inputs")


def test_python_change_guardrails() -> None:
    """Given the changed head, when the page checks run, then they pass."""
    run = subprocess.run(
        [sys.executable, "-I", "tools/check_pages.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        timeout=50,
        check=False,
    )
    assert run.returncode == 0, run.stdout + run.stderr
