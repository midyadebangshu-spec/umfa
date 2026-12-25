# Umfa Settings

The settings window, after `branding/screens/settings-*.png`. Screens in QML
(`gui/qml`), everything they read and change in Rust (`core`). Wi-Fi, Bluetooth,
sound, brightness, night light and battery are read the way Quick Settings reads
them (`../umfa-quick`).

    ./preview.sh [light|dark] [--sample]

What has no page of its own yet opens KDE's page for it. Not here yet:
snapshots, panel position, text size, transparency, location and microphone
controls.

Not in the ISO yet, and not tried in Plasma: theme, accent, wallpaper,
animations, recent files, screen lock and power mode are only checked as the
commands they run.
