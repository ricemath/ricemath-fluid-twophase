#!/usr/bin/env bash
# Build the WebAssembly module and copy it and the licence files into wasm/js/ for `npm pack`.
# The copied files are git-ignored. Run from anywhere: wasm/build-npm.sh
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --manifest-path wasm/Cargo.toml --target wasm32-unknown-unknown
target_dir="${CARGO_TARGET_DIR:-target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_fluid_twophase_wasm.wasm" wasm/js/fluid-twophase.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: wasm/js/fluid-twophase.wasm and licence files are ready"
