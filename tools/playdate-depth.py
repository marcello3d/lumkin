"""How deep the Playdate build's stack can get: playdate-depth.py [elf]. Follows every direct call from the four ways in. Calls through pointers (the Playdate's own functions) are not counted."""
import re, subprocess, sys
elf = sys.argv[1] if len(sys.argv) > 1 else 'playdate/Source/pdex.elf'; own = {}; calls = {}; f = None; reg = {}
for l in subprocess.run(['arm-none-eabi-objdump', '-d', '--no-show-raw-insn', elf], capture_output=True, text=True).stdout.split('\n'):
    m = re.match(r'[0-9a-f]+ <(.*)>:$', l)
    if m: f = m[1]; own[f] = 0; calls[f] = set(); reg = {}; continue
    if not f or '\t' not in l: continue
    op, _, a = l.split('\t', 1)[1].partition('\t'); a = a.split(';')[0].split('@')[0].strip()
    if op.startswith(('push', 'stmdb')) and (op.startswith('push') or a.startswith('sp!')) or op == 'vpush':
        if not re.search(r'\{(.*)\}', a): continue
        n = 0
        for r in re.search(r'\{(.*)\}', a)[1].split(','):
            r = r.strip(); w = 8 if r[0] == 'd' else 4
            n += w * (int(r.split('-')[1][1:]) - int(r.split('-')[0][1:]) + 1) if '-' in r else w
        own[f] += n
    elif (m := re.match(r'mov[a-z.]*$', op)) and (k := re.match(r'(\w+), #(\d+)', a)): reg[k[1]] = int(k[2])
    elif op.startswith('sub') and (k := re.match(r'sp, (?:sp, )?#(\d+)', a)): own[f] += int(k[1])
    elif op.startswith('sub') and (k := re.match(r'sp, (?:sp, )?(\w+)$', a)): own[f] += reg.get(k[1], 0)
    if k := re.match(r'(?:[0-9a-f]+|\w+, [0-9a-f]+) <([^+>]+)>$', a):
        if op.startswith('b') and k[1] != f: calls[f].add(k[1])
# Loops of calls (Tarjan) are gone through whole: every way through that meets no function twice. What was cut short inside a loop must not be remembered,
# or the answer hangs on the order in which Python happens to look, which changes from run to run.
sys.setrecursionlimit(100000); num, low, loop, open_ = {}, {}, {}, []
def loops(v):
    num[v] = low[v] = len(num); open_.append(v)
    for c in calls.get(v, ()):
        if c not in num: loops(c); low[v] = min(low[v], low[c])
        elif c not in loop: low[v] = min(low[v], num[c])
    if low[v] == num[v]:
        while True:
            c = open_.pop(); loop[c] = v
            if c == v: break
for f in list(calls):
    if f not in num: loops(f)
done = {}
def deep(x, on=()):
    if not on and x in done: return done[x]
    best = (0, ())
    for c in sorted(calls.get(x, ())):
        if c in on or c == x: continue
        best = max(best, deep(c, on + (x,) if loop.get(c) == loop.get(x) else ()))
    r = (own.get(x, 0) + best[0], (x,) + best[1])
    if not on: done[x] = r
    return r
short = lambda s: re.sub(r'^.*?(\d+)([a-z_]+\w*?)(NCB.*|B\d.*|)$', r'\2', s)[-26:]
for w in ('lk_start', 'lk_frame', 'lk_save', 'lk_sound'):
    n, p = deep(w); print(f'{w}: {n} bytes:', ' > '.join(f'{short(x)} {own.get(x, 0)}' for x in p))
