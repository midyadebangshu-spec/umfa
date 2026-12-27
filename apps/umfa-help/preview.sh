#!/usr/bin/env bash
# Build and open Umfa Help on this PC.
# Usage: ./preview.sh [light|dark] [--sample[=muted,router,paused]] [--page=<name>]
# Pages: home sound internet space updates bluetooth printer microphone camera drives screen
# slow apps media drivers health startup.
# Without --sample it reads this PC as it is, and its buttons change it.
# With --sample everything is made up and nothing is changed. The words:
#   muted quiet app screen stopped nothing; airplane wifi-off unjoined cable address
#   router isp dns portal; full; half broken busy no-room
#   bt-off bt-switch bt-stopped bt-away no-bluetooth; cups-stopped no-printer paused
#   offline no-paper waiting; mic-muted mic-quiet mic-app no-mic; no-camera camera-driver
#   camera-busy camera-denied; no-drive drive-unseen unopened locked blank-drive
#   read-only; second-off low-res; power-saver memory busy-app long-up; app-ok app-running
#   app-broken app-failed; no-file part-file damaged other-player plays; driver-wanted no-driver; disk-failing
#   disk-spots battery-worn too-hot firmware-update; startup-ok startup-secure
#   startup-no-menu live-found live-locked live-none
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
