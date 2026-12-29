#!/usr/bin/env python3
"""Writes Umfa's window title bar, dark and light, as KWin (Aurorae) themes:
a glass bar with the name in the middle and three round buttons on the right,
green, yellow and red. Run after changing a size or a colour, and commit what it
writes under overlay/usr/share/aurorae/themes/ and overlay/etc/skel/.config/.

Apps that draw their own title bar with GTK get the same three buttons from the
GTK files written here, for each new user."""
import os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "overlay/usr/share/aurorae/themes")
SKEL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "overlay/etc/skel/.config")

HEIGHT = 28     # of the title bar
RADIUS = 10     # of its two top corners
PAD = 32        # room round the window for its shadow
BUTTON = 20     # a button's square; the circle in it is 13 wide
GAP = 2         # between those squares
EDGE = 8        # from the window's side to the first square

# Each fill is also the toolbar's colour ([Colors:Header] and [WM] in the colour
# schemes), so title bar and toolbar read as one piece. Keep the two the same.
LOOKS = {
    "UmfaDark": dict(
        name="Umfa Dark", ink=(241, 243, 246), ink_inactive=(155, 163, 175),
        # glass, its opacity, the shine at the top, the top rim, the bottom line, the shadow
        active=dict(fill="#1A1D25", opacity=0.98, shine=0.06, rim=0.16, line=("#000000", 0.0), shadow=0.36),
        inactive=dict(fill="#14161C", opacity=0.98, shine=0.0, rim=0.09, line=("#000000", 0.0), shadow=0.20)),
    "UmfaLight": dict(
        name="Umfa Light", ink=(20, 21, 26), ink_inactive=(95, 102, 115),
        active=dict(fill="#F7F8FA", opacity=0.98, shine=0.45, rim=0.95, line=("#000000", 0.0), shadow=0.22),
        inactive=dict(fill="#F1F2F4", opacity=0.98, shine=0.0, rim=0.60, line=("#000000", 0.0), shadow=0.12)),
}

# Green, yellow, red from left to right: maximise, minimise, close
CIRCLES = {
    "maximize": ("#28C840", "#1BA831"),
    "restore": ("#28C840", "#1BA831"),
    "minimize": ("#FEBC2E", "#DC9E16"),
    "close": ("#FF5F57", "#E0443C"),
}
# Shown in the circle under the pointer, for those who do not go by colour
MARKS = {
    "maximize": "M6.6 10H13.4M10 6.6V13.4",
    "restore": "M7.4 7.4H12.6V12.6H7.4Z",
    "minimize": "M6.6 10H13.4",
    "close": "M7.3 7.3L12.7 12.7M12.7 7.3L7.3 12.7",
}


def rect(x, y, w, h, fill, opacity=1.0):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{fill}" fill-opacity="{opacity}"/>'


def fade(strength, at=0.0):
    """Stops of a shadow that is `strength` at offset `at` and gone at 1"""
    return "".join(
        f'<stop offset="{at + (1 - at) * d:.4f}" stop-color="#000" stop-opacity="{strength * (1 - d) ** 2.5:.4f}"/>'
        for d in (0, 0.1, 0.25, 0.45, 0.7, 1))


class Svg:
    def __init__(self):
        self.defs, self.body, self.count = [], [], 0

    def gradient(self, stops, x1, y1, x2, y2):
        self.count += 1
        self.defs.append(f'<linearGradient id="g{self.count}" gradientUnits="userSpaceOnUse" '
                         f'x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">{stops}</linearGradient>')
        return f"url(#g{self.count})"

    def radial(self, stops, x, y, radius):
        self.count += 1
        self.defs.append(f'<radialGradient id="g{self.count}" gradientUnits="userSpaceOnUse" '
                         f'cx="{x}" cy="{y}" r="{radius}">{stops}</radialGradient>')
        return f"url(#g{self.count})"

    def element(self, name, x, y, w, h, parts):
        # The clear rectangle gives the element its exact size
        self.body.append(f'<g id="{name}">{rect(x, y, w, h, "#000", 0)}{"".join(parts)}</g>')

    def write(self, path, width, height):
        with open(path, "w") as out:
            out.write(f'<?xml version="1.0" encoding="UTF-8"?>\n<svg xmlns="http://www.w3.org/2000/svg" '
                      f'width="{width}" height="{height}">\n<defs>\n' + "\n".join(self.defs) +
                      "\n</defs>\n" + "\n".join(self.body) + "\n</svg>\n")


