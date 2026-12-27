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

## For the future: Windows apps (added 26 December 2026, changed 27 December 2026)

Wine is preinstalled. Not built.

Decided 27 December 2026, in place of "only a short list we have tested": testing
takes too long, so the store shows Windows apps with WineHQ's rating as it is,
and every rating can be installed, Garbage too. The known cost: some apps will
not install or open, and people may blame Umfa.

1. A search for a Windows program shows the Linux alternative first.
2. Each rating has plain words beside it. The wording below is from memory:
   check it against WineHQ's definitions.

   | Rating | Shown as |
   |---|---|
   | Platinum | Works like on Windows |
   | Gold | Works after some setting up |
   | Silver | Small faults, fine for everyday use |
   | Bronze | Noticeable faults |
   | Garbage | Doesn't work |

3. A warning with every app: it is made for Windows, runs through Wine, can open
   your files like any program, and the reports are users' own, may be old and
   may not match this computer. No "Tested by Umfa" line.
4. For Garbage, ask once more before installing.

To solve before building:

- **Ratings.** [WineHQ's AppDB](https://appdb.winehq.org/) blocks automated
  readers, and its terms for copying are not known. Ask WineHQ; until they agree,
  link to AppDB and do not copy it. [ProtonDB](https://www.protondb.com/) helps
  for games (Steam's Wine).
- **Downloads.** From the publisher, never from us. Winget itself is for Windows,
  but its community list
  ([winget-pkgs](https://github.com/microsoft/winget-pkgs/), MIT) could be read
  for installer addresses and checksums.
- **Installing.** Hand the file to `apps/umfa-winhelper`.
- **Uninstalling.** Umfa's uninstaller does not handle Windows apps.
- **Apps with no rating.** Not decided.

What is known about file types:

- `.exe` and `.msi` usually install; whether the program then works varies.
- `.msix` and `.appx` (much of the Microsoft Store) mostly do not install yet.
  Check Wine's current support before relying on this.

## For the future: bring my files (added 26 December 2026)

Someone with another system on their PC installs Umfa and keeps their data. Not
built. Build it after installing has been tested.

1. Install beside the old system, never erasing by default. The installer can
   do this; it is not yet tested with Umfa.
2. The welcome screens find the old files and offer "Bring my files", with a
   tick for each kind. Originals stay until the person is happy.
3. Comes across: documents, photos, music, videos, browser bookmarks, Firefox
   saved passwords (copy the profile).
4. Does not: Chrome or Edge saved passwords (export them in the old system
   first) and installed programs.

To handle, and to verify when building:

- BitLocker-encrypted Windows drives need the recovery key, or encryption off.
- Copying needs room for a second set of the files.
- A Windows that was not fully shut down (Fast Startup, hibernation) is unsafe
  to change.
- Resizing a disk can go wrong: still ask for a backup.

Another Linux is easier than Windows. Leave macOS out.

## For the future: filling in forms (added 27 December 2026)

Umfa Documents (`apps/umfa-documents`) reads, marks up and prints PDF files. It
cannot fill them in yet. Not started.

1. Show a form's fields on the page: text boxes, tick boxes, choices.
2. Type into them, move between them with Tab, and save without losing the
   original.
3. Try it with real forms (tax, bank, school) before saying it works. Some
   government forms use XFA, which Poppler cannot fill; say so to the person.

Until then Okular stays in the image, for forms.

## For the future: task cards for terminal tools (added 27 December 2026)

A simple screen for one job of a terminal program, so nobody has to type the
command. Not started. Build it after installing has been tested.

1. A card is a small description file: the program, a few fields (file, choice,
   slider, tick) and how they make the command. One QML screen draws any card.
2. A card is one job, not a whole program. AI may draft one from the program's
   help; a person checks it before it ships. No screens made automatically.
3. Start with about ten tools. Where a good app already exists (HandBrake for
   video), the Store offers that first.
4. Shows the exact command. Runs without a shell and never as administrator.
   Asks before writing over a file.
5. Check the [Fig autocomplete specs](https://github.com/withfig/autocomplete)
   for a head start on drafts (licence and upkeep not checked).

First card, "Convert a video" (`ffmpeg`): input file, format (H.264 to start
with), quality, output file, the command shown, one Convert button.

- Say "Quality" with "smaller file" and "better picture" at the ends of the
  slider, not "CRF". In `ffmpeg` a lower number is better quality.
- If the output file exists, `ffmpeg` waits for a typed answer: ask on the
  screen first, or the card hangs.
- Show progress and a Cancel button.

## For the future: Umfa Help (added 27 December 2026)

The troubleshooting app: shows where sound, internet, disk space or updates go
wrong, fixes it, and checks again. Designed (`design/help/`). Versions 1.0 to
2.1 are written, not yet run on Umfa. Versions and what it reuses: `docs/HELP.md`.
