#!/usr/bin/env bash
# Builds and tests the R package in r/ against the release C library. Run from the repository
# root after: cargo build --release -p ricemath-fluid-twophase-capi, and with the stream in
# $RICEMATH_FLUID_TWOPHASE_RESULTS. Offline. The package is copied to a fresh folder under
# target/r/ so that r/ keeps no build files.
set -euo pipefail
cd "$(dirname "$0")/../.."
ROOT=$PWD
export PATH="$HOME/.local/rlang/bin:$PATH"
export RICEMATH_FLUID_TWOPHASE_RESULTS="${RICEMATH_FLUID_TWOPHASE_RESULTS:-$ROOT/target/r/fixture_results.tsv}"
command -v Rscript >/dev/null 2>&1 || { echo "required tool Rscript is not installed" >&2; exit 1; }
Rscript -e 'library(testthat)' >/dev/null 2>&1 || { echo "required R package testthat is missing" >&2; exit 1; }
mkdir -p target/r
WORK=$(mktemp -d "$ROOT/target/r/build.XXXXXX")
mkdir -p "$WORK/lib"
cp -r r "$WORK/pkg"
RM_CAPI_INCLUDE="$ROOT/capi/include" RM_CAPI_DIR="$ROOT/target/release" \
  R CMD INSTALL --no-docs --library="$WORK/lib" "$WORK/pkg"
R_LIBS="$WORK/lib" Rscript -e \
  'library(testthat); library(fluidtwophase); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'
