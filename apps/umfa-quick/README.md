# Quick Settings

Wi-Fi, Bluetooth, dark mode, night light, do not disturb, phone, volume,
brightness and battery, opened from the panel.

- The widget: `overlay/usr/share/plasma/plasmoids/org.umfa.quick/`
- What it reads and changes through: this program, `umfa-quick`
  (`status`, `set <what> <value>`, `open <page>`, `pair <address>`)

It stands in the screen's corner, with round buttons on top (screenshot,
settings, lock, power) and two standing sliders at the side. It is drawn on the
same liquid glass as the deck and the search bar, which bends its own copy of
the wallpaper: over an open window it shows the wallpaper, not the window.
(`scripts/build-panel.py` gives Plasma's other popups a blurred glass.)

A place the computer does not have (no battery, no Bluetooth) is left out.

The **Phone** tile opens a phone screen inside the popup: ring, send files,
pair. It and Settings' Phone page share `src/phone.rs`.

## The Bluetooth card

A card comes up in the corner when a device connects (not with do not disturb on,
not for phones or computers). The arrow on the **Bluetooth** tile opens it to add
a device; only then does it look for new ones. KDE's own page is its gear.

- `BluetoothWatch.qml` decides what comes up, through KDE's `BluezQt`;
  `BluetoothCard.qml` and `BluetoothStage.qml` draw it.
- A keyboard's code is given only to whoever pairs it, so `umfa-quick pair`
  does that, through `bluetoothctl` (`src/pair.rs`). It never says yes to a question.
- The pictures: `scripts/build-bluetooth-art.py`.
- Try it with pretend devices: `design/bluetooth/preview.sh`; check it with
  `design/bluetooth/preview.sh test`.

Not yet tried in Plasma or with a real device.

## Try it on any PC

    apps/umfa-quick/preview.sh            # or: preview.sh light

It changes this computer's real Wi-Fi and volume. What the PC does not have is
shown with sample values. `--sample` makes everything a sample.

Not yet tried in Plasma: the widget's own link (`contents/ui/main.qml`), do not
disturb, dark mode, night light, brightness, the four round buttons, the settings pages, where the popup lands
and the glass background.
