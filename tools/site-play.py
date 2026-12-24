"""Makes the website's play.html from the simulator's page, so that both stay the same game. Nothing a visitor does is sent anywhere: the
parts that hand the pet to the Mac are cut out, and it is kept in the visitor's own browser."""
import os; os.chdir(os.path.dirname(os.path.abspath(__file__)) + '/..'); s = open('sim/src/page.html').read()
def r(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a[:80]); s = s.replace(a, b)
r('<title>Lumkin simulator</title>', '<title>Play Lumkin</title><meta name=description content="Look after a small moth-winged pet in a big hidden land. Plays in the browser.">')
r("if(send&&h!=had){had=h;sent=kt;fetch('/keep?'+h,{keepalive:true}).catch(()=>{})}", 'sent=kt')
r("else try{const b=new Uint8Array(await(await fetch('/save')).arrayBuffer());if(b.length==L||b.length==64)s=b}catch(e){}", '')
r("// This device's own pet first, then the spare copy on the Mac.\n", '')
r("// Saved on this device every second or two and whenever the page is left; a spare copy goes to the Mac now and then.\n", '// Kept in this browser every second or two and whenever the page is left. Nothing is sent anywhere.\n')
r("// Three times the Cardputer's resolution, or twice on a device too slow for that.\n", '')
r("const sharp=/[?&]sharp/.test(location.search);let size=sharp?3:1,slow=0,spent=0,swap=0;if(sharp)try{size=+sessionStorage.size||3}catch(e){}else c.style.imageRendering='pixelated';", "let size=1,slow=0,spent=0,swap=0;c.style.imageRendering='pixelated';")
a = s.index('async function smaller()'); b = s.index('async function load()'); s = s[:a] + s[b:]
r("if(size>2&&!swap&&spent/60>19)smaller();", '')
r("fetch('/game'+n+'.wasm')", "fetch('files/lumkin.wasm')")
r('</style>', '.in{background:#000;place-items:stretch}.in canvas{width:100vw;height:100vh;border-radius:0}.in #k,.in #home{display:none}#home{position:fixed;left:14px;top:max(10px,env(safe-area-inset-top));color:#ffd35c;font-weight:600;text-decoration:none;padding:6px 0;touch-action:auto}#wait{position:fixed;inset:0;display:grid;place-items:center;pointer-events:none}@media(pointer:coarse) and (max-height:520px){#home{display:none}}</style><a id=home href="./">Lumkin</a><div id=wait>Waking up the land...</div>')
r("const x=c.getContext", "if(parent!=self)document.body.classList.add('in');\nconst x=c.getContext")
r("s?1:0);requestAnimationFrame(t=>{last=ft=t", "s?1:0);wait.remove();requestAnimationFrame(t=>{last=ft=t")
r("load().catch(e=>{k.style.display='block';k.textContent='Could not load the game: '+e})", """load().catch(e=>{wait.textContent='The game could not load. Check the connection and try again.'});
// Inside the website's picture of a Cardputer: its keys light up with ours, and can be clicked.
if(parent!=self){const tell=d=>e=>parent.postMessage({key:e.key.toLowerCase(),down:d},location.origin);addEventListener('keydown',tell(1));addEventListener('keyup',tell(0));addEventListener('message',e=>{if(e.origin!=location.origin||typeof e.data?.press!='string')return;const n=e.data.press;if(!e.data.down){delete K[n];return}ac||=new AudioContext();ac.resume();K[n]=T[n]=1;if(n=='enter')q.push(13);else if(n=='backspace')q.push(8);else if(n.length==1&&n!=' ')q.push(n.charCodeAt(0))})}""")
# A link must still work where the page swallows touches to stop zooming.
r("e=>{if(e.cancelable)e.preventDefault()}", "e=>{if(e.cancelable&&e.target.id!='home')e.preventDefault()}")
for w in ("'/keep", "'/save'", "'/game", 'Mac'): assert w not in s, w
open('site/play.html', 'w').write(s); print('site/play.html', len(s))
