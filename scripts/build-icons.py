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
