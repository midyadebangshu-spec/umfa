#!/usr/bin/env python3
"""Generate the glass look of the panel and popups: Umfa's Plasma style.

It holds only those two backgrounds; Plasma takes everything else from its default
style. Plasma draws each from nine slices and stretches the edges and middle.
KWin blurs what is behind the shape given by the "mask-" slices.
Usage: build-panel.py
"""
import json
from pathlib import Path

THEME = Path(__file__).resolve().parent.parent / "overlay/usr/share/plasma/desktoptheme/umfa"
R, MID = 28, 16          # corner radius (a capsule at 56 high, as the glass is), length of the stretched middle
SIZE = 2 * R + MID
# How solid the glass is, its sheen, and the light along each side of its rim
FILL, SHEEN, TOP, SIDE, BOTTOM = 0.60, 0.05, 0.34, 0.16, 0.24
RIM, GLOW = 1.2, 4       # widths of the lit edge and of the soft light inside it

far = R + MID
# Corner: outer quarter circle; where its light starts and ends, and how bright it is
# at the start, the middle and the end. Light comes from the upper left, as on the bar.
CORNERS = {
    "topleft": (f"M0 {R}A{R} {R} 0 0 1 {R} 0", f"V{R}Z", (0, R, R, 0), (SIDE, 0.75, TOP)),
    "topright": (f"M{far} 0A{R} {R} 0 0 1 {SIZE} {R}", f"H{far}Z", (far, 0, SIZE, R), (TOP, 0.20, SIDE)),
    "bottomright": (f"M{SIZE} {far}A{R} {R} 0 0 1 {far} {SIZE}", f"V{far}Z", (SIZE, far, far, SIZE), (SIDE, 0.60, BOTTOM)),
    "bottomleft": (f"M{R} {SIZE}A{R} {R} 0 0 1 0 {far}", f"H{R}Z", (R, SIZE, 0, far), (BOTTOM, 0.12, SIDE)),
}


def ring(name, w):
    """The band of width w inside a corner's arc."""
    r, q = R - w, f"{R - w} {R - w} 0 0"
    outer = CORNERS[name][0]
    back = {"topleft": f"V{w}A{q} 0 {w} {R}Z", "topright": f"H{SIZE - w}A{q} 0 {far} {w}Z",
            "bottomright": f"V{SIZE - w}A{q} 0 {SIZE - w} {far}Z", "bottomleft": f"H{w}A{q} 0 {R} {SIZE - w}Z"}
    return outer + back[name]


EDGES = {     # rectangle of the slice, its lit edge, its soft light, brightness
    "top": ((R, 0, MID, R), (R, 0, MID, RIM), (R, 0, MID, GLOW), TOP),
    "bottom": ((R, far, MID, R), (R, SIZE - RIM, MID, RIM), (R, SIZE - GLOW, MID, GLOW), BOTTOM),
    "left": ((0, R, R, MID), (0, R, RIM, MID), (0, R, GLOW, MID), SIDE),
    "right": ((far, R, R, MID), (SIZE - RIM, R, RIM, MID), (SIZE - GLOW, R, GLOW, MID), SIDE),
    "center": ((R, R, MID, MID), None, None, 0),
}


def rect(x, y, w, h):
    return f"M{x} {y}h{w}v{h}h{-w}Z"


def glass(shape):
    return (f'<path class="ColorScheme-Background" fill="currentColor" fill-opacity="{FILL}" d="{shape}"/>'
            f'<path fill="#ffffff" fill-opacity="{SHEEN}" d="{shape}"/>')


def light(shape, strength):
    return f'<path fill="#ffffff" fill-opacity="{strength:.3f}" d="{shape}"/>'


parts, masks, gradients = [], [], []
for name, (arc, close, (x1, y1, x2, y2), stops) in CORNERS.items():
    gradients.append(f'<linearGradient id="light-{name}" gradientUnits="userSpaceOnUse" '
                     f'x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">'
                     + "".join(f'<stop offset="{at}" stop-color="#ffffff" stop-opacity="{v}"/>'
                               for at, v in zip((0, 0.5, 1), stops)) + "</linearGradient>")
    parts.append(f'<g id="{name}">{glass(arc + close)}'
                 f'<path fill="url(#light-{name})" fill-opacity="0.18" d="{ring(name, GLOW)}"/>'
                 f'<path fill="url(#light-{name})" d="{ring(name, RIM)}"/></g>')
    masks.append(f'<path id="mask-{name}" fill="#000000" d="{arc + close}"/>')
