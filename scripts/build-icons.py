#!/usr/bin/env python3
"""Generate Umfa app icons: solid shapes, grey with a little amber, no background tile.

Every icon is one opaque shape with its details painted on top: no holes or gaps.
There are two sets, one per theme: silver for the dark look (icon theme Umfa) and
a soft grey for the light look (Umfa-light). The colours are fixed, so KDE does not
recolour them: taken from the text colour they came out almost black in the light
look. A gradient laid over the grey parts shades them.
Usage: build-icons.py [ICONSDIR]
"""
import math
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
ICONS = Path(sys.argv[1]) if len(sys.argv) > 1 else REPO / "overlay/usr/share/icons"
# Per icon theme: the grey of the shapes, and of their second details
LOOKS = {"Umfa": ("#e4e6ea", "#8A919C"), "Umfa-light": ("#8C94A2", "#E4E6EA")}
# Deeper than the brand yellow (#FFCC00), which is too close to the light grey to stand out
AMBER = "#F29900"
# Light from above, over whatever grey lies under it
SHADE = ('<defs><linearGradient id="shade" x1="0" y1="0" x2="0.3" y2="1">'
         '<stop offset="0" stop-color="#ffffff" stop-opacity="0.45"/>'
         '<stop offset="0.45" stop-color="#ffffff" stop-opacity="0"/>'
         '<stop offset="1" stop-color="#000000" stop-opacity="0.30"/></linearGradient></defs>')


def shade(d):
    return f'<path fill="url(#shade)" d="{d}"/>'


def body(d):
    return f'<path fill="{BODY}" d="{d}"/>' + shade(d)


def paint(d, colour=AMBER):
    return f'<path fill="{colour}" d="{d}"/>' + (shade(d) if colour == MID else "")


def arc(d, width):
    return f'<path fill="none" stroke="{AMBER}" stroke-width="{width}" stroke-linecap="round" d="{d}"/>'


def box(x, y, w, h, r):
    return (f"M{x+r} {y}h{w-2*r}a{r} {r} 0 0 1 {r} {r}v{h-2*r}a{r} {r} 0 0 1 {-r} {r}"
            f"h{-(w-2*r)}a{r} {r} 0 0 1 {-r} {-r}v{-(h-2*r)}a{r} {r} 0 0 1 {r} {-r}Z")


def dot(cx, cy, r):
    return f"M{cx-r} {cy}a{r} {r} 0 1 0 {2*r} 0a{r} {r} 0 1 0 {-2*r} 0Z"


def gear(cx, cy, outer, inner, teeth=8):
    points = []
    for t in range(teeth):
        for turn, r in ((-.30, inner), (-.18, outer), (.18, outer), (.30, inner)):
            a = (t + turn) * 2 * math.pi / teeth
            points.append(f"{cx + r * math.sin(a):.1f} {cy - r * math.cos(a):.1f}")
    return "M" + "L".join(points) + "Z"


