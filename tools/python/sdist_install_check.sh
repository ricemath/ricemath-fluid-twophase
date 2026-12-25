#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# Install the Python source package into a new virtual environment with no built C library, check
# that the ctypes layer loads the module file, then run the replay test on it.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: sdist_install_check.sh <folder with the .tar.gz> <results file>" >&2; exit 2; }
root=$(cd "$(dirname "$0")/../.." && pwd)
folder=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
[ -f "$results" ] || { echo "sdist check: no results file $results" >&2; exit 1; }
archive=$(ls "$folder"/*.tar.gz | head -n 1)
[ -f "$archive" ] || { echo "sdist check: no .tar.gz in $folder" >&2; exit 1; }

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
unset RICEMATH_FLUID_TWOPHASE_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
if [ -x "$work/venv/bin/python" ]; then python="$work/venv/bin/python"; else python="$work/venv/Scripts/python.exe"; fi

if "$python" -c 'import maturin' 2>/dev/null; then
  "$python" -m pip install --no-deps --no-build-isolation "$archive"
else
  # maturin is only a program here: build the wheel from the unpacked archive and install that.
  mkdir "$work/unpacked" "$work/wheel"
  tar -xzf "$archive" -C "$work/unpacked"
  (cd "$work/unpacked"/*/ && maturin build --release --offline --out "$work/wheel")
  "$python" -m pip install --no-deps --no-index --find-links "$work/wheel" pyrmathfluidtwophase
fi

# The check runs in a folder of its own, so the repository is not on the import path.
mkdir "$work/run"
cd "$work/run"
"$python" -I - <<'PY'
import importlib.util
import pathlib
import sys

spec = importlib.util.find_spec("pyrmathfluidtwophase")
if spec is None or not spec.submodule_search_locations:
    sys.exit("sdist check: pyrmathfluidtwophase is not installed")
package = pathlib.Path(next(iter(spec.submodule_search_locations)))
if (package / "_lib").exists():
    sys.exit(f"sdist check: {package / '_lib'} exists in the install")
import pyrmathfluidtwophase as package_module
from pyrmathfluidtwophase import _native

module = _native.module_file()
if module is None or not module.is_file():
    sys.exit("sdist check: the module file of the pyo3 module was not found")
if package_module.BACKEND != "pyo3":
    sys.exit("sdist check: the package did not load the pyo3 module")
if _native.library_path() != module:
    sys.exit(f"sdist check: the ctypes layer chose {_native.library_path()}, not {module}")
_native.load()
print(f"sdist check: the ctypes layer loaded {module}")
PY
export RICEMATH_FLUID_TWOPHASE_RESULTS="$results"
"$python" -m pytest -q -p no:cacheprovider --import-mode=importlib "$root/python/tests/test_replay.py" "$root/python/tests/test_threads_four.py"
