#!/usr/bin/env python3
"""Coverage check: each function with a _u or _propagate form in the C header needs a Measured
overload in ada/. Usage: check_ada_uncertain.py [HEADER] [ADA_DIR]. Prints each missing name in
byte order, one per line. Exit 1 when a name is missing or an exception entry is bad, else 0."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_HEADER = ROOT / "capi" / "include" / "ricemath_fluid_twophase_uncertain.h"
DEFAULT_ADA = ROOT / "ada"

# Functions that cannot have an Ada form: name -> reason. "Not written yet" is not a reason.
EXCEPTIONS = {}

BAD_REASONS = {"", "not written yet"}

_C_NAME = re.compile(r"\brm_fluid_?two?phase_([a-z0-9_]+?)(?:_propagate|_u)(_f32)?\s*\(")
_C_NAME_ALT = re.compile(r"\brm_fluidtwophase_([a-z0-9_]+?)_propagate(_f32)?\s*\(")


def header_names(text):
    """Function names with an uncertainty form; the _f32 form counts with its f64 form."""
    names = set()
    for m in _C_NAME.finditer(text):
        base = m.group(1)
        if base.endswith("_f32"):
            base = base[:-4]
        names.add(base)
    for m in _C_NAME_ALT.finditer(text):
        base = m.group(1)
        if base.endswith("_f32"):
            base = base[:-4]
        names.add(base)
    return names


_DECL = re.compile(r"\bfunction\s+(\w+)\b([^;]*);", re.IGNORECASE)


def ada_names(ada_dir):
    """Lower-case names of the functions that have a declaration taking a Measured input."""
    names = set()
    for path in sorted(Path(ada_dir).rglob("*.ads")):
        text = path.read_text(encoding="utf-8", errors="replace")
        for m in _DECL.finditer(text):
            if re.search(r"\bM\.Measured\b|\bMeasured_Phases\b|:\s*Measured\b", m.group(2)):
                names.add(m.group(1).lower())
    return names


def bad_exceptions(exceptions):
    return sorted(n for n, r in exceptions.items() if r.strip().lower().rstrip(".") in BAD_REASONS)


def check(header, ada_dir, exceptions=None):
    exceptions = EXCEPTIONS if exceptions is None else exceptions
    text = Path(header).read_text(encoding="utf-8", errors="replace")
    have = ada_names(ada_dir)
    missing = sorted(n for n in header_names(text) if n not in have and n not in exceptions)
    return missing, bad_exceptions(exceptions)


def main(argv):
    header = Path(argv[1]) if len(argv) > 1 else DEFAULT_HEADER
    ada = Path(argv[2]) if len(argv) > 2 else DEFAULT_ADA
    missing, bad = check(header, ada)
    for name in bad:
        print(name)
    for name in missing:
        print(name)
    return 1 if (missing or bad) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
