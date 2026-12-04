# Lica pulpitu środkowego i osłony przeciwsłonecznej A350 rysowane według zdjęć wzorcowych:
#   RMP   – panel radiowy (wyświetlacz z częstotliwościami VHF, klawisze CALL, pokrętła głośności, klawiatura),
#   KCCU  – klawiatura z kulką (kapitan: kulka od burty po lewej, klawiatura numeryczna po prawej; p. oficer – odwrotnie),
#   ECP   – panel sterowania ECAM (z przodu) i panel ENG z ENG MASTER 1/2 i ENG START (z tyłu),
#   EFIS  – panel EFIS przed pilotem (QNH, przyciski danych ND, przełączniki trybu i zasięgu ND),
#   FCU   – panel autopilota (okienka SPD, HDG, ALT, V/S, pokrętła i przyciski AP).
# Góra obrazu: na pulpicie – przód (ku ekranom), na osłonie – góra.

from lica import (Face, PANEL, INK, LINE, GREEN, AMBER, CYAN, KEY, KEYTXT, BOLD, REGULAR, NARROW, RED, CAPFACE, DIMWHT, DIMAMB,
                  K_KNOB, K_DKNOB, K_WINDOW, K_TOGGLE)

DARKP = (86, 98, 108)   # ciemniejsze tło klawiatur


def screws4(f, m=10, r=5.0):
    for x, y in [(m, m), (f.wu - m, m), (m, f.hu - m), (f.wu - m, f.hu - m)]:
        f.screw(x, y, r)


def rmp():
    f = Face(379, 527, 1.6)
    f.plate(0, 0, 379, 527, screws=False, inset=1.5)
    screws4(f, 14, 6.5)
    # górny rząd klawiszy
    for x, n in [(62, 'VHF'), (112, 'HF'), (162, 'TEL'), (212, 'SQWK'), (262, ''), (312, 'MENU'), (358, 'NAV')]:
        f.keycap(x, 22, 38, 24, n, 6.2)
    # wyświetlacz
    f.fill(f.box(40, 46, 338, 222), (8, 9, 11), 70, r=4, outline=(70, 76, 82), w=1.2)
    W = (246, 248, 250)
    f.text(118, 88, '121.975', 17, W, REGULAR)
    f.text(180, 88, '◄)', 9, W, REGULAR)
    f.fill(f.cbox(232, 88, 50, 22), (64, 205, 96), r=1.5)
    f.text(232, 88, 'VHF1', 9, (10, 12, 10), BOLD)
    f.d.rectangle(f.box(272, 58, 332, 116), outline=(80, 200, 220), width=int(1.4 * f.k))
    f.text(302, 72, 'STBY', 8, W, REGULAR)
    f.text(302, 98, '121.900', 11.5, CYAN, REGULAR)
    f.line([(48, 128), (330, 128)], (200, 204, 208), 0.9)
    f.text(118, 150, '131.555', 17, W, REGULAR)
    f.text(232, 150, 'VHF2', 11.5, W, REGULAR)
    f.text(302, 150, '121.500', 11.5, W, REGULAR)
    f.line([(48, 176), (330, 176)], (200, 204, 208), 0.9)
    f.text(98, 200, 'DATA', 17, W, REGULAR)
    f.text(232, 200, 'VHF3', 11.5, W, REGULAR)
    f.text(302, 200, 'DATA', 11.5, W, REGULAR)
    # klawisze boczne wyświetlacza
    for y in (86, 136, 184):
        f.disc(20, y, 11, (38, 42, 46), 200, outline=(120, 126, 132), w=1.2)
        f.disc(20, y, 4.5, (20, 22, 24), 120)
        f.keycap(360, y, 28, 30, '', 6)
        f.line([(352, y), (368, y)], KEYTXT, 2.2)
    f.keycap(22, 218, 30, 34, 'MSG\nCLR', 5.2)
    f.keycap(358, 218, 30, 30, 'RST', 6, txt=AMBER)
    f.line([(8, 244), (371, 244)], (80, 96, 108), 1.0)
    # klawisze CALL i pokrętła głośności
    GL = (60, 200, 90)
    for row, (yc, yk, yl, names) in enumerate([(266, 304, 336, ['VHF1', 'HF1', 'TEL1']), (374, 410, 442, ['VHF2', 'HF2', 'TEL2'])]):
        for i, n in enumerate(names):
            x = 60 + i * 38.5
            f.keycap(x, yc, 34, 26, 'CALL', 5.4, txt=AMBER, lit=GL)
            f.knob(x, yk, 11, dark=True)
            f.text(x, yl, n, 6.5)
    f.keycap(60, 458, 34, 26, 'CALL', 5.4, txt=AMBER, lit=GL)
    f.knob(60, 490, 11, dark=True)
    f.text(60, 512, 'VHF3', 6.5)
    f.text(98, 456, 'INT', 6.5)
    f.toggle(98, 480, 8.5)
    f.text(98, 503, 'RAD', 6.5)
    f.keycap(137, 458, 34, 26, '')
    for k in range(4):
        f.line([(124, 452 + k * 4), (150, 452 + k * 4)], (90, 96, 102), 0.8)
    f.knob(137, 494, 11, dark=True)
    # klawiatura numeryczna
    for j, row in enumerate([['1', '2', '3'], ['4', '5', '6'], ['7', '8', '9'], ['·', '0', 'CLR']]):
        for i, n in enumerate(row):
            x, y = 190 + i * 36, 264 + j * 35
            f.disc(x, y + 1.2, 14.5, (24, 26, 30), 60)
            f.disc(x, y, 14, (214, 216, 218), 215)
            f.text(x, y, n, 7.5 if n != 'CLR' else 5.6, (20, 20, 22), BOLD)
    for y, d in [(340, -1), (372, 1)]:
        f.keycap(300, y, 26, 26, '')
        f.poly([(294, y - 3 * d), (306, y - 3 * d), (300, y + 4 * d)][::1] if d > 0 else [(294, y + 3), (306, y + 3), (300, y - 4)], KEYTXT)
    f.keycap(346, 340, 28, 28, '')
    # jasność
    f.knob(306, 282, 10, dark=True)
    f.text(332, 268, 'BRT', 5.6)
    f.disc(338, 284, 2.6, (230, 50, 40))
    f.text(330, 300, '· OFF', 5.6)
    # MECH, ATT, PA
    f.keycap(198, 410, 34, 26, 'MECH', 5.4, txt=AMBER, lit=GL)
    f.keycap(238, 410, 34, 26, 'ATT', 5.4, txt=AMBER, lit=GL)
    f.keycap(276, 410, 34, 26, '', 5.4, lit=GL)
    for x, n in [(198, 'INT'), (238, 'CAB')]:
        f.text(x, 440, n, 6.2)
        f.knob(x, 466, 11, dark=True)
    f.text(276, 440, 'PA', 6.2)
    f.line([(258, 440), (266, 440)], INK, 0.9)
    f.line([(286, 440), (294, 440)], INK, 0.9)
    f.knob(276, 466, 11, dark=True)
    f.frame(304, 382, 350, 486, 4, LINE, 1.0)
    f.keycap(327, 404, 34, 26, 'VOICE', 5.4)
    f.poly([(321, 395), (333, 395), (327, 401)], GREEN)
    f.knob(327, 452, 11, dark=True)
    # STBY RAD NAV
    f.frame(166, 482, 216, 522, 4, LINE, 1.0)
    f.keycap(190, 503, 36, 28, 'STBY', 5.4)
    f.poly([(184, 493), (196, 493), (190, 499)], GREEN)
    f.text(232, 502, 'RAD\nNAV', 6.2)
    f.knob(298, 506, 12, dark=True)
    for x, y, n in [(262, 498, 'ADF 1'), (264, 514, 'ADF 2'), (298, 488, 'LS'), (334, 496, 'VOR 1'), (334, 510, 'VOR 2'), (320, 521, 'MKR')]:
        f.text(x, y, n, 5.0)
    return f.result()


