# Panel górny A350 przerysowany ze zdjęcia wzorcowego (plakat panelu, 415 × 739 px): każdy blok, przycisk, pokrętło,
# przełącznik i podpis w swoim miejscu.
#
# Współrzędne elementów są podane w pikselach zdjęcia; zdjęcie jest lekko w perspektywie (dół szerszy, prawa kolumna
# przesunięta), więc każda kolumna ma swoje krawędzie zmierzone na zdjęciu i jest prostowana do stałej szerokości.
# Lico ma 380 × 695 jednostek: lewa kolumna 0–90, środkowa 92–296, prawa 298–380; jednostka v = y zdjęcia − 33.
# Góra obrazu to tył panelu (nad głowami pilotów), dół – strona szyb.

import numpy as np

from lica import (Face, PANEL, INK, LINE, GREEN, YELLOW, AMBER, DIMWHT, DIMAMB, BOLD, GROOVE, K_PB)

WU, HU = 380.0, 695.0
S = 2058 / WU


def _lerp(tab, y):
    ys, xs = zip(*tab)
    return float(np.interp(y, ys, xs))


EDGE_L = [(33, 28), (100, 28), (250, 21), (400, 15), (520, 9), (728, 7)]
B_LC = [(33, 115), (300, 113), (500, 110), (728, 106)]
B_CR = [(33, 321), (370, 322), (500, 330), (728, 342)]
EDGE_R = [(33, 320), (370, 322), (412, 330), (502, 338), (590, 344), (728, 346)]


def tf_left(x, y):
    a, b = _lerp(EDGE_L, y), _lerp(B_LC, y)
    return ((x - a) / (b - a) * 90.0, y - 33.0)


def tf_center(x, y):
    a, b = _lerp(B_LC, y), _lerp(B_CR, y)
    return (92.0 + (x - a) / (b - a) * 204.0, y - 33.0)


def tf_right(x, y):
    a = _lerp(EDGE_R, y)
    wl = _lerp(B_LC, y) - _lerp(EDGE_L, y)
    return (298.0 + (x - a) / wl * 82.0, y - 33.0)


def uv(x, y):
    return (x, y)


# grupy legend zapalanych w scenariuszu uruchamiania kokpitu i legendy (jak w programie)
G_BAT, G_EXT, G_APU, G_FUEL, G_ADIRS, G_LIGHTS, G_SIGNS, G_FIRE = range(8)
L_ON, L_AVAIL, L_FIRE, L_ALIGN = range(4)


def plates(f):
    f.tf = uv
    # tło poza licem (ścięte dolne narożniki) i szczeliny
    f.fill(f.box(0, 0, WU, HU), GROOVE, 40)
    L = [(0, 65), (65, 155), (155, 183), (183, 204), (204, 269), (269, 344), (344, 407), (407, 445), (445, 479), (479, 512), (512, 607), (607, 695)]
    C = [(0, 82), (82, 107), (107, 132), (132, 162), (162, 233), (233, 291), (291, 403), (403, 482), (482, 562), (562, 610), (610, 695)]
    R = [(0, 47), (47, 59), (59, 84), (84, 175), (175, 199), (199, 229), (229, 248), (248, 277), (277, 307), (307, 342), (342, 379), (379, 469), (469, 504), (504, 557), (557, 599), (599, 695)]
    for a, b in L:
        f.plate(0, a, 90, b)
    for a, b in C:
        f.plate(92, a, 296, b)
    for a, b in R:
        f.plate(298, a, 380, b)
    # ciemniejszy pas za tylnymi panelami prawej kolumny i zaślepki w pasie nad OXYGEN
    f.plate(298, 47, 380, 59, screws=False, col=(92, 112, 126))
    for a, b in [(92, 197), (197, 223), (223, 296)]:
        f.plate(a, 82, b, 107, screws=False)
    # ścięte dolne narożniki panelu
    f.poly([(0, 651), (0, HU), (62, HU)], (52, 58, 64), 40)
    f.poly([(WU, 651), (WU, HU), (WU - 62, HU)], (52, 58, 64), 40)


def reset_grid(f, xs, ys, names, letters, nums_x, num0=1, lab=7.2, let=13.2):
    for j, row in enumerate(names):
        for i, n in enumerate(row):
            plug = n is None
            f.reset(xs[i], ys[j], plug=plug)
            if n:
                f.text(xs[i], ys[j] - lab, n, 1.5, lh=1.2)
        f.text(nums_x[0], ys[j], str(num0 + j), 1.9)
        f.text(nums_x[1], ys[j], str(num0 + j), 1.9)
    for i, l in enumerate(letters):
        f.text(xs[i], ys[0] - let, l, 2.0)


