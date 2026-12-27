#!/usr/bin/env bash
# Remaster the Kubuntu ISO into an Umfa ISO. Needs root. Written for CI (Ubuntu runner).
# Usage: sudo WORK=/path/with/30G ./scripts/build-iso.sh
set -euo pipefail
cd "$(dirname "$0")/.."
REPO="$PWD"
source config.sh

[[ $EUID -eq 0 ]] || { echo "Run as root." >&2; exit 1; }
WORK="${WORK:-$REPO/build}"
OUT="${OUT:-$REPO/build/out}"
ROOTFS="$WORK/rootfs"
ISO="$REPO/cache/$(basename "$BASE_ISO_URL")"
NEW_ISO="$OUT/${DISTRO_ID}-${DISTRO_VERSION}-amd64.iso"
mkdir -p "$WORK" "$OUT"

# Remove CD sources from one apt file (.sources files hold blank-line separated blocks)
drop_cdrom_source() {
  if [[ "$1" == *.sources ]]; then
    awk 'BEGIN { RS = ""; ORS = "\n\n" } !/URIs:[^\n]*cdrom/' "$1" > "$1.tmp"
  else
    sed -E '/^[[:space:]]*deb(-src)?[[:space:]].*(file:\/*cdrom|cdrom:)/d' "$1" > "$1.tmp"
  fi
  cat "$1.tmp" > "$1" && rm "$1.tmp"
}
step() { echo; echo "==> $*"; df -h "$WORK" | tail -1; }

cleanup() {
  for m in dev/pts dev proc sys run; do
    mountpoint -q "$ROOTFS/$m" && umount -lR "$ROOTFS/$m" || true
  done
}
trap cleanup EXIT

