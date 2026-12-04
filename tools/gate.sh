#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public functions have Usage, Examples, See also and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
elif have node; then
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-fluid-twophase-capi
mkdir -p target/capi
step "C library: C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o target/capi/smoke
  target/capi/smoke
else
  echo "SKIPPED: cc is not installed; C library smoke test"
fi
step "C library: no_std static library for thumbv7em-none-eabihf"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo rustc --offline --locked $J --release -p ricemath-fluid-twophase-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
  test -s target/thumbv7em-none-eabihf/release/libricemath_fluid_twophase_capi.a
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host; no_std C static library"
fi
step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_fluid_twophase_capi -lm -o target/capi/example-shared
  awk '$0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; marker = 0; next }
    block && $0 == "```" { exit }
    block { print }' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example > target/capi/example.out
  diff -u target/capi/example.expected target/capi/example.out
  LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.out
  diff -u target/capi/example.expected target/capi/example-shared.out
else
  echo "SKIPPED: cc is not installed; C library example"
fi
export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() {
  command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $1"; return 1; }
}
step "Go: build, vet, standard library only (go/)"
if have_go "build, vet, standard library only (go/)"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod || exit 1
  (cd go && go build ./... && go vet ./...)
fi
step "Go: gofumpt -l and goimports -l print nothing"
if have_go "gofumpt -l and goimports -l print nothing"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi
step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi
step "Go: tests with the race detector, benchmarks once"
if have_go "tests with the race detector, benchmarks once"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi
step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
if ! have node; then
  : # have prints the reason.
elif rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  cargo build --offline --locked $J --release -p ricemath-fluid-twophase-wasm --target wasm32-unknown-unknown
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_fluid_twophase_wasm.wasm target/wasm/
  node wasm/tests/check-types.mjs
  cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/wasm/fixture_results.tsv
  node wasm/tests/replay.mjs
else
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly fixture replay"
fi
step "WebAssembly: example of docs/wasm.md, output as in the document"
if ! have node; then
  : # have prints the reason.
elif rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  node wasm/js/example.mjs target/wasm/ricemath_fluid_twophase_wasm.wasm > target/wasm/example.out
  awk '$0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; marker = 0; next }
    block && $0 == "```" { exit }
    block { print }' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.out
else
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly example"
fi
step "Python: ruff check and ruff format --check (python/)"
if have ruff; then
  ruff check --config tools/lint/ruff.toml python
  ruff format --config tools/lint/ruff.toml --check python
fi
step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' 2>/dev/null; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_TWOPHASE_LIB="$PWD/target/release/libricemath_fluid_twophase_capi.so" RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else
  echo "SKIPPED: pytest is not installed"
fi
PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
step "Perl: perl -c and podchecker (perl/)"
if have perl; then
  for f in $PERL_FILES; do
    perl -Iperl/lib -c "$f"
  done
  if have podchecker; then
    mkdir -p target
    for f in $(find perl -type f -name '*.pm' | sort); do
      rc=0
      podchecker -warnings -warnings "$f" > target/podchecker.out 2>&1 || rc=$?
      if [ "$rc" -ne 0 ] || grep -q '^\*\*\* \(ERROR\|WARNING\)' target/podchecker.out; then
        cat target/podchecker.out
        echo "podchecker failed on $f"
        exit 1
      fi
    done
  fi
fi
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if have perlcritic; then
  for f in $PERL_FILES; do
    perlcritic --profile perl/.perlcriticrc "$f"
  done
fi
if grep -rnE '##[[:space:]]*no[[:space:]]+critic' perl | grep -vE '## *no critic \([A-Za-z]+::[A-Za-z:]+\) -- .+'; then
  echo "a ## no critic line needs a named policy and a ' -- ' reason"
  exit 1
fi
step "Perl: perltidy -st shows no change"
if have perltidy; then
  for f in $PERL_FILES; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done
fi
step "Perl: tests under prove"
if ! perl -MFFI::Platypus=2.00 -e1 2>/dev/null; then
  echo "SKIPPED: perl module FFI::Platypus 2.00 is not installed"
elif ! perl -MTest2::V0 -e1 2>/dev/null; then
  echo "SKIPPED: perl module Test2::V0 is not installed"
else
  cargo build --offline --locked $J --release -p ricemath-fluid-twophase-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/perl/fixture_results.tsv
  RICEMATH_FLUID_TWOPHASE_LIB="$PWD/target/release/libricemath_fluid_twophase_capi.so" RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi
step "MATLAB: generated files match the C header"
MATLAB_START=$SECONDS
python3 -I tools/matlab/gen_mex.py --check
echo "MATLAB generation seconds: $((SECONDS - MATLAB_START))"
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
MATLAB_START=$SECONDS
for tool in mh_style mh_lint mh_metric; do
  if have "$tool"; then
    if [ "$tool" = mh_metric ]; then "$tool" --ci matlab/; else "$tool" matlab/; fi
  fi
