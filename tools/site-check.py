"""Is the website that is online the same as ./site? site-check.py URL [rounds]. Asks for every file, and for how pages and games are sent."""
import hashlib,os,re,sys,time,urllib.request,concurrent.futures as cf
B=sys.argv[1].rstrip('/')+'/'; N=int(sys.argv[2]) if len(sys.argv)>2 else 1; S=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','site')
F=[os.path.relpath(os.path.join(r,x),S) for r,_,f in os.walk(S) for x in f if not x.startswith('.')]
def ask(f):
    u=B+('' if f=='index.html' else f)
    try:
        with urllib.request.urlopen(urllib.request.Request(u,headers={'User-Agent':'site-check','Cache-Control':'no-cache'}),timeout=30) as q: d,t=q.read(),q.headers.get('content-type','')
    except Exception as e: return f'{f}: {e}'
    # Cloudflare counts visitors with a script it adds to pages on its way out.
    if f.endswith('.html'): d=re.sub(rb'(<!-- Cloudflare[^>]*-->)?<script[^>]*cloudflareinsights[^>]*></script>(<!-- End Cloudflare[^>]*-->)?\n?',b'',d)
    if hashlib.sha256(d).digest()!=hashlib.sha256(open(os.path.join(S,f),'rb').read()).digest(): return f'{f}: different, {len(d)} bytes'
    if f.endswith('.wasm') and not t.startswith('application/wasm'): return f'{f}: sent as {t}'
bad=0
for n in range(N):
    if n: time.sleep(5)
    with cf.ThreadPoolExecutor(6) as p: w=[x for x in p.map(ask,F) if x]
    bad+=len(w); print(f'round {n+1}: {len(F)-len(w)} of {len(F)} files are right',*w,sep='\n  ')
sys.exit(bad>0)
