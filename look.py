"""Enlarges part of a shot: look.py out.png name x y w h (in Cardputer pixels, 0-239 by 0-134)."""
import sys,zlib,struct,re
src=open('sheet.py').read(); exec(src[src.index('def load'):src.index('def half')])
o,n,x,y,w,h=sys.argv[1],sys.argv[2],*map(int,sys.argv[3:7]); W,H,r=load(f'shots/{n}.png'); k=W//240; z=max(1,960//(w*k))
rows=[]
for j in range(y*k,(y+h)*k):
    q=r[j]; l=b''.join(q[i*3:i*3+3]*z for i in range(x*k,(x+w)*k)); rows+=[b'\0'+l]*z
def ch(t,d): c=t+d; return struct.pack('>I',len(d))+c+struct.pack('>I',zlib.crc32(c))
open(o,'wb').write(b'\x89PNG\r\n\x1a\n'+ch(b'IHDR',struct.pack('>IIBBBBB',w*k*z,h*k*z,8,2,0,0,0))+ch(b'IDAT',zlib.compress(b''.join(rows)))+ch(b'IEND',b''))