# The nine pieces a frame is cut into: name, width, height
ACROSS, DOWN = 32, 32
CORNER = PAD + RADIUS
PIECES = [("topleft", CORNER, PAD + HEIGHT), ("top", ACROSS, PAD + HEIGHT), ("topright", CORNER, PAD + HEIGHT),
          ("left", CORNER, DOWN), ("center", ACROSS, DOWN), ("right", CORNER, DOWN),
          ("bottomleft", CORNER, CORNER), ("bottom", ACROSS, CORNER), ("bottomright", CORNER, CORNER)]


def origins():
    """Where each piece is drawn in the file, apart from one another"""
    places, x = {}, 0
    for name, w, _ in PIECES:
        places[name] = x
        x += w + 8
    return places, x


def bar(svg, piece, x, y, w, look):
    """The glass of the title bar in one of the three top pieces"""
    top = y + PAD
    bottom = top + HEIGHT
    if piece == "topleft":
        edge = x + PAD
        shape = f"M{edge} {bottom}V{top + RADIUS}A{RADIUS} {RADIUS} 0 0 1 {edge + RADIUS} {top}H{x + w}V{bottom}Z"
        rim = (f"M{edge} {bottom}V{top + RADIUS}A{RADIUS} {RADIUS} 0 0 1 {edge + RADIUS} {top}H{x + w}V{top + 1}"
               f"H{edge + RADIUS}A{RADIUS - 1} {RADIUS - 1} 0 0 0 {edge + 1} {top + RADIUS}V{bottom}Z")
        line = (edge, w - PAD)
    elif piece == "topright":
        edge = x + RADIUS
        shape = f"M{x} {top}A{RADIUS} {RADIUS} 0 0 1 {edge} {top + RADIUS}V{bottom}H{x}Z"
        rim = (f"M{x} {top}A{RADIUS} {RADIUS} 0 0 1 {edge} {top + RADIUS}V{bottom}H{edge - 1}V{top + RADIUS}"
               f"A{RADIUS - 1} {RADIUS - 1} 0 0 0 {x} {top + 1}Z")
        line = (x, RADIUS)
    else:
        shape = f"M{x} {top}H{x + w}V{bottom}H{x}Z"
        rim = f"M{x} {top}H{x + w}V{top + 1}H{x}Z"
        line = (x, w)
    parts = [f'<path d="{shape}" fill="{look["fill"]}" fill-opacity="{look["opacity"]}"/>']
    if look["shine"]:
        stops = (f'<stop offset="0" stop-color="#fff" stop-opacity="{look["shine"]}"/>'
                 f'<stop offset="1" stop-color="#fff" stop-opacity="0"/>')
        parts.append(f'<path d="{shape}" fill="{svg.gradient(stops, 0, top, 0, top + HEIGHT * 0.62)}"/>')
    rim_stops = (f'<stop offset="0" stop-color="#fff" stop-opacity="{look["rim"]}"/>'
                 f'<stop offset="1" stop-color="#fff" stop-opacity="{look["rim"] * 0.15:.3f}"/>')
    # The rim is a filled shape, never a stroked line: Qt counts half a stroke's width past
    # each end into the piece's size, and the top piece, stretched across the window, then
    # leaves a gap of some 14 px at both ends
    parts.append(f'<path d="{rim}" fill="{svg.gradient(rim_stops, 0, top, 0, bottom)}"/>')
    parts.append(rect(line[0], bottom - 1, line[1], 1, *look["line"]))
    return parts


