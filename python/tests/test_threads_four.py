# Copyright (c) 2026 Kevin J. Rice
"""Four threads give the bits of one thread; the module keeps the GIL state that it found."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pyrmathfluidtwophase
import pytest

from .test_replay import load_rows
from .test_threads import snapshot

THREADS = 4


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each has the bits of one thread."""
    rows, _ = load_rows()
    assert rows
    single = [snapshot(row) for row in rows]
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        parts = list(
            pool.map(lambda start: [snapshot(row) for row in rows[start::THREADS]], range(THREADS))
        )
    for start, part in enumerate(parts):
        assert part == single[start::THREADS]


@pytest.mark.skipif(
    not hasattr(sys, "_is_gil_enabled"), reason="this Python has no sys._is_gil_enabled"
)
def test_import_keeps_gil_disabled() -> None:
    """Given the GIL is off before the import, when the package loads, then the GIL is still off."""
    code = (
        "import sys\n"
        "before = sys._is_gil_enabled()\n"
        "import pyrmathfluidtwophase\n"
        "print(before, sys._is_gil_enabled())\n"
    )
    done = subprocess.run(
        args=[sys.executable, "-"],
        input=code,
        cwd=Path(pyrmathfluidtwophase.__file__).parent.parent,
        check=True,
        capture_output=True,
        text=True,
        timeout=30,
    )
    before, after = done.stdout.split()
    if before == "True":
        pytest.skip("this Python runs with the GIL on")
    assert after == "False"
