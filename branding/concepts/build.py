import gi
gi.require_version('GdkPixbuf','2.0')
from gi.repository import GdkPixbuf
Y,K,W="#FFC400","#14171C","#FFFFFF"
def word(c):
    return f'<g fill="none" stroke="{c}" stroke-width="12"><path d="M6 40V76A22 22 0 0 0 50 76M50 40V100"/><path d="M74 100V40M74 60A18 18 0 0 1 110 60V100M110 60A18 18 0 0 1 146 60V100"/><path d="M178 100V32A18 18 0 0 1 196 14H203M164 46H201"/><circle cx="242" cy="70" r="24"/><path d="M266 40V100"/></g>'
def m1(c): return f'<path d="M96.6 42.9A40 40 0 1 1 77.1 23.7" fill="none" stroke="{c}" stroke-width="12" stroke-linecap="round"/><circle cx="88.3" cy="31.7" r="11" fill="{Y}"/>'
def m2(c): return f'<ellipse cx="60" cy="60" rx="52" ry="22" transform="rotate(-30 60 60)" fill="none" stroke="{c}" stroke-width="8"/><circle cx="60" cy="60" r="17" fill="{Y}"/>'
def m3(c): return f'<path d="M24 26V62A36 36 0 0 0 96 62V50" fill="none" stroke="{c}" stroke-width="16" stroke-linecap="round"/><circle cx="96" cy="22" r="12" fill="{Y}"/>'
def m4(c): return f'<rect x="4" y="4" width="112" height="112" rx="26" fill="{Y}"/><path d="M36 36V66A24 24 0 0 0 84 66V54" fill="none" stroke="{K}" stroke-width="13" stroke-linecap="round"/><circle cx="84" cy="33" r="9" fill="{K}"/>'
M=[("1-open-orbit",m1),("2-tilted-orbit",m2),("3-orbit-u",m3),("4-tile",m4)]
def lock(f,c): return f'<g>{f(c)}</g><g transform="translate(150 4)">{word(c)}</g>'
rows=''
for i,(n,f) in enumerate(M):
    y=i*170
    rows+=f'<rect y="{y}" width="520" height="170" fill="{W}"/><rect x="520" y="{y}" width="520" height="170" fill="#000"/><text x="16" y="{y+26}" font-family="sans-serif" font-size="20" fill="{K}">{i+1}</text><g transform="translate(40 {y+30})">{lock(f,K)}</g><g transform="translate(560 {y+30})">{lock(f,"#F1F3F6")}</g>'
    for mode,c in (("light",K),("dark","#F1F3F6")):
        open(f"umfa-{n}-{mode}.svg","w").write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="-6 -6 440 132">{lock(f,c)}</svg>')
open("sheet.svg","w").write(f'<svg xmlns="http://www.w3.org/2000/svg" width="1040" height="680">{rows}</svg>')
GdkPixbuf.Pixbuf.new_from_file("sheet.svg").savev("sheet.png","png",[],[])
