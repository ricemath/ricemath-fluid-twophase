#!/usr/bin/env python3
"""Check the checked copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default vendor/generated/num-core)
       check_core_snapshot.py --self-test  (uses copies under target/)
Standard library only. Exit 0 when the folder matches; exit 1 with a message otherwise.
"""
import hashlib
import os
import re
import shutil
import sys

DEFAULT = "vendor/generated/num-core"
LINE = re.compile(r"^file ([0-9a-f]{64}) (\S+)$")


def check(folder):
    """Return a list of problems (empty when the folder matches SNAPSHOT)."""
    problems = []
    snap = os.path.join(folder, "SNAPSHOT")
    if os.path.islink(snap) or not os.path.isfile(snap):
        return [f"{snap}: missing or linked"]
    with open(snap, encoding="utf-8") as handle:
        lines = handle.read().splitlines()
    if not any(re.match(r"^version \S+$", line) for line in lines):
        problems.append("SNAPSHOT: no version line")
    listed = {}
    for line in lines:
        if line.startswith("file "):
            match = LINE.match(line)
            if not match:
                problems.append(f"SNAPSHOT: bad line: {line}")
            else:
                listed[match.group(2)] = match.group(1)
    found = set()
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            path = os.path.join(root, name)
            if os.path.islink(path):
                problems.append(f"{path}: linked file or folder")
        for name in files:
            path = os.path.join(root, name)
            rel = os.path.relpath(path, folder).replace(os.sep, "/")
            if rel != "SNAPSHOT" and not os.path.islink(path):
                found.add(rel)
    for rel in sorted(listed):
        path = os.path.join(folder, rel)
        if rel not in found:
            problems.append(f"{rel}: missing")
            continue
        with open(path, "rb") as handle:
            digest = hashlib.sha256(handle.read()).hexdigest()
        if digest != listed[rel]:
            problems.append(f"{rel}: changed")
    for rel in sorted(found - set(listed)):
        problems.append(f"{rel}: extra")
    return problems


def self_test(folder):
    """The true copy passes; changed, missing, extra and linked files fail."""
    base = os.path.join("target", "core-snapshot-selftest")
    if os.path.exists(base):
        shutil.rmtree(base)
    os.makedirs(base)
    if check(folder):
        print("self-test: the true copy fails")
        return 1
    snap_lines = open(os.path.join(folder, "SNAPSHOT"), encoding="utf-8").read().splitlines()
    first = next(m.group(2) for m in map(LINE.match, snap_lines) if m)
    failures = 0

    def trial(name, mutate):
        nonlocal failures
        copy = os.path.join(base, name)
        shutil.copytree(folder, copy)
        mutate(copy)
        if not check(copy):
            print(f"self-test: {name} was not found")
            failures += 1

    def changed(copy):
        with open(os.path.join(copy, first), "ab") as handle:
            handle.write(b"x")

    def missing(copy):
        os.remove(os.path.join(copy, first))

    def extra(copy):
        with open(os.path.join(copy, "extra.txt"), "w", encoding="utf-8") as handle:
            handle.write("x")

    def linked(copy):
        path = os.path.join(copy, first)
        os.remove(path)
        os.symlink(os.path.abspath(os.path.join(folder, first)), path)

    trial("changed", changed)
    trial("missing", missing)
    trial("extra", extra)
    trial("linked", linked)
    shutil.rmtree(base)
    if failures:
        return 1
    print("self-test ok")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test(DEFAULT)
    folder = argv[1] if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for problem in problems:
        print(f"check_core_snapshot: {problem}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
