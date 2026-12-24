#!/usr/bin/env bash
# Build the Fortran package over the C library, run its tests and compare the example with README.md.
set -euo pipefail
cd "$(dirname "$0")/.."
work="$PWD/target/fortran"
# The folder holds only the static library, so that the programs need no library path to run.
mkdir -p "$work/lib"
cargo build --offline --locked -j "${CARGO_BUILD_JOBS:-4}" --release -p ricemath-fluid-twophase-capi
cp target/release/libricemath_fluid_twophase_capi.a "$work/lib/"
cargo run --offline --locked -j "${CARGO_BUILD_JOBS:-4}" --quiet -p ricemath-fluid-twophase-wasm \
  --example fixture_results > "$work/fixture_results.tsv"
export RICEMATH_FLUID_TWOPHASE_RESULTS="$work/fixture_results.tsv"
export RICEMATH_UNCERTAIN_REFERENCE="$PWD/tests/data/uncertain_reference.tsv"
flags="-std=f2018 -Wall -Wextra -Werror -pedantic -fcheck=all -g"
cd fortran
fpm test --flag "$flags" --link-flag "-L$work/lib" | tee "$work/tests.out"
# Both programs must reach their last line.
grep -qx 'api: all checks passed' "$work/tests.out"
grep -qx 'measured: all checks passed' "$work/tests.out"
grep -Eqx 'replay: [1-9][0-9]* rows, 0 failures' "$work/tests.out"
# The first run may print build messages; the second prints only the output of the example.
fpm run --example example --flag "$flags" --link-flag "-L$work/lib" > /dev/null
fpm run --example example --flag "$flags" --link-flag "-L$work/lib" > "$work/example.out"
fpm run --example measured_example --flag "$flags" --link-flag "-L$work/lib" > /dev/null
fpm run --example measured_example --flag "$flags" --link-flag "-L$work/lib" > "$work/measured_example.out"
block() {
  awk -v mark="<!-- $1 -->" '
    $0 == mark { marked = 1; next }
    marked && /^```/ { block = 1; marked = 0; next }
    block && $0 == "```" { exit }
    block { print }
  ' README.md
}
block "expected output of fortran/example/example.f90" | diff -u - "$work/example.out"
block "source of fortran/example/example.f90" | diff -u - example/example.f90
block "expected output of fortran/example/measured.f90" | diff -u - "$work/measured_example.out"
block "source of fortran/example/measured.f90" | diff -u - example/measured.f90
