# Tool cards: plan (2026-12-28)

Step 1, the engine, is written (2026-12-29, `apps/umfa-tools/core`). No screen,
not in the image.

A simple screen for one job of a terminal program, so nobody has to type the
command. The decisions are in `ROADMAP.md` ("task cards for terminal tools");
this is how to build them. App: `apps/umfa-tools/{core,gui}`, QML screen, Rust
backend. The name is **Umfa Tools** (chosen 2026-12-28).

## What a person sees

Mock-up: `design/tools/`. Each screen is one column about 520 wide, in the
middle of a 900×640 window; controls are not spread across the window.

The app opens on a short list of jobs, with a search box. A job opens its card:

1. The file or files: choose, or drop them on the window.
2. Two or three choices at most, in plain words ("Smaller file … Better
   picture", not "CRF").
3. **Save as**, already filled in, beside the original.
4. The exact command, in small text, with **Copy**.
5. One button. Then progress and **Cancel**, and at the end **Show in folder**.

The same card opens from a right click on a file in Dolphin, with the file
already in it.

## The card

A card is a JSON file. One QML screen draws any card.

```json
{
  "id": "video-convert",
  "name": "Convert a video",
  "says": "Makes a copy that plays on more devices",
  "program": "ffmpeg",
  "opens": ["video/*"],
  "fields": [
    { "id": "input", "kind": "file", "label": "Video" },
    { "id": "quality", "kind": "slider", "label": "Quality",
      "ends": ["Smaller file", "Better picture"], "from": 28, "to": 18, "value": 23 },
    { "id": "silent", "kind": "tick", "label": "Leave out the sound", "words": ["-an"] },
    { "id": "output", "kind": "save", "name": "{input.name} converted.mp4" }
  ],
  "command": ["-i", "{input}", "-c:v", "libx264", "-crf", "{quality}",
              "-c:a", "aac", "{silent}", "{output}"],
  "progress": "ffmpeg"
}
```

| Field kind | Gives |
|---|---|
| `file`, `files` | A full path, or one word for each file |
| `choice` | The words of the option picked |
| `slider` | A number between `from` and `to` |
| `tick` | Its words when ticked, nothing when not |
| `number`, `time` | What was typed, checked first |
| `save` | Where the result goes |
| `folder` | A new folder, for a job with several results (cards 8 and 9) |

A card can say `"each": true`: the command then runs once for every file, and
the progress counts them. `"must_shrink": true` keeps the result only if it is
smaller, and `"span": ["from", "to"]` names the times a piece is cut between, for
the progress bar.

## Rules the engine keeps

A card is a way to run a program, so these are in the engine, not left to cards.
(The Advanced form below can keep only some of them.)

- **No shell.** The command is a list of words, and each `{…}` is filled inside
  its own word. A file named `; rm -rf ~` stays a file name.
- **Full paths only,** so a name starting with `-` is never read as an option.
- **A fixed list of programs:** `ffmpeg`, `pdfunite`, `pdfseparate`, `pdftoppm`,
  `gs`. A card naming any other is not loaded.
- **Cards come from `/usr/share/umfa/cards` only.** Nothing from the home folder
  or a download, in version 1.
- **Never as administrator. Nothing from the network** (`ffmpeg` is held to
  files; `gs` keeps its `-dSAFER`). The engine adds these words itself, and
  refuses a card that writes them or anything that undoes them.
- **The program never gets the real output name.** It writes into a new, empty
  folder beside it. When it has finished and the result is there and not empty,
  Umfa moves it into place, never over a file. On Cancel or failure the folder
  is removed. A name already taken is asked about on the screen first.
- Nothing typed is waited for: the program's input is closed.

## Found by trying the commands

On the development PC (Ubuntu 24.04: ffmpeg 6.1, Ghostscript 10.02), with
made-up files. The image has newer versions, so try them again there.

| Seen | So |
|---|---|
| `pdfunite` writes over an existing file without a word | The new-folder rule above |
| `ffmpeg` refuses to write over a file, yet reports success | Trust the result, not the exit code alone |
| Ghostscript made a small text PDF **bigger** (2.4 kB to 3.3 kB) | If not smaller, say so and keep nothing |
| Cutting video without re-encoding gave 2.08 s for 2 s | Say "close to these times"; offer an exact, slower cut |
| A file name holding `$(…)` ran nothing | |
| `ffmpeg` reads a picture named `photo %03d.jpg` as a row of numbered pictures | The engine says `-pattern_type none` for such names |
| `ffmpeg -progress` reports the time done | With the length from `ffprobe`, a real percentage |

## The first ten cards

| # | Card | Program | Choices |
|---|---|---|---|
| 1 | Convert a video | `ffmpeg` | Quality, sound |
| 2 | Make a video smaller | `ffmpeg` | Picture size |
| 3 | Cut a piece out of a video | `ffmpeg` | From, to, exact |
| 4 | Save the sound from a video | `ffmpeg` | MP3 or M4A |
| 5 | Convert a sound file | `ffmpeg` | Format, quality |
| 6 | Make pictures smaller | `ffmpeg` | Longest side; many files |
| 7 | Join PDF files | `pdfunite` | Order |
| 8 | Split a PDF into pages | `pdfseparate` | First and last page |
| 9 | Turn PDF pages into pictures | `pdftoppm` | PNG or JPEG, sharpness |
| 10 | Make a PDF smaller | `gs` | Screen, or print |

`ffmpeg` and `poppler-utils` are already in `packages/add.list`. Whether the
image holds Ghostscript is to be checked, and added if not.

For video, the Store still offers HandBrake for more than these cards do.

## When something goes wrong

A plain sentence for the usual cases (no space, no permission, a damaged or
locked file), then **Details** with the program's last lines. Free space is
checked before starting (not in the engine yet).

## Any tool (Advanced): after version 1

Added 2026-12-28. A tool the person installed gets a screen without waiting for a
card. A tool that has a card opens the card; any other gets an **Advanced** form
made from its own help. A card for a program that is not in the image shows only
once the program is installed.

**Which tools are listed.** A searchable list of the ones the person added:
packages they asked for that are not in the image (`apt-mark showmanual`, less a
list the image build saves), and programs in `/usr/local/bin` and
`~/.local/bin`. The system's own commands, such as `rm`, `dd` and `mkfs`, are
not listed.

**The form.** Options with their line of help and a search box; tick one, and
type its value where it takes one. Below it, a box for what the tool works on,
with **Add file**. Then the exact command, **Run**, what the tool prints, and
**Cancel**.

**Reading the help.** The manual page first, which runs nothing. Without one,
the tool's `--help`, with its input closed, a time limit, in an empty folder.
If no options can be read, the screen says so and offers Konsole.

**What still holds:** no shell; each word stays one word; never as
administrator; nothing typed is waited for. Shells and interpreters (`sh`,
`bash`, `python3`) and `sudo`, `pkexec`, `su` are refused.

**What does not hold:** Umfa cannot know which word is a result, so it cannot
keep files from being written over or deleted, or hold a tool off the network.
The screen says so, before the first run of a tool and in a line above **Run**:
"Umfa has not checked this tool. Some options delete or replace files."

**Will not work:** tools typed into while they run (`vim`, `top`), and jobs
needing the administrator. Tools built round sub-commands (`git`, `ip`) show
few options; type the rest in the box.

| Step | What | Tested with |
|---|---|---|
| 7 | The list of added tools | Made-up package lists |
| 8 | Read a manual page or `--help` into a form, and run it | Saved help texts from real tools |

## Not in version 1

- Cards a person writes or downloads. It would need a warning worth reading,
  and a way to see what a card can do.
- The Advanced form above.
- Cards made from a program's help by itself. AI may draft a card; a person
  checks it (`ROADMAP.md`).
- One card feeding another, and anything needing the administrator.
- "Make it under 200 KB" (upload forms often ask). One command cannot aim at a
  size; it needs tries in a loop. A good second-version card.

## Steps

| Step | What | Tested with |
|---|---|---|
| 1 | Engine: read a card, build the words, run, progress, cancel, move into place | Rust tests with made-up files, awkward names among them |
| 2 | The screen, and the app's list of jobs | `preview.sh` |
| 3 | Card 1, from choosing to the finished file | A real video on the development PC |
| 4 | Cards 2 to 10 | One test each |
| 5 | Right-click entries, and the jobs in Umfa Search by plain words | `preview.sh`, then a boot test |
| 6 | Into the image: package, menu entry, build and test lists | CI |

Roadmap says to build this after installing has been tested.

## Open

- Whether `pdfunite` keeps filled form fields and bookmarks. Try before card 7.
- Whether the image's `ffmpeg` has the H.264 (`libx264`) and MP3 writers.
- How well help can be read. A first count of lines starting with an option:
  40 to 330 for `curl`, `rsync`, `tar` and `ffmpeg` (some are only mentions), and
  `nmap` (a Snap on the development PC) had no manual page there.
