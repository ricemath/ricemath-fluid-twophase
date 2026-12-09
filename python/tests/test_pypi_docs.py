# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI page documents: files, links, URLs, forbidden text and the Python examples."""

import importlib.util
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REPO = ROOT.parent
DOCS = {name: REPO / "docs" / ("python-" + name + ".md") for name in ("install", "wheels", "notes")}
BASE = "https://github.com/ricemath/ricemath-fluid-twophase/blob/main/"


def test_files_exist_and_start_with_heading() -> None:
    """Given the three documents, when read, then each exists and starts with a heading."""
    for path in DOCS.values():
        assert path.is_file()
        assert path.read_text(encoding="utf-8").startswith("# ")


def test_relative_links_exist() -> None:
    """Given the documents, when their links are read, then each relative link has a file."""
    for path in DOCS.values():
        for target in re.findall(r"\]\(([^)]*)\)", path.read_text(encoding="utf-8")):
            if target.startswith(("https://", "#")):
                continue
            assert (path.parent / target.split("#")[0]).exists(), target


def test_pyproject_urls() -> None:
    """Given pyproject.toml, when read, then [project.urls] has the new keys as https URLs."""
    urls = tomllib.loads((ROOT / "pyproject.toml").read_text(encoding="utf-8"))["project"]["urls"]
    assert urls["Install"] == BASE + "docs/python-install.md"
    assert urls["Wheels"] == BASE + "docs/python-wheels.md"
    assert urls["Python notes"] == BASE + "docs/python-notes.md"
    assert urls["Changelog"].startswith("https://")
    assert all(value.startswith("https://") for value in urls.values())


def test_readme_links_documents() -> None:
    """Given python/README.md, when read, then it links the three documents."""
    text = (ROOT / "README.md").read_text(encoding="utf-8")
    for path in DOCS.values():
        assert BASE + "docs/" + path.name in text


def test_forbidden_text() -> None:
    """Given the documents, when searched, then no repository-work text occurs."""
    for path in DOCS.values():
        text = path.read_text(encoding="utf-8")
        for word in ("factory-progress", "dev-0", "owner", "path/to/"):
            assert word not in text


def test_python_blocks_run() -> None:
    """Given the install and notes documents, when their python blocks run, then none fails."""
    env = os.environ.copy()
    spec = importlib.util.find_spec("pyrmathfluidtwophase")
    if spec is None or Path(spec.origin or "").is_relative_to(ROOT):
        env["PYTHONPATH"] = os.pathsep.join([str(ROOT), env.get("PYTHONPATH", "")])
    for key in ("install", "notes"):
        text = DOCS[key].read_text(encoding="utf-8")
        for block in re.findall(r"```python\n(.*?)```", text, re.DOTALL):
            if block.startswith("# not run"):
                continue
            subprocess.run(
                [sys.executable, "-c", block],
                check=True,
                timeout=30,
                capture_output=True,
                env=env,
            )
