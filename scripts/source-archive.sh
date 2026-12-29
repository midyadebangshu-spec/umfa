#!/usr/bin/env bash
# Umfa's source, with every Rust library built into its programs: what the GPL
# asks to be offered wherever the ISO and the packages are.
# Usage: ./scripts/source-archive.sh FOLDER
#   UMFA_VERSION     instead of DISTRO_VERSION.<number of commits>, as the package
#   UMFA_NO_VENDOR   leave the Rust libraries out: to try this without fetching them
set -euo pipefail
out="$(realpath -m "${1:?a folder for the archive}")"
cd "$(dirname "$0")/.."
source config.sh
cargo="${CARGO:-cargo}"
die() { echo "$*" >&2; exit 1; }
repo_git() { git -c safe.directory="$PWD" "$@"; }

VERSION="${UMFA_VERSION:-}"
if [[ -z "$VERSION" ]]; then
  count="$(repo_git rev-list --count HEAD)"
  VERSION="$DISTRO_VERSION.$count"
fi
name="umfa-gpl-source_$VERSION"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
top="$stage/$name"
mkdir -p "$top"
# Only what git tracks: nothing built, and nothing left lying about. What builds
# Umfa and goes into it; working notes, designs and sketches are not source
take() { repo_git ls-files -z -- "$@" | xargs -0 -r cp --parents -P -t "$top"; }
take apps overlay packaging packages image scripts config.sh .gitignore .github/workflows \
  branding/os-release.in branding/png branding/logo branding/icons branding/wallpaper \
  README.md LICENSE COPYRIGHT THIRD-PARTY-NOTICES.txt
[[ -f "$top/LICENSE" && -f "$top/COPYRIGHT" ]] || die "LICENSE and COPYRIGHT must be tracked by git"

apps=()
for manifest in apps/*/Cargo.toml; do apps+=("$(dirname "${manifest#apps/}")"); done

cat > "$top/SOURCE.md" <<README
# Umfa's source, version $VERSION

Umfa is under the GNU General Public License: see COPYRIGHT and LICENSE. The
Rust libraries are in \`vendor/\`, each with its own license.

## Building, on Debian 13

Rust comes from Debian's backports: add trixie-backports to apt's sources first.
Then, from this folder:

    sudo apt install -t trixie-backports cargo rustc
    sudo apt install g++ qt6-base-dev qt6-declarative-dev qt6-shader-baker libflatpak-dev libmpv-dev libpoppler-glib-dev libpango1.0-dev libsqlite3-dev lld pkg-config dpkg-dev
    for app in apps/*/Cargo.toml; do cargo build --release --offline --locked --workspace --manifest-path "\$app"; done

The package and the image are then made as in .github/workflows/build-iso.yml,
with scripts/build-package.sh (set UMFA_VERSION=$VERSION: this is not a git
folder) and scripts/build-iso.sh.
README

if [[ -z "${UMFA_NO_VENDOR:-}" ]]; then
  (
    cd "$top"
    mkdir .cargo
    others=()
    for app in "${apps[@]:1}"; do others+=(--sync "apps/$app/Cargo.toml"); done
    "$cargo" vendor --locked --quiet --manifest-path "apps/${apps[0]}/Cargo.toml" "${others[@]}" vendor > .cargo/config.toml
    # Nothing may be missing: each app must resolve from the archive alone
    for app in "${apps[@]}"; do
      "$cargo" metadata --offline --locked --format-version 1 --manifest-path "apps/$app/Cargo.toml" >/dev/null
    done
  )
fi

mkdir -p "$out"
tar -C "$stage" --sort=name --owner=0 --group=0 --numeric-owner -cJf "$out/$name.tar.xz" "$name"
echo "$out/$name.tar.xz"
