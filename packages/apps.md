# Selected apps (first list, 2026-12-21)

| # | Category | Choice | Source | Status |
|---|---|---|---|---|
| 1 | Office | ONLYOFFICE Desktop Editors | Not in Ubuntu archive. Flathub or ONLYOFFICE's own repo | Needs decision, see below |
| 2 | Email | Thunderbird | Ubuntu's deb is a snap shim, so use Mozilla's Flatpak or another upstream source | Source to confirm |
| 3 | Video | Haruna | apt `haruna` 1.7.1 (universe) | Verified |
| 4 | Images | Gwenview (own viewer later, if justified) | apt `gwenview` 25.12.3 | Verified |
| 5 | Documents | Okular (own viewer later, if justified) | apt `okular` 25.12.3 | Verified |
| 6 | Files | Dolphin with Umfa defaults | apt `dolphin` 25.12.3 | Verified |
| 7 | Basics | KCalc, KClock, Plasma System Monitor | apt `kcalc`, `kclock`, `plasma-systemmonitor` | Verified |

## Still to decide
- Office: ONLYOFFICE only, or also keep LibreOffice (in archive, KDE-integrated: `libreoffice`, `libreoffice-qt6`)? `libreoffice` is currently listed in add.list as a placeholder.
- ONLYOFFICE: confirm licence terms for rebranded distribution, and audit its network behaviour against the zero-telemetry promise.
- Thunderbird source and how it is preinstalled on an offline ISO.
- Snapshot boot: `grub-btrfs` is not in 26.04.
