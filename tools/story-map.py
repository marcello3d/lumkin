"""Draws the land from above from its own shape file (cells.bin, which core/build.rs makes): story-map.py CELLS OUT. North is up; 4 dots to a metre."""
import sys
from array import array
from PIL import Image,ImageFilter
N=288; a=array('I'); a.frombytes(open(sys.argv[1],'rb').read())
at=lambda i,j:a[((j>>1)*72+(i>>2))*8+((j&1)<<2|i&3)]
COL=[(118,164,84),(146,176,92),(214,196,146),(196,160,110),(238,244,250),(140,136,134),(226,184,104),(76,122,72),(216,186,84),(120,104,72),(158,140,204),(196,156,176),(170,160,150),(60,110,150),(0,0,0),(0,0,0)]
im=Image.new('RGBA',(N,N),(0,0,0,0)); px=im.load()
for j in range(1,N-1):
    for i in range(1,N-1):
        w=at(i,j); h=w&1023
        if not h: continue
        e,f,g,q=(at(i+d,j+k)&1023 for d,k in((-1,0),(1,0),(0,-1),(0,1))); y=-2.6+h*8.4/255
        l=max(.6,min(1.35,1+((e-f)+(g-q))*.011 if e and f and g and q else .72))*(.62+.075*(w>>17&7))
        dry=(i/2-72-42)**2+(j/2-72+36)**2<17**2 # Shard Hollow lies low, but holds no water.
        px[i,N-1-j]=(96,158,196,255) if y<-.32 and not dry else tuple(min(255,int(c*l)) for c in COL[w>>10&15])+(255,)
im.resize((N*4,N*4),Image.BICUBIC).save(sys.argv[2])
print(im.getbbox())
