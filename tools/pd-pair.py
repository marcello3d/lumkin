"""Puts scene pictures of two runs side by side, large: pd-pair.py NAME SCENE [NAME2, from the start if left out]."""
import sys
from PIL import Image
n, k = sys.argv[1], sys.argv[2]; b = f'shots/{sys.argv[3]}-{k}.pbm' if len(sys.argv) > 3 else __import__("os").path.expanduser("~")+f'/github/cardputer/wip/pdfast/base/shots/base-{k}.pbm'
o = Image.new('L', (1640, 480), 128)
for i, p in enumerate([b, f'shots/{n}-{k}.pbm']): o.paste(Image.open(p).convert('L').resize((800, 480), 0), (i * 840, 0))
o.save('shots/pair.png')
