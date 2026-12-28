#!/usr/bin/env bash
# Kotlin package gate: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "FAIL: Kotlin: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
KOTLIN_HOME="$(dirname "$(dirname "$(readlink -f "$(command -v kotlinc)")")")"
STDLIB="$KOTLIN_HOME/lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || fail "kotlin-stdlib.jar is not in $KOTLIN_HOME/lib"

echo "Kotlin: wrapper files are generated"
python3 -I tools/gen_kotlin.py --check

OUT=target/kotlin
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/example"
cargo build --release --offline --locked -p ricemath-fluid-twophase-capi
LIB="$PWD/target/release/libricemath_fluid_twophase_capi.so"
[ -f "$LIB" ] || fail "the C library was not built"

# The replay data: the command of the Java step of tools/gate.sh, with its output here.
cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > "$OUT/fixture_results.tsv"

javac --release 22 -encoding UTF-8 -d "$OUT/java" $(find java/src/main/java -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" \
  kotlin/src/main/kotlin kotlin/src/test/kotlin

jrun() {
  local name="$1"; shift
  java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-twophase.lib="$LIB" "$@" \
    -cp "$OUT/classes:$OUT/java:$STDLIB" com.ricemath.fluidtwophase.kotlin.TestMainKt "$name"
}
jrun coverage
jrun errors
RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/$OUT/fixture_results.tsv" jrun replay

# The example of the page: compile, run, compare with the output of the page.
awk '/^```kotlin$/{f=1;next} /^```$/{if(f){exit}} f' kotlin/README.md > "$OUT/example/Example.kt"
[ -s "$OUT/example/Example.kt" ] || fail "the page has no Kotlin example"
kotlinc -Werror -jvm-target 22 -cp "$OUT/classes:$OUT/java" -d "$OUT/example/classes" "$OUT/example/Example.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-twophase.lib="$LIB" \
  -cp "$OUT/example/classes:$OUT/classes:$OUT/java:$STDLIB" ExampleKt > "$OUT/example.out"
jrun page -Dexample.output="$OUT/example.out"
echo "Kotlin: tests and the example of the page passed"
