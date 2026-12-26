#!/usr/bin/env bash
# Run INSIDE the image chroot (e.g. Cubic's terminal) from the copied project folder.
set -euo pipefail
cd "$(dirname "$0")/.."
source config.sh
export DEBIAN_FRONTEND=noninteractive

list() { grep -vE '^\s*(#|$)' "$1"; }

# Read the base codename before we replace os-release
codename="$(. /usr/lib/os-release && echo "${VERSION_CODENAME}")"

echo "==> Applying overlay"
# Calamares snippets are reference files, not installed as-is
# No -a: it would copy the builder's user as owner onto /, /etc and other system folders
rsync -rlt --exclude='*.snippet' --exclude='etc/calamares/modules/mount.conf' overlay/ /

echo "==> Removing snap"
apt-get purge -y snapd || true
rm -rf /var/cache/snapd

echo "==> Packages"
apt-get update
list packages/remove.list | xargs -r apt-get purge -y
# CI sets SKIP_RESTRICTED=1: codecs and Microsoft fonts have licence terms that a
# downloadable ISO should not accept or redistribute on the user's behalf.
if [[ "${SKIP_RESTRICTED:-0}" == 1 ]]; then
  list packages/add.list | grep -vx 'kubuntu-restricted-extras' | xargs -r apt-get install -y
else
  list packages/add.list | xargs -r apt-get install -y
fi
apt-get -y autoremove --purge

echo "==> Firefox (Mozilla's official apt repository, not Ubuntu's snap shim)"
install -d -m 0755 /etc/apt/keyrings
wget -q https://packages.mozilla.org/apt/repo-signing-key.gpg -O /etc/apt/keyrings/packages.mozilla.org.asc
echo "Mozilla signing key fingerprint (compare with https://support.mozilla.org/kb/install-firefox-linux before release):"
gpg -n -q --import --import-options import-show /etc/apt/keyrings/packages.mozilla.org.asc || true
echo "deb [signed-by=/etc/apt/keyrings/packages.mozilla.org.asc] https://packages.mozilla.org/apt mozilla main" \
  > /etc/apt/sources.list.d/mozilla.list
cat > /etc/apt/preferences.d/mozilla <<'PIN'
Package: *
Pin: origin packages.mozilla.org
Pin-Priority: 1000
PIN
apt-get update
apt-get install -y firefox
# Policies (zero telemetry) come from overlay/etc/firefox/policies/policies.json. VERIFY the path
# is read by the Mozilla deb (alternative: /usr/lib/firefox/distribution/policies.json).

echo "==> Zero telemetry"
# Stop Ubuntu Pro/ESM news in apt output (VERIFY on the image)
pro config set apt_news=false 2>/dev/null || true
systemctl disable motd-news.timer 2>/dev/null || true

echo "==> KDE and Dolphin defaults"
./scripts/apply-kde-defaults.sh

echo "==> Flathub"
flatpak remote-add --system --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo

echo "==> ONLYOFFICE (Flatpak, so it updates through the Software Store)"
flatpak install --system --noninteractive -y flathub org.onlyoffice.desktopeditors

echo "==> Thunderbird (Flatpak: Ubuntu's package is a snap shim)"
flatpak install --system --noninteractive -y flathub org.mozilla.thunderbird

# The Store reads this list and does not fetch it itself
flatpak update --system --noninteractive --appstream flathub

echo "==> Replace Kubuntu branding"
./scripts/rebrand.sh

echo "==> Firewall"
ufw --force enable || echo "ufw enable deferred to first boot"

echo "==> Branding"
sed -e "s/@VERSION@/${DISTRO_VERSION}/g" -e "s/@CODENAME@/${codename}/g" \
  branding/os-release.in > /usr/lib/os-release

cat <<'EOF'

Manual follow-ups (see README):
  * Merge overlay/etc/calamares/modules/mount.conf and partition.conf.snippet into the
    installer config on the ISO (VERIFY the Calamares version first).
  * Confirm the Mozilla signing-key fingerprint printed above matches Mozilla's published one.
  * Confirm Firefox picks up the telemetry policies (about:policies) and review docs/PRIVACY.md.
EOF