# ---------------------------------------------------------------- KCCU

def kccu(right=False):
    f = Face(300, 375, 2.0)
    f.plate(0, 0, 300, 375, screws=False, inset=1.2)
    screws4(f, 8, 4.0)
    mx = (lambda x: 300 - x) if right else (lambda x: x)

    def k(x, y, w, h, s, size=4.2, **kw):
        f.keycap(x, y, w, h, s, size, **kw)

    # rząd funkcyjny (stała kolejność, niezależnie od strony)
    k(20, 20, 18, 13, 'ESC')
    f.disc(48, 20, 9, (52, 57, 63), 205, outline=(30, 32, 36), w=0.6)
    for dx, dy, t in [(0, -5, '▲'), (0, 5, '▼'), (-5, 0, '◄'), (5, 0, '►')]:
        f.text(48 + dx, 20 + dy, t, 2.6, KEYTXT, REGULAR)
    for i, s in enumerate(['DIR', 'PERF', 'INIT', 'NAV\nAID', 'C/L\nMENU']):
        k(80 + i * 26, 20, 22, 14, s, 3.6)
    for i, s in enumerate(['C/L\nINFO', '', 'F-PLN', 'DEST', 'SEC\nINDEX', 'SURV', 'ATC\nCOM', '']):
        k(20 + i * 26 + (0 if i < 2 else 2), 40, 22, 14, s, 3.6)
    # litery
    rows = ['QWERTYUIOP', 'ASDFGHJKL', 'ZXCVBNM']
    for j, r in enumerate(rows):
        x0 = 20 + j * 7
        for i, ch in enumerate(r):
            k(x0 + i * 23, 62 + j * 19, 19, 15, ch, 5.0)
    k(20 + 10 * 23, 62, 19, 15, '←', 5.0)
    k(27 + 9 * 23 + 5, 81, 30, 15, 'NOTE\nPAD', 3.4)
    k(34 + 7 * 23, 100, 19, 15, '/', 5.0)
    k(34 + 8 * 23 + 4, 100, 26, 15, 'EXIT', 3.6)
    k(20, 100, 19, 15, '', 4)
    for i, s in enumerate(['CLR', 'NO', 'WPT', 'MAIL\nBOX']):
        k(20 + i * 24, 122, 20, 14, s, 3.4)
    # strefa kulki (od burty) i klawiatura numeryczna (od środka)
    cx0, cx1 = (12, 175)
    f.fill(f.box(mx(cx0), 150, mx(cx1), 362), (64, 74, 84), 110, r=8)
    f.fill(f.box(mx(cx0 + 4), 154, mx(cx1 - 4), 358), (44, 50, 58), 100, r=7)
    # kółko przewijania i klawisze przewijania
    f.fill(f.cbox(mx(150), 175, 9, 30), (26, 28, 32), 150, r=4)
    for k2 in range(8):
        f.line([(mx(146), 163 + k2 * 3.4), (mx(154), 163 + k2 * 3.4)], (70, 74, 80), 0.8)
    k(mx(40), 168, 18, 12, '◄◄', 3.2)
    k(mx(64), 168, 18, 12, '►►', 3.2)
    k(mx(110), 168, 18, 12, '', 3.2)
    f.text(mx(160), 352, 'CCD 1' if not right else 'CCD 2', 3.4)
    nx = [200, 225, 250] if not right else [50, 75, 100]
    for j, r in enumerate([['1', '2', '3'], ['4', '5', '6'], ['7', '8', '9'], ['·', '0', '+/-']]):
        for i, ch in enumerate(r):
            x, y = nx[i], 160 + j * 22
            f.disc(x, y + 0.8, 9.6, (22, 24, 28), 60)
            f.disc(x, y, 9.2, (60, 66, 72), 205)
            f.text(x, y, ch, 4.6 if ch != '+/-' else 3.4, KEYTXT, BOLD)
    k(nx[1], 252, 70, 14, 'SPACE', 3.8)
    k(nx[0] + 6, 274, 30, 14, '', 3.6)
    k(nx[2] - 6, 274, 30, 14, '', 3.6)
    f.text(nx[1], 292, 'KBD 1' if not right else 'KBD 2', 3.4)
    k(nx[0] + 6, 340, 30, 14, 'KBD', 3.6)
    k(nx[2] - 6, 340, 30, 14, 'ESC', 3.6)
    f.line([(mx(cx1 + 6), 300), (mx(296), 300)], (80, 92, 102), 0.8)
    return f.result()


