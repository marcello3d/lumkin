"""Restarts the Cardputer and prints what it says: listen.py SECONDS [norestart]"""
import sys, time, serial
s = serial.Serial('/dev/cu.usbmodem101', 115200, timeout=0.1)
if len(sys.argv) < 3: s.dtr = False; s.rts = True; time.sleep(0.15); s.rts = False
end = time.time() + float(sys.argv[1]); out = b''; asked = 0
while time.time() < end:
    try: out += s.read(4096)
    except Exception as e:
        print('port:', e); time.sleep(0.5)
        try: s = serial.Serial('/dev/cu.usbmodem101', 115200, timeout=0.1)
        except Exception: pass
    if time.time() - asked > 3:
        asked = time.time()
        try: s.write(b'T\n')
        except Exception: pass
print(out.decode(errors='replace')[-5000:])
