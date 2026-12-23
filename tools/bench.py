"""Times the same moments on the Cardputer after a restart: bench.py [label]. Title, then standing where the pet woke up, turning the camera, walking on the spot in between."""
import sys, time, re, serial
P = '/dev/cu.usbmodem101'
def port():
    for _ in range(40):
        try: return serial.Serial(P, 115200, timeout=0.05)
        except Exception: time.sleep(0.25)
    sys.exit('no port')
s = port(); s.dtr = False; s.rts = True; time.sleep(0.15); s.rts = False; time.sleep(1.2)
try: s.read(9000)
except Exception: s = port()
def stats():
    for _ in range(6):
        s.reset_input_buffer(); s.write(b'T\n'); time.sleep(0.35); t = s.read(5000).decode(errors='replace')
        a = re.search(r'fps ([\d.]+) frame (\d+) update (\d+) audio (\d+) render (\d+) send (\d+) us, tris (\d+), stack free (\d+)', t); b = re.search(r'draw us: sky (\d+) clouds (\d+) land (\d+) scenery (\d+) creatures (\d+) sparkles (\d+) hud (\d+) fade (\d+), helper paints (\d+)', t)
        if a and b: return a.groups(), b.groups()
    sys.exit('no answer:\n' + t[-1500:])
def key(bits, ms): s.write(b'K %x %d\n' % (bits, ms)); time.sleep(ms / 1000 + 0.08)
rows = []
def note(name):
    a, b = stats(); rows.append(int(a[1])); print(f'{name:<9} fps {a[0]:>5} frame {a[1]:>6} update {a[2]:>5} render {a[4]:>6} | land {b[2]:>6} scenery {b[3]:>6} creatures {b[4]:>6} hud {b[6]:>5} helper {b[8]:>6} | tris {a[6]:>5} stack {a[7]}')
if len(sys.argv) > 2 and sys.argv[1] == 'fetch':
    # Standing still, one setting after another: 'code data' in hex.
    time.sleep(3); key(0x10, 120); time.sleep(6); note('off')
    for x in sys.argv[2:]: s.write(b'X ' + x.encode() + b'\n'); time.sleep(4); note(x)
    s.write(b'X 0 0\n'); time.sleep(4); note('off'); sys.exit()
print('==', *sys.argv[1:]); time.sleep(5); note('title'); key(0x10, 120); time.sleep(5); note('wake')
for n in range(5): key(0x200, 420); time.sleep(1.6); note(f'turn {n + 1}')
print(f'average frame {sum(rows[1:]) / len(rows[1:]) / 1000:.1f} ms = {1e6 * len(rows[1:]) / sum(rows[1:]):.1f} fps')
