"""Takes the written speeches out of a copy of the game into story/story.json, as status "next": story-voices.py CORE_SRC_FOLDER.
Run it again when more has been written; it replaces all "next" lines and touches nothing else."""
import json,re,sys,os
d=sys.argv[1]; J='story/story.json'; D=json.load(open(J))
LAND=['','wick','ollo','nana','oona','crumb','bulla','glint']; HAT=['Acorn cap','Flower spectacles','Snail','Rain cloud','Fireflies']
FAV=['the stone ring','snow','flowers by the lake','five sparks','the lamp tower','three curios','the whale']; COIN=['Sun Coin','Rain Coin','Leaf Coin','Stone Coin','Wind Coin','Star Coin']
idx=lambda names,text:lambda i:text.replace('#',names[i[0]])
W={ # file.CONST: when, or who|when, or a function of the indexes
'fern.HUNGRY':'Mission: Sun Coin','fern.STILL_HUNGRY':'Mission: Sun Coin, asked again','fern.MUSIC':'Mission: Stone Coin','fern.STILL_MUSIC':'Mission: Stone Coin, asked again','fern.FOUND':idx(COIN,'She tells you where the # is'),'fern.CHEST':idx(COIN,'The chest of the # is not found yet'),
'fern.MOSS_NEEDS':'Mr Moss has a mission','fern.PIP_NEEDS':'Pip has a mission','fern.NAP':'The Soft Feet lesson','fern.STILL_NAP':'The lesson, asked again','fern.LEARNED':'You did it','fern.SOFT_FEET':'Until Thistledown is helped',
'fern.WINGS_SEEN':'You come out of the cocoon','fern.HATS_SEEN':idx(HAT,'New hat: #'),'fern.EVENING':'In the evening','fern.SNOW':'In winter','fern.LEAVES':'In autumn','fern.GALE_READS':'Once you ride Gale','fern.HUMMED':'Lamp dark, after Thistledown','fern.ANSWERED':'While the lamp is dark','fern.MOPES':'While the lamp is dark','fern.COINS_SUM':'All six coins found','fern.CLOUD':'Any time','fern.LAMP':'The lamp is lit','fern.YAWNS':'Lamp lit, Croak Fen still closed','fern.BLINKED':'The lamp is lit','fern.SEVEN':'After the ending','fern.FAR_AWAY':'Two far lights or more',
'keeper.FIRST':'The first time you meet','keeper.BUN':'You bring the bun','keeper.STILL_COLD':'The lantern is still cold','keeper.SUNRISE':'You light the lantern','keeper.FERNS':'The ferns are still shut','keeper.TOO_EARLY':'The lamp, tried too early','keeper.EARLY_AGAIN':'Tried again without fluff','keeper.EARLY_READY':'Tried again with fluff','keeper.WINGS_SEEN':'You come out of the cocoon','keeper.PIPS_CHEST':'Pip sent you about his chest','keeper.FAVOR':idx(FAV,'Favor: #'),'keeper.HOW':idx(FAV,'How to do it: #'),'keeper.DONE':idx(FAV,'Favor done: #'),'keeper.SCARVES':'Ten bells for a new scarf','keeper.ENTRY':'While you are a baby','keeper.GOOD_NIGHT':'While the lamp is dark','keeper.POLISH':'While the lamp is dark','keeper.MY_WATCH':'While the lamp is dark','keeper.STAFF':'Any time','keeper.LETTERS':'Before the Amber Dunes are helped','keeper.LEANS':'Any time','keeper.ATE_LOG':'Once you ride Gale','keeper.EVENING':'In the evening, lamp dark','keeper.SNOW':'In winter, lamp dark','keeper.NOT_IN_BOOK':'The lamp is lit','keeper.SNORES':'The lamp is lit','keeper.WAITING':'The lamp is lit','keeper.NOT_AT_ALL':'After the ending','keeper.SLEPT':'After the ending','keeper.ALL_SEVEN':'After the ending, in the evening','keeper.BOOTS':'After the ending','keeper.MORNING':'The morning after','keeper.HATS_SEEN':idx(HAT,'New hat: #'),
'moss.CHEESE':'Mission: Rain Coin','moss.STILL_CHEESE':'Mission: Rain Coin, asked again','moss.HONEY':'Mission: Wind Coin','moss.STILL_HONEY':'Mission: Wind Coin, asked again','moss.FOUND':idx(COIN,'He tells you where the # is'),'moss.CHEST':idx(COIN,'The chest of the # is not found yet'),'moss.FERN_NEEDS':'Miss Fern has a mission','moss.PIP_NEEDS':'Pip has a mission','moss.BOOMS':'Boom-nuts, once you are grown','moss.AGAIN':'The rocks are still there','moss.NOT_YET':'Before you are grown','moss.WINGS_SEEN':'You come out of the cocoon','moss.CANDLE':'While the lamp is dark','moss.WATCH':'Once you ride Gale','moss.STARS':'In the evening','moss.SNOW':'In winter','moss.MILD':'After the Amber Dunes','moss.HUMS':'The lamp is lit','moss.THEREFORE':'The lamp is lit','moss.MOPES':'Before the ending','moss.VISITING':'After the ending','moss.GOOD_BANG':'After the ending','moss.HATS_SEEN':idx(HAT,'New hat: #'),
'pip.MY_CHEST':'Mission: Leaf Coin','pip.STILL_MINE':'Mission: Leaf Coin, asked again','pip.LAST':'Mission: Star Coin','pip.STILL_LAST':'Mission: Star Coin, asked again','pip.BREAD':'You need bread for a mission','pip.CHEESE':'You need cheese for a mission','pip.HONEY':'You need honey for a mission','pip.NO_BELLS':'You cannot pay','pip.WINGS_SEEN':'You come out of the cocoon','pip.HATS':'There are hats to buy','pip.TRAILS':'There are wing colors to buy','pip.ROCKETS':'After two coins','pip.HOUSE':'There is furniture to buy','pip.PIPS':'After three coins','pip.CRUMB':'After Thistledown','pip.MOSS':'Once you have boom-nuts','pip.LAMP':'The lamp is lit','pip.ASLEEP':'After the ending','pip.RICH':'A hundred bells or more','pip.SNOW':'In winter',
**{k:'Any time' for k in('moss.LEVER','moss.MINERAL','moss.POND','moss.RAIN','pip.HAGGLE','pip.TOMORROW','pip.WHALE')},
'others.CLASS':'pupils|Now and then, after Miss Fern','others.CLASS_LIT':'pupils|The lamp is lit','others.ABOARD':'whale|You climb on','others.HEAVIER':'whale|You are grown','others.LOW':'whale|After Glassmere','others.NEIGHBORS':'whale|While the lamp is dark','others.CHEESE':'whale|Any time','others.CLOUDS':'whale|Any time','others.REMEMBERED':'whale|After the ending','others.FLY_NOW':'whale|You step off, grown','others.NOT_YET':'whale|You step off, still small','others.SIGH':'mope|It stops beside you','others.CHEERED':'mope|You play its note','others.SAID':'mope|You play its note, after Croak Fen','others.LEARNED':'great|You learn the Long Hum','others.WHERE_TO':'great|Where to use it','others.HOW':'great|How to use it','others.AGAIN':'great|Asked again','others.EGGS':'great|Afterwards','others.SO_MANY':'great|Afterwards','others.VIEW':'great|Afterwards','others.WARM':'great|Afterwards',
'story.CLUE':'*|Their clue, once their story is over','story.AGAIN':'*|The clue, in other words','story.AHEAD':'*|All seven lights burn','story.AFTER':'*|After the ending','story.TWO_BUNS':'crumb|Two buns are left','story.ONE_BUN':'crumb|One bun is left','story.GALE_BUN':'crumb|Gale has not had hers','story.KEEPER_BUN':'crumb|The Keeper has not had theirs','story.CLIMB':'nibs|Tuft teaches you to climb','story.CLIMB_AGAIN':'nana|Highcrag is still closed','story.GLIDE_AGAIN':'wick|How to glide','story.COAT':'crumb|The coat','story.COAT_FLUFF':'crumb|The coat, for an older pet','story.LITTLE_WINGS':'tale|Little wings bud','story.SNUGGLE':'gale|She eats the bun','story.NO_BUN':'gale|You come without a bun','story.GALE_WINGS':'gale|You come out of the cocoon','story.WOKE':'tale|You wake from the cocoon','story.NEEDS':'tale|The cocoon still needs something','story.FAR':'tale|One more far light burns','story.STIRS':'tale|The old lamp stirs','story.GIFTS':'tale|The surprise of the week','story.HATCHED':'tale|The mystery egg hatches','story.WINGS':'You come out of the cocoon','story.HATS':lambda i:'*|New hat: '+HAT[i[1]],'story.GUEST':'*|By your fire, after the ending'}
# The seven land files. The same names mean the same moment everywhere.
OF=dict(thistle='crumb',glass='ollo',wood='nana',crag='wick',dunes='oona',fen='bulla',shard='glint')
LW=dict(ASK='You meet',ASK_ICE='You meet, in winter',THANKS='Their story is over',ALL_WELL='After the ending',LAMP='The lamp is lit',NIGHT='At night',SNOW='In winter',WINTER='In winter',FROZEN='In winter',FLAKES='In winter',ICE='In winter',NUTS='The rocks at the dunes are in your way',GATE='Shard Hollow is still closed',COLD_UP='You have no coat yet',NO_COAT='You have no coat yet',TOO_SMALL='You can climb, but are still small',COLD='The buns went cold',FRESH='You ask for hot ones',GO='You ask again',TWO_BUNS='Two buns are left',ONE_BUN='One bun is left',FOR_GALE='Gale has not had her bun',FOR_KEEPER='The Keeper has not had their bun',MOTH='While you are small',ROOMY='Once you have the coat',SAPLING='While you are small',TREE='After the cocoon',LEAD='You ask again',TOUCH='You ask again',BOB='You ask again',COUNTED='All three lamps follow you',POST_BY='You ask again',WHALE='Any time',PLAY='You ask for a hint',TWO='Two Nibs are found',CLIMB_UP='nibs|They teach you to climb',HOME_AGAIN='The Nibs are home again',OFFER='She offers another game',OFF='You play it again',LATE='At night',EDGE='You ask again',RED='You ask again',FARTHER='You have the first tail',RISING='You ask again',MEASURED='After a long glide',WINDY='You ask again',FIRST='You ask again',EIGHT='You ask again',NUDGED='You used the gold stone',LEAVES='You ask again',WRONG='You ask again',PIECES='One singer remembers',READY_ALL='All three remember',NIB_NIGHT='choir|Nib, at night',DUMPLE_NIGHT='choir|Dumple, at night',LOO_NIGHT='choir|Loo, at night',LOO_DAWN='choir|Loo, at dawn',AGAIN='You ask again',WIGGLES='You ask again',COPIED='A dance copied',B_NUTS='mallow|Bodkin: the rocks at the dunes',B_GATE='mallow|Bodkin: the crystal gate')
T3=lambda names,text:lambda i:text.replace('#',names[i[0]])
NEAR=['Mallow','Thimble','Bodkin']; NIBS=['Titter','Glim','Tuft']; CHOIR=['Nib','Dumple','Loo']
LW2={'thistle.HUNGRY':T3(NEAR,'mallow|#, before the buns'),'thistle.MOUTHFUL':T3(NEAR,'mallow|#, with a full mouth'),'wood.SEEK':T3(NIBS,'You ask for a hint: #'),'wood.FOUND':lambda i:f'nibs|You find {NIBS[i[0]]}'+[', the first time',', in a later game'][i[1]],'wood.PIPE':T3(NIBS,'nibs|#, afterwards'),'fen.LOST':T3(CHOIR,'choir|#, before Bulla has asked you'),'fen.FOUND':T3(CHOIR,'choir|#: you played it right'),'fen.SURE':T3(CHOIR,'choir|#, already knows it'),'fen.TELL':T3(CHOIR,'choir|#: all three know it'),'fen.CHATS':T3(CHOIR,'choir|#, afterwards')}
V={'Crumb':'crumb','Mallow':'mallow','Thimble':'mallow','Bodkin':'mallow','Ollo':'ollo','Nana':'nana'}
tok=re.compile(r'"((?:[^"\\]|\\.)*)"|Who::(\w+)|([\[\]();,])|//[^\n]*|&|\s+|[^\s"&\[\]();,]+')
def value(s):
    """The first bracketed value in s, as nested lists. A Who inside a tuple stays as '@Name'."""
    st=[[]]
    for m in tok.finditer(s):
        if m[1] is not None: st[-1].append(json.loads('"'+m[1]+'"'))
        elif m[2]: st[-1].append('@'+m[2])
        elif m[3] in('[','('): st.append([])
        elif m[3] in(']',')'):
            x=st.pop(); st[-1].append(x)
            if len(st)==1: return st[0][0]
