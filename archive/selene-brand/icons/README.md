# Selene app icons (v1, chosen)

12 icons, 128x128 SVG, light and dark: files, videos, images, documents, calculator, clock, monitor, settings, store, terminal, welcome, phone.
Files: `selene-<name>-<light|dark>.svg`. Rebuild with `scripts/build-icons.py <outdir>`.

Style: rounded tile (corner radius 30), soft rose gradient (light) or deep plum-black (dark), 6 px rounded line glyph in the accent colour, one small sparkle where it helps.
A richer "premium" variant (v2) is kept in `branding/icons-v2/` (`scripts/build-icons-v2.py`), not chosen for now.

Notes
- For Selene's own apps and themed KDE apps only. Firefox, Thunderbird and ONLYOFFICE keep their own icons.
- Not yet checked at 16, 22 and 32 px; the 6 px line weight will need a heavier small-size version.
- Drawn from scratch, so no third-party icon artwork is involved.
