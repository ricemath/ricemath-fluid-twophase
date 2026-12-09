# Copyright (c) 2026 Kevin J. Rice
"""Check python/README.md: the example runs, its output matches, links and text are clean."""

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
README = (ROOT / "README.md").read_text(encoding="utf-8")


def test_example_output_matches() -> None:
    """Given the README, when its example runs, then the output equals the output block."""
    match = re.search(r"```python\n(.*?)```\s*```text\n(.*?)```", README, re.DOTALL)
    assert match
    run = subprocess.run(
        args=[sys.executable, "-"],
        input=match.group(1),
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    assert run.stdout == match.group(2)


def test_pyproject_readme() -> None:
    """Given pyproject.toml, when read, then it names README.md as the readme."""
    text = (ROOT / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text


def test_links_absolute() -> None:
    """Given the README, when its links are read, then each starts with https://."""
    links = re.findall(r"\]\(([^)]*)\)|<(\S+?)>", README)
    assert links
    for inline, bare in links:
        assert (inline or bare).startswith("https://")


def test_forbidden_text() -> None:
    """Given the README, when searched, then no repository-work text occurs."""
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in README
