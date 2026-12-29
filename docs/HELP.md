# Umfa Help: plan

The troubleshooting app. Design: `design/help/`. Planned on 27 December 2026.
**Versions 1.0, 1.1, 1.2 and 2.0 are written** (`apps/umfa-help`), and have not
run on Umfa. What was tried on the development PC:

| Check | Tried | Not tried |
|---|---|---|
| Sound | fixes on a private copy of the sound system, pretend speakers | restarting the service, a real sound card |
| Microphone | mute, level, one app's mute and record-and-play on a private copy, pretend microphone | a real microphone, switching a card on |
| Internet | reading this PC; screens with pretend faults | every fix, real Wi-Fi |
| Disk space | removing from a made-up home folder | clearing update files, unused Flatpak parts |
| Updates | reading this PC; screens with pretend faults | finishing an update, the password box |
| Printer | reading this PC's two printers; screens with pretend faults | every fix, a test page |
| Bluetooth, camera, USB drive | screens with pretend faults | reading real hardware, every fix |
| Screen | screens with pretend faults | reading or changing a real screen |
| Speed | reading this PC; switching a made-up startup entry off and on; screens with pretend faults | closing a real app, changing the power setting |
| Apps | listing this PC's apps; opening a made-to-fail app; resetting a made-up settings folder | repair (deb or Flatpak), closing a running app, a Flatpak app |
| Video and music | made-up whole, damaged, unfinished and empty files; the file chooser (GNOME's) | playing with Videos, changing which app opens a kind of file, the KDE chooser |
| Drivers | reading this PC, which needs none | a computer that needs one, installing |
| Health | reading this PC's disk and temperature; the daily check, with nothing to tell; screens and buttons with made-up faults | a failing disk, a battery, finding or installing firmware, the notice itself |
| Report | saved for real, holds no names of networks, files or people | |

## To do better than Windows

Windows moved many of its old troubleshooters into the Get Help app and is
dropping others. Umfa Help should:

1. **Show where it breaks**, as a path (computer → Wi-Fi → router → internet).
2. **Check again after every fix** and say whether it worked.
3. **Let a fix be undone**, with a restore point first when it changes the system.
4. **Need no account and send nothing about the person.** It works offline; only
   the internet check has to reach outside.
5. **Never delete anything that was not ticked.**
6. **Say when it cannot fix something**, list what to try, and save a report as a
   file that can be shown to someone.

Plain rules decide what is wrong, not AI (`AI-FEATURES.md`).

## Versions

Each version ships when its checks pass the tests below. No dates.

### 1.0: the four in the design

| Problem | Causes it finds | What it offers |
|---|---|---|
| No sound | muted, volume at zero, wrong output, one app muted, sound service stopped, no sound device | unmute, switch output, restart the service, play a test sound |
| No internet | airplane mode, Wi-Fi off, not joined, no address, router silent, internet not reached, names not found | switch on, join again, turn Private DNS off; otherwise steps for the router |
| Disk nearly full | Bin, app caches, unused Flatpak parts, downloaded packages, installers in Downloads | ticked list; the person's own files start unticked |
| Update stuck | stopped halfway, broken package, another updater running, no space | finish it, repair it, wait, or go back with Restore |

Plus the overview, "Check again", and "Save a report".

Old restore points are left to Restore: their size cannot be told cheaply, and
the oldest are cleared by themselves.

### 1.1: things that are plugged in

Bluetooth, printers (paused printer, stuck job), microphone and camera, a USB
drive that does not show, a second screen or wrong screen size.

### 1.2: apps and speed

An app that will not open (repair it, or reset its settings and keep a copy), a
slow computer (from Monitor: what is busy, what starts by itself), a missing
driver, a video or song that will not play.

- **Apps:** the person picks the app. Help can open it and watch a few seconds,
  to see what it says when it fails. Settings are reset for Store apps only, and
  moved aside, never deleted. Repair installs the same app again, so it needs the
  internet. The report names the app.
- **Speed:** it looks at one moment, so it is best opened while the computer is
  slow. Only the person's own startup entries are listed, not the system's.
- **Drivers:** Ubuntu's own tool chooses and installs, with a restore point first
  where there is one. There is no Undo; that is Restore's job.

### 2.0: warn before it breaks

A failing disk (then offer a backup), a worn battery, overheating, firmware
updates (contacted only when asked). One quiet check a day and at most one
notice.

- **One Health page** holds all four, side by side.
- **Disk:** what the disk reports of itself. Some USB and virtual disks report
  nothing, and then Help says it cannot tell.
- **Battery:** worn means it holds under 70% of what it held when new.
- **Heat:** the processor at 90°C or more, read twice a second apart.
- **Daily check:** `umfa-help-watch`, run by a user timer, on unless switched off
  on the Health page. The same warning comes back after a day for a failing disk,
  a week for heat, two for firmware and a month for the others.
- **Firmware:** `fwupd`. Ubuntu's own timer that fetches firmware news is masked,
  so nothing is fetched until "Look for firmware updates" is pressed.

### 2.1: when the computer will not start

Start an earlier restore point from the boot menu, repair the boot menu from the
Umfa USB stick, and test the memory.

- **Earlier days:** "Go back to an earlier day" in the boot menu
  (`overlay/etc/grub.d/15_umfa_restore`). It runs from the startup image, before
  the system: a numbered list of the newest twelve restore points, then "y" to
  confirm. It does what the Restore app does, so Files stay and it can be undone
  there. Only on a disk laid out by Umfa. An encrypted disk asks for its password
  first, as at any start.
- **The boot menu shows for 3 seconds at every start.** Without this, Ubuntu on
  Btrfs with UEFI waits 30 seconds each time.
- **Repair:** from the USB stick, Help's Startup page installs GRUB again and
  writes its menu. It takes no disk from the screen: it goes ahead only when it
  finds exactly one system. A locked disk is unlocked in Files first.
- **Memory:** memtest86+, chosen from the boot menu. It does not start with
  Secure Boot on. Help cannot start it for the person: on Btrfs, GRUB cannot
  clear a "once only" choice, so the test would start every time.

### Get help on a right click

Offered where Help has a page for what was clicked. It opens Help there, with
the thing already picked.

| Where | What opens |
|---|---|
| An app in the Apps menu (also the keyboard's menu key) | Apps, about that app |
| Wi-Fi, Bluetooth or volume in Quick Settings | Internet, Bluetooth, Sound |
| The Quick Settings button on the deck | the overview |
| An app's icon on the deck | Apps, about that app |
| A video or song in Files or on the desktop | Playback, about that file |

`umfa-help --about=<page>`, `--about=apps:<app>` or `--about=media <file>` does
the same.

Plasma draws the menu of the deck's app icons from each app's own menu entry,
which updates write over. So no app's file is changed: `umfa-help-helper
deck-menus` keeps copies with the one action added in
`/var/lib/umfa/deck/applications`, read before the originals, and a systemd path
unit makes them again when apps are added or removed. An app installed for one
person only does not get it.

### Uninstall on a right click

The same two menus, the Apps menu and the deck's icons, offer **Uninstall** for
an app that can be taken off. `umfa-uninstall` (`apps/umfa-store/uninstall`)
asks first, then removes it the way the Store does: nothing that would take
something else with it, and the files in Home stay. It is not offered for
Umfa's own apps, Files, System Settings, the screenshot tool or Plasma's parts,
nor for snaps.

### Later, each needs a decision first

- Type the problem in your own words to find the right check (a search, not a
  chat bot).
- Let someone you trust see your screen. This goes over the internet.

## What we reuse

**Run as programs**, so no code is copied:

| For | Tool |
|---|---|
| Sound | `wpctl` (PipeWire) |
| Internet | `nmcli`, `rfkill` |
| Updates | `dpkg`, `apt-get`, PackageKit, `flatpak` |
| Bluetooth, printers, drives | `bluetoothctl`, CUPS, udisks |
| Disk and battery health | udisks (SMART), UPower |
| Firmware, drivers | `fwupd`, `ubuntu-drivers` |

Check that each is in the image before relying on it.

**From our own apps:** the volume and Wi-Fi code (`umfa-quick`, `umfa-settings`),
the small `pkexec` helper pattern (Private DNS), restore points (`umfa-restore`),
what is busy (`umfa-monitor`), the daily notice (`umfa-backup`).

**Open-source projects looked at:**

| Project | Licence | Use |
|---|---|---|
| [mintreport](https://github.com/linuxmint/mintreport) (Linux Mint) | GPL-3+, Python | The idea of one folder per check. No code: our backends are Rust |
| [czkawka_core](https://docs.rs/czkawka_core) | MIT, Rust | Possible for "biggest files", if our own few lines are not enough |

No project found does the whole job well enough to build on. That was a short
search, not a survey. Umfa is GPL 3 or later (`LICENSE`), so code may be copied
in only if its licence allows that.

## How it is built

- `apps/umfa-help/`, Rust (`core`) and QML (`gui`), like the other apps.
- Each check is its own file: **look** (changes nothing, no password), **fix**,
  then look again.
- Fixes that need administrator rights go through one small helper with a fixed
  list of actions. It never runs a command it is given.

## Testing

The boot test breaks each thing on purpose, then expects Help to find it and fix
it: mute the sound and microphone, switch off the network, stop an update halfway,
pause a printer, leave a drive unopened, and empty the Bin. It does not fill the
disk yet.
For 1.2 it asks Help about a damaged file and a whole one, an app whose program
is gone and ONLYOFFICE, and switches a made-up startup entry off. It does not
repair an app or install a driver. For 2.0 it runs the daily check and looks at
the Health page; a virtual machine has no disk health, battery or firmware to
update. For 2.1 it restores on a Btrfs disk made for the test, through the boot
menu's own program. It does not start a computer from the boot menu entry, repair
a real boot menu, or run the memory test: those need an installed system.
A virtual machine cannot stand in for real Wi-Fi, Bluetooth, printers or
batteries; those need real computers. The boot test stands in a printer that is
not there and a USB stick, and mutes the microphone.

Updates and restore points can only be proven on an installed system, so that
comes first.
