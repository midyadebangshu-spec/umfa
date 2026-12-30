# The Umfa phone app: design (29 December 2026)

Step 1 is written; no build has finished (`apps/umfa-phone/`). Pictures of the design:
`design/phone/dark.png` and `light.png`, drawn by `design/phone/render.sh`.

Built from KDE Connect's Android app, changed (ROADMAP 5.2), with its screens
written in Kotlin with Jetpack Compose, Android's own screen toolkit. GPL. The
designs were agreed on 29 December 2026.

Compose was chosen over Flutter the same day: KDE's app already builds with it,
so there is no second toolkit and no bridge between two languages. The price is
plainer glass on older phones, and screens that an iPhone app could not reuse.

## The idea

The phone and the computer are two drops of water. Near each other they run into
one; when the computer cannot be reached they stand apart. Files travel across
as small yellow drops.

## Screens of version one

| Screen | What it does |
|---|---|
| Pair | Scan the code on the computer, or pick it from a list |
| Home | Send files, send copied text, ring the computer, phone alerts on or off |
| Sending | Each file and how far it is, and stop |
| Photos | New photos copy to the computer over Wi-Fi |
| Remote | The phone as mouse and keyboard, and media buttons |
| Away | What to check, look again, and where the computer was last reached |

## The code

KDE Connect's engine stays as it is, and our Compose screens go over it. The
engine cannot easily be lifted out: its `Device`, `BackgroundService` and
`Plugin` classes use its own screens, notifications and resources. So the whole
app stays. Writing the protocol again was the other way: much more work.

```
apps/umfa-phone/
  engine/    KDE Connect's Android app, one released version, changed little
    …/org/umfa/phone/   our code that joins the screens to KDE's classes
  ui/        our screens, glass and pretend data, compiled into the same app
```

Changes to KDE's code: the app's name and id, the launcher opens our screens,
its notifications lead to them, and the code that joins the two. In version one
the share sheet, permission questions and settings keep KDE's look.

### Screens and engine

`ui/` uses none of KDE's code. It holds one Kotlin interface, `Phone`:

| Screens ask | Engine tells |
|---|---|
| look for computers, pair, accept, unpair | the computers and their state |
| send these files, stop | how far each file is |
| send copied text, ring, alerts on or off | |
| move, click, scroll, type | |
| play, pause, next, volume | what is playing |

What the engine tells arrives as `StateFlow`; no other state library. The real
`Phone` is in `engine/`. A pretend one in `ui/` lets screens be tried and
pictured with no computer.

### Look

The glass is `liquidglass.frag` rewritten in AGSL, Android's shader language,
over the bundled wallpaper. The two drops are the same shader with the shapes
joined. AGSL needs Android 13. On older phones (down to Android 6) version one
shows a see-through panel that does not bend, and drops drawn plain. Inter is
bundled; nothing is fetched at run time.

### What is new work

- **Pairing by code.** Settings, Phone on the computer gets "Add a phone": a code
  holding its id and addresses. The phone adds the address to KDE Connect's own
  list (`device_list_preference`) and asks to pair. You still press Accept once.
  Read it with ZXing, not Google's ML Kit, which reports usage to Google.
- **Photos.** No phone protocol change: a small Rust program on the computer
  opens the phone's storage through KDE Connect (SFTP) and copies new photos,
  never deleting. The switch and "last copied" are one small file on the phone.
  Needs the all-files permission on Android 11 and later.
- **Where you last reached it.** Kept on the phone. Needs location "all the
  time", so it is off until asked for.

### Building

No Android tools on the development PC: GitHub builds the APK (`phone-app.yml`,
started by hand, never by a push: the free minutes are limited). Test builds are signed with KDE's
public debug key, so a new one installs over the old one; Umfa needs its own key
before the app is given to anyone. Pictures of each screen, taken on an Android
emulator there, come with step 2. Each release carries its source.

### Steps, each ending in something to try

1. KDE's app plus one Compose screen, named Umfa, built by the workflow,
   installs on a phone and still pairs.
2. All six screens with pretend data, glass and drops.
3. Real computers: find, pair, Home, Away.
4. Files, copied text, ring, alerts.
5. Remote.
6. Scan the code (phone and computer).
7. Photos (phone and computer).
8. Where you last reached it.

While testing, turn KDE Connect's app off: the two use the same network ports.

## To check

- **Nothing is built yet.** The first run shows whether KDE's release builds in
  our workflow; a phone then shows whether it still pairs under the new name.
- When media controls are used, KDE's code fetches the cover picture from the web
  address the computer gives. Look at this in step 5.
- Which Android version the test phone runs: below 13 it shows the plainer glass.
- Emulator screen pictures with the shader, not tried.
- SFTP write access and the computer's mount call, not tried on a device.

## Open

- The app id (suggested `org.umfa.phone`) cannot change once published.
- Whether plainer glass is enough before Android 13, or we draw the bend there
  ourselves (more work).
- Where people get it: an APK, F-Droid or Google Play, which limits the
  all-files and text-message permissions.
