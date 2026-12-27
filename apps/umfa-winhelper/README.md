# Windows App Helper

Opening a `.exe` or `.msi` shows what the file is, suggests a Linux program where
there is a common one, and offers "Run with Wine" with a plain warning. Nothing
runs without a click, and the helper itself sends nothing online. ("Get …" and
"Open Discover" hand over to Discover, which does go online.)

- `core` judges the file and decides what the dialog says (no Qt, tested).
- `gui` is the QML dialog and the object that joins the two.
- `data` holds the `.desktop` file and the default-application list.

The file is judged by its first bytes, not its name: a damaged download, a `.dll`
or an ARM program gets an explanation and no Run button. Suggestions are matched
by file name only (`core/src/known.rs`), so the dialog says "looks like" and
running the file stays possible.

If Wine stops with an error within 10 seconds, the dialog says so. After that the
helper closes and leaves the program running.

- `cargo test` checks the core.
- `./preview.sh [program|alternative|unneeded|nowine|broken|failed] [light]`
  shows the dialog with a sample backend.
- `cargo run --release -p umfa-winhelper -- <file>` opens the real one.

## Wine on Ubuntu 26.04

Checked against the package pages and changelog on 2026-12-26:

- `wine` (10.0~repack-12ubuntu1) installs no `.exe` or `.msi` handler. Its only
  `wine.desktop` is an example under `/usr/share/doc`.
- `wine-binfmt` must stay out of the image. With it, KDE runs a `.exe` that has
  the executable bit (common on USB sticks) without showing this dialog.
- The Debian changelog for 10.0~repack-12 says 32-bit Windows programs run on
  64-bit without the `i386` architecture. **Not tested.**

## In the ISO

`.github/workflows/build-iso.yml` builds it, `scripts/package-files.sh` puts it
in the `umfa-desktop` package, `packaging/setup/apply.sh` makes it the
default for Windows files in `/etc/xdg/mimeapps.list`, and `scripts/build-iso.sh`
checks the result. Not boot-tested yet.
