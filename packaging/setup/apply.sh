#!/usr/bin/env bash
# Changes to files that belong to other packages. umfa-desktop runs this after it
# is installed or updated, and again when one of those packages brings its own
# file back. Running it twice does no harm, and nothing here may stop an update:
# what cannot be done is said and passed over.
set -uo pipefail
ROOT="${DPKG_ROOT:-}"
ROOT="${ROOT%/}"
SETUP="$ROOT/usr/share/umfa/setup"

warn() { echo "umfa-desktop: $*" >&2; }

# Put ours in the place of another package's file. Its owner's copy is kept
# beside it, and its updates go there from now on (dpkg-divert). --no-rename:
# the file is never missing, not even for a moment.
take() { # file ours
  local file="$1" ours="$2"
  [[ -e "$ROOT$file" ]] || return 1
  if [[ "$(dpkg-divert --listpackage "$file")" != umfa-desktop ]]; then
    cp -a "$ROOT$file" "$ROOT$file.umfa-orig" &&
      dpkg-divert --quiet --package umfa-desktop --no-rename --divert "$file.umfa-orig" --add "$file" ||
      { warn "could not put ours in place of $file"; return 1; }
  fi
  # Removed first: a link must not have the file it points to written over
  rm -f "$ROOT$file" && cp "$ours" "$ROOT$file" && chmod 0644 "$ROOT$file"
}

# ---- Names and pictures ----
if [[ -e "$ROOT/usr/lib/os-release" ]]; then
  # Debian's own says which release this is
  original="$ROOT/usr/lib/os-release.umfa-orig"
  [[ -e "$original" ]] || original="$ROOT/usr/lib/os-release"
  codename="$(. "$original" && echo "${VERSION_CODENAME:-}")"
  made="$(mktemp)"
  sed "s/@CODENAME@/$codename/g" "$SETUP/os-release.in" > "$made"
  take /usr/lib/os-release "$made"
  rm -f "$made"
fi
# The splash that shows if ours cannot; there is none to take over where it is not installed
take /usr/share/plymouth/themes/spinner/watermark.png "$SETUP/splash-logo.png"

# The picture a new account starts with. Copied, not diverted: these
# are settings files, which dpkg-divert does not handle
for f in .face .face.icon; do
  install -D -m 0644 "$ROOT/usr/share/umfa/avatar.png" "$ROOT/etc/skel/$f" || warn "the user picture was not set"
done

# Plasma takes the lock screen from its own package: ours takes that file's place
shell=/usr/share/plasma/shells/org.kde.plasma.desktop/contents/lockscreen
if take "$shell/LockScreen.qml" "$ROOT/usr/share/umfa/lockscreen/LockScreen.qml"; then
  cp "$ROOT"/usr/share/umfa/lockscreen/Umfa*.qml "$ROOT$shell/"
else
  warn "Plasma's lock screen has moved from $shell"
fi

# "About this System"
printf '[General]\nLogoPath=/usr/share/pixmaps/umfa-logo.png\nWebsite=%s\n' "https://example.invalid/umfa" > "$ROOT/etc/xdg/kcm-about-distrorc"
# KDE's welcome window: treated as already seen, ours is shown instead
printf '[General]\nLastSeenVersion=99.0.0\nShowUpdatePage=false\n' > "$ROOT/etc/xdg/plasma-welcomerc"

