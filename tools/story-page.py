"""Draws the walkthrough and game design page from story/story.json and story/walkthrough.json: story-page.py [OUT_FOLDER].
Needs the portraits in wip/design/cast, and the pictures and the map in wip/design/walk (story-shots.py, story-map.py)."""
import json,sys,os,html,textwrap
from PIL import Image
out=sys.argv[1] if len(sys.argv)>1 else 'wip/design/page'; D=json.load(open('story/story.json')); e=html.escape; os.makedirs(out+'/img',exist_ok=True)
S={s['id']:s for s in D['steps']}; cast={c['id']:c for c in D['cast']}
# --- quest graph -----------------------------------------------------------
A,B,C_,E_=98,288,478,668; NW,NH,ROW=176,72,110
AT=dict(hatch=(383,0),keeper=(A,1),coin=(B,1),lull=(E_,1),soft=(B,2),thistle=(B,3),wings=(A,4),gale=(B,4),sun=(C_,4),glass=(B,5),wood=(C_,5),tried=(B,6),climb=(C_,6),cocoon=(B,7),boom=(A,8),coat=(B,8),dunes=(A,9),crag=(C_,9),glide=(C_,10),feather=(E_,10),call=(C_,11),fly=(E_,12),seeds=(E_,13),tunes=(E_,14),lamp=(C_,15),hum=(C_,16),fen=(B,17),shard=(E_,17),end=(383,18))
BANDS=[('Small',0),('Little wings',4),('Cocoon',7),('Real wings',8),('Lamp lit',15),('Good night',18)]
assert set(AT)==set(S),set(AT)^set(S)
def top(r): return 34+r*ROW+26*sum(b<=r for _,b in BANDS[1:])
def before(i,seen=None):
    seen=set() if seen is None else seen
    for n in S[i]['needs']:
        if n not in seen: seen.add(n); before(n,seen)
    return seen
def path(p):
    d=f'M{p[0][0]} {p[0][1]}'
    for (a,b),(x,y),(u,v) in zip(p,p[1:],p[2:]):
        r=min(10,(abs(a-x)+abs(b-y))/2,(abs(u-x)+abs(v-y))/2); sg=lambda k:(k>0)-(k<0)
        d+=f' L{x-sg(x-a)*r} {y-sg(y-b)*r} Q{x} {y} {x+sg(u-x)*r} {y+sg(v-y)*r}'
    return d+f' L{p[-1][0]} {p[-1][1]}'
W=800; H=top(18)+NH+24; g=[]
for k,(name,r) in enumerate(BANDS):
    y=top(r)-30 if k else 0; y2=top(BANDS[k+1][1])-30 if k+1<len(BANDS) else H
    if k%2: g.append(f'<rect class="band" x="0" y="{y}" width="{W}" height="{y2-y}"/>')
def edge(a,b,style=''):
    (x,r),(u,q)=AT[a],AT[b]; y,v=top(r)+NH,top(q)-7
    mid=lambda i:top(AT[i][1])+NH/2; h=f'M{u} {top(q)}l-5-9h10z'
    if (a,b)==('cocoon','fly'): p=[(x,y),(x,y+18),(383,y+18),(383,top(q)-20),(u,top(q)-20),(u,v)]
    elif (a,b)==('cocoon','lamp'): p=[(x,y),(x,y+18),(383,y+18),(383,top(q)-20),(u,top(q)-20),(u,v)]
    elif (a,b)==('crag','end'): p=[(x-NW/2,mid(a)),(193,mid(a)),(193,top(q)-20),(u,top(q)-20),(u,v)]
    elif (a,b)==('feather','lamp'): p=[(x+NW/2,mid(a)+20),(784,mid(a)+20),(784,top(q)-20),(u,top(q)-20),(u,v)]
    elif b=='lamp' and a in('seeds','tunes'): p=[(x-NW/2,mid(a)),(u,mid(a)),(u,v)]
    elif a=='hatch' and b in('seeds','feather','tunes'): p=[(x+NW/2,top(r)+NH/2),(768,top(r)+NH/2),(768,top(q)+NH/2),(u+NW/2+7,top(q)+NH/2)]; h=f'M{u+NW/2} {top(q)+NH/2}l9-5v10z'
    else: m=top(q)-20; p=[(x,y),(u,v)] if x==u else [(x,y),(x,m),(u,m),(u,v)]
    c='edge '+style; g.append(f'<path class="{c}" data-a="{a}" data-b="{b}" d="{path(p)}"/><path class="head" d="{h}"/>')
