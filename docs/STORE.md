# Umfa Software Store: plan (2026-12-25; steps 1 to 4 and all the other sources built)

Our own store app, following `branding/screens/store-*.png`. QML screens, Rust
backend, the same shape as Umfa Search (`apps/umfa-store/{core,gui}`).

## What version 1 does
Browse, search, install, open, remove and update apps from Flathub.

Not in version 1: ratings and reviews, accounts, paid apps, system (apt) updates,
and every source but Flathub (see "Other sources").
System updates stay with Discover, which the Updates page opens. Discover is
renamed "System Updates" and leaves the panel.

## Screens
| Screen | Design |
|---|---|
| Discover | drawn |
| App page, and installing | drawn |
| Apps, Games, Create, Work and study, Utilities | to draw (same cards) |
| Search results | to draw |
| Installed, Updates | to draw |

## Backend
| Part | How |
|---|---|
| Catalogue | Flathub's AppStream file already on disk: 3,421 desktop apps, 54 MB of XML, read as a stream. Icons are on disk too. |
| Search and categories | In `core`, no Qt, unit-tested |
| Install, remove, update | `libflatpak` (Rust crate 0.7.0) on a worker thread, one job at a time, with progress and cancel. Not the `flatpak` command, whose progress is written for people. |
| Permissions and sizes | The app's Flatpak metadata, put into plain words. Changing them opens KDE's permissions page (`kde-config-flatpak`, to confirm on 26.04). |
| Popular apps | `https://flathub.org/api/v2/collection/popular` fetched with `curl` when the store starts; only the order of the ids is used. Firefox, Bazaar (another store) and the four "Get creative" apps are left out. The image must have `curl`. |

Sidebar to AppStream categories: Games = Game; Create = Graphics, AudioVideo;
Work and study = Office, Education, Science, Development; Utilities = Utility,
System; Apps = everything that is not a game.

## Network and privacy
Browsing and searching work offline. The network is used to refresh the
catalogue, fetch the popular list, load screenshots when an app page is opened,
and download apps. All of it goes to Flathub, or for Ubuntu's apps to Ubuntu
(appstream.ubuntu.com and the package mirrors), with no identifiers from us.
Offline, the popular list is simply not shown.

## Where the design has to change
1. **Starter set.** Firefox, Thunderbird, ONLYOFFICE and Videos are all
   preinstalled, so "Install all" would do nothing. Proposal: a "Get creative"
   set instead (GIMP, Inkscape, Krita, OBS Studio), and Essentials goes.
2. **"Popular this week"** becomes "Popular": Flathub's list names no period.
3. Letter tiles and grey boxes become real icons and screenshots.
4. Added: a "Verified" mark (2,318 of the apps have one) and a plain
   "Proprietary" label where it applies.

## Order of work
1. **Catalogue:** read, categorise, search; tested against the real file.
2. **Screens** with `preview.sh`, dark and light, for approval.
3. **Install, remove, update.** Needs `sudo apt install libflatpak-dev` on the
   development PC. Tried with per-user installs, so no admin password.
4. **Popular list and screenshots.**
5. **Into the image**, decided 2026-12-25: only after the other sources below
   are built. Compile in CI, pin to the panel instead of Discover, fetch the
   catalogue during the build so the store is not empty on first boot, boot-test.

## Other sources (decided 2026-12-25)
Added one at a time after the popular list, before the store goes into the image,
in this order:

| Order | Source | What it needs |
|---|---|---|
| 1 | Flathub | Version 1, above |
| 2 | Ubuntu's .deb packages | Ubuntu's app list (DEP-11, which is YAML), installing through PackageKit, password. **Built 2026-12-25:** `appstreamcli` converts the list; every change is rehearsed and refused if it would take other packages off; `firefox`, `thunderbird` and `chromium-browser` (Snap shims) are not offered. The image needs `appstream` and `packagekit` |
| 3 | A downloaded .deb or AppImage | "Open with Software Store"; AppImages are saved, added to the menu, removable |
| 4 | GitHub links and added repositories | Paste a link; release files fetched from GitHub. Signing keys kept per repository |
| 5 | Snap | `snapd` returns to the image (today `packages/remove.list` purges it and the build fails if it is there); the Firefox and Thunderbird snap shims stay blocked; its network traffic is audited against `PRIVACY.md` |

No RPM. Whether AppImages are also sandboxed is not decided.

An app available from several sources is shown once, with a choice of source;
Flathub is offered first.

## Notes before installing
Calm and short: one grey line with an "i" by the Install button. No red, no
warning triangle, no extra "are you sure" for the trusted sources.

| Source | Text |
|---|---|
| Flathub | (none) |
| Ubuntu | From Ubuntu's own collection. |
| Snap | From the Snap Store, run by Canonical. |
| A downloaded file | This file didn't come from a store, so nobody here has checked it. Install it if you trust where you got it. |
| GitHub | Comes straight from the project's GitHub page. Install it if you know the project. |
| Added repository | This source will be able to install software and updates on this computer. Add it if you trust who runs it. |

## What the other sources still need (2026-12-25)

- **Root helper (`umfa-store-repo`):** in the image it goes in a root-owned place,
  such as `/usr/libexec`, with its own polkit action. `preview.sh` runs it from
  the build folder, which is fine only on a developer's machine.
- **Opening files:** a `.desktop` entry that offers the store for `.deb` and
  AppImage files (the store already takes a file path as its argument).
- **Image:** `curl`, `appstream`, `packagekit`, `snapd`, `libfuse2t64`, and
  `kdialog` for the file window. `firefox` and `thunderbird` snap shims stay blocked.
- **Updates:** Ubuntu's and added sources' apps update with the system and Snaps
  update themselves. AppImage and GitHub installs are **not** updated.
- **Not tried yet:** a real `.deb` install from a file or GitHub, adding a real
  software source, and installing or removing a Snap.

## Screens (2026-12-25)

The screens follow [the mockup](../branding/mockups/store-premium.html): a floating
sidebar with the search in it, a themed banner with a glass icon deck, app pages with
large screenshots and similar apps, Installed grouped by source, and a progress card
for the job under way. One QML file per part, in `apps/umfa-store/gui/qml/`. Yellow is
kept for the logo, the one main button and progress. Animations stop when Plasma's
animation speed is set to none (or with `UMFA_STORE_CALM=1`).
