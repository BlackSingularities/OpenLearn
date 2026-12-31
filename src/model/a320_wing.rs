//! Wnętrze i szczegóły skrzydła A320: keson z dźwigarami, żebrami i podłużnicami (zarazem zbiornik paliwa),
//! instalacja paliwowa, mechanizm slotów w przedniej krawędzi, wnęka pod spoilerami z siłownikami i napędem klap
//! oraz podziały blach, pokrywy i oznaczenia na poszyciu.
//!
//! Układ według zdjęć i rysunków (hale montażu skrzydeł, prowadnice slotów A320 przy żebrach): 27 żeber,
//! 12 prowadnic slotów, napęd klap obrotowymi przekładniami z dźwignią. Wielkości drobnych części są przybliżone.
//! Miejsca na skrzydle: `z` – odległość od osi samolotu (m), `s` – ułamek cięciwy od krawędzi natarcia.

use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec3};

use super::a320::{node, wing_chord, wing_le, wing_pt, wing_te, Part, PlaneState, FLAP_IN, FLAP_OUT, FLAP_S, SLATS, SLAT_S, SPOILERS, SPOILER_S};
use crate::geom::{lin, Mat, MeshBuilder, Piece, F_SHEER};

/// Zdejmowane poszycie lewego skrzydła: górna blacha kesonu i nos za slotami (prawe jest zawsze na miejscu).
pub const N_SKIN: u32 = 400;
/// Paliwo w lewym skrzydle.
const N_FUEL: u32 = 402;
/// Siłowniki spoilerów 1–5 (pary lewy, prawy): cylinder i tłoczysko.
const N_JACK: u32 = 404;
const N_ROD: u32 = 414;

/// Dźwigary: przedni i tylny.
pub const SPAR_F: f32 = 0.15;
pub const SPAR_R: f32 = SPOILER_S;
/// Początek i koniec kesonu.
const Z0: f32 = 1.95;
const Z1: f32 = 16.62;
const RIBS: usize = 27;
/// Prowadnice slotów (przy żebrach) i klap (pod owiewkami).
const SLAT_TRACKS: [f32; 12] = [2.85, 3.65, 4.40, 5.25, 6.9, 8.0, 9.3, 10.5, 12.0, 13.2, 14.7, 16.0];
const FLAP_TRACKS: [f32; 4] = [2.35, 4.86, 8.26, 11.89];

const GREEN: Mat = Mat::new(0xa7bb8c, 0.30);
const GREEN_L: Mat = Mat::new(0xbccba0, 0.32);
const STRINGER: Mat = Mat::new(0x7f9468, 0.30);
const SKIN_IN: Mat = Mat::new(0xc3bd74, 0.28);
const ALU: Mat = Mat::metal(0xb4b9be, 0.55);
const STEEL: Mat = Mat::metal(0x83888d, 0.6);
const DARK: Mat = Mat::new(0x23262a, 0.35);
const CAN: Mat = Mat::new(0x4c8fc4, 0.45);
const HYD_G: Mat = Mat::new(0x4f9a5b, 0.45);
const HYD_B: Mat = Mat::new(0x3f73b5, 0.45);
const HYD_Y: Mat = Mat::new(0xc9a63a, 0.45);
const DUCT: Mat = Mat::new(0xc9c4b4, 0.35);
const ACT: Mat = Mat::new(0x9aa08f, 0.4);
const LINE: Mat = Mat::new(0x6d747c, 0.25);
const WALK: Mat = Mat::new(0x4a525c, 0.2);
const HOOK: Mat = Mat::new(0xe07a1c, 0.4);
const COVER: Mat = Mat::new(0xc4c8cc, 0.4);
const FUEL: Mat = Mat { rgb: [222, 170, 60], gloss: 0.8, flags: F_SHEER };

/// Miejsce w kesonie: `v` = 0 – dolna blacha, 1 – górna.
fn at(z: f32, s: f32, v: f32) -> Vec3 {
    wing_pt(z, s, false).lerp(wing_pt(z, s, true), v)
}
fn chord(z: f32) -> f32 {
    wing_te(z) - wing_le(z)
}
/// Punkt na wysokości `d` metrów nad dolną blachą.
fn over(z: f32, s: f32, d: f32) -> Vec3 {
    wing_pt(z, s, false) + Vec3::Y * d
}

/// Żebro `k`: `t` = 0 – przedni dźwigar, 1 – tylny. Przy kadłubie żebra leżą wzdłuż lotu, dalej prostopadle
/// do tylnego dźwigara.
fn rib(k: usize, t: f32) -> (f32, f32) {
    let zr = Z0 + (Z1 - 0.55 - Z0) * k as f32 / (RIBS - 1) as f32;
    let skew = 0.36 * ((zr - 3.8) / 3.0).clamp(0.0, 1.0);
    let zf = (zr + skew * (SPAR_R - SPAR_F) * chord(zr)).min(Z1);
    (zf + (zr - zf) * t, SPAR_F + (SPAR_R - SPAR_F) * t)
}

/// Zbiera kawałki: na lewe skrzydło i (poza wnętrzem kesonu) jako odbicie na prawe.
struct Out<'a> {
    m: &'a mut MeshBuilder,
    /// Węzeł lewej i prawej strony; brak prawej – część tylko w lewym skrzydle.
    node: (u32, Option<u32>),
}

