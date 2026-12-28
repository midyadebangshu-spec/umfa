#!/usr/bin/env bash
# Build and open the Software Store on this PC, with its real list of apps.
# Usage: ./preview.sh [light|dark]     (without either, it follows the system)
# Install and Remove are real here. Flathub apps go to your own user only, so
# nothing asks for a password; UMFA_STORE_INSTALL=system changes that. Debian
# apps are for the whole computer and do ask for it.
# Needs Flathub set up: flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
# Adding a software source needs the helper that runs as root
cargo build --release -j 2 -p umfa-store-repo
UMFA_STORE_INSTALL="${UMFA_STORE_INSTALL:-user}" UMFA_THEME="${1:-}" cargo run --release -j 2 -p umfa-store
