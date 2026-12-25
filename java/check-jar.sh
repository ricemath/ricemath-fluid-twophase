#!/usr/bin/env bash
# Replay a supplied distribution jar without a native library override.
set -euo pipefail
cd "$(dirname "$0")/.."
archive="$1"
mkdir -p target/java/test
javac --release 22 -encoding UTF-8 -Xlint:all -Werror -cp "$archive" -d target/java/test $(find java/src/test/java -name '*.java' | sort)
cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/java/fixture_results.tsv
classpath="$archive:target/java/test"
if [[ "${RUNNER_OS:-}" == Windows || "${OS:-}" == Windows_NT ]]; then
  classpath="$(cygpath -w "$archive");$(cygpath -w target/java/test)"
fi
unset RICEMATH_FLUID_TWOPHASE_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS
export RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/java/fixture_results.tsv"
if [[ "${RUNNER_OS:-}" == Windows || "${OS:-}" == Windows_NT ]]; then
  export RICEMATH_FLUID_TWOPHASE_RESULTS="$(cygpath -w "$RICEMATH_FLUID_TWOPHASE_RESULTS")"
fi
for test in CoverageTest ReplayTest ErrorTest LoaderTest MeasuredTest; do
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp "$classpath" "com.ricemath.fluidtwophase.$test"
done
