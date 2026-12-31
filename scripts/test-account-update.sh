#!/usr/bin/env bash
# Try overlay/usr/lib/umfa/account-update on made-up accounts. Touches only a
# folder of its own. scripts/test-package.sh runs it on the installed package.
# Usage: test-account-update.sh
set -euo pipefail
repo="$(cd "$(dirname "$0")/.." && pwd)"
program="${UMFA_UPDATE:-$repo/overlay/usr/lib/umfa/account-update}"
skel="${UMFA_SKEL:-$repo/overlay/etc/skel}"
work="$(mktemp -d)"
trap 'rm -rf -- "${work:?}"' EXIT

die() { echo "FAIL: $*" >&2; exit 1; }
run() { env -i PATH="$PATH" HOME="$1" UMFA_SKEL="$skel" sh "$program"; }
has() { grep -qxF -- "$2" "$1" || die "$1 lacks: $2"; }
times() { [[ "$(grep -cxF -- "$2" "$1")" == "$3" ]] || die "$1 should have $3 of: $2"; }
snap() { (cd "$1" && find . -type f ! -path './.local/state/*' -exec sha256sum {} + | sort); }

gtk3=.config/gtk-3.0
office=.var/app/org.onlyoffice.desktopeditors/config/onlyoffice/DesktopEditors.conf
names=.config/klanguageoverridesrc
view=.local/share/dolphin/view_properties/global/.directory

# A new account, made from today's skel: nothing changes
new="$work/new"
mkdir -p "$new"
cp -r "$skel/." "$new/"
snap "$new" >"$work/before"
run "$new"
snap "$new" | cmp -s - "$work/before" || die "a new account was changed"
echo "ok    a new account is left as it is"

# An account with none of it
old="$work/old"
mkdir -p "$old"
run "$old"
for f in $gtk3/gtk.css $gtk3/umfa.css $gtk3/settings.ini $gtk3/colors.css .config/gtk-4.0/umfa.css "$office" $names $view; do
  cmp -s "$old/$f" "$skel/$f" || die "not given: $f"
done
echo "ok    an old account gets everything"

# An account in use: KDE and the apps have written their own files
used="$work/used"
mkdir -p "$used/$gtk3" "$used/$(dirname "$office")" "$used/$(dirname $view)"
printf "@import 'colors.css';\nbutton { color: red; }\n" >"$used/$gtk3/gtk.css"
printf '[Settings]\ngtk-font-name=Mine 11\n' >"$used/$gtk3/settings.ini"
printf '[General]\nlocale=en-US\n\n[Recent]\nfile=a.docx\n' >"$used/$office"
printf '[Language]\nkate=fr\n' >"$used/$names"
printf '[Dolphin]\nTimestamp=2026,12,30,1,2,3\nVersion=4\nViewMode=2\nVisibleRoles=Details_text,Details_modificationtime,Details_type,Details_size\n' >"$used/$view"
run "$used"
[[ "$(head -1 "$used/$gtk3/gtk.css")" == "@import 'umfa.css';" ]] || die "ours is not read first"
has "$used/$gtk3/gtk.css" 'button { color: red; }'
has "$used/$gtk3/settings.ini" 'gtk-font-name=Mine 11'
has "$used/$office" 'titlebar=system'
has "$used/$office" 'locale=en-US'
has "$used/$office" 'file=a.docx'
[[ "$(grep -A1 -xF '[General]' "$used/$office" | tail -1)" == titlebar=system ]] || die "titlebar is in the wrong group"
has "$used/$names" 'dolphin=x-umfa'
has "$used/$names" 'kate=fr'
has "$used/$view" 'ViewMode=1'
has "$used/$view" 'VisibleRoles=Details_text,Details_modificationtime,Details_size'
echo "ok    an account in use gets it and keeps its own"