for s in S.values():
    for n in s['needs']:
        if not any(n in before(o) for o in s['needs'] if o!=n) and not (s.get('either') and all(n in before(o) for o in s['either'])): edge(n,s['id'])
    for n in s['helps']:
        if n not in before(s['id']): edge(n,s['id'],'help')
    for n in s.get('either',[]): edge(n,s['id'],'either')
for name,r in BANDS: g.append(f'<text class="bandt" x="12" y="{top(r)-11}">{e(name)}</text>')
def shape(kind,x,y,w,h):
    rx={'moment':8,'skill':h/2,'land':0,'growth':8,'ending':0}[kind]; o=f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}"/>'
    if kind in('growth','ending'): o+=f'<rect class="in" x="{x+4}" y="{y+4}" width="{w-8}" height="{h-8}" rx="{max(rx-3,0)}"/>'
    return o
for i,(x,r) in AT.items():
    s=S[i]; y=top(r); L=textwrap.wrap(s['sub'],25); assert len(L)<3,s['sub']; base=y+(27 if len(L)>1 else 34)
    dot=f'<circle cx="{x+NW/2-11}" cy="{y+11}" r="5"/>' if s['kind']=='land' else ''
    g.append(f'<g class="node {s["kind"]}" data-id="{i}" tabindex="0" role="button" aria-label="{e(s["title"])}: {e(s["sub"])}">{shape(s["kind"],x-NW/2,y,NW,NH)}{dot}<text class="t" x="{x}" y="{base}" text-anchor="middle">{e(s["title"])}</text>'+''.join(f'<text class="s" x="{x}" y="{base+17+15*k}" text-anchor="middle">{e(l)}</text>' for k,l in enumerate(L))+'</g>')