impl Out<'_> {
    fn on(&mut self, l: u32, r: Option<u32>) {
        self.node = (l, r);
    }
    fn add(&mut self, p: &Piece, mat: Mat) {
        let part = Part::Wing.id();
        self.m.add(p, mat, part | node::bits(self.node.0));
        if let Some(r) = self.node.1 {
            self.m.add(&p.mirrored_z(), mat, part | node::bits(r));
        }
    }
    fn rod(&mut self, a: Vec3, b: Vec3, r: f32, mat: Mat) {
        self.add(&Piece::tube(a, b, r, if r < 0.012 { 6 } else { 14 }), mat);
    }
    fn pipe(&mut self, pts: &[Vec3], r: f32, mat: Mat) {
        for w in pts.windows(2) {
            self.rod(w[0], w[1], r, mat);
        }
    }
    fn block(&mut self, c: Vec3, h: Vec3, mat: Mat) {
        for p in Piece::cuboid(c, h) {
            self.add(&p, mat);
        }
    }
    /// Pas blachy o szerokości `w` wzdłuż linii miejsc na poszyciu (podziały, malowane linie).
    fn strip(&mut self, line: &[(f32, f32)], upper: bool, w: f32, off: f32, mat: Mat) {
        let p = |q: (f32, f32)| wing_pt(q.0, q.1, upper) + Vec3::Y * if upper { off } else { -off };
        let n = line.len();
        let mut pos = Vec::new();
        for i in 0..n {
            let d = p(line[(i + 1).min(n - 1)]) - p(line[i.saturating_sub(1)]);
            let side = Vec3::new(-d.z, 0.0, d.x).normalize_or(Vec3::X) * (w * 0.5);
            pos.extend([p(line[i]) - side, p(line[i]) + side]);
        }
        let idx = (0..n as u32 - 1).flat_map(|i| [2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 2, 2 * i + 1, 2 * i + 3]).collect();
        self.add(&Piece { pos, idx, cols: None }, mat);
    }
    fn span_line(&mut self, a: f32, b: f32, s: f32, upper: bool, w: f32, mat: Mat) {
        let n = ((b - a) / 0.5).ceil() as usize + 1;
        let l: Vec<(f32, f32)> = lin(a, b, n.max(2)).into_iter().map(|z| (z, s)).collect();
        self.strip(&l, upper, w, 0.003, mat);
    }
    fn chord_line(&mut self, z: f32, a: f32, b: f32, upper: bool, w: f32, mat: Mat) {
        let l: Vec<(f32, f32)> = lin(a, b, 8).into_iter().map(|s| (z, s)).collect();
        self.strip(&l, upper, w, 0.003, mat);
    }
    /// Owalna łata na poszyciu (półosie w metrach: wzdłuż rozpiętości i cięciwy).
    fn oval(&mut self, z: f32, s: f32, (rz, rx): (f32, f32), upper: bool, off: f32, mat: Mat) {
        let rows: Vec<Vec<Vec3>> = [1e-3f32, 0.5, 1.0]
            .iter()
            .map(|k| {
                (0..28)
                    .map(|i| {
                        let a = i as f32 / 28.0 * TAU;
                        let zz = z + rz * k * a.cos();
                        // położenie przesunięte razem ze skosem skrzydła
                        let x = wing_chord(z, s).x + rx * k * a.sin();
                        let ss = (x - wing_chord(zz, 0.0).x) / chord(zz);
                        wing_pt(zz, ss, upper) + Vec3::Y * if upper { off } else { -off }
                    })
                    .collect()
            })
            .collect();
        self.add(&Piece::loft(&rows, false), mat);
    }
}

/// Ścianka z ośmiokątnym otworem: `f(u, v)` – punkt ścianki, `hole` – środek i półosie otworu.
pub(crate) fn holed(f: &dyn Fn(f32, f32) -> Vec3, (cu, cv, ru, rv): (f32, f32, f32, f32)) -> (Piece, Vec<Vec3>) {
    let n = 32;
    let mut inner = Vec::new();
    let mut outer = Vec::new();
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        let (c, s) = (a.cos(), a.sin());
        // ośmiokąt: promień do boku pod kątem `a`
        let b = (a + TAU / 16.0).rem_euclid(TAU / 8.0) - TAU / 16.0;
        let k = (TAU / 16.0).cos() / b.cos();
        inner.push(f(cu + ru * k * c, cv + rv * k * s));
        let q = 1.0 / c.abs().max(s.abs());
        let (x, y) = (c * q, s * q);
        outer.push(f(if x > 0.0 { cu + (1.0 - cu) * x } else { cu + cu * x }, if y > 0.0 { cv + (1.0 - cv) * y } else { cv + cv * y }));
    }
    (Piece::loft(&[inner.clone(), outer], false), inner)
}

/// Poszycie, które `a320::wing_pieces` zostawia tutaj: keson, nos za slotami i podłoga wnęki spoilerów.
/// Górne blachy kesonu i nos są na osobnym węźle, żeby lewe skrzydło dało się otworzyć.
pub fn shell(m: &mut MeshBuilder, skin: Mat) {
    let mut o = Out { m, node: (node::STATIC, Some(node::STATIC)) };
    let span = lin(1.9, 16.8, 46);
    let ss = lin(SPAR_F, SPAR_R, 14);
    o.add(&Piece::grid(&span, &ss, |z, s| wing_pt(z, s, false), None).flipped(), skin);
    o.on(N_SKIN, Some(node::STATIC));
    o.add(&Piece::grid(&span, &ss, |z, s| wing_pt(z, s, true), None), skin);
}

/// Krzywa nosa skrzydła za slotem: `u` = 0 – dolna krawędź slotu, 1 – jego górna krawędź.
pub fn nose_curve(z: f32, u: f32) -> Vec3 {
    let (a, c) = (wing_pt(z, SLAT_LOW, false), wing_pt(z, SLAT_S, true) - Vec3::Y * 0.006);
    let b = wing_chord(z, 0.025) + Vec3::Y * 0.022 * chord(z);
    a * (1.0 - u) * (1.0 - u) + b * 2.0 * u * (1.0 - u) + c * u * u
}
/// Dolna krawędź slotu.
pub const SLAT_LOW: f32 = 0.055;

