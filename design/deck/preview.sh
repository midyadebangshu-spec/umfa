#!/usr/bin/env bash
# The deck with a notification: the bell, the clock and the notification card. The
# deck is the preview's stand-in; the card is drawn here with the values of
# scripts/build-panel.py, as Plasma's own cannot run without Plasma.
# Usage: design/deck/preview.sh <folder>     deck.png, and over.png: the deck over a window,
# where it is a tint over Plasma's blur and no longer glass on the wallpaper
set -euo pipefail
REPO="$(cd "$(dirname "$0")/../.." && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
out="$(mkdir -p "${1:?a folder for the picture}" && cd "$1" && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
cp "$REPO/scripts/PreviewPanel.qml" "$TMP/"
padded() { # out size candidate-logos...
  local to="$1" size="$2" logo
  shift 2
  for logo in "$@"; do
    if [[ -f "$logo" ]]; then "$REPO/scripts/pad-icon.sh" "$logo" "$size" "$to"; echo "file://$to"; return; fi
  done
}
firefox="$(padded "$TMP/firefox.svg" 88 /usr/share/icons/hicolor/128x128/apps/firefox.png)"
office="$(padded "$TMP/office.svg" 80 {/var/lib,"$HOME"/.local/share}/flatpak/appstream/flathub/x86_64/*/icons/128x128/org.onlyoffice.desktopeditors.png)"
wallpaper="$REPO/overlay/usr/share/wallpapers/Umfa/contents/images/2000x1333.jpg"
for picture in deck over; do
[[ $picture == over ]] && over=true || over=false
cat > "$TMP/preview.qml" <<QML
import QtQuick
import QtQuick.Window

Window {
    id: screen
    visible: true; width: 1366; height: 768
    readonly property bool over: $over
    Image { anchors.fill: parent; fillMode: Image.PreserveAspectCrop; source: "file://$wallpaper" }
    // A terminal filling the screen, down to its edge
    Rectangle {
        anchors.fill: parent
        visible: screen.over
        color: "#232629"
        Rectangle { width: parent.width; height: 62; color: "#14161a" }
        Text { anchors.horizontalCenter: parent.horizontalCenter; y: 10; text: "~ : bash — Konsole"; color: "#f1f3f6"; font { family: "Inter"; pixelSize: 13 } }
        Text { x: 12; y: 38; text: "File     Edit     View     Bookmarks     Settings     Help"; color: "#c4c8cf"; font { family: "Inter"; pixelSize: 12 } }
        Text { x: 6; y: 70; text: "umfa@umfa:~\\\$"; color: "#3ddc97"; font { family: "monospace"; pixelSize: 13 } }
    }

    PreviewPanel {
        id: deck
        notified: true
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom }
        umfaIcons: "file://$REPO/overlay/usr/share/icons/Umfa/scalable/apps/"
        umfaIconsLight: "file://$REPO/overlay/usr/share/icons/Umfa-light/scalable/apps/"
        appIcons: ["$firefox", "$office"]
        button: Component {
            Item {
                width: 20; height: 20
                Repeater {
                    model: 2
                    Item {
                        required property int index
                        y: 4 + index * 9
                        Rectangle { y: 2.2; width: 20; height: 1.5; color: deck.ink }
                        Rectangle { x: index ? 4 : 11; width: 6; height: 6; radius: 3; color: "#3a3a20"; border { width: 1.5; color: deck.ink } }
                    }
                }
            }
        }
        backdrop: screen.over ? "" : "file://$wallpaper"   // over a window: the tint alone
        windowWidth: parent.width
        windowHeight: parent.height
    }

    // The card: rounded 20, room of 14 at the sides and 12 at the bottom, its left edge
    // at the bell. Plasma puts the heading against the top edge whatever the room is
    Rectangle {
        id: card
        visible: !screen.over
        width: 324 + 28
        height: column.height + 12
        x: deck.x + deck.bellLeft
        anchors { bottom: deck.top; bottomMargin: 12 }
        radius: 20
        color: Qt.rgba(14 / 255, 16 / 255, 20 / 255, 0.80)
        border { width: 1; color: Qt.rgba(1, 1, 1, 0.22) }
        Column {
            id: column
            x: 14
            width: 324
            spacing: 2
            Item {
                width: parent.width; height: 36
                Rectangle { y: 12; width: 10; height: 13; radius: 2; color: "transparent"; border { width: 1.3; color: "#c4c8cf" } }
                Text { x: 18; anchors.verticalCenter: parent.verticalCenter; text: "Backup"; color: "#c4c8cf"; font { family: "Inter"; pixelSize: 12 } }
                Repeater {   // the card's settings button
                    model: 2
                    Item {
                        required property int index
                        x: parent.width - 42; y: 13 + index * 8
                        Rectangle { y: 2; width: 14; height: 1.2; color: "#c4c8cf" }
                        Rectangle { x: index ? 1 : 8; width: 5; height: 5; radius: 2.5; color: "#c4c8cf" }
                    }
                }
                Text { anchors { right: parent.right; rightMargin: 2; verticalCenter: parent.verticalCenter } text: "\u2715"; color: "#c4c8cf"; font.pixelSize: 13 }
            }
            Text {
                width: parent.width
                wrapMode: Text.WordWrap
                text: "Nothing has been backed up yet. Plug in UMFASTICK to make one."
                color: "#f1f3f6"
                lineHeight: 1.15
                font { family: "Inter"; pixelSize: 13 }
            }
        }
    }

    Timer {
        interval: 700; running: true
        onTriggered: screen.contentItem.grabToImage(picture => { picture.saveToFile("$out/$picture.png"); Qt.quit() })
    }
}
QML
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software timeout 30 "$QML" "$TMP/preview.qml"
done
