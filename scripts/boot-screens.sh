#!/bin/sh
# Runs inside the booted image, as root, from the disk boot-test.py adds with --diagnose.
# The live system logs in by itself and is never locked, so the login and lock screens are
# opened here in their test modes, one after the other, for boot-test.py to picture, and then
# Documents with a PDF. Also reports what of them, and of Restore, ended up in the image.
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
        systemd-run --user --wait --collect --unit="umfa-$name" --property=RuntimeMaxSec=60 \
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
echo UMFA-SCREENS-DONE