def frame(svg, prefix, y, look):
    """A window's frame: shadow round it, the glass bar along its top"""
    places, _ = origins()
    strength, p, r = look["shadow"], PAD, RADIUS
    # Under the window's own contents, seen only where a border is turned on
    inside = lambda x, top, w, h: rect(x, top, w, h, look["fill"], look["opacity"])
    # A strip of shadow that fades from the window's side outwards
    strip = lambda x, top, w, h, *to: rect(x, top, w, h, svg.gradient(fade(strength), *to))
    for piece, w, h in PIECES:
        x = places[piece]
        parts = []
        if piece in ("topleft", "topright"):
            left = piece == "topleft"
            centre = x + p + r if left else x
            # Clear inside the rounded corner, shadow outside it
            stops = f'<stop offset="{(r - .6) / (r + p):.4f}" stop-color="#000" stop-opacity="0"/>' + fade(strength, r / (r + p))
            parts.append(rect(x, y, w, p + r, svg.radial(stops, centre, y + p + r, r + p)))
            if left:
                parts.append(strip(x, y + p + r, p, h - p - r, x + p, 0, x, 0))
            else:
                parts.append(strip(x + r, y + p + r, p, h - p - r, x + r, 0, x + r + p, 0))
            parts += bar(svg, piece, x, y, w, look)
        elif piece == "top":
            parts.append(strip(x, y, w, p, 0, y + p, 0, y))
            parts += bar(svg, piece, x, y, w, look)
        elif piece == "left":
            parts += [strip(x, y, p, h, x + p, 0, x, 0), inside(x + p, y, r, h)]
        elif piece == "right":
            parts += [inside(x, y, r, h), strip(x + r, y, p, h, x + r, 0, x + r + p, 0)]
        elif piece == "center":
            parts.append(inside(x, y, w, h))
        elif piece == "bottom":
            parts += [inside(x, y, w, r), strip(x, y + r, w, p, 0, y + r, 0, y + r + p)]
        elif piece == "bottomleft":
            parts += [strip(x, y, p, r, x + p, 0, x, 0), inside(x + p, y, r, r),
                      strip(x + p, y + r, r, p, 0, y + r, 0, y + r + p),
                      rect(x, y + r, p, p, svg.radial(fade(strength), x + p, y + r, p))]
        else:
            parts += [inside(x, y, r, r), strip(x + r, y, p, r, x + r, 0, x + r + p, 0),
                      strip(x, y + r, r, p, 0, y + r, 0, y + r + p),
                      rect(x + r, y + r, p, p, svg.radial(fade(strength), x + r, y + r, p))]
        svg.element(f"{prefix}-{piece}", x, y, w, h, parts)


def mask(svg, y):
    """Where KWin is to blur what is behind: the title bar alone"""
    places, _ = origins()
    for piece, w, h in PIECES:
        x = places[piece]
        top, bottom, p, r = y + PAD, y + PAD + HEIGHT, PAD, RADIUS
        parts = []
        if piece == "topleft":
            parts.append(f'<path d="M{x + p} {bottom}V{top + r}A{r} {r} 0 0 1 {x + p + r} {top}V{bottom}Z" fill="#000"/>')
        elif piece == "top":
            parts.append(rect(x, top, w, HEIGHT, "#000"))
        elif piece == "topright":
            parts.append(f'<path d="M{x} {top}A{r} {r} 0 0 1 {x + r} {top + r}V{bottom}H{x}Z" fill="#000"/>')
        svg.element(f"mask-{piece}", x, y, w, h, parts)


