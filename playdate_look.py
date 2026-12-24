"""How Lumkin could look on a Playdate: 400 by 240, black and white. Makes shots/playdate.png from shots/pd1..4.png."""
from PIL import Image, ImageFilter, ImageOps
B8 = [[0,32,8,40,2,34,10,42],[48,16,56,24,50,18,58,26],[12,44,4,36,14,46,6,38],[60,28,52,20,62,30,54,22],[3,35,11,43,1,33,9,41],[51,19,59,27,49,17,57,25],[15,47,7,39,13,45,5,37],[63,31,55,23,61,29,53,21]]
def look(p, strong):
    im = Image.open(p).convert('RGB').resize((400, 225), Image.LANCZOS)
    g = ImageOps.autocontrast(im.convert('L'), cutoff=1)
    if strong:                                   # clearer shapes: lift local contrast, then draw dark edges
        g = g.filter(ImageFilter.UnsharpMask(12, 90, 0)); g = g.point(lambda v: max(0, min(255, int((v / 255) ** 0.85 * 285 - 12))))
        s = im.convert('L').filter(ImageFilter.GaussianBlur(0.8)).filter(ImageFilter.FIND_EDGES).point(lambda v: 255 if v > 44 else 0)
    o = Image.new('L', (400, 240), 0); a, b = g.load(), o.load()
    e = s.load() if strong else None
    for y in range(225):
        for x in range(400):
            t = (B8[y & 7][x & 7] + 0.5) * 4
            b[x, y + 15] = 0 if e and 1 < x < 398 and 1 < y < 223 and e[x, y] else 255 if a[x, y] > t else 0
    return o
out = Image.new('L', (400 * 3 + 20, 240 * 2 + 10), 128)
for i, (n, s) in enumerate([(1, 0), (2, 0), (3, 0), (1, 1), (2, 1), (3, 1)]):
    out.paste(look(f'shots/pd{n}.png', s), ((i % 3) * 410, (i // 3) * 250))
out.save('shots/playdate.png')
