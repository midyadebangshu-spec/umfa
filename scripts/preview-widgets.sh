#!/usr/bin/env bash
# Show the desktop widgets in every size on this PC, over the wallpaper, with the
# deck. This computer, Weather and Now playing show made-up readings: nothing is
# asked online, and no player is touched.
# Usage: scripts/preview-widgets.sh [light] [picture.png]
# With a picture name, the screen is saved there and the preview closes by itself.
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
dark=true
picture=""
for arg in "$@"; do
  case "$arg" in
    light) dark=false ;;
    *.png) picture="$(realpath -m "$arg")" ;;
    *) echo "Usage: $0 [light] [picture.png]" >&2; exit 1 ;;
  esac
done
# The widgets are laid out as they are installed, so their imports work unchanged
cp -r "$REPO/overlay/usr/share/plasma/plasmoids" "$TMP/plasmoids"
cp "$REPO/scripts/PreviewPanel.qml" "$TMP/"
# Firefox and ONLYOFFICE, padded exactly as the ISO build does it (see packaging/setup/apply.sh)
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
# A blurred copy of the wallpaper for the deck without real glass (stays sharp if Pillow is missing)
python3 -I -c 'import sys
from PIL import Image, ImageEnhance, ImageFilter
im = Image.open(sys.argv[1]).convert("RGB").filter(ImageFilter.GaussianBlur(24))
ImageEnhance.Color(im).enhance(1.6).save(sys.argv[2])' "$wallpaper" "$TMP/blurred.png" || cp "$wallpaper" "$TMP/blurred.png"
# The real glass needs Qt's shader compiler; without it the widgets show their solid panes
pane=null
if [[ -x /usr/lib/qt6/bin/qsb ]]; then
  # Only the glass itself: the other shaders are not seen here, and each takes a while
  glass="$TMP/plasmoids/org.umfa.home/contents/shaders/liquidglass.frag"
  /usr/lib/qt6/bin/qsb --glsl "100 es,120,150" -o "$glass.qsb" "$glass"
  # And the round corners of Now playing's picture
  round="$TMP/plasmoids/org.umfa.nowplaying/contents/shaders/rounded.frag"
  /usr/lib/qt6/bin/qsb --glsl "100 es,120,150" -o "$round.qsb" "$round"
  pane='Component { DeckGlass { wallpaper: "file://'"$wallpaper"'"; screenSize: Qt.size(desk.width, desk.height); origin: Qt.point(deck.x, deck.y) } }'
else
  echo "For the real glass in this preview: sudo apt install qt6-shader-baker"
fi
cat > "$TMP/preview.qml" <<QML
import QtQuick
import QtQuick.Window
import "plasmoids/org.umfa.clock/contents/ui"
import "plasmoids/org.umfa.calendar/contents/ui"
import "plasmoids/org.umfa.computer/contents/ui"
import "plasmoids/org.umfa.weather/contents/ui"
import "plasmoids/org.umfa.nowplaying/contents/ui"
import "plasmoids/org.umfa.deckglass/contents/ui"
import "plasmoids/org.umfa.quick/contents/ui"
Window {
    id: window
    visible: true; width: 1280; height: 760; title: "Umfa widgets"
    property date now: new Date()
    Timer { interval: 200; repeat: true; running: true; onTriggered: { const d = new Date(); if (d.getSeconds() !== window.now.getSeconds()) window.now = d } }

    Item {
        id: desk
        anchors.fill: parent
        Image { anchors.fill: parent; fillMode: Image.PreserveAspectCrop; source: "file://$wallpaper" }

        readonly property real edge: (width - 1044) / 2
        readonly property size area: Qt.size(width, height)
        readonly property url paper: "file://$wallpaper"
        // Top row: clock small and medium, calendar medium. Below: both large.
        ClockView { x: desk.edge; y: 64; width: 120; height: 120; dark: $dark; now: window.now; wallpaper: desk.paper; screenSize: desk.area; origin: Qt.point(x, y) }
        ClockView { x: desk.edge + 132; y: 64; width: 252; height: 136; dark: $dark; now: window.now; wallpaper: desk.paper; screenSize: desk.area; origin: Qt.point(x, y) }
        CalendarView { x: desk.edge + 396; y: 64; width: 252; height: 136; dark: $dark; now: window.now; wallpaper: desk.paper; screenSize: desk.area; origin: Qt.point(x, y) }
        ClockView { x: desk.edge + 132; y: 212; width: 252; height: 232; dark: $dark; now: window.now; wallpaper: desk.paper; screenSize: desk.area; origin: Qt.point(x, y) }
        CalendarView { x: desk.edge + 396; y: 212; width: 252; height: 232; dark: $dark; now: window.now; wallpaper: desk.paper; screenSize: desk.area; origin: Qt.point(x, y) }
        // This computer: small under the small clock; medium below, well and running low
        ComputerView { x: desk.edge; y: 196; width: 120; height: 120; dark: $dark; wallpaper: desk.paper; screenSize: desk.area; origin: Qt.point(x, y) }
        ComputerView { x: desk.edge + 132; y: 456; width: 252; height: 136; dark: $dark; wallpaper: desk.paper; screenSize: desk.area; origin: Qt.point(x, y) }
        ComputerView { x: desk.edge + 396; y: 456; width: 252; height: 136; dark: $dark; wallpaper: desk.paper; screenSize: desk.area; origin: Qt.point(x, y)
            readings: ({ battery: 14, charging: false, free: 6.2e9, size: 128e9 }) }
        // Weather, in a column of its own
        WeatherView { x: desk.edge + 660; y: 64; width: 252; height: 136; dark: $dark; wallpaper: desk.paper; screenSize: desk.area; origin: Qt.point(x, y) }
        WeatherView { x: desk.edge + 660; y: 212; width: 252; height: 232; dark: $dark; wallpaper: desk.paper; screenSize: desk.area; origin: Qt.point(x, y) }
        // Now playing, large, under the weather: three made-up players to swipe between
        NowPlayingView { x: desk.edge + 660; y: 456; width: 384; height: 136; dark: $dark; wallpaper: desk.paper; screenSize: desk.area; origin: Qt.point(x, y)
            Component.onCompleted: players = players.map((p, i) => i ? p : Object.assign({}, p, { art: desk.paper.toString() })) }

        PreviewPanel {
            id: deck
            dark: $dark
            x: (parent.width - width) / 2
            y: parent.height - height - 8
            umfaIcons: "file://$REPO/overlay/usr/share/icons/Umfa/scalable/apps/"
            umfaIconsLight: "file://$REPO/overlay/usr/share/icons/Umfa-light/scalable/apps/"
            appIcons: ["$firefox", "$office"]
            pane: $pane
            // A laptop on Wi-Fi, as a stand-in
            button: Component { DeckStatus { ink: deck.ink; glance: ({ wifi: { on: true, name: "Home" }, battery: { percent: 70 } }) } }
            backdrop: "file://$TMP/blurred.png"
            windowWidth: desk.width
            windowHeight: desk.height
        }
    }

    Timer {
        interval: 2500; running: "$picture" !== ""
        onTriggered: desk.grabToImage(result => {
            if (!result.saveToFile("$picture")) console.log("could not save the picture")
            Qt.quit()
        })
    }
}
QML
"$QML" "$TMP/preview.qml"
