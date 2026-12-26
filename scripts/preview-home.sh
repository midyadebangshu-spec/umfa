#!/usr/bin/env bash
# Show the home screen widget on this PC, over the wallpaper. Searches are printed, not opened.
# Usage: scripts/preview-home.sh [light] [minimized]
# The deck shows three apps as open: Files, Firefox (in use, two windows) and ONLYOFFICE.
# With "minimized", all their windows are put away, so no app is in use.
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
dark=true
inuse=true
for word in "$@"; do
  [[ "$word" == light ]] && dark=false
  [[ "$word" == minimized ]] && inuse=false
done
# The widgets are laid out as they are installed, so their imports work unchanged
cp -r "$REPO/overlay/usr/share/plasma/plasmoids" "$TMP/plasmoids"
cp "$REPO/scripts/PreviewPanel.qml" "$REPO/scripts/PreviewGlass.qml" "$TMP/"
# Firefox and ONLYOFFICE, padded exactly as the ISO build does it (see rebrand.sh)
padded() { # out size candidate-logos...
  local out="$1" size="$2" logo
  shift 2
  for logo in "$@"; do
    if [[ -f "$logo" ]]; then "$REPO/scripts/pad-icon.sh" "$logo" "$size" "$out"; echo "file://$out"; return; fi
  done
}
firefox="$(padded "$TMP/firefox.svg" 88 /usr/share/icons/hicolor/128x128/apps/firefox.png)"
office="$(padded "$TMP/office.svg" 80 {/var/lib,"$HOME"/.local/share}/flatpak/appstream/flathub/x86_64/*/icons/128x128/org.onlyoffice.desktopeditors.png)"
# A blurred copy of the wallpaper for the glass panel and search bar (stays sharp if Pillow is missing)
wallpaper="$REPO/overlay/usr/share/wallpapers/Umfa/contents/images/2000x1333.jpg"
python3 -I -c 'import sys
from PIL import Image, ImageEnhance, ImageFilter
im = Image.open(sys.argv[1]).convert("RGB").filter(ImageFilter.GaussianBlur(24))
ImageEnhance.Color(im).enhance(1.6).save(sys.argv[2])' "$wallpaper" "$TMP/blurred.png" || cp "$wallpaper" "$TMP/blurred.png"
# The real glass needs Qt's shader compiler; without it a plain frosted look stands in
home="$TMP/plasmoids/org.umfa.home/contents"
glass='PreviewGlass { blurred: "file://'"$TMP"'/blurred.png"; windowWidth: wallpaper.width; windowHeight: wallpaper.height }'
pane=null
if [[ -x /usr/lib/qt6/bin/qsb ]]; then
  for f in "$TMP"/plasmoids/*/contents/shaders/*.frag; do /usr/lib/qt6/bin/qsb --glsl "100 es,120,150" -o "$f.qsb" "$f"; done
  glass='LiquidGlass { source: wallpaper; area: Qt.rect((wallpaper.width - 520) / 2, wallpaper.height * 0.2, 520, 48) }'
  pane='Component { DeckGlass { wallpaper: "file://'"$wallpaper"'"; screenSize: Qt.size(deck.parent.width, deck.parent.height); origin: Qt.point(deck.x, deck.y) } }'
else
  echo "For the real glass in this preview: sudo apt install qt6-shader-baker"
fi
cat > "$TMP/preview.qml" <<QML
import QtQuick
import QtQuick.Window
import "plasmoids/org.umfa.home/contents/ui"
import "plasmoids/org.umfa.deckglass/contents/ui"
import "plasmoids/org.umfa.quick/contents/ui"
Window {
    visible: true; width: 1280; height: 800; title: "Umfa home screen"
    Image { id: wallpaper; anchors.fill: parent; fillMode: Image.PreserveAspectCrop; source: "file://$wallpaper" }
    HomeView { backdrop: Component { $glass }
        x: (parent.width - 560) / 2; y: parent.height * 0.2; width: 560; height: 96; dark: $dark; onSearch: words => console.log("search: " + words) }
    PreviewPanel {
        id: deck
        dark: $dark
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 8 }
        umfaIcons: "file://$REPO/overlay/usr/share/icons/Umfa/scalable/apps/"
        umfaIconsLight: "file://$REPO/overlay/usr/share/icons/Umfa-light/scalable/apps/"
        appIcons: ["$firefox", "$office"]
        pane: $pane
        // A laptop on Wi-Fi, as a stand-in
        button: Component { DeckStatus { ink: deck.ink; glance: ({ wifi: { on: true, name: "Home" }, battery: { percent: 70 } }) } }
        openApps: [{ at: 0, windows: 1, active: false }, { at: 1, windows: 2, active: $inuse }, { at: 2, windows: 5, active: false }]
        dots: Component { AppDots {} }
        fixedDrop: Component { WaterDrop { home: deck.activeIcon; taken: deck.pointedIcon; behind: deck.glazingItem; light: ! $dark } }
        waterDrop: Component { WaterDrop { watch: deck.Window.contentItem; behind: deck.glazingItem; light: ! $dark; findIcons: () => deck.iconItems() } }
        backdrop: "file://$TMP/blurred.png"
        windowWidth: parent.width
        windowHeight: parent.height
    }
}
QML
"$QML" "$TMP/preview.qml"
