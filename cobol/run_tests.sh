#!/usr/bin/env bash
# Build the COBOL tests over the C library, run them and compare the example with README.md.
# cobc is GnuCOBOL 3 or later. The gate does not install it.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cobc >/dev/null 2>&1 || { echo "cobol: required tool cobc (GnuCOBOL 3 or later) is not installed" >&2; exit 1; }
cobc --version | head -n 1 | grep -Eq 'GnuCOBOL\) ([3-9]|[1-9][0-9])\.' ||
  { echo "cobol: cobc must be GnuCOBOL 3 or later" >&2; exit 1; }
work="$PWD/target/cobol"
# The folder holds only the static library, so that the programs need no library path to run.
mkdir -p "$work/lib"
cargo build --offline --locked -j "${CARGO_BUILD_JOBS:-4}" --release -p ricemath-fluid-twophase-capi
cp target/release/libricemath_fluid_twophase_capi.a "$work/lib/"
cargo run --offline --locked -j "${CARGO_BUILD_JOBS:-4}" --quiet -p ricemath-fluid-twophase-wasm \
  --example fixture_results > "$work/fixture_results.tsv"
export RICEMATH_FLUID_TWOPHASE_RESULTS="$work/fixture_results.tsv"
# Free format, direct calls of the C functions, the static library, no shared library.
build() {
  cobc -x -free -Wall -fstatic-call -I cobol/copy -o "$work/$1" "$2" \
    -L"$work/lib" -lricemath_fluid_twophase_capi -ldl -lpthread -lm
}
build api cobol/test/api.cob
build replay cobol/test/replay.cob
build example cobol/example/example.cob
build measured cobol/test/measured.cob
build measured_example cobol/example/measured.cob
"$work/api" | tee "$work/tests.out"
"$work/replay" | tee -a "$work/tests.out"
# Both programs must reach their last line.
grep -qx 'api: all checks passed' "$work/tests.out"
grep -Eqx 'replay: [1-9][0-9]* rows, 0 failures' "$work/tests.out"
# The -U test reads every row of the reference table.
RICEMATH_UNCERTAIN_REFERENCE="$PWD/tests/data/uncertain_reference.tsv" "$work/measured" | tee "$work/measured.out"
grep -qx 'measured: all checks passed' "$work/measured.out"
"$work/measured_example" > "$work/measured_example.out"
"$work/example" > "$work/example.out"
block() {
  awk -v mark="<!-- $1 -->" '
    $0 == mark { marked = 1; next }
    marked && /^```/ { block = 1; marked = 0; next }
    block && $0 == "```" { exit }
    block { print }
  ' cobol/README.md
}
block "expected output of cobol/example/example.cob" | diff -u - "$work/example.out"
block "source of cobol/example/example.cob" | diff -u - cobol/example/example.cob
block "expected output of cobol/example/measured.cob" | diff -u - "$work/measured_example.out"
block "source of cobol/example/measured.cob" | diff -u - cobol/example/measured.cob
