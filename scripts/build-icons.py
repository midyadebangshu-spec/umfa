#!/usr/bin/env python3
"""Generate Umfa app icons (graphite tile, yellow line glyphs). Usage: build-icons.py OUTDIR"""
import sys, os
OUT = sys.argv[1] if len(sys.argv) > 1 else "."
T = dict(t0="#232833", t1="#111318", edge="#FFFFFF", edge_a=".14", ink="#FFCC00", soft="#FFCC00", soft_a=".16", gloss=".06", knob="#181B22")
THEMES = {"light": T, "dark": T}
def star(cx, cy, r):
    k = r * .28
    return f"M{cx} {cy-r} L{cx+k} {cy-k} L{cx+r} {cy} L{cx+k} {cy+k} L{cx} {cy+r} L{cx-k} {cy+k} L{cx-r} {cy} L{cx-k} {cy-k} Z"
G = {}
G["files"] = lambda t: f'''<path d="M30 52V44a6 6 0 0 1 6-6h18l8 8h30a6 6 0 0 1 6 6v34a6 6 0 0 1-6 6H36a6 6 0 0 1-6-6Z" fill="{t['soft']}" fill-opacity="{t['soft_a']}" stroke="{t['ink']}" stroke-width="6" stroke-linejoin="round"/><path d="M30 58H98" stroke="{t['ink']}" stroke-width="6" stroke-linecap="round"/>'''
G["videos"] = lambda t: f'''<circle cx="64" cy="64" r="30" fill="{t['soft']}" fill-opacity="{t['soft_a']}" stroke="{t['ink']}" stroke-width="6"/><path d="M56 50L80 64L56 78Z" fill="{t['ink']}" stroke="{t['ink']}" stroke-width="6" stroke-linejoin="round"/>'''
G["images"] = lambda t: f'''<rect x="30" y="34" width="68" height="60" rx="9" fill="{t['soft']}" fill-opacity="{t['soft_a']}" stroke="{t['ink']}" stroke-width="6"/><path d="M34 86L54 64L68 78L78 68L94 84" fill="none" stroke="{t['ink']}" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/><circle cx="80" cy="50" r="6" fill="{t['ink']}"/>'''
G["documents"] = lambda t: f'''<path d="M44 30H72L90 48V92a6 6 0 0 1-6 6H44a6 6 0 0 1-6-6V36a6 6 0 0 1 6-6Z" fill="{t['soft']}" fill-opacity="{t['soft_a']}" stroke="{t['ink']}" stroke-width="6" stroke-linejoin="round"/><path d="M72 30V48H90" fill="none" stroke="{t['ink']}" stroke-width="6" stroke-linejoin="round"/><path d="M50 66H78M50 79H70" stroke="{t['ink']}" stroke-width="6" stroke-linecap="round"/>'''
G["calculator"] = lambda t: f'''<rect x="36" y="28" width="56" height="72" rx="10" fill="{t['soft']}" fill-opacity="{t['soft_a']}" stroke="{t['ink']}" stroke-width="6"/><rect x="45" y="38" width="38" height="15" rx="4" fill="{t['ink']}"/>''' + "".join(f'<circle cx="{x}" cy="{y}" r="4" fill="{t["ink"]}"/>' for y in (68, 80, 91) for x in (50, 64, 78))
G["clock"] = lambda t: f'''<circle cx="64" cy="64" r="32" fill="{t['soft']}" fill-opacity="{t['soft_a']}" stroke="{t['ink']}" stroke-width="6"/><path d="M64 44V64L77 72" fill="none" stroke="{t['ink']}" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>'''
G["monitor"] = lambda t: f'''<rect x="28" y="32" width="72" height="50" rx="9" fill="{t['soft']}" fill-opacity="{t['soft_a']}" stroke="{t['ink']}" stroke-width="6"/><path d="M54 98H74M64 82V98" stroke="{t['ink']}" stroke-width="6" stroke-linecap="round"/><path d="M38 58H50L56 46L66 68L72 54H90" fill="none" stroke="{t['ink']}" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"/>'''
G["settings"] = lambda t: f'''<path d="M32 44H96M32 64H96M32 84H96" stroke="{t['ink']}" stroke-width="6" stroke-linecap="round"/>''' + "".join(f'<circle cx="{x}" cy="{y}" r="9" fill="{t["knob"]}" stroke="{t["ink"]}" stroke-width="6"/>' for x, y in ((78, 44), (50, 64), (70, 84)))
G["store"] = lambda t: f'''<path d="M34 52H94L89 96H39Z" fill="{t['soft']}" fill-opacity="{t['soft_a']}" stroke="{t['ink']}" stroke-width="6" stroke-linejoin="round"/><path d="M50 52V46a14 14 0 0 1 28 0V52" fill="none" stroke="{t['ink']}" stroke-width="6" stroke-linecap="round"/><circle cx="64" cy="76" r="7" fill="{t['ink']}"/>'''
G["terminal"] = lambda t: f'''<rect x="28" y="34" width="72" height="60" rx="10" fill="{t['soft']}" fill-opacity="{t['soft_a']}" stroke="{t['ink']}" stroke-width="6"/><path d="M42 54L54 64L42 74" fill="none" stroke="{t['ink']}" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/><path d="M62 76H82" stroke="{t['ink']}" stroke-width="6" stroke-linecap="round"/>'''
G["welcome"] = lambda t: '<g transform="translate(28 24) scale(.108) translate(-320 -288)"><path fill="#FFCC00" d="M320 379C437 379 532 474 532 591V689C532 821 639 928 771 928C794 928 817 924 838 917C783 964 712 992 636 992C461 992 320 851 320 681Z"/><path fill="#FFFFFF" d="M960 288V676C960 783 876 870 772 870C717 870 668 845 634 806C697 805 748 753 748 689V498C748 382 843 288 960 288Z"/></g>'
G["phone"] = lambda t: f'''<rect x="44" y="28" width="40" height="72" rx="9" fill="{t['soft']}" fill-opacity="{t['soft_a']}" stroke="{t['ink']}" stroke-width="6"/><path d="M58 90H70" stroke="{t['ink']}" stroke-width="5" stroke-linecap="round"/><path d="M92 50a20 20 0 0 1 0 28M100 42a32 32 0 0 1 0 44" fill="none" stroke="{t['ink']}" stroke-width="5" stroke-linecap="round" opacity=".75"/>'''
def icon(name, tname):
    t = THEMES[tname]
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" width="128" height="128"><title>{name}</title><defs><linearGradient id="t" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{t['t0']}"/><stop offset="1" stop-color="{t['t1']}"/></linearGradient><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="{t['gloss']}"/><stop offset=".5" stop-color="#fff" stop-opacity="0"/></linearGradient></defs><rect x="4" y="4" width="120" height="120" rx="30" fill="url(#t)"/><rect x="4" y="4" width="120" height="120" rx="30" fill="url(#g)"/><rect x="4.5" y="4.5" width="119" height="119" rx="29.5" fill="none" stroke="{t['edge']}" stroke-opacity="{t['edge_a']}"/>{G[name](t)}</svg>'''
os.makedirs(OUT, exist_ok=True)
for n in G:
    for tn in THEMES:
        open(os.path.join(OUT, f"umfa-{n}-{tn}.svg"), "w").write(icon(n, tn))
print(len(G) * 2, "icons written to", OUT)
