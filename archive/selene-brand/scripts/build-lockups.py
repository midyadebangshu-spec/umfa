import re, io
import uharfbuzz as hb
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.boundsPen import BoundsPen
from PIL import Image
import numpy as np
FONT='/tmp/claude-1000/s/404101809599/scratchpad/font/GreatVibes-Regular.ttf'; P='/home/deb/.config/Claude/scratch-workspaces/0194bc23-94d5-4b50-8d05-931a8bc43274/dbcc3b23-25ef-4f3c-bb7a-6ec719d03be2/scratch-2026-12-21-675f39/selene/branding/logo'; OUT=P+'/lockups'
f=TTFont(FONT); gs=f.getGlyphSet()
face=hb.Face(hb.Blob.from_file_path(FONT)); hf=hb.Font(face)
def outline(text):
    buf=hb.Buffer(); buf.add_str(text); buf.guess_segment_properties(); hb.shape(hf,buf,{})
    x=0; d=[]; bp=BoundsPen(gs); 
    for info,pos in zip(buf.glyph_infos,buf.glyph_positions):
        name=f.getGlyphOrder()[info.codepoint]
        t=(1,0,0,-1,x+pos.x_offset,-pos.y_offset)
        pen=SVGPathPen(gs); gs[name].draw(TransformPen(pen,t)); d.append(pen.getCommands())
        gs[name].draw(TransformPen(bp,t))
        x+=pos.x_advance
    return ' '.join(d), bp.bounds   # bounds = (xmin,ymin,xmax,ymax) in y-down units
wd,(wx0,wy0,wx1,wy1)=outline('Selene')
ww,wh=wx1-wx0,wy1-wy0
print('wordmark bounds',wx0,wy0,wx1,wy1)
def path_d(svgfile):
    s=open(svgfile).read(); return re.search(r' d="([^"]+)"',s).group(1)
logo_d=path_d(P+'/selene-logo-light.svg'); sil_d=path_d(P+'/silhouette/selene-silhouette-portrait-light.svg')
def ink_bbox(svgfile):
    a=np.asarray(Image.open(P+'/silhouette/selene-silhouette-portrait-light.png').convert('RGBA'))[...,3]
    ys,xs=np.where(a>20); k=1600/2000
    return int(xs.min()*k),int(ys.min()*k),int((xs.max()+1)*k),int((ys.max()+1)*k)
sb=ink_bbox(P+'/silhouette/selene-silhouette-portrait-light.svg')
lb=(0,0,1600,1600)
COL={'light':'#B0357F','dark':'#F29AC9','mono':'#000000'}
def wordmark_svg(col,pad=40):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{wx0-pad:.0f} {wy0-pad:.0f} {ww+2*pad:.0f} {wh+2*pad:.0f}">'
            f'<title>Selene</title><path fill="{col}" d="{wd}"/></svg>')
def lockup(kind,layout,col):
    d,bb=(logo_d,lb) if kind=='primary' else (sil_d,sb)
    bx0,by0,bx1,by1=bb; bw,bh=bx1-bx0,by1-by0
    if layout=='horizontal':
        k=(bh*0.62)/wh                     # wordmark height relative to mark height
        gap=bh*0.10
        W=bw+gap+ww*k; H=bh
        wmx=bw+gap-wx0*k ; wmy=(bh-wh*k)/2-wy0*k
        body=(f'<g transform="translate({-bx0} {-by0})"><path fill="{col}" fill-rule="evenodd" d="{d}"/></g>'
              f'<g transform="translate({wmx:.1f} {wmy:.1f}) scale({k:.4f})"><path fill="{col}" d="{wd}"/></g>')
    else:
        k=(bw*0.80)/ww
        gap=bh*0.04
        W=bw; H=bh+gap+wh*k
        wmx=(bw-ww*k)/2-wx0*k; wmy=bh+gap-wy0*k
        body=(f'<g transform="translate({-bx0} {-by0})"><path fill="{col}" fill-rule="evenodd" d="{d}"/></g>'
              f'<g transform="translate({wmx:.1f} {wmy:.1f}) scale({k:.4f})"><path fill="{col}" d="{wd}"/></g>')
    pad=W*0.03
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{-pad:.0f} {-pad:.0f} {W+2*pad:.0f} {H+2*pad:.0f}"><title>Selene</title>{body}</svg>')
for tag,col in COL.items():
    open(f'{OUT}/selene-wordmark-{tag}.svg','w').write(wordmark_svg(col))
    for kind in ('primary','secondary'):
        for layout in ('horizontal','stacked'):
            open(f'{OUT}/selene-lockup-{kind}-{layout}-{tag}.svg','w').write(lockup(kind,layout,col))
print('written')
