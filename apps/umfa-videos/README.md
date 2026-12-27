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
- Media keys and the desktop's media controls see it and work it (MPRIS, as
  `org.mpris.MediaPlayer2.umfa-videos`): title, length, where it has got to,
  play, pause, stop, seeking, next and previous, volume and speed. A sound file
  is named by its own title and artist. It gives no picture of the film.

Keys: Space pause, ← → 5 s (with Shift 30 s), ↑ ↓ volume, M mute, F full
screen, N / P next and previous, [ ] speed, Ctrl+O open.

| Folder | What is there |
|---|---|
| `core/` | Playlists, places left off, track names (tested) |
| `gui/src/` | The Rust that drives mpv |
| `gui/cpp/` | The C++: the item mpv draws into, the screen-saver hold, and `mpris.cpp`, which talks D-Bus |
| `gui/qml/` | The screen |

```bash
sudo apt install --no-install-recommends libmpv-dev qml6-module-qtquick-dialogs
cargo build --release -j 2 -p umfa-videos
```

`preview.sh [playing|start|problem]` shows the screen without mpv.

Media controls have not been tried in Plasma yet.

Not done yet: picture settings (brightness, aspect), screenshots, opening web
addresses.

## Licence

Copyright (C) 2026 Midya. GPL version 3 or later; see `LICENSE`. The rest of Umfa
is under other terms (`LICENSE` at the top of the project).
