#!/usr/bin/env bash
# Append the Umfa boot splash to an initrd. Usage: initrd-splash.sh INITRD THEME_DIR
set -euo pipefail
initrd="$(realpath "$1")"
theme="$(realpath "$2")"
extra="$(mktemp -d)"
trap 'rm -rf "$extra"' EXIT
mkdir -p "$extra/usr/share/plymouth/themes/umfa" "$extra/etc/plymouth"
cp "$theme"/* "$extra/usr/share/plymouth/themes/umfa/"
printf '[Daemon]\nTheme=umfa\n' > "$extra/etc/plymouth/plymouthd.conf"
# The kernel needs the next archive to start on a 4-byte boundary
truncate -s "%4" "$initrd"
(cd "$extra" && find . -mindepth 1 | sort | cpio -o -H newc -R 0:0 --quiet) >> "$initrd"
