#!/usr/bin/env bash
# Build and open Monitor on this PC.
# Usage: ./preview.sh [light|dark] [--sample] [--page=apps]
# The readings are this PC's own, and "End app" really ends the app.
# With --sample everything is made up and nothing can be ended.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
theme="" rest=()
for word in "$@"; do
  case "$word" in
    light|dark) theme="$word" ;;
    --sample) export UMFA_MONITOR_SAMPLE=1 ;;
    *) rest+=("$word") ;;
  esac
done
# Shares Settings' build folder, so that Qt's bindings are not compiled a second time
UMFA_THEME="$theme" CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(cd .. && pwd)/umfa-settings/target}" \
  cargo run --release -j 2 -p umfa-monitor -- ${rest[@]+"${rest[@]}"}
