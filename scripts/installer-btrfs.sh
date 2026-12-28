#!/usr/bin/env bash
# Make the installer use Btrfs, with the subvolumes that Restore expects.
# Runs inside the image. Set ROOT=/some/dir to work under that prefix (testing).
set -euo pipefail
dir="${ROOT:-}/etc/calamares/modules"

[[ -f "$dir/mount.conf" ]] || { echo "The installer's mount.conf is not in $dir" >&2; exit 1; }
# Debian ships no partition.conf, so Calamares would use what is built into it.
# luks1: GRUB must open an encrypted disk, and Debian's cannot open the newer kind
# as it is usually made
[[ -f "$dir/partition.conf" ]] || cat > "$dir/partition.conf" <<'CONF'
---
efi:
    mountPoint: "/boot/efi"
    recommendedSize: 300MiB
    minimumSize: 100MiB
    label: "EFI"
userSwapChoices:
    - none
    - file
initialSwapChoice: file
luksGeneration: luks1
initialPartitioningChoice: none
CONF

# Put `text` in place of a top-level key and whatever is listed under it
set_key() { # file key text
  local file="$1" key="$2" text="$3" new
  new="$(awk -v key="$key:" '
    skipping && /^([[:space:]]|#|-[[:space:]]|-$|$)/ { next }
    { skipping = 0 }
    index($0, key) == 1 { skipping = 1; next }
    { print }
  ' "$file")"
  printf '%s\n%s\n' "$new" "$text" > "$file"
}

set_key "$dir/partition.conf" defaultFileSystemType 'defaultFileSystemType: "btrfs"'
set_key "$dir/partition.conf" availableFileSystemTypes 'availableFileSystemTypes: ["btrfs", "ext4"]'
set_key "$dir/mount.conf" btrfsSubvolumes 'btrfsSubvolumes:
    - mountPoint: /
      subvolume: /@
    - mountPoint: /home
      subvolume: /@home
    - mountPoint: /.snapshots
      subvolume: /@snapshots
    - mountPoint: /var/log
      subvolume: /@log'
set_key "$dir/mount.conf" btrfsSwapSubvolume 'btrfsSwapSubvolume: /@swap'

# In the build log, to check by eye
for name in partition mount; do
  echo "----- $name.conf"
  cat "$dir/$name.conf"
done