def glyphs():
    return {
        "files": paint("M24 38a8 8 0 0 1 8-8h22l10 10h32a8 8 0 0 1 8 8v30H24Z") + body(box(24, 50, 80, 48, 8)),
        "videos": body(dot(64, 64, 42)) + paint("M52 44v40l34-20Z"),
        "images": body(box(22, 28, 84, 72, 12)) + paint("M30 90L54 60L70 79L80 69L98 90Z", MID) + paint(dot(82, 49, 9)),
        "documents": body("M38 22h36l24 24v52a8 8 0 0 1-8 8H38a8 8 0 0 1-8-8V30a8 8 0 0 1 8-8Z")
                     + paint("M74 22l24 24H78a4 4 0 0 1-4-4Z") + paint(box(44, 64, 40, 8, 4) + box(44, 82, 28, 8, 4), MID),
        "calculator": body(box(30, 20, 68, 88, 12)) + paint(box(40, 30, 48, 20, 5))
                      + paint("".join(dot(x, y, 6) for y in (64, 80, 96) for x in (46, 64, 82)), MID),
        "clock": body(dot(64, 64, 42)) + paint("M59 36h10v25l17 12-6 9-21-15Z"),
        "help": body(dot(64, 64, 42)) + arc("M51 53a13 12 0 1 1 18 11c-4 2-5 4-5 9", 10) + paint(dot(64, 87, 7)),
        "monitor": body(box(20, 26, 88, 64, 10) + box(56, 86, 16, 16, 0) + box(40, 96, 48, 12, 6))
                   + paint(box(36, 58, 14, 20, 3) + box(78, 50, 14, 28, 3), MID) + paint(box(57, 40, 14, 38, 3)),
        "settings": body(gear(64, 64, 45, 34)) + paint(dot(64, 64, 17)),
        "store": body("M34 28h60a6 6 0 0 1 6 5.6l5 62a9 9 0 0 1-9 9.4H32a9 9 0 0 1-9-9.4l5-62A6 6 0 0 1 34 28Z")
                 + arc("M48 46v4a16 16 0 0 0 32 0v-4", 9),
        "terminal": body(box(20, 28, 88, 72, 12)) + paint("M34 48l8-8 24 24-24 24-8-8 16-16Z")
                    + paint(box(68, 76, 28, 10, 3), MID),
        # Files coming in to a tray
        "bring": body("M20 66h24a5 5 0 0 1 5 5 15 15 0 0 0 30 0 5 5 0 0 1 5-5h24v30a12 12 0 0 1-12 12H32a12 12 0 0 1-12-12Z")
                 + paint("M57 20h14a4 4 0 0 1 4 4v18h11a3 3 0 0 1 2.3 5L66.3 69a3 3 0 0 1-4.6 0L39.7 47a3 3 0 0 1 2.3-5h11V24a4 4 0 0 1 4-4Z"),
        "phone": body(box(30, 20, 68, 88, 14)) + paint(dot(64, 82, 7))
                 + arc("M50 66a20 20 0 0 1 28 0M42 52a32 32 0 0 1 44 0", 8) + paint(box(54, 96, 20, 5, 2.5), MID),
    }


# Which drawing each app uses
NAMES = {
    "files": ["org.kde.dolphin", "system-file-manager"],
    "videos": ["haruna", "org.kde.haruna", "umfa-videos"],
    "images": ["gwenview", "org.kde.gwenview", "umfa-photos"],
    "documents": ["okular", "org.kde.okular", "umfa-documents"],
    "calculator": ["kcalc", "org.kde.kcalc", "accessories-calculator"],
    "clock": ["kclock", "org.kde.kclock"],
    "monitor": ["utilities-system-monitor", "org.kde.plasma-systemmonitor"],
    "settings": ["systemsettings", "preferences-system"],
    "store": ["plasmadiscover", "kubuntu-manage-software"],
    "terminal": ["konsole", "utilities-terminal"],
    "phone": ["kdeconnect"],
    "help": ["umfa-help"],
    "bring": ["umfa-bring"],
}

# Folders, for Files: the Files icon's own shape, with a sign on the front
BACK = "M14 30a8 8 0 0 1 8-8h28l12 12h44a8 8 0 0 1 8 8v46H14Z"
FRONT = box(14, 44, 100, 62, 9)


def signs():
    """What a special folder carries on its front, centred at 64, 75"""
    return {
        "": "",
        "home": "M42 76L64 57l22 19h-7v19H70V82H58v13H49V76Z",
        "desktop": box(44, 61, 40, 24, 3) + box(55, 89, 18, 5, 2),
        "documents": box(47, 62, 34, 5, 2) + box(47, 73, 34, 5, 2) + box(47, 84, 22, 5, 2),
        "download": "M58 58h12v18h11L64 93 47 76h11Z",
        "music": dot(55, 87, 8) + box(58, 61, 5, 27, 2) + "M58 61l23-5v9l-23 5Z" + dot(76, 82, 8) + box(79, 58, 5, 25, 2),
        "pictures": "M42 93l16-24 10 14 7-9 13 19Z" + dot(77, 63, 6),
        "videos": "M53 59v32l29-16Z",
        "public": dot(64, 66, 9) + "M45 95a19 17 0 0 1 38 0Z",
        "templates": "M50 57h20l10 10v29H50Z",
        "network": dot(64, 64, 7) + dot(49, 88, 7) + dot(79, 88, 7) + "M61 66l-15 22h6l12-18 12 18h6L67 66Z",
    }