/// Slot od `a` do `b`: zewnętrzne poszycie, wklęsły tył i zaślepki.
pub fn slat(a: f32, b: f32) -> Vec<Piece> {
    let span = lin(a, b, ((b - a) / 0.5).ceil() as usize + 1);
    // obrys zewnętrzny od dolnej krawędzi przez nos do górnej
    let contour = |z: f32, w: f32| {
        let k = w * 2.0 - 1.0;
        if k < 0.0 { wing_pt(z, SLAT_LOW * k * k, false) } else { wing_pt(z, SLAT_S * k * k, true) }
    };
    let back = |z: f32, u: f32| nose_curve(z, u) + Vec3::new(-0.012, 0.0, 0.0) * (1.0 - (2.0 * u - 1.0).powi(2));
    let us = lin(0.0, 1.0, 25);
    let mut v = vec![Piece::grid(&span, &us, contour, None), Piece::grid(&span, &us, back, None)];
    for z in [a, b] {
        v.push(Piece::grid(&us, &[0.0, 1.0], |u, k| back(z, u).lerp(contour(z, u), k), None));
    }
    v
}

pub fn add(m: &mut MeshBuilder) {
    let mut o = Out { m, node: (node::STATIC, None) };
    ribs(&mut o);
    spars(&mut o);
    stringers(&mut o);
    fuel(&mut o);
    leading_edge(&mut o);
    well(&mut o);
    outside(&mut o);
}

/// Żebra: ścianki z otworami między pionowymi usztywnieniami, półki u góry i u dołu. Trzy są pełne – dzielą zbiorniki.
fn ribs(o: &mut Out) {
    for k in 0..RIBS {
        let solid = matches!(k, 0 | 14 | 21 | 26);
        let bays = if k < 9 { 4 } else if k < 20 { 3 } else { 2 };
        let q = |t: f32, v: f32| {
            let (z, s) = rib(k, t);
            let (lo, hi) = (wing_pt(z, s, false) + Vec3::Y * 0.012, wing_pt(z, s, true) - Vec3::Y * 0.012);
            lo.lerp(hi, v)
        };
        for b in 0..bays {
            let (t0, t1) = (b as f32 / bays as f32, (b + 1) as f32 / bays as f32);
            let f = |u: f32, v: f32| q(t0 + (t1 - t0) * u, v);
            if solid {
                o.add(&Piece::grid(&lin(0.0, 1.0, 5), &[0.0, 1.0], f, None), GREEN);
            } else {
                let (p, edge) = holed(&f, (0.5, 0.48, 0.30, 0.29));
                o.add(&p, GREEN);
                // wywinięty brzeg otworu
                let rim = |d: f32| edge.iter().map(|e| *e + Vec3::Z * d).collect::<Vec<_>>();
                o.add(&Piece::loft(&[rim(-0.012), rim(0.012)], false), GREEN_L);
            }
            // pionowe usztywnienie z łbami nitów
            if b > 0 {
                o.rod(q(t0, 0.03) + Vec3::Z * 0.012, q(t0, 0.97) + Vec3::Z * 0.012, 0.011, GREEN_L);
            }
        }
        // półki, do których przykręca się blachy
        for (v, w) in [(0.0, 0.032), (1.0, 0.032)] {
            o.add(&Piece::grid(&lin(0.0, 1.0, 10), &[-w, w], |t, d| q(t, v) + Vec3::Z * d, None), GREEN_L);
        }
        for i in 0..14 {
            for d in [-0.02f32, 0.02] {
                let c = q((i as f32 + 0.5) / 14.0, 1.0) + Vec3::Z * d;
                o.rod(c, c + Vec3::Y * 0.004, 0.006, STEEL);
            }
        }
    }
}

/// Dźwigary: ścianka, półki i pionowe usztywnienia.
fn spars(o: &mut Out) {
    let span = lin(1.9, 16.8, 40);
    o.on(node::STATIC, Some(node::STATIC));
    for (s, dir) in [(SPAR_F, 1.0f32), (SPAR_R, -1.0)] {
        o.add(&Piece::grid(&span, &[0.0, 1.0], |z, v| at(z, s + 0.004 * dir, v), None), GREEN);
        for v in [0.02f32, 0.98] {
            o.add(&Piece::grid(&span, &[0.0, 0.07], |z, d| at(z, s + 0.004 * dir, v) + Vec3::X * d * dir, None), GREEN_L);
        }
        for i in 0..58 {
            let z = 2.1 + i as f32 * 0.25;
            o.rod(at(z, s + 0.004 * dir, 0.04) + Vec3::X * 0.008 * dir, at(z, s + 0.004 * dir, 0.96) + Vec3::X * 0.008 * dir, 0.009, GREEN_L);
        }
    }
    o.on(node::STATIC, None);
}

