#!/usr/bin/env bash
# Download and verify the base Kubuntu ISO into ./cache
set -euo pipefail
cd "$(dirname "$0")/.."
source config.sh

[[ -n "$BASE_ISO_URL" && -n "$BASE_ISO_SHA256" ]] || {
  echo "Set BASE_ISO_URL and BASE_ISO_SHA256 in config.sh first." >&2
  exit 1
}

mkdir -p cache
iso="cache/$(basename "$BASE_ISO_URL")"
[[ -f "$iso" ]] || wget -O "$iso" "$BASE_ISO_URL"
echo "$BASE_ISO_SHA256  $iso" | sha256sum -c -
echo "OK: $iso"