def left(f):
    f.tf = tf_left
    # RESET
    f.title(64, 103, 'RESET', 2.4)
    xs = [46, 57.5, 69, 80.5, 92, 103.5]
    reset_grid(f, xs, [119, 134, 150.5, 168], [
        ['PRIM\n1', 'FCDC\n1', 'SLG\n1', 'FWS\nA', 'FWS\nC', None],
        ['FE\n1', 'EMER\nDISP 1', 'ADR\n1', 'SLATS\n1', 'FLAPS\n1', 'FQMS\n1'],
        ['AESU\n1', 'FWS\n1', 'LGERS\n1', 'BSCU\n1', 'HYDS\n1', 'CDS\n1'],
        [None, None, None, None, 'ATC\n1', 'SW\n1'],
    ], 'ABCDEF', (36, 111.5))
    f.text(36, 184, '5', 1.9)
    f.text(111.5, 184, '5', 1.9)
    # CKPT EQPT POWER SUPPLY
    f.title(64, 193.5, 'CKPT EQPT POWER SUPPLY', 2.1)
    xs = [38, 50.5, 63, 75.5, 88, 100.5]
    for i, n in enumerate(['CDS 1', 'MDU 1', 'KCCU 1', 'FCU 1', 'PRINTER', None]):
        f.reset(xs[i], 202, plug=n is None)
        f.text(xs[i], 197.2, n, 1.45)
        f.text(xs[i], 209.5, 'ABCDEF'[i], 1.9)
    f.text(30, 202, '6', 1.9)
    f.text(110, 202, '6', 1.9)
    # CABIN
    f.title(64, 246.5, 'CABIN', 2.4)
    f.pb(53.5, 294, 'FAULT', 'OFF')
    f.text(53.5, 285.5, 'PAX INFO', 1.75)
    f.pb(93, 294, '', 'ON')
    f.text(93, 285.5, 'LAVATORY', 1.75)
    # ADIRS
    f.title(63, 306.5, 'ADIRS', 2.3)
    f.window(57, 310, 69, 313.5)
    for x, y, n in [(33, 317, 'IR 1'), (93.5, 317, 'IR 2'), (62, 326, 'IR 3')]:
        f.text(x, y - 8.3, n, 1.75)
        f.pb(x, y, 'FAULT', 'OFF', group=G_ADIRS, legend=L_ALIGN)
    for x, y in [(31.5, 342), (92, 342), (61, 350)]:
        f.knob(x, y, 6.3)
        f.text(x, y - 9.3, 'NAV', 1.6)
        f.text(x - 11, y - 5.5, 'OFF', 1.5)
        f.text(x + 11.5, y - 5.5, 'ATT', 1.5)
    for x, y, n in [(31.5, 362.5, 'ADR 1'), (60, 366, 'ADR 3'), (92, 361.5, 'ADR 2')]:
        f.text(x, y - 8.3, n, 1.75)
        f.pb(x, y)
    # F/CTL
    f.title(64, 383, 'F/CTL', 2.3)
    for x, n in [(30, 'PRIM 1'), (47.5, 'SEC 1'), (69.5, 'PRIM 2'), (87.5, 'SEC 2')]:
        f.text(x, 389.5, n, 1.6)
        f.pb(x, 398.5)
    f.line([(22, 411.5), (106, 411.5)], LINE, 0.4)
    # ELT | EMER ELEC PWR
    f.line([(61, 444), (61, 476)], LINE, 0.4)
    f.title(36, 446.5, 'ELT', 2.3)
    f.text(30, 452.5, 'ON', 1.5)
    f.guard(33, 462, 13, 10)
    f.text(48.5, 462, 'ARMED', 1.5)
    f.text(35, 472.5, 'TEST / RESET', 1.5)
    f.disc(42, 452, 1.1, (20, 22, 24), 70)
    f.title(84, 444.5, 'EMER ELEC PWR', 2.0)
    f.text(84, 449.5, 'RAT MAN ON', 1.45)
    f.text(70.5, 457.5, 'EMER GEN', 1.5)
    f.pb(71, 465, 'FAULT', 'OFF')
    f.guard(85.5, 464, 10.5, 16, tag='RAT_MAN')
    f.vtext(94.5, 465, 'ON', 1.2)
    # AGNSS | DFDR | RCDR
    for x in (37, 58):
        f.line([(x, 482), (x, 510)], LINE, 0.4)
    f.title(27, 487, 'AGNSS', 2.0)
    f.text(27, 492.5, 'TRIGGER', 1.45)
    f.reset(26.5, 503.5, 3.2)
    f.title(46.5, 487, 'DFDR', 2.0)
    f.text(46.5, 492.5, 'EVENT', 1.45)
    f.reset(46.5, 503.5, 3.2, tag='DFDR_EVENT')
    f.title(69, 487, 'RCDR', 2.0)
    f.text(69, 492.5, 'GND CTL', 1.45)
    f.pb(69.5, 503.5, '', 'ON', tag='RCDR_GND')
    f.vtext(78.5, 503, 'AUTO', 1.1)
    # OXYGEN
    f.line([(79, 516), (79, 542)], LINE, 0.4)
    f.text(45, 517, 'MASK MAN ON', 1.45)
    f.title(66, 517, 'OXYGEN', 2.1)
    f.guard(45, 531, 11, 15, tag='MASK_MAN')
    f.vtext(37.5, 531, 'AUTO', 1.1)
    f.text(66, 525.5, 'PAX', 1.5)
    f.pb(66, 534, '', 'SYS ON')
    f.text(89, 524, 'CREW\nSUPPLY', 1.5)
    f.pb(89, 535, '', 'OFF')
    # MECH CALL, EVAC, CALLS
    f.text(21.5, 552.5, 'MECH CALL', 1.5)
    f.reset(21.5, 564.5, 3.5)
    f.frame(33, 549, 96, 580.5, 1.5, LINE, 0.4)
    f.title(66, 551.5, 'EVAC', 2.8)
    f.text(45, 556.5, 'COMMAND', 1.45)
    f.guard(45, 568, 11.5, 12, tag='EVAC')
    f.text(68, 556.5, 'HORN OFF', 1.45)
    f.reset(68, 566, 3.3)
    f.text(86, 554.5, 'CAPT &\nPURS', 1.45)
    f.toggle(86, 566.5, 4.0)
    f.text(86, 577.5, 'CAPT', 1.45)
    f.title(52, 583.5, 'CALLS', 2.4)
    for x, n in [(16.5, 'PURS'), (32, 'FLT REST'), (47.5, 'ALL'), (63, 'CAB REST')]:
        f.text(x, 591 if n != 'ALL' else 593, n, 1.5)
        f.reset(x, 601 if n != 'ALL' else 603, 3.5)
    f.text(81, 587.5, 'EMER', 1.5)
    f.pb(81, 600, 'CALL', 'ON')
    for x, n in [(30, 'FWD'), (46, 'MID AFT'), (62, 'EXT'), (79, 'AFT')]:
        f.text(x, 618, n, 1.5)
        f.reset(x, 627, 3.5)
    f.line([(15, 639.5), (95, 639.5)], LINE, 0.4)
    # WIPER
    wiper(f, 46.5, 665.5, (79.5, 664), left_side=True)


