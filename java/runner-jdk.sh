#!/usr/bin/env bash
# Select a runner-provided JDK with the final Foreign Function and Memory API.
set -euo pipefail
arch=X64
if [[ "$RUNNER_ARCH" == ARM64 ]]; then arch=ARM64; fi
for version in 25 24 23 22; do
  variable="JAVA_HOME_${version}_${arch}"
  candidate="${!variable:-}"
  if [[ -n "$candidate" ]]; then
    if [[ "$RUNNER_OS" == Windows ]]; then candidate="$(cygpath -u "$candidate")"; fi
    export JAVA_HOME="$candidate"
    export PATH="$JAVA_HOME/bin:$PATH"
    break
  fi
done
javac -version
# Fail early instead of silently compiling with a pre-FFM JDK.
major=$(javac -version 2>&1 | sed -E 's/^javac ([0-9]+).*/\1/')
[[ "$major" -ge 22 ]] || { echo 'ERROR: this runner needs a preinstalled JDK 22 or newer' >&2; exit 1; }
printf 'JAVA_HOME=%s\n' "$JAVA_HOME" >> "$GITHUB_ENV"
printf '%s/bin\n' "$JAVA_HOME" >> "$GITHUB_PATH"
