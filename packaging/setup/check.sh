#!/usr/bin/env bash
# Is this installed Umfa whole? Changes nothing and sends nothing.
#   bash /usr/share/umfa/setup/check.sh          check
#   bash /usr/share/umfa/setup/check.sh before   check, and remember your choices
#   bash /usr/share/umfa/setup/check.sh after    check, and say what changed since
set -uo pipefail
ROOT="${UMFA_ROOT:-}" # to try the script on a made-up system
mode="${1:-check}"
case "$mode" in check | before | after) ;; *) echo "Usage: check.sh [before|after]" >&2; exit 2 ;; esac
if [[ "$mode" != check && $EUID == 0 ]]; then
  echo "Run this without sudo: your own choices are what it remembers." >&2
  exit 2
fi
fails=0
ok() { echo "  ok    $*"; }
bad() { echo "  FAIL  $*"; fails=$((fails + 1)); }
look() { echo "  LOOK  $*"; }

echo "== Umfa itself"
if grep -qx 'ID=umfa' "$ROOT/usr/lib/os-release" 2>/dev/null; then
  ok "the system calls itself $(sed -n 's/^PRETTY_NAME="\(.*\)"/\1/p' "$ROOT/usr/lib/os-release")"
else bad "the system does not call itself Umfa"; fi
state="$(dpkg-query -W -f='${db:Status-Status} ${Version}' umfa-desktop 2>/dev/null)"
if [[ "$state" == "installed "* ]]; then ok "umfa-desktop ${state#installed }"; else bad "umfa-desktop is not installed whole (${state:-missing})"; fi
shell=/usr/share/plasma/shells/org.kde.plasma.desktop/contents/lockscreen
if cmp -s "$ROOT$shell/LockScreen.qml" "$ROOT/usr/share/umfa/lockscreen/LockScreen.qml"; then
  ok "the lock screen is Umfa's"
else bad "the lock screen is not Umfa's"; fi
for f in /usr/lib/os-release "$shell/LockScreen.qml"; do
  [[ "$(dpkg-divert --listpackage "$f" 2>/dev/null)" == umfa-desktop ]] || bad "an update would replace $f"
done
for unit in umfa-restore-setup.service umfa-deck-menus.service umfa-deck-menus.path; do
  if systemctl is-enabled --quiet "$unit" 2>/dev/null; then ok "$unit is on"; else bad "$unit is off"; fi
done
for unit in umfa-backup.timer umfa-help-watch.timer; do
  if systemctl --user is-enabled --quiet "$unit" 2>/dev/null; then ok "$unit is on"; else bad "$unit is off"; fi
done
broken="$( (systemctl --failed --plain --no-legend; systemctl --user --failed --plain --no-legend) 2>/dev/null | awk '/umfa/ {print $1}' | tr '\n' ' ')"
if [[ -z "$broken" ]]; then ok "no part of Umfa has failed"; else bad "failed: $broken"; fi

echo "== Updates"
rules="$(apt-config dump 2>/dev/null)"
if grep -qF '"Ubuntu:${distro_codename}-security"' <<<"$rules"; then
  ok "automatic updates take Ubuntu's security fixes"
else bad "automatic updates would take no security fixes from Ubuntu"; fi
if grep -qE '^APT::Periodic::Unattended-Upgrade "[1-9]' <<<"$rules"; then
  ok "automatic updates are on"
else bad "automatic updates are off"; fi
if [[ -s "$ROOT/etc/apt/sources.list.d/umfa.sources" ]]; then
  offered="$(apt-cache policy umfa-desktop 2>/dev/null | awk '/Candidate:/ {print $2}')"
  ok "Umfa's update source is there (newest it knows: ${offered:-none yet})"
else look "no Umfa update source: this image was built without keys or an address"; fi

echo "== Restore points"
if [[ "$(findmnt -n -o FSTYPE / 2>/dev/null)" != btrfs ]]; then
  look "the disk is not Btrfs, so there are no restore points"
