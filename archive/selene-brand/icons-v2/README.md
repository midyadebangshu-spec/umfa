# Selene app icons (v2, "premium")

12 icons, 128x128 SVG, light and dark: files, videos, images, documents, calculator, clock, monitor, settings, store, terminal, welcome, phone.
Files: `selene-<name>-<light|dark>.svg`. Rebuild with `scripts/build-icons-v2.py <outdir>`.

Style (v2): deep rose gradient tile (light) or plum-black tile (dark), soft top-left glow, a rim-light edge, solid duotone glyphs with a gradient fill and a soft shadow (light) or glow (dark). Corner radius 28 on a 112 px tile inside the 128 px box.
Kept as an alternative. The chosen set is v1 in branding/icons.

Notes
- For Selene's own apps and themed KDE apps only. Firefox, Thunderbird and ONLYOFFICE keep their own icons.
- Not yet checked at 16, 22 and 32 px: detail (clock ticks, calculator keys, terminal dots) will need a simplified small-size version.
- Uses SVG filters (blur, shadow). KDE renders them, but the symbolic/small variants should avoid filters.
- Drawn from scratch, so no third-party icon artwork is involved.
