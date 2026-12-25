#!/usr/bin/env bash
# Build and open the calculator on this PC.
# Usage: ./preview.sh [light|dark]
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
# Shares what Settings has compiled: the Qt layer takes a long time on a small PC
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(cd .. && pwd)/umfa-settings/target}"
theme=""
case "${1:-}" in light|dark) theme="$1"; shift ;; esac
UMFA_THEME="$theme" cargo run --release -j 2 -p umfa-calculator -- "$@"
