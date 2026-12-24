"""Saves what the Playdate shows: playdate-shot.py out.png"""
import os as _o, sys as _s
if _o.path.exists(__import__("os").path.expanduser("~")+"/github/cardputer/wip/QUIET"): _s.exit("QUIET: quiet hours, leave the Playdate alone")
import glob, os, select, sys, termios, time
from PIL import Image
f = os.open(glob.glob('/dev/cu.usbmodemPDU*')[0], os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK); a = termios.tcgetattr(f)
a[0] = a[1] = a[3] = 0; a[2] = termios.CS8 | termios.CREAD | termios.CLOCAL; termios.tcsetattr(f, termios.TCSANOW, a)
os.write(f, b'\nscreen\n'); end = time.time() + 5; b = b''
while time.time() < end and len(b.partition(b'~screen:\n')[2]) < 12000:
    if select.select([f], [], [], 0.2)[0]:
        try: b += os.read(f, 8192)
        except BlockingIOError: time.sleep(0.02)
        except OSError: print('(went away)'); break
d = b.partition(b'~screen:\n')[2][:12000]
if len(d) == 12000: Image.frombytes('1', (400, 240), d).save(sys.argv[1]); print('saved', sys.argv[1])
else: print('no picture:', len(b), 'bytes', b[:200])
