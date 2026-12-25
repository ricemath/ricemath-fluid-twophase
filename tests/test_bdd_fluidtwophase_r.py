# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of tests/features/fluidtwophase_r.feature; offline, with test doubles.

The module builds the R package over the built C library into a temporary folder and runs the
testthat file r/tests/testthat/test-uncertain.R once. Each scenario reads its own result.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
LIBRARY_DIR = ROOT / "target" / "release"
LIBRARY = LIBRARY_DIR / "libricemath_fluid_twophase_capi.so"

R_PROGRAM = shutil.which("R")
RSCRIPT_PROGRAM = shutil.which("Rscript")
if R_PROGRAM is None or RSCRIPT_PROGRAM is None or not LIBRARY.is_file():
    pytest.skip("needs R and the built C library", allow_module_level=True)
R_BIN: str = R_PROGRAM
RSCRIPT_BIN: str = RSCRIPT_PROGRAM

# A command runs through a child interpreter that reads its argument list from the environment.


def _run(
    argv: list[str], env: dict[str, str], cwd: Path | None = None
) -> subprocess.CompletedProcess[str]:
    """Run a command and return its result."""
    env = {**env, "ARGV": json.dumps(argv)}
    return subprocess.run(
        [
            sys.executable,
            "-I",
            "-c",
            "import json,os,subprocess as p;exit(p.call(json.loads(os.environ['ARGV'])))",
        ],
        cwd=cwd,
        env=env,
        capture_output=True,
        text=True,
        timeout=50,
        check=False,
    )


RUNNER = r"""
library(testthat); library(fluidtwophase)
r <- as.data.frame(test_file("test-uncertain.R", reporter = "silent"))
for (i in seq_len(nrow(r))) cat(r$test[i], r$failed[i] + r$error[i], r$nb[i], sep = "\t", "\n")
"""


@pytest.fixture(scope="module")
def outcome() -> dict[str, tuple[int, int]]:
    """Install the package into a temporary folder; return failures and checks per scenario."""
    results = ROOT / "target" / "r" / "fixture_results.tsv"
    env = dict(os.environ)
    env["PKG_CPPFLAGS"] = f"-I{ROOT / 'capi' / 'include'}"
    env["PKG_LIBS"] = f"-L{LIBRARY_DIR} -Wl,-rpath,{LIBRARY_DIR} -lricemath_fluid_twophase_capi"
    if results.is_file():
        env["RICEMATH_FLUID_TWOPHASE_RESULTS"] = str(results)
    with tempfile.TemporaryDirectory() as work:
        shutil.copytree(ROOT / "r", Path(work) / "pkg")
        (Path(work) / "lib").mkdir()
        install = _run([R_BIN, "CMD", "INSTALL", f"--library={work}/lib", f"{work}/pkg"], env)
        assert install.returncode == 0, install.stdout + install.stderr
        env["R_LIBS"] = f"{work}/lib"
        run = _run([RSCRIPT_BIN, "-e", RUNNER], env, ROOT / "r" / "tests" / "testthat")
    assert run.returncode == 0, run.stdout + run.stderr
    found: dict[str, tuple[int, int]] = {}
    for line in run.stdout.splitlines():
        parts = line.rstrip().split("\t")
        if len(parts) >= 3:
            found[parts[0]] = (int(float(parts[1])), int(float(parts[2])))
    return found


def _scenario(outcome: dict[str, tuple[int, int]], name: str) -> None:
    assert name in outcome, f"scenario {name} did not run"
    failures, checks = outcome[name]
    assert failures == 0, f"scenario {name}: {failures} failures"
    assert checks > 0


def test_r_unchanged_plain_calls(outcome: dict[str, tuple[int, int]]) -> None:
    """Given plain numbers, when each R function runs, then bits and signatures are unchanged."""
    _scenario(outcome, "Unchanged plain R calls")


def test_r_measured_arguments(outcome: dict[str, tuple[int, int]]) -> None:
    """Given an S3 double in any position, when run, then results agree with the reference."""
    _scenario(outcome, "R measured arguments")


def test_r_shared_input_cancellation(outcome: dict[str, tuple[int, int]]) -> None:
    """Given a shared input in two calls, when subtracted, then the std_dev cancels."""
    _scenario(outcome, "R shared input cancellation")


def test_r_binding_errors(outcome: dict[str, tuple[int, int]]) -> None:
    """Given bad inputs, when run, then the error class names std_dev or the input."""
    _scenario(outcome, "R binding errors")


def test_r_limit_and_corner_warnings(outcome: dict[str, tuple[int, int]]) -> None:
    """Given an input at a limit, when run, then a near_limit warning names the input."""
    _scenario(outcome, "R limit and corner warnings")


def test_r_unavailable_outputs(outcome: dict[str, tuple[int, int]]) -> None:
    """Given a jump, when returned or printed, then value is NA with a visible reason."""
    _scenario(outcome, "R unavailable outputs")


def test_r_usage_examples() -> None:
    """Given r/README.md, when checked, then plain usage comes first, then the side-by-side."""
    readme = (ROOT / "r/README.md").read_text()
    first = readme.index("## Example")
    later = readme.index("## Uncertain inputs")
    assert first < later
    assert "uncertain" not in readme[:later].lower()
    assert "std_dev" not in readme[:later]
    assert "A plain call does not change" in readme[later:]
    assert "zivi_void_fraction(x, water_air)" in readme[later:]
    assert "zivi_void_fraction(0.01, water_air)" in readme[later:]


def test_r_complete_offline_acceptance() -> None:
    """Given the complete head, when the page checks run, then they pass."""
    run = subprocess.run(
        [sys.executable, "-I", "tools/check_pages.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        timeout=50,
        check=False,
    )
    assert run.returncode == 0, run.stdout + run.stderr