# Names a person understands. Only the name in the menu entry: a program's own windows
# keep the name built into it. packaging/desktop/triggers names the same files, so
# that a program's update is renamed again
rename() { # entry name
  local file="$ROOT/usr/share/applications/$1.desktop" renamed
  [[ -f "$file" ]] || return 0
  renamed="$(awk -v name="$2" '/^\[/ { main = ($0 == "[Desktop Entry]") }
    main && /^Name\[/ { next }
    main && /^Name=/ { print "Name=" name; next }
    { print }' "$file")"
  [[ -n "$renamed" ]] && printf '%s\n' "$renamed" > "$file" || warn "$1 was not renamed"
}
while IFS='|' read -r entry name; do
  rename "$entry" "$name"
done <<'NAMES'
org.kde.dolphin|Files
org.kde.ark|Archives
org.kde.kate|Text Editor
org.kde.konsole|Terminal
org.kde.spectacle|Screenshot
org.keepassxc.KeePassXC|Passwords
org.kde.elisa|Music
org.kde.skanpage|Scanner
org.kde.qrca|QR Scanner
org.remmina.Remmina|Remote Desktop
org.kde.discover|System Updates
org.kde.partitionmanager|Disks
kdesystemsettings|Advanced Settings
org.kde.kdeconnect.app|Phone
org.kde.kdeconnect.sms|Phone Messages
org.kde.kcharselect|Characters
org.kde.ksystemlog|System Log
org.kde.kinfocenter|About This Computer
usb-creator-kde|USB Installer
org.kde.kpat|Solitaire
org.kde.kmines|Minesweeper
org.kde.kmahjongg|Mahjong
org.kde.ksudoku|Sudoku
NAMES

# ---- Defaults for everyone. A person's own settings come before these ----
ROOT="$ROOT" "$SETUP/apply-kde-defaults.sh" >/dev/null || warn "KDE's defaults were not written"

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
for app in videos documents photos winhelper; do
  default_apps "$SETUP/mimeapps/$app.list" "$ROOT/etc/xdg/mimeapps.list"
done

# ---- Apps from the Store read the account's GTK files, for Umfa's buttons ----
# Once, like the firewall: a person who takes it back keeps it that way
gtk_done="/var/lib/umfa/flatpak-gtk"
if [[ -z "$ROOT" && ! -e "$gtk_done" ]] && command -v flatpak >/dev/null; then
  if flatpak override --system --filesystem=xdg-config/gtk-3.0:ro --filesystem=xdg-config/gtk-4.0:ro; then
    mkdir -p "${gtk_done%/*}" && touch "$gtk_done"
  else
    warn "apps from the Store were not given Umfa's buttons"
  fi
fi

# ---- The firewall lets a paired phone in (KDE Connect's ports) ----
# Added once: a person who closes them again keeps them closed through updates. Not under
# DPKG_ROOT: ufw would change this computer's firewall instead
phone_done="/var/lib/umfa/firewall-phone"
if [[ -z "$ROOT" && ! -e "$phone_done" ]] && command -v ufw >/dev/null; then
  if ufw allow 1714:1764/tcp >/dev/null && ufw allow 1714:1764/udp >/dev/null; then
    mkdir -p "${phone_done%/*}" && touch "$phone_done"
  else
    warn "the firewall was not opened for phones"
  fi
fi

# Firefox and ONLYOFFICE fill their whole icon and look bigger than Umfa's shapes. The Umfa
# themes are searched first, so a padded copy under the same name takes over everywhere.
smaller_icon() { # name size candidate-logos...
  local name="$1" size="$2" logo theme
  shift 2
  for logo in "$@"; do
    [[ -f "$logo" ]] || continue
    for theme in Umfa Umfa-light; do
      mkdir -p "$ROOT/usr/share/icons/$theme/scalable/apps"
      "$SETUP/pad-icon.sh" "$logo" "$size" "$ROOT/usr/share/icons/$theme/scalable/apps/$name.svg"
    done
    return
  done
  warn "no logo found for $name; its icon keeps the full size"
}
smaller_icon firefox 88 "$ROOT/usr/share/icons/hicolor/128x128/apps/firefox.png" \
  "$ROOT/usr/lib/firefox/browser/chrome/icons/default/default128.png"
smaller_icon org.onlyoffice.desktopeditors 80 \
  "$ROOT/var/lib/flatpak/exports/share/icons/hicolor/128x128/apps/org.onlyoffice.desktopeditors.png"
exit 0