# ---------------------------------------------------------------- ECP i ENG

def ecp():
    f = Face(270, 122, 2.4)
    f.plate(0, 0, 270, 122, screws=True, inset=1.0)

    def k(x, y, s, w=22, h=13, size=3.0, **kw):
        f.keycap(x, y, w, h, s, size, **kw)
        # białe kreski legendy nad napisem
        f.line([(x - w * 0.3, y - h * 0.3), (x + w * 0.3, y - h * 0.3)], (190, 194, 198), 0.35)

    # ✓ i kółka przewijania
    for x in (24, 246):
        f.disc(x, 22, 10, (14, 15, 17), 200, outline=(90, 96, 100), w=0.6)
        f.text(x, 22, '✓', 8, INK, ['seguisym.ttf', 'arialbd.ttf'])
        f.fill(f.cbox(x, 52, 11, 24), (22, 24, 26), 160, r=4)
        for i in range(7):
            f.line([(x - 4.5, 43 + i * 3), (x + 4.5, 43 + i * 3)], (70, 72, 76), 0.7)
        k(x, 98, 'CLEAR', 22, 13, 2.8)
    k(70, 18, 'T.O\nCONFIG', 22, 14, 2.4)
    k(70, 42, 'RCL\nLAST', 22, 14, 2.4)
    k(98, 46, 'DISPCH', 22, 13, 2.6)
    k(110, 20, 'DEFRD', 22, 13, 2.6)
    k(134, 20, 'ABN', 22, 13, 2.6)
    k(122, 46, 'STS', 22, 13, 2.6)
    k(146, 46, 'MORE', 22, 13, 2.6)
    f.fill(f.cbox(176, 18, 24, 13), (190, 34, 26), 205, r=1.2)
    f.text(176, 18, 'EMER\nCANC', 2.2, (250, 200, 190), BOLD)
    k(176, 44, 'RCL\nALL', 22, 14, 2.4)
    # strony SD
    f.frame(54, 60, 196, 116, 4, LINE, 0.6)
    f.knob(70, 76, 6.5)
    f.text(70, 66, 'SD', 2.6)
    k(70, 102, 'ALL', 18, 12, 2.6)
    pages = [['ENG', 'DOOR', 'WHEEL', 'FUEL'], ['ELEC AC', 'ELEC DC', 'HYD', 'F/CTL'], ['APU', 'BLEED', 'COND', 'PRESS']]
    for j, r in enumerate(pages):
        for i, s in enumerate(r):
            k(102 + i * 26, 72 + j * 17, s, 22, 13, 2.4)
    f.frame(204, 60, 236, 116, 4, LINE, 0.6)
    k(220, 72, 'VIDEO', 22, 12, 2.4)
    f.knob(220, 98, 6.5)
    f.text(220, 85, 'VIDEO', 2.2)
    return f.result()