def decoration(path, look):
    svg = Svg()
    _, width = origins()
    row = PAD + HEIGHT + 8
    frame(svg, "decoration", 0, look["active"])
    frame(svg, "decoration-inactive", row, look["inactive"])
    mask(svg, row * 2)
    # A maximised window has this one piece stretched over all of it, so it is plain
    for n, (prefix, state) in enumerate((("decoration-maximized", "active"), ("decoration-maximized-inactive", "inactive"))):
        colour = look[state]
        svg.element(f"{prefix}-center", n * 40, row * 3, 32, 32, [rect(n * 40, row * 3, 32, 32, colour["fill"], colour["opacity"])])
    assert not any("stroke" in part for part in svg.body), "a stroke changes the size Qt gives a piece"
    svg.body.append('<rect id="hint-stretch-borders" x="0" y="0" width="1" height="1" fill-opacity="0"/>')
    svg.write(path, width, row * 3 + 40)


def button(path, kind):
    svg = Svg()
    colour, edge = CIRCLES[kind]
    for n, state in enumerate(("active", "hover", "pressed", "inactive", "deactivated")):
        x = n * (BUTTON + 4)
        fill, line = ("#8A909B", "#6F747E") if state == "deactivated" else (colour, edge)
        dim = 0.42 if state in ("inactive", "deactivated") else 1
        parts = [f'<circle cx="{x + 10}" cy="10" r="6.5" fill="{fill}" fill-opacity="{dim}"/>',
                 f'<circle cx="{x + 10}" cy="10" r="6" fill="none" stroke="{line}" stroke-width="1" stroke-opacity="{dim}"/>']
        if state == "pressed":
            parts.append(f'<circle cx="{x + 10}" cy="10" r="6.5" fill="#000" fill-opacity="0.18"/>')
        if state in ("hover", "pressed"):
            parts.append(f'<g transform="translate({x} 0)"><path d="{MARKS[kind]}" fill="none" stroke="#000" '
                         f'stroke-opacity="0.6" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></g>')
        svg.element(f"{state}-center", x, 0, BUTTON, BUTTON, parts)
    svg.write(path, 5 * (BUTTON + 4), BUTTON)


def settings(path, look):
    ink = ",".join(map(str, look["ink"])) + ",255"
    quiet = ",".join(map(str, look["ink_inactive"])) + ",255"
    buttons = 3 * BUTTON + 2 * GAP
    middle = (HEIGHT - BUTTON) // 2
    lines = [
        "[General]", "TitleAlignment=Center", "TitleVerticalAlignment=Center", "Animation=120",
        f"ActiveTextColor={ink}", f"InactiveTextColor={quiet}", "UseTextShadow=false", "",
        "[Layout]", "BorderLeft=0", "BorderRight=0", "BorderBottom=0",
        f"TitleHeight={HEIGHT}",
        # KWin centres the name between the button groups. With none on the left, as much
        # room as the right group takes is left empty there, so it is the window's middle
        f"TitleBorderLeft={buttons + 8}", "TitleBorderRight=8",
        f"ButtonWidth={BUTTON}", f"ButtonHeight={BUTTON}", f"ButtonSpacing={GAP}",
        f"ButtonMarginTop={middle}", f"ButtonMarginTopMaximized={middle}",
    ]
    for maximized in ("", "Maximized"):
        lines += [f"TitleEdgeTop{maximized}=0", f"TitleEdgeBottom{maximized}=0",
                  f"TitleEdgeLeft{maximized}={EDGE}", f"TitleEdgeRight{maximized}={EDGE}"]
    lines += [f"Padding{side}={PAD}" for side in ("Top", "Bottom", "Left", "Right")]
    with open(path, "w") as out:
        out.write("\n".join(lines) + "\n")


def dot(kind, dim=False):
    """The circle of a button as a background: GTK draws it, so no picture files"""
    fill, edge = CIRCLES[kind]
    if dim:
        fill, edge = f"alpha({fill}, 0.42)", f"alpha({edge}, 0.42)"
    return f"radial-gradient(circle closest-side, {fill} 74%, {edge} 82%, {edge} 90%, transparent 100%)"


