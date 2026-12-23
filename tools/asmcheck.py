"""Runs the compiler's ground loops and the hand-written ones on the same random runs, in a small Xtensa emulator, and compares every byte.
   asmcheck.py compiled.s hand.s runs     (both from objdump -d --no-show-raw-insn)"""
import re, random, struct, sys
M = 0xffffffff
def load(path, want):
    code = {}; words = {}; on = None
    for l in open(path):
        m = re.match(r'([0-9a-f]{8}) <(.*)>:', l)
        if m: on = next((k for k, v in want.items() if v in m.group(2)), None); start = int(m.group(1), 16); code.setdefault(on, (start, {})) if on else None; continue
        if not on: continue
        m = re.match(r'([0-9a-f]{8}):\t(\S+)\s*(.*)', l)
        if m:
            a = int(m.group(1), 16); t = m.group(3); lit = re.search(r'\(([0-9a-f]+) <', t) or re.search(r'\(([0-9a-f]+)\)', t); t = re.sub(r'<.*', '', t).strip(); ops = [x.strip() for x in t.split(',')] if t else []
            code[on][1][a] = (m.group(2).replace('.n', ''), ops, int(lit.group(1), 16) if lit else None)
    return code
def run(fn, arg, mem, ram):
    start, code = fn; order = sorted(code); nxt = dict(zip(order, order[1:])); r = [0xdead0000 + k for k in range(16)]; r[1] = 0x100000; r[2] = arg; pc = start; sar = 0; loop = None; cyc = 0; last = None
    def word(a, n): 
        assert a % n == 0, f'unaligned {a:x} at {pc:x}'; b, o = ram(a, n); return b, o
    while True:
        op, o, lit = code[pc]; new = nxt.get(pc); cyc += 1; g = lambda k: r[int(o[k][1:])]; d = int(o[0][1:]) if o and re.match(r'a\d+$', o[0]) else None
        imm = lambda k: int(o[k], 0); src = [int(x[1:]) for x in (o if op.startswith(('s32', 's16', 'b')) else o[1:]) if re.match(r'a\d+$', x)]
        if last in src: cyc += 1          # a value just loaded or multiplied is ready one step later
        last = d if op in ('l32i', 'l16ui', 'l8ui', 'l32r', 'mull') else None; v = None
        if op == 'entry': r[1] -= imm(1)
        elif op == 'retw': return cyc
        elif op in ('l32i', 'l16ui', 'l8ui'): n = {'l32i': 4, 'l16ui': 2, 'l8ui': 1}[op]; b, k = word(g(1) + imm(2) & M, n); v = int.from_bytes(b[k:k + n], 'little')
        elif op == 's32i': b, k = word(g(1) + imm(2) & M, 4); b[k:k + 4] = r[d].to_bytes(4, 'little')
        elif op == 'l32r': assert lit is not None; v = lit
        elif op == 'movi': v = imm(1)
        elif op == 'mov': v = g(1)
        elif op in ('add', 'addi', 'addmi'): v = g(1) + (g(2) if op == 'add' else imm(2))
        elif op == 'sub': v = g(1) - g(2)
        elif op in ('addx2', 'addx4', 'addx8'): v = g(1) * int(op[4]) + g(2)
        elif op == 'mull': v = g(1) * g(2)
        elif op == 'and': v = g(1) & g(2)
        elif op == 'or': v = g(1) | g(2)
        elif op == 'slli': v = g(1) << imm(2)
        elif op == 'srli': v = g(1) >> imm(2)
        elif op == 'extui': v = g(1) >> imm(2) & (1 << imm(3)) - 1
        elif op == 'ssai': sar = imm(0)
        elif op == 'src': v = (g(1) << 32 | g(2)) >> sar
        elif op == 'movgez': v = g(1) if g(2) < 1 << 31 else r[d]
        elif op == 'loop': loop = [nxt[pc], int(o[1], 16), (g(0) - 1) & M]; assert loop[0] % 4 <= 1 or loop[0] % 4 == 0, f'loop body at {loop[0]:x} crosses a line'; assert loop[1] - pc <= 256
        elif op == 'nop': pass
        elif op in ('beqz', 'bnez', 'bltu', 'bgeu', 'j', 'beq', 'bne', 'bltz', 'bgez'):
            t = {'beqz': lambda: g(0) == 0, 'bnez': lambda: g(0) != 0, 'bltu': lambda: g(0) < g(1), 'bgeu': lambda: g(0) >= g(1), 'beq': lambda: g(0) == g(1), 'bne': lambda: g(0) != g(1), 'bltz': lambda: g(0) >> 31, 'bgez': lambda: not g(0) >> 31, 'j': lambda: True}[op]()
            if t: new = int(o[-1], 16); cyc += 2
        else: raise SystemExit(f'the emulator does not know {op} {o} at {pc:x}')
        if v is not None: r[d] = v & M
        if loop and new == loop[1] and loop[2]: new = loop[0]; loop[2] -= 1
        pc = new
