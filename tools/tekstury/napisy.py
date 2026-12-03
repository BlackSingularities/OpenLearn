# Panel górny: podpisy bloków i przycisków na licu oraz tabela przycisków dla programu.
#
# Otwory przycisków są wykrywane na licu z arkusza paneli (ciemne kwadraty i koła), dzielone na bloki
# i rzędy, a nazwy dostają z tabeli BLOCKS (rząd po rzędzie, od lewej). Wynik:
#   – podpisy (nazwy bloków i przycisków) namalowane na licu przed zmniejszeniem do atlasu,
#   – src/model/ovh_keys.rs – położenia przycisków na licu (ułamki szerokości i długości), rodzaj,
#     grupa zapalana w scenariuszu i świecąca legenda,
#   – kafelki legend (ON, AVAIL, FIRE, ALIGN) do atlasu naklejek.
#
# Góra obrazu to tył panelu (patrzący w górę pilot ma tam górę widoku), dół – strona szyb. Bloki ułożone jak
# w A350 (RESET w tylnych narożnikach, za nimi tlen i APU, FIRE, HYD, FUEL, ELEC, AIR, z przodu ANTI ICE,
# EXT LT i SIGNS; po bokach ADIRS, F/CTL, CVR, CARGO, VENT i WIPER); nazwy łatwo poprawić w tabeli.
# Składnia nazwy: "NAZWA" albo "NAZWA|grupa|LEGENDA"; "\n" łamie podpis; "~" – drugi przycisk pary pod jednym
# podpisem (przejmuje grupę i legendę poprzedniego); None – bez podpisu.

import os

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage as nd

W, H = 2064, 2916  # lico panelu górnego w arkuszu 4096 × 4096

# bloki: (x0, y0, x1, y1) w pikselach lica, tytuł, rzędy nazw
BLOCKS = {
    'L0': ((0, 0, 485, 690), 'RESET', []),
    'R0': ((1555, 0, 2064, 690), 'RESET', []),
    'L1': ((0, 690, 485, 1420), 'ADIRS', [
        ['ADR 1', 'ADR 3', 'ADR 2', 'AOA'],
        ['IR 1|4|ALIGN', 'IR 3|4|ALIGN', 'IR 2|4|ALIGN', 'DATA'],
        ['NAV 1', 'NAV 2'],
        ['TEST'],
        ['IR 1', 'IR 2'],
        ['IR 3'],
        ['HDG', 'TRK'],
        ['ON BAT'],
    ]),
    'L2': ((0, 1420, 485, 2916), 'F/CTL · EMER ELEC', [
        ['PRIM 1', 'PRIM 2', 'PRIM 3', 'SEC 1'],
        ['SEC 2', 'SEC 3'],
        ['ELT'],
        ['EMER\nGEN'],
        ['RAT\nMAN ON', 'GEN 1\nLINE'],
        ['CREW\nOXY'],
        ['CALLS'],
        ['WIPER'],
    ]),
    'C0': ((495, 0, 1545, 455), 'OXYGEN · ELEC · ENG · APU', [
        ['CREW\nSUPPLY', 'MASK\nMAN', 'BAT 1|0|ON', 'BAT 2|0|ON', '~', 'BAT'],
        ['MAN\nSTART 1', '~', 'MAN\nSTART 2', 'APU\nMASTER|2|ON', 'APU\nSTART|2|AVAIL', 'FUEL\nMODE', 'REFUEL', 'DOOR', 'TOWING'],
    ]),
    'C1': ((495, 455, 1545, 1160), 'FIRE', [
        ['ENG 1|7|FIRE', 'ENG 2|7|FIRE'],
        ['APU|7|FIRE'],
        ['TEST', 'AGENT 1', 'APU\nAGENT', 'AGENT 2', 'TEST'],
    ]),
    'C2': ((495, 1160, 1545, 1700), 'HYD · FUEL', [
        ['GREEN 1', '~', 'YELLOW 1', '~', 'GREEN 2', '~', 'ELEC\nPUMP'],
        ['PTU'],
        ['YELLOW 2'],
        ['L PUMPS|3|ON', '~', 'CTR L|3|ON', 'CTR R|3|ON', 'R PUMPS|3|ON', '~'],
        ['L XFEED', 'APU FEED', 'R XFEED'],
    ]),
    'C3': ((495, 1700, 1545, 2410), 'ELEC · AIR', [
        ['GEN 1A', 'GEN 1B', 'BUS TIE', 'AC ESS', 'APU GEN', 'EXT A|1|ON', '~', 'EXT B|1|ON', '~'],
        ['GALLEY'],
        ['IDG 1', '~', 'DC TIE', '~', 'COMMERCIAL', '~', 'IDG 2', '~'],
        ['PACK 1', 'PACK 2', 'PACK\nFLOW'],
        ['ENG 1\nBLEED', 'CKPT\nTEMP', 'X BLEED', 'CABIN\nTEMP', 'ENG 2\nBLEED'],
        ['HOT AIR 1', 'HOT AIR 2'],
        ['APU\nBLEED', 'TEMP', 'ECON\nFLOW'],
        ['CAB FANS', 'RAM AIR', 'RECIRC 1', 'RECIRC 2'],
    ]),
    'C4': ((495, 2410, 1545, 2916), 'ANTI ICE · EXT LT · SIGNS', [
        ['WING', 'PRESS'],
        ['STROBE', 'BEACON|5|ON', '~', 'NAV|5|ON', 'SEAT\nBELTS|6|ON', 'NO\nSMOKING|6|ON'],
        ['EMER\nEXIT LT'],
        ['DOME'],
    ]),
    'R1': ((1555, 690, 2064, 1420), 'CVR · F/CTL', [
        [None],
        ['CVR\nERASE', 'CVR\nTEST', 'GND\nCTL'],
        ['PRIM 3', 'SEC 3', 'RUD\nTRIM', 'PITCH\nTRIM'],
        ['CIDS 1', 'CIDS 2'],
        ['EVAC\nCMD', '~', 'EVAC\nHORN', '~'],
    ]),
    'R2': ((1555, 1420, 2064, 2916), 'CARGO · VENT', [
        ['FWD\nISOL', 'AFT\nISOL', 'BULK\nISOL'],
        ['HOT\nAIR', 'BLOWER', 'EXTRACT'],
        ['DISCH\nFWD', 'DISCH\nAFT'],
        ['TEST', 'AVNCS', 'CAB\nFANS'],
        ['FWD\nTEMP', 'AFT\nTEMP'],
        ['SMOKE\nFWD', 'SMOKE\nAFT'],
        ['VENT', '~', 'OVRD'],
        ['WIPER'],
    ]),
}

