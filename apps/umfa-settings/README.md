# Umfa Settings

The settings window, after `branding/screens/settings-*.png`. Screens in QML
(`gui/qml`), everything they read and change in Rust (`core`). Wi-Fi, Bluetooth,
sound, brightness, night light and battery are read the way Quick Settings reads
them (`../umfa-quick`).

    ./preview.sh [light|dark] [--sample]

Privacy has a **Private address** switch for each saved Wi-Fi network, off until
someone turns it on: that network then sees a made-up address (the same on every
visit) and is not told the computer's name. `scripts/boot-private.sh` checks it
in the boot test.

**Private DNS** (off, Quad9, Cloudflare, AdGuard, or NextDNS with your own ID) encrypts website lookups for the
whole computer. `umfa-settings-dns`, run with pkexec, writes one file for
systemd-resolved; it is built with
`cargo build --release -p umfa-settings-core --bins`.

What has no page of its own yet opens KDE's page for it. Not here yet:
snapshots, panel position, text size, transparency, location and microphone
controls.

In the ISO build, but not tried in Plasma: theme, accent, wallpaper,
animations, recent files, screen lock and power mode are only checked as the
commands they run.
