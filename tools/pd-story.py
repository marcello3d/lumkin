"""Puts pictures of story lines on sheets: pd-story.py WORD... makes shots/lines-N.png from those whose names hold one of the words (none: every one)."""
import glob, sys
from PIL import Image
f = sorted(glob.glob('shots/story/*.pbm')); w = sys.argv[1:]; f = [p for p in f if not w or any(x in p for x in w)]; print(len(f), 'pictures')
for s in range(0, len(f), 12):
    o = Image.new('L', (1616, 732), 128)
    for i, p in enumerate(f[s:s + 12]): o.paste(Image.open(p).convert('L'), (i % 4 * 404, i // 4 * 244))
    o.save(f'shots/lines-{s // 12}.png')
