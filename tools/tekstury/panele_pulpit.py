# Lica pulpitu środkowego i osłony przeciwsłonecznej A350 rysowane według zdjęć wzorcowych:
#   RMP   – panel radiowy (wyświetlacz z częstotliwościami VHF, klawisze CALL, pokrętła głośności, klawiatura),
#   KCCU  – klawiatura z kulką (kapitan: kulka od burty po lewej, klawiatura numeryczna po prawej; p. oficer – odwrotnie),
#   ECP   – panel sterowania ECAM (z przodu) i panel ENG z ENG MASTER 1/2 i ENG START (z tyłu),
#   EFIS  – panel EFIS przed pilotem (QNH, przyciski danych ND, przełączniki trybu i zasięgu ND),
#   FCU   – panel autopilota (okienka SPD, HDG, ALT, V/S, pokrętła i przyciski AP).
# Góra obrazu: na pulpicie – przód (ku ekranom), na osłonie – góra.

from lica import (Face, PANEL, INK, LINE, GREEN, AMBER, CYAN, KEY, KEYTXT, BOLD, REGULAR, NARROW, RED,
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
    f.knob(135, 182, 12)
    f.text(116, 168, 'CRANK', 2.6)
    f.text(135, 162, 'NORM', 2.6)
    f.text(156, 168, 'IGN\nSTART', 2.4)
    f.text(135, 222, 'MODE', 2.6)
    return f.result()


# ---------------------------------------------------------------- EFIS

def efis():
    f = Face(245, 100, 3.0)
    f.plate(0, 0, 245, 100, screws=False, inset=0.8)
    screws4(f, 5, 2.4)

    def k(x, y, s, w=18, h=10, size=2.6):
        f.keycap(x, y, w, h, s, size)

    k(40, 10, 'TAXI')
    k(62, 10, '')
    f.frame(10, 18, 92, 82, 3, LINE, 0.5)
    f.window(18, 22, 84, 46, '', emit=True)
    f.text(28, 27, 'QNH', 2.6, INK, REGULAR)
    f.text(52, 37, '1013', 8.5, INK, REGULAR)
    f.text(24, 57, 'in Hg', 2.6)
    f.text(64, 57, 'hPa', 2.6)
    f.line([(36, 56), (44, 53), (52, 56)], INK, 0.4)
    f.knob(44, 69, 8.5, dark=True)
    k(40, 91, 'LS')
    k(62, 91, 'VV')
    f.frame(108, 4, 238, 52, 3, LINE, 0.5)
    for i in range(5):
        x = 122 + i * 25.5
        k(x, 12, '', 18, 8, 2.8)
        k(x, 45, '', 18, 8, 2.8)
        f.line([(x - 3.5, 10.5), (x, 13.5), (x + 3.5, 10.5)], KEYTXT, 0.5)
        f.line([(x - 3.5, 46.5), (x, 43.5), (x + 3.5, 46.5)], KEYTXT, 0.5)
    f.fill(f.box(112, 20, 234, 37), (14, 16, 18), 70, r=1)
    for i, s in enumerate(['CSTR', 'WPT', 'VORD', 'NDB', 'ARPT']):
        f.text(122 + i * 25.5, 24.5, s, 2.6, INK, REGULAR)
    f.line([(115, 32.5), (129, 32.5)], INK, 0.4)
    f.poly([(120, 30.5), (120, 34.5), (124, 32.5)], INK)
    for i, s in enumerate(['', 'WX', 'TERR', 'TRAF', '']):
        f.text(122 + i * 25.5, 32.5, s, 2.6, INK, REGULAR)
    # tryb i zasięg ND
    f.knob(140, 76, 8)
    for x, y, s in [(124, 76, 'LS'), (126, 66, 'VOR'), (140, 60, 'NAV'), (154, 66, 'ARC'), (160, 76, 'PLAN')]:
        f.text(x, y, s, 2.4)
    f.disc(151, 63, 0.9, GREEN)
    f.knob(205, 76, 8)
    for x, y, s in [(185, 86, 'ZOOM'), (186, 76, '10'), (189, 67, '20'), (198, 61, '40'), (212, 61, '80'), (222, 66, '160'), (226, 76, '320'), (225, 86, '640')]:
        f.text(x, y, s, 2.4)
    return f.result()


# ---------------------------------------------------------------- FCU

def fcu():
    f = Face(700, 115, 2.6)
    f.plate(0, 0, 700, 115, screws=False, inset=1.0)

    def k(x, y, s, w=30, h=15, size=3.6, lit=None):
        f.keycap(x, y, w, h, s, size)
        f.line([(x - w * 0.3, y + h * 0.34), (x + w * 0.3, y + h * 0.34)], (70, 200, 90), 0.6)

    def win(x, w, label, val, unit=''):
        f.text(x, 9, label, 3.2)
        f.window(x - w / 2, 14, x + w / 2, 40, '', emit=True)
        f.text(x, 28, val, 9, (238, 240, 242), REGULAR)
        if unit:
            f.text(x + w / 2 + 6, 28, unit, 2.8)

    k(32, 30, 'SPD\nMACH', 30, 18, 3.2)
    win(92, 64, 'SPD', '250')
    f.knob(92, 78, 15, dark=True)
    k(160, 30, 'HDG V/S\nTRK FPA', 34, 18, 2.8)
    win(222, 64, 'HDG', '360')
    f.knob(222, 78, 15, dark=True)
    k(282, 82, 'LOC', 32, 16)
    f.line([(305, 6), (305, 108)], (80, 96, 108), 0.8)
    k(332, 30, 'AP1', 34, 18)
    k(380, 30, 'AP2', 34, 18)
    k(356, 70, 'A/THR', 38, 18)
    f.line([(406, 6), (406, 108)], (80, 96, 108), 0.8)
    win(472, 88, 'ALT', '10000')
    f.knob(472, 80, 15, dark=True)
    f.text(510, 64, '100', 2.8)
    f.text(510, 96, '1000', 2.8)
    f.toggle(510, 80, 5.5)
    k(430, 82, 'METRIC\nALT', 32, 18, 2.8)
    k(548, 82, 'EXPED', 34, 16)
    k(592, 82, 'APPR', 34, 16)
    f.line([(618, 6), (618, 108)], (80, 96, 108), 0.8)
    win(658, 70, 'V/S   FPA', '-----')
    f.knob(658, 80, 15, dark=True)
    return f.result()
