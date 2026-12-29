# Moving to Debian

Decided 28 December 2026: Umfa's base becomes Debian, whose rules for passing it
on are simpler than Ubuntu's. The last Umfa on Ubuntu that was built and
boot-tested is build 29: tag `ubuntu-build-29`, draft release `build-29`.

The stages below are written on branch `feature/debian`. What has been seen to
work is under "Where it stands"; nothing else should be taken to work.

## The base: Debian 13 "trixie", stable

| | Ubuntu 26.04 (now) | Debian 13 |
|---|---|---|
| Plasma | 6.6 | 6.3.6 |
| Qt | | 6.8.2 |
| Kernel | | 6.12; 7.3 in backports |
| Rust | | 1.85; 1.93 to 1.99 in backports |

Rust comes from backports: 37 of the locked libraries need newer than 1.85, the
highest 1.92. Debian testing has Plasma 6.7 and the AI engines, but it changes
daily and has no release date.

Ubuntu is dropped, not kept beside it: one base, and the tag holds the old one.
A computer installed from build 29 cannot be updated to Debian; it is installed
again.

## How the image is made

Today `build-iso.sh` opens Kubuntu's ISO and changes it. Debian's live KDE ISO
(13.8.0, 3.9 GB) is a poor start for that: 3,056 packages, with LibreOffice,
KMail, Akregator, Konqueror and JuK to take out again.

So build it with `live-build`, Debian's own tool: we list what goes in.

| Now | With live-build |
|---|---|
| `fetch-base.sh`, the ISO address in `config.sh` | Gone: packages come from Debian's archive |
| `build-iso.sh` unpacks and repacks | A live-build folder: package lists, the `umfa-desktop` package, hooks |
| `customize-chroot.sh` | A hook (Flatpak apps, Firefox from Mozilla, firewall) |
| `initrd-splash.sh` | Gone: the splash goes into the startup image as it is made, and the live user's name is set on the boot line |
| `rebrand.sh`, `installer-btrfs.sh` | Rewritten for Debian's installer settings (`calamares-settings-debian`) |

## Packages

- **Start the list from build 29's `packages.manifest`**, which names what
  Kubuntu brought without being asked: network, sound, Bluetooth, power and
  screen settings, the login screen.
- **Desktop:** `kde-plasma-desktop` plus those parts, not Debian's full KDE.
- **Firmware** (needs the `non-free-firmware` area): `firmware-linux`, the
  Wi-Fi, sound and graphics ones Debian's live ISO carries, and both microcodes.
- **Not in Debian 13:** `kubuntu-restricted-extras` (Debian's video codecs are
  ordinary packages; Microsoft's fonts stay out), `kubuntu-notification-helper`,
  `ubuntu-drivers-common`, `linux-firmware`, and `kwin-style-aurorae` (part of
  `kwin-common` there, so it leaves `packaging/desktop/depends`).
- **No longer needed:** `remove.list`'s snap and Ubuntu reporting entries.
- **Unchanged:** Flathub with ONLYOFFICE and Thunderbird; Firefox from
  Mozilla's own repository.

## Stages

Each ends with a run on GitHub, and the next waits for it to pass. A full image
took about 80 minutes on Ubuntu.

| | Work | Done when |
|---|---|---|
| 1. Apps and package | Build in a `debian:trixie` container with backports Rust; fix `depends`; `test-package.sh` on Debian, not updating from build 29's package | The workflow passes with the ISO unticked |
| 2. Image | The live-build folder, hooks and checks; splash; live user | The boot test reaches the welcome screen and a desktop with the deck |
| 3. Plasma 6.3 | Fix what differs in the deck, widgets, card mover, popups, title bar, lock screen | Its screenshots match build 29's, plus the newer fixes |
| 4. Store, Help, updates | Store's "Ubuntu's apps"; Help's driver check (`nvidia-detect`, `isenkram`), internet check and boot-menu name; `check.sh` | Tests pass; each screen seen in the boot test |
| 5. Install to disk | Installer pages, Btrfs layout, encryption, Restore | An installed system starts and passes `check.sh`; Restore brings a day back |
| 6. Ready to share | GPL source README, release notes, Secure Boot | A build that could be given to someone |

Stage 5 includes what was never tried on Ubuntu either: Restore on an installed
system, encrypted or not.

## Where it stands

All six stages are written, apart from what only a running image can show
(stage 3, and the install test of stage 5).

First boot test, build 32 (29 December 2026): it starts, reaches the welcome
screen and then a desktop with the deck. The live desktop locked itself after a
few idle minutes, so the deck over windows, the app menu and our apps' screens
were not seen. The boot menu carried Debian's name and logo. The tray showed
its icons on the deck: Plasma 6.3 keeps the setting that hides them in an inner
containment. All three are changed since, and not yet tried in an image.

Different from the Ubuntu version:

- Title bar plugin `org.kde.kwin.aurorae` (Plasma 6.3 has no `.v2`).
- Automatic updates need no rule of our own (`51umfa-security` is gone).
- 32-bit Windows programs need Debian's `wine32:i386`, added in the image.
- Help finds missing firmware with `isenkram`. It does not offer NVIDIA's own
  driver: with Secure Boot on, installing it can leave a black screen.
- The live session's "Try or Install" does not change the keyboard layout with
  the language; the installer asks for it.
- The installed system takes `contrib` and `non-free` updates, and offers
  Debian's backports.
- The boot folder is `EFI/debian`, which Debian's signed GRUB needs.
- The internet check asks network-test.debian.org.

## Not known until tried

- Whether Debian's installer settings take Btrfs and encryption as written.
- Whether a later GRUB update, which would use a folder named after Umfa, still
  starts with Secure Boot on.
- How much of the look depends on Plasma 6.4 to 6.6.
- Secure Boot with an image of our own.

## Later

llama.cpp and whisper.cpp (the AI helper and voice typing) are not in Debian 13:
build them, or wait for Debian 14 (`AI-FEATURES.md`).