/// Podłużnice: na dolnej blasze w kesonie, na górnej – zdejmowane razem z nią.
fn stringers(o: &mut Out) {
    let ss = lin(SPAR_F, SPAR_R, 14);
    o.add(&Piece::grid(&lin(1.9, 16.8, 40), &ss, |z, s| over(z, s, 0.008), None), SKIN_IN);
    for i in 1..13 {
        let s = SPAR_F + (SPAR_R - SPAR_F) * i as f32 / 13.0;
        // skrzydło się zwęża – co druga podłużnica kończy się wcześniej
        let end = if i % 2 == 0 { 16.4 } else { 12.4 };
        let span = lin(2.0, end, 32);
        for (upper, dir) in [(false, 1.0f32), (true, -1.0)] {
            o.on(if upper { N_SKIN } else { node::STATIC }, None);
            let base = |z: f32| wing_pt(z, s, upper) + Vec3::Y * 0.010 * dir;
            let h = |z: f32| (0.055 - 0.0018 * z) * dir;
            o.add(&Piece::grid(&span, &[0.0, 1.0], |z, v| base(z) + Vec3::Y * h(z) * v, None), STRINGER);
            o.add(&Piece::grid(&span, &[0.0, 0.028], |z, d| base(z) + Vec3::new(d, h(z), 0.0), None), STRINGER);
        }
    }
    // spód zdejmowanej blachy
    o.on(N_SKIN, None);
    o.add(&Piece::grid(&lin(1.9, 16.8, 40), &ss, |z, s| wing_pt(z, s, true) - Vec3::Y * 0.008, None), SKIN_IN);
    o.on(node::STATIC, None);
}

/// Instalacja paliwowa: pompy, rury przez otwory żeber, odpowietrzenie, czujniki poziomu i samo paliwo.
fn fuel(o: &mut Out) {
    // dwie pompy przy kadłubie, w dolnej blasze: korpus, kosz ssący, silnik
    for s in [0.30f32, 0.44] {
        let c = over(2.22, s, 0.03);
        o.rod(c + Vec3::Y * 0.01, c + Vec3::Y * 0.05, 0.10, ALU);
        o.rod(c + Vec3::Y * 0.05, c + Vec3::Y * 0.21, 0.065, DARK);
        o.rod(c + Vec3::Y * 0.21, c + Vec3::Y * 0.25, 0.045, ALU);
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU;
            let q = c + Vec3::new(a.cos() * 0.083, 0.05, a.sin() * 0.083);
            o.rod(q, q + Vec3::Y * 0.008, 0.007, STEEL);
        }
        let j = at(2.22, 0.37, 0.52);
        o.pipe(&[c + Vec3::Y * 0.23, Vec3::new(c.x, j.y, c.z), Vec3::new(j.x, j.y, j.z + 0.18)], 0.024, ALU);
    }
    // przewód zasilający silnik: od pomp do zaworu odcinającego na przednim dźwigarze nad pylonem
    let mid = |z: f32, s: f32| at(z, s, 0.47);
    let feed = [at(2.40, 0.37, 0.52), mid(3.2, 0.37), mid(4.4, 0.35), mid(5.35, 0.30), mid(5.75, 0.22), mid(5.77, SPAR_F + 0.005)];
    o.pipe(&feed, 0.032, ALU);
    let valve = mid(5.77, SPAR_F + 0.022);
    o.block(valve, Vec3::new(0.05, 0.06, 0.06), ACT);
    o.rod(valve + Vec3::Y * 0.05, valve + Vec3::Y * 0.13, 0.035, DARK);
    // rura tankowania wzdłuż skrzydła i cieńsze odgałęzienia do obu komór
    let run = |a: f32, b: f32, s: f32, v: f32| lin(a, b, ((b - a) / 0.55) as usize + 2).into_iter().map(|z| at(z, s, v)).collect::<Vec<_>>();
    o.pipe(&run(2.1, 13.0, 0.43, 0.50), 0.026, ALU);
    for z in [3.4f32, 6.6, 9.6, 12.95] {
        let p = at(z, 0.43, 0.50);
        o.pipe(&[p, p + Vec3::X * 0.12, over(z, 0.43, 0.06) + Vec3::X * 0.12], 0.018, ALU);
    }
    // odpowietrzenie: u góry, do komory wyrównawczej przy końcu skrzydła
    o.pipe(&run(2.1, 15.0, 0.29, 0.80), 0.021, DUCT);
    for k in 0..RIBS - 5 {
        let z = 0.5 * (rib(k, 0.6).0 + rib(k + 1, 0.6).0);
        // złączki z opaskami i kolorowymi paskami
        for (s, v, r) in [(0.43f32, 0.50f32, 0.033f32), (0.29, 0.80, 0.027)] {
            if z < 12.8 || s < 0.4 {
                let p = at(z, s, v);
                o.rod(p - Vec3::Z * 0.03, p + Vec3::Z * 0.03, r, if k % 3 == 0 { DARK } else { STEEL });
            }
        }
        // czujniki poziomu paliwa: pionowe rurki z przewodem przy dolnej blasze
        if k % 3 == 1 {
            let (a, b) = (at(z, 0.52, 0.08), at(z, 0.52, 0.93));
            o.rod(a, b, 0.016, DARK);
            for v in [0.12f32, 0.5, 0.88] {
                let c = a.lerp(b, v);
                o.rod(c - Vec3::Y * 0.014, c + Vec3::Y * 0.014, 0.022, ALU);
            }
        }
    }
    o.pipe(&run(2.1, 15.2, 0.535, 0.62), 0.006, DARK);
    // zawór upustowy między komorą zewnętrzną a wewnętrzną (na pełnym żebrze)
    let (z, s) = rib(14, 0.72);
    let c = at(z, s, 0.25);
    o.rod(c - Vec3::Z * 0.06, c + Vec3::Z * 0.06, 0.045, ACT);
    o.rod(c + Vec3::Z * 0.06, c + Vec3::Z * 0.09, 0.028, DARK);
    // paliwo: pozioma tafla w komorze wewnętrznej (już częściowo zużyta) i pełna komora zewnętrzna
    o.on(N_FUEL, None);
    for (ka, kb, level) in [(0usize, 14usize, at(5.6, 0.40, 0.62).y), (14, 21, at(12.6, 0.4, 0.97).y)] {
        let us = lin(0.0, 1.0, 60);
        let place = |u: f32, t: f32| {
            let (a, b) = (rib(ka, t), rib(kb, t));
            (a.0 + 0.02 + (b.0 - a.0 - 0.04) * u, a.1)
        };
        let top = |u: f32, t: f32| {
            let (z, s) = place(u, t);
            let (lo, hi) = (over(z, s, 0.012), wing_pt(z, s, true));
            Vec3::new(lo.x, level.clamp(lo.y, hi.y - 0.02), z)
        };
        o.add(&Piece::grid(&us, &lin(0.01, 0.99, 14), top, None), FUEL);
    }
    o.on(node::STATIC, None);
}

