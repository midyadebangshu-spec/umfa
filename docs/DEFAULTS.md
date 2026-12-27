# Umfa default settings

How defaults are shipped:
- **System-wide:** `scripts/apply-kde-defaults.sh` writes `/etc/xdg/kdeglobals` and `/etc/xdg/dolphinrc` with `kwriteconfig6`. This merges into existing files and applies to every user who hasn't overridden a setting.
- **Per new user:** files under `overlay/etc/skel/` are copied into each new account's home folder at creation.

## Dolphin (file manager)
| Setting | Value | Why |
|---|---|---|
| Open items | **double-click** (`kdeglobals [KDE] SingleClick=false`) | Matches Windows/macOS habits. Applies to the whole desktop, not only Dolphin. |
| Toolbar | back, forward, location, search, icons, details, menu | One row. Everything else is in the menu. |
| Menu bar | hidden (Dolphin's own default) | The menu button holds it. |
| Default view | **Details** (skel `view_properties/global/.directory`, `ViewMode=2`) | Shows name, date, type and size, as in Windows Explorer. |
| Columns | name, modified, type, size | Familiar layout. |
| Row height | 36 px (`IconSize=32`) | Easy to hit. |
| Arrows beside folders | off | Plain list. |
| Location bar | short (Home › Documents) | Dolphin's own default. |
| Browse through archives | on | Zip files open like folders. |
| Remember opened tabs | off | Always starts clean. |
| Status bar | full width, with room left and zoom slider | Discoverable controls. |
| One view style everywhere | on | Predictable, with no per-folder surprises. |

The toolbar is `overlay/usr/share/kxmlgui5/dolphin/dolphinui.rc`, a copy of Dolphin's
with only the toolbar changed. A newer Dolphin that raises its version number ignores
it and shows its own, so make the copy again then.

The sidebar is left as KDE makes it. Its list lives in each person's own
`user-places.xbel`, with their home folder's path in it, so it cannot be shipped
ready-made. It has a "Recent" group, puts Music above Pictures and Network above Devices.

## Not done yet (needs a running desktop)
- **Context-menu entries** (compress, share, open terminal here).

## Verify list
- The toolbar, sidebar, rows and status bar, in the boot test's `files` picture.
- `ViewMode=2` means Details, and the `VisibleRoles` names are valid.
- `kwriteconfig6` comes from `libkf6config-bin` on 26.04.
