"""Scenarios of tests/features/ada_uncertain_coverage.feature (pytest-bdd is not installed here)."""

import importlib.util
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
_spec = importlib.util.spec_from_file_location(
    "check_ada_uncertain", ROOT / "tools" / "check_ada_uncertain.py"
)
assert _spec is not None
assert _spec.loader is not None
tool = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(tool)

HEADER = (
    "int32_t rm_fluidtwophase_foo_bar_propagate(const double *v);\n"
    "int32_t rm_fluidtwophase_foo_bar_propagate_f32(const float *v);\n"
    "int32_t rm_fluid_twophase_foo_bar_u(rm_measured x);\n"
    "int32_t rm_fluid_twophase_foo_bar_f32_u(rm_measured_f32 x);\n"
)
ADA_HAVE = "function Foo_Bar\n  (X : M.Measured) return M.Outcome;\n"
ADA_PLAIN = "function Foo_Bar (X : Real) return Result;\n"


def _files(tmp: Path, header_text: str, ada_text: str) -> tuple[Path, Path]:
    (tmp / "h.h").write_text(header_text)
    (tmp / "ada").mkdir()
    (tmp / "ada" / "p.ads").write_text(ada_text)
    return tmp / "h.h", tmp / "ada"


def test_a_missing_form_is_reported(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    """Scenario: A missing form is reported."""
    header, ada = _files(tmp_path, HEADER, ADA_PLAIN)
    assert tool.check(header, ada, {}) == (["foo_bar"], [])
    assert tool.main(["x", str(header), str(ada)]) == 1
    assert capsys.readouterr().out == "foo_bar\n"
    (ada / "p.ads").write_text(ADA_HAVE)
    assert tool.main(["x", str(header), str(ada)]) == 0


def test_the_f32_form_counts_with_its_f64_form() -> None:
    """Scenario: The f32 form counts with its f64 form."""
    assert tool.header_names(HEADER) == {"foo_bar"}


def test_missing_names_are_in_byte_order(tmp_path: Path) -> None:
    """Missing names come out sorted."""
    text = "rm_fluidtwophase_zz_propagate(a);\nrm_fluidtwophase_aa_propagate(a);\n"
    header, ada = _files(tmp_path, text, "")
    assert tool.check(header, ada, {})[0] == ["aa", "zz"]


def test_an_exception_needs_a_real_reason(tmp_path: Path) -> None:
    """Scenario: An exception needs a real reason."""
    header, ada = _files(tmp_path, HEADER, ADA_HAVE)
    for reason in ("", "  ", "Not written yet", "not written yet."):
        assert tool.check(header, ada, {"foo_bar": reason})[1] == ["foo_bar"]
    (ada / "p.ads").write_text(ADA_PLAIN)
    assert tool.check(header, ada, {"foo_bar": "takes a slice"}) == ([], [])


def test_the_shipped_exception_list_is_valid() -> None:
    """The list in the tool has no entry without a real reason."""
    assert tool.bad_exceptions(tool.EXCEPTIONS) == []
