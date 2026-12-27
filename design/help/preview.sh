#!/usr/bin/env bash
# The design of Umfa Help on a desktop, with the deck. Nothing in it works.
# Usage: design/help/preview.sh [home|sound|internet|space|updates] [light] [picture.png]
# It opens full screen; Esc closes it.
# With a picture name, the screen is saved there and the preview closes by itself.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/../.." && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
screen=home dark=true picture=""
for arg in "$@"; do
  case "$arg" in
    home | sound | internet | space | updates) screen="$arg" ;;
    light) dark=false ;;
    *.png) picture="$(realpath -m "$arg")" ;;
    *) echo "Usage: $0 [home|sound|internet|space|updates] [light] [picture.png]" >&2; exit 1 ;;
  esac
done
wallpaper="$REPO/overlay/usr/share/wallpapers/Umfa/contents/images/2000x1333.jpg"
# A blurred wallpaper for the deck without its glass
python3 -I - "$TMP" "$wallpaper" <<'PY'
import sys
from PIL import Image, ImageEnhance, ImageFilter
soft = Image.open(sys.argv[2]).convert("RGB").filter(ImageFilter.GaussianBlur(24))
ImageEnhance.Color(soft).enhance(1.6).save(f"{sys.argv[1]}/blurred.png")
PY
cp -r "$REPO/overlay/usr/share/plasma/plasmoids" "$TMP/plasmoids"
cp "$REPO/scripts/PreviewPanel.qml" "$TMP/"
cp -r "$HERE" "$TMP/help"
padded() { # out size candidate-logos...
  local out="$1" size="$2" logo
  shift 2
  for logo in "$@"; do
    if [[ -f "$logo" ]]; then "$REPO/scripts/pad-icon.sh" "$logo" "$size" "$out"; echo "file://$out"; return; fi
  done
}
firefox="$(padded "$TMP/firefox.svg" 88 /usr/share/icons/hicolor/128x128/apps/firefox.png)"
office="$(padded "$TMP/office.svg" 80 {/var/lib,"$HOME"/.local/share}/flatpak/appstream/flathub/x86_64/*/icons/128x128/org.onlyoffice.desktopeditors.png)"
pane=null
if [[ -x /usr/lib/qt6/bin/qsb ]]; then
  glass="$TMP/plasmoids/org.umfa.home/contents/shaders/liquidglass.frag"
  /usr/lib/qt6/bin/qsb --glsl "100 es,120,150" -o "$glass.qsb" "$glass"
  pane='Component { DeckGlass { wallpaper: "file://'"$wallpaper"'"; screenSize: Qt.size(desk.width, desk.height); origin: Qt.point(deck.x, deck.y) } }'
else
  echo "For the real glass in this preview: sudo apt install qt6-shader-baker"
fi
cat > "$TMP/preview.qml" <<QML
import QtQuick
import QtQuick.Window
import "help"
import "plasmoids/org.umfa.deckglass/contents/ui"
import "plasmoids/org.umfa.quick/contents/ui"
Window {
    visible: true; width: 1366; height: 768; title: "Umfa Help design"
    // Full screen to look at, so that the deck is not pushed off by this PC's own bars
    visibility: "$picture" === "" ? Window.FullScreen : Window.Windowed
    Shortcut { sequence: "Escape"; onActivated: Qt.quit() }
    Item {
        id: desk
        anchors.fill: parent
        Image { anchors.fill: parent; fillMode: Image.PreserveAspectCrop; source: "file://$wallpaper" }

        // The window, with a stand-in for Plasma's title bar
        Repeater {
            model: 7
            Rectangle { required property int index; x: frame.x - index * 2; y: frame.y - index * 2 + 6; width: frame.width + index * 4; height: frame.height + index * 4; radius: 14 + index * 2; color: "#000000"; opacity: 0.07 }
        }
        Rectangle {
            id: frame
            x: (parent.width - width) / 2; y: 14; width: 900; height: 670
            radius: 12; color: app.dark ? "#171A22" : "#FFFFFF"
            Text {
                anchors.horizontalCenter: parent.horizontalCenter; y: 8
                text: "Help"
                color: app.muted; font.family: "Inter"; font.pixelSize: 12
            }
            Row {
                anchors.right: parent.right; anchors.rightMargin: 14; height: 30; spacing: 18
                Repeater {
                    model: ["–", "□", "✕"]
                    Text { required property string modelData; text: modelData; color: app.muted; font.pixelSize: 13; anchors.verticalCenter: parent.verticalCenter }
                }
            }
        }
        Help {
            id: app
            x: frame.x; y: frame.y + 30
            screen: "$screen"
            dark: $dark
        }

        PreviewPanel {
            id: deck
            dark: $dark
            x: (parent.width - width) / 2
            y: parent.height - height - 8
            umfaIcons: "file://$REPO/overlay/usr/share/icons/Umfa/scalable/apps/"
            umfaIconsLight: "file://$REPO/overlay/usr/share/icons/Umfa-light/scalable/apps/"
            appIcons: ["$firefox", "$office"]
            pane: $pane
            button: Component { DeckStatus { ink: deck.ink; glance: ({ wifi: { on: true, name: "Home" }, battery: { percent: 70 } }) } }
            backdrop: "file://$TMP/blurred.png"
            windowWidth: desk.width
            windowHeight: desk.height
        }
    }
    Timer {
        interval: 5000; running: "$picture" !== ""
        onTriggered: desk.grabToImage(result => {
            if (!result.saveToFile("$picture")) console.log("could not save the picture")
            Qt.quit()
        })
    }
}
QML
QML_XHR_ALLOW_FILE_READ=1 "$QML" "$TMP/preview.qml"
