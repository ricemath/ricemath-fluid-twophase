# Copyright (c) 2026 Kevin J. Rice
"""Four threads give the bits of one thread; the module keeps the GIL state that it found."""

import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest

from .test_replay import load_rows
from .test_threads import snapshot

THREADS = 4


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the bits of one thread."""
    rows, _ = load_rows()
    assert rows
    single = [snapshot(row) for row in rows]
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        parts = list(pool.map(lambda start: [snapshot(row) for row in rows[start::THREADS]], range(THREADS)))
    for start, part in enumerate(parts):
        assert part == single[start::THREADS]


@pytest.mark.skipif(not hasattr(sys, "_is_gil_enabled"), reason="this Python has no sys._is_gil_enabled")
def test_import_keeps_gil_disabled() -> None:
    """Given the GIL is off before the import, when the package loads, then the GIL is still off."""
    code = (
        "import sys\n"
        "before = sys._is_gil_enabled()\n"
        "import pyrmathfluidtwophase\n"
        "sys.exit(0 if before or not sys._is_gil_enabled() else 3)\n"
    )
    # PYTHON_GIL=0 asks a free-threaded Python for no GIL; a Python with the GIL ignores it.
    env = {"PYTHON_GIL": "0"}
    first = subprocess.run([sys.executable, "-c", "import sys; print(sys._is_gil_enabled())"],
                           capture_output=True, text=True, check=True, env={**os.environ, **env})
    if first.stdout.strip() != "False":
        pytest.skip("this Python has the GIL on at start")
    done = subprocess.run([sys.executable, "-c", code], check=False, env={**os.environ, **env})
    assert done.returncode == 0