for f in overlay/usr/share/plasma/plasmoids/*/contents/shaders/*.frag; do
  [[ -s "$f.qsb" ]] || { echo "Compile $f first (see .github/workflows/build-iso.yml)" >&2; exit 1; }
done

step "Fetch and verify the base ISO"
./scripts/fetch-base.sh

step "Extract the root filesystem"
xorriso -osirrox on -indev "$ISO" \
  -extract /casper/filesystem.squashfs "$WORK/base.squashfs" \
  -extract /md5sum.txt "$WORK/md5sum.txt"
chmod u+w "$WORK/md5sum.txt"
unsquashfs -d "$ROOTFS" "$WORK/base.squashfs"
rm "$WORK/base.squashfs"

step "Prepare the chroot"
mount -t proc proc "$ROOTFS/proc"
mount -t sysfs sys "$ROOTFS/sys"
mount --bind /dev "$ROOTFS/dev"
mount --make-private "$ROOTFS/dev"
mount --bind /dev/pts "$ROOTFS/dev/pts"
mount --make-private "$ROOTFS/dev/pts"
mount -t tmpfs tmpfs "$ROOTFS/run"
# DNS inside the chroot; the original (usually a symlink) is restored afterwards
mv "$ROOTFS/etc/resolv.conf" "$WORK/resolv.conf.orig"
cp -L /etc/resolv.conf "$ROOTFS/etc/resolv.conf"
# Do not start services while installing packages
printf '#!/bin/sh\nexit 101\n' > "$ROOTFS/usr/sbin/policy-rc.d"
chmod +x "$ROOTFS/usr/sbin/policy-rc.d"
mkdir -p "$ROOTFS/root/umfa"
cp -a config.sh branding overlay packages scripts "$ROOTFS/root/umfa/"
WELCOME="$REPO/apps/umfa-welcome/target/release/umfa-welcome"
[[ -x "$WELCOME" ]] || { echo "Build apps/umfa-welcome first: $WELCOME is missing" >&2; exit 1; }
install -D -m 0755 "$WELCOME" "$ROOTFS/root/umfa/bin/umfa-welcome"
FIRSTRUN="$REPO/apps/umfa-first-run/target/release/umfa-first-run"
[[ -x "$FIRSTRUN" ]] || { echo "Build apps/umfa-first-run first: $FIRSTRUN is missing" >&2; exit 1; }
install -D -m 0755 "$FIRSTRUN" "$ROOTFS/root/umfa/bin/umfa-first-run"
SEARCH="$REPO/apps/umfa-search/target/release/umfa-search"
[[ -x "$SEARCH" ]] || { echo "Build apps/umfa-search first: $SEARCH is missing" >&2; exit 1; }
install -D -m 0755 "$SEARCH" "$ROOTFS/root/umfa/bin/umfa-search"
QUICK="$REPO/apps/umfa-quick/target/release/umfa-quick"
[[ -x "$QUICK" ]] || { echo "Build apps/umfa-quick first: $QUICK is missing" >&2; exit 1; }
install -D -m 0755 "$QUICK" "$ROOTFS/root/umfa/bin/umfa-quick"
WEATHER="$REPO/apps/umfa-weather/target/release/umfa-weather"
[[ -x "$WEATHER" ]] || { echo "Build apps/umfa-weather first: $WEATHER is missing" >&2; exit 1; }
install -D -m 0755 "$WEATHER" "$ROOTFS/root/umfa/bin/umfa-weather"
WINHELPER="$REPO/apps/umfa-winhelper/target/release/umfa-winhelper"
[[ -x "$WINHELPER" ]] || { echo "Build apps/umfa-winhelper first: $WINHELPER is missing" >&2; exit 1; }
install -D -m 0755 "$WINHELPER" "$ROOTFS/root/umfa/bin/umfa-winhelper"
cp -a apps/umfa-winhelper/data "$ROOTFS/root/umfa/winhelper-data"
cp -a apps/umfa-settings/data "$ROOTFS/root/umfa/settings-data"
cp -a apps/umfa-quicklook/data "$ROOTFS/root/umfa/quicklook-data"
cp -a apps/umfa-videos/data "$ROOTFS/root/umfa/videos-data"
cp -a apps/umfa-documents/data "$ROOTFS/root/umfa/documents-data"
cp -a apps/umfa-photos/data "$ROOTFS/root/umfa/photos-data"
cp -a apps/umfa-help/data "$ROOTFS/root/umfa/help-data"
cp -a apps/umfa-metadata/data "$ROOTFS/root/umfa/metadata-data"
# umfa-store-repo is the Store's helper that runs as administrator; the Store looks for it beside itself
for pair in store:umfa-store store:umfa-store-repo store:umfa-uninstall settings:umfa-settings settings:umfa-settings-dns settings:umfa-settings-disk monitor:umfa-monitor calculator:umfa-calculator apps:umfa-apps restore:umfa-restore restore:umfa-restore-helper backup:umfa-backup backup:umfa-backup-daily widgets:umfa-widgets quicklook:umfa-quicklook videos:umfa-videos metadata:umfa-metadata documents:umfa-documents photos:umfa-photos help:umfa-help help:umfa-help-helper help:umfa-help-watch; do
  app="${pair%:*}" program="${pair#*:}"
  built="$REPO/apps/umfa-$app/target/release/$program"
  [[ -x "$built" ]] || { echo "Build apps/umfa-$app first: $built is missing" >&2; exit 1; }
  install -D -m 0755 "$built" "$ROOTFS/root/umfa/bin/$program"
done
cp -a apps/umfa-first-run/assets "$ROOTFS/root/umfa/first-run-assets"

# The live image lists its own CD (file:/cdrom) as a package source. That path does not
# exist here, so take it out for the build and put the original files back afterwards.
mkdir -p "$WORK/apt-orig"
for f in "$ROOTFS"/etc/apt/sources.list "$ROOTFS"/etc/apt/sources.list.d/*; do
  [[ -f "$f" ]] && grep -q cdrom "$f" || continue
  rel="${f#"$ROOTFS"/etc/apt/}"
  mkdir -p "$WORK/apt-orig/$(dirname "$rel")"
  cp -a "$f" "$WORK/apt-orig/$rel"
  drop_cdrom_source "$f"
done

step "Customize"
chroot "$ROOTFS" /usr/bin/env -i HOME=/root PATH=/usr/sbin:/usr/bin:/sbin:/bin \
  SKIP_RESTRICTED="${SKIP_RESTRICTED:-1}" /bin/bash /root/umfa/scripts/customize-chroot.sh

step "Check the result"
installed() { chroot "$ROOTFS" dpkg-query -W -f='${db:Status-Status}' "$1" 2>/dev/null | grep -qx installed; }
for p in plasma-desktop calamares firefox flatpak plasma-firewall plasma-vault kde-config-flatpak cryptsetup cryptsetup-initramfs restic memtest86+; do
  installed "$p" || { echo "Missing package: $p" >&2; exit 1; }
done
chroot "$ROOTFS" flatpak info --system org.onlyoffice.desktopeditors >/dev/null ||
  { echo "ONLYOFFICE is not installed" >&2; exit 1; }
chroot "$ROOTFS" flatpak info --system org.mozilla.thunderbird >/dev/null ||
  { echo "Thunderbird is not installed" >&2; exit 1; }
! installed libreoffice-core || { echo "LibreOffice is still installed" >&2; exit 1; }
grep -q umfa-welcome-session "$ROOTFS/usr/libexec/start-kubuntu-live-env" ||
  { echo "The live session does not start the Umfa welcome screen" >&2; exit 1; }
chroot "$ROOTFS" ldd /usr/bin/umfa-welcome | grep 'not found' && { echo "umfa-welcome is missing libraries" >&2; exit 1; }
chroot "$ROOTFS" ldd /usr/bin/umfa-first-run | grep 'not found' && { echo "umfa-first-run is missing libraries" >&2; exit 1; }
chroot "$ROOTFS" ldd /usr/bin/umfa-search | grep 'not found' && { echo "umfa-search is missing libraries" >&2; exit 1; }
# Quick Settings' widget is no use without its program
[[ -x "$ROOTFS/usr/bin/umfa-quick" ]] || { echo "umfa-quick is missing" >&2; exit 1; }
# Backup's daily run, and its timer switched on for every person
[[ -x "$ROOTFS/usr/bin/umfa-backup-daily" && -L "$ROOTFS/etc/systemd/user/timers.target.wants/umfa-backup.timer" ]] ||
  { echo "Backup's daily run is not set up" >&2; exit 1; }
[[ -L "$ROOTFS/etc/systemd/user/timers.target.wants/umfa-help-watch.timer" ]] ||
  { echo "Help's daily check is not set up" >&2; exit 1; }
[[ "$(readlink "$ROOTFS/etc/systemd/system/fwupd-refresh.timer")" == /dev/null ]] ||
  { echo "Firmware news would be fetched without being asked for" >&2; exit 1; }
# Likewise the weather widget, which fetches with curl
[[ -x "$ROOTFS/usr/bin/umfa-weather" ]] || { echo "umfa-weather is missing" >&2; exit 1; }
[[ -s "$ROOTFS/usr/share/umfa/cities.tsv" ]] || { echo "The weather widget's list of cities is missing" >&2; exit 1; }
# A .exe or .msi opens in our helper, which needs Wine. wine-binfmt would run some without asking
[[ -x "$ROOTFS/usr/bin/umfa-winhelper" ]] || { echo "umfa-winhelper is missing" >&2; exit 1; }
chroot "$ROOTFS" ldd /usr/bin/umfa-winhelper | grep 'not found' && { echo "umfa-winhelper is missing libraries" >&2; exit 1; }
installed wine || { echo "Missing package: wine" >&2; exit 1; }
! installed wine-binfmt || { echo "wine-binfmt is installed" >&2; exit 1; }
grep -qx 'application/x-msi=org.umfa.winhelper.desktop' "$ROOTFS/etc/xdg/mimeapps.list" ||
  { echo "Windows files do not open in umfa-winhelper" >&2; exit 1; }
grep -qx 'video/mp4=org.umfa.videos.desktop' "$ROOTFS/etc/xdg/mimeapps.list" ||
  { echo "Films do not open in umfa-videos" >&2; exit 1; }
grep -qx 'application/pdf=org.umfa.documents.desktop' "$ROOTFS/etc/xdg/mimeapps.list" ||
  { echo "PDF files do not open in umfa-documents" >&2; exit 1; }
grep -qx 'image/jpeg=org.umfa.photos.desktop' "$ROOTFS/etc/xdg/mimeapps.list" ||
  { echo "Photos do not open in umfa-photos" >&2; exit 1; }
for p in umfa-store umfa-store-repo umfa-uninstall umfa-settings umfa-settings-dns umfa-settings-disk umfa-monitor umfa-calculator umfa-apps umfa-restore umfa-restore-helper umfa-widgets umfa-quicklook umfa-videos umfa-metadata umfa-documents umfa-photos umfa-help umfa-help-helper umfa-help-watch; do
  [[ -x "$ROOTFS/usr/bin/$p" ]] || { echo "$p is missing" >&2; exit 1; }
  chroot "$ROOTFS" ldd "/usr/bin/$p" | grep 'not found' && { echo "$p is missing libraries" >&2; exit 1; }
done
# Programs the Store runs, and the list of apps it shows
for p in appstreamcli curl pkexec; do
  [[ -x "$ROOTFS/usr/bin/$p" ]] || { echo "$p is missing; the Store needs it" >&2; exit 1; }
done
for p in wpctl pw-dump pw-play pw-record nmcli rfkill ping snapper dolphin xdg-open xdg-user-dir \
         bluetoothctl lpstat lp cancel cupsenable cupsaccept udisksctl lsblk kscreen-doctor kcmshell6 modprobe \
         ffprobe xdg-mime ubuntu-drivers flatpak busctl fwupdmgr; do
  [[ -x "$ROOTFS/usr/bin/$p" || -x "$ROOTFS/usr/sbin/$p" ]] || { echo "$p is missing; Help needs it" >&2; exit 1; }
done
[[ -x "$ROOTFS/usr/share/kio/servicemenus/umfa-help-media.desktop" ]] ||
  { echo "A right click on a video offers no help" >&2; exit 1; }
# "Get help" on the deck's icons
[[ -L "$ROOTFS/etc/systemd/system/multi-user.target.wants/umfa-deck-menus.service" && -L "$ROOTFS/etc/systemd/system/paths.target.wants/umfa-deck-menus.path" ]] ||
  { echo "The deck's menus would not be kept up" >&2; exit 1; }
for id in org.kde.dolphin firefox org.onlyoffice.desktopeditors org.umfa.store org.umfa.settings; do
  grep -qs '^Exec=umfa-help --about=apps:' "$ROOTFS/var/lib/umfa/deck/applications/$id.desktop" ||
    { echo "$id on the deck offers no help" >&2; exit 1; }
done
# Uninstall on a right click: the box that asks, and only where an app can go
[[ -x "$ROOTFS/usr/bin/kdialog" ]] || { echo "Uninstall could not ask first" >&2; exit 1; }
grep -qs '^Exec=umfa-uninstall /usr/share/applications/firefox.desktop' "$ROOTFS/var/lib/umfa/deck/applications/firefox.desktop" ||
  { echo "Firefox on the deck offers no Uninstall" >&2; exit 1; }
if grep -qs '^Exec=umfa-uninstall' "$ROOTFS"/var/lib/umfa/deck/applications/{org.kde.dolphin,org.umfa.settings,org.umfa.store}.desktop; then
  echo "The deck offers to uninstall what Umfa needs" >&2; exit 1
fi
# Startup: the boot menu's restore and memory test, and what Help repairs it with
[[ -x "$ROOTFS/etc/grub.d/15_umfa_restore" ]] || { echo "The boot menu has no earlier days" >&2; exit 1; }
[[ -e "$ROOTFS/boot/memtest86+x64.efi" ]] || { echo "The memory test is missing" >&2; exit 1; }
for p in usr/sbin/chroot usr/sbin/update-grub usr/sbin/update-initramfs usr/sbin/blkid usr/bin/lsblk usr/bin/mount usr/bin/umount; do
  [[ -e "$ROOTFS/$p" || -L "$ROOTFS/$p" ]] || { echo "/$p is missing; Help needs it" >&2; exit 1; }
done
# An installed system makes its own startup image; make one to see that ours goes in
kernel="$(ls "$ROOTFS/usr/lib/modules" | sort -V | tail -1)"
chroot "$ROOTFS" mkinitramfs -o /tmp/umfa-initrd "$kernel"
chroot "$ROOTFS" lsinitramfs /tmp/umfa-initrd > "$WORK/initrd.list"
rm "$ROOTFS/tmp/umfa-initrd"
for f in scripts/local-bottom/umfa-restore bin/umfa-restore-helper bin/btrfs bin/blkid; do
  grep -q "$f\$" "$WORK/initrd.list" || { echo "The startup image lacks $f" >&2; exit 1; }
done
compgen -G "$ROOTFS/var/lib/flatpak/appstream/flathub/*/active/appstream.xml" >/dev/null ||
  { echo "Flathub's list of apps is missing; the Store would be empty" >&2; exit 1; }
