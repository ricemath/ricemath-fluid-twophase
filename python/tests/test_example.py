# Copyright (c) 2026 Kevin J. Rice
"""Check the documented Python example and the complete public API table."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_fluid_twophase as package

ROOT = Path(__file__).resolve().parents[2]


def expected_output(page: Path, example: str) -> str:
    """Read the nonempty text block immediately following an example marker."""
    text = page.read_text(encoding="utf-8")
    marker = f"<!-- expected output of {example} -->"
    assert text.count(marker) == 1
    after = text.split(marker, 1)[1].lstrip("\n")
    assert after.startswith("```text\n")
    block, closing, _ = after.removeprefix("```text\n").partition("```")
    assert closing
    assert block.strip(), "the expected output block must not be empty"
    return block


def test_example_matches_documents() -> None:
    """Given the example, when run, then output equals the Python and C blocks."""
    expected = expected_output(ROOT / "docs/python.md", "python/examples/example.py")
    assert expected == expected_output(ROOT / "docs/c-api.md", "capi/examples/example.c")
    result = subprocess.run(
        args=[sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert result.stdout == expected
    assert result.stderr == ""


def test_document_covers_public_api() -> None:
    """Given the document, when checked, then every public name has an API table row."""
    page = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in page
    api = page.split("## API\n", 1)[1].split("\n### Error fields\n", 1)[0]
    names = set()
    for line in api.splitlines():
        if line.startswith("| "):
            names.update(re.findall(r"`([^`]+)`", line.split("|", 2)[1]))
    assert names == set(vars(package)["__all__"])
