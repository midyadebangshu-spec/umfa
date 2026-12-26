#!/usr/bin/env bash
# Show the login or lock screen on this PC, with a made-up system behind it.
# Usage: apps/umfa-lock/preview.sh [lock] [light] [plain] [--shot=<file>]
#
# Nothing real happens: the password is "umfa", and the buttons only print.
# Esc goes back to the list of users; close the window to leave.
set -euo pipefail
REPO="$(cd "$(dirname "$0")/../.." && pwd)"
QML="$(command -v qml6 || echo /usr/lib/qt6/bin/qml)"

lock=no
light=false
plain=no
shot=""
for word in "$@"; do
  case "$word" in
    lock) lock=yes ;;
    light) light=true ;;
    plain) plain=yes ;;
    --shot=*) shot="$(realpath -m "${word#--shot=}")" ;;
    *) echo "usage: preview.sh [lock] [light] [plain] [--shot=<file>]" >&2; exit 2 ;;
  esac
done

# The same layout as on the image, so that the screens find one another
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
SHARE="$TMP/share"
LOCKDIR="$SHARE/plasma/shells/org.kde.plasma.desktop/contents/lockscreen"
mkdir -p "$LOCKDIR" "$SHARE/plasma/plasmoids" "$SHARE/sddm/themes"
cp -r "$REPO/overlay/usr/share/sddm/themes/umfa" "$SHARE/sddm/themes/"
cp -r "$REPO/overlay/usr/share/plasma/plasmoids/org.umfa.home" "$SHARE/plasma/plasmoids/"
cp "$REPO/overlay/usr/share/umfa/lockscreen/"*.qml "$LOCKDIR/"
# On the image the user's colours decide; here the word "light" does
sed -i "s/light: colours.window.hslLightness > 0.5/light: $light/" "$LOCKDIR/LockScreen.qml"
if [[ -x /usr/lib/qt6/bin/qsb ]]; then
  for f in "$SHARE"/plasma/plasmoids/*/contents/shaders/*.frag; do /usr/lib/qt6/bin/qsb --glsl "100 es,120,150" -o "$f.qsb" "$f"; done
else
  echo "For the real glass in this preview: sudo apt install qt6-shader-baker"
fi
# Stand-ins for Plasma's own parts
printf 'import QtQuick\nQtObject { property bool canSwitchUser: true; function switchUser() { console.log("would switch user") } }\n' > "$LOCKDIR/UmfaSessions.qml"
printf 'import QtQuick\nQtObject { property bool locked: false }\n' > "$LOCKDIR/UmfaCapsLock.qml"
printf 'import QtQuick\nQtObject { property bool several: false; property string name: "" }\n' > "$LOCKDIR/UmfaKeyboard.qml"

WALL="file://$REPO/overlay/usr/share/wallpapers/Umfa/contents/images/2000x1333.jpg"
[[ $plain == yes ]] && WALL=""
FACE="file://$REPO/branding/png/avatar.png"

if [[ $lock == yes ]]; then
  cat > "$TMP/preview.qml" <<EOF
import QtQuick
import QtQuick.Window

Window {
    id: window
    visible: true; width: 1366; height: 768; title: "Umfa lock screen preview"
    property string kscreenlocker_userName: "Asha"
    property string kscreenlocker_userImage: ""
    // Behaves as kscreenlocker's does: a password counts only once it was asked for
    QtObject {
        id: authenticator
        property bool asking: false
        property bool hadPrompt: false
        property string prompt
        property string infoMessage
        property string errorMessage
        property string promptForSecret
        signal failed(int kind)
        signal succeeded()
        function startAuthenticating() { if (!asking) { asking = true; hadPrompt = true; promptForSecret = "Password: " } }
        function respond(password) {
            if (!asking) { console.log("ignored: not asked"); return }
            asking = false
            if (password === "umfa") { console.log("unlocked"); succeeded() } else { console.log("wrong password"); failed(0) }
        }
    }
    Image { id: wallpaper; anchors.fill: parent; fillMode: Image.PreserveAspectCrop; source: "$WALL"; visible: source != "" }
    Item {
        id: stage
        anchors.fill: parent
        Loader {
            anchors.fill: parent
            focus: true
            source: "share/plasma/shells/org.kde.plasma.desktop/contents/lockscreen/LockScreen.qml"
            onLoaded: { item.viewVisible = true; item.suspendToRamSupported = true }
        }
    }
    Timer { interval: 2500; running: "$shot" !== ""; onTriggered: window.contentItem.grabToImage(r => { r.saveToFile("$shot"); Qt.quit() }) }
}
EOF
else
  cat > "$TMP/preview.qml" <<EOF
import QtQuick
import QtQuick.Window

Window {
    id: window
    visible: true; width: 1366; height: 768; title: "Umfa login screen preview"
    ListModel {
        id: userModel
        property int lastIndex: 0
        ListElement { name: "asha"; realName: "Asha"; icon: ""; needsPassword: true }
        ListElement { name: "rahul"; realName: "Rahul"; icon: "$FACE"; needsPassword: true }
        ListElement { name: "guest"; realName: "Guest"; icon: ""; needsPassword: false }
    }
    ListModel {
        id: sessionModel
        property int lastIndex: 0
        ListElement { name: "Plasma" }
    }
    QtObject {
        id: keyboard
        property bool capsLock: false
        property int currentLayout: 0
        property var layouts: [{ shortName: "en" }, { shortName: "in" }]
    }
    QtObject { id: config; property string background: "$(echo "$WALL" | sed 's|^file://||')" }
    QtObject {
        id: sddm
        property bool canSuspend: false
        property bool canReboot: true
        property bool canPowerOff: true
        signal loginFailed()
        function login(user, password, session) {
            if (password === "umfa" || user === "guest") console.log("would log in", user)
            else { console.log("wrong password"); loginFailed() }
        }
        function suspend() { console.log("would sleep") }
        function reboot() { console.log("would restart") }
        function powerOff() { console.log("would shut down") }
    }
    Loader {
        anchors.fill: parent
        focus: true
        source: "share/sddm/themes/umfa/Main.qml"
    }
    Timer { interval: 2500; running: "$shot" !== ""; onTriggered: window.contentItem.grabToImage(r => { r.saveToFile("$shot"); Qt.quit() }) }
}
EOF
fi

QT_FORCE_STDERR_LOGGING=1 "$QML" "$TMP/preview.qml" 2> >(grep --line-buffered -viE "atk|dbus" >&2) || true
