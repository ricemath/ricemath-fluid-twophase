#!/usr/bin/env bash
# Prints the .NET runtime identifier of this machine for the six package platforms.
set -euo pipefail
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) echo osx-arm64 ;;
  Darwin-*) echo osx-x64 ;;
  Linux-aarch64) echo linux-arm64 ;;
  MINGW*-aarch64 | MSYS*-aarch64) echo win-arm64 ;;
  MINGW* | MSYS* | CYGWIN*) echo win-x64 ;;
  *) echo linux-x64 ;;
esac
