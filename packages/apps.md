# Selected apps (first list, 2026-12-21)

| # | Category | Choice | Source | Status |
|---|---|---|---|---|
| 1 | Office | ONLYOFFICE Desktop Editors | Flathub (`org.onlyoffice.desktopeditors`), preinstalled | Decided 2026-12-24 |
| 2 | Email | Thunderbird | Flathub (`org.mozilla.thunderbird`), preinstalled (Ubuntu's deb is a snap shim) | Decided 2026-12-24 |
| 3 | Video | Umfa Videos (`apps/umfa-videos`), our screen on mpv, in place of Haruna | apt `libmpv2` | Not yet tried in an image |
| 4 | Images | Umfa Photos (`apps/umfa-photos`); Gwenview stays until ours is seen to work | ours; apt `gwenview` 25.12.3 | Ours not yet tried in an image |
| 5 | Documents | Umfa Documents (`apps/umfa-documents`); Okular stays until ours has filled in real forms | ours, on Poppler; apt `okular` 25.12.3 | Ours not yet tried in an image |
| 6 | Files | Dolphin with Umfa defaults | apt `dolphin` 25.12.3 | Verified |
| 7 | Basics | Umfa Calculator (`apps/umfa-calculator`) in place of KCalc; Umfa Monitor in place of Plasma System Monitor; KClock | ours; apt `kclock` | both dropped 2026-12-29 |

## Still to decide
- ONLYOFFICE: confirm licence terms for rebranded distribution, and audit its network behaviour against the zero-telemetry promise.
- Snapshot boot: `grub-btrfs` is not in 26.04.
