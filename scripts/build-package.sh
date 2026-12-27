#!/usr/bin/env bash
# Build umfa-desktop: everything of Umfa's own, as one package. The image installs
# it, and updates are the next one. Needs the apps built and the shaders compiled.
# Usage: ./scripts/build-package.sh OUTDIR
#
#   UMFA_VERSION   instead of DISTRO_VERSION.<number of commits>
#   UMFA_SHLIBS    file with the libraries the programs need (from dpkg-shlibdeps)
#   UMFA_PROGRAMS  take the programs from this one folder (to try the package)
# umfa-keyring is built too once there are keys (scripts/make-keys.sh) and an
# address (UMFA_REPO_URL in config.sh). UMFA_KEYS: another keys file, to try it
set -euo pipefail
cd "$(dirname "$0")/.."
REPO="$PWD"
source config.sh
mkdir -p "${1:?where to put the package}"
OUT="$(cd "$1" && pwd)"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT

VERSION="${UMFA_VERSION:-}"
if [[ -z "$VERSION" ]]; then
  # CI builds as root on a checkout that is not root's
  count="$(git -c safe.directory="$REPO" rev-list --count HEAD)"
  VERSION="$DISTRO_VERSION.$count"
fi

# A list of package names, one a line, as "a, b, c"
names() { grep -vhE '^\s*(#|$)' "$@" | paste -sd, - | sed 's/,/, /g'; }

finish() { # folder name
  local root="$1" name="$2"
  # Readable by all, writable by root alone, programs still programs
  chmod -R u=rwX,go=rX "$root"
  (cd "$root" && find etc -type f 2>/dev/null | sed 's#^#/#' | sort) > "$root/DEBIAN/conffiles"
  [[ -s "$root/DEBIAN/conffiles" ]] || rm "$root/DEBIAN/conffiles"
  dpkg-deb --root-owner-group --build "$root" "$OUT/${name}.deb" >/dev/null
  echo "$OUT/${name}.deb"
}

# ---- umfa-desktop ------------------------------------------------------------
root="$STAGE/desktop"
mkdir -p "$root/DEBIAN"
# No -a: the builder's user must not become the owner
cp -r --preserve=mode overlay/. "$root/"
"$REPO/scripts/package-files.sh" "$root"

depends="$(names packaging/desktop/depends)"
if [[ -n "${UMFA_SHLIBS:-}" ]]; then
  [[ -s "$UMFA_SHLIBS" ]] || { echo "No list of libraries at $UMFA_SHLIBS" >&2; exit 1; }
  depends="$(tr -d '\n' < "$UMFA_SHLIBS"), $depends"
else
  echo "UMFA_SHLIBS is not set: this package does not name the libraries it needs" >&2
fi
cat > "$root/DEBIAN/control" <<CONTROL
Package: umfa-desktop
Version: $VERSION
Architecture: amd64
Maintainer: Umfa <noreply@example.invalid>
Section: kde
Priority: optional
Installed-Size: $(du -sk --exclude=DEBIAN "$root" | cut -f1)
Depends: $depends
Recommends: $(names packaging/desktop/recommends)
Description: The Umfa desktop
 Umfa's programs, widgets, themes and defaults.
CONTROL
install -m 0755 packaging/desktop/postinst packaging/desktop/postrm "$root/DEBIAN/"
install -m 0644 packaging/desktop/triggers "$root/DEBIAN/"
finish "$root" "umfa-desktop_${VERSION}_amd64"

# ---- umfa-keyring ------------------------------------------------------------
UMFA_KEYS="${UMFA_KEYS:-packaging/keys/umfa-archive-keyring.gpg}"
if [[ ! -s "$UMFA_KEYS" || -z "${UMFA_REPO_URL:-}" ]]; then
  echo "No keys or address: umfa-keyring is not built, and there is nowhere to update from"
  exit 0
fi
root="$STAGE/keyring"
mkdir -p "$root/DEBIAN"
install -D -m 0644 "$UMFA_KEYS" "$root/usr/share/keyrings/umfa-archive-keyring.gpg"
mkdir -p "$root/etc/apt/sources.list.d" "$root/etc/apt/apt.conf.d"
printf 'Types: deb\nURIs: %s\nSuites: stable\nComponents: main\nSigned-By: /usr/share/keyrings/umfa-archive-keyring.gpg\n' \
  "$UMFA_REPO_URL" > "$root/etc/apt/sources.list.d/umfa.sources"
# With automatic updates on, Umfa's install by themselves too
printf 'Unattended-Upgrade::Origins-Pattern { "o=Umfa"; };\n' > "$root/etc/apt/apt.conf.d/52umfa-unattended"
cat > "$root/DEBIAN/control" <<CONTROL
Package: umfa-keyring
Version: $VERSION
Architecture: all
Maintainer: Umfa <noreply@example.invalid>
Section: admin
Priority: optional
Description: Where Umfa's updates come from
 The address of Umfa's software source and the keys it is signed with.
CONTROL
finish "$root" "umfa-keyring_${VERSION}_all"
