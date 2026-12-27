#!/usr/bin/env bash
# Build and open Umfa Help on this PC.
# Usage: ./preview.sh [light|dark] [--sample[=muted,router,full,half]] [--page=sound|internet|space|updates]
# Without --sample it reads this PC's real sound, and its buttons change it.
# With --sample everything is made up and nothing is changed. The words: muted quiet
# app screen stopped nothing; airplane wifi-off unjoined cable address router isp dns
# portal; full; half broken busy no-room.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
theme="" rest=()
for word in "$@"; do
  case "$word" in
    light|dark) theme="$word" ;;
    --sample) export UMFA_HELP_SAMPLE=screen,isp,full,half ;;
    --sample=*) export UMFA_HELP_SAMPLE="${word#--sample=}" ;;
    *) rest+=("$word") ;;
  esac
done
# Shares Settings' build folder, so that Qt's bindings are not compiled a second time
UMFA_THEME="$theme" CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(cd .. && pwd)/umfa-settings/target}" \
  cargo run --release -j 2 -p umfa-help -- ${rest[@]+"${rest[@]}"}
