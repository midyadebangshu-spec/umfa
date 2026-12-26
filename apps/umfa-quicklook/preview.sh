#!/usr/bin/env bash
# Build and open Quick Look on this PC.
# Usage: ./preview.sh [light|dark] [file or folder]
# Without a file it shows a picture from this checkout.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
export PATH="$HOME/.cargo/bin:$PATH"
theme="" file=""
for word in "$@"; do
  case "$word" in
    light|dark) theme="$word" ;;
    *) file="$(realpath -- "$word")" ;;
  esac
done
file="${file:-$(cd "$here/../.." && pwd)/branding/screens/widgets-overview.png}"
# Shares Settings' build folder, so that Qt's bindings are not compiled a second time
UMFA_THEME="$theme" CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$here/../umfa-settings/target}" \
  cargo run --release -j 2 --manifest-path "$here/Cargo.toml" -p umfa-quicklook -- "$file"
