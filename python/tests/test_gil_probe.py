# Copyright (c) 2026 Kevin J. Rice
"""The import of the package does not turn the GIL on (the module says `gil_used = false`)."""

import os
import subprocess
import sys
import sysconfig
from pathlib import Path

import pyrmathfluidtwophase

from .gil_probe import same_or_free

ROOT = Path(__file__).resolve().parents[2]
FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is the same."""
    folder = str(Path(pyrmathfluidtwophase.__file__).resolve().parent.parent)
    env = {**os.environ, "PYTHONPATH": folder}
    done = subprocess.run(
        args=[sys.executable, "python/tests/gil_probe.py"],
        cwd=ROOT,
        env=env,
        check=False,
        capture_output=True,
        text=True,
        timeout=60,
    )
    assert done.returncode == 0, done.stderr
    before, after = (word == "True" for word in done.stdout.split())
    assert same_or_free(before=before, after=after, free_threaded=FREE_THREADED), done.stdout


def test_compare_rejects_a_wrong_pair() -> None:
    """Given a wrong pair, when compared, then it is refused."""
    assert not same_or_free(before=False, after=True, free_threaded=False)
    assert not same_or_free(before=True, after=False, free_threaded=False)
    assert not same_or_free(before=False, after=True, free_threaded=True)
    assert not same_or_free(before=True, after=True, free_threaded=True)
    assert same_or_free(before=True, after=True, free_threaded=False)
    assert same_or_free(before=False, after=False, free_threaded=True)
