"""Presses K on the Cardputer and reads what it says and shows: savekey.py out.png. Needs a pet."""
import serial, subprocess, sys, time
P='/dev/cu.usbmodem101'; out=b''
s=serial.Serial(P,115200,timeout=0.05)
def go(b,t):
    global out
    s.write(b); end=time.time()+t
    while time.time()<end: out+=s.read(4096)
go(b'K 10 120\n',6); n=len(out); go(b'C k\n',0.9); s.close()
subprocess.run([sys.executable,'tools/remote.py','shot:'+sys.argv[1],'stats'])
print([l for l in out[n:].decode(errors='replace').split('\n') if 'saved' in l or 'PANIC' in l] or out[n:][-300:])
