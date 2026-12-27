# Bring my files: plan (2026-12-27; steps 1 to 3 built)

Someone installs Umfa beside Windows, or plugs in the drive of an old computer,
and gets their own files into Umfa. QML screen, Rust backend,
`apps/umfa-bring/{core,gui}`.

**One rule: the old drive is only ever read.** It is opened read-only, so
nothing on it can be harmed, even when Windows was not fully shut down.

## What version 1 does
- Finds Windows on this computer or on a plugged-in drive.
- Offers the folders of other drives (D:, E:) too.
- Shows each person's files by kind with their size, and ticks to choose.
- Copies them, with progress and **Stop**. Starting again carries on.
- Ends with a list of what did not come across, and why.

Not in version 1: another Linux (step 6), macOS, mail, installed programs,
Wi-Fi and other saved passwords, another computer over the network.

## What comes across

| Kind | From, in `Users\<name>` | To |
|---|---|---|
| Documents | `Documents` | Documents |
| Photos | `Pictures` | Pictures |
| Music, videos | `Music`, `Videos` | Music, Videos |
| Desktop, downloads | `Desktop`, `Downloads` | the same |
| Browser bookmarks | Firefox, Chrome, Edge, Brave | see below |
| Firefox passwords | the Firefox profile | Firefox |

With OneDrive, Desktop, Documents and Pictures may be inside `OneDrive\`
instead. Look in both.

- Nothing is written over. A file with the same name and different contents
  keeps both; an identical one is skipped. Dates are kept.
- Left behind: `AppData`, the Recycle Bin, shortcuts (`.lnk`), `desktop.ini`,
  `Thumbs.db`, Office's `~$` lock files and Windows' folder links.
- Other folders of theirs (and loose files in OneDrive) are not copied, but are
  listed by name.
- A name too long for Umfa (long Bengali or Hindi names can be) is shortened
  and listed.
- Free space is checked before copying starts, not halfway.

### Other drives (D:, E:)
Many people keep files there, so each folder at the top of such a drive is
offered, with its size. None is ticked to begin with: they can be very large.

- Loose files at the top of the drive are one more tick.
- Left out: Windows' own folders, installed programs (`Program Files`,
  `WindowsApps`, `XboxGames`), the Recycle Bin and page files.
- They go into a folder of Home named after the drive, such as `Data/Films`.

### Browsers
- **Firefox:** into an unused profile only, copy `places.sqlite` and
  `favicons.sqlite` (bookmarks, history), and `key4.db` with `logins.json`
  (passwords; [Mozilla says both are needed](https://support.mozilla.org/en-US/kb/recovering-important-data-from-an-old-profile)).
  Unused means Umfa's Firefox has no saved passwords, no bookmarks but
  Mozilla's own and at most 20 visits. What was there is kept in
  `before-bring` in the profile. Firefox must be closed.
- **Firefox here already in use:** its bookmarks go into a file in Documents,
  and the screen says to export the passwords on the old computer.
- **Firefox here never opened:** there is no profile yet. The tick screen says
  to open it once and close it, for the passwords.
- **Chrome, Edge, Brave:** their bookmarks go into the same file, with how to
  import it in Firefox. Their saved passwords cannot be read: export them in
  Windows first.

Firefox itself is not changed (`ROADMAP.md`, decisions).

## Things that stop it, and what the screen says

| Case | What happens |
|---|---|
| **Drive encrypted (BitLocker).** Windows 11 24H2 turns this on by itself on [many new installs](https://www.tomshardware.com/software/windows/windows-11-24h2-will-enable-bitlocker-encryption-for-everyone-happens-on-both-clean-installs-and-reinstalls) | Ask for the 48-digit recovery key and say where to find it (the Microsoft account). Without it, nothing can be read |
| **Windows asleep or Fast Startup on** | Files still [open read-only](https://manpages.ubuntu.com/manpages/resolute/man8/ntfs-3g.8.html). Say the newest changes may be missing: shut Windows down fully |
| **OneDrive files kept online only** | They are not on the drive. Count them and say to download them in Windows ("Always keep on this device") |
| Files encrypted one by one, or damaged | Skip, list, carry on |
| Several Windows users | Ask whose files. Linux ignores Windows' own permissions, so this needs the administrator password |

## Installing beside Windows comes first

The feature is no use if installing loses Windows, and this has not been tried
with Umfa. To be checked on a real machine, and said in the installer:

- Get the BitLocker recovery key **before** installing. Changing how the PC
  starts can make Windows ask for it.
- An encrypted Windows drive probably cannot be shrunk by Umfa's installer.
  Make room from inside Windows (Disk Management) first.
- Take a backup before changing the disk.
- **Erase the disk** removes the files for good. Say so plainly beside it.

## Screens
| Screen | Holds |
|---|---|
| Found | The Windows drives, and **Look inside**, which opens them all |
| Who | Only if several people have files |
| Unlock | Only if encrypted: the recovery key (step 4) |
| Choose | A tick and size for each kind and each other drive's folder, free space, **Copy** |
| Copying | How far, what it is on, **Stop** |
| Done | What came, what did not, how to import bookmarks |

Reached from the apps menu at any time, and from the last screen of the
first-run welcome, which gets a **Bring my files** row when a Windows drive is
seen. (A row, not a step of its own.)

## How it works
- `lsblk` finds NTFS and BitLocker drives without a password. Windows' own
  start-up and repair partitions are passed over.
- `udisksctl` unlocks and opens the drive read-only. The system asks for the
  administrator password for an internal drive.
- Each file is copied under a temporary name, then renamed, so a stopped copy
  leaves no half files.
- Nothing is sent anywhere.

## Tried so far
On the development PC (Ubuntu 24.04), with the built app and two small NTFS
images holding made-up files: the drives appear when attached, open read-only
(with the kernel's `ntfs3` driver), copy with their dates, and close again.
Bengali names over 255 bytes can be read, and are shortened. No real Windows
drive has been used, and no password was asked for, as the images are the
person's own.

The Firefox copy was tried with a real Firefox 151 and throwaway profiles: a
made-up bookmark and password, brought into an unused profile, showed up and
read back. Both profiles were made on Linux.

## Steps
| Step | What | Can be tested with |
|---|---|---|
| 1 | Engine: find people, measure, copy, report | Made-up folders, on the development PC |
| 2 | Screen, menu entry, first-run step | A made-up NTFS drive image |
| 3 | Browsers | Profiles made on purpose |
| 4 | BitLocker, sleeping Windows, OneDrive | **A real Windows 11 PC** |
| 5 | Into the image; boot test with a second NTFS disk | CI |
| 6 | Another Linux | A second disk |

Installing beside Windows (above) needs the real PC too, and can be tried at any
time.

## Not yet known
- Folders made directly on `C:`, outside `Users`, are not offered or listed.
- Two long names that shorten to the same one and hold the same bytes come
  across as one file.
- Whether `udisksctl` on Ubuntu 26.04 unlocks BitLocker, and a drive encrypted
  but not yet locked (Windows with a local account).
- Which NTFS driver Ubuntu 26.04 picks, and whether it opens a sleeping
  Windows.
- Whether Umfa's Firefox takes a profile made by Windows' Firefox.
- Firefox 151 also writes `logins.db`, a copy of the passwords that it does not
  read. If a later Firefox reads that instead, this step must bring it.
- How OneDrive's online-only files look from Linux, so they can be counted.
