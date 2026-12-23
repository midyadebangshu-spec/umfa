# Umfa default settings

How defaults are shipped:
- **System-wide:** `scripts/apply-kde-defaults.sh` writes `/etc/xdg/kdeglobals` and `/etc/xdg/dolphinrc` with `kwriteconfig6`. This merges into existing files and applies to every user who hasn't overridden a setting.
- **Per new user:** files under `overlay/etc/skel/` are copied into each new account's home folder at creation.

## Dolphin (file manager)
| Setting | Value | Why |
|---|---|---|
| Open items | **double-click** (`kdeglobals [KDE] SingleClick=false`) | Matches Windows/macOS habits. Applies to the whole desktop, not only Dolphin. |
| Default view | **Details** (skel `view_properties/global/.directory`, `ViewMode=2`) | Shows name, date, type and size, as in Windows Explorer. |
| Columns | name, modified, type, size | Familiar layout. |
| Full path in title bar | on | Users can see where they are. |
| Browse through archives | on | Zip files open like folders. |
| Remember opened tabs | off | Always starts clean. |
| Status bar free space and zoom slider | on | Discoverable controls. |
| One view style everywhere | on | Predictable, with no per-folder surprises. |

## Not done yet (needs a running desktop)
These are best captured by configuring a real Dolphin in a VM and copying the resulting files, not by writing them blind:
- **Toolbar and menu layout.** Dolphin's toolbar is defined by a `dolphinui.rc` file. Copy the stock one from the image, edit it, and ship the override. Path to confirm on 26.04.
- **Places sidebar** (`user-places.xbel`): Home, Desktop, Documents, Downloads, Pictures, Music, Videos, Trash, in Umfa's order.
- **Context-menu entries** (compress, share, open terminal here).
- **Icons and colours:** done by the Umfa theme once the Figcraft assets exist.

## Verify list
- Every `dolphinrc` key name in `apply-kde-defaults.sh`.
- `ViewMode=2` means Details, and the `VisibleRoles` names are valid.
- `kwriteconfig6` comes from `libkf6config-bin` on 26.04.
