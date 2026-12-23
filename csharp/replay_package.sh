#!/usr/bin/env bash
# Builds and runs the C# tests against the package in a local folder: that folder is the only package
# source and no library variable is set. The package must hold the library for this platform.
# Usage: csharp/replay_package.sh <fixture_results.tsv> <folder with the .nupkg>
set -euo pipefail
cd "$(dirname "$0")/.."
results=${1:?usage: csharp/replay_package.sh <fixture_results.tsv> <package folder>}
folder=$(cd "${2:?package folder}" && pwd)
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
rid=$(bash csharp/rid.sh)
package=$folder/RiceMath.FluidTwophase.$version.nupkg
test -s "$package"
python3 -I csharp/check_package.py "$package" "$version" "$rid"
project=csharp/tests/RiceMath.FluidTwophase.Tests.csproj
rm -rf "${NUGET_PACKAGES:-$HOME/.nuget/packages}/ricemath.fluidtwophase"
dotnet restore "$project" -p:UsePackage=true --configfile csharp/NuGet.config --source "$folder" -nologo -v q
dotnet build "$project" -c Release -p:UsePackage=true --no-restore -nologo -v q
env -u RICEMATH_FLUID_TWOPHASE_LIB \
  RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/$results" \
  RICEMATH_FLUID_TWOPHASE_HEADER="$PWD/capi/include/ricemath_fluidtwophase.h" \
  RICEMATH_FLUID_TWOPHASE_README="$PWD/csharp/README.md" \
  dotnet target/csharp/bin/RiceMath.FluidTwophase.Teststrue/Release/net10.0/RiceMath.FluidTwophase.Tests.dll
