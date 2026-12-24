"""Finds every typed-in place that belongs to one of the seven lands, and writes it as go(LAND, x, y, z), so that a land can be moved with
one number in lay.rs. shift.py dry shows them, shift.py do changes the files."""
import re,sys,glob,math
R={'CRAG':(8,48),'GLASS':(48,8),'WOOD':(-48,4),'DUNES':(8,-48),'THISTLE':(-34,42),'FEN':(-38,-36),'SHARD':(42,-36)}
RAD={'CRAG':17,'GLASS':17,'WOOD':17,'DUNES':17,'THISTLE':15,'FEN':15,'SHARD':14}
OWN={'crag.rs':'CRAG','glass.rs':'GLASS','wood.rs':'WOOD','dunes.rs':'DUNES','thistle.rs':'THISTLE','cocoon.rs':'THISTLE','fen.rs':'FEN','shard.rs':'SHARD'}
do=sys.argv[1]=='do'
num=r'-?\d+\.\d*'
pat=re.compile(r'(?<!go\()(?<![A-Za-z_])v3\((%s), (%s), (%s)\)'%(num,num,num))
files=[f for f in glob.glob('core/src/*.rs')+glob.glob('sim/src/*.rs') if f.split('/')[-1] not in('lay.rs','math.rs')]
for f in sorted(files):
    s=open(f).read(); b=f.split('/')[-1]; n=0
    def r(m):
        global n
        x,y,z=map(float,m.groups()); d=math.hypot(x,z)
        if b in OWN: k=OWN[b]
        else: k=min(R,key=lambda k: math.hypot(x-R[k][0],z-R[k][1])-RAD[k])
        e=math.hypot(x-R[k][0],z-R[k][1])
        line=s[:m.start()].count('\n')+1
        if d<22.5: return m.group(0)
        near = e<RAD[k]+3
        print(f"{b}:{line} {m.group(0)} {k} {e:.1f} {'' if near else '??? NOT NEAR'}")
        if not near: return m.group(0)
        return f"go({k}, {m.group(1)}, {m.group(2)}, {m.group(3)})"
    t=pat.sub(r,s)
    if do and t!=s: open(f,'w').write(t)
