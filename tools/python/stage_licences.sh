#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/../.."
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [[ ! -f "$name" ]]; then
    printf 'missing root licence file: %s\n' "$name" >&2
    exit 1
  fi
done
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