# The name Plasma asks for, and the sign it gets
FOLDERS = {
    "folder": "", "inode-directory": "", "user-home": "home", "user-desktop": "desktop",
    "folder-documents": "documents", "folder-download": "download", "folder-downloads": "download",
    "folder-music": "music", "folder-sound": "music", "folder-pictures": "pictures", "folder-image": "pictures",
    "folder-videos": "videos", "folder-video": "videos", "folder-publicshare": "public",
    "folder-templates": "templates", "folder-network": "network",
}

# The sidebar: thin lines in the text's own colour, on a 22 square
FOLDER_LINES = "M3 5.5h5.5l2 2H19V18H3Z"
LINES = {
    "": FOLDER_LINES,
    "home": "M3 10.5L11 3.5l8 7M5.5 9v9.5h11V9",
    "desktop": "M3 4.5h16v11H3ZM8 18.5h6M11 15.5v3",
    "documents": "M5.5 3h7.5l3.500 3.5V19h-11ZM8 10h6M8 13.500h6",
    "download": "M11 3v11M6.5 9.500L11 14l4.500-4.500M4 18.500h14",
    "music": "M9 16V5.500l8-1.500v10M9 16a2.200 2.200 0 1 1-4.400 0a2.200 2.200 0 1 1 4.400 0M17 14a2.200 2.200 0 1 1-4.400 0a2.200 2.200 0 1 1 4.400 0",
    "pictures": "M3 4.500h16v13H3ZM4 16l5-6 4 5 2-2 4 4M15.800 8.500a1.300 1.300 0 1 1-2.600 0a1.300 1.300 0 1 1 2.600 0",
    "videos": "M3 5h16v12H3ZM9 8v6l5-3Z",
    "trash": "M4 6h14M8.500 6V3.500h5V6M5.500 6l1 13h9l1-13M9 9v7M13 9v7",
    "network": "M19 11a8 8 0 1 1-16 0a8 8 0 1 1 16 0M3 11h16M11 3c-5 4-5 12 0 16c5-4 5-12 0-16",
}
# The text colour of each look, used where the desktop does not recolour
INK = {"Umfa": "#f1f3f6", "Umfa-light": "#14151a"}


def svg(title, content, size=128, box_=128):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {box_} {box_}" width="{size}" height="{size}">'
            f'<title>{title}</title>{content}</svg>')


# Folders and files are finer than the app icons: their own soft gradients, a thin
# light along the top edge and signs pressed into the front
FOLDER = {
    # front: top, bottom. sign: colour, opacity. under it: colour, opacity, drop. shine
    "Umfa": dict(front=("#EEF0F4", "#BCC2CC"), sign=("#565E6B", 0.78), under=("#FFFFFF", 0.75, 1.6), shine=0.85),
    "Umfa-light": dict(front=("#B4BCC9", "#8A93A3"), sign=("#FFFFFF", 0.96), under=("#1F2633", 0.22, -1.4), shine=0.55),
}
AMBERS = ("#FFC21F", "#E38A00")


def gradient(name, top, bottom):
    return (f'<linearGradient id="{name}" x1="0" y1="0" x2="0" y2="1">'
            f'<stop offset="0" stop-color="{top}"/><stop offset="1" stop-color="{bottom}"/></linearGradient>')


def fill(d, colour, opacity=1, extra=""):
    return f'<path fill="{colour}" fill-opacity="{opacity}" d="{d}"{extra}/>'


def front(x, y, w, h, r, shine):
    """A rounded face with the light catching its top edge"""
    edge = (f"M{x} {y+r}a{r} {r} 0 0 1 {r} {-r}h{w-2*r}a{r} {r} 0 0 1 {r} {r}v1.8"
            f"a{r} {r} 0 0 0 {-r} {-r}h{-(w-2*r)}a{r} {r} 0 0 0 {-r} {r}Z")
    return (fill(box(x, y - 2, w, h, r), "#000000", 0.20) + fill(box(x, y, w, h, r), "url(#face)")
            + fill(edge, "#FFFFFF", shine))


def pressed(d, look):
    colour, opacity, drop = look["under"]
    return fill(d, colour, opacity, f' transform="translate(0 {drop})"') + fill(d, *look["sign"])