/// Oś obrotu slotów – środek łuku ich prowadnic.
fn slat_center(z: f32) -> Vec3 {
    wing_chord(z, 0.18) - Vec3::Y * 0.12 * chord(z)
}

/// Przednia krawędź: nos za slotami, prowadnice z napędem, wał napędowy, przewód ciepłego powietrza i osłony prowadnic.
fn leading_edge(o: &mut Out) {
    let both = (N_SKIN, Some(node::STATIC));
    let us = lin(0.0, 1.0, 16);
    for r in SLATS {
        let span = lin(r.0, r.1, ((r.1 - r.0) / 0.5) as usize + 2);
        o.node = both;
        o.add(&Piece::grid(&span, &us, nose_curve, None), COVER);
        o.add(&Piece::grid(&span, &[SLAT_S, SPAR_F], |z, s| wing_pt(z, s, true) - Vec3::Y * 0.002, None), COVER);
        o.on(node::STATIC, Some(node::STATIC));
        o.add(&Piece::grid(&span, &[SLAT_LOW, 0.10, SPAR_F], |z, s| wing_pt(z, s, false), None), COVER);
        // żeberka nosa z otworami
        for z in lin(r.0 + 0.02, r.1 - 0.02, ((r.1 - r.0) / 0.55) as usize) {
            let f = |u: f32, v: f32| {
                let n = nose_curve(z, v);
                n.lerp(at(z, SPAR_F, v), u)
            };
            let (p, _) = holed(&f, (0.5, 0.5, 0.26, 0.24));
            o.add(&p, GREEN);
        }
        // wał napędowy ze sprzęgłami i przewód odladzania
        let shaft: Vec<Vec3> = span.iter().map(|&z| at(z, 0.136, 0.38)).collect();
        o.pipe(&shaft, 0.014, STEEL);
    }
    let duct: Vec<Vec3> = lin(6.1, 16.6, 22).into_iter().map(|z| at(z, 0.108, 0.70)).collect();
    o.pipe(&duct, 0.030, DUCT);
    for (i, w) in duct.windows(2).enumerate() {
        let c = w[0].lerp(w[1], 0.5);
        o.rod(c - Vec3::Z * 0.02, c + Vec3::Z * 0.02, 0.035, if i % 2 == 0 { ALU } else { STEEL });
    }
    for z in SLAT_TRACKS {
        let c = slat_center(z);
        let k = chord(z);
        let r = 0.150 * k;
        // łukowa szyna na slocie: od jego tyłu do wnętrza kesonu
        o.on(node::SLAT, Some(node::SLAT + 1));
        let arc = |a: f32, r: f32| c + Vec3::new(-(a.to_radians().sin()), a.to_radians().cos(), 0.0) * r;
        let angs = lin(46.0, -4.0, 18);
        for (r0, r1, w, mat) in [(r - 0.026, r + 0.026, 0.008, ALU), (r + 0.020, r + 0.028, 0.024, STEEL), (r - 0.028, r - 0.020, 0.024, STEEL)] {
            for d in [-w, w] {
                o.add(&Piece::grid(&angs, &[r0, r1], |a, q| arc(a, q) + Vec3::Z * d, None), mat);
            }
            for q in [r0, r1] {
                o.add(&Piece::grid(&angs, &[-w, w], |a, d| arc(a, q) + Vec3::Z * d, None), mat);
            }
        }
        // przekładnia z kołem zębatym pod szyną i rolki prowadzące
        o.on(node::STATIC, Some(node::STATIC));
        let g = at(z, 0.130, 0.42);
        let small = (k / 4.2).clamp(0.30, 1.0);
        o.rod(g - Vec3::Z * 0.085, g + Vec3::Z * 0.085, 0.045 * small, ACT);
        o.rod(g - Vec3::Z * 0.020, g + Vec3::Z * 0.020, 0.058 * small, STEEL);
        for a in [8.0f32, 22.0] {
            for q in [r - 0.045, r + 0.042] {
                let p = arc(a, q);
                // przy cienkiej końcówce skrzydła na skrajne rolki nie ma miejsca
                let s = (p.x - wing_chord(z, 0.0).x) / k;
                let fits = p.y - 0.02 > wing_pt(z, s, false).y && p.y + 0.02 < wing_pt(z, s, true).y;
                if p.x < at(z, SPAR_F, 0.5).x && fits {
                    o.rod(p - Vec3::Z * 0.03, p + Vec3::Z * 0.03, 0.015, STEEL);
                }
            }
        }
        // szczelna osłona w zbiorniku, w którą chowa się koniec szyny
        o.on(node::STATIC, None);
        let thick = wing_pt(z, 0.2, true).y - wing_pt(z, 0.2, false).y;
        let r_can = (0.17 * thick).min(0.062);
        let p = at(z, SPAR_F, 0.70);
        let q = at(z, SPAR_F + 0.075, 0.66);
        o.block(p + Vec3::X * 0.006, Vec3::new(0.006, r_can * 1.3, r_can * 1.3), ALU);
        o.rod(p, q, r_can, CAN);
        o.rod(q, q + Vec3::X * 0.02, r_can * 0.7, CAN);
        o.pipe(&[q - Vec3::Y * r_can, q - Vec3::Y * r_can * 1.9], 0.010, ALU);
    }
}

