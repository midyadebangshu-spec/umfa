#!/usr/bin/env bash
# What only the image needs: the installer and the live session, which are not
# used once Umfa is installed. Everything that an installed computer keeps is in
# the umfa-desktop package (scripts/build-package.sh).
# Set ROOT=/some/dir to work under that prefix (used for testing).
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="${ROOT:-}"
PNG=branding/png
SITE="https://example.invalid/umfa"

# Kubuntu web shortcuts on every new user's desktop
rm -f "$ROOT/etc/skel/Desktop/org.kfocus.web.howtos.desktop" \
      "$ROOT/etc/skel/Desktop/org.kubuntu.web.home.desktop"

# Installer launcher name
for f in "$ROOT/usr/share/applications/kubuntu-calamares.desktop" \
         "$ROOT/usr/share/applications/calamares-launch-oem.desktop"; do
  [[ -f "$f" ]] && sed -i -E '/^(Name|GenericName|Comment)(\[[^]]*\])?=/s/Kubuntu/Umfa/g' "$f"
done

# The live session's name, which the login screen shows as the desktop to log in
# to. Only the words: the automatic login asks for the file by its own name
for f in "$ROOT"/usr/share/wayland-sessions/*.desktop "$ROOT"/usr/share/xsessions/*.desktop; do
  [[ -f "$f" ]] && sed -i -E '/^(Name|Comment)(\[[^]]*\])?=/s/Kubuntu/Umfa/g' "$f"
done

# The live user is "umfa" (initrd-splash.sh), and this has its home written in
f="$ROOT/usr/libexec/change-system-language"
if [[ -f "$f" ]]; then sed -i 's#/home/kubuntu/#/home/umfa/#g' "$f"; fi

# Installer (Calamares): names, links, logos and slides
C="$ROOT/etc/calamares/branding/kubuntu"
if [[ -d "$C" ]]; then
  sed -i -e 's/Kubuntu/Umfa/g' -e "s#https\?://[^\"' ]*kubuntu[^\"' ]*#$SITE#g" "$C/branding.desc"
  for f in "$C"/logo.png "$C"/icon.png; do cp $PNG/logo.png "$f"; done
  for f in "$C"/welcome*.png "$C"/0*.png; do [[ -f "$f" ]] && cp $PNG/slide.png "$f"; done
fi

# Our "Try or Install" screen in place of Kubuntu's, which stays as a fallback
sed -i 's#--no-lockscreen kubuntu-installer-prompt#--no-lockscreen /usr/libexec/umfa-welcome-session#' \
  "$ROOT/usr/libexec/start-kubuntu-live-env"
echo "Installer and live session branded"
