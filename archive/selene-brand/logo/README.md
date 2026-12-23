# Selene logo

**Chosen logo (2026-12-22):** crowned goddess in profile, with a crescent moon, stars and a thin outer ring.

| File | What it is |
|---|---|
| `source/selene-logo-original.webp` / `.png` | Original 2000×2000 image as supplied (cream background). Keep untouched. |
| `selene-logo-light.png` | Transparent PNG, 2000×2000, recoloured to the light-mode accent `#B0357F` |
| `selene-logo-dark.png` | Transparent PNG, 2000×2000, recoloured to the dark-mode accent `#F29AC9` |
| `selene-logo-light.svg` / `-dark.svg` / `-mono.svg` | Vector trace of the logo (single-colour paths, about 107 KB): light accent, dark accent, black. Made with `scripts/trace-logo.py` (potracer). |
| `concepts/` | Round-1 sketches, kept for the **small-size mark** (concepts 3 and 5) |

## Known limits
- **The SVG is an automatic trace** of the 2000 px image (336 shapes, fine hair lines slightly softened). It is good for scaling and theme files, but open it in Inkscape/Artcraft to clean up nodes before final use.
- **Too detailed below about 64 px.** At 48 px the hair and crown turn to noise; at 32 px and below it is unreadable. A simplified companion mark is needed for the launcher button, panel icon, tray and favicon (start from `concepts/` 3 or 5).
- **Origin and rights.** If the image came from an AI generator, check the tool's terms for commercial use and note that ownership and trademark protection of AI-generated artwork are uncertain. Having it redrawn or substantially reworked by hand strengthens your position. Raise this at the trademark consult.
- **Wordmark not designed yet.**

## Small-size marks (`small/`)
| File | Use |
|---|---|
| `selene-mark-light.svg` / `-dark.svg` | Crescent moon with a face profile and a sparkle. For 48 px and up, light and dark backgrounds. |
| `selene-mark-symbolic.svg` | Plain black crescent profile, no sparkle. Basis for the 16-24 px panel and tray icon (Plasma recolours symbolic icons). |
| `selene-icon.svg` | Round app and launcher icon: white moon profile on a rose disc with a thin ring and sparkle. |
| `selene-icon-small.svg` | Same icon without ring or sparkle, for 16-32 px. |
| `png/selene-icon-{16..512}.png` | Rendered icon sizes (16, 22, 24, 32 use the small version). |

The small marks drop the crown and hair of the full logo. The moon profile and the sparkle carry the identity at small sizes.

## Silhouettes (`silhouette/`)
Solid one-colour shapes made from the logo: every line, gap and enclosed detail is filled; only the outer shape remains.

| File | What it is |
|---|---|
| `selene-silhouette-full-*` | Whole logo: figure, crescent, outer ring, stars and dots |
| `selene-silhouette-portrait-*` | Figure and crescent only (no ring, stars or dots) |
| `-light` / `-dark` / `-mono` | SVG in `#B0357F`, `#F29AC9`, black. The light PNGs are transparent, 2000×2000. |

Known weakness: the crown's detail disappears and the crescent on top can read as a horn. A version that keeps the crown as outline is possible.

## Usage hierarchy (decided 2026-12-22)
1. **Primary:** the detailed logo (`selene-logo-*`). Use it wherever there is room: website header, installer, boot splash, login screen, wallpapers, about page, social profile.
2. **Secondary:** the silhouette (`silhouette/`). Use it where the detail would be lost or a solid one-colour mark is needed: small hero placements, watermarks, merchandise, single-colour print, loading screens.
3. **Tiny sizes (under 32 px):** the small marks in `small/` (launcher button, panel, tray, favicon). The silhouette still turns to a blob below about 32 px.

## Wordmark and lockups (`lockups/`)
**Wordmark font: Great Vibes** (SIL Open Font License 1.1, copyright The Great Vibes Pro Project Authors, https://github.com/googlefonts/great-vibes). Set in mixed case, "Selene", with the font's own `en` ligature, and **outlined to paths**, so the font is not shipped. Licence text: `lockups/GreatVibes-OFL.txt`. Keep the copyright notice in credits. Script script: `scripts/build-lockups.py` (needs fonttools and uharfbuzz; paths inside it point at a scratch folder and must be updated).

| Files | Contents |
|---|---|
| `selene-wordmark-{light,dark,mono}.svg` | The wordmark alone |
| `selene-lockup-primary-{horizontal,stacked}-*.svg` | Detailed logo + wordmark (primary) |
| `selene-lockup-secondary-{horizontal,stacked}-*.svg` | Silhouette + wordmark (secondary) |

Minimum sizes: wordmark and lockups are for 28 px height and up; below that use the small marks in `small/`. No tagline yet (a sans "LINUX" tagline is optional).
