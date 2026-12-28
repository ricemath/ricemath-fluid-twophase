#!/usr/bin/env bash
# Visual Basic gate: builds the example and the tests over the C# assembly, offline, and runs them.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$0")/.."
case "$(uname -s)" in
  Darwin) lib=libricemath_fluid_twophase_capi.dylib ;;
  *) lib=libricemath_fluid_twophase_capi.so ;;
esac
cargo build --release --offline --locked -p ricemath-fluid-twophase-capi
mkdir -p target/vb target/vb/nosrc
cargo run --offline --locked --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/vb/fixture_results.tsv
python3 -I vb/check_example.py vb/README.md vb/example/Program.vb target/vb/expected_output.txt
for project in vb/example/Example.vbproj vb/tests/RiceMath.FluidTwophase.Vb.Tests.vbproj; do
  dotnet restore "$project" -nologo -v q -p:RestoreSources="$PWD/target/vb/nosrc"
  dotnet build "$project" -c Release --no-restore -nologo -v q -warnaserror
done
export RICEMATH_FLUID_TWOPHASE_LIB="$PWD/target/release/$lib"
export RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/vb/fixture_results.tsv"
export RICEMATH_FLUID_TWOPHASE_README="$PWD/vb/README.md"
dotnet target/vb/bin/RiceMath.FluidTwophase.Vb.Tests/Release/net10.0/RiceMath.FluidTwophase.Vb.Tests.dll
dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/example_output.txt
diff target/vb/expected_output.txt target/vb/example_output.txt
echo "Visual Basic: tests and example passed"