def places(theme):
    # The light theme's scalable/places was once a link to the dark one. A package
    # update cannot turn a link into a directory, so it has a path of its own
    old = ICONS / theme / "scalable/places"
    if old.is_symlink():
        old.unlink()
    big = ICONS / theme / ("scalable/places" if theme == "Umfa" else "places/scalable")
    big.mkdir(parents=True, exist_ok=True)
    if theme != "Umfa":     # the logos are the same in both looks
        for logo in [*(ICONS / "Umfa/scalable/places").glob("start-here*"), ICONS / "Umfa/scalable/places/distributor-logo.svg"]:
            if not (big / logo.name).exists():
                (big / logo.name).symlink_to(f"../../../Umfa/scalable/places/{logo.name}")
    look = FOLDER[theme]
    defs = f'<defs>{gradient("face", *look["front"])}{gradient("tab", *AMBERS)}</defs>'
    back = "M14 34a10 10 0 0 1 10-10h24q5 0 8.500 3.500l6.500 6.500h41a10 10 0 0 1 10 10v50H14Z"
    for name, sign in FOLDERS.items():
        drawing = fill(back, "url(#tab)") + front(14, 45, 100, 63, 10, look["shine"])
        if sign:
            drawing += pressed(signs()[sign], look)
        (big / f"{name}.svg").write_text(svg(name, defs + drawing))
    can = front(32, 43, 64, 67, 10, look["shine"])
    lid = fill(box(24, 28, 80, 12, 6) + box(50, 18, 28, 10, 4), "url(#tab)")
    ribs = box(47, 57, 6, 38, 3) + box(61, 57, 6, 38, 3) + box(75, 57, 6, 38, 3)
    for name, full in (("user-trash", ""), ("user-trash-full", fill("M40 40l12-18 14 8 10-12 12 22Z", look["front"][1]))):
        (big / f"{name}.svg").write_text(svg(name, defs + full + can + lid + pressed(ribs, look)))

    small = {name: sign for name, sign in FOLDERS.items()}
    small.update({"user-trash": "trash", "user-trash-full": "trash"})
    for size in (16, 22):
        folder = ICONS / theme / f"places/{size}"
        folder.mkdir(parents=True, exist_ok=True)
        for name, sign in small.items():
            line = LINES.get(sign, FOLDER_LINES)
            (folder / f"{name}.svg").write_text(svg(name,
                f'<style type="text/css" id="current-color-scheme">.ColorScheme-Text{{color:{INK[theme]};}}</style>'
                f'<path class="ColorScheme-Text" fill="none" stroke="currentColor" stroke-width="1.5" '
                f'stroke-linecap="round" stroke-linejoin="round" d="{line}"/>', size, 22))
    print(len(FOLDERS) + 2, "place icons written for", theme)


# Common files: one sheet of paper, one sign in one quiet colour
def sheet_signs():
    lines = lambda *widths: "".join(box(42, 58 + 12 * i, w, 5, 2.5) for i, w in enumerate(widths))
    band = box(36, 70, 56, 28, 6)
    letters = ("M44 92V76h8a5 5 0 0 1 0 11h-4v5ZM48 80v3h4a1.500 1.500 0 0 0 0-3Z"
               "M60 92V76h6a8 8 0 0 1 0 16ZM64 80v8h2a4 4 0 0 0 0-8Z"
               "M77 92V76h10v4h-6v3h5v4h-5v5Z")
    return {
        "text": [(lines(44, 44, 32), "#8A93A3")],
        "pdf": [(band, "#E5484D"), (letters, "#FFFFFF")],
        "document": [(lines(44, 44, 44, 28), "#3B7DD8")],
        "spreadsheet": [(box(40, 58, 48, 38, 4), "#2E9E66"),
                        (box(44, 69, 18, 9, 1) + box(66, 69, 18, 9, 1) + box(44, 82, 18, 10, 1) + box(66, 82, 18, 10, 1), "#FFFFFF")],
        "slides": [(box(40, 58, 48, 38, 4), "#E8710A"), (box(48, 76, 8, 12, 1) + box(60, 68, 8, 20, 1) + box(72, 72, 8, 16, 1), "#FFFFFF")],
        "image": [("M40 96l17-26 11 15 7-9 13 20Z", "#1F9E9A"), (dot(78, 62, 7), "#F2A900")],
        "audio": [(dot(55, 90, 9) + box(59, 60, 5, 30, 2) + "M59 60l25-6v10l-25 6Z" + dot(79, 84, 9) + box(83, 55, 5, 29, 2), "#E38A00")],
        "video": [(box(40, 58, 48, 38, 6), "#7C5CD6"), ("M57 66v22l20-11Z", "#FFFFFF")],
        "archive": [(box(56, 14, 8, 8, 1) + box(64, 22, 8, 8, 1) + box(56, 30, 8, 8, 1) + box(64, 38, 8, 8, 1)
                     + box(56, 46, 8, 8, 1), "#9A7B4F"), (box(52, 56, 24, 30, 6), "#9A7B4F"), (box(59, 70, 10, 10, 2), "#FFFFFF")],
    }