def eng():
    # panel ENG (za panelem ECAM): współrzędne jak na wspólnym rysunku, przesunięte o 122 w górę
    f = Face(270, 118, 2.4, tf=lambda x, y: (x, y - 122))
    f.plate(0, 122, 270, 240, screws=True, inset=1.0)
    f.title(135, 130, 'ENG', 3.2, wl=30)
    for x, n in [(70, '1'), (200, '2')]:
        f.text(x, 142, 'MASTER ' + n, 3.0)
        f.fill(f.cbox(x, 182, 30, 58), (40, 46, 52), 90, r=3)
        f.text(x + 22, 162, 'ON', 2.8)
        f.text(x + 22, 202, 'OFF', 2.8)
        # lampki FIRE i FAULT nad dźwignią
        f.fill(f.cbox(x - 34, 182, 18, 22), (24, 22, 20), 170, r=1)
        f.text(x - 34, 177, 'FIRE', 2.4, (120, 40, 30), BOLD)
        f.text(x - 34, 187, 'FAULT', 2.2, (120, 86, 40), BOLD)
    f.text(135, 150, 'ENG START', 3.0)
    f.knob(135, 182, 12, tag='ENG_MODE')
    f.text(116, 168, 'CRANK', 2.6)
    f.text(135, 162, 'NORM', 2.6)
    f.text(156, 168, 'IGN\nSTART', 2.4)
    f.text(135, 222, 'MODE', 2.6)
    return f.result()


# ---------------------------------------------------------------- EFIS

# ---------------------------------------------------------------- FCU

def seg7(f, x0, y0, h, txt, on=(228, 230, 255), off=(44, 38, 92), gap=1.42):
    """Cyfry siedmiosegmentowe (jak na LCD FCU): lewy górny róg (x0, y0), wysokość h; '-' – kreska, ' ' – puste pole."""
    w, t = h * 0.52, h * 0.13
    segs = {'a': ((0, 0), (1, 0)), 'b': ((1, 0), (1, 0.5)), 'c': ((1, 0.5), (1, 1)), 'd': ((0, 1), (1, 1)),
            'e': ((0, 0.5), (0, 1)), 'f': ((0, 0), (0, 0.5)), 'g': ((0, 0.5), (1, 0.5))}
    lit = {'0': 'abcdef', '1': 'bc', '2': 'abged', '3': 'abgcd', '4': 'fgbc', '5': 'afgcd', '6': 'afgedc', '7': 'abc',
           '8': 'abcdefg', '9': 'abcdfg', '-': 'g', ' ': ''}
    for i, ch in enumerate(txt):
        ox = x0 + i * w * gap
        for k, ((ax, ay), (bx, by)) in segs.items():
            col = on if k in lit.get(ch, '') else off
            pa = (ox + ax * w, y0 + ay * h)
            pb = (ox + bx * w, y0 + by * h)
            if ay == by:   # poziomy: sześciokąt
                q = [(pa[0] + t * 0.6, pa[1]), (pa[0] + t * 1.1, pa[1] - t / 2), (pb[0] - t * 1.1, pb[1] - t / 2),
                     (pb[0] - t * 0.6, pb[1]), (pb[0] - t * 1.1, pb[1] + t / 2), (pa[0] + t * 1.1, pa[1] + t / 2)]
            else:          # pionowy
                q = [(pa[0], pa[1] + t * 0.6), (pa[0] + t / 2, pa[1] + t * 1.1), (pb[0] + t / 2, pb[1] - t * 1.1),
                     (pb[0], pb[1] - t * 0.6), (pb[0] - t / 2, pb[1] - t * 1.1), (pa[0] - t / 2, pa[1] + t * 1.1)]
            f.poly(q, col)


# ---- osłona przeciwsłoneczna (FCU i EFIS): wszystkie przyciski, pokrętła i okienka stoją w programie w 3D
# (rodzaje 7 – okrągły przycisk, 8 – pokrętło, 9 – wypukły przycisk z wierzchem z lica, 10 – okienko LCD,
# 11 – pokrętło HDG z gwiaździstym kołnierzem); na licu jest tylko lakier, napisy, podziałki i to, co widać na wierzchu
GS = (88, 104, 118)        # lakier paneli osłony – kolor paneli modelu, przyciemniony
GSB = (44, 52, 60)         # szczeliny i obrzeża
LCDK = (10, 11, 13)        # czarne okienka LCD
SEG = (236, 238, 242)      # cyfry LCD
SEGOFF = (20, 21, 24)
BAR = (96, 226, 110)       # zielone paski przycisków
TRI = (88, 214, 96)        # zielone trójkąty podziałek


def gs_face(wu, hu, s):
    f = Face(wu, hu, s, bg=GS)
    f.fill(f.box(0, 0, wu, hu), GS, 128)
    f.d.rectangle(f.box(0, 0, wu, hu), outline=GSB, width=int(1.2 * f.k))
    return f


