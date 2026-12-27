#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Usage: tools/python/make_sdist.sh <output folder>
# Make the Python source package from a scratch copy of the repository. The crate file list puts
# LICENSE-MIT and LICENSE-APACHE of the root in the archive root, so the copy has no
# python/LICENSE-* files: maturin refuses the same archive path from two files.
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: make_sdist.sh <output folder>" >&2; exit 2; }
root=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$1"
out=$(cd "$1" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
(cd "$root" && tar --exclude=./target --exclude=./python/pyo3/target --exclude=./.git \
  --exclude=./python/LICENSE-MIT --exclude=./python/LICENSE-APACHE --exclude=./python/NOTICE -cf - .) | tar -xf - -C "$scratch"
cd "$scratch/python"
if python3 -c 'import maturin' 2>/dev/null; then
  python3 -m maturin sdist --out "$out"
else
  maturin sdist --out "$out"
fi
# maturin leaves out the checked copy of the number crate (the crate file list excludes vendor/), but
# python/pyo3/Cargo.toml patches ricemath-core to it, so add it to the archive.
python3 -I - "$out" "$scratch/vendor/generated/ricemath-core" <<'PY'
import io
import pathlib
import sys
import tarfile

folder, vendor = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
for archive in folder.glob("*.tar.gz"):
    with tarfile.open(archive) as source:
        members = [(m, source.extractfile(m).read() if m.isfile() else None) for m in source.getmembers()]
    top = members[0][0].name.split("/")[0]
    with tarfile.open(archive, "w:gz") as target:
        for member, data in members:
            target.addfile(member, None if data is None else io.BytesIO(data))
        for path in sorted(vendor.rglob("*")):
            if path.is_file() and "target" not in path.relative_to(vendor).parts:
                target.add(path, arcname=f"{top}/vendor/generated/ricemath-core/{path.relative_to(vendor).as_posix()}", recursive=False)
PY
