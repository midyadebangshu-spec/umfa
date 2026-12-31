#!/usr/bin/env bash
# Put Umfa's own files, those that no other package has, under ROOT. The overlay
# is copied there first (scripts/build-package.sh). What changes another
# package's file is in packaging/setup/apply.sh instead.
# Usage: ./scripts/package-files.sh ROOT
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="${1:?the folder to fill}"
source config.sh

program() { # app program
  local built="apps/umfa-$1/target/release/$2"
  if [[ -n "${UMFA_PROGRAMS:-}" ]]; then built="$UMFA_PROGRAMS/$2"; fi
  [[ -x "$built" ]] || { echo "Build apps/umfa-$1 first: $built is missing" >&2; exit 1; }
  install -D -m 0755 "$built" "$ROOT/usr/bin/$2"
}
for pair in welcome:umfa-welcome first-run:umfa-first-run search:umfa-search quick:umfa-quick weather:umfa-weather \
    winhelper:umfa-winhelper store:umfa-store store:umfa-store-repo store:umfa-uninstall settings:umfa-settings \
    settings:umfa-settings-dns settings:umfa-settings-disk monitor:umfa-monitor calculator:umfa-calculator \
    apps:umfa-apps restore:umfa-restore restore:umfa-restore-helper backup:umfa-backup backup:umfa-backup-daily \
    widgets:umfa-widgets quicklook:umfa-quicklook videos:umfa-videos metadata:umfa-metadata documents:umfa-documents \
    photos:umfa-photos help:umfa-help help:umfa-help-helper help:umfa-help-watch bring:umfa-bring; do
  program "${pair%:*}" "${pair#*:}"
done

# Default user picture and distributor logo. The setup puts the picture in /etc/skel:
# Kubuntu's settings package has files of its own there
install -D -m 0644 branding/png/avatar.png "$ROOT/usr/share/umfa/avatar.png"
install -D -m 0644 branding/png/logo.png "$ROOT/usr/share/pixmaps/umfa-logo.png"

# Our "Try or Install" screen for the live session (image/includes starts it)
mkdir -p "$ROOT/usr/libexec"
printf '#!/bin/sh\nexec /usr/bin/umfa-welcome\n' > "$ROOT/usr/libexec/umfa-welcome-session"
chmod 0755 "$ROOT/usr/libexec/umfa-welcome-session"
# What that screen runs as administrator to set the language
install -m 0755 packaging/desktop/umfa-set-language "$ROOT/usr/libexec/umfa-set-language"

# Our first-login screens
install -D -m 0644 -t "$ROOT/usr/share/umfa/first-run" apps/umfa-first-run/assets/*.svg
mkdir -p "$ROOT/etc/xdg/autostart"
printf '[Desktop Entry]\nType=Application\nName=Welcome to Umfa\nExec=/usr/bin/umfa-first-run\nOnlyShowIn=KDE;\n' \
  > "$ROOT/etc/xdg/autostart/org.umfa.firstrun.desktop"
# The one thing the screens do as administrator
cat > "$ROOT/usr/libexec/umfa-auto-updates" <<'HELPER'
#!/bin/sh
case "$1" in on) v=1 ;; off) v=0 ;; *) exit 2 ;; esac
printf 'APT::Periodic::Update-Package-Lists "1";\nAPT::Periodic::Unattended-Upgrade "%s";\n' "$v" > /etc/apt/apt.conf.d/20auto-upgrades
HELPER
chmod 0755 "$ROOT/usr/libexec/umfa-auto-updates"

# Menu entries. The icons are the Umfa theme's
mkdir -p "$ROOT/usr/share/applications"
printf '[Desktop Entry]\nType=Application\nName=Search\nComment=Find apps, settings and files\nExec=/usr/bin/umfa-search\nIcon=system-search\nCategories=Utility;\nX-KDE-Shortcuts=Alt+Space\n' \
  > "$ROOT/usr/share/applications/org.umfa.search.desktop"
menu_entry() { # program name comment icon categories
  printf '[Desktop Entry]\nType=Application\nName=%s\nComment=%s\nExec=/usr/bin/%s\nIcon=%s\nCategories=%s\n' \
    "$2" "$3" "$1" "$4" "$5" > "$ROOT/usr/share/applications/org.umfa.${1#umfa-}.desktop"
}
menu_entry umfa-store "Store" "Get and remove apps" plasmadiscover "System;PackageManager;"
menu_entry umfa-settings "Settings" "Change how the computer looks and works" systemsettings "Settings;"
menu_entry umfa-monitor "Monitor" "See what the computer is doing" utilities-system-monitor "System;Monitor;"
# Ctrl+Esc, which opened KDE's monitor, opens ours
echo 'X-KDE-Shortcuts=Ctrl+Esc,Ctrl+Shift+Esc' >> "$ROOT/usr/share/applications/org.umfa.monitor.desktop"
menu_entry umfa-calculator "Calculator" "Sums and unit changes" accessories-calculator "Utility;Calculator;"
echo 'X-KDE-Shortcuts=Calculator' >> "$ROOT/usr/share/applications/org.umfa.calculator.desktop"
menu_entry umfa-widgets "Widgets" "Put widgets on your home screen" preferences-desktop-plasma "Utility;"
menu_entry umfa-restore "Restore" "Take the system back to how it was" document-revert "System;"
menu_entry umfa-backup "Backup" "Keep a copy of your files on another drive" drive-harddisk "System;"
menu_entry umfa-bring "Bring my files" "Copy your files from a Windows drive" umfa-bring "System;"
menu_entry umfa-help "Help" "Find out what is wrong and put it right" umfa-help "System;"

for app in quicklook videos documents photos winhelper metadata; do
  install -D -m 0644 -t "$ROOT/usr/share/applications" "apps/umfa-$app/data/org.umfa.$app.desktop"
done
# What the password boxes say for Settings' and Help's helpers
install -D -m 0644 -t "$ROOT/usr/share/polkit-1/actions" \
  apps/umfa-settings/data/org.umfa.settings.policy apps/umfa-help/data/org.umfa.help.policy
# Right-click menus on files. KDE runs only those marked as programs
install -D -m 0755 -t "$ROOT/usr/share/kio/servicemenus" \
  apps/umfa-help/data/umfa-help-media.desktop apps/umfa-metadata/data/umfa-metadata.desktop
install -D -m 0644 -t "$ROOT/usr/share/kio/servicemenus" apps/umfa-quicklook/data/umfa-quicklook.desktop

# The terms, and those of the libraries built into the programs
doc="$ROOT/usr/share/doc/umfa-desktop"
install -D -m 0644 COPYRIGHT "$doc/copyright"
install -D -m 0644 THIRD-PARTY-NOTICES.txt "$doc/THIRD-PARTY-NOTICES.txt"

# What the setup script works with
setup="$ROOT/usr/share/umfa/setup"
install -D -m 0755 packaging/setup/apply.sh "$setup/apply"
# For whoever tries an update on an installed computer (docs/UPDATES.md)
install -D -m 0755 packaging/setup/check.sh "$setup/check.sh"
install -D -m 0755 -t "$setup" scripts/apply-kde-defaults.sh scripts/pad-icon.sh
install -D -m 0644 -t "$setup" branding/png/logo.png branding/png/splash-logo.png
for app in videos documents photos winhelper; do
  install -D -m 0644 "apps/umfa-$app/data/mimeapps.list" "$setup/mimeapps/$app.list"
done
# The version is filled in now; the Debian release, on the computer it is set up on
sed "s/@VERSION@/$DISTRO_VERSION/g" branding/os-release.in > "$setup/os-release.in"
