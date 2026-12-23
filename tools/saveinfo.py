"""Shows what is in a copy of the Cardputer's save area: saveinfo.py file.bin"""
import sys, struct, zlib
d = open(sys.argv[1], 'rb').read()
for k in (0, 1):
    s = d[k * 4096:k * 4096 + 108]; magic, n = struct.unpack_from('<II', s); b = s[8:72]; ok = magic == 0x4C4D4B31 and zlib.crc32(s[:72]) == struct.unpack_from('<I', s, 72)[0]
    if not ok: print('slot', k, 'empty or damaged'); continue
    f = struct.unpack_from('<5f', b, 20); x, z = struct.unpack_from('<hh', b, 51)
    print(f"slot {k} save #{n}: {b[4:12].decode('ascii', 'replace').strip()} stage {b[12] & 3}, bells {b[17]}, moonseeds {bin(b[14] & 127).count('1')}/7, songs {bin(b[13] & 31).count('1')}/5, coins {b[47] & 7}/6, curios {b[44] & 15}/8, sparks {bin(struct.unpack_from('<I', b, 40)[0] & 0xfffff).count('1')}/20, favours {b[45] & 7}/7, food {f[0]:.2f} joy {f[1]:.2f} rest {f[2]:.2f}, at ({x / 100:.1f}, {z / 100:.1f}), lamp {'lit' if b[15] & 4 else 'dark'}")
    q = s[76:108]; h = 0x811C9DC5  # what has been bought, with its own checksum; see shop::Goods::pack
    for x in q[:28]: h = (h ^ x) * 0x01000193 & 0xFFFFFFFF
    if len(q) < 32 or h != struct.unpack_from('<I', q, 28)[0] or q[0] != 1: print('  nothing bought yet'); continue
    on = lambda n: bin(n).count('1')
    print(f"  bought: hats {on(q[1])}/5, wings and trails {on(q[2])}/5, for the house {on(q[3])}/6; paid: fountain {q[10] * 10}, lanterns {q[11] * 10}, swing {q[12] * 10}")
