# Umfa — an Ubuntu-based remix

Premium, ready-to-use Linux desktop for everyday people.

- **Base:** latest Ubuntu LTS, starting from the Kubuntu package set
- **Desktop:** KDE Plasma
- **Apps:** Flatpak + Flathub, browsed through KDE Discover. No snap.
- **Filesystem:** Btrfs with automatic snapshots (Snapper)
- **Later:** Umfa Store (custom storefront), Umfa Phone app (device ecosystem)

## Layout

| Path | Purpose |
|---|---|
| `config.sh` | Base ISO URL/checksum, distro name, version |
| `packages/add.list` | Packages to install on top of Kubuntu |
| `packages/remove.list` | Packages to purge (snap, Firefox shim, etc.) |
| `overlay/` | Files copied verbatim into the image root (`/`) |
| `branding/` | `os-release` template, logo, icons, screen exports and wallpapers |
| `metapackage/umfa-desktop/` | Debian source package that pulls everything in; this is how you ship updates after release |
| `scripts/fetch-base.sh` | Download and verify the base Kubuntu ISO |
| `scripts/customize-chroot.sh` | Run inside the image chroot to apply everything above |

## Prototype workflow (Cubic)

1. `./scripts/fetch-base.sh` (after filling in the URL and checksum in `config.sh`).
2. Install Cubic (`sudo apt-add-repository ppa:cubic-wizard/release`, then `sudo apt install cubic`), and open the downloaded ISO in it.
3. Copy this project into Cubic's chroot terminal (drag in, or copy to `/root/umfa`).
4. In the chroot terminal: `cd /root/umfa && ./scripts/customize-chroot.sh`
5. Finish the Cubic wizard to produce the ISO. Boot it in a VM (UEFI) and test a full Btrfs install.

## Status

Scaffold only. Nothing here has been run against a real ISO yet. Items marked `VERIFY` need checking against the actual base image.

## Building the ISO on GitHub Actions
Actions tab → **Build ISO** → **Run workflow** (or `gh workflow run build-iso.yml`). The result is a **draft release** with the ISO split into parts; its notes say how to join them.

Not yet handled by this build: installer Btrfs settings (`overlay/etc/calamares`), Thunderbird, the Umfa theme, and codecs/Microsoft fonts (`kubuntu-restricted-extras`, skipped for licence reasons). **The build has not been run yet.**

## Weather data: Open-Meteo's conditions

The weather widget (see [docs/WEATHER.md](docs/WEATHER.md)) uses the free service of [Open-Meteo](https://open-meteo.com/). Umfa may use it only while these are met. Anyone who remixes or sells Umfa must check them too.

- **Non-commercial only.** No ads, no subscriptions, not a commercial product or promotion. Voluntary donations are allowed. Otherwise a paid plan is needed.
- **Limits:** under 10,000 requests a day, 5,000 an hour and 600 a minute.
- **Credit:** the data is [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Show a link reading "Weather data by Open-Meteo.com" next to the data, link to the licence, and say if the data was changed.
- **No misuse:** Open-Meteo may block apps or addresses that misuse the service, without notice.
- **Privacy:** its logs can hold the position asked for, and are deleted after 90 days.
- **The terms can change.** Read them again before each release: <https://open-meteo.com/en/terms> and <https://open-meteo.com/en/licence>.

Read on 2026-12-26.
