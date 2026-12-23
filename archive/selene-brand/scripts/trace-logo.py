import sys, time
import numpy as np
from PIL import Image
import potrace
src='/home/deb/.config/Claude/scratch-workspaces/0194bc23-94d5-4b50-8d05-931a8bc43274/dbcc3b23-25ef-4f3c-bb7a-6ec719d03be2/scratch-2026-12-21-675f39/selene/branding/logo/selene-logo-light.png'
W=1600
im=Image.open(src).convert('RGBA').resize((W,W),Image.LANCZOS)
a=np.asarray(im)[...,3]
bm=potrace.Bitmap(~(a>=110))
t=time.time()
plist=bm.trace(turdsize=3,turnpolicy=potrace.POTRACE_TURNPOLICY_MINORITY,alphamax=1.0,opticurve=True,opttolerance=0.25)
print('traced',len(plist),'paths in',round(time.time()-t,1),'s',file=sys.stderr)
parts=[]
for curve in plist:
    s=curve.start_point
    d=[f"M{s.x:.1f},{s.y:.1f}"]
    for seg in curve.segments:
        if seg.is_corner:
            d.append(f"L{seg.c.x:.1f},{seg.c.y:.1f}L{seg.end_point.x:.1f},{seg.end_point.y:.1f}")
        else:
            d.append(f"C{seg.c1.x:.1f},{seg.c1.y:.1f} {seg.c2.x:.1f},{seg.c2.y:.1f} {seg.end_point.x:.1f},{seg.end_point.y:.1f}")
    d.append("Z")
    parts.append(''.join(d))
path=''.join(parts)
def svg(fill):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {W}" width="{W}" height="{W}"><title>Selene logo</title><path fill="{fill}" fill-rule="evenodd" d="{path}"/></svg>'
open('/home/deb/.config/Claude/scratch-workspaces/0194bc23-94d5-4b50-8d05-931a8bc43274/dbcc3b23-25ef-4f3c-bb7a-6ec719d03be2/scratch-2026-12-21-675f39/selene/branding/logo/selene-logo-light.svg','w').write(svg('#B0357F'))
open('/home/deb/.config/Claude/scratch-workspaces/0194bc23-94d5-4b50-8d05-931a8bc43274/dbcc3b23-25ef-4f3c-bb7a-6ec719d03be2/scratch-2026-12-21-675f39/selene/branding/logo/selene-logo-dark.svg','w').write(svg('#F29AC9'))
open('/home/deb/.config/Claude/scratch-workspaces/0194bc23-94d5-4b50-8d05-931a8bc43274/dbcc3b23-25ef-4f3c-bb7a-6ec719d03be2/scratch-2026-12-21-675f39/selene/branding/logo/selene-logo-mono.svg','w').write(svg('#000000'))
print('written',len(path)//1024,'KB path data')
