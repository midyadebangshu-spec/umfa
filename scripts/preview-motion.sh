#!/usr/bin/env bash
# The deck's animations on this PC, over and over: an app starting, a copy finishing,
# a new icon arriving, the charger going in,
# something landing in the Trash. They are the widget's own code; the deck
# and what Plasma would tell it are stand-ins.
# Usage: scripts/preview-motion.sh [light] [still] [frames=DIR]
#   still        as with animations switched off
#   frames=DIR   run once and save pictures of it in DIR, then close
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
dark=true
still=false
frames=
for word in "$@"; do
  [[ "$word" == light ]] && dark=false
  [[ "$word" == still ]] && still=true
  [[ "$word" == frames=* ]] && frames="$(realpath "${word#frames=}")"
done
cp -r "$REPO/overlay/usr/share/plasma/plasmoids/org.umfa.deckglass/contents/ui" "$TMP/deck"
cp "$REPO/scripts/PreviewPanel.qml" "$TMP/"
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
    visible: true; width: 640; height: 150; title: "Umfa deck animations"
    Item {
        id: stage
        anchors.fill: parent
        Image { id: wallpaper; width: 1280; height: 800; x: -320; y: -650; fillMode: Image.PreserveAspectCrop; source: "file://$wallpaper" }
        PreviewPanel {
            id: deck
            dark: $dark
            x: Math.round((stage.width - width) / 2); y: stage.height - height - 8
            umfaIcons: "file://$REPO/overlay/usr/share/icons/Umfa/scalable/apps/"
            umfaIconsLight: "file://$REPO/overlay/usr/share/icons/Umfa-light/scalable/apps/"
            appIcons: ["$firefox", "$office"]
            openApps: [{ at: 0, windows: 1, active: true }, { at: 1, windows: 1, active: false }]
            dots: Component { AppDots {} }
            backdrop: "file://$TMP/blurred.png"
            windowWidth: 1280
            windowHeight: 800
            onXChanged: place()
            function place() {
                const icons = iconItems()
                for (const at of [0, 2]) {
                    const task = at === 0 ? files : office
                    if (!icons[at]) continue
                    const spot = icons[at].mapToItem(stage, 0, 0)
                    task.x = spot.x - 3; task.y = spot.y - 8
                }
            }
        }
        // Plasma's items for two apps, as far as the animations look at them
        component FakeTask: Item {
            width: 46; height: 56
            property var model: ({ IsStartup: false })
            property var smartLauncherItem: ({ progressVisible: false, progress: 0 })
        }
        FakeTask { id: files }
        FakeTask { id: office }
        Arrivals { id: arrivals; still: $still }
        Bump { id: bump; still: $still; armed: true; count: 0 }
        ChargeLine { id: charge; parent: deck; anchors.fill: parent; still: $still }
        // What each moment shows
        Text { id: caption; anchors.horizontalCenter: parent.horizontalCenter; y: 26; color: "white"; style: Text.Outline; styleColor: "#80000000"; font.family: "Inter"; font.pixelSize: 13 }
        Component { id: motion; TaskMotion { still: $still } }

        property real copied: -1
        NumberAnimation { id: copy; target: stage; property: "copied"; from: 0; to: 100; duration: 1400; onFinished: stage.copied = -1 }
        onCopiedChanged: files.smartLauncherItem = { progressVisible: copied >= 0, progress: Math.round(copied) }
        // Plasma fills the icon's background as a copy runs; a bar stands in for it
        Rectangle { x: files.x + 6; y: files.y + 50; height: 3; radius: 1.5; color: "#9aa0aa"; width: Math.max(0, stage.copied) * 0.34; visible: stage.copied >= 0 }

        property int step: 0
        function say(words) { caption.text = words }
        property Item newIcon
        function play(at) {
            if (at === 1) { say("An app is starting"); office.model = { IsStartup: true } }
            if (at === 25) office.model = { IsStartup: false }
            if (at === 33) { say("A copy finishes"); copy.start() }
            if (at === 70) { say("A new icon arrives"); newIcon.visible = true }
            if (at === 93) { say("The charger goes in"); charge.read("Discharging 62"); charge.read("Charging 62") }
            if (at === 122) { say("Something goes to the Trash"); deck.trashFull = true; bump.target = deck.iconItems()[6]; bump.now(1) }
            if (at === 145) caption.text = ""
        }
        Timer {
            id: clock
            interval: 100; repeat: true
            onTriggered: {
                stage.step += 1
                stage.play(stage.step)
                const found = []
                for (const icon of deck.iconItems()) if (icon.visible) found.push(icon)
                arrivals.look(found)
                deck.place()
                if (stage.step >= 148) {
                    if ("$frames" !== "") Qt.quit()
                    else { stage.newIcon.visible = false; deck.trashFull = false; bump.count = 0; stage.step = 0 }
                }
            }
        }
        Timer {
            interval: 900; running: true
            onTriggered: {
                const icons = deck.iconItems()
                stage.newIcon = icons[4]
                stage.newIcon.visible = false
                deck.place()
                motion.createObject(files, { task: files, box: icons[0] })
                motion.createObject(office, { task: office, box: icons[2] })
                const found = []
                for (const icon of deck.iconItems()) if (icon.visible) found.push(icon)
                arrivals.look(found)
                arrivals.settled = true    // on the deck, after it has filled
                if ("$frames" !== "") shoot.start()
                clock.start()
            }
        }
        property int taken: 0
        property double started: 0
        Timer {
            id: shoot
            interval: 50; repeat: true
            property bool busy: false
            onTriggered: {
                if (busy) return
                busy = true
                if (!stage.started) stage.started = Date.now()
                const at = Math.round(Date.now() - stage.started)
                stage.grabToImage(result => { result.saveToFile("$frames/" + String(at).padStart(6, "0") + ".png"); busy = false })
            }
        }
    }
}
QML
"$QML" "$TMP/preview.qml"
