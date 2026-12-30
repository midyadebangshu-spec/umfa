# Umfa

A Linux desktop for everyday people, with KDE Plasma, built on Debian 13
(`docs/DEBIAN.md`; decided 28 December 2026). The last version on Kubuntu is
build 29, tag `ubuntu-build-29`. One developer with AI
help, a few hours a week. The product is called Umfa; use no other name.

## Working with the developer

- Commit or push only when asked. Work happens on feature branches, not `main`.
- "[Just Tell]" in a request means explain only and change nothing.
- Use plain words and keep answers short. Say what was not tested.
- Show screens as picture files. A desktop screen must include the bottom panel
  (the "deck"): draw it with `scripts/PreviewPanel.qml`, never from a resized
  screenshot.
- Ask before downloading or installing anything. `sudo` commands are the
  developer's to run.

## Decisions

- **Licence:** GPL 3 or later (`LICENSE`, `COPYRIGHT`); the repository has been
  public since 30 December 2026. Each release carries its source (`scripts/source-archive.sh`). New
  crates get `license = "GPL-3.0-or-later"`.
- **Code:** screens in QML, backends in Rust (cxx-qt). No Python in a backend;
  Python is fine for build and test scripts that already use it.
- **Privacy:** zero telemetry. Nothing is sent anywhere while the user types.
- **Apps:** Flatpak and Flathub; stock Firefox (its Title Bar switched on, so it has Umfa's), Thunderbird,
  ONLYOFFICE, Umfa Videos, Umfa Photos (Gwenview kept until Photos is seen to
  work), Umfa Documents (Okular only for forms),
  Dolphin. Wine is preinstalled.
- **Btrfs with Snapper:** the image sets it up for Restore (`apps/umfa-restore`);
  not yet tried on an installed system.
- Daily tasks get a graphical screen; nobody should need a terminal.

## Look

- Dark on first boot. Light means clean white with a very light grey sidebar.
- Accent `#FFCC00`, used sparingly: the logo, one main button, progress, an "on"
  state. Selections and sidebar icons stay neutral.
- Glass in the style of Apple's, and a "water drop" that glides between choices.
  Glass means the deck's own (`DeckGlass`, which bends a copy of the wallpaper);
  a flat tint over a blur was judged not good enough.
- Sizes for new screens (the developer's display is 1366×768): body 13 px,
  small text 12 px, headings 22 px, rows 33–52 px, windows about 900×640.
- Font: Inter. Graphs are smooth and sliding, like GNOME System Monitor.

## The development PC

- Ubuntu 24.04, GNOME on X11, no Plasma, 4 GB RAM, Qt 6.4.2. It runs hot.
- **No ISO or VM builds here.** CI builds and boot-tests them.
- Cargo is `/snap/bin/cargo`. Build with `-j 2`, in the background, and only
  when needed: a full app build takes several minutes.
- In apps split into `core` and `gui`, a bare `cargo build` may build only the
  engine. Name the app: `cargo build --release -p umfa-search`.
- `apps/<app>/preview.sh` shows a screen. Some act on the real computer:
  `apps/umfa-quick/preview.sh` changes Wi-Fi and volume, so pass `--sample`
  (Settings and Monitor take it too).
- Pictures without a window: `QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software`.

## Layout

| Path | What is there |
|---|---|
| `apps/` | Our apps, one folder each |
| `overlay/` | Files copied into the image, including the Plasma widgets |
| `packages/` | What the image holds on top of a bare Debian |
| `image/` | The image's hooks and live session |
| `scripts/` | Image build, boot test, icon and theme generators |
| `branding/`, `design/` | Logo, wallpaper, screen designs |
| `docs/` | Plans and decisions (`STORE.md`, `PRIVACY.md`, `PALETTE.md`, …) |

`README.md` and `ROADMAP.md` are older than the code; trust the code.

## Building and testing the image

- `.github/workflows/build-iso.yml`, started by hand, builds apps inside Debian
  13 with backports Rust and `--locked` (so keep every `Cargo.lock` current),
  makes `umfa-desktop`, tries it, and builds the ISO with Debian's live-build
  (`scripts/build-iso.sh`). The result is a draft release `build-N`.
- Everything of Umfa's own reaches the image in one package, `umfa-desktop`
  (`scripts/build-package.sh`), so that updates can replace it. An app is in it
  only if that workflow builds it and `scripts/package-files.sh` names it, with
  its menu entry. Changes to another package's files go in
  `packaging/setup/apply.sh`; `scripts/rebrand.sh` is for the installer only.
- An update does not touch accounts that already exist: a file added to
  `overlay/etc/skel` needs a step in `overlay/usr/lib/umfa/account-update` too
  (tried by `scripts/test-account-update.sh`), and a system setting made in
  `scripts/image-hook.sh` needs one in `packaging/setup/apply.sh`.
- `.github/workflows/boot-test.yml` boots a release in a VM. Its `diagnose`
  input runs `scripts/boot-diagnose.sh` inside, to debug the live desktop.
- A preview here does not prove anything works in Plasma. Only a boot test does.

## Traps already hit

- Plasma 6 draws nothing for a zero-width widget's representation: put its
  content directly in the `PlasmoidItem`.
- A QML property called `top` or `right` fails when the screen loads, and
  `qmllint` does not catch it.
- An `id` with the same name as a property hides the property.
- In Qt 6.4, `Canvas` `putImageData` does nothing; write pixels with `fillRect`.
- Qt 6.4 can miscompile QML in a built app (Search crashed on the first key)
  although the same screen works in the preview. `QML_DISABLE_DISK_CACHE=1`
  avoids it. After changing a screen, drive the built app, don't only start it.
