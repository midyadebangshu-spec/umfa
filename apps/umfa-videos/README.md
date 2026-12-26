# Videos

Umfa's video player: our own screen on [mpv](https://mpv.io), the engine Haruna
uses. It takes Haruna's place in the image.

- Controls lie over the film on the deck's glass, and leave while it plays. On the
  Lite visual level they are plain dark instead.
- Subtitle and audio tracks, a subtitle file beside the film or added by hand,
  speed, the other videos in the folder, full screen, drag and drop.
- A film is taken up where it was left. The list is kept on this computer
  (`~/.local/state/umfa-videos/places.json`); "Clear" on the start screen empties it.
- Nothing is fetched from the network, and mpv's own settings and scripts are
  not read.

Keys: Space pause, ← → 5 s (with Shift 30 s), ↑ ↓ volume, M mute, F full
screen, N / P next and previous, [ ] speed, Ctrl+O open.

| Folder | What is there |
|---|---|
| `core/` | Playlists, places left off, track names (tested) |
| `gui/src/` | The Rust that drives mpv |
| `gui/cpp/` | The one C++ file: the item mpv draws into, and the screen-saver hold |
| `gui/qml/` | The screen |

```bash
sudo apt install --no-install-recommends libmpv-dev qml6-module-qtquick-dialogs
cargo build --release -j 2 -p umfa-videos
```

`preview.sh [playing|start|problem]` shows the screen without mpv.

Not done yet: media keys and the panel's player controls (MPRIS), picture
settings (brightness, aspect), screenshots, opening web addresses.