def wiper(f, x, y, rain, left_side):
    f.title(x, 646.5, 'WIPER', 2.4)
    f.knob(x, y, 6.6)
    f.text(x, y - 11.5, 'OFF', 1.5)
    f.text(x - 17, y - 7.5, 'INTMT\nSLOW', 1.45)
    f.text(x + 15, y - 7.5, 'SLOW', 1.45)
    f.text(x - 18, y + 9.5, 'INTMT\nMEDIUM', 1.45)
    f.text(x + 15, y + 6.5, 'FAST', 1.45)
    f.text(x + 1, y + 16.5, 'INTMT\nFAST', 1.45)
    f.text(rain[0], rain[1] - 10, 'RAIN\nRPLNT', 1.5)
    f.reset(rain[0], rain[1], 3.6)


def center(f):
    f.tf = tf_center
    # głośnik
    f.disc(140, 104, 10.5, (176, 186, 192), 150)
    for rr in (2.5, 5.0, 7.5):
        for k in range(int(rr * 3)):
            a = 2 * np.pi * k / int(rr * 3)
            f.disc(140 + rr * np.cos(a), 104 + rr * np.sin(a), 0.55, (90, 100, 108), 110)
    # OXYGEN · SVCE INT · ELEC · BAT · TOWING ON BAT · COM
    for x in (140, 164, 185, 248, 286):
        f.line([(x, 143), (x, 163)], LINE, 0.4)
    f.title(128, 145.5, 'OXYGEN', 2.0)
    f.text(128, 150.5, 'TMR RESET', 1.45)
    f.pb(128, 157, '', 'ON', size=11.5)
    f.text(152, 148.5, 'SVCE INT\nOVRD', 1.45)
    f.pb(152, 157, '', 'ON', size=11.5)
    f.title(174.5, 145.5, 'ELEC', 2.0)
    f.text(174.5, 150.5, 'REMOTE C/B CTL', 1.3)
    f.pb(174.5, 157, '', 'ON', size=11.5)
    f.knob(206, 154, 6.6)
    f.text(206, 145, 'OFF', 1.45)
    f.text(191, 150.5, 'EMER 1', 1.4)
    f.text(191, 159, 'EMER 2', 1.4)
    f.text(218, 149, '1', 1.4)
    f.text(218, 160, '2', 1.4)
    f.title(226, 145.5, 'BAT', 2.0)
    f.window(224, 151, 240, 158, '28.0', (80, 230, 100), 2.4)
    f.title(267, 145.5, 'TOWING ON BAT', 2.0)
    f.text(267, 150.5, 'POWER', 1.45)
    f.pb(267, 157, '', 'ON', size=11.5)
    f.title(300, 145.5, 'COM', 2.0)
    f.pb(300, 156, '', 'OFF', size=11.5)
    # ENG · APU
    for x in (156, 179, 201, 225, 240):
        f.line([(x, 168), (x, 193)], LINE, 0.4)
    f.title(140, 168.5, 'ENG', 2.0)
    f.text(140, 173.5, 'FADEC GND PWR', 1.4)
    f.text(131.5, 177.5, '1', 1.35)
    f.text(148, 177.5, '2', 1.35)
    f.pb2(140, 184.5, size=11.5, top='', bot='ON')
    f.text(168, 174.5, 'HP FUEL\nSOV OPEN', 1.4)
    f.pb(168, 184, '', 'ON', size=11.5)
    f.text(190, 174.5, 'CKPT DOOR\nLOCKING SYS', 1.3)
    f.pb(190, 184, '', 'OFF', size=11.5)
    f.title(213, 171.5, 'APU', 2.0)
    f.text(213, 176, 'FUEL BOOST', 1.4)
    f.pb(213, 184, '', 'ON', size=11.5)
    # oświetlenie kabiny (kopuła)
    f.disc(208, 233, 15.5, (24, 26, 30), 60)
    f.disc(208, 233, 13.0, (42, 46, 52), 90)
    f.disc(208, 229, 8.5, (176, 180, 182), 200)
    f.disc(206.5, 227.5, 4.0, (214, 216, 218), 215)
    # FIRE
    f.frame(117, 270, 318, 322.5, 4.5)
    f.vtext(122.5, 289, 'FIRE', 2.4)
    f.vtext(314.5, 289, 'FIRE', 2.4)
    f.title(148, 273.5, 'ENG 1', 2.6)
    f.fire(148, 291, 40, 25, G_FIRE, L_FIRE, tag='FIRE_ENG1')
    f.title(216, 282, 'APU', 2.6)
    f.fire(216, 298.5, 40, 24, G_FIRE, L_FIRE, tag='FIRE_APU')
    f.title(284, 271.5, 'ENG 2', 2.6)
    f.fire(284, 289, 40, 25, G_FIRE, L_FIRE, tag='FIRE_ENG2')
    for x, n, tg in [(136, 'AGENT 1', 'AGENT_E1'), (160, 'AGENT 2', 'AGENT2_E1'), (248, 'AGENT', 'AGENT_APU'), (272, 'AGENT 1', 'AGENT_E2'), (296, 'AGENT 2', 'AGENT2_E2')]:
        f.text(x, 307, n, 1.5)
        f.pb(x, 316, 'SQUIB', 'DISCH', size=11.5, tag=tg)
    f.frame(172, 296, 194, 323, 1.2, LINE, 0.4)
    f.text(183, 301.5, 'TEST', 1.6)
    f.reset(183, 315.5, 3.4)
    f.line([(260, 284), (260, 321)], LINE, 0.4)
    # HYD
    f.frame(117, 324.5, 318, 362, 4.5)
    f.vtext(122, 343, 'HYD', 2.4)
    f.vtext(314.5, 343, 'HYD', 2.4)
    for xg, xy, xe, n in [(153, 192, 172, 'ENG 1'), (244, 282, 262, 'ENG 2')]:
        f.tag(xg, 330, 'GREEN', GREEN, 2.0)
        f.text(xe, 330, n, 1.5)
        f.tag(xy, 330, 'YELLOW', YELLOW, 2.0)
        for x, c in [(xg, GREEN), (xy, YELLOW)]:
            f.poly([(x - 1.6, 334.5), (x + 1.6, 334.5), (x, 337.5)], c)
    for xs, xp in [(145, 159), (184, 198.5), (237.5, 251.5), (277, 291)]:
        f.text(xs, 341.5, 'SUPPLY', 1.5)
        f.guard(xs, 350.5, 12.5, 13)
        f.text(xp, 341.5, 'PUMP', 1.5)
        f.pb(xp, 350.5, size=12)
    # FUEL
    f.frame(117, 363.5, 318, 432.5, 4.5)
    f.vtext(122, 400, 'FUEL', 2.4)
    f.vtext(316, 400, 'FUEL', 2.4)
    for x, n in [(144, '1'), (291, '2')]:
        f.ring(x, 368, 2.6, INK, 0.4)
        f.text(x, 368, n, 2.0)
    # linie przepływu
    f.line([(144, 371), (144, 383), (291, 383), (291, 371)], GREEN, 0.5)
    f.frame(193, 367.5, 215, 382, 0.6, GREEN, 0.4)
    f.frame(222, 365, 243, 377.5, 0.6, GREEN, 0.4)
    f.text(204, 370, 'CROSSFEED A', 1.4)
    f.pb(204, 377.5, '', 'OPEN', size=11)
    f.text(231, 362.5, 'CROSSFEED B', 1.4)
    f.pb(231, 371.5, '', 'OPEN', size=11)
    f.frame(127.5, 387.5, 160, 407.5, 0.8, LINE, 0.4)
    f.frame(270, 387.5, 304, 407.5, 0.8, LINE, 0.4)
    f.line([(166, 386), (166, 410)], LINE, 0.4)
    f.line([(264, 386), (264, 410)], LINE, 0.4)
    f.text(143.5, 386.5, 'L TK', 1.5)
    f.text(287, 386.5, 'R TK', 1.5)
    for x, n in [(135, 'MAIN'), (150, 'STBY'), (284, 'MAIN'), (299, 'STBY')]:
        f.text(x, 391, n, 1.35)
    f.pb2(142.5, 398.5, size=12, top='FAULT', bot='OFF', group=G_FUEL, legend=L_ON)
    f.pb2(291.5, 398.5, size=12, top='FAULT', bot='OFF', group=G_FUEL, legend=L_ON)
    f.text(180, 388, 'L', 1.6)
    f.pb(180, 397, group=G_FUEL, legend=L_ON, size=12)
    f.text(218, 386.5, 'CTR TK\nXFR', 1.4)
    f.pb(218, 400, '', 'AUTO', size=12)
    f.vtext(228.5, 400, 'MAN', 1.1)
    f.text(253, 388, 'R', 1.6)
    f.pb(253, 397, group=G_FUEL, legend=L_ON, size=12)
    for x, n in [(151, 'L OUTR XFR'), (285, 'R OUTR XFR')]:
        f.text(x, 409.5, n, 1.35)
        f.pb(x, 418.5, '', 'OPEN', size=12)
    f.frame(136, 404, 168, 428, 0.8, GREEN, 0.4)
    f.frame(268, 404, 300, 428, 0.8, GREEN, 0.4)
    f.line([(143.5, 407.5), (143.5, 404)], GREEN, 0.5)
    f.line([(287, 407.5), (287, 404)], GREEN, 0.5)
    # ELEC
    f.frame(117, 440, 320, 512.5, 4.5)
    f.vtext(121, 482, 'ELEC', 2.4)
    f.vtext(319, 482, 'ELEC', 2.4)
    for x, n in [(131, 'BAT 1'), (149, 'BAT EMER 1'), (167, 'BAT EMER 2'), (186, 'BAT 2')]:
        f.text(x, 447, n, 1.45)
        f.pb(x, 456.5, '', 'OFF', size=12.5, group=G_BAT if n in ('BAT 1', 'BAT 2') else 255, legend=L_ON,
             tag={'BAT 1': 'BAT1', 'BAT 2': 'BAT2'}.get(n, ''))
    f.text(219, 444.5, 'BUS 1 & 2\nISOL', 1.45)
    f.pb(219, 457, '', 'OFF', size=12.5)
    f.text(241, 448, 'ELM', 1.5)
    f.pb(241, 457, '', 'OFF', size=12.5)
    f.text(262, 448, 'PAX SYS', 1.5)
    f.pb(262, 457, '', 'OFF', size=12.5)
    f.text(277, 448, 'GALLEY', 1.5)
    f.pb(277.5, 457, '', 'OFF', size=12.5)
    f.title(305, 444, 'COMMERCIAL', 1.6)
    f.text(298, 448.5, '1', 1.45)
    f.text(312, 448.5, '2', 1.45)
    f.pb2(305, 457, size=12.5, top='', bot='OFF')
    # szyny i linie przepływu
    bus_y = 468
    for x, n in [(140, 'AC 1A BUS'), (183, 'AC 1B BUS'), (259, 'AC 2B BUS'), (305, 'AC 2A BUS')]:
        f.tag(x, bus_y, n, INK, 1.5)
    f.line([(126, 476.5), (316, 476.5)], GREEN, 0.5)
    for x in (140, 183, 259, 305):
        f.line([(x, 471), (x, 476.5)], GREEN, 0.5)
    for x0, xg, x1, n in [(126, 141, 135, '1A'), (175, 190, 185, '1B'), (253, 268, 260, '2B'), (302, 317, 311, '2A')]:  # GEN 1A … 2A
        f.line([(x0, 476.5), (x0, 484)], GREEN, 0.5)
        f.text(x1, 479.5, n, 1.55)
        f.text(x0, 483.5, 'DRIVE', 1.4)
        f.guard(x0, 492, 12, 13)
        f.text(xg, 484, 'GEN', 1.4)
        f.pb(xg, 491.5, size=12, tag='GEN' + n)
    f.text(219, 467.5, 'BUS TIE', 1.45)
    f.pb(219, 480.5, '', 'OFF', size=12.5)
    f.vtext(229, 480.5, 'AUTO', 1.1)
    for x, n in [(158, 'EXT 1'), (206, 'APU GEN'), (284, 'EXT 2')]:
        f.line([(x, 476.5), (x, 492)], GREEN, 0.5)
        f.text(x, 491, n, 1.45)
        ext = n.startswith('EXT')
        f.pb(x, 500, 'AVAIL' if ext else 'FAULT', 'ON' if ext else 'OFF', size=12.5, group=G_EXT if ext else 255, legend=L_ON,
             topcol=(40, 110, 60) if ext else DIMAMB, tag=n.replace(' ', '_'))
    # AIR
    f.frame(117, 517, 320, 592, 4.5)
    f.vtext(121, 558, 'AIR', 2.4)
    f.vtext(319, 558, 'AIR', 2.4)
    f.text(152, 521, 'PACK 1', 1.55)
    f.pb(152, 529.5, tag='PACK1')
    f.text(286, 521, 'PACK 2', 1.55)
    f.pb(286, 529.5, tag='PACK2')
    f.text(182, 521.5, 'AIR FLOW\nSELECTOR', 1.45)
    f.knob(182, 536.5, 6.4)
    f.text(168.5, 533, 'LO', 1.45)
    f.text(196, 533, 'HI', 1.45)
    f.text(169, 546.5, 'MAN', 1.45)
    for x, n in [(220, 'COCKPIT'), (259, 'CABIN')]:
        f.text(x, 523.5, n, 1.55)
        f.knob(x, 536.5, 6.4)
        f.text(x - 11, 544.5, 'COLD', 1.4)
        f.text(x + 11, 544.5, 'HOT', 1.4)
    f.text(220, 549, 'SELECTED', 1.35)
    f.text(259, 549, 'PURS SEL', 1.35)
    f.text(310, 536, 'WINDSHIELD\nDEFOG', 1.35)
    f.pb(311, 551.5, '', 'ON', size=12)
    # linie przepływu powietrza
    f.line([(152, 535), (152, 560), (286, 560), (286, 535)], GREEN, 0.5)
    f.ring(237, 556.5, 1.6, GREEN, 0.45)
    for x in (152, 206, 286):
        f.line([(x, 560), (x, 568)], GREEN, 0.5)
    f.text(174, 563, 'HOT AIR 1', 1.45)
    f.pb(174, 573)
    f.text(152, 571.5, 'ENG 1 BLEED', 1.45)
    f.pb(152, 582.5, tag='ENG1_BLEED')
    f.text(206, 570.5, 'APU BLEED', 1.45)
    f.pb(206, 581.5, tag='APU_BLEED')
    f.knob(238, 573.5, 6.6)
    f.text(238, 562.5, 'AUTO', 1.45)
    f.text(223, 566, 'CLOSE', 1.45)
    f.text(253, 566, 'OPEN', 1.45)
    f.text(267, 563, 'HOT AIR 2', 1.45)
    f.pb(267, 573)
    f.text(288, 571.5, 'ENG 2 BLEED', 1.45)
    f.pb(288, 582.5, tag='ENG2_BLEED')
    f.text(311, 566.5, 'RAM AIR', 1.45)
    f.pb(311.5, 580, '', 'ON', size=12)
    f.frame(304.5, 573, 318.5, 588, 0.6, (190, 196, 200), 0.6)
    # ANTI ICE
    f.title(166, 601.5, 'ANTI ICE', 2.3)
    f.text(124, 614.5, 'WING', 1.5)
    f.pb(124, 623.5, 'FAULT', 'ON', size=12)
    f.text(174, 608, 'ENG', 1.5)
    f.text(167, 613, '1', 1.45)
    f.text(181, 613, '2', 1.45)
    f.pb2(174, 624, size=12.5, top='FAULT', bot='ON')
    f.text(207, 609, 'PROBE &\nWINDOW HEAT', 1.4)
    f.pb(207, 624, '', 'ON', size=12)
    f.vtext(216.5, 624, 'AUTO', 1.1)
    f.line([(223, 604), (223, 640)], LINE, 0.4)
    # CABIN PRESS
    f.title(274, 599.5, 'CABIN PRESS', 2.3)
    f.title(247, 605.5, 'CABIN ALT', 1.45, wl=6)
    f.title(292, 605.5, 'CABIN V/S', 1.45, wl=5)
    f.text(236, 612, 'TGT', 1.45)
    f.knob(236, 626.5, 5.8, tag='CAB_ALT')
    f.text(226, 617, 'DEC', 1.35)
    f.text(246, 617, 'INC', 1.35)
    f.text(255, 616.5, 'MODE', 1.45)
    f.pb(255, 626.5, '', 'MAN', size=12, tag='CAB_MODE')
    f.vtext(263.5, 626.5, 'AUTO', 1.05)
    f.line([(269.5, 610), (269.5, 640)], LINE, 0.4)
    f.text(280, 616.5, 'MODE', 1.45)
    f.pb(280, 626.5, '', 'MAN', size=12)
    f.vtext(288.5, 626.5, 'AUTO', 1.05)
    f.text(302, 612, 'TGT', 1.45)
    f.knob(302, 626.5, 5.8)
    f.text(293, 620, 'UP', 1.35)
    f.text(294, 637, 'DN', 1.35)
    f.text(323, 613.5, 'DITCHING', 1.45)
    f.pb(324, 627, '', 'ON', size=12, tag='DITCHING')
    # EXT LT
    f.title(163, 647, 'EXT LT', 2.3, wl=26)
    for x, y, n, top, right, g in [
        (124, 667, 'STROBE', 'ON', 'AUTO', 255), (149, 668, 'BEACON', 'ON', None, G_LIGHTS), (174, 667, 'NAV', '1', '2', G_LIGHTS),
        (149, 701, 'WING', 'ON', None, 255), (174, 701, 'LDG', 'ON', None, 255), (198, 701, 'NOSE', 'T.O', 'TAXI', 255),
    ]:
        f.text(x, y - 15, n, 1.55)
        f.text(x, y - 9.5, top, 1.45)
        f.toggle(x, y, 4.4, group=g, tag=n.replace('.', ''))
        if right:
            f.text(x + 11.5, y, right, 1.45)
        f.text(x, y + 11, 'OFF', 1.45)
    f.text(196, 651.5, 'LOGO', 1.55)
    f.text(196, 656.5, 'ON', 1.45)
    f.knob(196, 667, 4.6, dark=True, tag='LOGO')
    f.text(209.5, 667, 'AUTO', 1.45)
    f.text(196, 678.5, 'OFF', 1.45)
    f.line([(214, 645), (214, 692)], LINE, 0.4)
    # APU
    f.line([(238, 650), (238, 726)], LINE, 0.4)
    f.title(226, 646.5, 'APU', 2.4)
    f.text(226, 656.5, 'MASTER SW', 1.5)
    f.pb(226, 667.5, 'FAULT', 'ON', size=12.5, group=G_APU, legend=L_ON, tag='APU_MASTER')
    f.text(226, 689, 'START', 1.5)
    f.pb(226, 703, '', 'ON', size=12.5, group=G_APU, legend=L_AVAIL, tag='APU_START')
    f.line([(214, 645), (238, 645)], LINE, 0.4)
    # INT LT
    f.title(285, 645, 'INT LT', 2.3, wl=22)
    f.text(248.5, 652.5, 'STBY\nCOMPASS\n& EYE REF', 1.4)
    f.toggle(248.5, 667, 4.4)
    f.text(261, 666, 'ICE\nIND', 1.4)
    f.text(248.5, 678, 'OFF', 1.45)
    f.text(276, 654.5, 'ANN LT\nTEST', 1.45)
    f.toggle(276, 667, 4.4)
    f.text(288.5, 667, 'BRT', 1.45)
    f.text(276, 678, 'DIM', 1.45)
    # SIGNS
    f.line([(240, 682), (320, 682)], LINE, 0.4)
    f.title(289, 681.5, 'SIGNS', 2.3, wl=16)
    f.text(251.5, 688.5, 'SEAT BELTS', 1.5)
    f.text(250, 694.5, 'ON', 1.45)
    f.toggle(250, 702, 4.4, group=G_SIGNS, tag='SEAT_BELTS')
    f.text(262.5, 702, 'AUTO', 1.45)
    f.text(250, 713, 'OFF', 1.45)
    f.text(324, 684, 'EMER\nEXIT LT', 1.45)
    f.text(324, 692.5, 'ON', 1.45)
    f.toggle(325, 701, 4.4, tag='EMER_EXIT_LT')
    f.text(335.5, 701, 'ARM', 1.45)
    f.text(325, 711.5, 'OFF', 1.45)


