#!/bin/sh
# Runs inside the booted image, as root, from the disk boot-test.py adds with --diagnose.
# The live system logs in by itself and is never locked, so the login and lock screens are
# opened here in their test modes, one after the other, for boot-test.py to picture, and then
# Documents with a PDF, Photos, Dolphin,
# Bring my files with a made-up Windows drive on the USB stick, and Help with sound, microphone, internet, updates, a printer and a drive broken on purpose. Also reports what of them, and of Restore, ended up in the image.
exec > /dev/ttyS0 2>&1
user=$(loginctl list-users --no-legend | awk '$2 != "root" { print $2; exit }')
uid=$(id -u "$user")
shell=/usr/share/plasma/shells/org.kde.plasma.desktop/contents/lockscreen

echo "== SDDM"
ls /usr/bin/sddm*
grep -H . /etc/sddm.conf /etc/sddm.conf.d/*.conf
echo "== lock screen files"
dpkg-divert --list '*LockScreen*'
ls -l "$shell"
echo "== the installer's disk settings"
cat /etc/calamares/modules/partition.conf /etc/calamares/modules/mount.conf
echo "== Restore"
ls -l /usr/bin/umfa-restore*
systemctl is-enabled umfa-restore-setup.service
journalctl -b -o cat --no-pager -u umfa-restore-setup.service

# In the desktop's own environment, closed again after a minute
show() { # name program...
    name=$1
    shift
    echo "UMFA-SHOW $name"
    sudo -u "$user" XDG_RUNTIME_DIR="/run/user/$uid" DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$uid/bus" \
        systemd-run --user --wait --collect --unit="umfa-$name" --property=RuntimeMaxSec="${limit:-60}" \
        --setenv=QT_FORCE_STDERR_LOGGING=1 "$@"
    echo "== what the $name screen logged"
    journalctl -b -o cat --no-pager "_SYSTEMD_USER_UNIT=umfa-$name.service" | head -80
}

show login "$(command -v sddm-greeter-qt6 || command -v sddm-greeter)" --test-mode --theme /usr/share/sddm/themes/umfa
show lock "$(find /usr/lib -name kscreenlocker_greet -type f | head -1)" --testing
echo "== PDF files open in"
sudo -u "$user" XDG_CURRENT_DESKTOP=KDE xdg-mime query default application/pdf
install -m 0644 "$(dirname "$0")/sample.pdf" /tmp/sample.pdf
show documents /usr/bin/umfa-documents /tmp/sample.pdf
echo "== pictures open in"
sudo -u "$user" XDG_CURRENT_DESKTOP=KDE xdg-mime query default image/jpeg
# A few of the system's own wallpapers stand for someone's photos
install -d -m 0755 /tmp/photos
find /usr/share/backgrounds /usr/share/wallpapers -type f \( -name '*.jpg' -o -name '*.png' \) -size +200k 2>/dev/null |
    head -6 | { n=0; while read -r f; do n=$((n + 1)); install -m 0644 "$f" "/tmp/photos/$n.${f##*.}"; done; }
show photos /usr/bin/umfa-photos "/tmp/photos/$(ls /tmp/photos | head -1)"
echo "== Dolphin's settings"
ls -l /usr/share/kxmlgui5/dolphin
grep -H . /etc/xdg/dolphinrc
# A few made-up files, as Dolphin first shows someone's Documents
files="$(getent passwd "$user" | cut -d: -f6)/Documents"
sudo -u "$user" mkdir -p "$files/Bills" "$files/School"
sudo -u "$user" cp "$(dirname "$0")/sample.pdf" "$files/Electricity bill.pdf"
sudo -u "$user" sh -c 'echo "A letter" > "$1/Letter to the school.txt"' sh "$files"
show files /usr/bin/dolphin "$files"
as_user() {
    sudo -u "$user" XDG_RUNTIME_DIR="/run/user/$uid" DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$uid/bus" "$@"
}
home="$(getent passwd "$user" | cut -d: -f6)"

# Apps that draw their own title bar: a GTK window made for the test, then ONLYOFFICE
echo "== Buttons in GTK apps"
grep -H . "$home"/.config/gtk-[34].0/settings.ini
ls "$home/.config/gtk-3.0" "$home/.config/gtk-3.0/assets"
flatpak override --system --show
show gtk /usr/bin/python3 -I -c 'import gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gtk
window, bar = Gtk.Window(), Gtk.HeaderBar(show_close_button=True, title="A GTK app")
window.set_default_size(560, 300)
window.set_titlebar(bar)
window.show_all()
Gtk.main()'
limit=120
show office /usr/bin/flatpak run org.onlyoffice.desktopeditors
unset limit
grep -H . "$home/.var/app/org.onlyoffice.desktopeditors/config/onlyoffice/DesktopEditors.conf"
as_user flatpak kill org.onlyoffice.desktopeditors

# The title bar is in the pictures; this says which theme the desktop read
echo "== Title bar"
for key in library theme ButtonsOnRight BorderSize; do
    echo "$key: $(as_user env HOME="$home" kreadconfig6 --file kwinrc --group org.kde.kdecoration2 --key $key)"
done

# Bring my files: the USB stick stands for the drive of an old Windows computer.
# boot-test.py presses the screen's yellow button to look inside, then to copy
echo "== Bring my files"
stick=$(lsblk -dnpo NAME,TRAN | awk '$2 == "usb" { print $1; exit }')
windows=/tmp/windows
mkdir -p "$windows"
# The image's own Firefox, opened once: there is then a profile here that holds nothing
as_user env HOME="$home" timeout 40 firefox --headless about:blank
here=$(find "$home/.config/mozilla" "$home/.mozilla" -name places.sqlite 2>/dev/null | head -1)
echo "Firefox keeps its profile at: ${here:-not found}"
if mkfs.ntfs -Q -F -L Windows "$stick" && mount "$stick" "$windows"; then
    asha="$windows/Users/Asha"
    chrome="$asha/AppData/Local/Google/Chrome/User Data/Default"
    mkdir -p "$asha/Documents" "$asha/Pictures" "$chrome"
    cp "$(dirname "$0")/sample.pdf" "$asha/Documents/Tax return.pdf"
    echo "A made-up address" > "$asha/Documents/ঠিকানা.txt"
    cp /tmp/photos/* "$asha/Pictures/"
    echo '{"roots":{"bookmark_bar":{"type":"folder","name":"Bookmarks bar","children":[{"type":"url","name":"Bank","url":"https://example.org/"}]}}}' > "$chrome/Bookmarks"
    # A copy of the profile just made stands for Windows' own
    if [ -n "$here" ]; then
        theirs="$asha/AppData/Roaming/Mozilla/Firefox/Profiles/made.default-release"
        mkdir -p "$theirs"
        cp "$here"* "$theirs/"
    fi
    umount "$windows"
    udevadm settle
    limit=120
    show bring /usr/bin/umfa-bring
    limit=60
    echo "== what Bring my files brought"
    ls -l "$home/Documents" "$home/Pictures"
    [ -n "$here" ] && ls "$(dirname "$here")/before-bring"
    findmnt -n -o TARGET,FSTYPE,OPTIONS -S "$stick"
    umount "$stick"
else
    echo "no Windows drive could be made"
fi

# Break things, then expect Help to say so and to mend them
echo "== Help, as the computer is"
as_user umfa-help --report
as_user wpctl set-mute @DEFAULT_AUDIO_SINK@ 1
as_user wpctl set-mute @DEFAULT_AUDIO_SOURCE@ 1
as_user nmcli networking off
# A printer that is not there, paused
id -nG "$user"
lpadmin -p umfa-test -E -v socket://127.0.0.1:9 && cupsdisable umfa-test
# The USB stick, with something on it and not opened (boot-backup.sh formats it again after)
stick=$(lsblk -dnpo NAME,TRAN | awk '$2 == "usb" { print $1; exit }')
mkfs.vfat -I -n UMFATEST "$stick"
udevadm settle
# A package unpacked and never set up, as when the power goes during an update
mkdir -p /tmp/half/DEBIAN
printf 'Package: umfa-test-half\nVersion: 1\nArchitecture: all\nMaintainer: Umfa test <test@example.invalid>\nDescription: left half installed on purpose\n' > /tmp/half/DEBIAN/control
dpkg-deb -b /tmp/half /tmp/half.deb && dpkg --unpack /tmp/half.deb
echo "== what dpkg says is unfinished"
as_user dpkg --audit
echo "dpkg --audit ended with $?"
dpkg-query -W -f='${Package} ${Status}\n' umfa-test-half
echo "== Help, with six things broken"
# In the session's own environment, so that the screens can be asked about
as_user systemd-run --user --pipe --wait --collect --quiet umfa-help --report
show help /usr/bin/umfa-help
echo "== Help mends them"
as_user umfa-help --fix=sound --fix=microphone --fix=internet --fix=printer --fix=drives
/usr/bin/umfa-help-helper finish-update # what Help asks pkexec to run
echo "helper ended with $?"
as_user umfa-help --report
as_user wpctl get-volume @DEFAULT_AUDIO_SINK@
as_user nmcli networking
dpkg --audit
as_user nmcli networking on
as_user wpctl get-volume @DEFAULT_AUDIO_SOURCE@
lpstat -p umfa-test
lpadmin -x umfa-test
lsblk -o PATH,FSTYPE,LABEL,MOUNTPOINT "$stick"
as_user udisksctl unmount --no-user-interaction -b "$stick"
# Disk space: the Bin is ticked, the person's own file is not
sudo -u "$user" mkdir -p "$home/.local/share/Trash/files" "$home/Downloads"
sudo -u "$user" sh -c 'head -c 3000000 /dev/zero > "$1/.local/share/Trash/files/thrown"; head -c 3000000 /dev/zero > "$1/Downloads/setup.exe"' sh "$home"
echo "== Help empties the Bin"
as_user umfa-help --free=bin
ls -l "$home/.local/share/Trash/files" "$home/Downloads"
# Apps and speed: a damaged file and a whole one, an app with its program gone, a thing that starts by itself
sudo -u "$user" mkdir -p "$home/.config/autostart" "$home/.local/share/applications"
sudo -u "$user" sh -c 'head -c 50000 /dev/urandom > "$1/Documents/damaged.mp4"; ffmpeg -loglevel error -y -f lavfi -i sine=duration=1 "$1/Documents/tone.wav"
printf "[Desktop Entry]\nType=Application\nName=Umfa test app\nExec=/no/such/program\n" > "$1/.local/share/applications/umfa-test.desktop"
printf "[Desktop Entry]\nType=Application\nName=Umfa test start\nExec=true\n" > "$1/.config/autostart/umfa-test.desktop"' sh "$home"
help_says() { # <what to pick> <which check>
    as_user env HOME="$home" umfa-help "--pick=$1" |
        python3 -I -c 'import json,sys; v=json.load(sys.stdin)[sys.argv[1]]; print(sys.argv[1], "|", v["title"], "|", v.get("action") or "-")' "$2"
}
echo "== Help looks at files and apps"
help_says "media:$home/Documents/damaged.mp4" media
help_says "media:$home/Documents/tone.wav" media
help_says "apps:umfa-test" apps
help_says "apps:org.onlyoffice.desktopeditors" apps
help_says "slow:umfa-test.desktop" slow
grep Hidden "$home/.config/autostart/umfa-test.desktop"
rm "$home/.config/autostart/umfa-test.desktop" "$home/.local/share/applications/umfa-test.desktop" "$home/Documents/damaged.mp4" "$home/Documents/tone.wav"
isenkram-lookup
# Warnings before something breaks: a virtual machine has no disk health or battery
echo "== Help's daily check"
as_user env HOME="$home" umfa-help-watch; echo "daily check ended with $?"
systemctl --global is-enabled umfa-help-watch.timer
systemctl is-enabled fwupd-refresh.timer
as_user env HOME="$home" umfa-help --pick=health: |
    python3 -I -c 'import json,sys; v=json.load(sys.stdin)["health"]; print("health |", v["title"], "|", [(s[1], s[2]) for s in v["stops"]])'
# "Get help" on the deck: what Plasma reads, and whether a new app gets it by itself
echo "== The deck's menus"
systemctl is-active umfa-deck-menus.path
shell_pid="$(pidof -s plasmashell)"
tr '\0' '\n' < "/proc/$shell_pid/environ" | grep '^XDG_DATA_DIRS='
# The Bluetooth card cannot be seen here (no radio), but a part that failed to load says so
echo "== What Plasma complained of in Umfa's widgets"
journalctl -b -o cat --no-pager "_PID=$shell_pid" | grep 'org\.umfa' | head -30
echo "== The notification card's mover"
echo "loaded: $(as_user busctl --user call org.kde.KWin /Scripting org.kde.kwin.Scripting isScriptLoaded s umfa-notify)"
echo "the deck noted: $(grep -E '^(bellX|deckTop)=' "$home/.config/plasma-org.kde.plasma.desktop-appletsrc" | tr '\n' ' ')"
journalctl -b -o cat --no-pager | grep -E 'umfa-notify' | head -20
echo "== Names in the menu"
for entry in org.kde.dolphin org.kde.konsole org.kde.discover org.kde.partitionmanager kdesystemsettings org.kde.kpat; do
  echo "$entry: $(grep -m1 '^Name=' "/usr/share/applications/$entry.desktop")"
done
# Uninstall is expected for Firefox and ONLYOFFICE, not for Files
for entry in org.kde.dolphin firefox org.onlyoffice.desktopeditors; do grep -H '^Actions=' "/var/lib/umfa/deck/applications/$entry.desktop"; done
printf '[Desktop Entry]\nType=Application\nName=Umfa new app\nExec=true\n' > /usr/share/applications/umfa-new.desktop
sleep 8
echo "added: $(grep -c 'about=apps:umfa-new' /var/lib/umfa/deck/applications/umfa-new.desktop 2>/dev/null || echo 0) (1 expected)"
rm /usr/share/applications/umfa-new.desktop
sleep 8
echo "removed: $([ -e /var/lib/umfa/deck/applications/umfa-new.desktop ] && echo still there || echo gone)"

# Startup. From the stick, Help looks for an installed system; there is none yet
as_user env HOME="$home" umfa-help --pick=startup: |
    python3 -I -c 'import json,sys; v=json.load(sys.stdin)["startup"]; print("startup |", v["title"])'
# "Go back to an earlier day", on a real Btrfs disk made for the purpose
echo "== The boot menu's restore"
image=/root/umfa-btrfs.img at=/run/umfa-test
truncate -s 300M "$image" && mkfs.btrfs -q "$image" && mkdir -p "$at"
loop="$(losetup -f --show "$image")"
mount "$loop" "$at"
btrfs subvolume create "$at/@"
btrfs subvolume create "$at/@snapshots"
mkdir -p "$at/@/etc" "$at/@/usr" "$at/@snapshots/1"
echo today > "$at/@/etc/fstab"
btrfs subvolume create "$at/@snapshots/1/snapshot"
mkdir -p "$at/@snapshots/1/snapshot/etc" "$at/@snapshots/1/snapshot/usr"
echo "an earlier day" > "$at/@snapshots/1/snapshot/etc/fstab"
echo '<snapshot><type>single</type><num>1</num><date>2026-12-26 05:12:40</date><description>Saved by you</description></snapshot>' > "$at/@snapshots/1/info.xml"
umount "$at"
# As at a real start, the system is already mounted, read-only, when the list shows
mkdir -p /run/umfa-root && mount -o ro,subvol=@ "$loop" /run/umfa-root
printf '1\ny\n' | /usr/bin/umfa-restore-helper boot-menu "$loop"
ended=$?
echo "boot menu ended with $ended (10 means restored)"
umount /run/umfa-root
mount -o subvolid=5 "$loop" "$at"
now=$(cat "$at/@/etc/fstab") kept=$(cat "$at/@before-restore/etc/fstab")
echo "now: $now, kept: $kept"
if [ "$ended" = 10 ] && [ "$now" = "an earlier day" ] && [ "$kept" = today ]; then
    echo "RESTORE PASS"
else
    echo "RESTORE FAIL"
fi
umount "$at"
echo "== Help's repair refuses a disk with no system to repair"
/usr/bin/umfa-help-helper repair-startup; echo "repair ended with $? (1 means refused)"
losetup -d "$loop"; rm "$image"
echo UMFA-SCREENS-DONE
