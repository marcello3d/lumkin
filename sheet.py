"""Joins shots into one contact sheet: sheet.py out.png name name ... (three per row)."""
import sys,zlib,struct
def load(p):
    b=open(p,'rb').read();w,h=struct.unpack('>II',b[16:24]);i=8;d=b''
    while i<len(b):
        n,=struct.unpack('>I',b[i:i+4])
        if b[i+4:i+8]==b'IDAT':d+=b[i+8:i+8+n]
        i+=12+n
    r=zlib.decompress(d);s=w*3+1
    return w,h,[r[y*s+1:(y+1)*s] for y in range(h)]
def half(im):
    w,h,r=im;out=[]
    if w==480:return [bytes(q) for q in r]
    for y in range(0,h*2//3):
        q=r[y//2*3];o=bytearray()
        for x in range(w//3):o+=q[x*9:x*9+3]*2
        out.append(bytes(o))
    return out
o,*n=sys.argv[1:];ims=[half(load(f'shots/{x}.png')) for x in n];C=3;blank=[bytes(1440)]*270
while len(ims)%C:ims.append(blank)
rows=[]
for i in range(0,len(ims),C):
    for y in range(270):rows.append(b'\0'+b'\x20\x20\x20'.join(im[y] for im in ims[i:i+C]))
W=480*C+(C-1);c=lambda t,d:struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d))
open(o,'wb').write(b'\x89PNG\r\n\x1a\n'+c(b'IHDR',struct.pack('>IIBBBBB',W,len(rows),8,2,0,0,0))+c(b'IDAT',zlib.compress(b''.join(rows),6))+c(b'IEND',b''))
