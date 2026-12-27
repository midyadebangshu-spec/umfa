# Umfa Restore

Takes the system and its apps back to how they were. Files in Home stay.

- A restore point is made before every change apt makes (Snapper's own hook),
  and when the person asks. About the last ten changes are kept.
- To restore, the running system (`@`) is moved aside as `@before-restore`, a
  writable copy of the restore point takes its name, and it starts at the next
  restart. The one kept can be swapped back ("Undo that restore").
- With disk encryption the installer puts `/boot` on its own partition. A copy
  of the kernels and GRUB's menu is then kept in the system, after every change
  and at each start, and put back with it.
- It needs the disk laid out by the installer (`scripts/installer-btrfs.sh`).
  On any other disk, and in the live session, the app says so and does nothing.

`core/` is plain Rust and holds `umfa-restore-helper`, the only part that runs
as root. `gui/` is the screen. `preview.sh` shows it with made-up points.

Limits:

- **Not yet tried on an installed Btrfs system**, encrypted or not. The disk
  and startup-file steps are tested with plain folders, and in the boot test on a
  small Btrfs disk.
- The boot menu has "Go back to an earlier day" (our own entry: grub-btrfs is not
  in Ubuntu 26.04). It has not been chosen on a real start yet. With the desktop
  up but broken, Ctrl+Alt+F3, `snapper list`, then
  `sudo umfa-restore-helper restore <number> && sudo reboot` also works.
- Installing from Flathub makes no restore point of its own.
