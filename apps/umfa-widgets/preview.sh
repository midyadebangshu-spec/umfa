#!/usr/bin/env bash
# Build and open Widgets on this PC.
# Usage: ./preview.sh [light|dark]
# The widgets are the ones in this checkout. "Add" only prints: there is no
# Plasma home screen here.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH" UMFA_WIDGETS_SAMPLE=1
export UMFA_WIDGETS_DIR="$(cd ../.. && pwd)/overlay/usr/share/plasma/plasmoids"
theme="" rest=()
for word in "$@"; do
  case "$word" in
    light|dark) theme="$word" ;;
    *) rest+=("$word") ;;
  esac
done
# Shares Settings' build folder, so that Qt's bindings are not compiled a second time
UMFA_THEME="$theme" CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(cd .. && pwd)/umfa-settings/target}" \
  cargo run --release -j 2 -p umfa-widgets -- ${rest[@]+"${rest[@]}"}
