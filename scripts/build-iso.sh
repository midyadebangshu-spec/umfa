#!/usr/bin/env bash
# Build the Umfa ISO from Debian's packages with live-build, Debian's own tool.
# Written for CI: it installs live-build, so run it in a throwaway container with
# its rights opened:
#   docker run --rm --privileged -v "$PWD:/umfa" -v /somewhere/big:/work \
#       -e WORK=/work -e UMFA_PACKAGE_DIR=/umfa/build/tried debian:trixie bash /umfa/scripts/build-iso.sh
# UMFA_PACKAGE_DIR: the folder with umfa-desktop, already built and tried
# WORK: an empty folder to build in (about 25 GB). OUT: where the ISO goes
set -euo pipefail
cd "$(dirname "$0")/.."
REPO="$PWD"
source config.sh

[[ -e /.dockerenv || "${UMFA_THROWAWAY:-}" == yes ]] ||
  { echo "This installs packages and needs root's rights: run it in a container" >&2; exit 1; }
WORK="${WORK:-$REPO/build/live}"
OUT="${OUT:-$REPO/build/out}"
: "${UMFA_PACKAGE_DIR:?the folder that holds the umfa-desktop package}"
NAME="$DISTRO_ID-$DISTRO_VERSION"
step() { echo; echo "==> $*"; df -h "$WORK" | tail -1; }

mkdir -p "$WORK" "$OUT"
for f in overlay/usr/share/plasma/plasmoids/*/contents/shaders/*.frag; do
  [[ -s "$f.qsb" ]] || { echo "Compile $f first (see .github/workflows/build-iso.yml)" >&2; exit 1; }
done

step "Get live-build"
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y -qq live-build ca-certificates >/dev/null

step "Describe the image"
cd "$WORK"
lb config \
  --distribution trixie --architectures amd64 \
  --archive-areas "main contrib non-free-firmware" \
  --binary-images iso-hybrid \
  --bootloaders "grub-efi syslinux" \
  --uefi-secure-boot enable \
  --debian-installer none \
  --memtest memtest86+ \
  --apt-indices false \
  --chroot-squashfs-compression-type zstd \
  --image-name "$NAME" \
  --iso-volume "$DISTRO_NAME $DISTRO_VERSION" --iso-application "$DISTRO_NAME" --iso-publisher "$DISTRO_NAME" \
  --bootappend-live "boot=live components quiet splash username=umfa hostname=umfa user-fullname=Umfa"

cp "$REPO/packages/add.list" config/package-lists/umfa.list.chroot

# What only the live session has
mkdir -p config/includes.chroot_after_packages
cp -a "$REPO/image/includes/." config/includes.chroot_after_packages/

# What the hooks need, taken out of the image again when they are done
umfa=config/includes.chroot_after_packages/root/umfa
mkdir -p "$umfa/pkg"
cp -a "$REPO/config.sh" "$REPO/branding" "$REPO/overlay" "$REPO/scripts" "$umfa/"
install -m 0644 -t "$umfa/pkg" "$UMFA_PACKAGE_DIR"/*.deb
install -D -m 0755 "$REPO/image/hooks/0500-umfa.hook.chroot" config/hooks/normal/0500-umfa.hook.chroot
install -D -m 0755 "$REPO/image/hooks/9000-umfa-check.hook.chroot" config/hooks/normal/9000-umfa-check.hook.chroot

# The boot menu waits for a key for ever unless told otherwise
mkdir -p config/bootloaders
cp -a /usr/share/live/build/bootloaders/{grub-pc,isolinux,syslinux_common} config/bootloaders/
echo "set timeout=5" >> config/bootloaders/grub-pc/config.cfg
sed -i 's/^timeout 0$/timeout 50/' config/bootloaders/isolinux/isolinux.cfg
# Umfa's picture behind the menu, not Debian's, and no "Live Boot Menu with GRUB"
# over it: live-build takes the title away only for its own picture
install -m 0644 "$REPO/image/bootloaders/splash.svg" config/bootloaders/splash.svg
sed -i 's|^title-text:.*|title-text: ""|' config/bootloaders/grub-pc/live-theme/theme.txt
# GRUB blanks its text window while it loads the system: below the logo, not over
# it. The window is never under 80x24 letters (384 of the 600 pixels), and a
# smaller one is ignored and centred, so the logo has to fit above it (splash.svg).
# Pixels, not percent: GRUB rounds 64% of 600 down to 383, one short
printf 'terminal-left: "0"\nterminal-top: "216"\nterminal-width: "100%%"\nterminal-height: "384"\nterminal-border: "0"\n' \
  >> config/bootloaders/grub-pc/live-theme/theme.txt

step "Build"
lb build

step "Take the ISO out"
built=( *.iso )
[[ ${#built[@]} == 1 && -s "${built[0]}" ]] || { echo "live-build made no ISO" >&2; exit 1; }
mv "${built[0]}" "$OUT/$NAME-amd64.iso"
cp ./*.packages "$OUT/packages.manifest"
(cd "$OUT" && sha256sum "$NAME-amd64.iso" > SHA256SUMS)

step "Done: $OUT/$NAME-amd64.iso"
ls -lh "$OUT"
