#!/usr/bin/env bash
# Build and open Backup on this PC.
# Usage: ./preview.sh [light|dark] [--new]
# The drives, backups and files are made up: nothing on this PC is read or
# copied. --new starts before a drive is chosen. The password "wrong" is
# refused, to show what that looks like.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
theme="" sample=chosen
for word in "$@"; do
  case "$word" in
    light|dark) theme="$word" ;;
    --new) sample=new ;;
    *) echo "unknown: $word" >&2; exit 1 ;;
  esac
done
# Shares Settings' build folder, so that Qt's bindings are not compiled a second time
UMFA_BACKUP_SAMPLE="$sample" UMFA_THEME="$theme" CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(cd .. && pwd)/umfa-settings/target}" \
  cargo run --release -j 2 -p umfa-backup
