#!/usr/bin/env bash
# Try umfa-desktop as a computer would get it: on a clean Debian 13, with only
# the packages it says it needs. Install the last build, update to this one, let
# Debian and Plasma update over it, and remove it.
# ONLY IN A THROWAWAY CONTAINER: it installs and removes packages.
# Usage: test-package.sh NEWDIR [PREVIOUSDIR]   (folders holding umfa-desktop_*.deb)
set -euo pipefail
[[ -e /.dockerenv || "${UMFA_THROWAWAY:-}" == yes ]] || { echo "This changes the computer: run it in a container" >&2; exit 1; }
export DEBIAN_FRONTEND=noninteractive

die() { echo "FAIL: $*" >&2; exit 1; }
step() { echo; echo "==> $*"; }
work="$(mktemp -d)"
chmod 0755 "$work"
cp "$(ls "$1"/umfa-desktop_*.deb | tail -1)" "$work/new.deb"
version() { dpkg-deb -f "$1" Version; }
new="$(version "$work/new.deb")"

# The package of the last build, if there is an older one; else this one numbered
# lower, so that there is still an update to make
previous="$(ls "${2:-/nonexistent}"/umfa-desktop_*.deb 2>/dev/null | tail -1 || true)"
if [[ -n "$previous" ]] && dpkg --compare-versions "$(version "$previous")" lt "$new"; then
  cp "$previous" "$work/old.deb"
  echo "Updating from the last build, $(version "$work/old.deb"), to $new"
else
  dpkg-deb -R "$work/new.deb" "$work/old"
  sed -i 's/^Version: .*/Version: 0.0.1/' "$work/old/DEBIAN/control"
  dpkg-deb --build "$work/old" "$work/old.deb" >/dev/null
  echo "No older build to update from: using $new numbered 0.0.1"
fi

shell=/usr/share/plasma/shells/org.kde.plasma.desktop/contents/lockscreen

# What must hold after an install and after every update
check() {
  [[ "$(dpkg-query -W -f='${db:Status-Status}' umfa-desktop)" == installed ]] || die "umfa-desktop is not fully installed"
  grep -qx 'ID=umfa' /usr/lib/os-release || die "the system does not call itself Umfa"
  [[ -e /usr/lib/os-release.umfa-orig ]] || die "Debian's own os-release was not kept"
  cmp -s "$shell/LockScreen.qml" /usr/share/umfa/lockscreen/LockScreen.qml || die "Plasma's lock screen is showing"
  for f in /usr/lib/os-release "$shell/LockScreen.qml"; do
    [[ "$(dpkg-divert --listpackage "$f")" == umfa-desktop ]] || die "an update would replace $f"
  done
  for f in multi-user.target.wants/umfa-restore-setup.service multi-user.target.wants/umfa-deck-menus.service paths.target.wants/umfa-deck-menus.path; do
    [[ -L "/etc/systemd/system/$f" ]] || die "not switched on: $f"
  done
  for f in umfa-backup.timer umfa-help-watch.timer; do
    [[ -L "/etc/systemd/user/timers.target.wants/$f" ]] || die "not switched on: $f"
  done
  grep -qs 'LookAndFeelPackage=org.umfa.dark' /etc/xdg/kdeglobals || die "the look is not set"
  grep -qx 'application/pdf=org.umfa.documents.desktop' /etc/xdg/mimeapps.list || die "PDF files do not open in Umfa's viewer"
  grep -qs '^Exec=umfa-help --about=apps:' /var/lib/umfa/deck/applications/org.kde.dolphin.desktop || die "the deck offers no help"
}

apt-get update -qq

step "Install the last build"
apt-get install -y -qq --no-install-recommends "$work/old.deb" >"$work/apt.log" 2>&1 ||
  { tail -40 "$work/apt.log"; die "it could not be installed"; }
grep '^umfa-desktop:' "$work/apt.log" || true
check

step "Update to $new"
apt-get install -y -qq --no-install-recommends "$work/new.deb" >"$work/apt.log" 2>&1 ||
  { tail -40 "$work/apt.log"; die "the update failed"; }
grep '^umfa-desktop:' "$work/apt.log" || true
[[ "$(dpkg-query -W -f='${Version}' umfa-desktop)" == "$new" ]] || die "still on the old version"
check
grep -qx 'theme=__aurorae__svg__UmfaDark' /etc/xdg/kwinrc && [[ -f /usr/share/aurorae/themes/UmfaDark/decoration.svg ]] ||
  die "the title bar is not set"
