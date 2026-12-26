#!/usr/bin/env bash
# Build and open Photos on this PC.
# Usage: ./preview.sh [light|dark] [photo or folder]
# It works on your real pictures: Bin, Remove location and Print are real.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
export PATH="$HOME/.cargo/bin:$PATH"
theme="" what=""
for word in "$@"; do
  case "$word" in
    light|dark) theme="$word" ;;
    *) what=$(realpath -- "$word") ;;
  esac
done
# Shares Settings' build folder, so that Qt's bindings are not compiled a second time
UMFA_THEME="$theme" CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$here/../umfa-settings/target}" \
  cargo run --release -j 2 --manifest-path "$here/Cargo.toml" -p umfa-photos -- ${what:+"$what"}