def gs_key(f, x, y, w, h, txt='', sym=None, bars='top', size=9.0, bez=5.0, tag=''):
    """Kwadratowy przycisk: ciemna obwódka, czarny wierzch, trzy zielone paski, napis lub strzałka."""
    f.fill(f.cbox(x, y, w + bez, h + bez), (40, 46, 53), 120, r=2.2)
    f.fill(f.cbox(x, y, w, h), (17, 18, 20), 200, r=1.6)
    if bars:
        y0 = y - h * 0.34 if bars == 'top' else y + h * 0.14
        for k in range(3):
            yy = y0 + k * h * 0.1
            f.line([(x - w * 0.32, yy), (x + w * 0.32, yy)], BAR, max(0.9, h * 0.045))
    ty = y + h * 0.18 if bars == 'top' else y - h * 0.16
    if sym in ('v', '^'):
        d = 1 if sym == 'v' else -1
        f.line([(x - w * 0.2, ty - d * h * 0.1), (x, ty + d * h * 0.1), (x + w * 0.2, ty - d * h * 0.1)], SEG, max(0.9, h * 0.05))
    elif txt:
        f.text(x, ty, txt, size, SEG, REGULAR)
    f.key(x, y, w + bez, h + bez, 9, tag=tag)


def gs_lcd(f, x0, y0, x1, y1):
    f.fill(f.box(x0, y0, x1, y1), LCDK, 90, r=2)
    f.key((x0 + x1) / 2, (y0 + y1) / 2, x1 - x0, y1 - y0, 10)


def gs_round(f, x, y, r):
    f.disc(x, y, r + 3, (34, 40, 47), 120)
    f.key(x, y, 2 * r, 2 * r, 7)


def gs_knob(f, x, y, r, kind=8, tag=''):
    f.disc(x, y, r * 1.08, (50, 58, 66), 120)
    f.key(x, y, 2 * r, 2 * r, kind, tag=tag)


def tri(f, x, y, ang, s=4.5):
    """Zielony trójkąt podziałki, wierzchołkiem w kierunku `ang` (stopnie, 0 – w prawo, 90 – w dół)."""
    import math
    a = math.radians(ang)
    c, d = math.cos(a), math.sin(a)
    f.poly([(x + c * s, y + d * s), (x - c * s * 0.7 - d * s * 0.75, y - d * s * 0.7 + c * s * 0.75),
            (x - c * s * 0.7 + d * s * 0.75, y - d * s * 0.7 - c * s * 0.75)], TRI)


def fcu():
    """FCU A350 – układ 1:1 jak na schemacie panelu (jednostki = piksele schematu 736 × 285)."""
    import math
    f = gs_face(736, 285, 1.8)
    LBL = 10.5
    # górny rząd: MACH ◯ SPD, TRUE ◯ MAG, HDG V/S ◯ TRK FPA, ◯ METER
    f.text(55, 36, 'MACH', LBL, INK, REGULAR)
    gs_round(f, 98, 36, 11)
    f.text(133, 36, 'SPD', LBL, INK, REGULAR)
    f.text(204, 36, 'TRUE', LBL, INK, REGULAR)
    gs_round(f, 246, 36, 11)
    f.text(285, 36, 'MAG', LBL, INK, REGULAR)
    f.text(367, 20, 'HDG   V/S', LBL, INK, REGULAR)
    gs_round(f, 368, 48, 13)
    f.text(367, 78, 'TRK   FPA', LBL, INK, REGULAR)
    gs_round(f, 492, 36, 11)
    f.text(542, 36, 'METER', LBL, INK, REGULAR)
    # okienka: SPD i HDG, ALT i V/S
    gs_lcd(f, 30, 70, 304, 120)
    f.text(64, 79, 'SPD', 8.0, SEG, REGULAR)
    f.text(232, 79, 'HDG', 8.0, SEG, REGULAR)
    for i in range(3):
        f.fill(f.cbox(52 + i * 22, 103, 12, 3), SEG)
        f.fill(f.cbox(222 + i * 22, 103, 12, 3), SEG)
    gs_lcd(f, 436, 70, 698, 120)
    f.text(470, 79, 'ALT', 8.0, SEG, REGULAR)
    f.text(672, 79, 'V/S', 8.0, SEG, REGULAR)
    seg7(f, 452, 89, 23, '10000', on=SEG, off=SEGOFF, gap=1.8)
    for i in range(4):
        f.fill(f.cbox(612 + i * 20, 103, 12, 3), SEG)
    # pokrętła SPD i HDG (z gwiaździstym kołnierzem), LOC
    gs_knob(f, 98, 182, 30, tag='FCU_SPD')
    pts = []
    for i in range(24):
        a = math.pi * 2 * i / 24
        r = 46 if i % 2 == 0 else 37
        pts.append((246 + r * math.cos(a), 182 + r * math.sin(a)))
    f.poly(pts, (50, 58, 66), 120)
    f.key(246, 182, 60, 60, 11, tag='FCU_HDG')
    gs_key(f, 246, 262, 32, 22, 'LOC', bars='top', size=7.5)
    # FD, AP1, AP2, A/THR
    gs_key(f, 368, 136, 30, 26, 'FD', size=7.5)
    gs_key(f, 334, 188, 30, 26, 'AP1', size=7.5, tag='AP1')
    gs_key(f, 401, 188, 30, 26, 'AP2', size=7.5)
    gs_key(f, 368, 242, 30, 26, 'A/THR', size=7.0, tag='ATHR')
    # pokrętło ALT z podziałką 100 / 1000, przycisk ALT
    f.text(452, 136, '100', LBL, INK, REGULAR)
    f.text(538, 136, '1000', LBL, INK, REGULAR)
    for ang in (-112, -68):
        a = math.radians(ang)
        f.line([(492 + 34 * math.cos(a), 182 + 34 * math.sin(a)), (492 + 44 * math.cos(a), 182 + 44 * math.sin(a))], INK, 1.6)
    gs_knob(f, 492, 182, 30, tag='FCU_ALT')
    gs_key(f, 504, 262, 32, 22, 'ALT', size=7.5)
    # pokrętło V/S z UP / DN, APPR
    f.text(616, 129, 'UP', LBL, INK, REGULAR)
    f.text(616, 238, 'DN', LBL, INK, REGULAR)
    f.d.arc(f.cbox(652, 182, 88, 88), 200, 238, fill=INK, width=int(1.4 * f.k))
    f.d.arc(f.cbox(652, 182, 88, 88), 122, 160, fill=INK, width=int(1.4 * f.k))
    gs_knob(f, 652, 182, 30, tag='FCU_VS')
    gs_key(f, 652, 262, 32, 22, 'APPR', size=7.0, tag='APPR')
    return f.result()


