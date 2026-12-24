"""Compares the isle and every land with the old map, cell by cell, and draws the whole new land from above: landcheck.py [picture]"""
import sys, math
from array import array
from PIL import Image
def load(p,t): a=array(t); a.frombytes(open(p,'rb').read()); return a
O=load('landtool/old/c/cells.bin','I'); C=load('landtool/new/c/cells.bin','I'); L=load('landtool/new/c/list.bin','H'); N=512
def old(i,j): return O[((j>>1)*72+(i>>2))*8+((j&1)<<2|i&3)]
def new(i,j):
    k=L[(j>>4)*32+(i>>4)]
    return C[(k-1)*256+((j&15)>>1)*32+((i&15)>>2)*8+((j&1)<<2|i&3)] if k else 0
SH=[(0,0),(0,48),(40,0),(-40,0),(0,-48),(-16,16),(-32,-32),(32,-32)]; AT=[(0,0),(8,48),(48,8),(-48,4),(8,-48),(-34,42),(-38,-36),(42,-36)]; R=[20.5,17,17,17,17,15,15,14]
for k,name in enumerate('isle crag glass wood dunes thistle fen shard'.split()):
    r=R[k]+(8 if k==2 else 0 if k==0 else 2.5); n=[0]*8; worst=0
    for j in range(288):
        for i in range(288):
            x,z=(i-144)*.5,(j-144)*.5
            if (x-AT[k][0])**2+(z-AT[k][1])**2>=r*r or k and x*x+z*z>62**2: continue
            a,b=old(i,j),new(i+112+SH[k][0]*2,j+112+SH[k][1]*2); d=abs((a&1023)-(b&1023)); worst=max(worst,d)
            n[0]+=1; n[1]+=d==0; n[2]+=d==1; n[3]+=d>1; n[4]+=(a>>10&15)!=(b>>10&15); n[5]+=(a>>14&7)!=(b>>14&7); n[6]+=(a>>17&7)!=(b>>17&7)
    print(f'{name:8} cells {n[0]:5}  height same {n[1]*100/n[0]:6.2f}%  one step off {n[2]:3}  more {n[3]:3} (worst {worst})  other ground {n[4]:3}  chance {n[5]:3}  shade {n[6]:3}')
COL=[(106,150,70),(142,168,82),(214,196,146),(196,160,110),(238,244,250),(120,116,112),(226,184,104),(66,112,62),(216,186,84),(120,104,72),(150,130,196),(190,150,170),(170,160,150),(60,110,150),(0,0,0),(0,0,0)]
W=[new(i,j) for j in range(N) for i in range(N)]; im=Image.new('RGB',(N,N)); px=im.load(); steep=[]; land=0; border=False
for j in range(1,N-1):
    for i in range(1,N-1):
        w=W[j*N+i]; h=w&1023
        if not h: px[i,N-1-j]=(150,190,220); continue
        land+=1; border|=min(i,j)<8 or max(i,j)>=N-8; k=w>>10&15; e,f,g,q=(W[j*N+i-1]&1023,W[j*N+i+1]&1023,W[(j-1)*N+i]&1023,W[(j+1)*N+i]&1023)
        l=max(.45,min(1.5,1+((e-f)+(g-q))*.012 if e and f and g and q else 1))*(.55+.08*(w>>17&7)); y=-2.6+h*8.4/255
        px[i,N-1-j]=(70,120,170) if y<-.32 else tuple(min(255,int(c*l)) for c in COL[k])
        if k==3 and e and f and g and q and math.hypot((i-256)*.5,(j-256)*.5)>30: steep.append(math.hypot(e-f,g-q)*8.4/255)
t=load('landtool/new/c/things.bin','h')
for n in range(0,len(t),4):
    i,j=int(t[n]/50+256),int(t[n+1]/50+256); what=t[n+3]>>8&3; s=1 if what==0 else 0
    for a in range(-s,s+1):
        for b in range(-s,s+1): px[i+a,N-1-j-b]=[(30,70,30),(60,120,50),(100,100,105),(150,130,60)][what]
im.resize((1024,1024),0).save(sys.argv[1] if len(sys.argv)>1 else 'shots/land.png'); steep.sort()
print(f'land {land//4} square metres; steepness of roads outside the isle: usual {steep[len(steep)//2]:.2f}, 95% {steep[int(len(steep)*.95)]:.2f}, 99% {steep[int(len(steep)*.99)]:.2f}; touches the border: {border}')