out=[]; new=set()
def walk(v,i,f):
    if not v: return
    if all(isinstance(x,str) for x in v):
        if v[0][0]!='@': f(v,i)
    elif isinstance(v[0],str): f(v[1],i,V[v[0][1:]])
    else:
        for k,x in enumerate(v): walk(x,i+[k],f)
for fn in ('keeper','fern','moss','pip','others','story',*OF):
    s=open(os.path.join(d,'' if fn in OF else 'voices',fn+'.rs')).read()
    # A line that begins like another one: NAME[0] stands for its first box.
    for name,first in re.findall(r'const (\w+): Speech = &\[("(?:[^"\\]|\\.)*")',s): s=re.sub(rf'\b{name}\[0\](?=[,\]])',lambda _:first,s)
    for m in re.finditer(r'const (\w+): ([^=]*Speech[^=]*)= ',s):
        body=s[m.end():]; key=f'{fn}.{m[1]}'
        if key=='glass.HELLO': continue # only ever the first box of ASK
        w=W.get(key)
        if fn in OF and w is None:
            w=LW2.get(key) or LW.get(m[1]) or ('mallow|'+dict(M='Mallow',T='Thimble',B='Bodkin')[m[1][0]]+{'LAMP':': the lamp is lit','NIGHT':', at night'}.get(m[1][2:],', afterwards') if fn=='thistle' and m[1][1]=='_' else 'Afterwards')
        if w is None: w=m[1].replace('_',' ').capitalize(); new.add(key)
        parts=[value(p) for p in re.findall(r'\{ (&\[.*?\]) \}',body.split(';\n')[0])] if body.startswith('if') else [value(body)]
        for n,v in enumerate(parts):
            def put(v,i,who=None,n=n):
                t=w(i) if callable(w) else w; a,_,b=t.rpartition('|'); a=(LAND[i[0]] if a=='*' else a) or who or OF.get(fn) or (fn if fn not in('others','story') else 'tale')
                if len(parts)>1: b+=[', on the Playdate',', on the Cardputer'][n]
                out.append(dict(who=a,when=b,say=v,status='next',id=key+''.join(f'.{k}' for k in i)+(f'.{"mono" if n==0 else "color"}' if len(parts)>1 else '')))
            walk(v,[],put)
D['lines']=[l for l in D['lines'] if l['status']!='next']+out
def lay(D):
    """One entry to a line, so that the file reads well and changes show clearly."""
    j=lambda x:json.dumps(x,ensure_ascii=False); r=[]
    for k,v in D.items():
        if isinstance(v,list) and v and isinstance(v[0],dict): r.append(f'{j(k)}: [\n'+',\n'.join('  '+j(x) for x in v)+'\n]')
        else: r.append(f'{j(k)}: {j(v)}')
    return '{\n'+',\n'.join(r)+'\n}\n'
open(J,'w').write(lay(D)); print(len(out),'speeches,',sum(len(l['say']) for l in out),'boxes; without a label:',sorted(new))
