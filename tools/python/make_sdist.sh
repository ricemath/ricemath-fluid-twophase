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
  --exclude=./python/LICENSE-MIT --exclude=./python/LICENSE-APACHE -cf - .) | tar -xf - -C "$scratch"
cd "$scratch/python"
if python3 -c 'import maturin' 2>/dev/null; then
  python3 -m maturin sdist --out "$out"
else
  maturin sdist --out "$out"
fi
