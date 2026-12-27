#!/usr/bin/env bash
# Keep Umfa's apt repository: plain files, served by any web server.
#   publish-repo.sh REPO add PACKAGE.deb...   into "testing"
#   publish-repo.sh REPO promote              what is in "testing" goes to "stable"
# Signs with the secret key that gpg holds (GNUPGHOME). UMFA_SIGNING_PASSWORD:
# that key's password, if it has one, as the spare key does.
set -euo pipefail
repo="${1:?the repository folder}"
what="${2:?add or promote}"
shift 2
KEEP=2 # versions of each package: GitHub Pages holds 1 GB

die() { echo "$*" >&2; exit 1; }
field() { dpkg-deb -f "$1" "$2"; }
mkdir -p "$repo"
repo="$(cd "$repo" && pwd)"
# The publishing workflow replaces what is in this folder: be sure it is ours
if [[ ! -e "$repo/.umfa-packages" ]]; then
  others="$(find "$repo" -mindepth 1 -maxdepth 1 ! -name .git ! -name README.md ! -name LICENSE)"
  [[ -z "$others" ]] || die "$repo holds other things: not a folder for packages"
fi

sign() {
  if [[ -n "${UMFA_SIGNING_PASSWORD:-}" ]]; then
    gpg --batch --yes --pinentry-mode loopback --passphrase-fd 3 "$@" 3<<<"$UMFA_SIGNING_PASSWORD"
  else
    gpg --batch --yes "$@"
  fi
}

newest() { # suite package: its highest version there, or nothing
  local f best="" v
  for f in "$repo/pool/$1/$2"_*.deb; do
    [[ -e "$f" ]] || continue
    v="$(field "$f" Version)"
    if [[ -z "$best" ]] || dpkg --compare-versions "$v" gt "$best"; then best="$v"; fi
  done
  echo "$best"
}

put() { # suite deb
  local suite="$1" deb="$2" name version arch there
  name="$(field "$deb" Package)" version="$(field "$deb" Version)" arch="$(field "$deb" Architecture)"
  [[ "$name" == umfa-* ]] || die "$name is not one of Umfa's packages"
  there="$(newest "$suite" "$name")"
  # apt never goes back: an older or equal number would reach nobody
  [[ -z "$there" ]] || dpkg --compare-versions "$version" gt "$there" ||
    die "$name $version is not newer than $there in $suite"
  install -D -m 0644 "$deb" "$repo/pool/$suite/${name}_${version}_${arch}.deb"
}

prune() { # suite
  local name files
  for name in $(cd "$repo/pool/$1" && ls ./*.deb | sed 's#^\./##; s/_.*//' | sort -u); do
    mapfile -t files < <(ls "$repo/pool/$1/$name"_*.deb | sort -V)
    while ((${#files[@]} > KEEP)); do rm "${files[0]}"; files=("${files[@]:1}"); done
  done
}

index() { # suite
  local suite="$1" dists="$repo/dists/$1" made
  mkdir -p "$dists/main/binary-amd64" "$repo/pool/$suite"
  (cd "$repo" && apt-ftparchive packages "pool/$suite") > "$dists/main/binary-amd64/Packages"
  gzip -9nk -f "$dists/main/binary-amd64/Packages"
  rm -f "$dists/Release" "$dists/InRelease" "$dists/Release.gpg"
  made="$(mktemp)"
  apt-ftparchive -o APT::FTPArchive::Release::Origin=Umfa -o APT::FTPArchive::Release::Label=Umfa \
    -o APT::FTPArchive::Release::Suite="$suite" -o APT::FTPArchive::Release::Codename="$suite" \
    -o APT::FTPArchive::Release::Components=main -o APT::FTPArchive::Release::Architectures=amd64 \
    release "$dists" > "$made"
  install -m 0644 "$made" "$dists/Release"
  rm -f "$made"
  sign --clearsign -o "$dists/InRelease" "$dists/Release"
  sign --armor --detach-sign -o "$dists/Release.gpg" "$dists/Release"
}

case "$what" in
  add)
    (($#)) || die "no packages to add"
    # All or none: every one is checked before the first is copied
    for deb in "$@"; do
      there="$(newest testing "$(field "$deb" Package)")"
      [[ -z "$there" ]] || dpkg --compare-versions "$(field "$deb" Version)" gt "$there" ||
        die "$(field "$deb" Package) $(field "$deb" Version) is not newer than $there in testing"
    done
    for deb in "$@"; do put testing "$deb"; done
    changed=testing
    ;;
  promote)
    [[ -d "$repo/pool/testing" ]] || die "there is nothing in testing"
    moved=0
    for name in $(cd "$repo/pool/testing" && ls ./*.deb | sed 's#^\./##; s/_.*//' | sort -u); do
      version="$(newest testing "$name")"
      [[ "$version" != "$(newest stable "$name")" ]] || continue
      put stable "$(ls "$repo/pool/testing/${name}_${version}"_*.deb)"
      moved=$((moved + 1))
    done
    ((moved)) || die "stable has all that testing has"
    changed=stable
    ;;
  *) die "add or promote" ;;
esac

: > "$repo/.umfa-packages"
: > "$repo/.nojekyll" # GitHub Pages: serve the files as they are
prune "$changed"
index "$changed"
# Both lists must exist, or apt would report an error for the empty one
for suite in testing stable; do [[ -e "$repo/dists/$suite/Release" ]] || index "$suite"; done
echo "$changed:"; grep -E '^(Package|Version):' "$repo/dists/$changed/main/binary-amd64/Packages" | paste - - | awk '{print "  " $2 " " $4}'
