# Umfa Bring

Copies a person's own files from a Windows drive into Home. The plan is in
`docs/BRING-FILES.md`.

- `core/`: plain Rust with no Qt: finding and opening drives, looking through
  them, copying, the browsers, and what the screens show. Test with
  `cargo test` (needs `libsqlite3-dev`).
- `gui/`: the screens and the cxx-qt bridge.
- `preview.sh`: the screens with made-up drives, copying into a made-up Home.

A drive is only ever opened read-only. Not built: encrypted drives.