def efis(right=False):
    """Panel EFIS A350 – układ 1:1 jak na schemacie (jednostki = połowa pikseli schematu, 781 × 424). U pierwszego
    oficera (right=True) bloki są odbite: QNH i TAXI przy burcie po prawej, blok danych ND od strony FCU, najpierw
    pokrętło zasięgu, potem trybu; napisy przy pokrętłach zostają jak u kapitana."""
    import math
    W = 781
    f = gs_face(W, 424, 1.2)
    X = (lambda x: W - x) if right else (lambda x: x)

    def bx(x0, x1):
        return min(X(x0), X(x1)), max(X(x0), X(x1))

    # TAXI i pusty przycisk, rząd strzałek w dół, przegródki
    gs_key(f, X(97), 58, 54, 34, 'TAXI', size=11)
    gs_key(f, X(179), 58, 54, 34, '', bars=None)
    xs = [297, 392, 486, 581, 677]
    for x in xs:
        gs_key(f, X(x), 58, 54, 34, sym='v')
        gs_key(f, X(x), 232, 54, 34, sym='^', bars='bottom')
    for x in (344, 440, 534, 631):
        for y in (58, 232):
            f.fill(f.cbox(X(x), y, 5, 36), (70, 84, 96), 140, r=1.5)
    # długa ramka z okienkiem QNH i wyświetlaczami danych ND
    a0, a1 = bx(50, 740)
    f.fill(f.box(a0, 95, a1, 196), (30, 34, 39), 110, r=4)
    f.fill(f.box(a0 + 3, 98, a1 - 3, 193), (52, 60, 68), 116, r=3)
    q0, q1 = bx(72, 206)
    gs_lcd(f, q0, 104, q1, 186)
    f.text(q0 + 28, 118, 'QNH', 12, SEG, REGULAR)
    f.text(q1 - 20, 118, '1013', 9, SEG, REGULAR)
    seg7(f, q0 + 24, 138, 34, '1013', on=SEG, off=SEGOFF, gap=1.62)
    d0, d1 = bx(255, 722)
    gs_lcd(f, d0, 105, d1, 138)
    order = (lambda l: l[::-1]) if right else (lambda l: l)   # napisy zawsze od lewej CSTR … ARPT
    for x, t in zip(xs, order(['CSTR', 'WPT', 'VORD', 'NDB', 'ARPT'])):
        f.text(X(x), 121, t, 15, SEG, BOLD)
    for (x0, x1) in [(255, 340), (355, 622), (639, 722)]:
        b0, b1 = bx(x0, x1)
        gs_lcd(f, b0, 155, b1, 188)
    for x, t in zip(xs[1:4], order(['WX', 'TERR', 'TRAF'])):
        f.text(X(x), 171, t, 15, SEG, BOLD)
    # symbole VOR 1 i VOR 2 (strzałka pojedyncza i podwójna) w skrajnych okienkach
    c1, c2 = (X(680), X(297)) if right else (297, 680)   # VOR 1 zawsze w lewym okienku
    s1 = -1 if right else 1
    f.line([(c1 - 26, 171), (c1 + 26, 171)], SEG, 2.2)
    f.poly([(c1 + s1 * 2, 163), (c1 + s1 * 2, 179), (c1 + s1 * 14, 171)], SEG)
    for dy in (-4, 4):
        f.line([(c2 - 26, 171 + dy), (c2 + 2 * s1, 171 + dy)], SEG, 2.0)
    f.line([(c2 - s1 * 2, 161), (c2 + s1 * 12, 171), (c2 - s1 * 2, 181)], SEG, 2.2)
    f.line([(c2 + s1 * 12, 171), (c2 + s1 * 26, 171)], SEG, 2.2)
    # pokrętło QNH z podziałką in Hg / hPa, przyciski LS i VV
    qx = X(139)
    f.text(qx - 57, 228, 'in Hg', 14, INK, REGULAR)
    f.text(qx + 58, 228, 'hPa', 14, INK, REGULAR)
    f.d.arc(f.cbox(qx, 270, 96, 96), 238, 302, fill=INK, width=int(1.8 * f.k))
    gs_knob(f, qx, 270, 38)
    gs_key(f, X(103), 384, 54, 34, 'LS', bars='top', size=13)
    gs_key(f, X(183), 384, 54, 34, 'V V', bars='top', size=13)
    # pokrętło trybu ND: LS, VOR, NAV, ARC, PLAN
    mx = X(346)
    for dx, dy, t in [(-87, 2, 'LS'), (-72, -52, 'VOR'), (-1, -80, 'NAV'), (79, -53, 'ARC'), (101, 1, 'PLAN')]:
        f.text(mx + dx, 350 + dy, t, 15, INK, REGULAR)
    for ang in (180, 225, 270, 315, 0):
        a = math.radians(ang)
        tri(f, mx + 50 * math.cos(a), 350 + 50 * math.sin(a), ang + 180, 5.5)
    gs_knob(f, mx, 350, 36, tag='' if right else 'ND_MODE')
    # pokrętło zasięgu ND: 10 … 640, ZOOM
    zx = X(632)
    for dx, dy, t in [(-85, 3, '10'), (-69, -45, '20'), (-31, -73, '40'), (27, -73, '80'), (73, -45, '160'), (87, 3, '320'), (75, 42, '640'), (-92, 42, 'ZOOM')]:
        f.text(zx + dx, 350 + dy, t, 15, INK, REGULAR)
    for ang in (180, 215, 250, 290, 325, 0, 35):
        a = math.radians(ang)
        tri(f, zx + 50 * math.cos(a), 350 + 50 * math.sin(a), ang + 180, 5.5)
    f.fill(f.cbox(zx - 48, 387, 9, 9), TRI)
    gs_knob(f, zx, 350, 36, tag='' if right else 'ND_RANGE')
    return f.result()


