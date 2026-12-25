# Copyright (c) 2026 Kevin J. Rice
"""Check python/README.md: the section order, the examples, the links and the text."""

import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
README = (ROOT / "README.md").read_text(encoding="utf-8")
PAIR = r"```python\n((?:(?!```).)*)```\s*```text\n((?:(?!```).)*)```"
PAIRS = re.findall(PAIR, README, re.DOTALL)
SECTIONS = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Uncertain values",
    "Accuracy",
    "Release notes",
    "Help",
]


def _run(code: str) -> str:
    env = {**os.environ, "PYTHONPATH": str(ROOT)}
    run = subprocess.run(
        args=[sys.executable, "-"],
        input=code,
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
        env=env,
        cwd=ROOT,
    )
    return run.stdout


def test_section_order() -> None:
    """Given the README, when its level 2 headings are read, then they are in the planned order."""
    heads = re.findall(r"^## (.+)$", README, re.MULTILINE)
    assert heads == SECTIONS


def test_every_example_output_matches() -> None:
    """Given each example block, when it runs, then the output equals the block after it."""
    assert len(PAIRS) > 40
    for code, expected in PAIRS:
        assert _run(code) == expected


def test_every_function_has_a_section() -> None:
    """Given the stubs, when the README is read, then each function has a full section."""
    stub = (ROOT / "pyrmathfluidtwophase" / "__init__.pyi").read_text(encoding="utf-8")
    names = [n for n in re.findall(r"^def (\w+)\(", stub, re.MULTILINE) if not n.endswith("_f32")]
    assert len(names) > 40
    for name in names:
        match = re.search(rf"^### `{name}`\n(.*?)(?=^### |^## )", README, re.DOTALL | re.MULTILINE)
        assert match, name
        for part in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{part}:**" in match.group(1), (name, part)
        assert f"`{name}_f32`" in match.group(1)


def test_pyproject_readme() -> None:
    """Given pyproject.toml, when read, then it names README.md as the readme."""
    text = (ROOT / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text


def test_links_absolute() -> None:
    """Given the README, when its links are read, then each is absolute or inside the page."""
    links = re.findall(r"\]\(([^)]*)\)|<(\S+?)>", README)
    assert links
    for inline, bare in links:
        link = inline or bare
        assert link.startswith(("https://", "#")), link
    for anchor in re.findall(r"\]\(#([^)]*)\)", README):
        assert re.search(rf"^### `{anchor}`", README, re.MULTILINE | re.IGNORECASE), anchor


def test_forbidden_text() -> None:
    """Given the README, when searched, then no repository-work text occurs."""
    for word in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        assert word not in README
    assert "justanyone.com" in README