# świecące legendy: (nazwa, kolor napisu)
LEGENDS = [('ON', (90, 200, 255)), ('AVAIL', (70, 230, 110)), ('FIRE', (255, 60, 50)), ('ALIGN', (245, 245, 245))]
KINDS = {'sq': 0, 'knob': 1, 'sw': 2, 'win': 3}


def font(size, bold=True):
    import matplotlib
    d = os.path.join(os.path.dirname(matplotlib.__file__), 'mpl-data', 'fonts', 'ttf')
    return ImageFont.truetype(os.path.join(d, 'DejaVuSans-Bold.ttf' if bold else 'DejaVuSans.ttf'), size)


def detect(lum):
    """Otwory na licu: (x0, y0, x1, y1, rodzaj) – kwadratowe przyciski, pokrętła, przełączniki, okienka."""
    dark = nd.binary_opening(lum < 70, iterations=2)
    lab, _ = nd.label(dark)
    items = []
    for i, sl in enumerate(nd.find_objects(lab)):
        y0, y1, x0, x1 = sl[0].start, sl[0].stop, sl[1].start, sl[1].stop
        w, h = x1 - x0, y1 - y0
        if w < 22 or h < 22 or w > 260 or h > 200:
            continue
        fill = (lab[sl] == i + 1).sum() / (w * h)
        if fill > 0.7 and w / h > 1.6:
            # dwa przyciski stykające się bokami
            items += [(x0, y0, x0 + w // 2, y1, 'sq'), (x0 + w // 2, y0, x1, y1, 'sq')]
        elif fill > 0.85:
            items.append((x0, y0, x1, y1, 'win' if w > 90 else 'sq'))
        elif fill > 0.7 and w >= 45:
            # duże koła przy dolnych narożnikach to śruby mocowania
            if w > 70 and (y0 + y1) / 2 > 2780:
                continue
            items.append((x0, y0, x1, y1, 'knob' if w > 70 else 'sw'))
    # pokrętło IR 1 zlewa się z sąsiednią kropką
    items.append((80, 1109, 169, 1198, 'knob'))
    return items


def layout(items):
    """Przyciski z nazwami: lista (x0, y0, x1, y1, rodzaj, nazwa, grupa, legenda, podpis_x0, podpis_x1)."""
    out, titles = [], []
    for key, ((a, b, c, d), title, names) in BLOCKS.items():
        its = sorted((i for i in items if a <= (i[0] + i[2]) / 2 < c and b <= (i[1] + i[3]) / 2 < d), key=lambda i: (i[1] + i[3]) / 2)
        rows = []
        for i in its:
            cy = (i[1] + i[3]) / 2
            if rows and abs(cy - rows[-1][0]) < 30:
                rows[-1][1].append(i)
            else:
                rows.append([cy, [i]])
        rows = [sorted(r, key=lambda i: i[0]) for _, r in rows]
        assert [len(r) for r in rows] == [len(n) for n in names], f'{key}: rzędy {[len(r) for r in rows]}, nazwy {[len(n) for n in names]}'
        titles.append((a, b, c, d, title))
        for r, nr in zip(rows, names):
            prev = None
            for i, n in zip(r, nr):
                # okienko bez nazwy zostaje z tekstury; z nazwą – uchwyt gaszenia pożaru
                if i[4] == 'win' and not n:
                    continue
                if n == '~':
                    prev[9] = i[2]
                    rec = [*i, None, prev[6], prev[7], i[0], i[2]]
                else:
                    name, g, leg = ((n or '').split('|') + ['', ''])[:3]
                    rec = [*i, name or None, int(g) if g else 255, leg or None, i[0], i[2]]
                    prev = rec
                out.append(rec)
    return out, titles


def paint(img):
    """Maluje podpisy na licu (RGB, W × H) i zwraca listę przycisków."""
    lum = np.asarray(img.convert('L')).astype(float)
    keys, titles = layout(detect(lum))
    d = ImageDraw.Draw(img)
    ink = (236, 240, 244)
    fk = font(17)
    for a, b, c, _, t in titles:
        # tytuł bloku na górnej krawędzi, w ramce z kreskami po bokach
        ft = font(30 if c - a > 600 else 24)
        tw = d.textlength(t, font=ft)
        cx, y = (a + c) / 2, b + (14 if c - a > 600 else 6)
        d.text((cx - tw / 2, y), t, font=ft, fill=ink)
        for s in (-1, 1):
            x0 = cx + s * (tw / 2 + 12)
            x1 = cx + s * min(tw / 2 + 70, (c - a) / 2 - 30)
            if s * (x1 - x0) > 8:
                d.line([(x0, y + ft.size * 0.58), (x1, y + ft.size * 0.58)], fill=ink, width=3)
    for k in keys:
        x0, y0, x1, y1, kind, name = k[:6]
        if not name:
            continue
        lines = name.split('\n')
        cx = (k[8] + k[9]) / 2
        lh = 19
        top = y0 - 8 - lh * len(lines)
        if kind == 'knob':
            top = y0 - 10 - lh * len(lines)
        for j, line in enumerate(lines):
            tw = d.textlength(line, font=fk)
            d.text((cx - tw / 2, top + j * lh), line, font=fk, fill=ink)
    return keys


def legend_tiles():
    """Kafelki świecących legend (RGBA, 120 × 48), w kolejności LEGENDS."""
    tiles = []
    f = font(34)
    for txt, col in LEGENDS:
        t = Image.new('RGBA', (120, 48), (0, 0, 0, 0))
        d = ImageDraw.Draw(t)
        tw = d.textlength(txt, font=f)
        d.text(((120 - tw) / 2, 4), txt, font=f, fill=col + (255,))
        tiles.append(t)
    return tiles


def write_rust(keys, path):
    legs = [n for n, _ in LEGENDS]
    with open(path, 'w', encoding='utf-8', newline='\n') as f:
        f.write('//! Przyciski panelu górnego – wygenerowane przez tools/tekstury/napisy.py (nie edytować ręcznie).\n')
        f.write('//! Położenie i wymiary jako ułamki lica (u – w poprzek od lewej, v – wzdłuż od tyłu ku szybom), rodzaj\n')
        f.write('//! (0 – przycisk, 1 – pokrętło, 2 – przełącznik, 3 – uchwyt gaszenia pożaru), grupa zapalana w scenariuszu (255 – żadna) i legenda.\n\n')
        f.write('pub struct Key {\n    pub u: f32,\n    pub v: f32,\n    pub w: f32,\n    pub h: f32,\n    pub kind: u8,\n    pub group: u8,\n    pub legend: u8,\n}\n\n')
        f.write(f'pub const KEYS: [Key; {len(keys)}] = [\n')
        for k in keys:
            x0, y0, x1, y1, kind = k[:5]
            g, leg = k[6], k[7]
            f.write(f'    Key {{ u: {(x0 + x1) / 2 / W:.5f}, v: {(y0 + y1) / 2 / H:.5f}, w: {(x1 - x0) / W:.5f}, h: {(y1 - y0) / H:.5f}, kind: {KINDS[kind]}, group: {g}, legend: {legs.index(leg) if leg else 255} }},\n')
        f.write('];\n')