/// Zaczep siłownika spoilera `k` na tylnym dźwigarze i na samej płycie.
fn jack(k: usize) -> (Vec3, Vec3) {
    let z = 0.5 * (SPOILERS[k].0 + SPOILERS[k].1);
    (at(z, SPAR_R + 0.012, 0.30), wing_pt(z, 0.690, true) - Vec3::Y * 0.045)
}

/// Wnęka za tylnym dźwigarem: żeberka, rury hydrauliki, wiązki, napęd klap i siłowniki spoilerów.
fn well(o: &mut Out) {
    o.on(node::STATIC, Some(node::STATIC));
    let spans = [(FLAP_IN.0 + 0.05, FLAP_IN.1), (FLAP_OUT.0, FLAP_OUT.1)];
    for (a, b) in spans {
        let n = ((b - a) / 0.42) as usize;
        for (i, z) in lin(a + 0.08, b - 0.08, n).into_iter().enumerate() {
            let near = FLAP_TRACKS.iter().any(|t| (t - z).abs() < 0.14) || (0..5).any(|k| (jack(k).0.z - z).abs() < 0.12);
            if near {
                continue;
            }
            // żeberko tylnej części: trójkątna blacha z otworem
            let f = |u: f32, v: f32| at(z, SPAR_R + 0.004 + (FLAP_S - SPAR_R - 0.02) * u, 0.05 + (0.62 - 0.42 * u) * v);
            let (p, _) = holed(&f, (0.42, 0.5, 0.24, 0.26));
            o.add(&p, if i % 3 == 0 { GREEN_L } else { GREEN });
        }
        let run = |s: f32, v: f32, wave: f32| {
            lin(a, b, ((b - a) / 0.24) as usize)
                .into_iter()
                .enumerate()
                .map(|(i, z)| at(z, s, v) + Vec3::Y * if i % 4 == 0 { wave } else { 0.0 })
                .collect::<Vec<_>>()
        };
        for (s, v, r, wave, m) in [
            (0.609, 0.74, 0.009, 0.0, HYD_G),
            (0.612, 0.67, 0.009, 0.0, HYD_B),
            (0.616, 0.60, 0.009, 0.0, HYD_Y),
            (0.622, 0.80, 0.007, -0.012, ALU),
            (0.640, 0.30, 0.012, 0.010, DARK),
            (0.652, 0.24, 0.008, -0.010, DARK),
            (0.668, 0.20, 0.008, 0.0, ALU),
            (0.690, 0.15, 0.010, 0.006, ALU),
        ] {
            o.pipe(&run(s, v, wave), r, m);
        }
        // uchwyty rur
        for z in lin(a + 0.2, b - 0.2, ((b - a) / 0.7) as usize) {
            for s in [0.612f32, 0.645] {
                o.block(at(z, s, if s < 0.62 { 0.68 } else { 0.27 }), Vec3::new(0.018, 0.035, 0.007), STEEL);
            }
        }
        // wał napędu klap
        o.pipe(&run(0.633, 0.46, 0.0), 0.017, STEEL);
    }
    // napęd klap przy każdej prowadnicy: przekładnia obrotowa z dźwignią, belka prowadnicy
    for z in FLAP_TRACKS {
        let g = at(z, 0.633, 0.46);
        o.rod(g - Vec3::Z * 0.13, g + Vec3::Z * 0.13, 0.072, ACT);
        for d in [-0.10f32, 0.0, 0.10] {
            o.rod(g + Vec3::Z * (d - 0.012), g + Vec3::Z * (d + 0.012), 0.082, STEEL);
        }
        let e = at(z, FLAP_S - 0.02, 0.25);
        for d in [-0.035f32, 0.035] {
            o.rod(g + Vec3::Z * d, e + Vec3::Z * d, 0.020, ACT);
        }
        o.rod(e - Vec3::Z * 0.05, e + Vec3::Z * 0.05, 0.026, STEEL);
        // okucie na klapie: dwie blachy od noska klapy
        let out = z > FLAP_OUT.0;
        let n = if out { node::FLAP_OUT } else { node::FLAP_IN };
        o.on(n, Some(n + 1));
        for d in [-0.04f32, 0.04] {
            let f = |u: f32, v: f32| at(z, FLAP_S + 0.002 + 0.07 * u, 0.06 + (0.26 - 0.10 * u) * v) + Vec3::new(-0.05 * (1.0 - u), -0.02, d);
            o.add(&Piece::grid(&[0.0, 1.0], &[0.0, 1.0], f, None), ALU);
        }
        o.on(node::STATIC, Some(node::STATIC));
    }
    for k in 0..5u32 {
        let (a, b) = jack(k as usize);
        let d = (b - a).normalize();
        // zaczep na dźwigarze, cylinder z blokiem zaworów, tłoczysko
        o.on(node::STATIC, Some(node::STATIC));
        for s in [-0.045f32, 0.045] {
            o.block(a + Vec3::new(-0.01, 0.0, s), Vec3::new(0.035, 0.045, 0.010), ALU);
        }
        o.on(N_JACK + 2 * k, Some(N_JACK + 2 * k + 1));
        let l = (b - a).length();
        o.rod(a - Vec3::Z * 0.05, a + Vec3::Z * 0.05, 0.020, STEEL);
        o.rod(a, a + d * l * 0.72, 0.042, ACT);
        o.rod(a + d * l * 0.68, a + d * l * 0.74, 0.048, STEEL);
        o.block(a + d * l * 0.35 + Vec3::Z * 0.055, Vec3::new(0.07, 0.03, 0.025), DARK);
        o.on(N_ROD + 2 * k, Some(N_ROD + 2 * k + 1));
        o.rod(a + d * l * 0.15, b, 0.021, Mat::metal(0xd8dcdf, 0.85));
        o.rod(b - Vec3::Z * 0.045, b + Vec3::Z * 0.045, 0.024, STEEL);
        // okucie i usztywnienia pod płytą spoilera
        o.on(node::SPOILER + k, Some(node::SPOILER + 5 + k));
        for s in [-0.05f32, 0.05] {
            o.block(b + Vec3::new(0.0, 0.002, s), Vec3::new(0.035, 0.020, 0.008), ALU);
        }
        let (za, zb) = SPOILERS[k as usize];
        for z in lin(za + 0.12, zb - 0.12, 6) {
            o.add(&Piece::grid(&lin(0.61, 0.73, 4), &[0.024, 0.040], |s, d| wing_pt(z, s, true) - Vec3::Y * d, None), GREEN_L);
        }
    }
}

