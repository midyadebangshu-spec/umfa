# Umfa Search

Alt+Space opens one box that finds apps, settings pages and files by name, and
offers a web search in the default browser. Our own Rust engine (`core`), a QML
screen (`gui`), no background service and nothing sent online while typing.

- Apps and settings come from `.desktop` files (settings are the `kcm_*` ones).
- Files: names under the home folder, hidden ones left out, read each time the box opens.
- Look: `./preview.sh` shows the screen with sample results (try "fi" or "s").