elif [[ -e "$ROOT/etc/snapper/configs/root" ]]; then
  ok "restore points are set up"
else bad "Btrfs, but restore points are not set up"; fi

echo "== Starting the computer"
if ! command -v efibootmgr >/dev/null || ! entries="$(efibootmgr -v 2>/dev/null)"; then
  look "not a UEFI computer, or its start-up list cannot be read"
else
  current="$(awk '/^BootCurrent/ {print $2}' <<<"$entries")"
  from="$(grep "^Boot$current" <<<"$entries" | sed -n 's/.*\\EFI\\\([^\\]*\)\\.*/\1/Ip' | head -1 | tr A-Z a-z)"
  # The name an update of the boot loader installs under
  to="$(for f in "$ROOT/etc/default/grub" "$ROOT"/etc/default/grub.d/*.cfg; do [[ -r "$f" ]] && . "$f" 2>/dev/null; done
    echo "${GRUB_DISTRIBUTOR:-}" | tr A-Z a-z | cut -d' ' -f1)"
  [[ "$to" != kubuntu ]] || to=ubuntu
  echo "        started from EFI/${from:-?}; boot loader updates go to EFI/${to:-?}"
  if [[ -n "$from" && "$from" == "$to" ]]; then
    ok "they are the same folder"
  else look "they differ: restart once after the next boot loader update, with a rescue stick at hand"; fi
  # Ubuntu's signed loader reads its menu from here, whatever folder it is in
  menu="$ROOT/boot/efi/EFI/ubuntu/grub.cfg"
  if [[ -r "${menu%/ubuntu/grub.cfg}" ]]; then
    if [[ -e "$menu" ]]; then ok "EFI/ubuntu/grub.cfg is there"; else look "no EFI/ubuntu/grub.cfg: a signed loader may not find the menu"; fi
  else
    echo "        to see whether EFI/ubuntu has a menu: sudo ls /boot/efi/EFI/ubuntu"
  fi
fi

# What an update must leave alone. Kept on this computer only
choices() {
  local panel="$HOME/.config/plasma-org.kde.plasma.desktop-appletsrc" type
  echo "theme: $(kreadconfig6 --file kdeglobals --group KDE --key LookAndFeelPackage 2>/dev/null)"
  echo "colours: $(kreadconfig6 --file kdeglobals --group General --key ColorScheme 2>/dev/null)"
  grep -h '^launchers=' "$panel" 2>/dev/null | sed 's/^/deck: /'
  grep -h '^Image=' "$panel" 2>/dev/null | sed 's/^/wallpaper: /'
  for type in x-scheme-handler/https application/pdf image/png video/mp4; do
    echo "opens $type: $(xdg-mime query default "$type" 2>/dev/null)"
  done
  echo "saved networks: $(nmcli -t -f UUID connection show 2>/dev/null | wc -l)"
  flatpak list --app --columns=application 2>/dev/null | sort | sed 's/^/app: /'
  find "$HOME"/.config/umfa* "$HOME"/.local/share/umfa* -type f 2>/dev/null | sort | sed 's/^/file: /'
}
kept="${XDG_STATE_HOME:-$HOME/.local/state}/umfa/before-update.txt"
if [[ "$mode" == before ]]; then
  mkdir -p "${kept%/*}" && choices >"$kept" && echo "== Your choices are noted in $kept"
elif [[ "$mode" == after ]]; then
  echo "== Your choices since \"before\""
  if [[ ! -s "$kept" ]]; then
    bad "nothing was noted: run \"check.sh before\" ahead of the update"
  elif changed="$(diff <(cat "$kept") <(choices))"; then
    ok "nothing changed"
  else
    bad "these changed (< before, > now):"
    grep '^[<>]' <<<"$changed" | sed 's/^/        /'
  fi
fi

echo
if ((fails)); then echo "$fails to fix."; exit 1; fi
echo "Nothing failed."
