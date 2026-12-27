# Umfa Bring

Copies a person's own files from a Windows drive into Home. The plan is in
`docs/BRING-FILES.md`.

So far only the engine, `core/`: plain Rust with no Qt and no libraries. It is
given a drive that is already open, and only reads it. Test it with:

    cargo test

Not built: the screen, finding and opening drives, browsers, encrypted drives.
It is not in the image.
