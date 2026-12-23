# Selene palette: Lunar rose (chosen palette G, with a complete-dark mode)

Starting values, to be refined in Artcraft. Contrast ratios are computed (WCAG AA: 4.5 or more for text).

## Light (default)
| Token | Hex | Notes |
|---|---|---|
| `bg` | `#FDF8FA` | Window and page background, a faint rose white |
| `surface` | `#FFFFFF` | Cards, panels |
| `text` | `#2E1226` | 16.2 : 1 on bg |
| `text-muted` | `#6B5A66` | 6.1 : 1 on bg |
| `accent` | `#B0357F` | Buttons, links, selection. White on accent 5.7 : 1; accent on bg 5.5 : 1 |
| `on-accent` | `#FFFFFF` | |
| `highlight` | `#F7B2D4` | Decoration only (borders, glow, logo crown). **Never for text.** |
| `success` | `#1E7A4F` | 5.1 : 1 |
| `warning` | `#8F5A00` | 5.5 : 1 |
| `error` | `#C02A3C` | 5.5 : 1 |
| `glass` | white at 70% | Dark text on it over a pink wallpaper: 15.7 : 1 |

## Dark (complete dark)
True black base, with slightly lighter layers so depth is still visible. Greys are neutral on purpose.

| Token | Hex | Notes |
|---|---|---|
| `bg` | `#000000` | True black |
| `surface` | `#0E0E10` | Cards, panels |
| `raised` | `#17171A` | Menus, popups, hover |
| `text` | `#F2F2F4` | 18.8 : 1 on bg. Slightly below pure white to reduce glare |
| `text-muted` | `#A8A3AA` | 8.5 : 1 on bg, 7.2 : 1 on raised |
| `accent` | `#F29AC9` | 10.2 : 1 on bg, 8.7 : 1 on raised |
| `on-accent` | `#000000` | Black on accent 10.2 : 1 |
| `highlight` | `#F7B2D4` (at lower opacity) | Decoration only |
| `success` | `#5BD69A` | 11.5 : 1 |
| `warning` | `#F0B35A` | 11.3 : 1 |
| `error` | `#FF7A86` | 8.4 : 1 |
| `glass` | `#14141A` at 60% | Light text on it: about 16 : 1 |

## Trade-offs of true black (decided: keep, with care)
- **Glass has less to show.** Blur over black is invisible, so dark glass needs a wallpaper, a faint edge (1 px, white at 12%) or the layered greys above. Test it in the first mockup.
- **Very high contrast can feel harsh.** Text is `#F2F2F4`, not pure white, and muted text carries secondary information.
- **Banding on gradients** over black on some screens: prefer flat fills and subtle noise-free glows.
- **A plus:** looks sharp on OLED screens and saves battery there.

## Still open
- Final accent shade (nudge in Artcraft, then re-check contrast).
- Whether the dark accent should be a little less bright on large surfaces.
