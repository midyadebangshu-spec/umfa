#!/usr/bin/env bash
# Build and open Settings on this PC.
# Usage: ./preview.sh [light|dark] [--sample] [--page=<name>]
# Wi-Fi, sound and brightness are this PC's own where it has them, and changing
# them really does; what only Umfa has is filled in with made-up values.
# With --sample everything is made up and nothing on the PC changes.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
theme="" mode=1 rest=()
for word in "$@"; do
  case "$word" in
    light|dark) theme="$word" ;;
    --sample) mode=all ;;
    *) rest+=("$word") ;;
  esac
done
UMFA_SETTINGS_PREVIEW="$mode" UMFA_THEME="$theme" UMFA_WALLPAPERS="$PWD/../../overlay/usr/share/wallpapers" \
  cargo run --release -j 2 -p umfa-settings -- ${rest[@]+"${rest[@]}"}
