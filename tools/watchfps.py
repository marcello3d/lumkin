"""Samples the running game's timing once a second without touching it: watchfps.py seconds"""
import serial, sys, time, re
s = serial.Serial('/dev/cu.usbmodem101', 115200, timeout=0.05); R = []; end = time.time() + float(sys.argv[1])
while time.time() < end:
    s.reset_input_buffer(); s.write(b'T\n'); time.sleep(0.9); t = s.read(4096).decode(errors='replace')
    a = re.search(r'frame (\d+) update (\d+) audio (\d+) render (\d+) send (\d+) us, tris (\d+)', t); b = re.search(r'sky (\d+) clouds (\d+) land (\d+) scenery (\d+) creatures (\d+) sparkles (\d+) hud (\d+) fade (\d+), helper paints (\d+), planner paints (\d+) waits (\d+)', t)
    if a and b: R.append(tuple(map(int, a.groups())) + tuple(map(int, b.groups())))
N = 'frame update audio render send tris sky clouds land scenery creatures sparkles hud fade helper planner waits'.split(); R.sort()
print(len(R), 'samples;', sum(r[0] > 37000 for r in R), 'below 27 fps;', sum(r[0] > 33400 for r in R), 'below 30 fps')
q = max(1, len(R) // 4)
print(f'{"":10}{"fastest quarter":>17}{"slowest quarter":>17}{"worst":>9}')
for i, n in enumerate(N): print(f'{n:10}{sum(r[i] for r in R[:q]) // q:17}{sum(r[i] for r in R[-q:]) // q:17}{R[-1][i]:9}')
