#!/usr/bin/env python3
"""Generate the glass look of the panel: Umfa's Plasma style.

It holds only the panel background; Plasma takes everything else from its default
style. Plasma draws the panel from nine slices and stretches the edges and middle.
KWin blurs what is behind the shape given by the "mask-" slices.
Usage: build-panel.py
"""
import json
from pathlib import Path

THEME = Path(__file__).resolve().parent.parent / "overlay/usr/share/plasma/desktoptheme/umfa"
R, MID = 24, 16          # corner radius (a capsule at 48 high, as the glass is), length of the stretched middle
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
# Space between the panel's edge and what is on it; without these the corners would set it
for i, (side, w, h) in enumerate((("top", 4, 4), ("bottom", 4, 4), ("left", 10, 4), ("right", 10, 4))):
    parts.append(f'<rect id="hint-{side}-margin" x="{i * 10}" y="{SIZE + 4}" width="{w}" height="{h}" fill="#ff00ff"/>')

svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{2 * SIZE + 8}" height="{SIZE + 12}">'
       '<style type="text/css" id="current-color-scheme">.ColorScheme-Background{color:#0e1014;}</style>'
       '<defs>' + "".join(gradients) + "</defs>" + "".join(parts) + "</svg>\n")
# Plasma looks in translucent/ first when effects are on
for folder in ("widgets", "translucent/widgets"):
    (THEME / folder).mkdir(parents=True, exist_ok=True)
    (THEME / folder / "panel-background.svg").write_text(svg)
(THEME / "metadata.json").write_text(json.dumps({
    "KPlugin": {"Id": "umfa", "Name": "Umfa", "Description": "Glass panel", "Version": "1.0"},
    "X-Plasma-API-Minimum-Version": "6.0",
}, indent=4) + "\n")
# Stronger colour behind the blur, which is what makes it read as glass
(THEME / "plasmarc").write_text(
    "[BlurBehindEffect]\nenabled=true\n\n[ContrastEffect]\nenabled=true\ncontrast=0.9\nintensity=1.1\nsaturation=1.7\n")
print("panel style written to", THEME)