# What search relies on: KDE's launcher and one .desktop file per settings page
[[ -x "$ROOTFS/usr/bin/kioclient" ]] || { echo "kioclient is missing; search cannot start apps" >&2; exit 1; }
echo "Settings pages search can find: $(find "$ROOTFS/usr/share/applications" -name 'kcm_*.desktop' | wc -l)"
compgen -G "$ROOTFS/usr/share/applications/kcm_*.desktop" >/dev/null || { echo "No settings pages for search" >&2; exit 1; }
! installed snapd || { echo "snapd is still installed" >&2; exit 1; }
chroot "$ROOTFS" dpkg-query -W > "$OUT/packages.manifest"

# The home widget reads the chosen search engine through these
[[ -x "$ROOTFS/usr/bin/kreadconfig6" ]] || { echo "kreadconfig6 is missing" >&2; exit 1; }
compgen -G "$ROOTFS/usr/lib/*/qt6/qml/org/kde/plasma/plasma5support/qmldir" >/dev/null ||
  { echo "plasma5support is missing; the home widget would not load" >&2; exit 1; }

# Everything the overlay touches must belong to root
(cd overlay && find . -print) | while read -r p; do
  [[ -e "$ROOTFS/$p" ]] || continue
  [[ "$(stat -c %u "$ROOTFS/$p")" == 0 ]] || { echo "Not owned by root: /${p#./}" >&2; exit 1; }
