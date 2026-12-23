# Umfa roadmap

## Phase 0: Prototype (week 1-2)
- Cubic build on Kubuntu LTS, boots in a VM, installs.
- Snap removed, Flathub enabled, Discover shows Flatpak apps.

## Phase 1: Identity
- Logo, wallpapers, icon/cursor/colour scheme, Plymouth + GRUB theme, SDDM theme.
- `os-release`, installer slideshow, Welcome app (layout picker: Windows-like / macOS-like).

## Phase 2: Safety and hardware
- Btrfs subvolumes (`@`, `@home`, `@snapshots`), Snapper timeline + pre/post-update snapshots, grub-btrfs boot-into-snapshot.
- Proprietary drivers offered at install (NVIDIA), codecs, firmware.
- Firewall on, unattended security updates.

## Phase 3: Reproducible builds
- Move from Cubic to a scripted build in CI (live-build or custom xorriso pipeline).
- Own apt repository (signed) hosting `umfa-*` packages so users get updates.
- Test matrix: UEFI, Secure Boot, NVIDIA, AMD, Intel, VM.

## Phase 4: Umfa Store
- Start with KDE Discover + Flathub (this already is the "Play Store").
- Note: no single catalogue contains every Linux app. Realistic coverage = Flathub (Flatpak) + Ubuntu repos (apt, via PackageKit) + AppImage.
- Later: a custom curated front-end (editor picks, categories, ratings) over Flathub's AppStream metadata.

## Phase 5: Umfa ecosystem
- Umfa Phone app (Android first; iOS is heavily restricted by Apple).
- Build on KDE Connect (open protocol, GPL) for notifications, clipboard, file transfer, remote input, phone-as-media-remote.
- Then: photo/file sync, "continuity" features, a Umfa account (consider self-hosted Nextcloud-style services rather than writing a cloud from scratch).
- Check licence obligations (GPL) before forking.
