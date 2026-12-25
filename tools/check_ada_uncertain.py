"""Coverage check of the Ada uncertainty forms against the C header.

Each function with a _u or a _propagate form in the C header needs an overload in ada/ that takes
a Measured input. Usage: check_ada_uncertain.py [HEADER] [ADA_DIR]. The check prints each missing
name in byte order, one on each line. It exits 1 when a name is missing or an exception entry is
bad, and 0 when none is missing.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_HEADER = ROOT / "capi" / "include" / "ricemath_fluid_twophase_uncertain.h"
DEFAULT_ADA = ROOT / "ada"

# Functions that cannot have an Ada form: name -> reason. "Not written yet" is not a reason.
EXCEPTIONS: dict[str, str] = {
    "phases": (
        "a C struct type (rm_fluid_twophase_phases_u), not a function; "
        "Ada has Measured_Phases"
    ),
}

BAD_REASONS = {"", "not written yet"}

_C_NAME = re.compile(r"\brm_fluid_?two?phase_([a-z0-9_]+?)(?:_propagate|_u)(?:_f32)?\s*\(")
_DECL = re.compile(r"\bfunction\s+(\w+)\b([^;]*);", re.IGNORECASE)
_MEASURED = re.compile(r"\bM\.Measured\b|\bMeasured_Phases\b|:\s*Measured\b")


def header_names(text: str) -> set[str]:
    """Return the function names with a form; an _f32 form counts with its f64 form."""
    names: set[str] = set()
    names.update(found.group(1).removesuffix("_f32") for found in _C_NAME.finditer(text))
    return names


def ada_names(ada_dir: Path) -> set[str]:
    """Return the lower-case names of the functions that have a Measured overload."""
    names = set()
    for path in sorted(Path(ada_dir).rglob("*.ads")):
        text = path.read_text(encoding="utf-8", errors="replace")
        for found in _DECL.finditer(text):
            if _MEASURED.search(found.group(2)):
                names.add(found.group(1).lower())
    return names


def bad_exceptions(exceptions: dict[str, str]) -> list[str]:
    """Return the names of the exception entries with no real reason."""
    bad = [n for n, r in exceptions.items() if r.strip().lower().rstrip(".") in BAD_REASONS]
    return sorted(bad)


def check(
    header: Path, ada_dir: Path, exceptions: dict[str, str] | None = None
) -> tuple[list[str], list[str]]:
    """Return the sorted missing names and the sorted bad exception names."""
    exceptions = EXCEPTIONS if exceptions is None else exceptions
    text = Path(header).read_text(encoding="utf-8", errors="replace")
    have = ada_names(ada_dir)
    missing = sorted(n for n in header_names(text) if n not in have and n not in exceptions)
    return missing, bad_exceptions(exceptions)


def main(argv: list[str]) -> int:
    """Print the names that fail and return the exit status."""
    header = Path(argv[1]) if len(argv) > 1 else DEFAULT_HEADER
    ada = Path(argv[2]) if len(argv) > 2 else DEFAULT_ADA
    missing, bad = check(header, ada)
    for name in (*bad, *missing):
        sys.stdout.write(name + "\n")
    return 1 if (missing or bad) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