graph=f'<svg id="graph" viewBox="0 0 {W} {H}" role="group" aria-label="Quest graph, from the egg at the top to the ending at the bottom">{"".join(g)}</svg>'
key=''.join(f'<span class="node {k}" style="cursor:auto"><svg width="34" height="20" aria-hidden="true">{shape(k,1,1,32,18)}{"<circle cx=26 cy=7 r=3 />" if k=="land" else ""}</svg>{n}</span>' for k,n in [('moment','Story moment'),('skill','Skill'),('land','Land, counts toward Good night'),('growth','Growing up'),('ending','Lamp and ending')])
key+='<span><svg width="34" height="8" aria-hidden="true"><path class="edge" d="M0 4H34"/></svg>Must come first</span><span><svg width="34" height="8" aria-hidden="true"><path class="edge help" d="M0 4H34"/></svg>Helps, but is not needed</span><span><svg width="34" height="8" aria-hidden="true"><path class="edge either" d="M0 4H34"/></svg>One of these is enough</span>'
# --- statecharts -------------------------------------------------------------
def chart(m):
    st=m['states']; n={s['id']:k for k,s in enumerate(st)}; two=sum(n[l['to']]<n[l['from']] for l in m['links'])>1; X,NW,NH,GAP=(190 if two else 100),196,56,74; o=[]; y=lambda k:8+k*(NH+GAP); lanes={-1:[],1:[]}
    def words(x,yy,t,w,anchor='start'):
        L=textwrap.wrap(t,w); y0=yy-(len(L)-1)*8.5+5; return ''.join(f'<text class="lab" x="{x}" y="{y0+17*i}" text-anchor="{anchor}">{e(l)}</text>' for i,l in enumerate(L))
    text=[]
    for l in sorted(m['links'],key=lambda l:abs(n[l['to']]-n[l['from']])):
        a,b=n[l['from']],n[l['to']]
        if b==a+1: o.append(f'<path class="edge" d="M{X+20} {y(a)+NH}V{y(b)-7}"/><path class="head" d="M{X+20} {y(b)}l-5-9h10z"/>'); text.append(words(X+34,y(a)+NH+GAP/2,l['when'],23)); continue
        if a==b: o.append(f'<path class="edge" d="M{X+NW} {y(a)+14}h18v28h-11"/><path class="head" d="M{X+NW} {y(a)+42}l9-5v10z"/>'); text.append(words(X+NW+24,y(a)+28,l['when'],11)); continue
        side=1 if b>a else -1; k=len(lanes[side]); lanes[side].append(l); ex=X+NW if side>0 else X; lx=ex+side*(16+86*k); ya=y(a)+NH/2+(8 if side<0 else 0)+10*k; yb=y(b)+NH/2-(8 if side<0 else 0)-10*k
        o.append(f'<path class="edge" d="{path([(ex,ya),(lx,ya),(lx,yb),(ex+side*7,yb)])}"/><path class="head" d="M{ex} {yb}l{side*9}-5v10z"/>'); mid=(min(a,b)+max(a,b))/2; ty=(ya+yb)/2; text.append(words(lx+side*7,ty,l['when'],10,'start' if side>0 else 'end'))
    for k,s in enumerate(st): o.append(f'<g class="st"><rect x="{X}" y="{y(k)}" width="{NW}" height="{NH}" rx="14"/><text class="t" x="{X+NW/2}" y="{y(k)+24}" text-anchor="middle">{e(s["title"])}</text><text class="s" x="{X+NW/2}" y="{y(k)+43}" text-anchor="middle">{e(s["sub"])}</text></g>')
    h=y(len(st)-1)+NH+8; both=lanes[-1] or lanes[1] or any(l['from']==l['to'] for l in m['links']); x0,w=(0,X+NW+100) if both else (60,276)
    return f'<figure><figcaption><h3>{e(m["title"])}</h3><p>{e(m["note"])}</p></figcaption><div class="wide"><svg viewBox="{x0} 0 {w} {h}" style="max-width:{w}px;min-width:{w*.93:.0f}px" role="img" aria-label="{e(m["title"])}: '+e('; '.join(f"{st[n[l['from']]]['title']} to {st[n[l['to']]]['title']} when {l['when']}" for l in m['links']))+f'">{"".join(o+text)}</svg></div></figure>'
# --- the rest ----------------------------------------------------------------
sk={s['id']:s for s in D['skills']}
# A picture as each machine shows it; the page's switch picks one. Pictures nobody has asked to see are not loaded.
used=set()
def pic(k,alt): used.add(k); return f'<div class="pic"><img class="c" src="img/{k}-c.png" alt="{e(alt)}" width="720" height="405" loading="lazy"><img class="p" src="img/{k}-p.png" alt="{e(alt)}, on the Playdate" width="800" height="480" loading="lazy"></div>'
def land(l):
    c=cast[l['host']]; way=' and '.join(f'{sk[w]["name"]} (from {sk[w]["teacher"]})' for w in l['way'])
    return f'<details class="region" id="land-{l["id"].lower()}"><summary>{e(l["name"])}</summary><div class="in2">{pic("land-"+l["id"].lower(),l["name"]+" from above")}<dl><dt>Home of</dt><dd>{e(c["name"])}</dd><dt>In the way</dt><dd>{e(l["gate"])}</dd><dt>Opens with</dt><dd>{e(way)}</dd><dt>The story</dt><dd>{e(". ".join(l["quest"]))}</dd><dt>Clue</dt><dd>“{e(l["clue"])}”</dd><dt>Keepsake</dt><dd>{e(l["keepsake"])}</dd></dl></div></details>'
