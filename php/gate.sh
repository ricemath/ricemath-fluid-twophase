#!/usr/bin/env bash
# The gate of the PHP package: generated files, syntax, tests and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo 'the PHP extension ffi is not loaded' >&2; exit 1; }

python3 -I tools/gen_php.py --check
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-fluid-twophase-capi
LIB="$PWD/target/release/libricemath_fluid_twophase_capi.so"
[ -f "$LIB" ] || { echo "the C library was not built: $LIB" >&2; exit 1; }

mkdir -p target/php
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/php/fixture_results.tsv

while IFS= read -r file; do php -l "$file" >/dev/null; done < <(find php -name '*.php' | sort)

for test in coverage replay errors loader page; do
  RICEMATH_FLUID_TWOPHASE_LIB="$LIB" RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/php/fixture_results.tsv" \
    php -d ffi.enable=1 -d error_reporting=E_ALL "php/tests/$test.php"
done
echo "PHP: gate passed"
