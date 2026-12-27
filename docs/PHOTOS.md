# Umfa Photos

Takes Gwenview's place as what opens pictures. Gwenview is still installed, to be
removed once a boot test shows Photos working.

## Works

- A folder's photos by the day they were taken; subfolders in the sidebar,
  Favourites, search by name, "Open folder".
- One photo large: arrows, strip, zoom and drag, turning the view (the file is
  not changed), slideshow (F5), favourite, move to Bin, wallpaper, print.
- Details: date, size, camera, settings, folder.
- "Send to phone", to a phone paired through KDE Connect.
- Remove the location from a JPEG. It asks twice, keeps the date and camera, and
  checks the result before replacing the file.

- Editing: cut (free, square, 4:3, 16:9), turn, mirror, light, contrast,
  colour, warmth, sharpness, undo and redo. Always saved as a copy, "name
  (edited)", never over the original. A copy of a JPEG keeps the date, camera
  and place, and nothing that could still show what was cut away.

The sliders are drawn by `gui/shaders/adjust.frag` and saved by
`core/src/edit.rs`: keep the two alike.

Keys: E (edit; then Ctrl+Z, Ctrl+Shift+Z, Ctrl+S), Left, Right, Delete, I (details), F (favourite), R (turn), Ctrl +/-/0,
F5, Ctrl+O, Ctrl+W, Esc.

## Left

- Remove Gwenview, after a boot test.
- Camera RAW files are not listed.

## Not tried

- "Send to phone" with a real phone.
- On Plasma: wallpaper, the Bin, printing and the folder chooser were tried with
  stand-ins or GNOME's own.
- Editing on a computer without real graphics: the sliders do not show there.
- Cutting with the keyboard: there is no way yet, only the shapes and sliders.
- A window smaller than 900×640, very large folders, and HEIC, AVIF, WebP or
  TIFF files.
