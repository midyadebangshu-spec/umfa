#!/usr/bin/env python3
"""Generate Selene app icons v2 ("premium": depth, duotone, rim light). Usage: build-icons.py OUTDIR"""
import sys, os
OUT = sys.argv[1] if len(sys.argv) > 1 else "."
THEMES = {
 "light": dict(t0="#F07DBA", t1="#962869", rim="#FFFFFF", rim_a=".75", glow="#FFFFFF", glow_a=".38",
               g0="#FFFFFF", g1="#FFDCEE", det="#8F2266", sec="#FFFFFF", sec_a=".5",
               sh="#4A0C32", sh_a=".38", tile_sh="#7A1A55", tile_sh_a=".38"),
 "dark":  dict(t0="#34172B", t1="#0A0407", rim="#F29AC9", rim_a=".55", glow="#F29AC9", glow_a=".20",
               g0="#FFD6EA", g1="#F29AC9", det="#25101D", sec="#F29AC9", sec_a=".34",
               sh="#F29AC9", sh_a=".45", tile_sh="#000000", tile_sh_a=".5"),
}
def star(cx, cy, r):
    k = r * .26
    return f"M{cx} {cy-r}L{cx+k} {cy-k}L{cx+r} {cy}L{cx+k} {cy+k}L{cx} {cy+r}L{cx-k} {cy+k}L{cx-r} {cy}L{cx-k} {cy-k}Z"
