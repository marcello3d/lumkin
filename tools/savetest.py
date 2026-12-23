"""Makes the game save and waits for its own report: needs the game running past the title."""
import serial, time, re
s = serial.Serial('/dev/cu.usbmodem101', 115200, timeout=0.05); out = b''
def go(b, t):
    global out
    s.write(b); end = time.time() + t
    while time.time() < end: out += s.read(4096)
go(b'K 10 120\n', 6)
for k in range(4):
    go(b'C -\n', 1); go(b'K 1 700\n', 1); go(b'K 20 120\n', 11)
    if out.count(b'saved:') >= 2: break
print([l for l in out.decode(errors='replace').split('\n') if 'saved' in l or 'PANIC' in l] or out[-300:])