done

# The live system boots from the ISO's own initrd, so the splash has to be added there too.
# The kernel accepts an extra cpio archive appended to it, whose files win.
step "Add the boot splash to the live initrd"
xorriso -osirrox on -indev "$ISO" \
  -extract /casper/initrd "$WORK/initrd" -extract /boot/grub/grub.cfg "$WORK/grub.cfg"
chmod u+w "$WORK/initrd" "$WORK/grub.cfg"
./scripts/initrd-splash.sh "$WORK/initrd" "$ROOTFS"
sed -i 's/Kubuntu/Umfa/g' "$WORK/grub.cfg"

step "Clean up the chroot"
cp -a "$WORK/apt-orig/." "$ROOTFS/etc/apt/"
chroot "$ROOTFS" apt-get clean
rm -rf "$ROOTFS/root/umfa" "$ROOTFS/usr/sbin/policy-rc.d" "$ROOTFS/var/lib/snapd" "$ROOTFS"/var/lib/apt/lists/*
rm -f "$ROOTFS/etc/resolv.conf"
mv "$WORK/resolv.conf.orig" "$ROOTFS/etc/resolv.conf"
truncate -s 0 "$ROOTFS/etc/machine-id"
# Private Wi-Fi addresses are made from this; each computer must make its own
rm -f "$ROOTFS/var/lib/NetworkManager/secret_key"
cleanup
# Never pack (or delete) host filesystems that are still mounted
! grep -q " $ROOTFS/" /proc/mounts || { echo "Something is still mounted under $ROOTFS" >&2; exit 1; }

step "Compress"
mksquashfs "$ROOTFS" "$WORK/filesystem.squashfs" -comp zstd -b 1M -noappend -no-progress
rm -rf --one-file-system "$ROOTFS"

step "Write the ISO"
for pair in "filesystem.squashfs casper/filesystem.squashfs" "initrd casper/initrd" "grub.cfg boot/grub/grub.cfg"; do
  read -r file path <<< "$pair"
  sum="$(md5sum "$WORK/$file" | cut -d' ' -f1)"
  sed -i "s#^[0-9a-f]\{32\}\(  \./${path}\)\$#${sum}\1#" "$WORK/md5sum.txt"
done
rm -f "$NEW_ISO"
xorriso -indev "$ISO" -outdev "$NEW_ISO" \
  -map "$WORK/filesystem.squashfs" /casper/filesystem.squashfs \
  -map "$WORK/md5sum.txt" /md5sum.txt \
  -map "$WORK/initrd" /casper/initrd \
  -map "$WORK/grub.cfg" /boot/grub/grub.cfg \
  -boot_image any replay
rm "$WORK/filesystem.squashfs"
(cd "$OUT" && sha256sum "$(basename "$NEW_ISO")" > SHA256SUMS)

step "Done: $NEW_ISO"
ls -lh "$OUT"
