#!/usr/bin/env bash
# The last thing live-build runs inside the image (image/hooks/9000-umfa-check):
# every check runs before the build stops, so that one run names all that is
# wrong. Then the build's own files are taken out of the image
set -uo pipefail
bad=
fail() { echo "$*" >&2; bad=1; }
installed() { dpkg-query -W -f='${db:Status-Status}' "$1" 2>/dev/null | grep -qx installed; }

for p in plasma-desktop plasma-workspace kwin-wayland sddm calamares firefox flatpak plasma-firewall plasma-vault \
         kde-config-flatpak cryptsetup cryptsetup-initramfs restic memtest86+ umfa-desktop wine wine32:i386 \
         grub-efi-amd64-signed shim-signed live-boot live-config systemd-resolved; do
  installed "$p" || fail "Missing package: $p"
done
for p in snapd popularity-contest libreoffice-core wine-binfmt firefox-esr \
         konqueror keditbookmarks kwrite kfind kmenuedit khelpcenter kwalletmanager kcalc plasma-systemmonitor; do
  ! installed "$p" || fail "$p is installed"
done
flatpak info --system org.onlyoffice.desktopeditors >/dev/null || fail "ONLYOFFICE is not installed"
flatpak info --system org.mozilla.thunderbird >/dev/null || fail "Thunderbird is not installed"
grep -qx 'ID=umfa' /usr/lib/os-release || fail "The system does not call itself Umfa"
# The computer knows where its updates come from. Only an image made without an
# address (config.sh) may go without
if [[ -n "$(source /root/umfa/config.sh && echo "$UMFA_REPO_URL")" ]]; then
  installed umfa-keyring && [[ -s /etc/apt/sources.list.d/umfa.sources ]] || fail "The update source is missing"
else
  echo "No address: this image gets no updates for Umfa's own apps"
fi
apt-config dump | grep -q 'Origins-Pattern.*"site=packages.mozilla.org"' || fail "Firefox would not update by itself"
# Debian's and Plasma's updates go beside these, not over them
for f in /usr/lib/os-release /usr/share/plasma/shells/org.kde.plasma.desktop/contents/lockscreen/LockScreen.qml; do
  [[ "$(dpkg-divert --listpackage "$f")" == umfa-desktop ]] || fail "An update would replace Umfa's $f"
done
# The live session starts with the welcome screen, and the installer is ours
for f in /usr/lib/live/config/0086-umfa /usr/libexec/umfa-live-session /usr/libexec/umfa-install \
         /usr/libexec/umfa-welcome-session /usr/libexec/umfa-set-language; do
  [[ -x "$f" ]] || fail "$f is missing"
done
for p in kwin_wayland killall xhost calamares locale-gen; do
  command -v "$p" >/dev/null || fail "$p is missing; the welcome screen needs it"
done
grep -q '^Exec=' /usr/share/wayland-sessions/plasma.desktop || fail "Plasma's session file is missing"
grep -q '^Name=Install Umfa' /usr/share/applications/calamares-install-debian.desktop || fail "The installer is not named Umfa"
grep -q '^componentName: *debian' /etc/calamares/branding/debian/branding.desc &&
  grep -q 'productName: *Umfa' /etc/calamares/branding/debian/branding.desc || fail "The installer's pages are not Umfa's"
grep -q '^defaultFileSystemType: "btrfs"' /etc/calamares/modules/partition.conf || fail "The installer would not use Btrfs"
grep -q 'subvolume: /@snapshots' /etc/calamares/modules/mount.conf || fail "The installer makes no subvolume for Restore"
compgen -G '/usr/share/umfa/bios-grub/grub-pc_*.deb' >/dev/null || fail "No GRUB for computers without UEFI"

# Every program of Umfa's is there and finds its libraries
for p in welcome first-run search quick weather winhelper store store-repo uninstall settings settings-dns settings-disk \
         monitor calculator apps restore restore-helper backup backup-daily widgets quicklook videos metadata documents \
         photos help help-helper help-watch bring; do
  [[ -x "/usr/bin/umfa-$p" ]] || { fail "umfa-$p is missing"; continue; }
  ! ldd "/usr/bin/umfa-$p" | grep -q 'not found' || fail "umfa-$p is missing libraries"
done
# Programs that the Store and Help run
for p in appstreamcli curl pkexec wpctl pw-dump pw-play pw-record nmcli rfkill ping snapper dolphin xdg-open xdg-user-dir \
         bluetoothctl lpstat lp cancel cupsenable cupsaccept udisksctl lsblk kscreen-doctor kcmshell6 modprobe \
         ffprobe xdg-mime isenkram-lookup flatpak busctl fwupdmgr kdialog kioclient kreadconfig6 update-grub \
         update-initramfs blkid; do
  command -v "$p" >/dev/null || fail "$p is missing"
done
for f in /etc/systemd/user/timers.target.wants/umfa-backup.timer /etc/systemd/user/timers.target.wants/umfa-help-watch.timer \
         /etc/systemd/system/multi-user.target.wants/umfa-restore-setup.service \
         /etc/systemd/system/multi-user.target.wants/umfa-deck-menus.service \
         /etc/systemd/system/paths.target.wants/umfa-deck-menus.path; do
  [[ -L "$f" ]] || fail "Not switched on: $f"
done
[[ "$(readlink /etc/systemd/system/fwupd-refresh.timer)" == /dev/null ]] || fail "Firmware news would be fetched unasked"
[[ -s /usr/share/umfa/cities.tsv ]] || fail "The weather widget's list of cities is missing"
for pair in application/x-msi=winhelper video/mp4=videos application/pdf=documents image/jpeg=photos; do
  grep -qx "${pair%=*}=org.umfa.${pair#*=}.desktop" /etc/xdg/mimeapps.list || fail "${pair%=*} does not open in umfa-${pair#*=}"
done
for id in org.kde.dolphin firefox org.onlyoffice.desktopeditors org.umfa.store org.umfa.settings; do
  grep -qs '^Exec=umfa-help --about=apps:' "/var/lib/umfa/deck/applications/$id.desktop" || fail "$id on the deck offers no help"
done
[[ -x /etc/grub.d/15_umfa_restore ]] || fail "The boot menu has no earlier days"
# The startup image: the splash, and what Restore needs on an installed system
initrd="$(ls /boot/initrd.img-* | sort -V | tail -1)"
lsinitramfs "$initrd" > /tmp/initrd.list
for f in scripts/local-bottom/umfa-restore bin/umfa-restore-helper bin/btrfs bin/blkid \
         usr/share/plymouth/themes/umfa/umfa.plymouth plymouth/script.so scripts/live; do
  grep -q "$f\$" /tmp/initrd.list || fail "The startup image lacks $f"
done
rm /tmp/initrd.list
compgen -G '/var/lib/flatpak/appstream/flathub/*/active/appstream.xml' >/dev/null ||
  fail "Flathub's list of apps is missing; the Store would be empty"
compgen -G '/usr/share/applications/kcm_*.desktop' >/dev/null || fail "No settings pages for search"

[[ -z "$bad" ]] || { echo "The image is not as it should be: see above" >&2; exit 1; }

# The build's own files, and what must be each computer's own: private Wi-Fi
# addresses are made from NetworkManager's secret
rm -rf /root/umfa
rm -f /var/lib/NetworkManager/secret_key
truncate -s 0 /etc/machine-id
apt-get clean
echo "The image is as it should be"
