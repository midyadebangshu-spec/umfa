#!/usr/bin/env bash
# The source of Umfa's programs under the GPL (Welcome, Documents and Videos,
# LICENSE section 4), with all of Umfa and every Rust library built into them.
# It is offered wherever the ISO and the packages are.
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
apps=(umfa-welcome umfa-documents umfa-videos)

# Only what git tracks: nothing built, and nothing left lying about
take() { repo_git ls-files -z -- "$@" | xargs -0 -r cp --parents -t "$top"; }

for app in "${apps[@]}"; do take "apps/$app"; done

# The parts of other Umfa programs built into them. Cargo.lock names every crate
# that comes from this tree: the ones with no "source"
crates="$(for app in "${apps[@]}"; do
  awk 'function done_() { if (crate != "" && !away) print crate; crate = ""; away = 0 }
    /^\[\[package\]\]/ { done_() }
    /^name = / { gsub(/"/, "", $3); crate = $3 }
    /^source = / { away = 1 }
    END { done_() }' "apps/$app/Cargo.lock"
done | sort -u)"
for crate in $crates; do
  manifest="$(grep -lx "name = \"$crate\"" apps/*/Cargo.toml apps/*/*/Cargo.toml || true)"
  [[ -n "$manifest" && "$manifest" != *$'\n'* ]] || die "cannot tell where the crate $crate is"
  dir="${manifest%/Cargo.toml}"
  [[ -e "$top/$manifest" ]] || take "$manifest" "$dir/src" "$dir/build.rs"
done

# The deck's glass and water drop, which Videos packs into itself (its build.rs lists them)
widgets=overlay/usr/share/plasma/plasmoids
parts="$(grep -o '"org\.umfa\.[^"]*/contents/[^"]*"' apps/umfa-videos/gui/build.rs | tr -d '"')"
[[ -n "$parts" ]] || die "Videos' build.rs names no widget files: has it changed?"
for part in $parts; do
  [[ -f "$widgets/$part" ]] || die "$widgets/$part is missing"
  take "$widgets/$part"
done

cp apps/umfa-videos/LICENSE "$top/COPYING"
cat > "$top/README.md" <<README
# Source of Umfa's GPL programs, version $VERSION

Umfa Welcome, Umfa Documents and Umfa Videos, under the GNU General Public
License (COPYING): Welcome version 3 only, Documents and Videos version 3 or
later. The parts of other Umfa programs in this archive are built into these
three, and are under the same licence as part of them.

The Rust libraries are in \`vendor/\`, each with its own licence.

## Building, on Debian 13

Rust comes from Debian's backports: add trixie-backports to apt's sources first.
Then, from this folder:

    sudo apt install -t trixie-backports cargo rustc
    sudo apt install g++ qt6-base-dev qt6-declarative-dev qt6-shader-baker libmpv-dev libpoppler-glib-dev libpango1.0-dev lld pkg-config
    cargo build --release --offline --locked --manifest-path apps/umfa-welcome/Cargo.toml -p umfa-welcome
    cargo build --release --offline --locked --manifest-path apps/umfa-documents/Cargo.toml -p umfa-documents
    cargo build --release --offline --locked --manifest-path apps/umfa-videos/Cargo.toml -p umfa-videos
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
