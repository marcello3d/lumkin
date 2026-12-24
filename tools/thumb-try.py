"""Runs the hand-written loops of the Playdate build in a tiny Thumb interpreter on this Mac and compares them with their plain meaning: thumb-try.py [elf]"""
import random, re, struct, subprocess, sys
elf = sys.argv[1] if len(sys.argv) > 1 else 'playdate/build/bench/pdex.elf'; M = 0xffffffff
code = {}; order = []; at = None; fun = {}
for l in subprocess.run(['arm-none-eabi-objdump', '-d', '--no-show-raw-insn', elf], capture_output=True, text=True).stdout.split('\n'):
    m = re.match(r'([0-9a-f]+) <(.*)>:$', l)
    if m: at = m[2]; fun[at] = []; continue
    m = re.match(r'\s*([0-9a-f]+):\t(\S+)\t?(.*)$', l)
    if m and at: fun[at].append((int(m[1], 16), m[2].replace('.w', '').replace('.n', ''), re.sub(r'\s*[;@<].*', '', m[3]).strip()))
def run(body, reg, mem, stop):
    pc = {a: i for i, (a, _, _) in enumerate(body)}; i = 0; f = dict(z=0, c=0, n=0, v=0, ge=0); it = []; steps = 0
    R = lambda s: reg[s]
    def imm(s): return int(s[1:], 0) & M
    def op2(p):
        v = imm(p[0]) if p[0][0] == '#' else R(p[0])
        if len(p) > 1: k, n = p[1].split(); n = int(n[1:]); v = v << n & M if k == 'lsl' else v >> n
        return v
    cond = dict(eq=lambda: f['z'], ne=lambda: not f['z'], cs=lambda: f['c'], hs=lambda: f['c'], cc=lambda: not f['c'], hi=lambda: f['c'] and not f['z'], ls=lambda: not f['c'] or f['z'])
    h = lambda v: (v & 0xffff, v >> 16)
    while i < len(body):
        a, o, s = body[i]; i += 1; steps += 1
        if a == stop: return steps
        if o.startswith('it') and o in ('it', 'itt', 'ite', 'ittt'): it = [s] * len(o[1:]); continue
        if it:
            c = it.pop(0); assert o.endswith(c), (o, c); o = o[:-2]
            if not cond[c](): continue
        if o == 'nop': continue
        if o[0] == 'b' and (o == 'b' or o[1:] in cond):
            if o == 'b' or cond[o[1:]]():
                t = int(s, 16)
                if t not in pc or t == stop: return steps
                i = pc[t]
            continue
        p = [x.strip() for x in re.split(r',(?![^\[{]*[\]}])', s)]
        if o[:3] in ('ldr', 'str') and o != 'strd':
            m = re.match(r'\[(\w+)(?:, (#-?\d+|\w+)(?:, lsl #(\d))?)?\]$', p[1]); b = R(m[1]); off = 0
            if m[2]: off = int(m[2][1:]) if m[2][0] == '#' else R(m[2]) << int(m[3] or 0)
            ad = b + off & M; n = {'': 4, 'h': 2, 'b': 1}[o[3:]]
            if len(p) > 2: reg[m[1]] = b + int(p[2][1:]) & M
            if o[0] == 'l': reg[p[0]] = int.from_bytes(mem[ad:ad + n], 'little')
            else: mem[ad:ad + n] = (R(p[0]) & (1 << 8 * n) - 1).to_bytes(n, 'little')
            continue
        if o in ('stmia', 'stm'):
            b = p[0].rstrip('!'); r = [x.strip() for x in p[1].strip('{}').split(',')]
            for x in r: mem[reg[b]:reg[b] + 4] = R(x).to_bytes(4, 'little'); reg[b] += 4
            continue
        if o in ('cmp', 'tst'):
            x, y = R(p[0]), op2(p[1:])
            if o == 'tst': f['z'] = x & y == 0
            else: f['z'], f['c'] = x == y, x >= y
            continue
        if o in ('ubfx',): reg[p[0]] = R(p[1]) >> int(p[2][1:]) & (1 << int(p[3][1:])) - 1; continue
        if o == 'uxtb': reg[p[0]] = R(p[1]) & 255; continue
        if o in ('mov', 'movs'): reg[p[0]] = op2(p[1:2]) if len(p) < 3 else op2(p[1:]); continue
        if o == 'sel': g = f['ge']; x, y = h(R(p[1])), h(R(p[2])); reg[p[0]] = (x if g & 1 else y)[0] | (x if g & 2 else y)[1] << 16; continue
        if o in ('usub16', 'uqadd16', 'uqsub16'):
            x, y = h(R(p[1])), h(R(p[2]))
            if o == 'usub16': f['ge'] = (x[0] >= y[0]) | (x[1] >= y[1]) << 1; r = [(k - l) & 0xffff for k, l in zip(x, y)]
            elif o == 'uqadd16': r = [min(k + l, 0xffff) for k, l in zip(x, y)]
            else: r = [max(k - l, 0) for k, l in zip(x, y)]
            reg[p[0]] = r[0] | r[1] << 16; continue
        if p[-1][:3] in ('lsl', 'lsr') and p[-1][3] == ' ': q = p[-2:]; p = p[:-2]
        else: q = p[-1:]; p = p[:-1]
        x = R(p[-1]); y = op2(q); s_ = o.endswith('s') and o not in ('lsls',); o = o.rstrip('s') if s_ or o == 'lsls' else o
        v = {'add': x + y, 'sub': x - y, 'orr': x | y, 'and': x & y, 'bic': x & ~y, 'eor': x ^ y, 'lsr': x >> min(y, 32), 'lsl': x << min(y, 32)}[o]
        if o == 'sub' and s_: f['c'] = x >= y
        reg[p[0]] = v & M
        if s_: f['z'] = v & M == 0
    return steps
