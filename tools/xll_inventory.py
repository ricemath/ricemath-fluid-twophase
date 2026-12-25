#!/usr/bin/env python3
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
    names: list[str] = []
    for header in sorted((root / "capi" / "include").glob("*uncertain*.h")):
        for match in PROPAGATE.finditer(header.read_text(encoding="utf-8")):
            if match.group(1) not in names:
                names.append(match.group(1))
    return names


def xll_names(root: Path) -> set[str]:
    text = (root / "excel-xll" / "src" / "udf_list.h").read_text(encoding="utf-8")
    return set(UDFU.findall(text))


def missing(root: Path = ROOT) -> list[str]:
    have = xll_names(root)
    return [name for name in header_names(root) if name not in have]


def main(argv: list[str]) -> int:
    names = missing()
    if "--first-half" in argv:
        names = names[: (len(names) + 1) // 2]
    for name in names:
        print(name)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
