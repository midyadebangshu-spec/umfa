# Umfa Help: plan

The troubleshooting app. Design: `design/help/`. Planned on 27 December 2026.
**Version 1.0 is written** (`apps/umfa-help`), and has not run on Umfa. What was
tried on the development PC:

| Check | Tried | Not tried |
|---|---|---|
| Sound | fixes on a private copy of the sound system, pretend speakers | restarting the service, a real sound card |
| Internet | reading this PC; screens with pretend faults | every fix, real Wi-Fi |
| Disk space | removing from a made-up home folder | clearing update files, unused Flatpak parts |
| Updates | reading this PC; screens with pretend faults | finishing an update, the password box |
| Report | saved for real, holds no names | |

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

### 2.0: warn before it breaks

A failing disk (then offer a backup), a worn battery, overheating, firmware
updates (contacted only when asked). One quiet check a day and at most one
notice.

### 2.1: when the computer will not start

Start an earlier restore point from the boot menu, repair the boot menu from the
Umfa USB stick, and test the memory.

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
search, not a survey. Umfa has no licence file yet: choose one before copying any
GPL code.

## How it is built

- `apps/umfa-help/`, Rust (`core`) and QML (`gui`), like the other apps.
- Each check is its own file: **look** (changes nothing, no password), **fix**,
  then look again.
- Fixes that need administrator rights go through one small helper with a fixed
  list of actions. It never runs a command it is given.

## Testing

The boot test breaks each thing on purpose, then expects Help to find it and fix
it: mute the sound, switch off the network, stop an update halfway, and empty the
Bin. It does not fill the disk yet.
A virtual machine cannot stand in for real Wi-Fi, Bluetooth, printers or
batteries; those need real computers.

Updates and restore points can only be proven on an installed system, so that
comes first.
