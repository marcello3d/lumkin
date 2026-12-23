"""Turns Lumkin's private play log into a report. It holds numbers only: no names, no typing.
playlog.py live        asks the Cardputer over USB, without restarting it (needs pyserial)
playlog.py file.bin    reads a copy of the save area (8 KB), or a text file with the LOG lines
Table places are listed in core/src/log.rs."""
import sys, struct, zlib

def words():
    a = sys.argv[1]
    if a == 'live':
        import serial, time
        s = serial.Serial('/dev/cu.usbmodem101', 115200, timeout=0.05); s.reset_input_buffer(); s.write(b'L\n'); t = time.time() + 2; b = b''
        while time.time() < t: b += s.read(4096)
        return lines(b.decode(errors='replace'))
    d = open(a, 'rb').read()
    if b'LOG ' in d[:4096] and len(d) != 8192: return lines(d.decode(errors='replace'))
    best = None
    for k in (0, 1):
        s = d[k * 4096:(k + 1) * 4096]; m, c = struct.unpack_from('<II', s, 256); body = s[264:264 + 512]
        if m == 0x474F4C31 and zlib.crc32(body) == c:
            n = struct.unpack_from('<I', s, 4)[0]
            if best is None or n > best[0]: best = (n, struct.unpack('<128I', body))
    if not best: sys.exit('no play log in this copy')
    return best[1]

def lines(t):
    if 'LOG ' not in t: sys.exit('no answer with a play log')
    w = []
    for l in t[t.index('LOG '):].splitlines()[1:]:
        l = l.strip()
        if len(w) < 128 and len(l) == 64: w += [int(l[i:i + 8], 16) for i in range(0, 64, 8)]
    return w if len(w) == 128 else sys.exit('the play log came through damaged, try again')

w = words(); g = lambda k: w[k // 2] >> (k % 2 * 16) & 0xffff
mmss = lambda s: f'{s // 60}:{s % 60:02d}'
total = w[0]; print(f'Played {mmss(total)} (min:sec) in {g(3)} visits; new eggs started: {g(4)}')
def table(title, names, at, time=False):
    rows = [(g(at + i), n) for i, n in enumerate(names) if n]; print('\n' + title)
    for v, n in sorted(rows, reverse=True): print(f'  {n:<34}{mmss(v) if time else v:>8}' + (f'  {100 * v / max(total, 1):4.0f}%' if time else ''))
table('Where the time goes', ['walking', 'riding Gale', 'swimming', 'in the air', 'napping', 'dancing', 'on the whale', None, None, 'inside the school', 'inside the shop', 'inside home', 'map page', 'songs page', 'treasures page', 'missions page'], 5, True)
print(f'  of which no buttons pressed for 5 s: {mmss(g(12))};  picture slower than 27 fps: {mmss(g(13))};  bells full: {mmss(g(48))}')
table('How often', ['jumps', 'E pressed with nothing there', 'talks with Miss Fern', 'talks with Mr Moss', 'talks with Pip', 'talks with the Keeper', 'meals', 'naps', 'digs', 'bells earned', 'bells spent', 'bells lost', 'falls off the edge', 'Gale races started', 'sky races started', None, 'Mopes cheered up', 'rides on Gale', 'whale rides', 'lessons at a stone', 'Season Round', 'Bloom Jig', 'Lantern Lull', 'Feather Air', 'Whale Call', 'finale tries', 'sound switched'], 21)
table('Spending bells, and what came of it', ['foods bought', None, None, None, 'hats bought', 'wing colours and trails bought', 'things for the house bought', 'bells given to signs', 'sky rockets lit', 'things at home touched', 'changes at the mirror', 'fountain splashes and swings', 'not enough bells', 'shop pages turned', 'bells paid for things to keep'], 49)
# Since version 2 the squares cover the whole land; before that they were 6 m ones on the old isle only.
side = 18 if g(2) >= 2 else 6; mid = lambda k: k * side - side * 7 // 2
place = lambda c: f'x {mid(c % 8):+d}, z {mid(c // 8):+d}'
print(f'\nLongest stretch with nothing new: {mmss(g(50))}, ending near {place(g(51))}')
print(f'\nTime outdoors, minutes per {side} m square (north at the top, west on the left)')
if side == 18: print('  Highcrag top middle, Glassmere right, Deepwood left, Amber Dunes bottom middle; the old isle is the middle four squares')
for j in range(7, -1, -1): print('  ' + ''.join(f'{g(64 + j * 8 + i) / 60:6.1f}' if g(64 + j * 8 + i) else '     .' for i in range(8)))
KIND = ['?', 'grew to stage', 'moonseed', 'song learned', 'coin', 'curio', 'spark', 'favour', 'lamp lit']
n = g(52); print('\nMilestones (minute of play)')
for i in range(max(0, n - 30), n):
    at = 128 + i % 30 * 2; k = g(at + 1); print(f'  {g(at):4d}  {KIND[min(k >> 8, 8)]} {k & 255}')
if not n: print('  none yet')
