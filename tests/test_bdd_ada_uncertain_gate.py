"""Scenarios of tests/features/ada_uncertain_gate.feature (pytest-bdd is not installed here)."""

import importlib.util
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
_spec = importlib.util.spec_from_file_location(
    "check_ada_uncertain", ROOT / "tools" / "check_ada_uncertain.py"
)
assert _spec is not None
assert _spec.loader is not None
tool = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(tool)

HEADER = tool.DEFAULT_HEADER
TOOL = ROOT / "tools" / "check_ada_uncertain.py"


def test_coverage_is_complete() -> None:
    """Scenario: Coverage is complete."""
    assert tool.check(HEADER, tool.DEFAULT_ADA) == ([], [])
    assert tool.header_names(HEADER.read_text(encoding="utf-8"))


def test_a_removed_form_makes_the_check_fail(tmp_path: Path) -> None:
    """Scenario: A removed form makes the check fail (works on a copy of ada/)."""
    copy = tmp_path / "ada"
    shutil.copytree(ROOT / "ada", copy, ignore=shutil.ignore_patterns("obj", "alire", "config"))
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
    done = subprocess.run(
        [sys.executable, "-I", str(TOOL), str(HEADER), str(copy)],
        capture_output=True,
        text=True,
        check=False,
    )
    assert done.returncode == 1
    assert target in done.stdout.split()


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
    done = subprocess.run(
        [sys.executable, "-I", str(ROOT / "tools" / "check_pages.py")],
        capture_output=True,
        text=True,
        check=False,
        cwd=ROOT,
    )
    assert done.returncode == 0, done.stdout + done.stderr