def part(name, first, last):
    """The instructions of function `name` from the `first` line that looks like this on, to the one after the last branch back to it."""
    b = next(v for k, v in fun.items() if name in k); s = next(i for i, x in enumerate(b) if re.match(first, x[1] + ' ' + x[2])); e = max(i for i, x in enumerate(b) if x[1][0] == 'b' and x[2] and re.match(r'[0-9a-f]+$', x[2]) and last(b, s, i, int(x[2], 16))); return b[s:e + 1]
random.seed(4)
# picture: `run`
b = next(v for k, v in fun.items() if 'mono7picture' in k); t = next(i for i, x in enumerate(b) if x[1] == 'tst' and '#16843009' in x[2]); s = t - 9; assert b[s][1] == 'ldr', b[s]
stop = int(b[t + 1][2], 16); body = b[s:next(i for i, x in enumerate(b) if x[0] == stop) + 1]
G, Z = b[s][2], next(x[2] for x in b[t + 1:] if x[1] == 'ldr' and '#400' in x[2]); g = re.search(r'\[(\w+)', G)[1]; z = re.search(r'\[(\w+)', Z)[1]; o1 = next(x[2] for x in body if x[1] == 'strb'); to = re.search(r'\[(\w+)', o1)[1]; n = next(re.split(',', x[2])[0] for x in body if x[1] == 'subs'); tab = next(x for x in body if x[1] == 'mov' and re.match(r'\w+, \w+$', x[2]))[2].split(', ')[1]
def land(rnd, kind):
    w = [0] * 600; lvl = random.randrange(200, 60000)
    for i in range(600):
        lvl = min(65000, max(100, lvl + random.randrange(-60, 61))); w[i] = lvl
        if kind == 1: w[i] = 0
        if kind == 2 and random.random() < 0.02: w[i] = random.choice([0, 65000, 40, 3000])
    return w
