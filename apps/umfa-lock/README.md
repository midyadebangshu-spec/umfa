# Umfa login and lock screens

One screen (`UmfaScreen.qml`) with two holders:

| Screen | Where it lives in `overlay/` | Run by |
|---|---|---|
| Login | `usr/share/sddm/themes/umfa/` | SDDM |
| Lock | `usr/share/umfa/lockscreen/` | kscreenlocker |

The lock screen replaces Plasma's `LockScreen.qml`, with a diversion set up in
`scripts/customize-chroot.sh`. If a lock screen ever fails to unlock:
Ctrl+Alt+F3, log in, `loginctl unlock-sessions`.

`preview.sh [lock] [light] [plain]` shows either screen with a made-up system
behind it (password `umfa`). Not yet tried in SDDM or Plasma.