def gtk_css(version):
    size = f"min-width: {BUTTON}px; min-height: {BUTTON}px; padding: 0;"
    # The circle is sized by itself: a theme may make the button larger than asked
    bare = ("border: none; box-shadow: none; text-shadow: none; background-color: transparent; "
            "background-size: 14px 14px; background-position: center; background-repeat: no-repeat;")
    if version == 3:
        all_, one, face = ".titlebar button.titlebutton", ".titlebar button.titlebutton.{}", ""
        rules = [f"{all_}.close, {all_}.maximize, {all_}.minimize {{\n  {size} margin: 0 {GAP // 2}px; {bare}\n"
                 f"  border-image: none; -gtk-icon-shadow: none; color: rgba(0, 0, 0, 0.65);\n}}",
                 # The sign in the circle shows under the pointer only
                 f"{all_} image {{ opacity: 0; -gtk-icon-transform: scale(0.55); }}",
                 f"{all_}:hover image {{ opacity: 1; }}"]
    else:
        one, face = "windowcontrols > button.{}", " > image"
        every = ", ".join(one.format(k) for k in ("close", "maximize", "minimize"))
        inner = ", ".join(one.format(k) + face for k in ("close", "maximize", "minimize"))
        rules = [f"{every} {{\n  {size} margin: 0 {GAP // 2}px; {bare}\n  background-image: none;\n}}",
                 f"{inner} {{\n  {size} {bare}\n  -gtk-icon-size: 8px; color: transparent;\n}}",
                 ", ".join(one.format(k) + ":hover" + face for k in ("close", "maximize", "minimize")) +
                 " { color: rgba(0, 0, 0, 0.65); }"]
    for kind in ("close", "maximize", "minimize"):
        rules.append(f"{one.format(kind)}{face} {{ background-image: {dot(kind)}; }}")
        rules.append(f"{one.format(kind)}:backdrop{face} {{ background-image: {dot(kind, dim=True)}; }}")
    return ("/* Umfa's three buttons on apps that draw their own title bar with GTK.\n"
            "   Written by scripts/build-titlebar.py. This file is Umfa's: it is written\n"
            "   again at every login, so changes of your own go in gtk.css. */\n"
            + "\n".join(rules) + "\n")


def gtk():
    for version in (3, 4):
        folder = os.path.join(SKEL, f"gtk-{version}.0")
        os.makedirs(folder, exist_ok=True)
        files = {
            # The buttons are apart from gtk.css, so that an update can change them
            # without touching what a person adds there (overlay/usr/lib/umfa/account-update)
            "umfa.css": gtk_css(version),
            "gtk.css": "@import 'colors.css';\n@import 'umfa.css';\n",
            # KDE writes its colours here as the desktop starts
            "colors.css": "",
            # KDE copies the title bar's buttons into GTK apps only under this theme.
            # The buttons stand in the order of the title bar's
            "settings.ini": "[Settings]\ngtk-theme-name=Breeze\ngtk-decoration-layout=:maximize,minimize,close\n",
        }
        for name, content in files.items():
            with open(os.path.join(folder, name), "w") as out:
                out.write(content)
        print("wrote", os.path.relpath(folder))


gtk()
for theme, look in LOOKS.items():
    folder = os.path.join(OUT, theme)
    os.makedirs(folder, exist_ok=True)
    decoration(os.path.join(folder, "decoration.svg"), look)
    for kind in CIRCLES:
        button(os.path.join(folder, f"{kind}.svg"), kind)
    settings(os.path.join(folder, f"{theme}rc"), look)
    with open(os.path.join(folder, "metadata.desktop"), "w") as out:
        out.write(f"[Desktop Entry]\nName={look['name']}\nComment=Glass title bar with round buttons\n"
                  f"X-KDE-PluginInfo-Name={theme}\nX-KDE-PluginInfo-Author=Midya\n")
    print("wrote", os.path.relpath(folder))
