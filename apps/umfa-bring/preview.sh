#!/usr/bin/env bash
# Build and open Bring my files on this PC.
# Usage: ./preview.sh [light|dark]
# The drives, people and files are made up: nothing on this PC is read, and what
# is "copied" goes into a made-up Home under /tmp.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
# Shares Settings' build folder, so that Qt's bindings are not compiled a second time
UMFA_BRING_SAMPLE=1 UMFA_THEME="${1:-}" CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(cd .. && pwd)/umfa-settings/target}" \
  cargo run --release -j 2 -p umfa-bring
