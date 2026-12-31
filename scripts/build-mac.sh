#!/bin/bash
# Builds iMusela.app for this Mac. "scripts/build-mac.sh" gives the real app,
# "scripts/build-mac.sh --debug" a test copy that never makes a sound.
# Needs Xcode's command line tools, Rust and Node; see docs/mac.md.
set -euo pipefail
cd "$(dirname "$0")/.."
[ -d node_modules ] || npm ci
# The finished app must not carry this computer's folder names.
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$PWD=."$'\x1f'"--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo"$'\x1f'"--remap-path-prefix=$HOME=home"
npx tauri build --bundles app --ci "$@"
kind=release
for word in "$@"; do [ "$word" = --debug ] && kind=debug; done
app="target/$kind/bundle/macos/iMusela.app"
codesign --verify --deep --strict "$app"
echo "Built: $PWD/$app"
