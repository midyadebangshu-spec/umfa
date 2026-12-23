# Selene design brief (v0.1, for Figcraft)

## 1. Positioning
- **Product:** Selene, a Linux desktop (formal name: Selene Linux). Premium, calm and professional, for **everyday users and professionals**.
- **Promise:** it just works, it respects you (no telemetry), and you can still go as deep as you like.
- **Feel:** **calm, premium, professional.**
- **Default look:** **light** theme: white and blue, with glass (translucent, blurred) surfaces. A matching **dark** theme ships too.
- **Name idea:** Selene is the Greek moon goddess. The moon is a mood and a motif, not a gimmick.
- **Two audiences, one interface.** Everyday users get simple defaults and a guided first boot. Professionals get depth one click away (terminal, snapshots, settings) and nothing hidden or dumbed down.

## 2. Logo
### Concept
A **crowned female figure** (Selene) in an emblem, in the spirit of a classic mark like Starbucks'.

### Guardrails
- **Do not copy the Starbucks siren.** Its logo is protected and widely recognised: a frontal, symmetrical woman with a crown and star inside a ring, with a wordmark around it. Selene already has a trademark question mark over its name. Don't add a look-alike risk.
- **Make it clearly different:** use a **side profile** and a **crescent-moon crown** (a diadem made of a crescent), which is accurate to Selene mythology. Avoid a frontal face, twin tails and a star-in-a-ring layout.
- **Design for small sizes.** A detailed figure becomes mud at 16 px. Make **three tiers**:
  1. **Full emblem** (the figure): website, installer, boot splash, about page.
  2. **Simplified mark** (the crescent crown, or crescent plus profile line): launcher button, app icon, favicon.
  3. **Wordmark** "Selene" for lockups.
- **One-colour version** is mandatory (panel icon, print, watermark).

### Deliverables
SVG masters for: full emblem, simplified mark, wordmark, horizontal and stacked lockups, mono black/white, and light and dark backgrounds.

## 3. Colour
**Chosen: Lunar rose, with a complete-dark mode.** Full token list, contrast ratios and trade-offs are in `docs/PALETTE.md`.

| Token | Light | Dark |
|---|---|---|
| Background | `#FDF8FA` | `#000000` |
| Surface | `#FFFFFF` | `#0E0E10` (raised: `#17171A`) |
| Text | `#2E1226` | `#F2F2F4` |
| Muted text | `#6B5A66` | `#A8A3AA` |
| Accent ("Selene Rose") | `#B0357F` | `#F29AC9` |
| Highlight (decoration only) | `#F7B2D4` | `#F7B2D4` |
| Glass fill | white at about 70% | `#14141A` at about 60% |

Also needed: focus ring, hover and pressed states. Starting values only; refine in Artcraft and re-check contrast.

## 4. Typography
- **UI font:** one open-licence family (SIL OFL), for example Inter or Noto Sans. It must be redistributable on the ISO. **Confirm the licence of any font you choose.**
- **Wordmark and headings:** an optional second, more characterful font, also open-licence.
- **Sizes:** body 10 to 11 pt in desktop apps; define a scale of five steps.

## 5. Glass surfaces (be careful)
Glass looks premium but can hurt legibility and speed.
- **Use glass only on the shell:** panel, launcher, notifications, quick-settings popups, the lock screen. Keep **window contents opaque**.
- Text on glass must meet **4.5 : 1** over *any* wallpaper. Tested: dark text on 70% white glass over light and mid-blue wallpapers gives 12.7 to 15.0 : 1.
- Add a subtle border (1 px, white at 40%) and a soft shadow so glass edges read clearly.
- Blur costs GPU time. Older laptops and virtual machines struggle. Plan a **"Reduce transparency" switch** that falls back to solid surfaces.
- Third-party apps cannot be made glass. Don't mock them as glass.

## 6. Screens to design
**Phase A (design first):** (1) empty desktop with the panel and launcher; (2) desktop with three windows open (file manager, browser, settings); (3) launcher open; (4) quick settings and a notification; (5) lock and login screens; (6) light and dark for each.

**Phase B:** Welcome app, in this order: welcome → choose layout (Windows-like or macOS-like) → privacy promise ("no telemetry") → pick app bundles → drivers → done. Also the installer slideshow (3 to 5 slides) and the boot splash.

**Later (do not design yet):** Selene Store, Selene Phone.

## 7. What KDE can and can't do
- **Easy:** colours, accent, panel and widget styling, wallpapers, login screen, boot splash, icon recolouring.
- **Moderate:** custom panel shapes, floating panel, translucent panel with blur.
- **Hard or costly:** redrawing every app icon, custom window frames, custom-looking third-party apps. For icons, plan to **recolour an existing open icon set** (check its licence) and draw only the distinctive ones: the folder, the launcher and a handful of core apps.

## 8. Export checklist
| Asset | Format and size |
|---|---|
| Logo masters | SVG |
| App and launcher icon | SVG plus PNG at 16, 22, 24, 32, 48, 64, 128, 256 and 512 px |
| Panel icon (symbolic) | SVG, single colour, 22 px grid |
| Wallpapers | 3840×2160 and 2560×1440 (16:9); 3840×2400 (16:10); light and dark versions; JPG for photos, PNG for flat graphics |
| Login background | 1920×1080 or larger |
| Boot splash | logo as PNG with transparency, about 256 px tall; optional animation frames |
| GRUB menu background | 1920×1080 PNG (the font needs conversion, which I'll handle) |
| Colour tokens | a plain text list of hex values, light and dark |
| Mockups | PNG at 1920×1080, light and dark |

**Naming:** `selene-<asset>-<variant>.<ext>` (for example `selene-wallpaper-dawn-light-3840x2160.jpg`).

## 9. Open decisions
- Final blue, and the exact moon motif.
- The figure's exact style (line art, flat, or soft gradient).
- Whether panel position is bottom (Windows-like) or floating dock (macOS-like) by default.
