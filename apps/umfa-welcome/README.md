# Umfa Welcome
The "Try or Install" screen of the live system. QML screen, Rust backend.

It replaces `kubuntu-installer-prompt` and follows how that program starts the live desktop and the installer
(Copyright the Lubuntu and Kubuntu developers, GPL-3.0). This app is therefore GPL-3.0-only; see `LICENSE`.

- `core/`: plain Rust with no Qt; test it with `cargo test`.
- `gui/`: the QML screen and its cxx-qt bridge; needs Qt 6 headers, so it is built in CI.
- `preview.sh`: shows the screen on your PC in seconds, with a fake backend (see the top of the file).

Limits: the screen itself is English only; secondary monitors stay blank; the language list is a short, fixed one.
