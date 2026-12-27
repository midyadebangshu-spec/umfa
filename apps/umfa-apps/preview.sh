#!/usr/bin/env bash
# Show the apps menu on this PC, above the panel, with this PC's own apps.
# Usage: apps/umfa-apps/preview.sh [light] [--shot=<file>]
#
# Nothing is started: choosing an app only prints its name. Esc closes the box,
# a click on the desktop brings it back.
set -euo pipefail
APP="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$APP/../.." && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"
export PATH="$HOME/.cargo/bin:$PATH"

light=no
shot=""
for word in "$@"; do
  case "$word" in
    light) light=yes ;;
    --shot=*) shot="$(realpath -m "${word#--shot=}")" ;;
    *) echo "usage: preview.sh [light] [--shot=<file>]" >&2; exit 2 ;;
  esac
done

(cd "$APP" && cargo build --release --offline -q)
list="$(cargo metadata --manifest-path "$APP/Cargo.toml" --offline --no-deps --format-version 1 |
  python3 -I -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/release/umfa-apps"

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
cp "$REPO/scripts/PreviewPanel.qml" "$TMP/"
cp -r "$REPO/overlay/usr/share/plasma/plasmoids" "$TMP/"
if [[ -x /usr/lib/qt6/bin/qsb ]]; then
  for f in "$TMP"/plasmoids/*/contents/shaders/*.frag; do /usr/lib/qt6/bin/qsb --glsl "100 es,120,150" -o "$f.qsb" "$f"; done
else
  echo "For the real glass in this preview: sudo apt install qt6-shader-baker"
fi

"$list" list | python3 -I -c '
import glob, json, os, subprocess, sys
repo, out, light, shot = sys.argv[1:]
apps = json.load(sys.stdin)["apps"]
home = os.path.expanduser("~")
ours = f"{repo}/overlay/usr/share/icons/" + ("Umfa-light" if light == "yes" else "Umfa") + "/scalable/apps"
roots = ["/usr/share/icons", f"{home}/.local/share/icons", "/var/lib/flatpak/exports/share/icons", f"{home}/.local/share/flatpak/exports/share/icons"]
def icon(name):
    if name.startswith("/"):
        return name if os.path.isfile(name) else ""
    places = [f"{ours}/{name}.svg"]
    for theme in ("hicolor", "Yaru", "breeze", "Adwaita"):
        for size in ("scalable", "256x256", "128x128", "64x64", "48x48@2x", "48x48"):
            places += [f"{r}/{theme}/{size}/apps/{name}.{e}" for r in roots for e in ("svg", "png")]
    places += [f"/usr/share/pixmaps/{name}{e}" for e in ("", ".svg", ".png", ".xpm")]
    places += glob.glob(f"/var/lib/flatpak/appstream/*/*/active/icons/128x128/{glob.escape(name)}.png")
    for place in places:
        if os.path.isfile(place):
            return place
    found = sorted(glob.glob(f"/usr/share/icons/*/*/*/{glob.escape(name)}.*"))
    return found[0] if found else ""
for a in apps:
    path = icon(a["icon"])
    a["icon"] = "file://" + path if path else ""
def pinned_icon(name, size):
    # As on the image, where these two are padded to the size of the Umfa icons
    p = icon(name)
    if not p:
        return ""
    if p.endswith(".png"):
        subprocess.run([f"{repo}/scripts/pad-icon.sh", p, str(size), f"{out}/{name}.svg"], check=True)
        p = f"{out}/{name}.svg"
    return "file://" + p
dark = "false" if light == "yes" else "true"
wall = f"file://{repo}/overlay/usr/share/wallpapers/Umfa/contents/images/2000x1333.jpg"
pinned = json.dumps([pinned_icon("firefox", 88), pinned_icon("org.onlyoffice.desktopeditors", 80)])
open(out + "/preview.qml", "w").write(f"""
import QtQuick
import QtQuick.Window
import "plasmoids/org.umfa.apps/contents/ui"
import "plasmoids/org.umfa.deckglass/contents/ui"
import "plasmoids/org.umfa.quick/contents/ui"

Window {{
    visible: true; width: 1366; height: 768; title: "Umfa apps preview"
    Item {{
        id: screen
        width: 1366; height: 768
        Image {{ anchors.fill: parent; fillMode: Image.PreserveAspectCrop; source: "{wall}" }}
        MouseArea {{ anchors.fill: parent; onClicked: {{ box.visible = true; view.reset() }} }}
        Item {{
            id: box
            width: view.width; height: view.height
            x: Math.round((parent.width - width) / 2); y: deck.y - height - 10
            DeckGlass {{ id: glass; anchors.fill: parent; wallpaper: "{wall}"; screenSize: Qt.size(1366, 768); origin: Qt.point(box.x, box.y); corner: 14; frost: 14; thicken: 0.24; light: !{dark} }}
            Rectangle {{ anchors.fill: parent; visible: !glass.active; radius: 14; color: {dark} ? "#F0121419" : "#F2F4F5F8" }}
            MouseArea {{ anchors.fill: parent }}
            AppsView {{
                id: view
                width: implicitWidth; height: implicitHeight
                dark: {dark}
                apps: {json.dumps(apps)}
                picture: Component {{
                    Item {{
                        property string name
                        Image {{ anchors.fill: parent; source: parent.name; sourceSize: Qt.size(88, 88); fillMode: Image.PreserveAspectFit }}
                        Rectangle {{ anchors.fill: parent; radius: 10; visible: parent.name === ""; color: "#40808080" }}
                    }}
                }}
                onOpen: app => console.log("would open", app.name)
                onHelp: app => console.log("would ask Help about", app.name)
                onUninstall: app => console.log("would ask to uninstall", app.name)
                onDismissed: {{ box.visible = false; console.log("closed") }}
                Component.onCompleted: reset()
            }}
        }}
        PreviewPanel {{
            id: deck
            dark: {dark}
            anchors {{ horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 8 }}
            umfaIcons: "file://{repo}/overlay/usr/share/icons/Umfa/scalable/apps/"
            umfaIconsLight: "file://{repo}/overlay/usr/share/icons/Umfa-light/scalable/apps/"
            appIcons: {pinned}
            pane: Component {{ DeckGlass {{ wallpaper: "{wall}"; screenSize: Qt.size(1366, 768); origin: Qt.point(deck.x, deck.y); light: !{dark} }} }}
            button: Component {{ DeckStatus {{ ink: deck.ink; glance: ({{ wifi: {{ on: true, name: "Home" }}, battery: {{ percent: 70 }} }}) }} }}
            waterDrop: Component {{ WaterDrop {{ watch: deck; behind: deck.glazingItem; light: !{dark}; findIcons: () => deck.iconItems() }} }}
            windowWidth: parent.width
            windowHeight: parent.height
        }}
    }}
    Timer {{ interval: 2000; running: {json.dumps(bool(shot))}; onTriggered: screen.grabToImage(r => {{ r.saveToFile({json.dumps(shot)}); Qt.quit() }}) }}
}}
""")
print(len(apps), "apps,", sum(not a["icon"] for a in apps), "without an icon here")
' "$REPO" "$TMP" "$light" "$shot"

QT_FORCE_STDERR_LOGGING=1 "$QML" "$TMP/preview.qml" 2> >(grep -viE "atk|dbus" >&2) || true
