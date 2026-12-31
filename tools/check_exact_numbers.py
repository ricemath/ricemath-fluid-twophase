# Exact numbers use integer fractions; cited marks document measured values,
# exact-ok marks document limits or constant tables with a formula or generator.
"""Check decimal Rust literals without changing existing arithmetic."""

from __future__ import annotations

import argparse
import re
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def check_text(text: str, filename: str) -> list[str]:
    """Return diagnostics for unmarked inexact decimal literals."""
    return []


def self_test() -> None:
    """Exercise the required rejection before implementing the checker."""
    expected = "sample.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("fn f() {\n0.3333333333333333;\n}", "sample.rs") == [expected]
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
