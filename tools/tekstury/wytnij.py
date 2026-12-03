# Wycina z tekstur kokpitu fragmenty używane w programie: faktury materiałów (kwadraty 1024 px) i naklejki
# (ułożone w jeden atlas 2048 × 512). Wynik (PNG) trafia do folderu podanego jako drugi argument,
# skąd pakuje go program z tools/tekstury (kompresja BC7 z mipmapami do assets/kokpit.tex).
#
#   python wytnij.py <folder z teksturami .dds> <folder wyjściowy>

import json
import os
import sys

from PIL import Image

SRC, OUT = sys.argv[1], sys.argv[2]
os.makedirs(OUT, exist_ok=True)


def load(name):
    return Image.open(os.path.join(SRC, name)).convert('RGBA')


# faktury: (plik wyjściowy, źródło, wycinek w ułamkach szerokości/wysokości)
MATS = [
    ('mat_0_jasny.png', 'A350_INT_SIDEPANELS_ALBD.PNG.dds', (0.020, 0.590, 0.272, 0.842)),
    ('mat_1_ciemny.png', 'A350_INT_UNDERGLARE_ALBD.PNG.DDS', (0.295, 0.710, 0.520, 0.935)),
]
means = []
for out, src, (x0, y0, x1, y1) in MATS:
    im = load(src)
    w, h = im.size
    c = im.crop((int(x0 * w), int(y0 * h), int(x1 * w), int(y1 * h))).convert('RGB').resize((1024, 1024), Image.LANCZOS)
    c.save(os.path.join(OUT, out))
    px = list(c.resize((1, 1), Image.BOX).getdata())[0]
    means.append(px)

# naklejki: (nazwa, wycinek w pikselach arkusza 2048 × 2048)
STICKERS = [
    ('OXYGEN_MASK', (16, 1820, 760, 1920)),
    ('FLASHLIGHT', (16, 874, 536, 938)),
    ('LG_PINS', (16, 1650, 410, 1716)),
    ('GLOVES', (966, 1650, 1260, 1716)),
    ('NO_SMOKING', (66, 1734, 510, 1796)),
    ('BREATHING_HOOD', (584, 1734, 1210, 1796)),
    ('CAUTION_FEET', (1406, 1130, 1724, 1314)),
    ('PULL_PEDALS', (940, 610, 1310, 800)),
    ('STOW_WITH_CARE', (744, 516, 1330, 592)),
    ('LIFE_VESTS', (586, 1328, 1098, 1422)),
    ('FIRE_EXTING', (1110, 1380, 1374, 1482)),
    ('EXIT', (1380, 1320, 1728, 1482)),
    ('LUMBAR', (1344, 4, 2040, 76)),
    ('MAX_LOAD', (490, 1220, 740, 1314)),
    ('NO_STOWAGE', (16, 1376, 410, 1432)),
]
sheet = load('A350_INT_STICKERSMAIN_ALBD.PNG.dds')
AW, AH, PAD = 2048, 512, 8
atlas = Image.new('RGBA', (AW, AH), (0, 0, 0, 0))
rects = {}
x = y = row = PAD
items = sorted(STICKERS, key=lambda s: -(s[1][3] - s[1][1]))
for name, (x0, y0, x1, y1) in items:
    w, h = x1 - x0, y1 - y0
    if x + w + PAD > AW:
        x, y = PAD, row
    atlas.paste(sheet.crop((x0, y0, x1, y1)), (x, y))
    rects[name] = [x / AW, y / AH, (x + w) / AW, (y + h) / AH]
    row = max(row, y + h + 2 * PAD)
    x += w + 2 * PAD
assert row <= AH, 'naklejki nie mieszczą się w atlasie'
atlas.save(os.path.join(OUT, 'naklejki.png'))
json.dump({'means': means, 'rects': rects}, open(os.path.join(OUT, 'opis.json'), 'w'), indent=1)
print(json.dumps({'means': means, 'rects': rects}, indent=1))