# Again: nothing changes, but Umfa's own file is put right
snap "$used" >"$work/before"
echo "spoiled" >"$used/$gtk3/umfa.css"
run "$used"
snap "$used" | cmp -s - "$work/before" || die "a second login changed something"
times "$used/$gtk3/gtk.css" "@import 'umfa.css';" 1
echo "ok    a second login changes nothing, and umfa.css is current"

# What the person undoes or chooses afterwards stays
sed -i "/umfa.css/d" "$used/$gtk3/gtk.css"
sed -i 's/^titlebar=.*/titlebar=custom/' "$used/$office"
sed -i 's/^dolphin=.*/dolphin=fr/' "$used/$names"
rm "$used/$view"
snap "$used" >"$work/before"
run "$used"
snap "$used" | cmp -s - "$work/before" || die "a person's choice was undone"
echo "ok    a person's later choices stay"

# Chosen before the update ever ran
kept="$work/kept"
mkdir -p "$kept/.config" "$kept/$(dirname "$office")" "$kept/$(dirname $view)"
printf '[General]\ntitlebar=custom\n' >"$kept/$office"
printf '[Language]\ndolphin=de\n' >"$kept/$names"
printf '[Dolphin]\nViewMode=0\nVisibleRoles=Icons_text\n' >"$kept/$view"
run "$kept"
times "$kept/$office" 'titlebar=system' 0
times "$kept/$names" 'dolphin=x-umfa' 0
has "$kept/$view" 'ViewMode=0'
echo "ok    choices made before are not overruled"

# A file that has no such group yet
bare="$work/bare"
mkdir -p "$bare/$(dirname "$office")"
printf '[Recent]\nfile=a.docx\n' >"$bare/$office"
run "$bare"
[[ "$(grep -A1 -xF '[General]' "$bare/$office" | tail -1)" == titlebar=system ]] || die "no group was added"
has "$bare/$office" 'file=a.docx'
echo "ok    a missing group is added"

# Spectacle's old Print Screen key, written down in the account
shot="$work/shot"
mkdir -p "$shot/.config"
printf '[services][org.kde.spectacle.desktop]\n_launch=Print\nRectangularRegionScreenShot=Meta+Shift+Print\n\n[services][other.desktop]\n_launch=Print\n' >"$shot/.config/kglobalshortcutsrc"
run "$shot"
times "$shot/.config/kglobalshortcutsrc" '_launch=Print' 1
has "$shot/.config/kglobalshortcutsrc" 'RectangularRegionScreenShot=Meta+Shift+Print'
echo "ok    Print Screen is freed from Spectacle's window, other keys stay"

# The pointer an earlier theme wrote down, and one the person chose
point="$work/point"
mkdir -p "$point/.config/kdedefaults"
printf '[Mouse]\ncursorTheme=breeze_cursors\n' >"$point/.config/kdedefaults/kcminputrc"
printf '[Mouse]\ncursorTheme=Mine\n' >"$point/.config/kcminputrc"
run "$point"
has "$point/.config/kdedefaults/kcminputrc" 'cursorTheme=Bibata-Modern-Classic'
has "$point/.config/kcminputrc" 'cursorTheme=Mine'
echo "ok    the theme's pointer changes, a chosen one stays"

# Thunderbird's profiles: each one once, and a choice already made stays
mail="$work/mail"
box="$mail/.var/app/org.mozilla.thunderbird/.thunderbird"
mkdir -p "$box/new.default" "$box/chosen.default"
echo 'user_pref("a", 1);' >"$box/new.default/prefs.js"
echo 'user_pref("mail.tabs.drawInTitlebar", true);' >"$box/chosen.default/prefs.js"
run "$mail"
has "$box/new.default/prefs.js" 'user_pref("mail.tabs.drawInTitlebar", false);'
[ "$(grep -c drawInTitlebar "$box/chosen.default/prefs.js")" = 1 ]
: >"$box/new.default/prefs.js"
run "$mail"
[ ! -s "$box/new.default/prefs.js" ]
echo "ok    Thunderbird gets the title bar once, a choice already made stays"

echo "PASS: existing accounts are brought up to date"
