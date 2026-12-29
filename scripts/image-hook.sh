#!/usr/bin/env bash
# What the image needs beyond its packages. live-build runs it inside the image
# (image/hooks/0500-umfa.hook.chroot), with the project's files in /root/umfa.
set -euo pipefail
cd "$(dirname "$0")/.."
source config.sh
export DEBIAN_FRONTEND=noninteractive

# Before any package is added: apt must not bring snaps in. The rest of the
# overlay arrives with the umfa-desktop package below
install -D -m 0644 -t /etc/apt/preferences.d overlay/etc/apt/preferences.d/00-umfa-no-snap.pref

echo "==> 32-bit Windows programs"
# Debian's Wine runs them only with its 32-bit half
dpkg --add-architecture i386
apt-get update
apt-get install -y wine32:i386

echo "==> Firefox (Mozilla's own repository: Debian ships only the long-support one)"
install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://packages.mozilla.org/apt/repo-signing-key.gpg -o /etc/apt/keyrings/packages.mozilla.org.asc
echo "Mozilla signing key fingerprint (compare with https://support.mozilla.org/kb/install-firefox-linux before release):"
gpg -n -q --import --import-options import-show /etc/apt/keyrings/packages.mozilla.org.asc || true
echo "deb [signed-by=/etc/apt/keyrings/packages.mozilla.org.asc] https://packages.mozilla.org/apt mozilla main" \
  > /etc/apt/sources.list.d/mozilla.list
# Only the browser itself is preferred: with everything preferred, apt would
# swap Debian's packages for Mozilla's older ones of the same name
cat > /etc/apt/preferences.d/mozilla <<'PIN'
Package: firefox firefox-l10n-*
Pin: origin packages.mozilla.org
Pin-Priority: 1000
PIN
# With automatic updates on, Firefox's fixes install by themselves too: the
# updater takes only Debian's security fixes unless told of others
printf 'Unattended-Upgrade::Origins-Pattern { "site=packages.mozilla.org"; };\n' > /etc/apt/apt.conf.d/53umfa-firefox
apt-get update
apt-get install -y firefox
# The desktop's packages bring Debian's long-support Firefox along: one is enough
apt-get purge -y firefox-esr
# Policies (zero telemetry) come from overlay/etc/firefox/policies/policies.json

echo "==> Zero telemetry"
# Firmware news is fetched only when the person asks, on Help's Health page
systemctl mask fwupd-refresh.timer

echo "==> Flathub"
flatpak remote-add --system --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo

echo "==> ONLYOFFICE (Flatpak, so it updates through the Software Store)"
flatpak install --system --noninteractive -y flathub org.onlyoffice.desktopeditors

echo "==> Thunderbird (Flatpak, as ONLYOFFICE)"
flatpak install --system --noninteractive -y flathub org.mozilla.thunderbird

# Store apps run shut in: they may read the GTK style, for Umfa's three buttons
flatpak override --system --filesystem=xdg-config/gtk-3.0:ro --filesystem=xdg-config/gtk-4.0:ro

# The Store reads this list and does not fetch it itself
flatpak update --system --noninteractive --appstream flathub

echo "==> Umfa"
# Another package's file under ours would stop the install: name every one at once
taken="$(dpkg-deb --fsys-tarfile pkg/umfa-desktop_*.deb | tar -t | grep -v '/$' | sed 's#^\.##' |
  xargs -r -d '\n' dpkg-query -S 2>/dev/null | grep -v '^umfa-desktop:' || true)"
[[ -z "$taken" ]] || { printf 'umfa-desktop carries files of other packages:\n%s\n' "$taken" >&2; exit 1; }
# Its setup puts in what takes another package's place: names, lock screen,
# defaults, and switches the services on
# Nobody is there to answer about a settings file that is already present: ours
# umfa-keyring is there too, once there are keys and an address for updates
apt-get install -y -o Dpkg::Options::=--force-confnew ./pkg/*.deb

# What systemd-resolved's setup put aside: the build machine's own DNS servers
rm -f /etc/.resolv.conf.systemd-resolved.bak

echo "==> Extras the desktop brings along"
# Second browsers, editors and tools a person here does not need. Debian only
# recommends them, so nothing else goes with them (scripts/image-check.sh)
apt-get purge -y konqueror keditbookmarks kwrite kfind kmenuedit khelpcenter kwalletmanager kcalc plasma-systemmonitor

echo "==> Installer and live session"
./scripts/rebrand.sh

echo "==> Btrfs install"
./scripts/installer-btrfs.sh

echo "==> Firewall"
# Its rules cannot be loaded while the image is built: on from the first start
sed -i 's/^ENABLED=.*/ENABLED=yes/' /etc/ufw/ufw.conf
systemctl enable ufw.service

# A computer that starts without UEFI gets another GRUB, which the installer
# must be able to put on without the network
mkdir -p /usr/share/umfa/bios-grub
(cd /usr/share/umfa/bios-grub && apt-get download grub-pc)

echo "Confirm the Mozilla signing-key fingerprint printed above matches Mozilla's published one."
