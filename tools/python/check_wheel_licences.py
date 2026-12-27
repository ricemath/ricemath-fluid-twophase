#!/usr/bin/env python3
"""Check that every wheel contains the root licence files with matching text."""

from __future__ import annotations

import pathlib
import sys
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized(data: bytes) -> bytes:
    """Normalize line endings for cross-platform wheel comparisons."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check(folder: pathlib.Path) -> None:
    """Require every wheel in folder to contain exact root licence text."""
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        message = f"no wheel files found in {folder}"
        raise ValueError(message)
    expected = {name: normalized((ROOT / name).read_bytes()) for name in LICENCES}
    for path in wheels:
        with zipfile.ZipFile(path) as archive:
            names = set(archive.namelist())
            for name, contents in expected.items():
                suffix = f".dist-info/licenses/{name}"
                matches = [member for member in names if member.endswith(suffix)]
                if len(matches) != 1:
                    message = f"{path.name}: expected one {suffix}, found {len(matches)}"
                    raise ValueError(message)
                if normalized(archive.read(matches[0])) != contents:
                    message = f"{path.name}: {matches[0]} differs from root {name}"
                    raise ValueError(message)


def main() -> int:
    """Run the checker for the directory argument."""
    if len(sys.argv) != 2:
        print(f"usage: {sys.argv[0]} FOLDER", file=sys.stderr)
        return 2
    try:
        check(pathlib.Path(sys.argv[1]))
    except (OSError, ValueError, zipfile.BadZipFile) as error:
        print(f"wheel licence check failed: {error}", file=sys.stderr)
        return 1
    print(f"wheel licences: ok ({sys.argv[1]})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
