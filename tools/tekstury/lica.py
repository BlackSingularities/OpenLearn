# Rysowanie lic paneli kokpitu A350 od zera: kolor, wysokość (do mapy normalnych) i lista elementów, które
# program stawia w 3D (przyciski, pokrętła, przełączniki, uchwyty gaszenia, okienka wyświetlaczy).
#
# Lico opisuje się w jednostkach własnych (np. pikselach zdjęcia wzorcowego); `s` – pikseli tekstury na jednostkę.
# Rysunek powstaje w podwójnej rozdzielczości i jest zmniejszany (wygładzone krawędzie).

import os

import numpy as np
from PIL import Image, ImageDraw, ImageFont

FONTS = 'C:/Windows/Fonts'

# kolory (sRGB)
PANEL = (112, 134, 150)      # niebieskoszary lakier paneli A350
GROOVE = (38, 46, 54)        # szczeliny między płytami
INK = (238, 241, 243)        # białe napisy
LINE = (214, 221, 226)       # cienkie ramki bloków
GREEN = (64, 205, 96)        # linie przepływu, napis GREEN
YELLOW = (236, 214, 70)
AMBER = (224, 140, 40)
CYAN = (70, 200, 240)
BEZEL = (172, 170, 164)      # obwódka przycisku
CAPFACE = (30, 27, 25)       # czarne lico przycisku
DIMAMB = (112, 80, 40)       # zgaszona legenda FAULT
DIMWHT = (118, 118, 116)     # zgaszona legenda OFF / ON
RED = (196, 38, 30)
KEY = (58, 63, 69)           # klawisze pulpitu (ciemnoszare)
KEYTXT = (236, 238, 240)

# rodzaje elementów 3D (jak w src/model/panel_keys.rs)
K_PB, K_KNOB, K_TOGGLE, K_FIRE, K_GUARD, K_DKNOB, K_WINDOW = 0, 1, 2, 3, 4, 5, 6
K_RESET = 12  # okrągły przycisk resetu / testu (stawiany w 3D tylko z nazwą)


def _font(name, px):
    for n in ([name] if isinstance(name, str) else name):
        p = os.path.join(FONTS, n)
        if os.path.exists(p):
            return ImageFont.truetype(p, max(4, int(round(px))))
    import matplotlib
    d = os.path.join(os.path.dirname(matplotlib.__file__), 'mpl-data', 'fonts', 'ttf')
    return ImageFont.truetype(os.path.join(d, 'DejaVuSans-Bold.ttf'), max(4, int(round(px))))


NARROW = ['ARIALNB.TTF']
REGULAR = ['arial.ttf']
BOLD = ['arialbd.ttf']


