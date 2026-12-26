#!/usr/bin/env bash
# Build and open Restore on this PC.
# Usage: ./preview.sh [light|dark]
# The restore points are made up and nothing is ever changed: this PC is not
# laid out for restoring.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH" UMFA_RESTORE_SAMPLE=1
theme="" rest=()
for word in "$@"; do
  case "$word" in
    light|dark) theme="$word" ;;
    *) rest+=("$word") ;;
  esac
done
# Shares Settings' build folder, so that Qt's bindings are not compiled a second time
UMFA_THEME="$theme" CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(cd .. && pwd)/umfa-settings/target}" \
  cargo run --release -j 2 -p umfa-restore -- ${rest[@]+"${rest[@]}"}
