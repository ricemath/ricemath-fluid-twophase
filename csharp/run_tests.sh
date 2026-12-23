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

# Package check: pack the library for this platform into target/nuget, then build and run the same tests
# against that package from the local folder only, with no library variable set.
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
props_version=$(sed -n 's|.*<Version>\(.*\)</Version>.*|\1|p' csharp/Directory.Build.props)
[ "$version" = "$props_version" ] || { echo "csharp version $props_version is not the Cargo.toml version $version" >&2; exit 1; }
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) rid=osx-arm64 ;;
  Darwin-*) rid=osx-x64 ;;
  Linux-aarch64) rid=linux-arm64 ;;
  *) rid=linux-x64 ;;
esac
stage=$PWD/target/csharp/native
rm -rf "$stage" target/nuget
mkdir -p "$stage/$rid/native" target/nuget
cp "target/release/$lib" "$stage/$rid/native/"
dotnet pack csharp/src/RiceMath.FluidTwophase.csproj -c Release -nologo -v q -p:NativeStage="$stage" -o target/nuget
package=target/nuget/RiceMath.FluidTwophase.$version.nupkg
test -s "$package"
python3 -I csharp/check_package.py "$package" "$version" "$rid"
rm -rf "${NUGET_PACKAGES:-$HOME/.nuget/packages}/ricemath.fluidtwophase"
dotnet restore "$project" -p:UsePackage=true --source "$PWD/target/nuget" -nologo -v q
dotnet build "$project" -c Release -p:UsePackage=true --no-restore -nologo -v q
env -u RICEMATH_FLUID_TWOPHASE_LIB \
  RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/$results" \
  RICEMATH_FLUID_TWOPHASE_HEADER="$PWD/capi/include/ricemath_fluidtwophase.h" \
  RICEMATH_FLUID_TWOPHASE_README="$PWD/csharp/README.md" \
  dotnet target/csharp/bin/RiceMath.FluidTwophase.Teststrue/Release/net10.0/RiceMath.FluidTwophase.Tests.dll