done
if grep -rnE 'mh:ignore_style|pragma Justify' matlab --include='*.m' | grep -vE 'mh:ignore_style -- [^[:space:]].*|pragma Justify\(mh_metric, "[^"]+", "[^"[:space:]][^"]*"\);'; then
  echo "MATLAB lint exceptions need a reason"; exit 1
fi
echo "MATLAB miss_hit seconds: $((SECONDS - MATLAB_START))"
step "MATLAB: MEX gateway C lint"
MATLAB_START=$SECONDS
if have mkoctfile; then
  MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
  OCTAVE_INC=$(mkoctfile -p OCTINCLUDEDIR)
  if have gcc; then gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MATLAB_INC -isystem "$OCTAVE_INC" -c matlab/src/mex_core.c -o /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$OCTAVE_INC"; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC --include="$OCTAVE_INC/mex.h" matlab/src/mex_core.c; fi
fi
echo "MATLAB C lint seconds: $((SECONDS - MATLAB_START))"
step "MATLAB: mkoctfile --mex build and Octave tests"
MATLAB_START=$SECONDS
if have octave && have mkoctfile; then
  cargo build --offline --locked $J --release -p ricemath-fluid-twophase-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidtwophase_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi
echo "MATLAB build/tests seconds: $((SECONDS - MATLAB_START))"
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
EXCEL_START=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  if have node; then node excel/tools/addin.mjs functions-json --check; fi
else
  echo "SKIPPED: excel/tools/addin.mjs is not present; functions.json check"
fi
step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else
    echo "SKIPPED: @types/node is not installed; Excel test types"
  fi
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
if have eslint; then
  if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
  else
    echo "SKIPPED: typescript-eslint is not installed"
  fi
fi
if have prettier; then prettier --config excel/package.json --check excel; fi
if ! awk '
  /eslint-disable/ && $0 !~ /^[[:space:]]*\/\/ eslint-disable-next-line [@[:alnum:]_\/-]+(, [@[:alnum:]_\/-]+)* -- [^[:space:]].*$/ {
    print FILENAME ":" FNR ": eslint-disable needs a named rule and a -- reason"; bad = 1
  }
  END { exit bad }
' $(find excel -type f \( -name '*.ts' -o -name '*.mjs' \) | sort); then
  exit 1
fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  if have node; then node excel/tools/addin.mjs check-manifest; fi
else
  echo "SKIPPED: excel/manifest.xml is not present; manifest check"
fi
step "Excel: custom functions under Node over the wasm module"
if ! have node; then
  : # have prints the reason.
elif rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  RICEMATH_FLUID_TWOPHASE_WASM="$PWD/target/wasm/ricemath_fluid_twophase_wasm.wasm" RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
else
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; Excel custom functions"
fi
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  if have node && have tsc; then node excel/tools/addin.mjs build target/excel/dist; fi
else
  echo "SKIPPED: excel/tools/addin.mjs is not present; add-in build"
fi
echo "Excel steps seconds: $((SECONDS - EXCEL_START))"
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
have_xll() {
  have "$XLL_CC" || return 1
  rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET" || {
    echo "SKIPPED: rust target $XLL_TARGET is not installed; $1"; return 1;
  }
}
step "XLL: capi static library (windows-gnu)"
XLL_START=$SECONDS
if have_xll "capi static library"; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-twophase-capi
fi
echo "XLL static library seconds: $((SECONDS - XLL_START))"
step "XLL: cross build with -Werror"
XLL_START=$SECONDS
if have_xll "cross build"; then
  mkdir -p target/xll
  NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-twophase-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_fluid_twophase_capi.a"
  # -static-libgcc: a shared mingw link otherwise imports libgcc_s_seh-1.dll, which wine does not ship (LoadLibrary error 126).
  "$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_fluidtwophase.xll
  "$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
echo "XLL cross build seconds: $((SECONDS - XLL_START))"
step "XLL: clang-tidy and cppcheck"
XLL_START=$SECONDS
if have_xll "C lint"; then
  XLL_MINGW_INCLUDE=$("$XLL_CC" -print-file-name=../../../../x86_64-w64-mingw32/include)
  if have clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_MINGW_INCLUDE"
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
fi
echo "XLL C lint seconds: $((SECONDS - XLL_START))"
step "XLL: UDF harness under wine"
XLL_START=$SECONDS
if have_xll "UDF harness" && have wine; then
  cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidtwophase.xll target/xll/fixture_results.tsv tests/fixtures
fi
echo "XLL harness seconds: $((SECONDS - XLL_START))"
printf '\nGATE GREEN\n'