A = load(sys.argv[1], {'near': '6columnKh0_Kb1_', 'mid': '6columnKh1_Kb1_', 'far': '6columnKh3_'}); B = load(sys.argv[2], {'near': 'ground_near', 'mid': 'ground_mid', 'far': 'ground_far'})
grass = 0x3fc98918; W = 480; rnd = random.Random(5); tone = {'near': [19, 20, 21, 22, 23, 24, 25, 25, 26, 27, 28, 29, 30, 31, 32, 32], 'mid': [23, 23, 24, 24, 25, 25, 25, 26, 26, 26, 27, 27, 28, 28, 29, 29], 'far': [26] * 16}
G = int(re.search(r'\(([0-9a-f]+) <[^>]*GRASS', open(sys.argv[2]).read()).group(1), 16); GA = int(re.search(r'\(([0-9a-f]+) <[^>]*GRASS', open(sys.argv[1]).read()).group(1), 16)
for kind in ('near', 'mid', 'far'):
    cost = [0, 0]; rows = 0; N = int(sys.argv[3])
    for t in range(N):
        n = rnd.choices([1, 2, 3, 4, 5, 6, 7, 20, 135], [760, 1020, 1145, 759, 301, 107, 60, 60, 2])[0]; row = rnd.randrange(n - 1, 135); x = rnd.randrange(0, 240, 2); rows += n; at = rnd.getrandbits(32); keep = 32 if kind != 'far' else rnd.randrange(33)
        if kind == 'far' and rnd.random() < .7: at = rnd.randrange(72) << 25 | rnd.randrange(72) << 9 | at & 0x1ff01ff
        jit = b''.join(struct.pack('<3I', (q ^ 5) << 21 | q << 5, rnd.randrange(16) * 0x400802 * 1, rnd.randrange(16) * 0x400802) for q in (rnd.randrange(16) for _ in range(4)))
        fields = struct.pack('<14I', 0x20000 + row * W + x * 2, 0x10000, n, row, at, rnd.getrandbits(32), rnd.getrandbits(32), 0x50000, 0x60000, 0x60100, keep, rnd.randrange(1 << 9) * 0x200401 & 0x0fffffff, rnd.getrandbits(32), rnd.randrange(1 << 12) * 0x10001)
        lit = bytes(rnd.getrandbits(8) for _ in range(64)) * 162; gr = bytes(rnd.getrandbits(8) for _ in range(61)) * 68; fb = bytes(rnd.getrandbits(8) for _ in range(128)) * 507; out = []
        for v, F in enumerate((A, B)):
            seg = {'run': (0x70000, bytearray(fields)), 'fb': (0x20000, bytearray(fb[:W * 135])), 'zb': (0x30000, bytearray(fb[:W * 135])), 'lit': (0x50000, bytearray(lit)), 'jit': (0x60000, bytearray(jit)), 'tone': (0x60100, bytearray(tone[kind])), 'grass': ((GA, G)[v], bytearray(gr[:4096])), 'stack': (0xff000, bytearray(4096))}
            def ram(a, k):
                for b, m in seg.values():
                    if b <= a and a + k <= b + len(m): return m, a - b
                raise SystemExit(f'{kind}: touched memory outside its own at {a:x}')
            cost[v] += run(F[kind], 0x70000, seg, ram); out.append((bytes(seg['fb'][1]), bytes(seg['zb'][1]), bytes(seg['run'][1])))
        assert out[0][0] != fb[:W * 135] and out[0] == out[1], f'{kind}: different result in run {t}, {n} rows'
    print(f'{kind:<5} {N} runs, {rows} rows: every byte the same. Steps per row {cost[0] / rows:.1f} -> {cost[1] / rows:.1f}')
