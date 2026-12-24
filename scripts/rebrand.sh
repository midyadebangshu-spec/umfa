#!/usr/bin/env bash
# Replace Kubuntu branding with Umfa. Runs inside the image after all packages are installed.
# Note: a later update of Kubuntu's own packages can restore some of these files.
# Set ROOT=/some/dir to work under that prefix (used for testing).
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="${ROOT:-}"
PNG=branding/png
SITE="https://example.invalid/umfa"

# Kubuntu web shortcuts on every new user's desktop
rm -f "$ROOT/etc/skel/Desktop/org.kfocus.web.howtos.desktop" \
      "$ROOT/etc/skel/Desktop/org.kubuntu.web.home.desktop"

# Default user picture and distributor logo
install -D -m 0644 $PNG/avatar.png "$ROOT/etc/skel/.face"
install -D -m 0644 $PNG/avatar.png "$ROOT/etc/skel/.face.icon"
install -D -m 0644 $PNG/logo.png "$ROOT/usr/share/pixmaps/umfa-logo.png"
install -D -m 0644 $PNG/logo.png "$ROOT/usr/share/pixmaps/kubuntu-logo.png"

# "About this System"
for d in "$ROOT/etc/xdg" "$ROOT"/usr/share/kubuntu-default-settings/*-settings; do
  [[ -d "$d" ]] || continue
  printf '[General]\nLogoPath=/usr/share/pixmaps/umfa-logo.png\nWebsite=%s\n' "$SITE" > "$d/kcm-about-distrorc"
done

# Installer launcher name
for f in "$ROOT/usr/share/applications/kubuntu-calamares.desktop" \
         "$ROOT/usr/share/applications/calamares-launch-oem.desktop"; do
  [[ -f "$f" ]] && sed -i -E '/^(Name|GenericName|Comment)(\[[^]]*\])?=/s/Kubuntu/Umfa/g' "$f"
done

# Installer (Calamares): names, links, logos and slides
C="$ROOT/etc/calamares/branding/kubuntu"
if [[ -d "$C" ]]; then
  sed -i -e 's/Kubuntu/Umfa/g' -e "s#https\?://[^\"' ]*kubuntu[^\"' ]*#$SITE#g" "$C/branding.desc"
  for f in "$C"/logo.png "$C"/icon.png; do cp $PNG/logo.png "$f"; done
  for f in "$C"/welcome*.png "$C"/0*.png; do [[ -f "$f" ]] && cp $PNG/slide.png "$f"; done
fi

# Boot splash
if [[ -z "$ROOT" ]]; then
  T=/usr/share/plymouth/themes
  update-alternatives --install $T/default.plymouth default.plymouth $T/umfa/umfa.plymouth 200
  update-alternatives --set default.plymouth $T/umfa/umfa.plymouth
  update-initramfs -u
fi
echo "Umfa branding applied"
