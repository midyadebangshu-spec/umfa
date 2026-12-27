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

# Our "Try or Install" screen in place of Kubuntu's, which stays as a fallback
if [[ -x bin/umfa-welcome ]]; then
  install -D -m 0755 bin/umfa-welcome "$ROOT/usr/bin/umfa-welcome"
  mkdir -p "$ROOT/usr/libexec"
  printf '#!/bin/sh\n/usr/bin/umfa-welcome || exec kubuntu-installer-prompt\n' > "$ROOT/usr/libexec/umfa-welcome-session"
  chmod 0755 "$ROOT/usr/libexec/umfa-welcome-session"
  sed -i 's#--no-lockscreen kubuntu-installer-prompt#--no-lockscreen /usr/libexec/umfa-welcome-session#' \
    "$ROOT/usr/libexec/start-kubuntu-live-env"
fi
# Our first-login screens in place of KDE's Welcome Center
if [[ -x bin/umfa-first-run ]]; then
  install -D -m 0755 bin/umfa-first-run "$ROOT/usr/bin/umfa-first-run"
  install -D -m 0644 -t "$ROOT/usr/share/umfa/first-run" first-run-assets/*.svg
  mkdir -p "$ROOT/etc/xdg/autostart" "$ROOT/usr/libexec"
  printf '[Desktop Entry]\nType=Application\nName=Welcome to Umfa\nExec=/usr/bin/umfa-first-run\nOnlyShowIn=KDE;\n' \
    > "$ROOT/etc/xdg/autostart/org.umfa.firstrun.desktop"
  # The one thing the screens do as administrator
  cat > "$ROOT/usr/libexec/umfa-auto-updates" <<'HELPER'
#!/bin/sh
case "$1" in on) v=1 ;; off) v=0 ;; *) exit 2 ;; esac
printf 'APT::Periodic::Update-Package-Lists "1";\nAPT::Periodic::Unattended-Upgrade "%s";\n' "$v" > /etc/apt/apt.conf.d/20auto-upgrades
HELPER
  chmod 0755 "$ROOT/usr/libexec/umfa-auto-updates"
  # KDE's welcome window: treated as already seen (the live system sets its own flag)
  printf '[General]\nLastSeenVersion=99.0.0\nShowUpdatePage=false\n' > "$ROOT/etc/xdg/plasma-welcomerc"
fi

# Our search box (Alt+Space; the shortcut itself is set in apply-kde-defaults.sh)
# What the Quick Settings widget reads and changes through
if [[ -x bin/umfa-quick ]]; then
  install -D -m 0755 bin/umfa-quick "$ROOT/usr/bin/umfa-quick"
fi
if [[ -x bin/umfa-weather ]]; then
  install -D -m 0755 bin/umfa-weather "$ROOT/usr/bin/umfa-weather"
fi
# What the panel's apps menu lists and starts apps with
if [[ -x bin/umfa-apps ]]; then
  install -D -m 0755 bin/umfa-apps "$ROOT/usr/bin/umfa-apps"
fi
if [[ -x bin/umfa-search ]]; then
  install -D -m 0755 bin/umfa-search "$ROOT/usr/bin/umfa-search"
  mkdir -p "$ROOT/usr/share/applications"
  printf '[Desktop Entry]\nType=Application\nName=Search\nComment=Find apps, settings and files\nExec=/usr/bin/umfa-search\nIcon=system-search\nCategories=Utility;\nX-KDE-Shortcuts=Alt+Space\n' \
    > "$ROOT/usr/share/applications/org.umfa.search.desktop"
fi

# Our Store, Settings, Monitor and Calculator. The icons are the Umfa theme's
menu_entry() { # program name comment icon categories
  [[ -x "bin/$1" ]] || return 0
  install -D -m 0755 "bin/$1" "$ROOT/usr/bin/$1"
  mkdir -p "$ROOT/usr/share/applications"
  printf '[Desktop Entry]\nType=Application\nName=%s\nComment=%s\nExec=/usr/bin/%s\nIcon=%s\nCategories=%s\n' \
    "$2" "$3" "$1" "$4" "$5" > "$ROOT/usr/share/applications/org.umfa.${1#umfa-}.desktop"
}
menu_entry umfa-store "Store" "Get and remove apps" plasmadiscover "System;PackageManager;"
menu_entry umfa-settings "Settings" "Change how the computer looks and works" systemsettings "Settings;"
menu_entry umfa-monitor "Monitor" "See what the computer is doing" utilities-system-monitor "System;Monitor;"
menu_entry umfa-calculator "Calculator" "Sums and unit changes" accessories-calculator "Utility;Calculator;"
menu_entry umfa-widgets "Widgets" "Put widgets on your home screen" preferences-desktop-plasma "Utility;"
menu_entry umfa-restore "Restore" "Take the system back to how it was" document-revert "System;"
menu_entry umfa-backup "Backup" "Keep a copy of your files on another drive" drive-harddisk "System;"
menu_entry umfa-help "Help" "Find out what is wrong and put it right" umfa-help "System;"
# What Backup's timer runs
if [[ -x bin/umfa-backup-daily ]]; then
  install -D -m 0755 bin/umfa-backup-daily "$ROOT/usr/bin/umfa-backup-daily"
fi
# What Help's timer runs
if [[ -x bin/umfa-help-watch ]]; then
  install -D -m 0755 bin/umfa-help-watch "$ROOT/usr/bin/umfa-help-watch"
fi
if [[ -x bin/umfa-restore-helper ]]; then
  install -D -m 0755 bin/umfa-restore-helper "$ROOT/usr/bin/umfa-restore-helper"
fi
# Settings' helpers that run as administrator, and what their password boxes say
if [[ -x bin/umfa-settings-disk ]]; then
  install -D -m 0755 bin/umfa-settings-disk "$ROOT/usr/bin/umfa-settings-disk"
fi
if [[ -x bin/umfa-settings-dns ]]; then
  install -D -m 0755 bin/umfa-settings-dns "$ROOT/usr/bin/umfa-settings-dns"
  install -D -m 0644 -t "$ROOT/usr/share/polkit-1/actions" settings-data/org.umfa.settings.policy
fi
# What Help does as administrator, and what the password box says for it
if [[ -x bin/umfa-help-helper ]]; then
  install -D -m 0755 bin/umfa-help-helper "$ROOT/usr/bin/umfa-help-helper"
  install -D -m 0644 -t "$ROOT/usr/share/polkit-1/actions" help-data/org.umfa.help.policy
  # "Get help with this file", on a right click of a video or a song
  install -D -m 0755 -t "$ROOT/usr/share/kio/servicemenus" help-data/umfa-help-media.desktop
fi
# "Uninstall" on a right click of an app
if [[ -x bin/umfa-uninstall ]]; then
  install -D -m 0755 bin/umfa-uninstall "$ROOT/usr/bin/umfa-uninstall"
fi
if [[ -x bin/umfa-store-repo ]]; then
  install -D -m 0755 bin/umfa-store-repo "$ROOT/usr/bin/umfa-store-repo"
fi

# Opening a .exe or .msi asks first, and suggests a Linux program where there is one
default_apps() { # our list, the mimeapps.list to merge it into
  local ours="$1" file="$2"
  if [[ ! -f "$file" ]]; then
    install -D -m 0644 "$ours" "$file"
    return
  fi
  # Our lines replace any for the same types; everything else stays, as do the file's permissions
  awk -F= 'NR == FNR { if (/^[a-z-]+\//) mine[$1] = $0; next }
    /^\[/ { inside = ($0 == "[Default Applications]") }
    inside && ($1 in mine) { next }
    { print }
    $0 == "[Default Applications]" { for (t in mine) print mine[t]; added = 1 }
    END { if (!added) { print "[Default Applications]"; for (t in mine) print mine[t] } }' "$ours" "$file" > "$file.new"
  cat "$file.new" > "$file"
  rm "$file.new"
}
# Quick Look opens from the right-click menu on any file
if [[ -x bin/umfa-quicklook ]]; then
  install -D -m 0755 bin/umfa-quicklook "$ROOT/usr/bin/umfa-quicklook"
  install -D -m 0644 -t "$ROOT/usr/share/applications" quicklook-data/org.umfa.quicklook.desktop
  install -D -m 0644 -t "$ROOT/usr/share/kio/servicemenus" quicklook-data/umfa-quicklook.desktop
fi
# "Remove Metadata" on the right-click menu of photos, videos and documents
if [[ -x bin/umfa-metadata ]]; then
  install -D -m 0755 bin/umfa-metadata "$ROOT/usr/bin/umfa-metadata"
  install -D -m 0644 -t "$ROOT/usr/share/applications" metadata-data/org.umfa.metadata.desktop
  install -D -m 0755 -t "$ROOT/usr/share/kio/servicemenus" metadata-data/umfa-metadata.desktop
fi
# Films open in our player. Music stays with the music player
if [[ -x bin/umfa-videos ]]; then
  install -D -m 0755 bin/umfa-videos "$ROOT/usr/bin/umfa-videos"
  install -D -m 0644 -t "$ROOT/usr/share/applications" videos-data/org.umfa.videos.desktop
  default_apps videos-data/mimeapps.list "$ROOT/etc/xdg/mimeapps.list"
fi
# PDF files open in our viewer. Okular stays for filling in forms, which ours cannot yet
if [[ -x bin/umfa-documents ]]; then
  install -D -m 0755 bin/umfa-documents "$ROOT/usr/bin/umfa-documents"
  install -D -m 0644 -t "$ROOT/usr/share/applications" documents-data/org.umfa.documents.desktop
  default_apps documents-data/mimeapps.list "$ROOT/etc/xdg/mimeapps.list"
fi
# Pictures open in our viewer. Gwenview stays until ours has been seen to work
if [[ -x bin/umfa-photos ]]; then
  install -D -m 0755 bin/umfa-photos "$ROOT/usr/bin/umfa-photos"
  install -D -m 0644 -t "$ROOT/usr/share/applications" photos-data/org.umfa.photos.desktop
  default_apps photos-data/mimeapps.list "$ROOT/etc/xdg/mimeapps.list"
fi
if [[ -x bin/umfa-winhelper ]]; then
  install -D -m 0755 bin/umfa-winhelper "$ROOT/usr/bin/umfa-winhelper"
  install -D -m 0644 -t "$ROOT/usr/share/applications" winhelper-data/org.umfa.winhelper.desktop
  default_apps winhelper-data/mimeapps.list "$ROOT/etc/xdg/mimeapps.list"
fi

# Firefox and ONLYOFFICE fill their whole icon and look bigger than Umfa's shapes. The Umfa
# themes are searched first, so a padded copy under the same name takes over everywhere.
smaller_icon() { # name size candidate-logos...
  local name="$1" size="$2" logo
  shift 2
  for logo in "$@"; do
    if [[ -f "$logo" ]]; then
      for theme in Umfa Umfa-light; do
        mkdir -p "$ROOT/usr/share/icons/$theme/scalable/apps"
        ./scripts/pad-icon.sh "$logo" "$size" "$ROOT/usr/share/icons/$theme/scalable/apps/$name.svg"
      done
      return
    fi
  done
  echo "WARNING: no logo found for $name; its icon keeps the full size" >&2
}
smaller_icon firefox 88 "$ROOT/usr/share/icons/hicolor/128x128/apps/firefox.png" \
  "$ROOT/usr/lib/firefox/browser/chrome/icons/default/default128.png"
smaller_icon org.onlyoffice.desktopeditors 80 \
  "$ROOT/var/lib/flatpak/exports/share/icons/hicolor/128x128/apps/org.onlyoffice.desktopeditors.png"

# Choosing a language must not bring LibreOffice back
if [[ -f "$ROOT/usr/libexec/change-system-language" ]]; then
  sed -i -E 's/apt-get -y install "libreoffice-l10n-.*$/true/' "$ROOT/usr/libexec/change-system-language"
fi

# Boot splash
for f in "$ROOT"/usr/share/plymouth/themes/{spinner,kubuntu-logo}/watermark.png; do
  if [[ -f "$f" ]]; then cp $PNG/splash-logo.png "$f"; fi
done
if [[ -z "$ROOT" ]]; then
  T=/usr/share/plymouth/themes
  update-alternatives --install $T/default.plymouth default.plymouth $T/umfa/umfa.plymouth 200
  update-alternatives --set default.plymouth $T/umfa/umfa.plymouth
  update-initramfs -u
fi
echo "Umfa branding applied"