for name, (area, edge, glow, strength) in EDGES.items():
    lit = light(rect(*glow), strength * 0.18) + light(rect(*edge), strength) if edge else ""
    parts.append(f'<g id="{name}">{glass(rect(*area))}{lit}</g>')
    masks.append(f'<path id="mask-{name}" fill="#000000" d="{rect(*area)}"/>')
# Set beside the drawing, so the file can be looked at
parts.append(f'<g transform="translate({SIZE + 8} 0)">' + "".join(masks) + "</g>")
# Space between the panel's edge and what is on it; without these the corners would set it.
# Plasma adds 4 to the sides; with these the first app and the clock sit 12 px in.
for i, (side, w, h) in enumerate((("top", 4, 4), ("bottom", 4, 4), ("left", 2, 4), ("right", 8, 4))):
    parts.append(f'<rect id="hint-{side}-margin" x="{i * 10}" y="{SIZE + 4}" width="{w}" height="{h}" fill="#ff00ff"/>')

svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{2 * SIZE + 8}" height="{SIZE + 12}">'
       '<style type="text/css" id="current-color-scheme">.ColorScheme-Background{color:#0e1014;}</style>'
       '<defs>' + "".join(gradients) + "</defs>" + "".join(parts) + "</svg>\n")
# Plasma looks in translucent/ first when effects are on
for folder in ("widgets", "translucent/widgets"):
    (THEME / folder).mkdir(parents=True, exist_ok=True)
    (THEME / folder / "panel-background.svg").write_text(svg)
(THEME / "metadata.json").write_text(json.dumps({
    "KPlugin": {"Id": "umfa", "Name": "Umfa", "Description": "Glass panel and popups", "Version": "1.1"},
    "X-Plasma-API-Minimum-Version": "6.0",
}, indent=4) + "\n")
# Stronger colour behind the blur, which is what makes it read as glass
(THEME / "plasmarc").write_text(
    "[BlurBehindEffect]\nenabled=true\n\n[ContrastEffect]\nenabled=true\ncontrast=0.9\nintensity=1.1\nsaturation=1.7\n")

