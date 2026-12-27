# Umfa Documents

Reads, marks up and prints PDF files. The plan, with what is built, is in
`docs/DOCUMENTS.md`. It is not in the image yet: Okular is still what opens PDFs
there.

`core/` is plain Rust: Poppler for drawing, finding, selecting and marking, the
recent list, and printing through `lp`. `gui/` is the screens.

    ./preview.sh [light|dark] [file.pdf]

The preview is the real thing: it opens real files and prints on real printers.

Building needs `libpoppler-glib-dev`. Poppler is under the GPL, so this app is
too.

    cargo test -p umfa-documents-core -- --include-ignored

The ignored tests need Ghostscript (`gs`), which makes their locked file.

## Licence

Copyright (C) 2026 Midya. GPL version 3 or later; see `LICENSE`. The rest of Umfa
is under other terms (`LICENSE` at the top of the project).