# The names files are asked for by, and the sheet each gets
_OFFICE = "application-vnd.openxmlformats-officedocument."
FILES = {
    "text": ["text-plain", "text-x-generic", "text-markdown"],
    "pdf": ["application-pdf"],
    "document": ["x-office-document", "application-msword", "application-rtf", "application-vnd.oasis.opendocument.text",
                 _OFFICE + "wordprocessingml.document"],
    "spreadsheet": ["x-office-spreadsheet", "application-vnd.ms-excel", "text-csv", "application-vnd.oasis.opendocument.spreadsheet",
                    _OFFICE + "spreadsheetml.sheet"],
    "slides": ["x-office-presentation", "application-vnd.ms-powerpoint", "application-vnd.oasis.opendocument.presentation",
               _OFFICE + "presentationml.presentation"],
    "image": ["image-x-generic", "image-png", "image-jpeg", "image-gif", "image-bmp", "image-tiff", "image-webp", "image-heif",
              "image-svg+xml"],
    "audio": ["audio-x-generic", "audio-mpeg", "audio-mp4", "audio-flac", "audio-ogg", "audio-x-wav", "audio-x-vorbis+ogg"],
    "video": ["video-x-generic", "video-mp4", "video-webm", "video-mpeg", "video-quicktime", "video-x-matroska", "video-x-msvideo"],
    "archive": ["package-x-generic", "application-zip", "application-gzip", "application-x-tar", "application-x-compressed-tar",
                "application-x-7z-compressed", "application-x-rar", "application-vnd.rar", "application-x-xz-compressed-tar"],
}


def mimetypes(theme):
    out = ICONS / theme / "scalable/mimetypes"
    out.mkdir(parents=True, exist_ok=True)
    paper = "M26 22a10 10 0 0 1 10-10h42l24 24v70a10 10 0 0 1-10 10H36a10 10 0 0 1-10-10Z"
    edge = "M26 22a10 10 0 0 1 10-10h42l24 24v70a10 10 0 0 1-10 10H36a10 10 0 0 1-10-10ZM28 106a8 8 0 0 0 8 8h56a8 8 0 0 0 8-8V37L77 14H36a8 8 0 0 0-8 8Z"
    fold = "M78 12l24 24H86a8 8 0 0 1-8-8Z"
    base = (f'<defs>{gradient("paper", "#FFFFFF", "#E7EAF0")}</defs>' + fill(paper, "url(#paper)")
            + fill(edge, "#14151A", 0.16, ' fill-rule="evenodd"') + fill(fold, "#C9CFDA"))
    drawings = sheet_signs()
    for kind, names in FILES.items():
        for name in names:
            (out / f"{name}.svg").write_text(svg(name, base + "".join(fill(d, colour) for d, colour in drawings[kind])))
    print(sum(map(len, FILES.values())), "file icons written for", theme)


for theme, (BODY, MID) in LOOKS.items():
    out = ICONS / theme / "scalable/apps"
    out.mkdir(parents=True, exist_ok=True)
    drawings = glyphs()
    for glyph, names in NAMES.items():
        for name in names:
            (out / f"{name}.svg").write_text(
                f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" width="128" height="128">'
                f'<title>{glyph}</title>{SHADE}{drawings[glyph]}</svg>')
    print(sum(map(len, NAMES.values())), "icons written to", out)
    places(theme)
    mimetypes(theme)
