"""List the uncertainty functions of the C header that excel-xll/ has no _U form for.

Reads capi/include/*uncertain*.h and excel-xll/src/udf_list.h at run time and prints the names
in the order of the header (the _f32 form counts with its f64 form). It writes no file.
Use --first-half to print only the first half of the missing names (rounded up).
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PROPAGATE = re.compile(r"^int32_t rm_fluidtwophase_(\w+?)_propagate(_f32)?\(", re.MULTILINE)
UDFU = re.compile(r"^UDFU\((\w+),", re.MULTILINE)


def header_names(root: Path) -> list[str]:
    """Return the f64 names with a _propagate form, in header order."""
    names: list[str] = []
    for header in sorted((root / "capi" / "include").glob("*uncertain*.h")):
        for match in PROPAGATE.finditer(header.read_text(encoding="utf-8")):
            if match.group(1) not in names:
                names.append(match.group(1))
    return names


def xll_names(root: Path) -> set[str]:
    """Return the names that excel-xll/ has a _U form for."""
    text = (root / "excel-xll" / "src" / "udf_list.h").read_text(encoding="utf-8")
    return set(UDFU.findall(text))


def missing(root: Path = ROOT) -> list[str]:
    """Return the header names without a _U form, in header order."""
    have = xll_names(root)
    return [name for name in header_names(root) if name not in have]


def main(argv: list[str]) -> int:
    """Print the names; return 0."""
    names = missing()
    if "--first-half" in argv:
        names = names[: (len(names) + 1) // 2]
    for name in names:
        print(name)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