class Face:
    def __init__(self, wu, hu, s, bg=PANEL, ss=2, tf=None):
        self.wu, self.hu = wu, hu
        self.W, self.H = int(round(wu * s)), int(round(hu * s))
        self.k = s * ss
        self.ss = ss
        self.img = Image.new('RGB', (self.W * ss, self.H * ss), bg)
        self.hgt = Image.new('L', (self.W * ss, self.H * ss), 128)
        self.d = ImageDraw.Draw(self.img)
        self.h = ImageDraw.Draw(self.hgt)
        self.tf = tf or (lambda x, y: (x, y))
        self.keys = []
        self._fc = {}

    # ---- współrzędne
    def p(self, x, y):
        u, v = self.tf(x, y)
        return (u * self.k, v * self.k)

    def box(self, x0, y0, x1, y1):
        a, b = self.p(x0, y0), self.p(x1, y1)
        return [min(a[0], b[0]), min(a[1], b[1]), max(a[0], b[0]), max(a[1], b[1])]

    def cbox(self, x, y, w, h):
        cx, cy = self.p(x, y)
        return [cx - w * self.k / 2, cy - h * self.k / 2, cx + w * self.k / 2, cy + h * self.k / 2]

    def font(self, size, fam=NARROW):
        # size – wysokość wielkiej litery w jednostkach
        key = (round(size * self.k / 0.716), tuple(fam))
        if key not in self._fc:
            self._fc[key] = _font(fam, key[0])
        return self._fc[key]

    # ---- prymitywy (b – prostokąt w pikselach)
    def fill(self, b, col, h=None, r=0, outline=None, w=0):
        if r > 0:
            self.d.rounded_rectangle(b, r * self.k, fill=col, outline=outline, width=int(w * self.k) if outline else 0)
            if h is not None:
                self.h.rounded_rectangle(b, r * self.k, fill=h)
        else:
            self.d.rectangle(b, fill=col, outline=outline, width=int(w * self.k) if outline else 0)
            if h is not None:
                self.h.rectangle(b, fill=h)

    def disc(self, x, y, r, col, h=None, outline=None, w=0):
        cx, cy = self.p(x, y)
        b = [cx - r * self.k, cy - r * self.k, cx + r * self.k, cy + r * self.k]
        self.d.ellipse(b, fill=col, outline=outline, width=int(w * self.k) if outline else 0)
        if h is not None:
            self.h.ellipse(b, fill=h)

    def ring(self, x, y, r, col, w):
        cx, cy = self.p(x, y)
        self.d.ellipse([cx - r * self.k, cy - r * self.k, cx + r * self.k, cy + r * self.k], outline=col, width=max(1, int(w * self.k)))

    def line(self, pts, col=LINE, w=0.45, h=None):
        q = [self.p(*a) for a in pts]
        self.d.line(q, fill=col, width=max(1, int(round(w * self.k))), joint='curve')
        if h is not None:
            self.h.line(q, fill=h, width=max(1, int(round(w * self.k))))

    def poly(self, pts, col, h=None):
        q = [self.p(*a) for a in pts]
        self.d.polygon(q, fill=col)
        if h is not None:
            self.h.polygon(q, fill=h)

    def text(self, x, y, s, size=2.2, col=INK, fam=NARROW, anchor='mm', lh=1.32):
        if s is None or s == '':
            return
        f = self.font(size, fam)
        lines = s.split('\n')
        cx, cy = self.p(x, y)
        step = size * lh * self.k
        y0 = cy - step * (len(lines) - 1) / 2
        for i, ln in enumerate(lines):
            self.d.text((cx, y0 + i * step), ln, font=f, fill=col, anchor=anchor)

    def textw(self, s, size, fam=NARROW):
        return self.d.textlength(s, font=self.font(size, fam)) / self.k

    def vtext(self, x, y, s, size=3.0, col=INK, gap=1.45):
        # napis pionowy: litery jedna pod drugą, środek w (x, y)
        n = len(s)
        for i, ch in enumerate(s):
            self.text(x, y + (i - (n - 1) / 2) * size * gap, ch, size, col)

    def title(self, x, y, s, size=2.6, col=INK, wl=0, gap=1.2):
        # tytuł bloku, z kreskami po bokach o długości wl
        self.text(x, y, s, size, col)
        if wl > 0:
            tw = self.textw(s, size) / 2 + gap
            self.line([(x - tw - wl, y), (x - tw, y)], col, 0.4)
            self.line([(x + tw, y), (x + tw + wl, y)], col, 0.4)

    def key(self, x, y, w, h, kind, group=255, legend=255, tag=''):
        u, v = self.tf(x, y)
        self.keys.append(dict(u=u / self.wu, v=v / self.hu, w=w / self.wu, h=h / self.hu, kind=kind, group=group, legend=legend, tag=tag))

    # ---- elementy paneli
    def screw(self, x, y, r=2.2):
        self.disc(x, y, r, (64, 76, 86), 90)
        self.disc(x, y, r * 0.72, (122, 136, 146), 150)
        cx, cy = self.p(x, y)
        a = r * 0.55 * self.k
        self.d.line([(cx - a, cy + a * 0.4), (cx + a, cy - a * 0.4)], fill=(40, 46, 52), width=max(1, int(0.35 * self.k)))

    def plate(self, x0, y0, x1, y1, screws=True, col=PANEL, inset=0.55):
        b = self.box(x0, y0, x1, y1)
        g = inset * self.k
        self.d.rectangle(b, fill=GROOVE)
        self.h.rectangle(b, fill=40)
        bb = [b[0] + g, b[1] + g, b[2] - g, b[3] - g]
        self.d.rectangle(bb, fill=col)
        self.h.rectangle(bb, fill=128)
        # delikatna fazka: jaśniejsza krawędź od góry i z lewej, ciemniejsza od dołu i z prawej
        lw = max(1, int(0.3 * self.k))
        hi = tuple(min(255, c + 16) for c in col)
        lo = tuple(max(0, c - 18) for c in col)
        self.d.line([(bb[0], bb[3]), (bb[0], bb[1]), (bb[2], bb[1])], fill=hi, width=lw)
        self.d.line([(bb[0], bb[3]), (bb[2], bb[3]), (bb[2], bb[1])], fill=lo, width=lw)
        if screws:
            u0, v0 = self.tf(x0, y0)
            u1, v1 = self.tf(x1, y1)
            m = 3.2
            for (u, v) in [(u0 + m, v0 + m), (u1 - m, v0 + m), (u0 + m, v1 - m), (u1 - m, v1 - m)]:
                self._screw_uv(u, v)

    def _screw_uv(self, u, v):
        tf = self.tf
        self.tf = lambda x, y: (x, y)
        self.screw(u, v)
        self.tf = tf

    def frame(self, x0, y0, x1, y1, r=4.0, col=LINE, w=0.5):
        self.d.rounded_rectangle(self.box(x0, y0, x1, y1), r * self.k, outline=col, width=max(1, int(w * self.k)))

    def pb(self, x, y, top='FAULT', bot='OFF', size=12.5, group=255, legend=255, kind=K_PB, botcol=DIMWHT, topcol=DIMAMB, tag=''):
        """Przycisk A350: jasna obwódka, czarne lico, zgaszone legendy (u góry FAULT, u dołu OFF/ON)."""
        b = self.cbox(x, y, size, size)
        self.fill(b, BEZEL, 210, r=1.3)
        i = 1.25 * self.k
        bi = [b[0] + i, b[1] + i, b[2] - i, b[3] - i]
        self.fill(bi, CAPFACE, 165, r=0.6)
        if top:
            self.text(x, y - size * 0.2, top, size * 0.15, topcol, BOLD)
        if bot:
            # legenda w ramce (OFF, ON)
            self.text(x, y + size * 0.2, bot, size * 0.15, botcol, BOLD)
            if bot in ('OFF', 'ON'):
                tw = self.textw(bot, size * 0.15, BOLD) / 2 + 0.9
                self.d.rectangle(self.cbox(x, y + size * 0.2, tw * 2, size * 0.27), outline=botcol, width=max(1, int(0.25 * self.k)))
        self.key(x, y, size, size, kind, group, legend, tag)

    def pb2(self, x, y, size=12.5, **kw):
        # dwa przyciski stykające się bokami (środek pary w x)
        self.pb(x - size / 2, y, size=size, **kw)
        self.pb(x + size / 2, y, size=size, **{k: v for k, v in kw.items() if k != 'tag'})

    def guard(self, x, y, w=13.5, h=14.5, group=255, legend=255, tag=''):
        """Przycisk pod czerwoną osłoną (klapką) – na osłonie siatka 2 × 2 okienek."""
        b = self.cbox(x, y, w, h)
        self.fill(b, RED, 225, r=1.2)
        for dx in (-1, 1):
            for dy in (-1, 1):
                self.fill(self.cbox(x + dx * w * 0.21, y + dy * h * 0.2, w * 0.33, h * 0.31), (120, 22, 18), 205, r=0.4)
        self.key(x, y, w, h, K_GUARD, group, legend, tag)

    def reset(self, x, y, r=3.4, plug=False, tag=''):
        # przycisk resetu (okrągły, w jasnym pierścieniu) albo zaślepka; z nazwą – także jako element 3D
        if plug:
            self.disc(x, y, r * 0.85, (26, 30, 34), 70)
            return
        self.disc(x, y, r, (150, 138, 120), 180)
        self.disc(x, y, r * 0.72, (16, 16, 18), 60)
        if tag:
            self.key(x, y, 2 * r, 2 * r, K_RESET, tag=tag)

    def knob(self, x, y, r=6.5, dark=False, tag=''):
        # podstawa pokrętła; samo pokrętło stawia program
        self.disc(x, y, r * 1.08, (44, 50, 56), 100)
        self.key(x, y, 2 * r, 2 * r, K_DKNOB if dark else K_KNOB, tag=tag)

    def toggle(self, x, y, r=4.6, group=255, tag=''):
        # przełącznik dźwigienkowy: czarna podstawa, dźwignię stawia program
        self.disc(x, y, r, (18, 18, 20), 90, outline=(96, 100, 104), w=0.45)
        self.disc(x, y, r * 0.45, (70, 72, 74), 140)
        self.key(x, y, 2 * r, 2 * r, K_TOGGLE, group, tag=tag)

    def fire(self, x, y, w=40.0, h=25.0, group=255, legend=255, tag=''):
        """Uchwyt gaszenia: czerwona rękojeść z napisem FIRE / PUSH i szarą listwą."""
        b = self.cbox(x, y, w, h)
        self.fill(b, (215, 46, 34), 225, r=1.2)
        self.fill(self.cbox(x, y + 1.0, w - 4, h - 6), (190, 30, 24), 215, r=1.0, outline=(235, 120, 110), w=0.4)
        self.fill(self.cbox(x, y - h / 2 + 3.0, w * 0.62, 2.0), (200, 200, 196), 235, r=0.5)
        self.text(x, y + 0.5, 'FIRE', 3.4, (250, 150, 140), BOLD)
        self.text(x, y + 6.0, 'PUSH', 1.6, (250, 170, 160), BOLD)
        # języczek pod uchwytem
        self.poly([(x - 3.5, y + h / 2), (x + 3.5, y + h / 2), (x, y + h / 2 + 3.5)], (215, 46, 34), 215)
        self.key(x, y, w, h, K_FIRE, group, legend, tag)

    def window(self, x0, y0, x1, y1, txt='', col=(255, 255, 255), size=4.0, fam=BOLD, emit=False):
        b = self.box(x0, y0, x1, y1)
        self.fill(b, (14, 16, 18), 70, r=0.6, outline=(80, 86, 92), w=0.4)
        if txt:
            self.text((x0 + x1) / 2, (y0 + y1) / 2, txt, size, col, fam)
        if emit:
            self.key((x0 + x1) / 2, (y0 + y1) / 2, abs(x1 - x0), abs(y1 - y0), K_WINDOW)

    def tag(self, x, y, s, col=INK, size=1.9, fill=None, txt=None):
        # napis w ramce (nazwy szyn, GREEN / YELLOW)
        tw = self.textw(s, size) + 2.2
        b = self.cbox(x, y, tw, size * 1.9)
        self.d.rounded_rectangle(b, 0.6 * self.k, fill=fill, outline=col, width=max(1, int(0.35 * self.k)))
        self.text(x, y, s, size, txt or col)

    def keycap(self, x, y, w, h, s='', size=1.9, col=KEY, txt=KEYTXT, r=1.2, fam=BOLD, lit=None):
        """Klawisz pulpitu (wypukły, ciemnoszary) z napisem."""
        b = self.cbox(x, y, w, h)
        self.fill([b[0], b[1] + 0.3 * self.k, b[2], b[3] + 0.5 * self.k], (24, 26, 30), 60, r=r)
        self.fill(b, col, 205, r=r)
        hi = tuple(min(255, c + 22) for c in col)
        self.d.rounded_rectangle([b[0] + 0.3 * self.k, b[1] + 0.3 * self.k, b[2] - 0.3 * self.k, b[1] + 0.9 * self.k], 0.4 * self.k, fill=hi)
        if lit:
            # zielone kreski świateł nad napisem (CALL, MECH)
            for k in range(3):
                yy = y - h * 0.34 + k * h * 0.09
                self.line([(x - w * 0.36, yy), (x + w * 0.36, yy)], lit, 0.35)
        if s:
            self.text(x, y + (h * 0.12 if lit else 0), s, size, txt, fam)

    # ---- wynik
    def result(self):
        img = self.img.resize((self.W, self.H), Image.LANCZOS)
        h = np.asarray(self.hgt.resize((self.W, self.H), Image.BILINEAR)).astype(np.float32)
        from scipy import ndimage as nd
        h = nd.gaussian_filter(h, 0.8)
        gx = np.gradient(h, axis=1)
        gy = np.gradient(h, axis=0)
        k = 0.045
        nx, ny = -gx * k, gy * k
        l = np.sqrt(nx * nx + ny * ny + 1.0)
        r = np.clip(128 + 127 * nx / l, 0, 255).astype(np.uint8)
        g = np.clip(128 + 127 * ny / l, 0, 255).astype(np.uint8)
        nrm = Image.merge('RGB', (Image.fromarray(r), Image.fromarray(g), Image.new('L', (self.W, self.H), 0)))
        return img, nrm, self.keys


