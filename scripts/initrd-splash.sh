#!/usr/bin/env bash
# Append to a live initrd what Umfa changes in it: the boot splash, and the live
# session's user and computer name. Usage: initrd-splash.sh INITRD ROOTFS
set -euo pipefail
initrd="$(realpath "$1")"
rootfs="$(realpath "$2")"
extra="$(mktemp -d)"
unpacked="$(mktemp -d)"
trap 'rm -rf "$extra" "$unpacked"' EXIT

add() { mkdir -p "$extra/$(dirname "$1")"; cp -L "$rootfs/$1" "$extra/$1"; }

for f in "$rootfs"/usr/share/plymouth/themes/umfa/*; do add "${f#"$rootfs"/}"; done
# The theme is a script theme, and the stock initrd may not carry that plugin
plugin="$(cd "$rootfs" && find usr/lib -path '*/plymouth/script.so' -print -quit)"
[[ -n "$plugin" ]] || { echo "Plymouth script plugin not found in $rootfs" >&2; exit 1; }
add "$plugin"
# Fallback: if the theme cannot load, the stock themes show their watermark
for f in "$rootfs"/usr/share/plymouth/themes/*/watermark.png; do
  [[ -f "$f" ]] && add "${f#"$rootfs"/}"
done
mkdir -p "$extra/etc/plymouth"
printf '[Daemon]\nTheme=umfa\n' > "$extra/etc/plymouth/plymouthd.conf"

# The live user and computer are called "umfa". Casper takes both from the disc's
# label ("kubuntu"), whatever casper.conf says, unless FLAVOUR is set there too.
# FLAVOUR keeps the value it gets from the label, so nothing else behaves anew
unmkinitramfs "$initrd" "$unpacked"
conf="$(find "$unpacked" -path '*/etc/casper.conf' -print -quit)"
[[ -n "$conf" ]] || { echo "No etc/casper.conf in the live initrd" >&2; exit 1; }
mkdir -p "$extra/etc"
grep -vE '^[[:space:]]*(export[[:space:]]+)?(USERNAME|HOST|FLAVOUR)=' "$conf" >"$extra/etc/casper.conf" || true
printf 'export USERNAME="umfa"\nexport HOST="umfa"\nexport FLAVOUR="Kubuntu"\n' >>"$extra/etc/casper.conf"

# The kernel needs the next archive to start on a 4-byte boundary
truncate -s "%4" "$initrd"
(cd "$extra" && find . -mindepth 1 | sort | cpio -o -H newc -R 0:0 --quiet) >> "$initrd"
