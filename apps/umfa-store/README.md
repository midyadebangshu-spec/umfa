# Software Store

Browse, search, install and remove apps from Flathub and from Ubuntu.
Flathub's apps are also updated here; Ubuntu's update with the system.

- `core` reads the catalogue Flatpak keeps on the computer (no Qt, tested).
- `install` does the installing and removing, with libflatpak for Flathub and
  PackageKit for Ubuntu (no Qt).
- `gui` is the QML screen and the object that joins the other two.

The plan is in `docs/STORE.md`. Building needs `libflatpak-dev`.

- `./preview.sh [light|dark]` builds and opens it. Install and Remove are real;
  they act on your own user's apps only.
- `cargo test -p umfa-store-core` checks the core; add `-- --ignored --nocapture`
  to run it against this computer's real catalogue.
- `cargo test -p umfa-store-install -- --ignored` installs, updates and removes a
  made-up app in a temporary folder. It needs `flatpak`, and no network.
  `--test packagekit` only rehearses changes with PackageKit; nothing changes.

Built: Discover with Flathub's popular apps, the five sections, search, an app's page, Installed, install,
update and remove. The **Add an app** page takes a downloaded `.deb` or AppImage, a GitHub
project's newest release, or a maker's software repository (`repo` writes it,
as root through `pkexec`). The Snap Store is searched only on request.
AppImage and GitHub installs are not updated. Put into the image by the ISO build; not tried there yet.
