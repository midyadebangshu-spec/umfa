#!/usr/bin/env bash
# Show the search box on this PC with sample results, its glass over Umfa's wallpaper.
# Usage: apps/umfa-search/preview.sh [light]
set -euo pipefail
APP="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$APP/../.." && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
[[ -x "$QML" ]] || { echo "Qt's QML viewer is missing; see apps/umfa-welcome/preview.sh" >&2; exit 1; }
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$TMP/org/umfa/search"
cp "$APP/preview/Backend.qml" "$TMP/org/umfa/search/"
printf 'module org.umfa.search\nBackend 1.0 Backend.qml\n' > "$TMP/org/umfa/search/qmldir"
[[ "${1:-}" == light ]] && sed -i 's/property bool dark: true/property bool dark: false/' "$TMP/org/umfa/search/Backend.qml"
# The widgets are laid out as they are installed, so their imports work unchanged
cp -r "$REPO/overlay/usr/share/plasma/plasmoids" "$TMP/plasmoids"
if [[ -x /usr/lib/qt6/bin/qsb ]]; then
  for f in "$TMP"/plasmoids/*/contents/shaders/*.frag; do /usr/lib/qt6/bin/qsb --glsl "100 es,120,150" -o "$f.qsb" "$f"; done
  wallpaper="file://$REPO/overlay/usr/share/wallpapers/Umfa/contents/images/2000x1333.jpg"
  sed -i -e 's/property bool glass: false/property bool glass: true/' \
    -e "s#property string wallpaper: \"\"#property string wallpaper: \"$wallpaper\"#" \
    -e "s#property string backdrop: \"\"#property string backdrop: \"$wallpaper\"#" \
    -e "s#property string glassPane: \"\"#property string glassPane: \"file://$TMP/plasmoids/org.umfa.deckglass/contents/ui/DeckGlass.qml\"#" \
    "$TMP/org/umfa/search/Backend.qml"
else
  echo "For the glass in this preview: sudo apt install qt6-shader-baker"
fi
"$QML" -I "$TMP" "$APP/gui/qml/main.qml"
