#!/usr/bin/env bash
# Builds the assembly and the tests offline (csharp/NuGet.config lists no package source), checks the
# format and runs the tests.
# Needs: dotnet; the C library built at target/release; the fixture result stream named by the first argument.
set -euo pipefail
cd "$(dirname "$0")/.."
results=${1:?usage: csharp/run_tests.sh <fixture_results.tsv>}
case "$(uname -s)" in
  Darwin) lib=libricemath_fluid_twophase_capi.dylib ;;
  *) lib=libricemath_fluid_twophase_capi.so ;;
esac
project=csharp/tests/RiceMath.FluidTwophase.Tests.csproj
dotnet restore "$project" --configfile csharp/NuGet.config -nologo -v q
dotnet build "$project" -c Release --no-restore -nologo -v q
dotnet format csharp/src/RiceMath.FluidTwophase.csproj --verify-no-changes --no-restore
dotnet format "$project" --verify-no-changes --no-restore
RICEMATH_FLUID_TWOPHASE_LIB="$PWD/target/release/$lib" \
  RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/$results" \
  RICEMATH_FLUID_TWOPHASE_HEADER="$PWD/capi/include/ricemath_fluidtwophase.h" \
  RICEMATH_FLUID_TWOPHASE_README="$PWD/csharp/README.md" \
  dotnet target/csharp/bin/RiceMath.FluidTwophase.Tests/Release/net10.0/RiceMath.FluidTwophase.Tests.dll
