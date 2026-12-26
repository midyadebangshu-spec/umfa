# Umfa Search

Alt+Space opens one box that finds apps, settings pages and files by name, and
offers a web search in the default browser. Our own Rust engine (`core`), a QML
screen (`gui`), no background service and nothing sent online while typing.

- Apps and settings come from `.desktop` files (settings are the `kcm_*` ones).
- Files: names under the home folder, hidden ones left out, read each time the box opens.
- Sums (`24*18`, `15% of 80`) and unit changes (`5 km in miles`) are answered in
  the box by Calculator's engine; Enter copies the answer.
- Before anything is typed: the apps last opened from here, noted only in
  `~/.local/share/umfa/search-recent`, and not at all with "Recent files" off.
- Glass: the deck's own (`DeckGlass`, packed in by `gui/build.rs`), bending a copy
  of the wallpaper, so windows behind do not show through. Solid on the Lite
  level or with no GPU. To see it outside Umfa, set `UMFA_WALLPAPER` to a picture.
- Building needs `qsb` (package `qt6-shader-baker`).
- Look: `./preview.sh` shows the screen with sample results (try "fi", "s" or "24*18").
