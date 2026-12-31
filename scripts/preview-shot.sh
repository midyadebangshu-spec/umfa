#!/usr/bin/env bash
# The screenshot's flash, flight and corner card on this PC, over a stand-in desktop.
# They are the widget's own code. Click the card to see it go.
# Usage: scripts/preview-shot.sh [frames=DIR]   frames: run once, save pictures, close
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
frames=
for word in "$@"; do
  [[ "$word" == frames=* ]] && frames="$(realpath "${word#frames=}")"
done
cp -r "$REPO/overlay/usr/share/plasma/plasmoids/org.umfa.deckglass/contents/ui" "$TMP/deck"
cp "$REPO/scripts/PreviewPanel.qml" "$TMP/"
# Pictures are slow to save on an old PC: record in slow motion, and name each
# picture by the time it would have been at full speed
slow=1
if [[ -n "$frames" ]]; then
  slow=5
  python3 -I -c 'import re, sys
for p in sys.argv[1:]:
    s = open(p).read()
    s = re.sub(r"(duration: (?:card\.still \? 0 : )?)(\d+)", lambda m: m[1] + str(int(m[2]) * 5), s)
    open(p, "w").write(s)' "$TMP/deck/ShotFly.qml" "$TMP/deck/ShotCard.qml"
fi
padded() { # out size candidate-logos...
  local out="$1" size="$2" logo
  shift 2
  for logo in "$@"; do
    if [[ -f "$logo" ]]; then "$REPO/scripts/pad-icon.sh" "$logo" "$size" "$out"; echo "file://$out"; return; fi
  done
}
firefox="$(padded "$TMP/firefox.svg" 88 /usr/share/icons/hicolor/128x128/apps/firefox.png)"
office="$(padded "$TMP/office.svg" 80 {/var/lib,"$HOME"/.local/share}/flatpak/appstream/flathub/x86_64/*/icons/128x128/org.onlyoffice.desktopeditors.png)"
wallpaper="$REPO/overlay/usr/share/wallpapers/Umfa/contents/images/2000x1333.jpg"
python3 -I -c 'import sys
from PIL import Image, ImageEnhance, ImageFilter
im = Image.open(sys.argv[1]).convert("RGB").filter(ImageFilter.GaussianBlur(24))
ImageEnhance.Color(im).enhance(1.6).save(sys.argv[2])' "$wallpaper" "$TMP/blurred.png" || cp "$wallpaper" "$TMP/blurred.png"
cat > "$TMP/preview.qml" <<QML
import QtQuick
import QtQuick.Window
import "deck"
Window {
    visible: true; width: 960; height: 540; title: "Umfa screenshot"
    Item {
        id: stage
        anchors.fill: parent
        Item {
            id: desk
            anchors.fill: parent
            Image { anchors.fill: parent; fillMode: Image.PreserveAspectCrop; source: "file://$wallpaper" }
            // Something on the screen to take a picture of
            Rectangle {
                x: 200; y: 70; width: 540; height: 340; radius: 12; color: "#1b1d22"
                Rectangle { width: parent.width; height: 34; radius: 12; color: "#272a31" }
                Text { x: 16; y: 8; text: "Notes"; color: "#f1f3f6"; font.family: "Inter"; font.pixelSize: 13 }
                Text { x: 24; y: 56; text: "Shopping list"; color: "#f1f3f6"; font.family: "Inter"; font.pixelSize: 22 }
                Column {
                    x: 24; y: 100; spacing: 14
                    Repeater { model: ["Rice", "Tomatoes", "Coffee", "Light bulbs"]
                        Text { text: "•  " + modelData; color: "#c9ced6"; font.family: "Inter"; font.pixelSize: 15 } }
                }
            }
            PreviewPanel {
                id: deck
                anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom }
                umfaIcons: "file://$REPO/overlay/usr/share/icons/Umfa/scalable/apps/"
                appIcons: ["$firefox", "$office"]
                openApps: [{ at: 0, windows: 1, active: true }]
                dots: Component { AppDots {} }
                backdrop: "file://$TMP/blurred.png"
                windowWidth: stage.width
                windowHeight: stage.height
            }
        }
        ShotFly {
            id: fly
            anchors.fill: parent
            cardWidth: 180
            onLanded: { card.show(picture); clear.start() }
        }
        Timer { id: clear; interval: 80; onTriggered: fly.picture = "" }
        ShotCard {
            id: card
            x: stage.width - width; y: stage.height - height
            width: implicitWidth; height: implicitHeight
            pictureWidth: fly.cardWidth; pictureHeight: fly.cardHeight || 101
            onEdit: console.log("open the screenshot")
        }
        function take() {
            desk.grabToImage(result => { result.saveToFile("$TMP/shot.png"); fly.start("file://$TMP/shot.png"); if ("$frames" !== "") shoot.start() })
        }
        Timer { interval: 900; running: true; onTriggered: stage.take() }
        Timer { interval: 8000; running: "$frames" === ""; repeat: true; onTriggered: stage.take() }
        property double started: 0
        Timer {
            id: shoot
            interval: 40; repeat: true
            property bool busy: false
            property bool closed: false
            onTriggered: {
                if (busy) return
                if (!stage.started) stage.started = Date.now()
                const at = Math.round((Date.now() - stage.started) / $slow)
                if (at > 3000 && !closed) { closed = true; card.close() }
                if (at > 3600) { Qt.quit(); return }
                busy = true
                stage.grabToImage(result => { result.saveToFile("$frames/" + String(at).padStart(6, "0") + ".png"); busy = false })
            }
        }
    }
}
QML
"$QML" "$TMP/preview.qml"
