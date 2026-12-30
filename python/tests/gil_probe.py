# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, in a fresh process.

Usage: gil_probe.py. It prints one line: `before after` (each True or False). The module also
holds `same_or_free`, the compare function that test_gil_probe.py uses.
"""

import importlib
import sys


def gil_enabled() -> bool:
    """Return True when the GIL is on; a Python without the function always has a lock."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def same_or_free(*, before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the import did not turn the lock on.

    A Python with a lock must give the same value twice. A free-threaded Python must give False
    twice: the compiled module says `gil_used = false`, so the import keeps the lock off.
    """
    if free_threaded:
        return not before and not after
    return before == after


def main() -> None:
    """Read the state, import the package, read the state again."""
    before = gil_enabled()
    importlib.import_module("pyrmathfluidtwophase")
    print(before, gil_enabled())


if __name__ == "__main__":
    main()
