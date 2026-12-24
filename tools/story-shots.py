"""Photographs every region and walkthrough step for the design page: story-shots.py [name ...]. Pictures go to wip/design/walk."""
import subprocess,sys,os,concurrent.futures as F
OUT='wip/design/walk'; SIM={'c':'target/release/lumkin-sim','m':'target/mono/release/lumkin-sim'}; os.makedirs(OUT,exist_ok=True)
# Regions: the pet stands at x,z; the camera is at (dx, height, dz) from the middle and looks at the middle.
R=dict(isle=(0,0),crag=(8,48),glass=(48,8),wood=(-48,4),dunes=(8,-48),thistle=(-34,42),fen=(-38,-36),shard=(42,-36))
P={'land-'+k:f'set:3,31,127,0.4,{x},{z} path:6ff,fe,fe told:1 wait:0.6' for k,(x,z) in R.items()}
P.update({
 'hatch':'wait:1 e:0.1 wait:1.5 e:0.1 wait:0.5 e:0.1 wait:0.3',
 'keeper':'set:1,0,0,0.35,-1,-1 path:0,0,0 wait:0.5 face:-1.7,-2.7 wait:0.4 e:0.1 wait:3',
 'pip':'set:1,0,0,0.35,1.9,-3.4 path:0,0,0 told:1 q:0,1,1,0,20 wait:0.5 in:1 stand:1.4,0.2 wait:0.6 e:0.1 wait:2.5',
 'chest':'set:1,0,0,0.35,-17,2.6 path:0,0,0 q:0,3,1,0,20 wait:0.3 face:-18.6,1.6 wait:0.5 eye:-14.4,2.2,1.6,-18.4,0.5,1.8',
 'song':'set:1,0,0,0.35,-13.8,7.8 path:0,0,0 wait:0.3 face:-15.2,8.8 wait:0.4 e:0.1 wait:1.5',
 'soft':'set:1,4,0,0.45,3,3 path:0,0,0 q:1,0,1,0,20 in:0 stand:-0.5,-0.6 wait:0.6 e:0.1 wait:3',
 'fluffgate':'set:1,4,0,0.35,-21.6,27.6 path:0,0,0 wait:0.3 face:-23.4,30.2 wait:0.6 back:5,1',
 'buns':'set:1,4,0,0.35,-37,41 path:1,20,0 told:1 wait:0.5 face:-38.4,43 wait:1',
 'gale':'set:2,4,0,0.35,-1,13 path:23,20,20 wait:0.4 ride:1 wait:0.6 go:4,14,1.5 eye:4.5,2.4,18.5,1.5,1,13.4',
 'sunrise':'set:2,4,0,0.8,-2.9,-3.9 path:5,20,20 told:1 wait:0.3 face:-1.7,-2.7 wait:0.3 shine:1.5 wait:0.3 eye:-5.2,2.9,-0.4,-2.3,1.6,-3.3',
 'gap':'set:2,4,0,0.35,27.4,5 path:3,20,20 wait:0.3 face:32,5.6 wait:0.4 eye:21.5,5.5,1.5,31,0,6',
 'ferns':'set:2,4,0,0.35,-27.4,1.1 path:5,20,20 wait:0.3 face:-30,1.1 wait:0.4 back:3,1',
 'flicker':'set:2,4,0,0.7,-3.9,-3.7 path:f,2c,2c told:1 wait:0.3 grow:1 wait:2.5',
 'cocoon':'set:2,15,7,0.33,-3.9,-3.7 path:87,2c,2c fluff:3 told:1 grow:0 cocoon:4',
 'nuts':'set:3,4,0,0.35,3.4,-25 path:68f,2c,2c wait:0.3 face:2.4,-26.6 wait:0.5',
 'rocks':'set:3,4,0,0.35,6.2,-27.4 path:68f,2c,2c wait:0.3 face:6.6,-30 nut:1 wait:0.5',
 'cliff':'set:3,4,0,0.35,7,27.4 path:68f,2c,2c wait:0.3 face:7.2,30 wait:0.4',
 'islet':'set:3,15,0,0.35,22.6,-12.6 path:69f,3c,3c wait:0.3 face:24.4,-14.1 wait:0.5',
 'whale':'set:3,31,0,0.35,-1,12 path:69f,3e,3c told:1 wait:0.3 face:8,0 play:agafas wait:9 e:0.1 wait:4',
 'fly':'set:3,31,0,0.35,0,2 path:6bf,3e,3c wait:0.3 up:9 j:0.8',
 'seed':'set:3,31,0,0.35,8.3,4.9 path:6bf,3e,3c wait:0.3 face:5.8,2.4 wait:0.2 eye:9.8,2.6,7.6,5.9,0,2.2',
 'duel':'set:3,31,127,0.5,-4,-1 duel wait:3.4',
 'hum':'end:2,0 wait:3',
 'yawns':'set:3,31,127,0.35,-26.4,-21.6 path:6ff,3e,3e wait:0.3 face:-28.1,-23.2 wait:0.5 back:6,1',
 'crystals':'set:3,31,127,0.35,26,-29.2 path:6ff,3e,3e wait:0.3 face:27.6,-31.1 wait:0.5 back:7,1',
 'end':'set:3,31,127,0.75,-4.2,-1.5 path:6ff,fe,fe wait:0.3 face:-4.2,-6.2 wait:0.6'})
def eye(k):
    if not k.startswith('land-'): return ''
    x,z=R[k[5:]]; d=(x*x+z*z)**.5 or 1; a,b=(-x/d,-z/d) if (x or z) else (.35,.94); h={'crag':21,'isle':13}.get(k[5:],11); r={'crag':27,'isle':19,'wood':17}.get(k[5:],15)
    return f' eye:{x+a*r:.1f},{h},{z+b*r:.1f},{x},{1.5 if k!="land-crag" else 9},{z}'
def take(a):
    k,v=a; r=subprocess.run([SIM[v],'shots',OUT,P[k]+eye(k)+f' shot:{k}'],capture_output=True,text=True,timeout=55); return k,r.returncode,(r.stdout+r.stderr)[-300:]
if __name__=='__main__':
    names=sys.argv[1:] or list(P)
    with F.ThreadPoolExecutor(4) as ex:
        for k,c,o in ex.map(take,[(k,v) for k in names for v in 'cm']):
            if c: print(k,c,o.strip().replace('\n',' | ')[:220])
    from PIL import Image,ImageDraw
    # Both machines side by side, to look over.
    W=300; H=169; M=282; n=3; s=Image.new('RGB',(n*(W+M+12),((len(names)-1)//n+1)*(H+20)),'#444'); d=ImageDraw.Draw(s)
    for i,k in enumerate(names):
        x,y=i%n*(W+M+12),i//n*(H+20)
        s.paste(Image.open(f'{OUT}/{k}.png').convert('RGB').resize((W,H)),(x,y+16)); s.paste(Image.open(f'{OUT}/{k}.pbm').convert('RGB').resize((M,H)),(x+W+2,y+16)); d.text((x+4,y+2),k,'white')
    s.save('shots/walk.png')
