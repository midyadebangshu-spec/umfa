#!/bin/sh
# Runs inside the booted image, as root, from the small disk boot-test.py adds with --diagnose.
# Reports on the deck to the serial port, which the boot test saves. It reads the desktop's log,
# then puts this disk's copy of the deck widgets in place (with extra notes), restarts the
# desktop and reads the log again, so a change can be tried without building a new image.
exec > /dev/ttyS0 2>&1
here=$(dirname "$0")
widget=/usr/share/plasma/plasmoids/org.umfa.deckglass/contents/ui
user=$(loginctl list-users --no-legend | awk '$2 != "root" { print $2; exit }')
uid=$(id -u "$user")
home=$(getent passwd "$user" | cut -d: -f6)
log() { journalctl -b -o cat --no-pager | grep -E "$1" | sed 's#file:///usr/share/plasma/plasmoids/##g'; }

echo "== versions"
dpkg-query -W plasma-desktop plasma-workspace qml6-module-org-kde-kirigami
echo "== Umfa lines in the log of the image as built"
log 'org\.umfa' | sort | uniq -c | sort -rn | head -60
echo "== the image's deck widget has fit(): $(grep -c 'function fit' "$widget/main.qml")"
ls -lR /usr/share/plasma/plasmoids/org.umfa.deckglass
echo "== widgets in the panel, as the desktop saved them"
grep -E '^\[Containments\]|^plugin=|^AppletOrder=' "$home/.config/plasma-org.kde.plasma.desktop-appletsrc"
echo "== logging rules"
cat /usr/share/qt6/qtlogging.ini /etc/xdg/QtProject/qtlogging.ini "$home/.config/QtProject/qtlogging.ini" 2>/dev/null
tr '\0' '\n' < "/proc/$(pgrep -xo plasmashell)/environ" | grep -E '^QT_|^QML'

cp "$here"/deckglass/*.qml "$widget"/
cp "$here"/quick/*.qml /usr/share/plasma/plasmoids/org.umfa.quick/contents/ui/
cp "$here"/layouts/*.js /usr/share/plasma/look-and-feel/org.umfa.dark/contents/layouts/
# The virtual machine has no Wi-Fi, Bluetooth or battery: stand-ins, to see them drawn
cat > /usr/bin/umfa-quick <<'SH'
#!/bin/sh
echo '{"wifi":{"on":true,"name":"Test"},"bluetooth":{"on":true,"connected":1},"battery":{"percent":70,"charging":false}}'
SH
python3 - "$widget/main.qml" <<'PY'
import sys
path = sys.argv[1]
text = open(path).read()
notes = '''        Component.onCompleted: console.warn("UMFADIAG loaded")
        function dump(item, depth) {
            console.warn("UMFADIAG tree " + "  ".repeat(depth) + String(item) + " " + Math.round(item.width) + "x" + Math.round(item.height)
                + (item.visible ? "" : " hidden") + (item.adjustMargin !== undefined ? " ADJUST" : "")
                + (item.roundToIconSize !== undefined ? " ICON round=" + item.roundToIconSize : "")
                + (item.imagePath !== undefined ? " SVG " + item.imagePath + " " + item.prefix + " opacity=" + item.opacity : ""))
            for (let i = 0; i < item.children.length; i++) dump(item.children[i], depth + 1)
        }
        Timer {
            interval: 8000
            running: true
            onTriggered: {
                console.warn("UMFADIAG backgrounds " + slot.backgrounds.length + " shown " + String(slot.shown) + " in " + (slot.shown ? String(slot.shown.parent) : "-"))
                try { slot.fit(slot.shown.parent); console.warn("UMFADIAG fit ran") } catch (e) { console.warn("UMFADIAG fit threw " + e + " at line " + e.lineNumber) }
                slot.dump(slot.Window.window.contentItem, 0)
            }
        }
'''
mark = '        // The wallpaper the desktop shows'
assert mark in text
text = text.replace(mark, notes + mark, 1)
top = '    id: root\n'
assert top in text
open(path, 'w').write(text.replace(top, top + '    Component.onCompleted: console.warn("UMFADIAG root loaded")\n', 1))
PY
rm -rf "$home/.cache/plasmashell/qmlcache"
as_user() { sudo -u "$user" XDG_RUNTIME_DIR="/run/user/$uid" DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$uid/bus" "$@"; }
echo "== restarting the desktop (service: $(as_user systemctl --user is-active plasma-plasmashell), process $(pgrep -x plasmashell | tr '\n' ' '))"
# The panel is made afresh, so that the layout in this checkout is what is tested
as_user systemctl --user stop plasma-plasmashell
rm -f "$home/.config/plasma-org.kde.plasma.desktop-appletsrc"
as_user systemctl --user start plasma-plasmashell
# A slow virtual machine takes a while to bring the panel back
for i in $(seq 1 24); do
    sleep 5
    log 'UMFADIAG (fit ran|fit threw)' | grep -q . && break
done
sleep 5
echo "== the tray, as the new panel saved it"
grep -E '^hiddenItems=' "$home/.config/plasma-org.kde.plasma.desktop-appletsrc"
echo "== restarted after $((i * 5)) s (service: $(as_user systemctl --user is-active plasma-plasmashell), process $(pgrep -x plasmashell | tr '\n' ' '))"

echo "== after restarting with the notes"
log 'UMFADIAG' | grep -v 'UMFADIAG tree'
echo "== other Umfa lines"
log 'org\.umfa' | grep -v UMFADIAG | sort | uniq -c | sort -rn | head -30
echo "== all the restarted desktop logged"
journalctl "_PID=$(pgrep -xn plasmashell)" -o cat --no-pager | grep -v 'grabToImage' | sed 's#file:///usr/share/plasma/plasmoids/##g' | head -200
echo "== the panel's tree"
log 'UMFADIAG tree' | sed 's/^.*UMFADIAG tree //' | head -700
echo UMFA-DONE