def right(f):
    f.tf = tf_right
    f.title(354, 104, 'CKPT DOOR CTL', 2.2)
    f.disc(345, 111, 0.9, (24, 26, 28), 70)
    f.disc(365, 111, 0.9, (24, 26, 28), 70)
    # RESET
    f.title(352, 119.5, 'RESET', 2.2)
    xs = [324, 335, 347, 358, 369.5, 381]
    reset_grid(f, xs, [134.5, 150.5, 167.5, 184], [
        ['PRIM\n2', 'FCDC\n2', None, 'FWS\nB', None, None],
        ['FE\n2', 'EMER\nDISP 2', 'ADR\n2', 'SLATS\n2', 'FLAPS\n2', 'FQMS\n2'],
        ['AESU\n2', 'FWS\n2', 'LGERS\n2', 'BSCU\n2', 'HYDS\n2', 'CDS\n2'],
        ['OIS\nAVNCS', 'CIDS &\nSMOKE', None, None, 'DOCS', 'SW\n2'],
    ], 'RS    ', (316, 390), lab=6.6, let=11.2)
    f.text(316, 203, '5', 1.9)
    f.text(390, 203, '5', 1.9)
    f.title(353, 211, 'CKPT EQPT POWER SUPPLY', 2.1)
    xs = [329, 341, 353.5, 366, 378, 390.5]
    for i, n in enumerate(['CDS 2', 'MDU 2', 'KCCU 2', None, None, None]):
        f.reset(xs[i], 220, plug=n is None)
        f.text(xs[i], 215, n, 1.45)
        f.text(xs[i], 228, 'RSTUVW'[i], 1.9)
    f.text(321, 220, '6', 1.9)
    f.text(398, 220, '6', 1.9)
    # CVR
    f.title(361, 239, 'CVR', 2.2)
    f.text(335, 245, 'TEST', 1.45)
    f.reset(335, 251.5, 3.4, tag='CVR_TEST')
    f.fill(f.cbox(361, 252, 13, 13), (150, 140, 120), 200, r=1.0)
    f.disc(361, 252, 5.2, (60, 56, 50), 160)
    f.disc(361, 252, 3.6, (18, 18, 20), 60)
    f.vtext(372.5, 252, 'HEADSET', 1.05, gap=1.3)
    f.text(390, 245, 'ERASE', 1.45)
    f.reset(390, 251.5, 3.4, tag='CVR_ERASE')
    # SURV
    f.title(364, 287, 'SURV', 2.2)
    f.text(339, 293, 'STANDBY', 1.45)
    f.pb(339, 301, '', 'ON', size=12)
    f.text(358, 293, 'T.O SURV', 1.45)
    f.pb(358, 301, '', 'ON', size=12)
    # OIS
    f.title(364, 311, 'OIS', 2.2)
    for x, n in [(340, 'GND DATA\nTO AVNCS'), (360, 'CAB DATA\nTO OIS'), (380, 'GATELINK')]:
        f.text(x, 319.5, n, 1.35)
        f.pb(x, 329.5, '', 'ON', size=12)
    # GND HYD
    f.title(366, 343, 'GND HYD', 2.2)
    f.tag(346, 350.5, 'GREEN', GREEN, 1.5)
    f.text(361, 350.5, 'ELEC PMP', 1.35)
    f.tag(382, 350.5, 'YELLOW', YELLOW, 1.5)
    f.text(397, 350.5, 'ELEC PMP', 1.35)
    f.vtext(339.5, 363, 'AUTO', 1.05)
    f.pb2(355, 363.5, size=12, top='FAULT', bot='ON')
    f.vtext(373.5, 363, 'AUTO', 1.05)
    f.pb2(389, 363.5, size=12, top='FAULT', bot='ON')
    # F/CTL
    f.title(373, 382, 'F/CTL', 2.2)
    for x, n in [(343, 'PRIM 3'), (363, 'SEC 3')]:
        f.text(x, 390, n, 1.5)
        f.pb(x, 399.5, size=12)
    # CARGO AIR COND
    f.title(377, 415, 'CARGO AIR COND', 2.2)
    for x in (366, 392):
        f.line([(x, 420), (x + 3, 498)], LINE, 0.4)
    for x, n in [(353, 'FWD\nISOL VALVES'), (379, 'AFT\nISOL VALVES'), (405, 'BULK\nISOL VALVES')]:
        f.text(x, 424.5, n, 1.35)
        f.pb(x, 435, size=12)
    for x, n in [(354, 'FWD'), (405, 'BULK')]:
        f.text(x, 447, 'TEMP REGUL', 1.35)
        f.knob(x, 460, 5.8)
        f.text(x - 7.5, 467.5, 'C', 1.35)
        f.text(x + 7.5, 467.5, 'H', 1.35)
        f.text(x, 472.5, 'OFF', 1.35)
    f.text(406, 480, 'HEATER', 1.45)
    f.pb(406, 489, '', 'OFF', size=12)
    # CARGO SMOKE
    f.title(375, 507.5, 'CARGO SMOKE', 2.2)
    f.text(357, 513, 'AGENT TO FWD', 1.35)
    f.guard(357, 524, 12.5, 13, tag='CARGO_FWD')
    f.pb(378, 524, 'TEST', '', size=12, tag='CARGO_TEST')
    f.text(399, 513, 'AGENT TO AFT', 1.35)
    f.guard(399, 524, 12.5, 13, tag='CARGO_AFT')
    # VENT
    f.title(384, 542.5, 'VENT', 2.2)
    for x, n in [(356, 'AVNCS\nSMOKE'), (378, 'AVNCS\nEXTRACT'), (400, 'COOLG')]:
        f.text(x, 550.5, n, 1.35)
        f.pb(x, 561.5, size=12)
    f.vtext(388.5, 561.5, 'AUTO', 1.05)
    # ENG MAN START · CAB SYS
    f.line([(390, 594), (390, 628)], LINE, 0.4)
    f.title(369, 594.5, 'ENG', 2.0)
    f.text(369, 599.5, 'MAN START', 1.45)
    f.text(360.5, 604.5, '1', 1.4)
    f.text(377.5, 604.5, '2', 1.4)
    f.frame(352, 607.5, 386, 624, 0.8, LINE, 0.4)
    f.pb2(369, 616, size=12.5, top='', bot='ON')
    f.title(401, 595, 'CAB SYS', 2.0)
    f.text(401, 604.5, 'DSC', 1.45)
    f.pb(401, 615, '', 'OFF', size=12)
    # WIPER
    f.tf = tf_right
    f.title(397, 636.5, 'WIPER', 2.4)
    x, y = 397, 658
    f.knob(x, y, 6.6)
    f.text(x, y - 11.5, 'OFF', 1.5)
    f.text(x - 17, y - 7.5, 'INTMT\nSLOW', 1.45)
    f.text(x + 14, y - 7.5, 'SLOW', 1.45)
    f.text(x - 18, y + 6.5, 'INTMT\nMEDIUM', 1.45)
    f.text(x + 14, y + 6.5, 'FAST', 1.45)
    f.text(x + 1, y + 15, 'INTMT\nFAST', 1.45)
    f.text(363, 648, 'RAIN\nRPLNT', 1.5)
    f.reset(363, 659, 3.6)


def draw():
    f = Face(WU, HU, S)
    plates(f)
    left(f)
    center(f)
    right(f)
    return f.result()


if __name__ == '__main__':
    import sys
    img, nrm, keys = draw()
    out = sys.argv[1] if len(sys.argv) > 1 else 'ovh_test.png'
    img.save(out)
    print(img.size, len(keys))
