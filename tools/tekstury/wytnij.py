# Wycina z tekstur kokpitu fragmenty używane w programie i zapisuje je w tools/tekstury/wycinki
# (wycinki są w repozytorium, więc plik tekstur da się przebudować bez źródeł):
#   mat_*.png     – faktury materiałów, kwadraty 1024 px (kładzione w programie rzutem z trzech osi),
#   naklejki.png  – atlas naklejek z przezroczystością, 2048 × 512,
#   panele.png    – atlas lic paneli (panel górny, pulpit, osłona, konsole boczne), 4096 × 4096,
#   nrm_*.png     – mapy normalnych (R, G) do faktur o tym samym numerze i do atlasu paneli (nrm_panele.png);
#                   faktura bez mapy jest płaska,
#   opis.json     – średnie kolory faktur i prostokąty naklejek oraz paneli w atlasach.
# Potem program z tools/tekstury pakuje je do assets/kokpit.tex (BC7 z mipmapami).
#
#   python wytnij.py [folder z teksturami] [folder wycinków]
#
# Każdy pakiet tekstur jest wycinany tylko wtedy, gdy jego pliki są w folderze źródłowym – inaczej zostają
# wycinki zapisane wcześniej.

import json
import os
import sys

from PIL import Image

import lica

SRC = sys.argv[1] if len(sys.argv) > 1 else ''
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(os.path.dirname(os.path.abspath(__file__)), 'wycinki')
os.makedirs(OUT, exist_ok=True)


def have(name):
    return os.path.exists(os.path.join(SRC, name))


def load(name):
    return Image.open(os.path.join(SRC, name)).convert('RGBA')


def mat(out, im, box, frac=False, nrm=None):
    w, h = im.size
    if frac:
        box = (int(box[0] * w), int(box[1] * h), int(box[2] * w), int(box[3] * h))
    im.crop(box).convert('RGB').resize((1024, 1024), Image.LANCZOS).save(os.path.join(OUT, out))
    if nrm is not None:
        rg(nrm.crop(box).resize((1024, 1024), Image.LANCZOS)).save(os.path.join(OUT, 'nrm_' + out[4:]))


def rg(im):
    # mapa normalnych: tylko R i G (składowa Z odtwarzana w programie)
    r, g = im.convert('RGB').split()[:2]
    return Image.merge('RGB', (r, g, Image.new('L', im.size, 0)))


# ---- pakiet 1: lakier paneli, ciemna osłona, naklejki z napisami
if have('A350_INT_SIDEPANELS_ALBD.PNG.dds'):
    mat('mat_0_jasny.png', load('A350_INT_SIDEPANELS_ALBD.PNG.dds'), (0.020, 0.590, 0.272, 0.842), True)
    mat('mat_1_ciemny.png', load('A350_INT_UNDERGLARE_ALBD.PNG.DDS'), (0.295, 0.710, 0.520, 0.935), True)

# naklejki pakietu 1: (nazwa, wycinek w pikselach arkusza 2048 × 2048)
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
AW, AH, PAD = 2048, 512, 8
base_png = os.path.join(OUT, 'naklejki_baza.png')
base_json = os.path.join(OUT, 'opis_baza.json')
if have('A350_INT_STICKERSMAIN_ALBD.PNG.dds'):
    sheet = load('A350_INT_STICKERSMAIN_ALBD.PNG.dds')
    atlas = Image.new('RGBA', (AW, AH), (0, 0, 0, 0))
    rects = {}
    x = y = row = PAD
    for name, (x0, y0, x1, y1) in sorted(STICKERS, key=lambda s: -(s[1][3] - s[1][1])):
        w, h = x1 - x0, y1 - y0
        if x + w + PAD > AW:
            x, y = PAD, row
        atlas.paste(sheet.crop((x0, y0, x1, y1)), (x, y))
        rects[name] = [x / AW, y / AH, (x + w) / AW, (y + h) / AH]
        row = max(row, y + h + 2 * PAD)
        x += w + 2 * PAD
    assert row <= AH, 'naklejki nie mieszczą się w atlasie'
    atlas.save(base_png)
    json.dump({'rects': rects}, open(base_json, 'w'), indent=1)
if have('walls.png') or not os.path.exists(os.path.join(OUT, 'naklejki.png')):
    atlas = Image.open(base_png).convert('RGBA')
    rects = json.load(open(base_json))['rects']
else:
    atlas = Image.open(os.path.join(OUT, 'naklejki.png')).convert('RGBA')
    rects = json.load(open(os.path.join(OUT, 'opis.json')))['rects']

# ---- pakiet 2: tkanina foteli, wyściółka ścian, wykładzina, apteczka
panel_rects = {}
if have('walls.png'):
    walls = load('walls.png')
    wn = load('walls_NML.png') if have('walls_NML.png') else None
    mat('mat_2_tkanina.png', walls, (960, 1455, 1150, 1645), nrm=wn)
    mat('mat_3_sciana.png', walls, (3660, 540, 4020, 900), nrm=wn)
    mat('mat_4_wykladzina.png', walls, (2075, 3270, 2210, 3405), nrm=wn)
    # apteczka w wolnym miejscu pierwszego rzędu atlasu naklejek (po prawej od istniejących)
    aid = walls.crop((1752, 3953, 1829, 4015)).resize((150, 121), Image.LANCZOS)
    atlas.paste(aid, (1380, 8))
    rects['FIRST_AID'] = [1380 / AW, 8 / AH, 1530 / AW, 129 / AH]
