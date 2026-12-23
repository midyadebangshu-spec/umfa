import gi
gi.require_version('GdkPixbuf','2.0')
from gi.repository import GdkPixbuf
from PIL import Image, ImageChops
src=Image.open('source/umfa-logo-original.png').convert('RGB')
hx=lambda p:'#%02X%02X%02X'%p
print("bg",hx(src.getpixel((100,100))),"yellow",hx(src.getpixel((400,600))),"size",src.size)
A="M320 379C437 379 532 474 532 591V689C532 821 639 928 771 928C794 928 817 924 838 917C783 964 712 992 636 992C461 992 320 851 320 681Z"
B="M960 288V676C960 783 876 870 772 870C717 870 668 845 634 806C697 805 748 753 748 689V498C748 382 843 288 960 288Z"
Y,K,W="#FFCC00","#14151A","#FFFFFF"
def paths(a,b): return f'<path fill="{a}" d="{A}"/><path fill="{b}" d="{B}"/>'
def svg(n,vb,body): open(n,'w').write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{vb}">{body}</svg>')
box="300 268 680 744"
svg('umfa-mark-on-dark.svg',box,paths(Y,W)); svg('umfa-mark-on-light.svg',box,paths(Y,K))
svg('umfa-mark-mono-dark.svg',box,paths(K,K)); svg('umfa-mark-mono-light.svg',box,paths(W,W))
svg('umfa-app-icon.svg',"128 128 1024 1024",f'<rect x="128" y="128" width="1024" height="1024" rx="230" fill="{K}"/>'+paths(Y,W))
def word(c): return f'<g fill="none" stroke="{c}" stroke-width="12"><path d="M6 40V76A22 22 0 0 0 50 76M50 40V100"/><path d="M74 100V40M74 60A18 18 0 0 1 110 60V100M110 60A18 18 0 0 1 146 60V100"/><path d="M178 100V32A18 18 0 0 1 196 14H203M164 46H201"/><circle cx="242" cy="70" r="24"/><path d="M266 40V100"/></g>'
def mfa(c): return f'<g fill="none" stroke="{c}" stroke-width="12"><path d="M74 100V40M74 60A18 18 0 0 1 110 60V100M110 60A18 18 0 0 1 146 60V100"/><path d="M178 100V32A18 18 0 0 1 196 14H203M164 46H201"/><circle cx="242" cy="70" r="24"/><path d="M266 40V100"/></g>'
def mark(a,b,x,y,s): return f'<g transform="translate({x} {y}) scale({s}) translate(-320 -288)">{paths(a,b)}</g>'
for n,c in (('light',K),('dark',W)):
    svg(f'umfa-lockup-horizontal-{n}.svg',"0 0 320 120",mark(Y,c,6,9,.138)+f'<g transform="translate(36 6)">{mfa(c)}</g>')
    svg(f'umfa-lockup-stacked-{n}.svg',"0 0 300 330",mark(Y,c,54,10,.3)+f'<g transform="translate(12 220)">{word(c)}</g>')
def png(n,w): 
    GdkPixbuf.Pixbuf.new_from_file_at_scale(n,w,-1,True).savev('_t.png','png',[],[]); return Image.open('_t.png').convert('RGBA')
svg('_cmp.svg',"0 0 1280 1280",f'<rect width="1280" height="1280" fill="{K}"/>'+paths(Y,W))
r=png('_cmp.svg',1280).convert('RGB')
d=ImageChops.difference(src,r).convert('L'); d.paste(0,(1150,1150,1280,1280))
px=sum(1 for v in d.getdata() if v>80); print("differing pixels",px)
sheet=Image.new('RGB',(1200,700),'#FFFFFF'); sheet.paste('#14151A',(600,0,1200,700))
for i,(n,l) in enumerate((('light',0),('dark',600))):
    for f,w,pos in ((f'umfa-lockup-stacked-{n}.svg',300,(l+150,30)),(f'umfa-lockup-horizontal-{n}.svg',400,(l+100,380))):
        im=png(f,w); sheet.paste(im,pos,im)
    im=png('umfa-app-icon.svg',128); sheet.paste(im,(l+150,550),im)
    for j,s in enumerate((48,24,16)):
        im=png('umfa-app-icon.svg',s); sheet.paste(im,(l+320+j*80,590),im)
sheet.save('sheet.png')
import os; os.remove('_t.png'); os.remove('_cmp.svg')
d.point(lambda v:255 if v>80 else 0).save('/tmp/claude-1000/s/404101809599/scratchpad/diff.png') if os.path.isdir('/tmp/claude-1000/s/404101809599/scratchpad') else None
