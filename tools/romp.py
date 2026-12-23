"""Plays wildly on the Cardputer for a minute and reports speed, spare memory and any crash: romp.py [seconds] [seed]"""
import serial, time, re, random, sys
T = float(sys.argv[1]) if len(sys.argv) > 1 else 60; random.seed(int(sys.argv[2]) if len(sys.argv) > 2 else 1)
s = serial.Serial('/dev/cu.usbmodem101', 115200, timeout=0.02); out = b''; rows = []
def go(b, t):
    global out
    s.write(b); end = time.time() + t
    while time.time() < end: out += s.read(4096)
go(b'K 10 120\n', 5); end = time.time() + T; n = 0
while time.time() < end:
    k = random.random(); way = random.choice([1, 1, 1, 5, 9, 4, 8, 2])
    if k < 0.6: go(b'K %x 1100\n' % (way | (0x10 if random.random() < 0.4 else 0)), 1.0)
    elif k < 0.75: go(b'K 20 100\n', 0.4)
    elif k < 0.85: go(b'K %x 500\n' % random.choice([0x100, 0x200]), 0.5)
    elif k < 0.95: go(b'K %x 120\n' % (1 << 16 + random.randrange(5)), 0.25)
    else: go(b'K 40 100\n', 0.8); go(b'K 80 100\n', 0.5)
    n += 1
    if n % 4 == 0: go(b'T\n', 0.3)
t = out.decode(errors='replace'); f = [(float(a), int(b), int(c)) for a, b, c in re.findall(r'fps ([\d.]+) .*?tris (\d+), stack free (\d+)', t)]
if f: q = sorted(x[0] for x in f); print(f'{len(q)} looks: fps lowest {q[0]}, typical {q[len(q) // 2]}, highest {q[-1]}; under 28: {sum(x < 28 for x in q)}; least spare stack {min(x[2] for x in f)}')
ups = [int(x) for x in re.findall(r'up (\d+) s', t)]; print('restarted!' if ups != sorted(ups) else 'never restarted', '| crash text:', 'PANIC' in t, '| sound gaps', re.findall(r'sound gaps (\d+)', t)[-1:], '| saves', t.count('saved: true'), 'failed', t.count('saved: false'))
