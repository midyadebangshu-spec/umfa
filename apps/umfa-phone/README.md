# Umfa on the phone

The plan is in `docs/PHONE-APP.md`. Android only.

| Folder | What is there |
|---|---|
| `engine/` | KDE Connect's Android app, changed. This is what Gradle builds |
| `ui/` | Umfa's screens (Compose). They use nothing of KDE Connect's code |

## Where `engine/` comes from

`github.com/KDE/kdeconnect-android`, tag `v1.37.8`, commit
`68aa8b7c5f821c50e1bf687cc2ea89a4b6a2f406`, licence GPL 2 or 3 (`engine/LICENSES`).
Umfa uses it under GPL 3.

Changed, so far:

- Named Umfa, id `org.umfa.phone` (test builds: `org.umfa.phone.debug`), with
  Umfa's icons.
- The launcher opens `engine/src/main/java/org/umfa/phone/UmfaActivity.kt`.
- No longer downloads Google's list of phones to find the phone's shop name.
- Three places that had KDE's app id written out now use the app's own.
- No "report a bug" link to KDE.
- `ui/` is compiled into the app (`build.gradle.kts`). It is not a Gradle module,
  because KDE's licence report cannot read one.
- Left out: `.gitlab*` and `fastlane/` (KDE's own checks and store pages).

Still KDE's: every screen after the first, the About page's authors and links,
and `KDE Connect` in the logs.

## Building

`.github/workflows/phone-app.yml` does it on GitHub, started by hand only; the
APK is the run's `umfa-phone` download. No build has finished yet.

Two keys, for two apps:

- **Test builds** (`umfa-phone`) are signed with `engine/debug.keystore`, the key
  KDE Connect publishes with its own code. Anyone has it, so a test build is for
  your own phone only. It is a separate app (`.debug`) from the real one.
- **The app for people** (`umfa-phone-signed`, the workflow's `signed` box) is
  signed with Umfa's own key, which is not in the repository. Make it once with
  `./apps/umfa-phone/make-key.sh`, and keep a copy off this computer: without it
  the app on people's phones can never be updated.

## Trying a build

1. Turn KDE Connect off on the phone (both use the same network ports).
2. Install the APK. Android asks to allow installing from that app.
3. Open Umfa, press "Pick a computer", pick yours and accept on the computer.
