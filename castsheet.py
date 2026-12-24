"""Character sheet: castsheet.py out.png folder [views] [numbers] [columns] [title]."""
import sys
from PIL import Image, ImageDraw, ImageFont
out,d=sys.argv[1:3]; views=[int(c) for c in (sys.argv[3] if len(sys.argv)>3 else '0123')]
N=["Lumkin, baby","Lumkin, young","Lumkin, grown","Gale","The Keeper","Miss Fern","Mr Moss","Pip","Mope","Mope, cheered up","Tiny friend","Sky whale","Wick","Ollo","Nana Burr","Nib: Titter","Nib: Glim","Nib: Tuft","Oona Slow","Crumb","Neighbour 1","Neighbour 2","Neighbour 3","Bulla","The choir","Glint",'Riding, baby','Riding, young','Riding, grown']
who=[int(x) for x in sys.argv[4].split(',')] if len(sys.argv)>4 and sys.argv[4] else range(len(N)); cols=int(sys.argv[5]) if len(sys.argv)>5 else 2
ds=d.split('+'); K=1; F=ImageFont.truetype('/System/Library/Fonts/Helvetica.ttc',20)
def pic(dd,k,v):
    im=Image.open(f'{dd}{"-plain" if v==5 else ""}/{k:02}-{v}.png').convert('RGB'); w,h=im.size
    if v==5: c=im.crop((w*3//10,h//10,w*7//10,h*95//100)); return c.resize((270*c.size[0]//c.size[1],270),0)
    m=w*(5 if k in(3,11,24,18) else 11)//100 if k!=11 else 0; m=w*(12 if k in(3,11,24,18) else 22)//100 if k!=11 else 0
    c=im.crop((m,0,w-m,h)); return c.resize((270*c.size[0]//c.size[1],270),1 if w>240 else 0)
cells=[]
for k in who:
    for dd in ds:
        ps=[pic(dd,k,v) for v in views]; w=sum(p.size[0]+3 for p in ps); im=Image.new('RGB',(w,300),(38,40,46)); x=0
        for p in ps: im.paste(p,(x,28)); x+=p.size[0]+3
        ImageDraw.Draw(im).text((6,3),N[k]+(' - '+dd.split('/')[-1] if len(ds)>1 else ''),fill=(240,236,222),font=F); cells.append(im)
rows=[cells[i:i+cols] for i in range(0,len(cells),cols)]; cw=[max(r[c].size[0] for r in rows if c<len(r)) for c in range(cols)]
o=Image.new('RGB',(sum(cw)+12*(cols-1),len(rows)*306),(24,25,30))
for y,r in enumerate(rows):
    x=0
    for c,im in enumerate(r): o.paste(im,(x,y*306)); x+=cw[c]+12
o.save(out); print(o.size)
