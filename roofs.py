"""Pictures of each house from eight sides: roofs.py out-prefix binary. Makes shots/<prefix>0..2.png sheets."""
import subprocess, sys, math, os
pre, exe = sys.argv[1:3]; H = [(-9.2, -0.5), (1.5, -7.7), (0., 0.)]; ps = []
for k, (x, z) in enumerate(H):
    for j in range(8):
        a = j * math.pi / 4; r = [3.0, 5.2][j % 2]
        s = f"set:3,31,0,0.3,{x + r * math.sin(a):.2f},{z + r * math.cos(a):.2f} wait:0.3 ]:{0.01 + (j * 0.357 + (k * 0.12 if j % 2 else 1.42)) % 2.85:.2f} wait:0.5 shot:{pre}{k}{j}"
        ps.append(subprocess.Popen([exe, 'shots', 'shots', s], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
for p in ps: p.wait()
for k in range(3): subprocess.run([sys.executable, 'sheet.py', f'shots/{pre}{k}.png'] + [f'{pre}{k}{j}' for j in range(8)])
