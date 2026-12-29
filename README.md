# Umfa

A ready-to-use Linux desktop for everyday people, built on Debian.

- **Base:** Debian 13 (`docs/DEBIAN.md`)
- **Desktop:** KDE Plasma
- **Apps:** Flatpak + Flathub, through the Umfa Store. No snap.
- **Filesystem:** Btrfs with automatic snapshots (Snapper)

## Layout

| Path | Purpose |
|---|---|
| `config.sh` | Name, version, update address |
| `apps/` | Umfa's own apps |
| `overlay/`, `packaging/` | What goes into the `umfa-desktop` package |
| `packages/add.list` | What the image holds on top of a bare Debian |
| `image/` | The image's hooks and live session |
| `scripts/build-iso.sh` | Builds the ISO with Debian's live-build |

## Building the ISO on GitHub Actions
Actions tab → **Build ISO** → **Run workflow** (or `gh workflow run build-iso.yml`). The result is a **draft release** with the ISO split into parts; its notes say how to join them.

## Licence

GPL 3 or later: see [`LICENSE`](LICENSE) and [`COPYRIGHT`](COPYRIGHT).

## Weather data: Open-Meteo's conditions

The weather widget (see [docs/WEATHER.md](docs/WEATHER.md)) uses the free service of [Open-Meteo](https://open-meteo.com/). Umfa may use it only while these are met. Anyone who remixes or sells Umfa must check them too.

- **Non-commercial only.** No ads, no subscriptions, not a commercial product or promotion. Voluntary donations are allowed. Otherwise a paid plan is needed.
- **Limits:** under 10,000 requests a day, 5,000 an hour and 600 a minute.
- **Credit:** the data is [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Show a link reading "Weather data by Open-Meteo.com" next to the data, link to the licence, and say if the data was changed.
- **No misuse:** Open-Meteo may block apps or addresses that misuse the service, without notice.
- **Privacy:** its logs can hold the position asked for, and are deleted after 90 days.
- **The terms can change.** Read them again before each release: <https://open-meteo.com/en/terms> and <https://open-meteo.com/en/licence>.

Read on 2026-12-26.
