"""The website's one-file Cardputer download, for other installers: the start-up program, empty flash up to 64 KB, then the game."""
import os, struct; os.chdir(os.path.dirname(os.path.abspath(__file__)) + '/../site/files')
a, g = (open('lumkin-' + n + '.bin', 'rb').read() for n in ('start', 'cardputer-adv'))
room = 0; t = a[0x8000:]
for i in range(0, len(t), 32):
    if t[i:i+2] != b'\xaa\x50': break
    kind, _, at, size = struct.unpack('<BBII', t[i+2:i+12])
    if kind == 0 and at == 0x10000: room = size
assert len(g) <= room, f'the game is {len(g)} bytes and there is room for {room}'
open('lumkin-cardputer-adv-full.bin', 'wb').write(a + b'\xff' * (0x10000 - len(a)) + g); print('one-file download:', len(g), 'of', room, 'bytes used')