# Popups (Quick Settings, the tray's, the calendar): the same glass, a touch more
# solid for reading, with a soft shadow.
def popup_svg(r=14, mid=16, fill=0.66, sheen=0.05, reach=20, dark=0.30):
    size = 2 * r + mid
    far = r + mid
    body = lambda d: (f'<path class="ColorScheme-Background" fill="currentColor" fill-opacity="{fill}" d="{d}"/>'
                      f'<path fill="#ffffff" fill-opacity="{sheen}" d="{d}"/>')
    # The lit edge is a filled band. As a stroked line its ends reach past the slice,
    # Plasma sizes the slice to take them in, and faint lines show inside the corners.
    w, q = 1.2, f"{r - 1.2:g} {r - 1.2:g} 0 0"
    corner = {  # outline, lit edge, how bright it is
        "topleft": (f"M0 {r}A{r} {r} 0 0 1 {r} 0V{r}Z", f"M0 {r}A{r} {r} 0 0 1 {r} 0V{w}A{q} 0 {w} {r}Z", 0.55),
        "topright": (f"M{far} 0A{r} {r} 0 0 1 {size} {r}H{far}Z", f"M{far} 0A{r} {r} 0 0 1 {size} {r}H{size - w:g}A{q} 0 {far} {w}Z", 0.26),
        "bottomright": (f"M{size} {far}A{r} {r} 0 0 1 {far} {size}V{far}Z", f"M{size} {far}A{r} {r} 0 0 1 {far} {size}V{size - w:g}A{q} 0 {size - w:g} {far}Z", 0.38),
        "bottomleft": (f"M{r} {size}A{r} {r} 0 0 1 0 {far}H{r}Z", f"M{r} {size}A{r} {r} 0 0 1 0 {far}H{w}A{q} 0 {r} {size - w:g}Z", 0.18),
    }
    edge = {  # area, lit line
        "top": ((r, 0, mid, r), (r, 0, mid, 1.2), 0.34),
        "bottom": ((r, far, mid, r), (r, size - 1.2, mid, 1.2), 0.24),
        "left": ((0, r, r, mid), (0, r, 1.2, mid), 0.20),
        "right": ((far, r, r, mid), (size - 1.2, r, 1.2, mid), 0.16),
        "center": ((r, r, mid, mid), None, 0),
    }
    parts, masks = [], []
    for name, (shape, line, strength) in corner.items():
        parts.append(f'<g id="{name}">{body(shape)}{light(line, strength)}</g>')
        masks.append(f'<path id="mask-{name}" fill="#000000" d="{shape}"/>')
    for name, (area, line, strength) in edge.items():
        lit = light(rect(*line), strength) if line else ""
        parts.append(f'<g id="{name}">{body(rect(*area))}{lit}</g>')
        masks.append(f'<path id="mask-{name}" fill="#000000" d="{rect(*area)}"/>')

    # The shadow lies outside the popup. Its corners reach in under the rounded ones.
    gradients, shadows = [], []
    big = r + reach
    start = r / big
    for i, (name, cx, cy) in enumerate((("topleft", 1, 1), ("topright", 0, 1), ("bottomright", 0, 0), ("bottomleft", 1, 0))):
        x = i * (big + 4)
        gradients.append(f'<radialGradient id="shade-{name}" gradientUnits="userSpaceOnUse" cx="{x + cx * big}" cy="{cy * big}" r="{big}">'
                         f'<stop offset="{start - 0.03:.3f}" stop-color="#000000" stop-opacity="0"/>'
                         f'<stop offset="{start:.3f}" stop-color="#000000" stop-opacity="{dark}"/>'
                         f'<stop offset="1" stop-color="#000000" stop-opacity="0"/></radialGradient>')
        shadows.append(f'<rect id="shadow-{name}" x="{x}" y="0" width="{big}" height="{big}" fill="url(#shade-{name})"/>')
    for i, (name, w, h, line) in enumerate((("top", mid, reach, (0, 1, 0, 0)), ("bottom", mid, reach, (0, 0, 0, 1)),
                                            ("left", reach, mid, (1, 0, 0, 0)), ("right", reach, mid, (0, 0, 1, 0)))):
        x1, y1, x2, y2 = line
        gradients.append(f'<linearGradient id="shade-{name}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">'
                         f'<stop offset="0" stop-color="#000000" stop-opacity="{dark}"/>'
                         f'<stop offset="1" stop-color="#000000" stop-opacity="0"/></linearGradient>')
        shadows.append(f'<rect id="shadow-{name}" x="{i * (big + 4)}" y="{big + 4}" width="{w}" height="{h}" fill="url(#shade-{name})"/>')
    assert not any("stroke" in part for part in parts)
    hints = []
    for i, side in enumerate(("top", "bottom", "left", "right")):
        # Room inside the popup. A notification's text sat against the rounded corners
        # with less, and Plasma takes a notification's padding from here alone
        w, h = (14, 6) if side in ("left", "right") else (6, 12)
        hints.append(f'<rect id="hint-{side}-margin" x="{i * 18}" y="{size + 4}" width="{w}" height="{h}" fill="#ff00ff"/>')
        hints.append(f'<rect id="shadow-hint-{side}-margin" x="{i * (reach + 4) + 80}" y="{size + 4}" width="{reach}" height="{reach}" fill="#ff00ff"/>')
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{4 * (big + 4)}" height="{size + 16 + reach + 2 * big}">'
            '<style type="text/css" id="current-color-scheme">.ColorScheme-Background{color:#0e1014;}</style>'
            '<defs>' + "".join(gradients) + "</defs>" + "".join(parts)
            + f'<g transform="translate({size + 8} 0)">' + "".join(masks) + "</g>" + "".join(hints)
            + f'<g transform="translate(0 {size + reach + 12})">' + "".join(shadows) + "</g></svg>\n")


for folder in ("dialogs", "translucent/dialogs"):
    (THEME / folder).mkdir(parents=True, exist_ok=True)
    (THEME / folder / "background.svg").write_text(popup_svg())
print("panel and popup style written to", THEME)