# ---------------------------------------------------------------- tył pulpitu (według zdjęć A350)
# Po bokach za panelami radiowymi: z lewej SPEED BRAKE (dźwignia w szczelinie bliżej środka) i PARK BRK,
# z prawej FLAPS (szczelina bliżej środka, ząbki położeń od burty) i drzwi kokpitu. Jednostki – mm,
# lico 200 × 280 (góra obrazu – przód pulpitu).

def slot(f, x, y0, y1, w=9):
    f.fill(f.box(x - w / 2 - 2, y0 - 2, x + w / 2 + 2, y1 + 2), (64, 72, 80), 110, r=4)
    f.fill(f.box(x - w / 2, y0, x + w / 2, y1), (10, 11, 13), 20, r=3)


def rear(right=False):
    f = Face(200, 280, 2.2)
    f.plate(0, 0, 200, 150, screws=True, inset=1.0)
    f.plate(0, 150, 200, 280, screws=True, inset=1.0)
    if not right:
        # SPEED BRAKE: szczelina przy środku pulpitu (x 140), RET z przodu, FULL z tyłu
        slot(f, 140, 22, 132)
        for y, t in [(28, 'RET'), (62, '1/2'), (126, 'FULL')]:
            f.line([(150, y), (162, y)], INK, 0.7)
            f.text(176, y, t, 4.2)
        f.text(70, 98, 'SPEED\nBRAKE', 5.4, INK, BOLD)
        # GND SPLR ARM – zgaszona lampka
        f.fill(f.cbox(48, 40, 26, 18), CAPFACE, 170, r=1)
        f.text(48, 36, 'GND SPLR', 2.6, DIMWHT, BOLD)
        f.text(48, 44, 'ARMED', 2.6, (40, 110, 60), BOLD)
        # PARK BRK: czarna rękojeść (pokrętło 3D) z napisem
        f.fill(f.cbox(62, 205, 52, 64), (38, 44, 50), 100, r=6)
        f.knob(62, 205, 15, dark=True)
        f.text(62, 168, 'PARK BRK', 4.4, INK, BOLD)
        f.text(62, 245, 'ON  ·  OFF', 3.4)
        # L/G GRVTY EXTN: przełącznik pod żółto-czarną osłoną
        f.fill(f.box(118, 228, 188, 262), (230, 196, 40), 200, r=2)
        for i in range(7):
            x = 118 + i * 10
            f.poly([(x, 262), (x + 5, 262), (x + 15, 228), (x + 10, 228)], (20, 20, 20), 200)
        f.fill(f.cbox(153, 245, 24, 18), (26, 28, 30), 210, r=2)
        f.text(153, 214, 'L/G GRVTY EXTN', 3.4, INK, BOLD)
        f.text(153, 180, 'GEAR\nGRAVITY', 3.0)
        f.reset(153, 196, 4.0)
    else:
        # FLAPS: szczelina przy środku (x 60), położenia 0, 1, 2, 3, FULL od strony burty
        slot(f, 60, 18, 138)
        for k, t in enumerate(['0', '1', '2', '3', 'FULL']):
            y = 26 + k * 28
            f.line([(70, y), (84, y)], INK, 0.7)
            f.text(100, y, t, 4.6)
        f.text(150, 98, 'FLAPS', 6.0, INK, BOLD)
        # COCKPIT DOOR: przełącznik i lampki
        f.title(100, 166, 'COCKPIT DOOR', 3.6, wl=40)
        f.toggle(70, 210, 6)
        for y, t in [(192, 'UNLOCK'), (210, 'NORM'), (228, 'LOCK')]:
            f.text(98, y, t, 3.2)
        for y, a, b in [(196, 'FAULT', ''), (226, 'OPEN', '')]:
            f.fill(f.cbox(150, y, 30, 18), CAPFACE, 170, r=1)
            f.text(150, y, a, 3.0, DIMAMB, BOLD)
        f.text(100, 262, 'VIDEO', 3.0)
        f.knob(150, 258, 7, dark=True)
    return f.result()


