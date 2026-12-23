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
if [[ -z "${JAVA_HOME:-}" ]]; then
  JAVA_HOME=$(java -XshowSettings:properties -version 2>&1 | sed -n 's/^[[:space:]]*java.home = //p')
  export JAVA_HOME
fi
javac -version
# Fail early instead of silently compiling with a pre-FFM JDK.
major=$(javac -version 2>&1 | sed -E 's/^javac ([0-9]+).*/\1/')
[[ "$major" -ge 22 ]] || { echo 'ERROR: this runner needs a preinstalled JDK 22 or newer' >&2; exit 1; }
runner_home="$JAVA_HOME"
runner_bin="$JAVA_HOME/bin"
if [[ "$RUNNER_OS" == Windows ]]; then
  runner_home="$(cygpath -w "$runner_home")"
  runner_bin="$(cygpath -w "$runner_bin")"
fi
printf 'JAVA_HOME=%s\n' "$runner_home" >> "$GITHUB_ENV"
printf '%s\n' "$runner_bin" >> "$GITHUB_PATH"
