# Remove Metadata

A right-click option that takes the hidden details out of files before they are
shared: where a photo was taken, who wrote a document, which phone filmed a
video. It shows what each file carries, then saves a clean copy beside it, or
replaces the original if asked.

| Files | What goes | What stays |
|---|---|---|
| JPEG, PNG, WebP | Location, camera, date, names, comments, editing details, preview picture, anything after the end | The picture (not re-encoded), colour profile, which way up |
| MP4, MOV, M4A | Location, phone, date, titles and tags | Picture and sound; a hidden GPS data track, if there is one (the window says so) |
| DOCX, XLSX, PPTX, ODT, ODS, ODP, ODG | Author, title, dates, program, company, custom fields, preview | The text, with any comments and tracked changes and their names (the window says so) |
| MP3 | Tags | The sound |

Not yet: PDF, HEIC, TIFF, GIF, RAW. These are refused, not half cleaned.

- `core/` — the engine, in Rust with no dependencies. `cargo test`.
- `gui/` — the window. `preview.sh [ready|done|empty] [light]` shows it with
  sample files.
- `data/` — the right-click entry for Dolphin. Not tried in Plasma yet.
