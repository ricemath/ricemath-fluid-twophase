#!/usr/bin/env bash
# Swift package gate: check the generated files, build the C library, run the tests and the
# example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

fail() { echo "Swift gate: $*" >&2; exit 1; }

echo "== Swift: wrapper files are generated"
python3 -I tools/gen_swift.py --check || fail "run python3 -I tools/gen_swift.py"
if grep -n "unsafeFlags" swift/Package.swift >/dev/null; then fail "Package.swift has unsafeFlags"; fi

echo "== Swift: C library"
cargo build --release --offline --locked -p ricemath-fluid-twophase-capi
lib="$PWD/target/release"
[ -f "$lib/libricemath_fluid_twophase_capi.so" ] || fail "no libricemath_fluid_twophase_capi.so in target/release"

echo "== Swift: replay data"
mkdir -p target/swift
cargo run --offline --locked --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/swift/fixture_results.tsv

flags=(--package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$lib" -Xlinker -rpath -Xlinker "$lib")

echo "== Swift: swift test"
RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/swift/fixture_results.tsv" \
  swift test "${flags[@]}" 2>&1 | tee target/swift/test.out
grep -Eq "Executed [1-9][0-9]* tests?," target/swift/test.out || fail "no test was executed"
if grep -Eq "skipped|failed|error:" target/swift/test.out; then fail "a test failed or was skipped"; fi
if grep -q "no replay data" target/swift/test.out; then echo "Swift: functions with no replay data are named above"; fi

echo "== Swift: example of the page"
swift build "${flags[@]}" --product RiceMathFluidTwophaseExample
python3 -I - <<'PY'
import pathlib
import re
import subprocess
import sys

page = pathlib.Path("swift/README.md").read_text(encoding="utf-8")
section = page.split("\n## Example\n", maxsplit=1)[1].split("\n## ", maxsplit=1)[0]
blocks = re.findall(r"```(\w*)\n(.*?)```", section, re.DOTALL)
code = next(body for lang, body in blocks if lang == "swift")
want = next(body for lang, body in blocks if lang == "")
source = pathlib.Path("swift/Sources/RiceMathFluidTwophaseExample/main.swift").read_text(encoding="utf-8")
if code.strip() != source.strip():
    sys.exit("the example on the page is not the example program")
exe = pathlib.Path("target/swift/debug/RiceMathFluidTwophaseExample")
got = subprocess.run([exe], capture_output=True, text=True, check=True).stdout
if got.strip() != want.strip():
    sys.exit(f"the output of the example differs from the page:\n{got}\n---\n{want}")
print("Swift example: output agrees with the page")
PY
echo "Swift gate: ok"
