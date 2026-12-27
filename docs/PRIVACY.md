# Umfa privacy policy (draft)

## Promise
Umfa collects **no telemetry**: no usage statistics, no crash reports, no install counts, no advertising IDs. Nothing is sent to Umfa's servers except what you ask for (downloading ISOs, receiving updates).

## What we turn off
- Firefox: telemetry, studies, Pocket, sponsored suggestions and tiles, first-run and what's-new pages (via `policies.json`).
- Ubuntu error reporting and usage surveys (apport, whoopsie, popularity-contest, ubuntu-report), removed. VERIFY each on the real image.
- Ubuntu Pro / ESM advertising messages in `apt` and the login message. VERIFY the exact settings.

## What still touches the network (and why)
This is not telemetry, but it does reveal your IP address to the operator:
- **apt updates:** Ubuntu mirrors, and Umfa's repository once it exists.
- **Flatpak apps and updates:** Flathub.
- **Firefox updates:** Mozilla's apt repository.
- **Weather widget** (not on the home screen until you put it there): nothing is sent until you choose a city. Then that city's position (to about 1 km) goes to Open-Meteo, at most once an hour while all is well; Open-Meteo also sees the IP address and keeps its logs for 90 days. No automatic location, and the city search runs on the computer.
- **Now playing widget** (not on the home screen until you put it there): it only reads what players on the computer say. If a player gives a web address for a song's picture, as Spotify does, the widget fetches that picture from there.
- **Umfa Help's internet check** (only while Help is open or saving a report): NetworkManager's own check of connectivity-check.ubuntu.com, and, only when that fails, one connection to 9.9.9.9 (Quad9) to tell a broken name lookup from a dead line. Nothing about the person is sent.
- **Umfa Help's repairs** (only when pressed): repairing an app or installing a driver downloads it from Ubuntu, Mozilla or Flathub.
- **Firmware news** (only when "Look for firmware updates" is pressed on Help's Health page): fwupd asks fwupd.org. Ubuntu's own timer that does this unasked is switched off. Help's daily health check contacts nothing.
- **Time sync (NTP)** and **network connectivity checks** (captive-portal detection). Decide whether to keep or disable the connectivity check; disabling it breaks captive-portal login prompts.
- **Umfa's own servers:** download mirrors and the repo keep standard web logs. Retention period: TO DECIDE (suggest 7 days or less).

## Audit
Before each release: list every outbound connection a fresh install makes in its first hour (for example with `tcpdump` or OpenSnitch in a VM), and compare against this document.
