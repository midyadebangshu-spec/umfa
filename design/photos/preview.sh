#!/usr/bin/env bash
# The design of Umfa Photos on a desktop, with the deck. Nothing in it works: it is
# to be looked at. The photos are cut from Ubuntu's own backgrounds on this PC.
# Usage: design/photos/preview.sh [view|info|edit|folder] [light] [picture.png]
# It opens full screen; Esc closes it.
# With a picture name, the screen is saved there and the preview closes by itself.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/../.." && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
screen=view dark=true picture=""
for arg in "$@"; do
  case "$arg" in
    view | info | edit | folder) screen="$arg" ;;
    light) dark=false ;;
    *.png) picture="$(realpath -m "$arg")" ;;
    *) echo "Usage: $0 [view|info|edit|folder] [light] [picture.png]" >&2; exit 1 ;;
  esac
done
wallpaper="$REPO/overlay/usr/share/wallpapers/Umfa/contents/images/2000x1333.jpg"
# Sample photos, and a blurred wallpaper for the deck without its glass
python3 -I - "$TMP" "$wallpaper" <<'PY'
import json, os, sys
from PIL import Image, ImageEnhance, ImageFilter
tmp, wallpaper = sys.argv[1], sys.argv[2]
Image.MAX_IMAGE_PIXELS = None
# name, file, and the part of it to keep: middle across, middle down, how wide
cuts = [("Fuji at dusk", "Fuji_san_by_amaral.png", .5, .5, 1), ("Still water", "Clouds_by_Tibor_Mokanszki.jpg", .5, .5, 1),
        ("Northern lights", "Northan_lights_by_mizuno.webp", .5, .5, 1), ("Red rocks", "Monument_valley_by_orbitelambda.jpg", .5, .5, 1),
        ("Old farm", "Province_of_the_south_of_france_by_orbitelambda.jpg", .5, .5, 1), ("Glass bulb", "Rainbow_lightbulb_by_Daniel_Micallef.png", .5, .5, 1),
        ("Snow peak", "Fuji_san_by_amaral.png", .48, .3, .45), ("Two posts", "Clouds_by_Tibor_Mokanszki.jpg", .72, .38, .4),
        ("Green sky", "Northan_lights_by_mizuno.webp", .35, .4, .55), ("Cactus", "Monument_valley_by_orbitelambda.jpg", .2, .68, .42),
        ("Farm house", "Province_of_the_south_of_france_by_orbitelambda.jpg", .72, .52, .42), ("Filament", "Rainbow_lightbulb_by_Daniel_Micallef.png", .45, .5, .45),
        ("Reflection", "Fuji_san_by_amaral.png", .5, .75, .5), ("Clouds below", "Clouds_by_Tibor_Mokanszki.jpg", .25, .45, .5),
        ("Treeline", "Northan_lights_by_mizuno.webp", .68, .75, .45), ("Mesa", "Monument_valley_by_orbitelambda.jpg", .76, .35, .46),
        ("Old tree", "Province_of_the_south_of_france_by_orbitelambda.jpg", .2, .38, .45), ("Far shore", "Fuji_san_by_amaral.png", .25, .55, .42),
        ("Ripples", "Clouds_by_Tibor_Mokanszki.jpg", .5, .78, .45), ("Arch of light", "Northan_lights_by_mizuno.webp", .55, .28, .6)]
photos, loaded = [], {}
for i, (name, file, x, y, part) in enumerate(cuts):
    path = "/usr/share/backgrounds/" + file
    if path not in loaded:
        image = Image.open(path if os.path.exists(path) else wallpaper)
        image.draft("RGB", (3200, 1800))
        image = image.convert("RGB")
        image.thumbnail((3200, 3200))
        loaded[path] = image
    image = loaded[path]
    w = int(image.width * part); h = int(w * 9 / 16)
    if h > image.height: h = image.height
    left = min(max(int(image.width * x - w / 2), 0), image.width - w)
    top = min(max(int(image.height * y - h / 2), 0), image.height - h)
    cut = image.crop((left, top, left + w, top + h))
    full = cut.copy(); full.thumbnail((1600, 1600)); full.save(f"{tmp}/{i}.jpg", quality=90)
    cut.thumbnail((320, 320)); cut.save(f"{tmp}/{i}s.jpg", quality=88)
    photos.append({"name": name + ".jpg", "full": f"file://{tmp}/{i}.jpg", "thumb": f"file://{tmp}/{i}s.jpg"})
json.dump(photos, open(f"{tmp}/photos.json", "w"))
soft = Image.open(wallpaper).convert("RGB").filter(ImageFilter.GaussianBlur(24))
ImageEnhance.Color(soft).enhance(1.6).save(f"{tmp}/blurred.png")
PY
cp -r "$REPO/overlay/usr/share/plasma/plasmoids" "$TMP/plasmoids"
cp "$REPO/scripts/PreviewPanel.qml" "$TMP/"
cp -r "$HERE" "$TMP/photos"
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
import "photos"
import "plasmoids/org.umfa.deckglass/contents/ui"
import "plasmoids/org.umfa.quick/contents/ui"
Window {
    visible: true; width: 1366; height: 768; title: "Umfa Photos design"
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
                text: (app.screen === "folder" ? "Holiday" : app.photo.name) + " — Photos"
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
        Photos {
            id: app
            x: frame.x; y: frame.y + 30
            screen: "$screen"
            dark: $dark
            glassSource: "file://$TMP/plasmoids/org.umfa.home/contents/ui/LiquidGlass.qml"
            Component.onCompleted: {
                const request = new XMLHttpRequest()
                request.open("GET", "file://$TMP/photos.json", false)
                request.send()
                photos = JSON.parse(request.responseText)
            }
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
