# Umfa Tools

A simple screen for one job of a terminal program. The plan is
`docs/TOOL-CARDS.md`.

So far only the engine (`core`): it reads a card (`cards/*.json`), builds the
command, runs it with progress and Cancel, and never writes over a file. There is
no screen, and it is not in the image.

Its tests run the real `ffmpeg`, `pdfunite`, `pdfseparate`, `pdftoppm` and `gs`
of the computer:

```bash
cargo test
```

Not done: the check for free space; cards 2 to 10 as files (the engine is tried
with their kinds of command for video, pictures and PDFs).