F = 'fill="url(#gf)"'
def S(t): return f'fill="{t["sec"]}" fill-opacity="{t["sec_a"]}"'
G = {}
G["files"] = lambda t: f'''<path d="M26 44a7 7 0 0 1 7-7h20l9 9h31a7 7 0 0 1 7 7v31a7 7 0 0 1-7 7H33a7 7 0 0 1-7-7Z" {S(t)}/><path d="M26 58a7 7 0 0 1 7-7h62a7 7 0 0 1 7 7v25a7 7 0 0 1-7 7H33a7 7 0 0 1-7-7Z" {F}/>'''
G["videos"] = lambda t: f'''<circle cx="64" cy="64" r="33" {F}/><path d="M56 50.5L80 64L56 77.5Z" fill="{t['det']}" stroke="{t['det']}" stroke-width="5" stroke-linejoin="round"/>'''
G["images"] = lambda t: f'''<rect x="26" y="32" width="76" height="64" rx="10" {F}/><path d="M26 86L50 62L66 78L77 67L102 90a6 6 0 0 1-6 6H32a6 6 0 0 1-6-6Z" fill="{t['det']}" fill-opacity=".9"/><circle cx="82" cy="50" r="7.5" fill="{t['det']}"/>'''
G["documents"] = lambda t: f'''<path d="M42 28H74L94 48V92a8 8 0 0 1-8 8H42a8 8 0 0 1-8-8V36a8 8 0 0 1 8-8Z" {F}/><path d="M74 28V42a6 6 0 0 0 6 6H94Z" fill="{t['det']}" fill-opacity=".3"/><rect x="44" y="62" width="40" height="6" rx="3" fill="{t['det']}"/><rect x="44" y="75" width="28" height="6" rx="3" fill="{t['det']}" fill-opacity=".75"/>'''
G["calculator"] = lambda t: f'''<rect x="32" y="24" width="64" height="80" rx="12" {F}/><rect x="42" y="34" width="44" height="18" rx="5" fill="{t['det']}"/>''' + "".join(f'<circle cx="{x}" cy="{y}" r="4.6" fill="{t["det"]}" fill-opacity="{".9" if x<78 else "1"}"/>' for y in (67, 80, 93) for x in (47, 64, 81))
G["clock"] = lambda t: f'''<circle cx="64" cy="64" r="34" {F}/><path d="M64 42V64L79 73" fill="none" stroke="{t['det']}" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/><circle cx="64" cy="64" r="4" fill="{t['det']}"/><circle cx="64" cy="35" r="2.4" fill="{t['det']}" fill-opacity=".6"/><circle cx="64" cy="93" r="2.4" fill="{t['det']}" fill-opacity=".6"/><circle cx="35" cy="64" r="2.4" fill="{t['det']}" fill-opacity=".6"/><circle cx="93" cy="64" r="2.4" fill="{t['det']}" fill-opacity=".6"/>'''
G["monitor"] = lambda t: f'''<rect x="52" y="86" width="24" height="12" rx="4" {S(t)}/><rect x="24" y="28" width="80" height="62" rx="11" {F}/><path d="M34 62H50L57 46L68 76L75 56H94" fill="none" stroke="{t['det']}" stroke-width="5.5" stroke-linecap="round" stroke-linejoin="round"/>'''
G["settings"] = lambda t: f'''<rect x="26" y="38" width="76" height="9" rx="4.5" {S(t)}/><rect x="26" y="60" width="76" height="9" rx="4.5" {S(t)}/><rect x="26" y="82" width="76" height="9" rx="4.5" {S(t)}/><circle cx="78" cy="42.5" r="11" {F}/><circle cx="78" cy="42.5" r="4" fill="{t['det']}"/><circle cx="48" cy="64.5" r="11" {F}/><circle cx="48" cy="64.5" r="4" fill="{t['det']}"/><circle cx="68" cy="86.5" r="11" {F}/><circle cx="68" cy="86.5" r="4" fill="{t['det']}"/>'''
G["store"] = lambda t: f'''<path d="M49 54V46a15 15 0 0 1 30 0V54" fill="none" stroke="url(#gf)" stroke-width="6.5" stroke-linecap="round"/><path d="M30 52a4 4 0 0 1 4-4h60a4 4 0 0 1 4 4l-4 42a8 8 0 0 1-8 7H42a8 8 0 0 1-8-7Z" {F}/><path d="{star(64, 76, 14)}" fill="{t['det']}"/>'''
G["terminal"] = lambda t: f'''<rect x="24" y="30" width="80" height="68" rx="12" {F}/><circle cx="36" cy="42" r="2.6" fill="{t['det']}" fill-opacity=".55"/><circle cx="45" cy="42" r="2.6" fill="{t['det']}" fill-opacity=".55"/><path d="M38 61L51 72L38 83" fill="none" stroke="{t['det']}" stroke-width="6.5" stroke-linecap="round" stroke-linejoin="round"/><rect x="58" y="80" width="26" height="6.5" rx="3.25" fill="{t['det']}"/>'''
G["welcome"] = lambda t: f'''<path d="M70 28A37 37 0 1 0 100 84A30 30 0 0 1 70 28Z" {F}/><path d="{star(94, 42, 12)}" {F}/><path d="{star(104, 68, 5.5)}" {F}/>'''
G["phone"] = lambda t: f'''<rect x="40" y="24" width="46" height="80" rx="11" {F}/><rect x="46" y="32" width="34" height="58" rx="5" fill="{t['det']}" fill-opacity=".85"/><rect x="57" y="94" width="12" height="4" rx="2" fill="{t['det']}" fill-opacity=".7"/><path d="M95 48a22 22 0 0 1 0 30M103 38a35 35 0 0 1 0 50" fill="none" stroke="url(#gf)" stroke-width="5" stroke-linecap="round" opacity=".85"/>'''
def icon(name, tn):
    t = THEMES[tn]
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" width="128" height="128"><title>{name}</title><defs>
<linearGradient id="tg" x1="0.15" y1="0" x2="0.85" y2="1"><stop offset="0" stop-color="{t['t0']}"/><stop offset="1" stop-color="{t['t1']}"/></linearGradient>
<radialGradient id="gl" cx="0.28" cy="0.12" r="0.85"><stop offset="0" stop-color="{t['glow']}" stop-opacity="{t['glow_a']}"/><stop offset="1" stop-color="{t['glow']}" stop-opacity="0"/></radialGradient>
<linearGradient id="rm" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{t['rim']}" stop-opacity="{t['rim_a']}"/><stop offset=".55" stop-color="{t['rim']}" stop-opacity=".04"/><stop offset="1" stop-color="{t['rim']}" stop-opacity=".12"/></linearGradient>
<linearGradient id="gf" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{t['g0']}"/><stop offset="1" stop-color="{t['g1']}"/></linearGradient>
<filter id="ts" x="-20%" y="-20%" width="140%" height="150%"><feGaussianBlur in="SourceAlpha" stdDeviation="3.2"/><feOffset dy="3.5"/><feFlood flood-color="{t['tile_sh']}" flood-opacity="{t['tile_sh_a']}"/><feComposite operator="in" in2="SourceAlpha"/><feMerge><feMergeNode/></feMerge></filter>
<filter id="gs" x="-20%" y="-20%" width="140%" height="150%"><feGaussianBlur in="SourceAlpha" stdDeviation="2.2"/><feOffset dy="2.2" result="b"/><feFlood flood-color="{t['sh']}" flood-opacity="{t['sh_a']}"/><feComposite operator="in" in2="b" result="s"/><feMerge><feMergeNode in="s"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
</defs>
<rect x="8" y="8" width="112" height="112" rx="28" fill="#000" filter="url(#ts)" opacity="0"/>
<rect x="8" y="8" width="112" height="112" rx="28" fill="url(#tg)"/>
<rect x="8" y="8" width="112" height="112" rx="28" fill="url(#gl)"/>
<rect x="8.6" y="8.6" width="110.8" height="110.8" rx="27.4" fill="none" stroke="url(#rm)" stroke-width="1.4"/>
<g filter="url(#gs)">{G[name](t)}</g></svg>'''
os.makedirs(OUT, exist_ok=True)
for n in G:
    for tn in THEMES:
        open(os.path.join(OUT, f"selene-{n}-{tn}.svg"), "w").write(icon(n, tn))
print(len(G) * 2, "icons written to", OUT)
