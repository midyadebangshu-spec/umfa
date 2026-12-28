#!/usr/bin/env bash
# The Bluetooth card, as Quick Settings runs it, over the wallpaper and the deck, with
# pretend devices: this PC's Bluetooth is not touched. (On a real desktop the deck
# hides itself.)
# Usage: design/bluetooth/preview.sh [light]                  plays a story, over and over
#        design/bluetooth/preview.sh shots <folder> [light]   one picture of each state
#        design/bluetooth/preview.sh test                     checks what comes up and when
set -euo pipefail
REPO="$(cd "$(dirname "$0")/../.." && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
if [[ "${1:-}" == test ]]; then
  QT_QPA_PLATFORM=offscreen exec "$QML" "$REPO/design/bluetooth/test.qml"
fi
out="" dark=true
if [[ "${1:-}" == shots ]]; then
  out="$(mkdir -p "${2:?a folder for the pictures}" && cd "$2" && pwd)"
  shift 2
fi
[[ "${1:-}" == light ]] && dark=false

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
# Laid out as in the repository, so that the imports work unchanged
mkdir -p "$TMP/overlay/usr/share/plasma" "$TMP/design"
cp -r "$REPO/overlay/usr/share/plasma/plasmoids" "$TMP/overlay/usr/share/plasma/"
cp -r "$REPO/design/bluetooth" "$TMP/design/"
cp "$REPO/scripts/PreviewPanel.qml" "$REPO/scripts/PreviewGlass.qml" "$TMP/"
padded() { # out size candidate-logos...
  local to="$1" size="$2" logo
  shift 2
  for logo in "$@"; do
    if [[ -f "$logo" ]]; then "$REPO/scripts/pad-icon.sh" "$logo" "$size" "$to"; echo "file://$to"; return; fi
  done
}
firefox="$(padded "$TMP/firefox.svg" 88 /usr/share/icons/hicolor/128x128/apps/firefox.png)"
office="$(padded "$TMP/office.svg" 80 {/var/lib,"$HOME"/.local/share}/flatpak/appstream/flathub/x86_64/*/icons/128x128/org.onlyoffice.desktopeditors.png)"
for f in "$TMP"/overlay/usr/share/plasma/plasmoids/*/contents/shaders/*.frag; do /usr/lib/qt6/bin/qsb --glsl "100 es,120,150" -o "$f.qsb" "$f"; done
wallpaper="$REPO/overlay/usr/share/wallpapers/Umfa/contents/images/2000x1333.jpg"
widgets="overlay/usr/share/plasma/plasmoids"
cat > "$TMP/preview.qml" <<QML
import QtQuick
import QtQuick.Window
import "$widgets/org.umfa.deckglass/contents/ui"
import "$widgets/org.umfa.quick/contents/ui"
import "design/bluetooth"
Window {
    id: screen
    visible: true; width: 1366; height: 768; title: "Umfa Bluetooth card"
    readonly property string out: "$out"

    Image { anchors.fill: parent; fillMode: Image.PreserveAspectCrop; source: "file://$wallpaper" }
    PreviewPanel {
        id: deck
        dark: $dark
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom }
        umfaIcons: "file://$REPO/overlay/usr/share/icons/Umfa/scalable/apps/"
        umfaIconsLight: "file://$REPO/overlay/usr/share/icons/Umfa-light/scalable/apps/"
        appIcons: ["$firefox", "$office"]
        pane: Component { DeckGlass { wallpaper: "file://$wallpaper"; screenSize: Qt.size(screen.width, screen.height); origin: Qt.point(deck.x, deck.y) } }
        button: Component { DeckStatus { ink: deck.ink; glance: ({ wifi: { on: true, name: "Home" }, battery: { percent: 70 } }) } }
        openApps: [{ at: 0, windows: 1, active: false }]
        dots: Component { AppDots {} }
        waterDrop: Component { WaterDrop { watch: deck.Window.contentItem; behind: deck.glazingItem; light: ! $dark; findIcons: () => deck.iconItems() } }
        backdrop: "file://$wallpaper"
        windowWidth: parent.width
        windowHeight: parent.height
    }

    Stand { id: stand }
    BluetoothWatch { id: watch; manager: stand }
    BluetoothStage {
        id: stage
        x: screen.width - width; y: screen.height - height
        width: implicitWidth; height: implicitHeight
        watch: watch
        dark: $dark
        wallpaper: "file://$wallpaper"
        screenSize: Qt.size(screen.width, screen.height)
        origin: Qt.point(x, y)
    }

    property var buds
    property var keys
    function paired(d) { d.onPair({ error: 0 }); d.connected = true; d.onConnect({ error: 0 }) }
    // Each state, and what leads to it
    readonly property var scenes: ({
        connected: () => stand.set(stand.add(stand.make("00:00:00:00:00:01", "Aria Headphones", "audio-headphones",
                                             { paired: true, battery: { percentage: 80 } })), { connected: true }),
        searching: () => watch.add(),
        found: () => {
            buds = stand.add(stand.make("00:00:00:00:00:02", "Aria Buds", "audio-headset", { battery: { percentage: 65 } }))
            stand.add(stand.make("00:00:00:00:00:03", "Aria Neckband", "audio-headset", { rssi: -70 }))
        },
        pairing: () => watch.act(),
        paired: () => { paired(buds); buds.paired = true },
        code: () => {
            watch.close()
            keys = stand.add(stand.make("AA:BB:CC:DD:EE:FF", "Slim Keyboard", "input-keyboard", { rssi: -20 }))
            watch.add(); watch.pair()
            watch.progress('{"address":"AA:BB:CC:DD:EE:FF","code":"481204","typed":3}')
        },
        failed: () => watch.finished("AA:BB:CC:DD:EE:FF", false),
        off: () => { watch.close(); stand.bluetoothOperational = false; watch.add() }
    })
    readonly property var order: Object.keys(scenes)
    property int at: -1
    function next() {
        if (++at >= order.length) {
            if (out !== "") { Qt.quit(); return }
            watch.close(); stand.devices = []; watch.known = ({}); watch.last = ({})
            stand.bluetoothOperational = true
            at = 0
        }
        scenes[order[at]]()
    }
    Component.onCompleted: stand.initFinished()
    // Watched: a state every few seconds
    Timer { running: screen.out === ""; repeat: true; interval: 3500; triggeredOnStart: true; onTriggered: screen.next() }
    // Saved: each state once it has settled
    Timer { running: screen.out !== ""; interval: 800; onTriggered: { screen.next(); settle.start() } }
    Timer { id: settle; interval: 2300; onTriggered: screen.contentItem.grabToImage(picture => {
        picture.saveToFile(screen.out + "/" + screen.order[screen.at] + ".png")
        screen.next()
        if (screen.at < screen.order.length) settle.start()
    }) }
}
QML
"$QML" "$TMP/preview.qml"
