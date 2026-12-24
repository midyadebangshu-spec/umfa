#!/usr/bin/env python3
"""Draw the boot splash animation as PNG frames (Plymouth cannot animate SVG).

Same motion as the first-run welcome: yellow half downwards, white half upwards, then the name.
Needs Pillow and Inkscape. Run it again after changing the logo.
"""
import subprocess
import tempfile
from pathlib import Path

from PIL import Image

REPO = Path(__file__).resolve().parent.parent
ASSETS = REPO / "apps/umfa-first-run/assets"
THEME = REPO / "overlay/usr/share/plymouth/themes/umfa"
FRAMES, DURATION = 25, 1000  # the script shows one frame every 40 ms
MARK, WORD_WIDTH, GAP = (220, 240), 192, 48


def ease(p):
    return 1 - (1 - max(0, min(1, p))) ** 3


def render(name, width, folder):
    out = Path(folder) / f"{name}.png"
    subprocess.run(["inkscape", str(ASSETS / f"{name}.svg"), f"--export-width={width}", "--export-background-opacity=0",
                    f"--export-filename={out}"], check=True, capture_output=True)
    return Image.open(out).convert("RGBA")


# Inkscape may be a snap, which cannot see /tmp
with tempfile.TemporaryDirectory(dir=REPO) as folder:
    gold = render("mark-gold", MARK[0], folder).resize(MARK)
    white = render("mark-white", MARK[0], folder).resize(MARK)
    word = render("wordmark", WORD_WIDTH, folder)

size = (MARK[0], MARK[1] + GAP + word.height)
for i in range(FRAMES):
    t = i * DURATION / (FRAMES - 1)
    frame = Image.new("RGBA", size)
    down = round(MARK[1] * ease(t / 450))
    up = round(MARK[1] * ease((t - 300) / 450))
    if down:
        frame.alpha_composite(gold.crop((0, 0, MARK[0], down)), (0, 0))
    if up:
        frame.alpha_composite(white.crop((0, MARK[1] - up, *MARK)), (0, MARK[1] - up))
    faded = word.copy()
    faded.putalpha(word.getchannel("A").point(lambda a: round(a * ease((t - 700) / 300))))
    frame.alpha_composite(faded, ((size[0] - word.width) // 2, MARK[1] + GAP))
    frame.save(THEME / f"frame-{i:02}.png", optimize=True)
print(f"{FRAMES} frames of {size[0]}x{size[1]} in {THEME}")