ok = 0; steps = 0; fours = 0
for case in range(300):
    mem = bytearray(12000); zz = land(random, case % 3); gg = [random.randrange(128) * 2 for _ in range(600)]
    if case % 3 == 2 and case % 2: gg[random.randrange(600)] |= 1
    for i, v in enumerate(zz): mem[1000 + 2 * i:1002 + 2 * i] = v.to_bytes(2, 'little')
    mem[3000:3600] = bytes(gg); tb = [random.randrange(4) | random.randrange(4) << 8 for _ in range(512)]
    for i, v in enumerate(tb): mem[4000 + 2 * i:4002 + 2 * i] = v.to_bytes(2, 'little')
    reg = {f'r{i}': 0xdead for i in range(13)} | dict(sl=1, fp=2, ip=3, lr=4, r9=5); m = 50; reg[g] = 3000 + 200; reg[z] = 1000; reg[to] = 6000; reg[n] = m; reg[tab] = 4000
    steps += run(body, reg, mem, stop); want = bytearray(104); done = 0
    for k in range(m):
        bad = False; sky = all(zz[200 + k * 4 + x] == 0 for x in range(4)); d = 0
        for x in range(4):
            i = 200 + k * 4 + x
            if (gg[i] | gg[i - 200] | gg[i + 200] | gg[i - 1] | gg[i + 1]) & 1: bad = True
            q = min(zz[i - 1], zz[i + 1], zz[i - 200], zz[i + 200])
            if not sky and zz[i] > min(65535, q + (q >> 3) + 90): bad = True
            d = d << 2 | tb[(256 if sky else 0) + (x & 1) * 128 + (gg[i] >> 1)]
        if bad: break
        want[k] = d & 255; want[k + 52] = d >> 8 & 255; done += 1
    assert m - reg[n] == done, (case, m - reg[n], done); assert mem[6000:6104] == want, case; ok += 1; fours += done
print('run:', ok, 'rows right,', round(steps / max(fours, 1), 1), 'instructions for four pixels')
# span, inside tri
b = next(v for k, v in fun.items() if 'greyNt' in k and 'Paint3tri' in k and 'gfx' not in k); s = next(i for i, x in enumerate(b) if x[1] == 'ldrh' and x[2].endswith('], #2')); e = next(i for i in range(s, len(b)) if b[i][1] == 'bne'); body = b[s:e + 1]
def r1(o, k=0, j=0): return re.findall(r'\w+', [x[2] for x in body if x[1] == o][k])[j]
z = re.search(r'\[(\w+)', body[0][2])[1]; w = r1('mov', 0, 1) if any(x[1] == 'mov' for x in body) else r1('lsr', 0, 1); f = re.search(r'\[(\w+)', next(x[2] for x in body if x[1].startswith('strb')))[1]; v = r1('ubfx', 0, 1); who = r1('orrcs', 0, 1); n = r1('subs')
dw = next(re.findall(r'\w+', x[2])[1] for x in body if x[1] == 'add' and x[2].startswith(w + ',')); dv = next(re.findall(r'\w+', x[2])[1] for x in body if x[1] == 'add' and x[2].startswith(v + ','))
for case in range(300):
    mem = bytearray(4000); m = random.randrange(1, 90); old = [random.choice([0, 20000, 30000]) for _ in range(m + 2)]
    for i, q in enumerate(old): mem[1000 + 2 * i:1002 + 2 * i] = q.to_bytes(2, 'little')
    mem[2000:2100] = bytes([7] * 100); reg = {}; W0 = random.randrange(10000 << 14, 50000 << 14); DW = random.randrange(-(90 << 14), 90 << 14); V0 = random.randrange(80 << 16, 170 << 16); DV = random.randrange(-60000, 60000); h = case & 1
    reg.update({f'r{i}': 9 for i in range(13)}); reg.update(sl=9, fp=9, ip=9, lr=9); reg[z] = 1000; reg[f] = 2000; reg[n] = m; reg[w] = W0; reg[dw] = DW & M; reg[v] = V0; reg[dv] = DV & M; reg[who] = h; run(body, reg, mem, None)
    for i in range(m + 2):
        q = (W0 + DW * i) >> 14; hit = i < m and q >= old[i]
        assert int.from_bytes(mem[1000 + 2 * i:1002 + 2 * i], 'little') == (q if hit else old[i]), (case, i); assert mem[2000 + i] == ((V0 + DV * i) >> 16 & 0xfe | h if hit else 7), (case, i)
print('span: 300 right')
