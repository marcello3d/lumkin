"""Runs the built assembly of the synth's oscillator, instruction by instruction, on this Mac and compares it with the plain sum: osc-check.py [elf]."""
import random, re, subprocess, sys
elf = sys.argv[1] if len(sys.argv) > 1 else 'playdate/build/bench/pdex.elf'; M = 0xffffffff; code = []; on = False
for l in subprocess.run(['arm-none-eabi-objdump', '-d', '--no-show-raw-insn', elf], capture_output=True, text=True).stdout.split('\n'):
    if re.match(r'\w+ <.*5audio3osc>:', l): on = True; continue
    if on and not l.strip(): break
    if on:
        a, _, r = l.strip().partition(':\t'); op, _, r = r.partition('\t'); code.append((int(a, 16), op.split('.')[0], re.sub(r'\s*[;<@].*', '', r).strip()))
at = {a: i for i, (a, _, _) in enumerate(code)}; s32 = lambda v: ((v & M) ^ 1 << 31) - (1 << 31); s16 = lambda v: ((v & 0xffff) ^ 1 << 15) - (1 << 15)
def run(m, w, p, inc, amp, to):
    mem = {0x1000 + 4 * i: v & M for i, v in enumerate(m)}; half = {0x4000 + 2 * i: v & 0xffff for i, v in enumerate(w)}; mem[0x8000] = p; mem[0x8004] = amp & M; R = dict.fromkeys('r0 r1 r2 r3 r4 r5 r6 r7 r8 r9 sl fp ip lr sp'.split(), 0xdeadbeef)
    R.update(r0=0x1000, r1=0x4000, r2=0x8000, r3=inc, sp=0x9000); mem[0x9000] = 0x8004; mem[0x9004] = to & M; n = 0; zero = False
    rd = lambda a: mem[a] if a in mem else half[a] | half[a + 2] << 16
    def val(ops):
        v = R[ops[0]] if ops[0] in R else int(ops[0][1:]) & M
        if len(ops) > 1: k, s = ops[1].split(' #'); s = int(s); v = v << s & M if k == 'lsl' else (s32(v) >> s) & M if k == 'asr' else v >> s
        return v
    def addr(t): o = [x.strip() for x in t.split(',')]; return (R[o[0]] + (val(o[1:]) if len(o) > 1 else 0)) & M
    while True:
        _, op, r = code[n]; n += 1; b = re.search(r'\[(.*?)\](?:, #(\d+))?', r); o = [x.strip() for x in r.split(',')]
        if op in ('push', 'stmdb'):
            for x in reversed(re.search(r'\{(.*)\}', r)[1].split(', ')): R['sp'] -= 4; mem[R['sp']] = R[x]
        elif op in ('pop', 'ldmia'):
            for x in re.search(r'\{(.*)\}', r)[1].split(', '):
                v = mem[R['sp']]; R['sp'] += 4
                if x == 'pc': return [s32(mem[0x1000 + 4 * i]) for i in range(32)], mem[0x8000], s32(mem[0x8004])
                R[x] = v
        elif op in ('ldr', 'ldrd', 'str', 'strd'):
            a = addr(b[1])
            for i, x in enumerate(o[:2 if op[-1] == 'd' else 1]):
                if op[0] == 'l': R[x] = rd(a + 4 * i)
                else: mem[a + 4 * i] = R[x]
            if b[2]: R[b[1]] += int(b[2])
        elif op == 'bne': n = n if zero else at[int(o[0].split()[0], 16)]
        elif op == 'ubfx': R[o[0]] = R[o[1]] >> int(o[2][1:]) & (1 << int(o[3][1:])) - 1
        elif op == 'smusdx': x, y = R[o[1]], R[o[2]]; R[o[0]] = (s16(x) * s16(y >> 16) - s16(x >> 16) * s16(y)) & M
        elif op == 'smlawt': R[o[0]] = ((s32(R[o[1]]) * s16(R[o[2]] >> 16) >> 16) + R[o[3]]) & M
        elif op in ('mov', 'movs'): R[o[0]] = val(o[1:])
        elif op in ('lsr', 'lsl', 'asr', 'lsrs', 'lsls', 'asrs'): R[o[0]] = val([o[1], op[:3] + ' ' + o[2]])
        elif op in ('add', 'sub', 'subs', 'orr', 'eor', 'bic', 'adds'):
            three = len(o) > 2 and re.match(r'(asr|lsl|lsr)', o[2]) is None; x = R[o[1] if three else o[0]]; y = val(o[2 if three else 1:]); k = op[:3]
            R[o[0]] = {'add': x + y, 'sub': x - y, 'orr': x | y, 'eor': x ^ y, 'bic': x & ~y}[k] & M; zero = R[o[0]] == 0 if op[-1] == 's' else zero
        else: sys.exit(f'unknown: {op} {r}')
def plain(m, w, p, inc, a, to):
    step = (to - a) >> 5; m = m[:]
    for i in range(32): k = p >> 25; x, y = w[k], w[k + 1]; s = x + ((y - x) * (p >> 10 & 0x7fff) >> 15); m[i] = s32(m[i] + (s * (a >> 8) >> 8)); a += step; p = p + inc & M
    return m, p, to
bad = 0; N = 2000
for _ in range(N):
    e = random.random() < .2; w = [random.choice((-32768, 32767)) if e else random.randint(-32768, 32767) for _ in range(129)]; q = ([random.randint(-1 << 24, 1 << 24) for _ in range(32)], w, random.getrandbits(32), random.getrandbits(31), random.randint(0, 3 << 22), random.randint(0, 3 << 22))
    bad += run(*q) != plain(*q)
print(f'the synth\'s assembly, as built: {bad} of {N} blocks differ from the plain sum')
