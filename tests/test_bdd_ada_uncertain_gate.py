"""Scenarios of tests/features/ada_uncertain_gate.feature (pytest-bdd is not installed here)."""

import contextlib
import importlib.util
import io
import re
import shutil
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent


def _load(name: str, path: Path) -> ModuleType:  # loads a tools/ script as a module
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


tool = _load("check_ada_uncertain", ROOT / "tools" / "check_ada_uncertain.py")

HEADER = tool.DEFAULT_HEADER


def test_coverage_is_complete() -> None:
    """Scenario: Coverage is complete."""
    assert tool.check(HEADER, tool.DEFAULT_ADA) == ([], [])
    assert tool.header_names(HEADER.read_text(encoding="utf-8"))


def test_a_removed_form_makes_the_check_fail(tmp_path: Path) -> None:
    """Scenario: A removed form makes the check fail (works on a copy of ada/)."""
    copy = tmp_path / "ada"
    shutil.copytree(
        ROOT / "ada", copy, ignore=shutil.ignore_patterns("obj", "alire", "config")
    )
    target = "slip_ratio"
    removed = False
    for path in sorted(copy.rglob("*.ads")):
        text = path.read_text(encoding="utf-8")
        new = re.sub(
            r"function\s+Slip_Ratio\b[^;]*(M\.Measured|Measured_Phases)[^;]*;",
            "",
            text,
            flags=re.IGNORECASE,
        )
        if new != text:
            path.write_text(new, encoding="utf-8")
            removed = True
    assert removed
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        status = tool.main(["check_ada_uncertain.py", str(HEADER), str(copy)])
    assert status == 1
    assert target in out.getvalue().split()


def test_the_gate_runs_the_check() -> None:
    """Scenario: The gate runs the check."""
    lines = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8").splitlines()
    at = [i for i, line in enumerate(lines) if "tools/check_ada_uncertain.py" in line]
    assert len(at) == 1
    line = lines[at[0]]
    assert not line.lstrip().startswith("#")
    assert "|| true" not in line
    assert "set -e" in "\n".join(lines[:60])


def test_the_user_page_shows_the_forms() -> None:
    """Scenario: The user page shows the forms."""
    page = (ROOT / "docs" / "ada.md").read_text(encoding="utf-8").lower()
    names = tool.header_names(HEADER.read_text(encoding="utf-8")) - set(tool.EXCEPTIONS)
    assert [n for n in sorted(names) if n not in page] == []
    assert "```ada" in page
    assert "plain call" in page
    assert "uncertainty" in page


def test_the_generated_pages_are_current() -> None:
    """Scenario: The generated pages are current."""
    pages = _load("check_pages", ROOT / "tools" / "check_pages.py")
    errors = pages.check(ROOT)
    assert errors == [], errors
