"""Sends one line to the Playdate and prints the answer: playdate-ask.py "version" [seconds] [stop at this text]"""
import os as _o, sys as _s
if _o.path.exists(__import__("os").path.expanduser("~")+"/github/cardputer/wip/QUIET"): _s.exit("QUIET: quiet hours, leave the Playdate alone")
import glob, os, select, sys, termios, time
f = os.open(glob.glob('/dev/cu.usbmodemPDU*')[0], os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK); a = termios.tcgetattr(f)
a[0] = a[1] = a[3] = 0; a[2] = termios.CS8 | termios.CREAD | termios.CLOCAL; termios.tcsetattr(f, termios.TCSANOW, a)
os.write(f, b'\n' + sys.argv[1].encode() + b'\n'); end = time.time() + float(sys.argv[2] if len(sys.argv) > 2 else 2); b = b''; stop = sys.argv[3].encode() if len(sys.argv) > 3 else None
while time.time() < end and not (stop and stop in b):
    if select.select([f], [], [], 0.2)[0]:
        try: b += os.read(f, 4096)
        except BlockingIOError: time.sleep(0.05)
        except OSError: print('(went away)'); break
print(b.decode(errors='replace') or '(no answer)')
