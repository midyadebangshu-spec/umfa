#!/bin/sh
# Runs inside the booted image, as root, from the disk boot-test.py adds with --diagnose.
# Backup on a real system, with the virtual USB stick boot-test.py plugs in: the stick is
# formatted and chosen, the timer's own service backs up to it as the person, with no one
# to ask for a password, and what arrived is read back. Then a reminder and the screen are
# shown, for boot-test.py to picture.
exec > /dev/ttyS0 2>&1
user=$(loginctl list-users --no-legend | awk '$2 != "root" { print $2; exit }')
uid=$(id -u "$user")
home=$(getent passwd "$user" | cut -d: -f6)
config=$home/.config/umfa-backup
secret=boot-test-password
as_user() { sudo -u "$user" XDG_RUNTIME_DIR="/run/user/$uid" DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$uid/bus" "$@"; }
# Where the timer's service runs, so that what may be done there is what is tried
as_service() { as_user systemd-run --user --wait --collect --pipe --quiet --expand-environment=no sh -c "$1"; }
write() { as_user tee "$config/$1" >/dev/null; } # file, from what is piped in
mounted() { lsblk -dno MOUNTPOINT "$stick"; }

echo "== Backup in the image"
dpkg-query -W restic udisks2 exfatprogs
ls -l /usr/bin/umfa-backup*
echo "timer: $(as_user systemctl --user is-enabled umfa-backup.timer), $(as_user systemctl --user is-active umfa-backup.timer)"

stick=$(lsblk -dnpo NAME,TRAN | awk '$2 == "usb" { print $1; exit }')
echo "== the stick: $stick"
mkfs.exfat -L UMFASTICK "$stick" || mkfs.vfat -I -n UMFASTICK "$stick"
udevadm settle
lsblk -o PATH,TYPE,TRAN,RM,FSTYPE,LABEL,UUID,SIZE "$stick"
id=$(lsblk -dno UUID "$stick")
as_user mkdir -p "$config" "$home/Documents"
echo words | as_user tee "$home/Documents/letter.txt" >/dev/null
printf '{"drive":"%s","name":"UMFASTICK","protected":true,"daily":true}' "$id" | write settings.json
printf '%s' "$secret" | write password
# What choosing the drive in Backup does
as_service "udisksctl mount --no-user-interaction -b $stick &&
  RESTIC_PASSWORD=$secret restic --repo \"\$(lsblk -dno MOUNTPOINT $stick)/Umfa Backup\" init &&
  udisksctl unmount --no-user-interaction -b $stick"
echo "mounted before the run: '$(mounted)'"

echo "== the timer's service"
as_user systemctl --user start umfa-backup.service
as_user systemctl --user show umfa-backup.service -p Result -p ExecMainStatus
journalctl -b -o cat --no-pager _SYSTEMD_USER_UNIT=umfa-backup.service | tail -20
cat "$config/times.json"; echo
echo "mounted after the run (should be empty): '$(mounted)'"
if as_service "udisksctl mount --no-user-interaction -b $stick &&
  RESTIC_PASSWORD=$secret restic --repo \"\$(lsblk -dno MOUNTPOINT $stick)/Umfa Backup\" ls latest | grep Documents/letter.txt
  found=\$?; udisksctl unmount --no-user-interaction -b $stick; exit \$found"; then
    echo "BACKUP-OK"
else
    echo "BACKUP-FAILED"
fi

# A drive that is not there, chosen long ago
printf '{"drive":"not-plugged","name":"UMFASTICK","protected":false,"daily":true}' | write settings.json
printf '{"drive":"not-plugged","chosen":1}' | write times.json
as_user systemctl --user start umfa-backup.service
echo "UMFA-SHOW notice"
sleep 30

printf '{"drive":"%s","name":"UMFASTICK","protected":true,"daily":true}' "$id" | write settings.json
printf '{"drive":"%s"}' "$id" | write times.json
echo "UMFA-SHOW backup"
as_user systemd-run --user --wait --collect --unit=umfa-backup-window --property=RuntimeMaxSec=45 \
    --setenv=QT_FORCE_STDERR_LOGGING=1 /usr/bin/umfa-backup
echo "== what the Backup screen logged"
journalctl -b -o cat --no-pager _SYSTEMD_USER_UNIT=umfa-backup-window.service | head -40
echo UMFA-BACKUP-DONE
