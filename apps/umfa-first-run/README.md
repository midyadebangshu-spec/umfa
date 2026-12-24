# Umfa first-run welcome
Shown once, at the first login of an installed system. QML screens, Rust backend.

- `core/`: plain Rust, no Qt: hardware detection, visual levels, settings. Test with `cargo test`.
- `gui/`: the screens and the cxx-qt bridge.
- `preview.sh`: shows the screens on your PC with a fake backend.
- `umfa-first-run --force` opens it again (also works in the live system).

The search engine step sets the home screen search bar only (saved in `umfarc`, DuckDuckGo by default).
Firefox's search is not touched.

Engine logos in `assets/` come from Simple Icons (CC0 drawings, coloured here). The logos remain their
owners' trademarks: check each brand's rules before a public release.

## Visual levels (limits are first guesses, not yet measured)
| Level | Chosen when | Blur | Animations | File search index |
|---|---|---|---|---|
| Lite | no graphics acceleration, or under 6 GB RAM | off | 4x faster | file names only |
| Balanced | under 14 GB RAM | on | normal | full |
| Full | 14 GB or more | on, stronger | normal | full |

The level is applied when the welcome screen first opens and when you pick another one.
It is not re-detected if the hardware changes later.

Not here yet: the snapshots step of the design, which needs Btrfs and Snapper set up by the installer.