# ---- atlas lic paneli (4096 × 4096): panel górny, pulpit i osłona rysowane od zera według zdjęć A350
# (panel_gorny.py, panele_pulpit.py), lica tylnych paneli, drążka, stolika i panelu przycisków konsoli – z zapisanych
# wycinków lico_*.png. Kolejność jak enum Panel w programie.
import panel_gorny
import panele_pulpit

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..')
PW = PH = 4096
outs = [Image.new('RGB', (PW, PH), (112, 134, 150)), Image.new('RGB', (PW, PH), (128, 128, 0))]
drawn = {}
img, nrm, keys = panel_gorny.draw()
drawn['OVERHEAD'] = (img, nrm, keys)
drawn['KCCU_L'] = panele_pulpit.kccu(False)
drawn['KCCU_R'] = panele_pulpit.kccu(True)
drawn['RMP'] = panele_pulpit.rmp()
drawn['REAR'] = panele_pulpit.rear()
drawn['REAR_R'] = panele_pulpit.rear(True)
drawn['CENTER'] = panele_pulpit.center()
for k in ['STICK', 'TABLE', 'SIDE_KEYS']:
    drawn[k] = (Image.open(os.path.join(OUT, f'lico_{k}.png')).convert('RGB'), Image.open(os.path.join(OUT, f'nrm_lico_{k}.png')).convert('RGB'), [])
drawn['ECP'] = panele_pulpit.ecp()
drawn['ENG'] = panele_pulpit.eng()
drawn['FCU'] = panele_pulpit.fcu()
drawn['EFIS'] = panele_pulpit.efis()
drawn['EFIS_R'] = panele_pulpit.efis(True)
ORDER = ['OVERHEAD', 'KCCU_L', 'KCCU_R', 'RMP', 'REAR', 'CENTER', 'STICK', 'TABLE', 'SIDE_KEYS', 'ECP', 'FCU', 'EFIS', 'ENG', 'EFIS_R', 'REAR_R']
ow, oh = drawn['OVERHEAD'][0].size
place = {'OVERHEAD': (0, 0)}
x0 = ow + 2 * PAD
x, y, row = x0, PAD, PAD
for name in sorted(ORDER[1:], key=lambda n: -drawn[n][0].size[1]):
    w, h = drawn[name][0].size
    if x + w + PAD > PW:
        x, y = x0, row
    place[name] = (x, y)
    row = max(row, y + h + 2 * PAD)
    x += w + 2 * PAD
assert row <= PH, 'lica nie mieszczą się w atlasie'
for name in ORDER:
    c, n, _ = drawn[name]
    px, py = place[name]
    outs[0].paste(c, (px, py))
    outs[1].paste(n, (px, py))
    w, h = c.size
    panel_rects[name] = [px / PW, py / PH, (px + w) / PW, (py + h) / PH]
outs[0].save(os.path.join(OUT, 'panele.png'))
outs[1].save(os.path.join(OUT, 'nrm_panele.png'))

# świecące legendy przycisków panelu górnego w wolnym miejscu atlasu naklejek, za apteczką
for j, (tile, (name, _)) in enumerate(zip(lica.legend_tiles(), lica.LEGENDS)):
    x, y = 1548 + (j % 3) * 136, 8 + (j // 3) * 64
    atlas.paste(tile, (x, y))
    rects['LEG_' + name] = [x / AW, y / AH, (x + 120) / AW, (y + 48) / AH]

# elementy 3D na licach (program: src/model/panel_keys.rs) i prostokąty lic (src/render/tex.rs)
lica.write_rust({k: drawn[k][2] for k in ['OVERHEAD', 'RMP', 'ECP', 'ENG', 'FCU', 'EFIS', 'EFIS_R', 'REAR', 'REAR_R', 'CENTER']}, os.path.join(ROOT, 'src', 'model', 'panel_keys.rs'))
tex_rs = os.path.join(ROOT, 'src', 'render', 'tex.rs')
t = open(tex_rs, encoding='utf-8').read()
import re
body = ''.join(f'    [{r[0]:.6f}, {r[1]:.6f}, {r[2]:.6f}, {r[3]:.6f}],\n' for r in (panel_rects[n] for n in ORDER))
t = re.sub(r'pub const PANEL_RECTS: \[\[f32; 4\]; \d+\] = \[\n.*?\];', lambda _: f'pub const PANEL_RECTS: [[f32; 4]; {len(ORDER)}] = [\n{body}];', t, flags=re.S)
open(tex_rs, 'w', encoding='utf-8', newline='\n').write(t)
atlas.save(os.path.join(OUT, 'naklejki.png'))

# średnie kolory faktur (sRGB) – do ustawienia kolorów materiałów w modelu
means = {}
for n in sorted(os.listdir(OUT)):
    if n.startswith('mat_') and n.endswith('.png'):
        means[n] = list(Image.open(os.path.join(OUT, n)).convert('RGB').resize((1, 1), Image.BOX).getpixel((0, 0)))
opis = {'means': means, 'rects': rects, 'panels': panel_rects}
json.dump(opis, open(os.path.join(OUT, 'opis.json'), 'w'), indent=1)
print(json.dumps(opis, indent=1))
