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

**Phone** pairs a phone running KDE Connect's app, rings it and sends it files.
It asks KDE Connect over D-Bus (`core/src/phone.rs`). Tried with stand-ins only.

**Private DNS** (off, Quad9, Cloudflare, AdGuard, or NextDNS with your own ID) encrypts website lookups for the
whole computer. `umfa-settings-dns`, run with pkexec, writes one file for
systemd-resolved; it is built with
`cargo build --release -p umfa-settings-core --bins`.

**Disk encryption** says whether the system disk is encrypted, which is chosen
when installing, and changes its password. `umfa-settings-disk`, run with
pkexec, takes the two passwords on its input and calls `cryptsetup
luksChangeKey` on the disk the system is on; other encrypted disks keep theirs.
Its test against cryptsetup itself runs on a file:
`UMFA_CRYPTSETUP=$(command -v cryptsetup) cargo test -p umfa-settings-core -- --ignored`.
Not yet tried on an encrypted install. In the preview, the current password
`wrong` is refused.

**Protection** shows whether the firewall is on and opens KDE's pages for it
and for app permissions, and Plasma Vaults for encrypted folders.

What has no page of its own yet opens KDE's page for it. Not here yet:
snapshots, panel position, text size, transparency, location and microphone
controls.

In the ISO build, but not tried in Plasma: theme, accent, wallpaper,
animations, recent files, screen lock and power mode are only checked as the
commands they run.
