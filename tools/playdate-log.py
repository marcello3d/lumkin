"""Prints what the game on the Playdate reports: playdate-log.py [seconds]. Needs nothing installed."""
import os as _o, sys as _s
if _o.path.exists(__import__("os").path.expanduser("~")+"/github/cardputer/wip/QUIET"): _s.exit("QUIET: quiet hours, leave the Playdate alone")
import glob, os, select, sys, termios, time
p = glob.glob('/dev/cu.usbmodemPDU*'); assert p, 'No Playdate found'
f = os.open(p[0], os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK); a = termios.tcgetattr(f)
a[0] = a[1] = a[3] = 0; a[2] = termios.CS8 | termios.CREAD | termios.CLOCAL; termios.tcsetattr(f, termios.TCSANOW, a)
end = time.time() + float(sys.argv[1] if len(sys.argv) > 1 else 10); b = b''
while time.time() < end:
    if not select.select([f], [], [], 0.2)[0]: continue
    try: b += os.read(f, 4096)
    except BlockingIOError: time.sleep(0.05)
    except OSError: print('(the Playdate went away)'); break
os.close(f); print(b.decode(errors='replace') or '(nothing reported)')
