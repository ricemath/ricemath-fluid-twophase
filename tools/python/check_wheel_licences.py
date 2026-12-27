#!/usr/bin/env python3
"""Check that every wheel contains the root licence files with matching text."""

from __future__ import annotations

import pathlib
import sys
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized(data: bytes) -> bytes:
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check(folder: pathlib.Path) -> None:
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        raise ValueError(f"no wheel files found in {folder}")
    expected = {name: normalized((ROOT / name).read_bytes()) for name in LICENCES}
    for path in wheels:
        with zipfile.ZipFile(path) as archive:
            names = set(archive.namelist())
            for name, contents in expected.items():
                matches = [member for member in names if member.endswith(f".dist-info/licenses/{name}")]
                if len(matches) != 1:
                    raise ValueError(f"{path.name}: expected one .dist-info/licenses/{name}, found {len(matches)}")
                if normalized(archive.read(matches[0])) != contents:
                    raise ValueError(f"{path.name}: {matches[0]} differs from root {name}")


def main() -> int:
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
