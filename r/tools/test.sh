#!/usr/bin/env bash
# Build and test the R package. Run from the repository root, after:
#   cargo build --release -p ricemath-fluid-twophase-capi
# Each run uses a new folder under target/, so no earlier build is used again.
set -euo pipefail
ROOT=$PWD
mkdir -p target
WORK=$(mktemp -d "$ROOT/target/r.XXXXXX")
mkdir -p "$WORK/lib" "$WORK/build"
cp -r r/DESCRIPTION r/NAMESPACE r/LICENSE r/R r/man r/src r/tests "$WORK/build/"
export RICEMATH_REPO=$ROOT
export RICEMATH_CAPI_INCLUDE=$ROOT/capi/include RICEMATH_CAPI_LIB=$ROOT/target/release
R CMD INSTALL --library="$WORK/lib" "$WORK/build" >"$WORK/install.log" 2>&1 || {
  cat "$WORK/install.log"
  exit 1
}
if grep -i 'warning' "$WORK/install.log"; then exit 1; fi
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include r/tests/c_reference.c \
  target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o "$WORK/c_reference"
"$WORK/c_reference" >"$WORK/c_reference.tsv"
export RICEMATH_C_REFERENCE=$WORK/c_reference.tsv
R_LIBS="$WORK/lib${R_LIBS:+:$R_LIBS}" Rscript -e 'library(testthat)
test_dir("r/tests/testthat", package = "ricemathfluidtwophase", load_package = "installed",
         stop_on_failure = TRUE, stop_on_warning = TRUE)'
