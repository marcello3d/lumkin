"""How deep the Playdate build's stack can get: playdate-depth.py [elf]. Follows every direct call from the four ways in. Calls through pointers (the Playdate's own functions) are not counted."""
import re, subprocess, sys
elf = sys.argv[1] if len(sys.argv) > 1 else 'playdate/Source/pdex.elf'; own = {}; calls = {}; f = None; reg = {}
for l in subprocess.run(['arm-none-eabi-objdump', '-d', '--no-show-raw-insn', elf], capture_output=True, text=True).stdout.split('\n'):
    m = re.match(r'[0-9a-f]+ <(.*)>:$', l)
    if m: f = m[1]; own[f] = 0; calls[f] = set(); reg = {}; continue
    if not f or '\t' not in l: continue
    op, _, a = l.split('\t', 1)[1].partition('\t'); a = a.split(';')[0].split('@')[0].strip()
    if op.startswith(('push', 'stmdb')) and (op.startswith('push') or a.startswith('sp!')) or op == 'vpush':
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
done = {}
def deep(x, on=()):
    if x in done: return done[x]
    if x in on: return (0, ('(round)',))
    d = max([deep(c, on + (x,)) for c in calls.get(x, ())] or [(0, ())]); done[x] = (own.get(x, 0) + d[0], (x,) + d[1]); return done[x]
short = lambda s: re.sub(r'^.*?(\d+)([a-z_]+\w*?)(NCB.*|B\d.*|)$', r'\2', s)[-26:]
for w in ('lk_start', 'lk_frame', 'lk_save', 'lk_sound'):
    n, p = deep(w); print(f'{w}: {n} bytes:', ' > '.join(f'{short(x)} {own.get(x, 0)}' for x in p))
