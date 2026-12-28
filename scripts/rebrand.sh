#!/usr/bin/env bash
# What only the image needs: the installer, which Debian's calamares-settings-debian
# sets up. Everything that an installed computer keeps is in the umfa-desktop
# package (scripts/build-package.sh). Each change must find what it changes, so
# that a new Debian release is noticed.
# Set ROOT=/some/dir to work under that prefix (used for testing).
set -euo pipefail
cd "$(dirname "$0")/.."
source config.sh
ROOT="${ROOT:-}"
PNG=branding/png
SITE="https://example.invalid/umfa"

change() { # file pattern sed-expression
  grep -qE -- "$2" "$1" || { echo "rebrand: '$2' is not in $1" >&2; exit 1; }
  sed -i -E "$3" "$1"
}
key() { # file key value: a line "    key: value", indented as it was
  change "$1" "^[[:space:]]*$2:" "s|^([[:space:]]*$2:[[:space:]]*).*|\1$3|"
}

# ---- The installer's pages: names, links, logos and colours ----
C="$ROOT/etc/calamares/branding/debian"
desc="$C/branding.desc"
key "$desc" productName "$DISTRO_NAME"
key "$desc" shortProductName "$DISTRO_NAME"
key "$desc" version "$DISTRO_VERSION"
key "$desc" shortVersion "$DISTRO_VERSION"
key "$desc" versionedName "$DISTRO_NAME $DISTRO_VERSION"
key "$desc" shortVersionedName "$DISTRO_NAME $DISTRO_VERSION"
# bootloaderEntryName stays "Debian": Debian's signed GRUB, which Secure Boot
# needs, looks for its menu under that name
for k in productUrl supportUrl knownIssuesUrl releaseNotesUrl donateUrl; do key "$desc" "$k" "$SITE"; done
key "$desc" SidebarBackground '"#14161C"'
key "$desc" SidebarText '"#F1F3F6"'
key "$desc" SidebarTextCurrent '"#FFCC00"'
key "$desc" SidebarBackgroundCurrent '"#262A33"'
cp $PNG/logo.png "$C/debian-logo.png"
for f in "$C/welcome.png" "$C/slide1.png"; do cp $PNG/slide.png "$f"; done

# ---- The installer's name in the menu and on the desktop ----
entry="$ROOT/usr/share/applications/calamares-install-debian.desktop"
change "$entry" '^Name=' 's|^Name=.*|Name=Install Umfa|'
change "$entry" '^Comment=' 's|^Comment=.*|Comment=Install Umfa on this computer|'
change "$entry" '^Icon=' 's|^Icon=.*|Icon=/usr/share/pixmaps/umfa-logo.png|'
# Calamares' own entry would be a second one
own="$ROOT/usr/share/applications/calamares.desktop"
if [[ -f "$own" ]]; then echo "NoDisplay=true" >> "$own"; fi

# ---- What the installer does ----
# It takes itself off the installed computer, with the live system's packages
change "$ROOT/etc/calamares/modules/packages.conf" "^ +- 'live-boot'" "s|^( +)- 'live-boot'\$|\1- 'calamares'\n\1- 'live-boot'|"
# The installed computer takes updates from the areas the image was made of, and
# the two that hold what a person may choose to add (graphics card drivers)
change "$ROOT/usr/share/calamares/helpers/calamares-sources-final" ' main non-free-firmware$' \
  's| main non-free-firmware$| main contrib non-free non-free-firmware|'
# Without UEFI, GRUB comes from the image, not from the network
change "$ROOT/usr/share/calamares/helpers/calamares-bootloader-config" 'apt-get -y install grub-pc' \
  's|apt-get -y install grub-pc|apt-get -y install /usr/share/umfa/bios-grub/*.deb|'
echo "Installer branded"
