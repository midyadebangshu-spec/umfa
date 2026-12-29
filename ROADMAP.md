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

The aim: the phone and the computer act as one, as in Apple's ecosystem. The
Umfa Phone app is not built. Android first (iOS is heavily restricted by Apple).

How they connect: KDE Connect (open protocol). The two find each other on the
same Wi-Fi, are paired once by accepting on both, and talk directly over an
encrypted link, with no company server. Away from that network it does not work
without something like a VPN. KDE Connect is in the image and Quick Settings has
a Phone tile; not tried here with a real phone.

### 5.1 Try what is there (no Umfa phone app yet)

- Pair a real phone using KDE's own Android app.
- "Send to phone" in Dolphin and Photos.
- Ring the phone from the computer, and the computer from the phone.
- Note what breaks or is hard to understand.
- Checklist: `docs/PHONE-TEST.md`.

### 5.2 Umfa Phone app

- Build it from KDE Connect's Android app, changed: it is GPL, as Umfa is, so
  its source goes with every copy. Writing our own would be much more work.
  Its screens are written in Jetpack Compose. Code plan: `docs/PHONE-APP.md`.
- Pairing in about a minute: the computer shows a code, the phone scans it.
- Files and notifications, working every time; read and reply to texts.
- Shared clipboard (phone to computer often needs a tap, as Android limits it),
  media remote, remote mouse and keyboard.

### 5.3 Photos

- New phone photos appear in Umfa Photos over home Wi-Fi.
- Deleting a photo on the phone does not delete it on the computer.
- Test on real phones: Android may delay background work to save battery.

### 5.4 Find my phone and computer

- "Last seen": the phone remembers where it was when it last reached the
  computer, and keeps that on the phone only.
- A lost phone away from home: point people to Android's own find service.

### 5.5 Camera and screen

- Phone as the webcam.
- The phone's screen in a window.

### 5.6 Later

- A folder kept the same on both.
- A tablet as a second screen.
- Calls through the computer over Bluetooth.

### Not for now

- A Umfa account and cloud: servers to run, pay for and protect. If it comes,
  look at self-hosted Nextcloud-style services before writing a cloud.
- Finding a lost laptop away from home: it needs a server and a location
  service, only works while the laptop is on and online, and a thief can
  reinstall it. Disk encryption protects the files.
- Switching on the phone's hotspot from the computer: Android does not let an
  ordinary app do it.
- Handoff inside apps: every app would have to support it. Sending a web page
  to the computer covers much of it.
- Watch and earbud tricks: they depend on controlling the hardware.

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
built. The plan is in `docs/BRING-FILES.md`; installing beside Windows still has
to be tested.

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

## Filling in forms (added 27 December 2026)

Built in Umfa Documents (`docs/DOCUMENTS.md`, "Forms as built"), tried only with
made-up forms. Left to do:

- Try it with real forms (tax, bank, school) before saying it works. Some
  government forms use XFA, which Poppler cannot fill; the app says so.

Until that is done Okular stays in the image, for forms.

## For the future: task cards for terminal tools (added 27 December 2026)

A simple screen for one job of a terminal program, so nobody has to type the
command. Not started. Build it after installing has been tested. The plan:
`docs/TOOL-CARDS.md`.

1. A card is a small description file: the program, a few fields (file, choice,
   slider, tick) and how they make the command. One QML screen draws any card.
2. A card is one job, not a whole program. AI may draft one from the program's
   help; a person checks it before it ships. No card is made automatically.
   After version 1, an **Advanced** form reads the help of a tool the person
   installed; it cannot protect files as cards do (added 28 December 2026).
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

### A small model to help the Advanced form (added 28 December 2026)

Not tested yet. The model **chooses and explains, and never writes a command**:
it picks the options most people need, rewords their help lines, and matches a
request ("resume a broken download") to an option. It may answer only with
options that are in the tool's help. The original line stays visible and the
warning stays. Optional download, off by default, runs on the computer. Cards
for popular tools are drafted while Umfa is built and checked by a person, so
they need no model on the user's computer.

Models to try (sizes and licences from Ollama's library, 28 December 2026):

| Model | Size | Licence | Note |
|---|---|---|---|
| Qwen3 0.6B (`qwen3:0.6b`) | 0.52 GB | Apache 2.0 | The lightest |
| Qwen3 1.7B (`qwen3:1.7b`) | 1.36 GB | Apache 2.0 | |
| Llama 3.2 1B (`llama3.2:1b`) | 1.3 GB | Meta's own, with conditions | Already on the development PC |
| Granite 4 350M (`granite4:350m`) | 0.71 GB | Apache 2.0 | Spare, if small matters most |
| Qwen3.5 0.8B (`qwen3.5:0.8b`) | 1.32 GB | Apache 2.0 | Needs Ollama 0.30 or newer (the PC has 0.14.1) |

The test: give each model the help of `curl` and `rsync`; it picks the common
options and matches plain requests. Write the answer key first. Record right
answers, time and memory, on the 4 GB development PC. No command is run. If none
does well, the plain options form stays.

## For the future: Umfa Help (added 27 December 2026)

The troubleshooting app: shows where sound, internet, disk space or updates go
wrong, fixes it, and checks again. Designed (`design/help/`). Versions 1.0 to
2.1 are written, not yet run on Umfa. Versions and what it reuses: `docs/HELP.md`.