def center():
    # tył środka pulpitu za panelem ECAM: SURV, ciśnienie hamulców i trym steru, przełączanie systemów
    import math
    f = Face(264, 236, 2.4)
    f.plate(0, 0, 264, 92, screws=True, inset=1.0)
    f.plate(0, 92, 264, 176, screws=True, inset=1.0)
    f.plate(0, 176, 264, 236, screws=True, inset=1.0)
    # SURV: po bokach jasne pokrętła (transponder, TCAS, radar), w środku przyciski z zielonymi paskami
    f.title(132, 9, 'SURV', 3.2, wl=60)
    for x, names in ((30, ['XPDR', 'TCAS', 'WXR']), (234, ['SYS', 'ALT RPTG', 'GAIN'])):
        for j, t in enumerate(names):
            y = 28 + j * 24
            f.knob(x, y, 7)
            f.text(x + (22 if x < 100 else -22), y, t, 2.6)
    lit = (64, 205, 96)
    for j, row in enumerate([['STBY', 'AUTO'], ['TA', 'TA/RA'], ['TERR', 'GPWS']]):
        for i, t in enumerate(row):
            f.keycap(108 + i * 48, 26 + j * 23, 38, 16, t, 2.8, lit=lit if (i + j) % 2 else None)
    # ciśnienie hamulców: okrągły wskaźnik z trzema wskazówkami
    cx, cy, R = 62, 136, 30
    f.disc(cx, cy, R + 4, (20, 22, 24), 80, outline=(150, 156, 160), w=1.2)
    f.disc(cx, cy, R, (238, 238, 232), 120)
    for a in list(range(-60, 61, 20)) + list(range(120, 241, 20)):
        s_, c_ = math.sin(math.radians(a)), math.cos(math.radians(a))
        f.line([(cx + (R - 7) * s_, cy - (R - 7) * c_), (cx + (R - 2) * s_, cy - (R - 2) * c_)], (30, 30, 30), 0.8)
    f.line([(cx, cy), (cx + 11, cy - 17)], (200, 40, 30), 1.4)
    f.line([(cx, cy), (cx - 11, cy + 17)], (30, 30, 30), 1.4)
    f.line([(cx, cy), (cx + 11, cy + 17)], (30, 30, 30), 1.4)
    f.disc(cx, cy, 2.6, (30, 30, 30))
    f.text(cx, cy - 10, 'ACCU', 2.2, (30, 30, 30), BOLD)
    f.text(cx, cy + 10, 'BRAKES', 2.2, (30, 30, 30), BOLD)
    f.text(cx + 52, 104, 'BRAKES\nPRESS', 2.6)
    # trym steru kierunku: okienko, jasne pokrętło, RESET
    f.title(200, 100, 'RUD TRIM', 3.0, wl=18)
    f.window(180, 108, 220, 120, 'L 0.0', (240, 240, 240), 3.2)
    f.knob(200, 142, 11)
    f.text(172, 142, 'NOSE\nL', 2.6)
    f.text(228, 142, 'NOSE\nR', 2.6)
    f.keycap(200, 166, 30, 11, 'RESET', 2.6)
    # przełączanie: ATT HDG, AIR DATA, EIS DMC (CAPT – NORM – F/O)
    f.title(132, 184, 'SWITCHING', 3.0, wl=60)
    for i, t in enumerate(['ATT HDG', 'AIR DATA', 'EIS DMC']):
        x = 50 + i * 82
        f.text(x, 196, t, 2.8)
        f.knob(x, 216, 8, dark=True)
        f.text(x - 19, 228, 'CAPT', 2.2)
        f.text(x, 205, 'NORM', 2.1)
        f.text(x + 19, 228, 'F/O', 2.2)
    return f.result()