/// Podziały blach, pokrywy i oznaczenia na poszyciu obu skrzydeł.
fn outside(o: &mut Out) {
    let skin = (N_SKIN, Some(node::STATIC));
    let all = (node::STATIC, Some(node::STATIC));
    // góra: krawędzie kesonu, łączenie blach, czarna linia przejścia od wyjść awaryjnych, zaczepy linek
    o.node = skin;
    o.span_line(2.0, 16.7, SPAR_F + 0.003, true, 0.009, LINE);
    o.span_line(2.0, 16.7, SPAR_R - 0.003, true, 0.009, LINE);
    o.span_line(2.0, 9.5, 0.37, true, 0.007, LINE);
    for z in [9.5f32, 16.45] {
        o.chord_line(z, SPAR_F, SPAR_R, true, 0.008, LINE);
    }
    o.strip(&[(2.25, 0.24), (3.0, 0.27), (3.45, 0.33), (3.5, 0.45), (3.5, 0.595)], true, 0.035, 0.0035, WALK);
    for (z, s) in [(4.3, 0.44), (6.1, 0.47)] {
        o.oval(z, s, (0.045, 0.085), true, 0.0035, HOOK);
        let c = wing_pt(z, s, true);
        o.block(c + Vec3::Y * 0.018, Vec3::new(0.035, 0.010, 0.008), STEEL);
    }
    // wlew paliwa z góry
    o.oval(11.3, 0.36, (0.085, 0.085), true, 0.003, LINE);
    o.oval(11.3, 0.36, (0.072, 0.072), true, 0.005, COVER);
    // przednia krawędź: styki slotów
    o.on(node::SLAT, Some(node::SLAT + 1));
    for z in [8.62f32, 11.35, 14.08] {
        for up in [true, false] {
            o.chord_line(z, 0.001, if up { SLAT_S } else { SLAT_LOW }, up, 0.014, DARK);
        }
    }
    // spoilery: szczelina dookoła każdej płyty
    for (k, (a, b)) in SPOILERS.into_iter().enumerate() {
        let n = node::SPOILER + k as u32;
        o.on(n, Some(n + 5));
        for z in [a + 0.008, b - 0.008] {
            o.chord_line(z, SPOILER_S + 0.003, FLAP_S - 0.003, true, 0.010, DARK);
        }
        o.span_line(a, b, SPOILER_S + 0.004, true, 0.012, DARK);
        o.span_line(a, b, FLAP_S - 0.003, true, 0.012, DARK);
    }
    // klapy: ciemny pas do chodzenia wzdłuż rozpiętości
    for (r, n) in [(FLAP_IN, node::FLAP_IN), (FLAP_OUT, node::FLAP_OUT)] {
        o.on(n, Some(n + 1));
        let l: Vec<(f32, f32)> = lin(r.0 + 0.25, r.1 - 0.20, 14).into_iter().map(|z| (z, 0.81)).collect();
        o.strip(&l, true, 0.17, 0.003, WALK);
        for z in lin(r.0 + 0.9, r.1 - 0.9, 5) {
            o.chord_line(z, 0.86, 0.985, true, 0.005, LINE);
        }
        for z in [r.0 + 0.008, r.1 - 0.008] {
            o.chord_line(z, FLAP_S, 0.995, true, 0.014, DARK);
        }
    }
    o.on(node::AILERON, Some(node::AILERON + 1));
    for z in [12.71f32, 16.29] {
        o.chord_line(z, 0.785, 0.99, true, 0.014, DARK);
    }
    o.span_line(12.7, 16.3, 0.783, true, 0.012, DARK);
    o.node = all;
    // spód: owalne pokrywy włazów do zbiornika między żebrami, wskaźniki poziomu, wlot odpowietrzenia
    o.span_line(2.6, 16.7, SPAR_F + 0.003, false, 0.009, LINE);
    o.span_line(2.6, 16.7, SPAR_R - 0.003, false, 0.009, LINE);
    for k in 2..RIBS - 1 {
        let z = 0.5 * (rib(k, 0.5).0 + rib(k + 1, 0.5).0);
        // pod pylonem silnika nie ma włazów
        if (5.3..6.4).contains(&z) {
            continue;
        }
        let r = (0.155, 0.25 - 0.006 * z);
        o.oval(z, 0.37, (r.0 + 0.018, r.1 + 0.018), false, 0.0025, LINE);
        o.oval(z, 0.37, r, false, 0.005, COVER);
        if k % 4 == 0 {
            o.oval(z + 0.1, 0.50, (0.035, 0.035), false, 0.004, DARK);
        }
    }
    let l: Vec<(f32, f32)> = lin(0.26, 0.40, 6).into_iter().map(|s| (15.35, s)).collect();
    o.strip(&l, false, 0.10, 0.004, DARK);
    o.oval(14.75, 0.44, (0.07, 0.07), false, 0.004, DARK);
}

