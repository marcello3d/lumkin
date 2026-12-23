"""Drive Lumkin on the Cardputer over USB. Needs pyserial.
Steps: key:NAMES:MS  type:TEXT  enter  wait:SECONDS  stats  shot:FILE.png  notes:asdf
NAMES are joined with + from up down left right jump act menu back camleft camright shake."""
import sys, time, struct, zlib, serial
BITS = dict(up=1, down=2, left=4, right=8, jump=0x10, act=0x20, menu=0x40, back=0x80, camleft=0x100, camright=0x200, shake=0x400)
PORT = '/dev/cu.usbmodem101'

def png(path, fb, sc=3):
    rows = b''
    for y in range(135):
        r = b'\0' + b''.join(bytes(((p >> 11) * 255 // 31, (p >> 5 & 63) * 255 // 63, (p & 31) * 255 // 31)) * sc
                             for p in struct.unpack_from('<240H', fb, y * 480))
        rows += r * sc
    c = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
    open(path, 'wb').write(b'\x89PNG\r\n\x1a\n' + c(b'IHDR', struct.pack('>IIBBBBB', 240 * sc, 135 * sc, 8, 2, 0, 0, 0)) + c(b'IDAT', zlib.compress(rows)) + c(b'IEND', b''))

def shot(s, path):
    for _ in range(3):
        s.reset_input_buffer(); s.write(b'S\n'); buf = b''; end = time.time() + 4
        while time.time() < end:
            buf += s.read(8192); i = buf.find(b'SHOT 64800\n')
            if i >= 0 and len(buf) >= i + 11 + 64804:
                d = buf[i + 11:i + 11 + 64804]
                if zlib.crc32(d[:64800]) == struct.unpack('<I', d[64800:])[0]:
                    png(path, d[:64800]); print('saved', path); return
                break
    sys.exit('no valid screenshot received')

def main():
    s = serial.Serial(PORT, 115200, timeout=0.05)
    for a in sys.argv[1:]:
        k, _, v = a.partition(':')
        if k == 'wait': 
            end = time.time() + float(v); out = b''
            while time.time() < end: out += s.read(4096)
            if out.strip(): print(out.decode(errors='replace').strip())
        elif k == 'key':
            n, ms = v.split(':'); s.write(b'K %x %d\n' % (sum(BITS[x] for x in n.split('+')), int(ms))); time.sleep(int(ms) / 1000 + 0.08)
        elif k == 'notes':
            for c in v: s.write(b'K %x 120\n' % (1 << 16 + 'asdfg'.index(c))); time.sleep(0.24)
        elif k == 'type':
            for c in v: s.write(b'C ' + c.encode() + b'\n'); time.sleep(0.08)
        elif k == 'enter': s.write(b'C \r\n'); time.sleep(0.08)
        elif k == 'stats': 
            s.reset_input_buffer(); s.write(b'T\n'); time.sleep(0.4); print(s.read(4096).decode(errors='replace').strip())
        elif k == 'shot': shot(s, v)
main()