home=f'<details class="region" id="land-isle"><summary>Homelea, the home isle</summary><div class="in2">{pic("land-isle","The home isle from above")}<p>Your house, the school, the shop and the lamp tower stand here, and nearly everything small is hidden here: songs, moonseeds and treasure chests.</p></div></details>'
# --- the walkthrough ---------------------------------------------------------
import re
KEYS=dict(use=('E','B'),jump=('Z','A'),menu=('Tab','Menu, then Map &amp; songs'),walk=('the arrow keys','the D-pad'),look=('[ and ]','the crank'),take=('E','A'),list=('the arrow keys','the D-pad or the crank')); PAD=dict(A='↓',S='←',D='↑',F='→',G='A')
both=lambda c,p:f'<kbd class="c">{c}</kbd><kbd class="p">{p}</kbd>'
def keys(t):
    def one(m):
        k=m[1]
        if k[:2]=='n:': return '<span class="c notes">'+''.join(f'<kbd>{x}</kbd>' for x in k[2:])+'</span><span class="p notes">'+''.join(f'<kbd>{PAD[x]}</kbd>' for x in k[2:])+'</span><span class="p"> (hold <kbd>B</kbd>)</span>'
        return both(*KEYS[k])
    return re.sub(r'\{([\w:]+)\}',one,e(t))
WALK=json.load(open('story/walkthrough.json'))['chapters']
def step(s,n): return f'<li class="step"><h4>{e(s["title"])}</h4><p>{keys(s["hint"])}</p><details><summary>Show me how<span class="vh">: {e(s["title"])}</span></summary><div class="how"><ol>{"".join(f"<li>{keys(x)}</li>" for x in s["do"])}</ol>{pic(s["picture"],s["title"])}</div></details></li>'
walk=''.join(f'<details class="chapter"{" open" if not n else ""}><summary>{e(c["title"])} <span class="soft">{len(c["steps"])} steps</span></summary><ol class="steps">{"".join(step(s,i) for i,s in enumerate(c["steps"]))}</ol></details>' for n,c in enumerate(WALK))
keysrow=lambda what,c,p:f'<tr><td>{what}</td><td>{both(c,p)}</td></tr>'
controls=''.join([keysrow('Walk and swim','Arrow keys','D-pad'),keysrow('Jump. Later, hold it to glide and fly','Z','A'),keysrow('Use, talk, eat, listen','E','B'),keysrow('Tiptoe or shine, once you have learned how','Hold E','Hold B'),
 '<tr><td>Play the five notes</td><td><span class="c notes">'+''.join(f'<kbd>{x}</kbd>' for x in 'ASDFG')+'</span><span class="p">Hold <kbd>B</kbd> and press <span class="notes">'+''.join(f'<kbd>{PAD[x]}</kbd>' for x in 'ASDFG')+'</span></span></td></tr>',
 keysrow('Map, songs and missions','Tab','Menu, then Map &amp; songs'),keysrow('Look around','[ and ]','Crank'),keysrow('Choose and buy in the shop','up and down, then E','D-pad or crank, then A'),'<tr class="c"><td>Sound on or off, and volume</td><td><kbd>M</kbd> <kbd>-</kbd> <kbd>=</kbd></td></tr><tr class="c"><td>Save before you switch off</td><td><kbd>K</kbd></td></tr>'])
# --- the maps: x grows to the east, z to the north; the picture has two dots to a metre -----
MAP=Image.open('wip/design/walk/map.png').convert('RGBA').resize((288,288),Image.BOX)
def chart_of(name,x0,z0,w,pins,alt):
    left,upper=int((x0+72)*2),int(143-2*(z0+w)); MAP.crop((left,upper,left+2*w,upper+2*w)).save(f'{out}/img/{name}.png',optimize=True)
    o=''.join((lambda st:f'<a class="pin {c}" href="#{to}" style="{st}">{e(t)}</a>' if to else f'<span class="pin {c}" style="{st}">{e(t)}</span>')(f'left:{(x-x0)*100/w:.1f}%;top:{(z0+w-z)*100/w:.1f}%') for x,z,t,c,to in pins)
    return f'<div class="chart"><img src="img/{name}.png" alt="{e(alt)}" width="{2*w}" height="{2*w}" loading="lazy">{o}</div>'