/// Położenie zdejmowanego poszycia, paliwa i siłowników spoilerów.
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    // blacha unosi się, a na końcu znika, żeby nie zasłaniała wnętrza
    let k = st.wing_open.clamp(0.0, 1.0);
    let lift = Mat4::from_translation(Vec3::Y * 3.2 * k * k);
    out[N_SKIN as usize] = if k > 0.97 { Mat4::ZERO } else { world * lift };
    out[N_FUEL as usize] = if st.wing_fuel { world } else { Mat4::ZERO };
    let mirror = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
    let unworld = world.inverse();
    for i in 0..5usize {
        let (a, b) = jack(i);
        for side in 0..2usize {
            let m = unworld * out[node::SPOILER as usize + i + 5 * side];
            let m = if side == 1 { mirror * m * mirror } else { m };
            let to = m.transform_point3(b);
            let q = Mat4::from_quat(Quat::from_rotation_arc((b - a).normalize(), (to - a).normalize()));
            let body = Mat4::from_translation(a) * q * Mat4::from_translation(-a);
            let rod = Mat4::from_translation(to) * q * Mat4::from_translation(-b);
            let (body, rod) = if side == 1 { (mirror * body * mirror, mirror * rod * mirror) } else { (body, rod) };
            out[N_JACK as usize + 2 * i + side] = world * body;
            out[N_ROD as usize + 2 * i + side] = world * rod;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::a320::hinge;

    /// Wyposażenie kesonu (część nieruchoma) mieści się między blachami.
    #[test]
    fn structure_stays_inside_the_wing() {
        let mut m = MeshBuilder::default();
        let mut o = Out { m: &mut m, node: (node::STATIC, None) };
        ribs(&mut o);
        spars(&mut o);
        stringers(&mut o);
        fuel(&mut o);
        leading_edge(&mut o);
        let mut bad = std::collections::BTreeMap::new();
        for v in m.verts.iter().filter(|v| v.pos[2] > 0.0 && node::of(v.part) != node::SLAT as usize) {
            let p = Vec3::from(v.pos);
            let s = (p.x - wing_chord(p.z, 0.0).x) / chord(p.z);
            let (lo, hi) = (wing_pt(p.z, s, false).y, wing_pt(p.z, s, true).y);
            let out = (lo - p.y).max(p.y - hi);
            if !(0.0..0.66).contains(&s) || out > 0.006 {
                let e = bad.entry((v.col, (p.z * 2.0) as i32)).or_insert((out, p, s));
                if out > e.0 {
                    *e = (out, p, s);
                }
            }
        }
        assert!(bad.is_empty(), "poza skrzydłem: {bad:.3?}");
    }

    /// (Węzeł 156 to zjeżdżalnia nad skrzydłem – w zwykłym stanie schowana.)
    /// Nic z podwozia, pylonu ani owiewek nie przebija górnego poszycia zamkniętego skrzydła.
    #[test]
    fn upper_skin_is_clean() {
        let m = crate::model::a320::Plane::build().mesh;
        let mut bad = std::collections::BTreeMap::new();
        for v in m.verts.iter().filter(|v| (2.3..16.5).contains(&v.pos[2]) && v.pos[1] > -1.5 && v.pos[1] < 1.2) {
            let p = Vec3::from(v.pos);
            let s = (p.x - wing_chord(p.z, 0.0).x) / chord(p.z);
            if (0.16..0.98).contains(&s) && p.y > wing_pt(p.z, s, true).y + 0.004 && v.part & 0xff != Part::Wing.id() && node::of(v.part) != 156 {
                let e = bad.entry((v.part & 0xff, node::of(v.part))).or_insert((0, 0.0f32, p, s));
                let d = p.y - wing_pt(p.z, s, true).y;
                e.0 += 1;
                if d > e.1 {
                    (e.1, e.2, e.3) = (d, p, s);
                }
            }
        }
        assert!(bad.is_empty(), "nad skrzydłem: {bad:.3?}");
    }

    #[test]
    fn spoiler_jacks_follow_the_panels() {
        let st = PlaneState { spoilers: 1.0, ..Default::default() };
        let mut out = [Mat4::IDENTITY; node::COUNT];
        for (i, r) in SPOILERS.iter().enumerate() {
            let (a, b) = (wing_pt(r.0, SPOILER_S, true), wing_pt(r.1, SPOILER_S, true));
            out[node::SPOILER as usize + i] = hinge(a, b, 50f32.to_radians());
        }
        pose(&mut out, Mat4::IDENTITY, &st);
        for i in 0..5 {
            let (a, b) = jack(i);
            let end = out[node::SPOILER as usize + i].transform_point3(b);
            assert!((out[N_ROD as usize + 2 * i].transform_point3(b) - end).length() < 1e-3);
            assert!((out[N_JACK as usize + 2 * i].transform_point3(a) - a).length() < 1e-3);
            // tłoczysko nie wychodzi całe z cylindra
            assert!((end - a).length() < 1.57 * (b - a).length(), "spoiler {i}: {} / {}", (end - a).length(), (b - a).length());
        }
    }
}
