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

## For the future: speed and standing out (added 26 December 2026)

Nothing here is started unless noted. Lead with running well on a modest PC and
being able to undo anything.

### Speed
1. Measure first, in the boot test: startup time, idle memory, how long apps take to open.
2. Compressed memory swap (zram), for 4 GB computers.
3. Fewer background services: check KDE's file indexer and the update and mail helpers.
4. Pick the Lite visual level automatically on weak hardware.
5. Lighten our own apps. Search, for one, rereads the home folder on every open.

### Standing out
- Runs well on a 4 GB PC (not measured yet).
- Undo anything: restore from a snapshot in one click (needs Phase 2).
- Coming from Windows: an `.exe` gets a clear answer (`apps/umfa-winhelper`, unfinished).
- One store for everything (built, not in the image).
- One search box for apps, files, sums and units (not tested in Plasma).
- Private by default (to be verified on the image).
- On-device AI later, if at all: it works against running light.

## For the future: Windows apps (added 26 December 2026)

Wine is preinstalled. Do not list every Windows app in the store: each failure
would look like Umfa's fault.

1. A search for a Windows program shows the Linux alternative first.
2. The Windows version is offered only from a short list we have tested
   ourselves on Umfa's Wine. Start with about ten that people ask for most.
3. Pick candidates from [WineHQ's AppDB](https://appdb.winehq.org/) (recent
   Platinum or Gold reports). Reports are users' own, tied to a Wine version and
   often old. Link to AppDB; do not copy its data unless its terms allow it.
   [ProtonDB](https://www.protondb.com/) helps for games (Steam's Wine).

What is known about file types:

- `.exe` and `.msi` usually install; whether the program then works varies.
- `.msix` and `.appx` (much of the Microsoft Store) mostly do not install yet.
  Check Wine's current support before relying on this.
- Winget itself is for Windows. Its community list
  ([winget-pkgs](https://github.com/microsoft/winget-pkgs/), MIT) could be read
  for publishers' installer links.