# ---- świecące legendy przycisków (kafelki w atlasie naklejek) i tabela elementów dla programu

LEGENDS = [('ON', (90, 200, 255)), ('AVAIL', (70, 230, 110)), ('FIRE', (255, 60, 50)), ('ALIGN', (245, 245, 245))]


def legend_tiles():
    """Kafelki świecących legend (RGBA, 120 × 48), w kolejności LEGENDS."""
    tiles = []
    f = _font(BOLD, 34)
    for txt, col in LEGENDS:
        t = Image.new('RGBA', (120, 48), (0, 0, 0, 0))
        d = ImageDraw.Draw(t)
        d.text((60, 24), txt, font=f, fill=col + (255,), anchor='mm')
        tiles.append(t)
    return tiles


def write_rust(faces, path):
    with open(path, 'w', encoding='utf-8', newline='\n') as f:
        f.write('//! Elementy 3D na licach paneli – wygenerowane przez tools/tekstury/wytnij.py (nie edytować ręcznie).\n')
        f.write('//! Położenie i wymiary jako ułamki lica (u – w poprzek od lewej, v – od góry obrazu: na panelu górnym od tyłu\n')
        f.write('//! ku szybom, na pulpicie od przodu ku pilotom, na osłonie od góry), rodzaj (0 – przycisk, 1 – jasne pokrętło,\n')
        f.write('//! 2 – przełącznik dźwigienkowy, 3 – uchwyt gaszenia pożaru, 4 – przycisk pod czerwoną osłoną, 5 – ciemne pokrętło,\n')
        f.write('//! 6 – okienko wyświetlacza, 7 – okrągły przycisk FCU, 8 – metalowe pokrętło FCU, 9 – wypukły przycisk FCU, 10 – okienko LCD FCU w ramce), grupa zapalana w scenariuszu (255 – żadna) i legenda (ON, AVAIL, FIRE, ALIGN),\n')
        f.write('//! 12 – okrągły przycisk resetu lub testu; nazwa elementu używanego w scenach (pusta – bez nazwy).\n\n')
        f.write('pub struct Key {\n    pub u: f32,\n    pub v: f32,\n    pub w: f32,\n    pub h: f32,\n    pub kind: u8,\n    pub group: u8,\n    pub legend: u8,\n    pub tag: &\'static str,\n}\n')
        for name, keys in faces.items():
            if name != 'OVERHEAD':
                # na pulpicie i osłonie przyciski są tylko na teksturze
                keys = [k for k in keys if k['kind'] not in (K_PB, K_GUARD) or k['tag']]
            f.write(f'\npub const {name}: [Key; {len(keys)}] = [\n')
            for k in keys:
                f.write(f"    Key {{ u: {k['u']:.5f}, v: {k['v']:.5f}, w: {k['w']:.5f}, h: {k['h']:.5f}, kind: {k['kind']}, group: {k['group']}, legend: {k['legend']}, tag: \"{k['tag']}\" }},\n")
            f.write('];\n')
