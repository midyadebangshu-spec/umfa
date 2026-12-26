# Umfa Photos

The image viewer: `core` is the engine, `gui` the screens. The design is in
`design/photos/`, the notes in `docs/PHOTOS.md`.

    ./preview.sh [light|dark] [photo or folder]

The preview works on your real pictures: Bin, Remove location and Print are real.

    cargo test -p umfa-photos-core
