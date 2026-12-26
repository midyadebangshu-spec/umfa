# Umfa Backup

Copies a person's own files to a drive, and brings them back. The plan is in
`docs/BACKUP.md`. Restore (`../umfa-restore`) is for the system; this is for
Home.

`core/` is plain Rust: the drives, what is remembered, what each step does, and
running `restic`. It also builds `umfa-backup-daily`, which the timer in
`overlay/usr/lib/systemd/user/` runs. `gui/` is the screens. The image build includes it, but no image
has been built with it yet, and it has not been tried with a real drive.

    ./preview.sh [light|dark] [--new]

The preview's drives, backups and files are made up; nothing on the computer is
read or copied. `--new` starts before a drive is chosen. The password `wrong` is
refused, to show what that looks like.

The test against restic itself needs version 0.17 or newer:

    UMFA_RESTIC=/path/to/restic cargo test -p umfa-backup-core -- --ignored

Without one, `cargo test` checks only how restic's answers are read.
