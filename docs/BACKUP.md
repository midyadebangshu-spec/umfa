# Umfa Backup: plan (2026-12-26; all 4 steps written; not yet in a built image)

Copies a person's own files to a USB drive or second disk, and brings them back.
Restore (`apps/umfa-restore`) covers the system only; this covers Home. QML
screens, Rust backend, `apps/umfa-backup/{core,gui}`.

## What version 1 does
- Choose a drive once, then **Back up now**, with progress and cancel.
- Back up by itself once a day while the drive is plugged in.
- Say when the last backup was, and remind after 30 days without one.
- Bring back one file, a folder or everything, from a chosen date.

Not in version 1: network or online storage, more than one drive, system files,
disk images, moving files over from Windows.

## What is copied
All of Home, except what can be made or fetched again:

| Left out | Why |
|---|---|
| `~/.cache`, `~/.var/app/*/cache` | Remade when needed |
| Trash | Thrown away on purpose |
| `~/.local/share/flatpak` | Apps, downloaded again from the Store |

The rest of `~/.var/app` is **kept**: Flatpak apps store their data there,
Thunderbird's mail among it.

## Engine: restic
`restic` 0.18.1 is in Ubuntu 26.04. The app runs it and reads its
JSON output.

- Its store is ordinary files, so the usual USB formats (exFAT, FAT32) should
  do. **To be tried.**
- Each backup adds only what changed, and every date can still be restored.
- It checks what it reads back.
- Cost: the files on the drive cannot be opened by hand. Restoring needs Umfa
  Backup, or restic on another computer.

Turned down: copying plain folders with `rsync` (older versions need a drive
format most USB drives do not have, and there is no password), and shipping an
existing backup app (less work, not Umfa's look).

## Password
Restic can work with or without one (`--insecure-no-password`, from 0.17).

- **Decided (2026-12-26):** a switch at setup, on unless turned off. A lost drive
  then shows nothing.
- The computer remembers it, so daily backups do not ask. It is needed to
  restore on another computer, so setup says to write it down.
- A forgotten password cannot be reset.

## Screens
| Screen | Holds |
|---|---|
| Set up | The drive, the password switch, what is left out |
| Home | Last backup, the drive, **Back up now**, the every-day switch |
| Bring back | Dates, the files of that date, **Bring back** |

How far a backup or a restore has come, what it is on, and **Stop** show on the
screen that started it. Files brought back go into a new folder,
`Restored <date>`, so nothing is written over.

Offered as a backup drive: any of 2 GB or more that is not the system's own disk,
formatted ext3, ext4, Btrfs, XFS, exFAT, FAT32 or NTFS. An ext4 drive that only
the administrator may write to is refused in plain words; Backup cannot yet fix
that itself.

The chosen drive and its password are in `~/.config/umfa-backup`, readable only
by the person. **Use another drive** forgets the password and leaves the backups
on the old drive.

## By itself
`umfa-backup.timer` (a systemd user timer) runs `umfa-backup-daily` five minutes
after login and then every hour.

- With the switch on (it starts on) and the drive plugged in, it backs up when
  the last backup is 20 hours old or more: once a day, without the hour creeping.
- A drive it had to open is closed again afterwards. It never asks for a
  password on screen, so an internal disk that needs one has to be opened first,
  by opening Backup.
- A failed backup is said in a desktop notice, at most once a day.
- After 30 days without a backup it reminds, then once a week. This happens with
  the switch off too.
- It and the app cannot back up at the same time.

## Rules
- Runs as the person, never as administrator.
- Keeps 7 daily, 4 weekly and 12 monthly backups, and drops the rest. While
  there is room, restic keeps the very first one too.
- A full or unwritable drive is said in plain words, and nothing is deleted to
  make room beyond the rule above.
- Nothing leaves the computer.

## Order of work
1. **Built:** `core` (set up, back up, list, restore, tidy), tested on folders
   with restic 0.18.1.
2. **Built:** the screens. `preview.sh` shows them with made-up drives and files.
   **Not yet tried with a real drive.**
3. **Built:** the daily backup and the reminder. **The timer has not run on a
   real system.**
4. **Written:** `restic`, both programs, the menu entry and the timer are in the
   image build. The boot test, with `diagnose` on, plugs in a virtual USB stick,
   formats it exFAT, runs the timer's service on it and reads the backup back
   (`scripts/boot-backup.sh`). **No image has been built or booted with this.**

## Sources
- [restic in Ubuntu 26.04](https://packages.ubuntu.com/resolute/restic)
- [restic: preparing a new repository](https://restic.readthedocs.io/en/v0.18.0/030_preparing_a_new_repo.html)
