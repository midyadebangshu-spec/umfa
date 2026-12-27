#!/usr/bin/env bash
# Show Quick Settings on this PC, above the panel.
# Usage: apps/umfa-quick/preview.sh [light] [--sample] [--phone] [--shot=<file>]
#
# It reads and CHANGES this computer's Wi-Fi, sound and so on: turning Wi-Fi off
# here really turns it off. What this PC does not have (a battery, screen
# brightness, Plasma) is shown with sample values that change nothing.
# --sample makes everything a sample.
set -euo pipefail
APP="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$APP/../.." && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
export PATH="$HOME/.cargo/bin:$PATH"

light=no
sample=()
shot=""
phone=()
for word in "$@"; do
  case "$word" in
    light) light=yes ;;
    --sample) sample=(--sample) ;;
    --phone) phone=(--phone) ;;
    --shot=*) shot="${word#--shot=}" ;;
    *) echo "usage: preview.sh [light] [--sample]" >&2; exit 2 ;;
  esac
done

(cd "$APP" && cargo build --release --offline -q)

TMP="$(mktemp -d)"
watcher=""
trap '[[ -n "$watcher" ]] && kill "$watcher" 2>/dev/null; rm -rf "$TMP"' EXIT
mkdir "$TMP/talk"
# Laid out as installed, so the widgets' imports and pictures work unchanged
cp -r "$REPO/overlay/usr/share/plasma/plasmoids" "$TMP/plasmoids"
# The liquid glass needs Qt's shader compiler; without it a plain frosted look stands in
if [[ -x /usr/lib/qt6/bin/qsb ]]; then
  for f in "$TMP"/plasmoids/*/contents/shaders/*.frag; do /usr/lib/qt6/bin/qsb --glsl "100 es,120,150" -o "$f.qsb" "$f"; done
else
  echo "For the real glass in this preview: sudo apt install qt6-shader-baker"
fi
cp "$APP/preview/preview.qml" "$REPO/scripts/PreviewPanel.qml" "$TMP/"
wallpaper="$REPO/overlay/usr/share/wallpapers/Umfa/contents/images/2000x1333.jpg"
python3 -I -c 'import sys
from PIL import Image, ImageEnhance, ImageFilter
im = Image.open(sys.argv[1]).convert("RGB").filter(ImageFilter.GaussianBlur(24))
ImageEnhance.Color(im).enhance(1.6).save(sys.argv[2])' "$wallpaper" "$TMP/blurred.png" || cp "$wallpaper" "$TMP/blurred.png"

office="$(ls {/var/lib,"$HOME"/.local/share}/flatpak/appstream/flathub/x86_64/*/icons/128x128/org.onlyoffice.desktopeditors.png 2>/dev/null | head -n 1 || true)"

"$APP/target/release/umfa-quick" watch "$TMP/talk" "${sample[@]}" &
watcher=$!
QML_XHR_ALLOW_FILE_READ=1 QML_XHR_ALLOW_FILE_WRITE=1 "$QML" "$TMP/preview.qml" -- \
  "--talk=$TMP/talk" "--repo=$REPO" "--blurred=$TMP/blurred.png" "--light=$light" "--shot=$shot" "--office=$office" "${phone[@]}"
