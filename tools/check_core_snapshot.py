"""Check the checked copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default vendor/generated/ricemath-core)
       check_core_snapshot.py --self-test  (uses copies under target/)
Standard library only. Exit 0 when the folder matches; exit 1 with a message otherwise.
"""

import hashlib
import re
import shutil
import sys
from pathlib import Path

DEFAULT = Path("vendor/generated/ricemath-core")
LINE = re.compile(r"^file ([0-9a-f]{64}) (\S+)$")


def read_snapshot(folder: Path) -> tuple[dict[str, str], list[str]]:
    """Return the listed files with their digests, and the problems of SNAPSHOT itself."""
    snap = folder / "SNAPSHOT"
    if snap.is_symlink() or not snap.is_file():
        return {}, [f"{snap}: missing or linked"]
    lines = snap.read_text(encoding="utf-8").splitlines()
    problems = []
    if not any(re.match(r"^version \S+$", line) for line in lines):
        problems.append("SNAPSHOT: no version line")
    listed = {}
    for line in lines:
        if line.startswith("file "):
            match = LINE.match(line)
            if match:
                listed[match.group(2)] = match.group(1)
            else:
                problems.append(f"SNAPSHOT: bad line: {line}")
    return listed, problems


def check(folder: Path) -> list[str]:
    """Return the problems of a folder (an empty list when it matches SNAPSHOT)."""
    listed, problems = read_snapshot(folder)
    if not listed:
        return problems or ["SNAPSHOT: no file lines"]
    found = set()
    for path in sorted(folder.rglob("*")):
        if path.is_symlink():
            problems.append(f"{path}: linked file or folder")
        elif path.is_file() and path.name != "SNAPSHOT":
            found.add(path.relative_to(folder).as_posix())
    for rel in sorted(listed):
        if rel not in found:
            problems.append(f"{rel}: missing")
        elif hashlib.sha256((folder / rel).read_bytes()).hexdigest() != listed[rel]:
            problems.append(f"{rel}: changed")
    problems.extend(f"{rel}: extra" for rel in sorted(found - set(listed)))
    return problems


def mutate(copy: Path, kind: str, first: str, source: Path) -> None:
    """Change a copy of the folder in one way."""
    target = copy / first
    if kind == "changed":
        with target.open("ab") as handle:
            handle.write(b"x")
    elif kind == "missing":
        target.unlink()
    elif kind == "extra":
        (copy / "extra.txt").write_text("x", encoding="utf-8")
    else:
        target.unlink()
        target.symlink_to((source / first).resolve())


def self_test(folder: Path) -> int:
    """Run the true copy and four changed copies; return the exit code."""
    base = Path("target") / "core-snapshot-selftest"
    if base.exists():
        shutil.rmtree(base)
    base.mkdir(parents=True)
    if check(folder):
        print("self-test: the true copy fails")
        return 1
    listed, _ = read_snapshot(folder)
    first = min(listed)
    failures = 0
    for kind in ("changed", "missing", "extra", "linked"):
        copy = base / kind
        shutil.copytree(folder, copy)
        mutate(copy, kind, first, folder)
        if not check(copy):
            print(f"self-test: {kind} was not found")
            failures += 1
    shutil.rmtree(base)
    if failures:
        return 1
    print("self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the check or the self-test."""
    if argv[1:] == ["--self-test"]:
        return self_test(DEFAULT)
    folder = Path(argv[1]) if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for problem in problems:
        print(f"check_core_snapshot: {problem}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
