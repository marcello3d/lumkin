#!/bin/sh
# Pictures of the speech box on both machines, side by side in shots/talk/sheet-*.png: the open land by day and at night, indoors, the pet at the edge of the picture, riding.
cd "$(dirname "$0")/.."; mkdir -p shots/talk/c shots/talk/m
S="set:3,31,5,0.3,-1,-1 wait:1 face:-1.7,-2.7 speech:0 wait:0.9 shot:day-half wait:2 shot:day-full e:0.1 wait:4 shot:day-end set:3,31,5,0.75,-1,-1 wait:1 face:-1.7,-2.7 speech:0 wait:3 shot:night set:3,31,5,0.3,7.6,9.4 wait:1 face:7.6,11 speech:2 wait:3 shot:moss
 set:3,31,5,0.3,3,3 season:3 wait:1 speech:0 wait:3 shot:snow set:3,31,5,0.3,3,3 q:6,0,0,0,40 in:0 wait:1 u:0.9 wait:0.3 shot:school-hint e:0.1 wait:3 shot:school in:1 stand:1.4,0.2 wait:0.6 speech:3 wait:3 shot:shop in:0 stand:0,2.2 wait:0.6 speech:1 wait:3 shot:school-low in:0 stand:-0.5,-0.6 wait:0.6 speech:1 wait:3 shot:school-high
 set:3,31,5,0.3,3,3 wait:0.5 ride:1 wait:0.5 speech:0 wait:3 shot:ride set:3,31,5,0.3,-7,3 wait:0.5 face:-12,3 eye:-7,6,-3,-7,1,6 speech:0 shot:edge set:3,31,5,0.3,1.5,-10.3 wait:1 u:0.4 speech:3 wait:3 shot:behind set:3,31,5,0.3,11.8,50 wait:1 speech:0 wait:3 shot:crag set:3,31,5,0.75,7.6,9.4 wait:1 face:7.6,11 d:0.6 face:7.6,11 speech:2 wait:3 shot:mossnight"
target/release/lumkin-sim shots shots/talk/c "$S"; target/mono/release/lumkin-sim shots shots/talk/m "$S"
python3 - <<'P'
from PIL import Image; import glob,os
n=[os.path.basename(f)[:-4] for f in sorted(glob.glob('shots/talk/c/*.png'),key=os.path.getmtime)]
for i in range(0,len(n),4):
    s=Image.new('RGB',(960+20,4*240+30),'red')
    for k,x in enumerate(n[i:i+4]):
        a=Image.open(f'shots/talk/c/{x}.png').convert('RGB').resize((427,240)); b=Image.open(f'shots/talk/m/{x}.pbm').convert('RGB'); s.paste(a,(0,k*250)); s.paste(b,(440,k*250))
    s.save(f'shots/talk/sheet-{i//4}.png')
    print(i//4,n[i:i+4])
P
