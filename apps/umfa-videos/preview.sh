#!/usr/bin/env bash
# Show the player's screen on this PC with a still picture in place of a film.
# Nothing is played: build the app for that (see README.md).
# Usage: apps/umfa-videos/preview.sh [playing|start|problem] [picture]
set -euo pipefail
APP="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$APP/../.." && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
[[ -x "$QML" ]] || { echo "Qt's QML viewer is missing; see apps/umfa-welcome/preview.sh" >&2; exit 1; }
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
scene="${1:-playing}"
still="$(realpath "${2:-$REPO/overlay/usr/share/wallpapers/Umfa/contents/images/2000x1333.jpg}")"
mkdir -p "$TMP/org/umfa/videos" "$TMP/org/umfa/mpv"
cp "$APP/preview/Backend.qml" "$TMP/org/umfa/videos/"
cp "$APP/preview/MpvView.qml" "$TMP/org/umfa/mpv/"
printf 'module org.umfa.videos\nBackend 1.0 Backend.qml\n' > "$TMP/org/umfa/videos/qmldir"
printf 'module org.umfa.mpv\nMpvView 1.0 MpvView.qml\n' > "$TMP/org/umfa/mpv/qmldir"
cp -r "$REPO/overlay/usr/share/plasma/plasmoids" "$TMP/plasmoids"
cp -r "$APP/gui/qml" "$TMP/screen"
sed -i -e "s#property string scene: \"playing\"#property string scene: \"$scene\"#" \
  -e "s#property string dropSource: \"\"#property string dropSource: \"file://$TMP/plasmoids/org.umfa.deckglass/contents/ui/WaterDrop.qml\"#" \
  -e "s#property string glassSource: \"\"#property string glassSource: \"file://$TMP/plasmoids/org.umfa.home/contents/ui/LiquidGlass.qml\"#" \
  "$TMP/org/umfa/videos/Backend.qml"
# With nothing open the real player is black
[[ "$scene" == start ]] || sed -i "s#source: \"\"#source: \"file://$still\"#" "$TMP/org/umfa/mpv/MpvView.qml"
if [[ -x /usr/lib/qt6/bin/qsb ]]; then
  for f in "$TMP"/plasmoids/*/contents/shaders/*.frag; do /usr/lib/qt6/bin/qsb --glsl "100 es,120,150" -o "$f.qsb" "$f"; done
else
  echo "For the glass in this preview: sudo apt install qt6-shader-baker"
fi
"$QML" -I "$TMP" "$TMP/screen/main.qml"
