# Umfa Documents: plan (2026-12-27; step 1, the marking half of step 2, and most of step 3 built)

Our own viewer for PDF files, doing what Ubuntu's Document Viewer (Papers) does,
in Umfa's look. It takes Okular's place. QML screens, Rust backend,
`apps/umfa-documents/{core,gui}`.

## What it does, in order of building
| Step | Holds |
|---|---|
| 1. Read and print (built) | Open from Files or a button; recent files; continuous scroll; go to page; zoom, fit width, fit page; rotate; pages and contents at the side; search; select and copy; links; password-protected files; opens where you left off; print |
| 2. Fill in and mark | Mark (built): highlight, underline, strike through, note, draw, erase, undo, save. Still to do: fill in forms |
| 3. Into the image | Opens PDFs by default (built). Still to do: boot test; take Okular out |
| Later | Sign, full-screen presentation, comic books and DjVu |

Printing goes to CUPS with the file itself: printer, copies, which pages, one or
both sides.

## Engine: Poppler
The library Okular uses. Papers grew out of Evince, which draws with it too. It
draws pages, finds text, and can fill forms and add marks. Rust talks to it
through `poppler-rs`, so there is no C++ of our own.

Turned down:
- **Qt's own PDF module:** its QML parts scroll, search and select, but list
  nothing for filling forms or marking.
- **The `poppler-utils` commands** (Quick Look uses them): they draw pages, but
  cannot select, fill or mark.

To know:
- Poppler is under the GPL, so this app must be too. The repository has no
  licence file yet.
- `poppler-rs` 0.26 needs Rust 1.92. This PC has it; the image build is to be
  checked.
- Building needs `libpoppler-glib-dev` on this PC and in the image build, and
  the Rust crates for Poppler and Cairo.

## Step 1 as built
`apps/umfa-documents/{core,gui}`; `preview.sh` opens it, `preview.sh light file.pdf`
opens a file in the light look.

- Keys: Ctrl+O, Ctrl+F, Ctrl+P, Ctrl+C, Ctrl+plus and minus, Ctrl+0 (fit width),
  arrows, Page Up and Down, Home, End.
- Pages are drawn on a second thread, into the person's memory-backed folder,
  and removed on closing.
- The recent list (file and page) is in `~/.local/share/umfa/documents.json`.
- Only `http`, `https` and `mailto` links open. A link to a file or a program
  does nothing.
- A locked file is printed from a copy without the password, removed once CUPS
  has taken it.

Tried on the development PC, driving the built app, with made-up PDF files and
stand-ins for the printing and link-opening commands.

Not tried: a real printer; Plasma; files made by other programs (scans, forms,
very large ones, right-to-left text); dropping a file on the window; the engine
built on Ubuntu 26.04.

## Marking as built
- Marks are the PDF's own annotations, so other viewers show them. No name is
  written into the file.
- Saving asks: a copy (`name (marked).pdf`) or over the original. Closing or
  opening another file with unsaved marks asks too. Logging out does not: unsaved
  marks are then lost.
- Undo goes back to the last save.
- Keys: Ctrl+S, Ctrl+Z, Ctrl+Enter keeps a note, Esc puts the pen down.
- **A drawing is a picture, not a true pen mark.** Poppler 24.02 (this PC) has no
  pen mark. It stores the picture uncompressed, so one drawing adds up to about
  1.6 MB. Ubuntu 26.04's Poppler may have the true mark: to be checked.
- Poppler 24.02 loses a drawing on saving unless its picture is attached after
  the stamp is on the page. A test covers it.
- Words that run sideways on the screen get a highlight with badly rounded ends.

Tried on the development PC, with made-up files: each mark on the built app,
placement by test on turned and trimmed pages, and the saved marks drawn by
Ghostscript. Not tried: Okular, Firefox or a phone opening a marked file; a
signed or a scanned document; touch or a drawing tablet.

## Screens
One window, about 900×640:

- **Top:** open, show the side, page number, zoom, search, print.
- **Side:** small pages, or the contents where the file has them.
- **Middle:** the pages. With nothing open, an Open button and recent files.

## Rules
- Nothing leaves the computer. A link to the web opens only when clicked.
- Scripts inside a PDF are not run.
- Saving a filled or marked file never loses the original without asking.

## In the image
Since 27 December 2026 the image holds Documents and opens PDF files with it.
Okular stays until ours fills in forms. No boot test of it yet.

Step 3 added: `libpoppler-glib-dev` to the image build, the Poppler library
to the image, the app to `build-iso.yml`, `build-iso.sh` and `rebrand.sh`.

It also changed `packages/add.list`, `packages/apps.md`, `CLAUDE.md`, the Windows helper's entry
for Acrobat and Foxit (`apps/umfa-winhelper`), and Monitor's app names.