ls /usr/lib/*/qt6/plugins/org.kde.kdecoration3/org.kde.kwin.aurorae.so >/dev/null || die "nothing draws the title bar"

if keyring="$(ls "$1"/umfa-keyring_*.deb 2>/dev/null)"; then
  step "The update source and its keys"
  cp "$keyring" "$work/keyring.deb"
  apt-get install -y -qq "$work/keyring.deb" >"$work/apt.log" 2>&1 ||
    { tail -40 "$work/apt.log"; die "umfa-keyring could not be installed"; }
  [[ -s /etc/apt/sources.list.d/umfa.sources && -s /usr/share/keyrings/umfa-archive-keyring.gpg ]] || die "the source is missing"
fi

# Asked of the updater itself, which must not be put off by Umfa's name
step "Automatic updates still take Debian's security fixes"
apt-get install -y -qq --no-install-recommends unattended-upgrades >"$work/apt.log" 2>&1 ||
  { tail -40 "$work/apt.log"; die "unattended-upgrades could not be installed"; }
python3 - <<'PY' || die "Debian's security updates would not be installed on Umfa"
import importlib.machinery, importlib.util, sys, apt_pkg
apt_pkg.init_config()
loader = importlib.machinery.SourceFileLoader("uu", "/usr/bin/unattended-upgrade")
uu = importlib.util.module_from_spec(importlib.util.spec_from_loader("uu", loader))
loader.exec_module(uu)
allowed = [a + "," for a in uu.get_allowed_origins()]
print(*allowed, sep="\n")
codename = f"codename={uu.get_distro_codename()}-security,"
sys.exit(0 if any(codename in a and "label=Debian-Security," in a for a in allowed) else 1)
PY

# What the update added to skel reaches an account that was made before it
step "An existing account is brought up to date at login"
UMFA_UPDATE=/usr/lib/umfa/account-update UMFA_SKEL=/etc/skel bash "$(dirname "$0")/test-account-update.sh"
[[ -f /etc/xdg/plasma-workspace/env/umfa-account.sh ]] || die "nothing brings accounts up to date at login"

step "The pointer Umfa asks for is there"
[[ -f /usr/share/icons/Bibata-Modern-Classic/index.theme ]] || die "bibata-cursor-theme lacks Bibata-Modern-Classic"

step "Every program finds its libraries"
for p in $(dpkg -L umfa-desktop | grep '^/usr/bin/umfa-'); do
  ! ldd "$p" | grep -q 'not found' || die "$p lacks $(ldd "$p" | grep 'not found' | tr -d '\t' | tr '\n' ' ')"
done

# A screen whose parts are not installed shows nothing and says so on its way
step "Every screen loads"
export QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software XDG_RUNTIME_DIR="$work/run" HOME="$work/home"
mkdir -p -m 0700 "$XDG_RUNTIME_DIR" "$HOME"
failed=""
for p in welcome first-run search winhelper store settings monitor calculator restore backup widgets \
    quicklook videos metadata documents photos help bring; do
  status=0
  # first-run stays away from a live system, which it knows by an overlay disk, as
  # a container's is
  force=(); [[ $p == first-run ]] && force=(--force)
  timeout 8 "umfa-$p" "${force[@]}" >"$work/screen.log" 2>&1 || status=$?
  # 124: still running when the time was up, as a screen should be
  if [[ $status != 124 ]] || grep -qE 'is not installed|is not a type|failed to load|Type .* unavailable' "$work/screen.log"; then
    echo "umfa-$p (exit $status):"; head -15 "$work/screen.log"; failed="$failed umfa-$p"
  else
    echo "umfa-$p ok"
  fi
done
[[ -z "$failed" ]] || die "these screens did not load:$failed"

step "Debian and Plasma update over it"
owner="$(dpkg-query -S "$shell/LockScreen.qml" | grep -v '^diversion ' | head -1 | cut -d: -f1)"
echo "The lock screen is from $owner"
apt-get install -y -qq --reinstall base-files "$owner" >"$work/apt.log" 2>&1 ||
  { tail -40 "$work/apt.log"; die "the reinstall failed"; }
check

step "Remove Umfa"
apt-get remove -y -qq umfa-desktop >"$work/apt.log" 2>&1 || { tail -40 "$work/apt.log"; die "it could not be removed"; }
grep -qx 'ID=debian' /usr/lib/os-release || die "Debian's name did not come back"
[[ -e "$shell/LockScreen.qml" ]] || die "Plasma's lock screen did not come back"
! dpkg-divert --list | grep -q umfa-desktop || die "diversions are left behind"

echo
echo "PASS: umfa-desktop $new installs, updates and removes"
