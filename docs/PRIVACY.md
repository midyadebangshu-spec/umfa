# Umfa privacy policy (draft)

## Promise
Umfa collects **no telemetry**: no usage statistics, no crash reports, no install counts, no advertising IDs. Nothing is sent to Umfa's servers except what you ask for (downloading ISOs, receiving updates).

## What we turn off
- Firefox: telemetry, studies, Pocket, sponsored suggestions and tiles, first-run and what's-new pages (via `policies.json`).
- Debian's package survey (popularity-contest) is not installed; the image build checks it.

## What still touches the network (and why)
This is not telemetry, but it does reveal your IP address to the operator:
- **Looking for updates** (about once a day, even with automatic installing switched off): the computer asks Debian's mirrors, Mozilla and, once it exists, Umfa's repository for their lists of packages, and downloads what is installed. No account and no identifier; the request shows the IP address and apt's version. See "Umfa's updates" below.
- **Flatpak apps and updates:** Flathub.
- **The software store:** each time it opens, it asks Flathub for its list of popular apps (nothing about you is sent). Opening an app's page fetches its screenshots from the address its publisher gives.
- **Private DNS** (off unless you choose it in Settings): the names of the sites the computer looks up then go to the company you chose (Quad9, Cloudflare, AdGuard or NextDNS), under its own privacy policy.
- **Firefox updates:** Mozilla's apt repository.
- **Weather widget** (not on the home screen until you put it there): nothing is sent until you choose a city. Then that city's position (to about 1 km) goes to Open-Meteo, at most once an hour while all is well; Open-Meteo also sees the IP address and keeps its logs for 90 days. No automatic location, and the city search runs on the computer.
- **Now playing widget** (not on the home screen until you put it there): it only reads what players on the computer say. If a player gives a web address for a song's picture, as Spotify does, the widget fetches that picture from there.
- **The network's own check:** NetworkManager asks network-test.debian.org every few minutes whether the internet is reachable, to notice a Wi-Fi sign-in page. Nothing about the person is sent.
- **Umfa Help's internet check** (only while Help is open or saving a report): NetworkManager's own check of network-test.debian.org, and, only when that fails, one connection to 9.9.9.9 (Quad9) to tell a broken name lookup from a dead line. Nothing about the person is sent.
- **Umfa Help's repairs** (only when pressed): repairing an app or installing a driver downloads it from Debian, Mozilla or Flathub.
- **Firmware news** (only when "Look for firmware updates" is pressed on Help's Health page): fwupd asks fwupd.org. Debian's own timer that does this unasked is switched off. Help's daily health check contacts nothing.
- **Time sync (NTP)** and **network connectivity checks** (captive-portal detection). Decide whether to keep or disable the connectivity check; disabling it breaks captive-portal login prompts.
- **Downloading Umfa:** the server you download the ISO from sees your IP address.

## Umfa's updates
Umfa's own apps are updated through a signed apt repository of plain files. We count nothing and keep no list of computers. The repository is to be on GitHub Pages: GitHub logs each visitor's IP address for security purposes, under its own privacy statement, and does not say there for how long. We cannot read those logs or set how long they are kept.

TO DECIDE before release: where the ISO is downloaded from, and, if any server is ever our own, how long it keeps logs (suggest 7 days or less).

## Audit
Before each release: list every outbound connection a fresh install makes in its first hour (for example with `tcpdump` or OpenSnitch in a VM), and compare against this document.