SPOT=dict(CRAG=(8,48),GLASS=(48,14),WOOD=(-48,4),DUNES=(8,-48),THISTLE=(-34,40),FEN=(-38,-36),SHARD=(46,-36)); GATES=[(7.2,29.8),(29.9,5.4),(-29.8,1.1),(6.6,-29.9),(-23.4,30.2),(-28.1,-23.2),(27.6,-31.1)]
WIDE=chart_of('map',-69,-69,138,[(x,z,'','gate','') for x,z in GATES]+[(*SPOT[l['id']],l['name'],'name','land-'+l['id'].lower()) for l in D['lands']]+[(-1,13,'Homelea','name','land-isle')],'Map of the whole land: the home isle in the middle, with seven regions around it')
HOME=chart_of('map-home',-26,-29,56,[(3.4,-.6,'Your house','spot',''),(-4.2,-6.2,'Tower','spot',''),(-12,-1.4,'School','spot',''),(3.4,-9.4,'Shop','spot',''),(7.6,11,'Mr Moss','spot',''),(-6.6,3.6,'Nest','spot','')]+[(x,z,'♪','tune','') for x,z in((8.9,5.6),(.8,9.4),(-15.2,8.8),(11.6,13.6),(24.4,-14.1))],'Map of the home isle, with the houses and the five humming stones')
row=lambda *a:'<tr>'+''.join(f'<td>{e(x)}</td>' for x in a)+'</tr>'
# The short calls are written in the code; the story file only lists them, so make sure that it lists what the game says.
import glob
code=''.join(open(f).read() for f in glob.glob('core/src/**/*.rs',recursive=True))
for l in D['lines']:
    for x in l['say']:
        if l.get('short') and '"'+x+'"' not in code: raise SystemExit('story.json lists a short call that the game does not say: '+x)
# The captions of the three scenes are shown with the storyteller's words.
scene=lambda when,rows:[dict(who='tale',when=when,say=x,status='talk') for x in [[' '.join(t for t in ([r] if isinstance(r,str) else r) if t) for r in rows]] for x in [[t for t in x if t]]]
said=[dict({k:l[k] for k in('who','when','say')},when=l['when']+(' (on the '+l['only']+')' if 'only' in l else ''),status='call' if l.get('short') else 'talk',**({'id':l['id']} if 'id' in l else {})) for l in D['lines']]+scene('In the cocoon',D['scenes']['cocoon'])+scene('The lamp is lit',D['scenes']['lamp'])+scene('The ending',D['scenes']['show'])
data=json.dumps(dict(steps=[dict(s,either=s.get('either',[])) for s in D['steps']],cast=D['cast'],lines=said),ensure_ascii=False).replace('<','\\u003c')
T=open('tools/story-page.html').read()
for k,v in dict(CONTROLS=controls,WALK=walk,WIDE=WIDE,HOME=HOME,QUESTION=e(D['question']),ANSWER=e(D['answer']),IDEA=e(D['idea']),KEY=key,GRAPH=graph,LANDS=home+''.join(map(land,D['lands'])),CHARTS=''.join(map(chart,D['modes'])),DOING=''.join(row(x['name'],x['start']) for x in D['doing']),MISSIONS=''.join(row(m['coin'],cast[m['from']]['name'],m['ask'],m['clue']) for m in D['missions']),SONGS=''.join(row(s['name'],s['help'],' '.join('ASDFG'[n] for n in s['notes'])) for s in D['songs']),DATA=data).items(): assert f'__{k}__' in T,k; T=T.replace(f'__{k}__',v)
open(out+'/index.html','w').write(T)
for n in sorted({p for c in D['cast'] for p in c['pictures']}): Image.open(f'wip/design/cast/{n:02}-1.png').convert('RGB').save(f'{out}/img/{n:02}.jpg',quality=90)
for k in used:
    a=Image.open(f'wip/design/walk/{k}.png').convert('RGB'); a.resize((240,135),Image.NEAREST).save(f'{out}/img/{k}-c.png',optimize=True)
    Image.open(f'wip/design/walk/{k}.pbm').convert('1').save(f'{out}/img/{k}-p.png',optimize=True)
Image.open('wip/design/shots/e.png').convert('RGB').save(out+'/img/game.png',optimize=True)
print(len(T)//1024,'KB,',len(os.listdir(out+'/img')),'pictures;',len(said),'moments')
