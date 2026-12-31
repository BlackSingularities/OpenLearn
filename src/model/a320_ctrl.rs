//! Stery A320 i ich napęd: lotki, stery wysokości, ster kierunku z siłownikami hydraulicznymi we wnękach,
//! zawiasy, zaokrąglone noski, śruba przestawiająca statecznik poziomy oraz szczegóły usterzenia.
//!
//! Liczba siłowników według ogólnodostępnych opisów A320: po dwa na każdą lotkę i ster wysokości, trzy na ster
//! kierunku. Wygląd według zdjęć otwartych wnęk i siłowników; położenia i wielkości części przybliżone.
//! Kolor opaski na siłowniku to układ hydrauliczny, który go zasila (zielony, niebieski, żółty).
//!
//! Każda powierzchnia ma funkcję punktu `f(q, s, v)`: `q` – miejsce wzdłuż rozpiętości, `s` – ułamek cięciwy,
//! `v` – od −1 (dolna albo prawa blacha) do 1 (górna albo lewa).

use std::f32::consts::{PI, TAU};

use glam::{Mat4, Quat, Vec3};

use super::a320::{fin_pt, htp_pt, node, pt, wing_pt, Light, Part, PlaneState, AILERON, AILERON_S, ELEVATOR_S, RUDDER_S};
use super::a320_apu::sweep;
use super::a320_wing::holed;
use crate::geom::{lin, Mat, MeshBuilder, Piece};

/// Zdejmowane osłony wnęk: lotka (lewa, prawa), statecznik pionowy (lewa strona), statecznik poziomy (lewy).
pub const N_PANEL_AIL: u32 = 440;
const N_PANEL_FIN: u32 = 442;
const N_PANEL_HTP: u32 = 443;
/// Siłowniki: korpus i tłoczysko po kolei dla `jacks()`.
const N_JACK: u32 = 446;
const N_SCREW: u32 = 468;
const N_LAMP: u32 = 469;

/// Wnęki siłowników: zakres wzdłuż rozpiętości, ściana z przodu, początek noska steru.
pub const BAY_AIL: (f32, f32) = (13.3, 15.3);
pub const BAY_FIN: (f32, f32) = (6.45, 8.70);
pub const BAY_HTP: (f32, f32) = (1.15, 2.55);
pub const BAY_S: f32 = 0.55;

const WEB: Mat = Mat::new(0x9aa38f, 0.3);
const RIB: Mat = Mat::new(0xb5b9a6, 0.32);
const ARM: Mat = Mat::new(0xc9b98c, 0.35);
const BODY: Mat = Mat::new(0xaeb1ab, 0.45);
const STEEL: Mat = Mat::metal(0x7d8288, 0.6);
const CHROME: Mat = Mat::metal(0xd9dde0, 0.85);
const DARK: Mat = Mat::new(0x24272b, 0.35);
const LABEL: Mat = Mat::new(0xe5c62f, 0.4);
const HOSE: Mat = Mat::new(0x2b2d30, 0.3);
const LOOM: Mat = Mat::new(0xe2dfd5, 0.35);
const GAP: Mat = Mat::new(0x23262a, 0.3);
const LINE: Mat = Mat::new(0x8b9096, 0.3);
const EDGE: Mat = Mat::metal(0xc6cace, 0.65);
const HYD: [Mat; 3] = [Mat::new(0x3f9a50, 0.45), Mat::new(0x3670bd, 0.45), Mat::new(0xd0a52c, 0.45)];

/// Wycięcia w noskach: przy siłownikach szersze, przy ramionach zawiasów wąskie.
pub const CUT_AIL: [(f32, f32); 5] = [(13.32, 0.03), (13.95, 0.07), (14.32, 0.03), (14.70, 0.07), (15.28, 0.03)];
pub const CUT_HTP: [(f32, f32); 5] = [(1.17, 0.03), (1.55, 0.09), (1.85, 0.03), (2.15, 0.09), (2.53, 0.03)];
pub const CUT_FIN: [(f32, f32); 7] = [(6.47, 0.03), (6.83, 0.11), (7.20, 0.03), (7.58, 0.11), (7.95, 0.03), (8.33, 0.11), (8.68, 0.03)];

type Surf<'a> = &'a dyn Fn(f32, f32, f32) -> Vec3;

pub fn aileron(z: f32, s: f32, v: f32) -> Vec3 {
    wing_pt(z, s, false).lerp(wing_pt(z, s, true), 0.5 * (v + 1.0))
}
pub fn htp(z: f32, s: f32, v: f32) -> Vec3 {
    htp_pt(z, s, -1.0).lerp(htp_pt(z, s, 1.0), 0.5 * (v + 1.0))
}
/// Statecznik pionowy: `s` liczone od przedłużonej prostej krawędzi natarcia (bez łagodnego dołu),
/// dzięki czemu oś steru i wnęka są proste aż do kadłuba.
pub fn fin(y: f32, s: f32, v: f32) -> Vec3 {
    let (le, te) = (fin_pt(y, 0.0, 0.0).x, fin_pt(y, 1.0, 0.0).x);
    let (a, b) = (fin_pt(7.0, 0.0, 0.0), fin_pt(11.9, 0.0, 0.0));
    let line = a.x + (b.x - a.x) * (y - 7.0) / 4.9;
    let real = |s: f32| (line + s * (te - line) - le) / (te - le);
    let s = if s >= 0.5 { real(s) } else { s / 0.5 * real(0.5) };
    fin_pt(y, s, -1.0).lerp(fin_pt(y, s, 1.0), 0.5 * (v + 1.0))
}

/// Ruchoma część: poszycie od osi zawiasów do krawędzi spływu i okrągły nosek wokół osi – ster obraca się
/// bez otwierania dziury w poszyciu. `cuts` – wycięcia w nosku na siłowniki i ramiona zawiasów (środek, połowa).
pub fn flap(f: Surf, span: &[f32], s0: f32, cuts: &[(f32, f32)]) -> Vec<Piece> {
    let ss = lin(s0, 1.0, 14);
    let mut v = vec![Piece::grid(span, &ss, |q, s| f(q, s, 1.0), None), Piece::grid(span, &ss, |q, s| f(q, s, -1.0), None)];
    let nose = |q: f32, a: f32| {
        let (t, b) = (f(q, s0, 1.0), f(q, s0, -1.0));
        let (c, up) = ((t + b) * 0.5, (t - b) * 0.5);
        let fwd = (f(q, s0 - 0.05, 0.0) - c).normalize();
        c + (up * a.cos() + fwd * up.length() * a.sin()) * 0.985
    };
    let ang = lin(0.0, PI, 14);
    let mut from = span[0];
    for &(c, h) in cuts {
        // wycięcie: cofnięta ściana i boki, przez które widać zaczep
        v.push(Piece::grid(&lin(from, c - h, 8), &ang, nose, None));
        v.push(Piece::grid(&[c - h, c + h], &[-1.0, 1.0], |q, k| f(q, s0 + 0.03, k), None));
        for q in [c - h, c + h] {
            v.push(Piece::grid(&ang, &[0.0, 1.0], |a, k| f(q, s0, 0.0).lerp(nose(q, a), k), None));
            v.push(Piece::grid(&[s0, s0 + 0.03], &[-1.0, 1.0], |s, k| f(q, s, k), None));
        }
        from = c + h;
    }
    v.push(Piece::grid(&lin(from, span[span.len() - 1], 8), &ang, nose, None));
    for q in [span[0], span[span.len() - 1]] {
        v.push(Piece::grid(&ss, &[-1.0, 1.0], |s, k| f(q, s, k), None));
        let c = f(q, s0, 0.0);
        v.push(Piece::grid(&ang, &[0.0, 1.0], |a, k| c.lerp(nose(q, a), k), None));
    }
    v
}

/// Nieruchoma część przed sterem: blachy aż do osi zawiasów, ściana cofnięta tak, żeby zmieścił się nosek.
/// `open` – bez górnej (lewej) blachy, dokładanej osobno jako zdejmowana osłona.
pub fn shroud(f: Surf, span: &[f32], s0: f32, s1: f32, open: bool) -> Vec<Piece> {
    let ss = lin(s0, s1, 8);
    let mut v = vec![Piece::grid(span, &ss, |q, s| f(q, s, -1.0), None)];
    if !open {
        v.push(Piece::grid(span, &ss, |q, s| f(q, s, 1.0), None));
        v.push(Piece::grid(span, &[-1.0, 1.0], |q, k| f(q, s1 - 0.075, k), None));
    }
    v
}

struct Kit<'a> {
    m: &'a mut MeshBuilder,
    tag: u32,
}

impl Kit<'_> {
    fn on(&mut self, part: Part, n: u32) {
        self.tag = part.id() | node::bits(n);
    }
    fn add(&mut self, p: &Piece, mat: Mat) {
        self.m.add(p, mat, self.tag);
    }
    fn rod(&mut self, a: Vec3, b: Vec3, r: f32, mat: Mat) {
        self.add(&Piece::tube(a, b, r, if r < 0.01 { 8 } else { 20 }), mat);
    }
    fn pipe(&mut self, pts: &[Vec3], r: f32, mat: Mat) {
        self.add(&sweep(pts, r), mat);
    }
    /// Prostopadłościan o osiach `ax` (kolumny – kierunki jednostkowe).
    fn block(&mut self, c: Vec3, ax: [Vec3; 3], h: Vec3, mat: Mat) {
        for p in Piece::cuboid(Vec3::ZERO, h) {
            self.add(&p.transformed(|q| c + ax[0] * q.x + ax[1] * q.y + ax[2] * q.z), mat);
        }
    }
    /// Pas na poszyciu wzdłuż linii miejsc (q, s) po stronie `v`.
    fn strip(&mut self, f: Surf, line: &[(f32, f32)], v: f32, w: f32, off: f32, mat: Mat) {
        let n = line.len();
        let p = |i: usize| f(line[i].0, line[i].1, v);
        let mut pos = Vec::new();
        for i in 0..n {
            let out = (f(line[i].0, line[i].1, v) - f(line[i].0, line[i].1, -v)).normalize_or(Vec3::Y);
            let d = p((i + 1).min(n - 1)) - p(i.saturating_sub(1));
            let side = d.cross(out).normalize_or(Vec3::X) * (w * 0.5);
            pos.extend([p(i) + out * off - side, p(i) + out * off + side]);
        }
        let idx = (0..n as u32 - 1).flat_map(|i| [2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 2, 2 * i + 1, 2 * i + 3]).collect();
        self.add(&Piece { pos, idx, cols: None }, mat);
    }
    fn along(&mut self, f: Surf, (a, b): (f32, f32), s: f32, v: f32, w: f32, mat: Mat) {
        let l: Vec<_> = lin(a, b, 14).into_iter().map(|q| (q, s)).collect();
        self.strip(f, &l, v, w, 0.005, mat);
    }
    fn across(&mut self, f: Surf, q: f32, (a, b): (f32, f32), v: f32, w: f32, mat: Mat) {
        let l: Vec<_> = lin(a, b, 8).into_iter().map(|s| (q, s)).collect();
        self.strip(f, &l, v, w, 0.005, mat);
    }
    /// Odprowadzacz ładunków: cienki pręcik na krawędzi spływu.
    fn wick(&mut self, f: Surf, q: f32) {
        let (a, b) = (f(q, 0.985, 0.0), f(q, 1.0, 0.0));
        let d = (b - a).normalize();
        self.rod(a, b + d * 0.05, 0.007, STEEL);
        self.rod(b + d * 0.05, b + d * 0.24, 0.004, DARK);
    }
}

/// Siłownik: zaczep na konstrukcji, zaczep na sterze, kierunek rozpiętości i w stronę otwartej wnęki,
/// promień, układ hydrauliczny i węzły steru oraz powierzchni, na której siedzi korpus.
struct Jack {
    a: Vec3,
    b: Vec3,
    side: Vec3,
    out: Vec3,
    r: f32,
    hyd: usize,
    surf: u32,
    base: u32,
    part: Part,
}

fn jacks() -> Vec<Jack> {
    let mut v = Vec::new();
    let mut put = |f: Surf, q: f32, (sa, va): (f32, f32), (sb, vb): (f32, f32), r: f32, hyd: usize, surf: u32, base: u32, part: Part, mz: f32| {
        let k = Vec3::new(1.0, 1.0, mz);
        let (a, b) = (f(q, sa, va) * k, f(q, sb, vb) * k);
        let out = (f(q, sa, 1.0) - f(q, sa, -1.0)).normalize() * k;
        let side = (f(q + 0.1, sa, 0.0) - f(q, sa, 0.0)).normalize() * k;
        v.push(Jack { a, b, side, out, r, hyd, surf, base, part });
    };
    for (s, mz) in [(0u32, 1.0f32), (1, -1.0)] {
        for (q, h) in [(13.95f32, 1usize), (14.70, 0)] {
            put(&aileron, q, (0.618, 0.15), (AILERON_S - 0.004, -0.42), 0.026, h, node::AILERON + s, node::WORLD, Part::Wing, mz);
        }
        // lewy ster wysokości: niebieski i zielony, prawy: niebieski i żółty
        for (q, h) in [(1.55f32, 1usize), (2.15, if s == 0 { 0 } else { 2 })] {
            put(&htp, q, (BAY_S + 0.012, 0.1), (ELEVATOR_S - 0.004, -0.44), 0.040, h, node::ELEVATOR + s, node::THS, Part::Tail, mz);
        }
    }
    for (q, h) in [(6.83f32, 0usize), (7.58, 1), (8.33, 2)] {
        put(&fin, q, (BAY_S + 0.010, 0.1), (RUDDER_S - 0.006, 0.60), 0.052, h, node::RUDDER, node::WORLD, Part::Tail, 1.0);
    }
    v
}

fn jack_mesh(o: &mut Kit, i: usize, j: &Jack) {
    let l = (j.b - j.a).length();
    let d = (j.b - j.a) / l;
    let w = j.side;
    let n = d.cross(w).normalize() * d.cross(w).dot(j.out).signum();
    let ax = [d, n, w];
    let r = j.r;
    let base = if j.base == node::WORLD { node::STATIC } else { j.base };
    // uchwyt na konstrukcji: dwa ucha ze sworzniem
    o.on(j.part, base);
    for s in [-1.0f32, 1.0] {
        o.block(j.a + w * s * r * 1.05 - d * r * 0.3, ax, Vec3::new(r * 0.9, r * 0.8, r * 0.16), ARM);
    }
    o.rod(j.a - w * r * 1.5, j.a + w * r * 1.5, r * 0.30, STEEL);
    // korpus: cylinder z pokrywami, blok zaworów, serwozawór, filtr, elektrozawór, tabliczka, opaska układu
    o.on(j.part, N_JACK + 2 * i as u32);
    o.rod(j.a, j.a + d * r * 1.2, r * 0.7, BODY);
    let (c0, c1) = (j.a + d * r * 1.0, j.a + d * l * 0.62);
    o.rod(c0, c1, r, BODY);
    for c in [c0, c1] {
        o.rod(c - d * r * 0.22, c + d * r * 0.22, r * 1.15, STEEL);
    }
    let at = |t: f32| c0.lerp(c1, t);
    o.rod(at(0.74), at(0.84), r * 1.04, HYD[j.hyd]);
    let bc = at(0.42) + w * r * 1.7;
    let len = (c1 - c0).length();
    o.block(bc, ax, Vec3::new(len * 0.30, r * 0.85, r * 0.75), BODY);
    o.block(bc + d * len * 0.16 + n * r * 1.05, ax, Vec3::new(r * 0.75, r * 0.35, r * 0.6), DARK);
    o.rod(bc - d * len * 0.16, bc - d * len * 0.16 + n * r * 1.35, r * 0.42, STEEL);
    o.rod(bc - d * len * 0.16 + n * r * 1.35, bc - d * len * 0.16 + n * r * 1.5, r * 0.26, CHROME);
    o.rod(bc + w * r * 0.7 - d * r * 0.5, bc + w * r * 1.6 - d * r * 0.5, r * 0.38, Mat::metal(0xb08d4a, 0.5));
    o.block(at(0.30) + n * r * 1.0, ax, Vec3::new(r * 0.7, r * 0.04, r * 0.4), LABEL);
    // giętkie przewody zasilania i powrotu oraz kabel w białym oplocie
    for (k, m) in [(0.6f32, HOSE), (-0.1, HOSE), (-0.8, LOOM)] {
        let q = bc + w * r * 0.75 + d * r * k * 1.6;
        o.pipe(&[q, q + w * r * 1.3, j.a + w * r * (3.4 + k) + n * r * 0.6, j.a + w * r * (3.4 + k) - d * r * 0.9], r * if k < -0.5 { 0.14 } else { 0.22 }, m);
    }
    // tłoczysko z okiem
    o.on(j.part, N_JACK + 2 * i as u32 + 1);
    o.rod(j.a + d * l * 0.30, j.b - d * r * 0.5, r * 0.46, CHROME);
    o.rod(j.b - w * r * 0.45, j.b + w * r * 0.45, r * 0.72, STEEL);
    // widełki na sterze
    o.on(j.part, j.surf);
    for s in [-1.0f32, 1.0] {
        o.block(j.b + w * s * r * 0.75 + d * r * 0.4, ax, Vec3::new(r * 1.2, r * 0.75, r * 0.16), ARM);
    }
    o.rod(j.b - w * r * 1.2, j.b + w * r * 1.2, r * 0.28, STEEL);
}

/// Wnętrze wnęki siłowników: dźwigar z nitami, żeberka z otworami i ramiona zawiasów, rury i wiązki.
fn bay(o: &mut Kit, f: Surf, (qa, qb): (f32, f32), (s0, s1): (f32, f32), arms: &[f32], mz: f32) {
    let k = Vec3::new(1.0, 1.0, mz);
    let g = |q: f32, s: f32, v: f32| f(q, s, v) * k;
    let span = lin(qa, qb, 16);
    o.add(&Piece::grid(&span, &[-0.985, 0.985], |q, v| g(q, s0 + 0.002, v), None), WEB);
    o.add(&Piece::grid(&span, &[s0, s1 - 0.004], |q, s| g(q, s, -0.97), None), WEB);
    let n = ((qb - qa) / 0.09) as usize;
    for q in lin(qa + 0.03, qb - 0.03, n) {
        for v in [-0.72f32, 0.72] {
            let a = g(q, s0 + 0.003, v);
            o.rod(a, a + Vec3::X * 0.005, 0.005, STEEL);
        }
    }
    for &q in arms {
        // żeberko i ramię zawiasu aż do osi obrotu steru
        let (p, _) = holed(&|u, v| g(q, s0 + (s1 - 0.075 - s0) * u, -0.96 + 1.9 * v), (0.5, 0.5, 0.28, 0.27));
        o.add(&p, RIB);
        let c = g(q, s1, 0.0);
        let r = (g(q, s1, 1.0) - c).length();
        for d in [-0.012f32, 0.012] {
            let m = Vec3::from(g(q + 0.1, s0, 0.0) - g(q, s0, 0.0)).normalize() * d;
            o.add(&Piece::grid(&lin(0.0, 1.0, 6), &[-1.0, 1.0], |u, v| g(q, s0 + (s1 - s0) * u, 0.0).lerp(c, u * u) + (g(q, s0, v) - g(q, s0, 0.0)) * (0.62 - 0.34 * u) + m, None), ARM);
        }
        let w = (g(q + 0.1, s1, 0.0) - c).normalize();
        o.rod(c - w * 0.035, c + w * 0.035, r * 0.26, STEEL);
    }
    let run = |s: f32, v: f32| lin(qa + 0.02, qb - 0.02, 10).into_iter().map(|q| g(q, s0 + s, v)).collect::<Vec<_>>();
    for (i, v) in [-0.45f32, -0.62, -0.80].into_iter().enumerate() {
        o.pipe(&run(0.010, v), 0.008, HYD[i]);
    }
    o.pipe(&run(0.018, 0.72), 0.011, LOOM);
    o.pipe(&run(0.012, 0.55), 0.006, STEEL);
    for q in lin(qa + 0.12, qb - 0.12, ((qb - qa) / 0.35) as usize) {
        for v in [-0.62f32, 0.66] {
            o.block(g(q, s0 + 0.010, v), Vec3::AXES, Vec3::new(0.012, 0.022, 0.022), STEEL);
        }
    }
}

pub fn add(m: &mut MeshBuilder) {
    let mut o = Kit { m, tag: 0 };
    for (i, j) in jacks().iter().enumerate() {
        jack_mesh(&mut o, i, j);
    }
    let sp = super::a320::SPOILER_S;
    for mz in [1.0f32, -1.0] {
        o.on(Part::Wing, node::STATIC);
        bay(&mut o, &aileron, BAY_AIL, (sp, AILERON_S), &[13.32, 14.32, 15.28], mz);
        o.on(Part::Tail, node::THS);
        bay(&mut o, &htp, BAY_HTP, (BAY_S, ELEVATOR_S), &[1.17, 1.85, 2.53], mz);
    }
    o.on(Part::Tail, node::STATIC);
    bay(&mut o, &fin, BAY_FIN, (BAY_S, RUDDER_S), &[6.47, 7.20, 7.95, 8.68], 1.0);

    // zdejmowane osłony z ramką wkrętów
    for mz in [1.0f32, -1.0] {
        let part = if mz > 0.0 { N_PANEL_AIL } else { N_PANEL_AIL + 1 };
        o.on(Part::Wing, part);
        let f = |q: f32, s: f32, v: f32| aileron(q, s, v) * Vec3::new(1.0, 1.0, mz);
        cover(&mut o, &f, BAY_AIL, (sp, AILERON_S), 2, Mat::new(0xd9dce0, 0.45));
    }
    o.on(Part::Tail, N_PANEL_FIN);
    cover(&mut o, &fin, BAY_FIN, (BAY_S, RUDDER_S), 3, super::a320::PAINT);
    o.on(Part::Tail, N_PANEL_HTP);
    cover(&mut o, &htp, BAY_HTP, (BAY_S, ELEVATOR_S), 2, super::a320::PAINT);
    outside(&mut o);
    screw(&mut o);
}

fn cover(o: &mut Kit, f: Surf, (a, b): (f32, f32), (s0, s1): (f32, f32), n: usize, mat: Mat) {
    o.add(&Piece::grid(&lin(a, b, 14), &lin(s0, s1, 8), |q, s| f(q, s, 1.0), None), mat);
    outline(o, f, (a, b), (s0, s1), n, 1.0);
}

/// Podział na pokrywy: linie i wkręty.
fn outline(o: &mut Kit, f: Surf, (a, b): (f32, f32), (s0, s1): (f32, f32), n: usize, v: f32) {
    let (t0, t1) = (s0 + 0.004, s1 - 0.012);
    for s in [t0, t1] {
        o.along(f, (a, b), s, v, 0.005, LINE);
    }
    let qs = lin(a, b, n);
    for &q in &qs {
        o.across(f, q, (t0, t1), v, 0.005, LINE);
    }
    for w in qs.windows(2) {
        for q in lin(w[0] + 0.03, w[1] - 0.03, 8) {
            for s in [t0 + 0.006, t1 - 0.006] {
                let p = f(q, s, v);
                let d = (p - f(q, s, 0.0)).normalize();
                o.rod(p, p + d * 0.002, 0.005, STEEL);
            }
        }
    }
}

/// Podziały blach, szczeliny przy sterach, metalowe krawędzie natarcia i odprowadzacze ładunków.
fn outside(o: &mut Kit) {
    use super::a320::{ELEVATOR, RUDDER};
    o.on(Part::Tail, node::STATIC);
    outline(o, &fin, BAY_FIN, (BAY_S, RUDDER_S), 3, -1.0);
    for v in [1.0f32, -1.0] {
        o.along(&fin, (6.3, 11.7), 0.30, v, 0.004, LINE);
        for y in [7.6f32, 9.4, 11.0] {
            o.across(&fin, y, (0.02, 0.30), v, 0.004, LINE);
        }
        o.along(&fin, (8.75, 11.7), BAY_S, v, 0.004, LINE);
        o.across(&fin, 11.71, (0.02, 0.98), v, 0.006, LINE);
        o.add(&Piece::grid(&lin(7.1, 11.9, 12), &lin(0.0, 1.0, 8), |y, u| fin(y, 0.022 * u * u, v) + Vec3::new(-0.003, 0.0, 0.003 * v), None), EDGE);
    }
    o.wick(&fin, 11.85);
    o.on(Part::Tail, node::RUDDER);
    for v in [1.0f32, -1.0] {
        o.along(&fin, RUDDER, RUDDER_S + 0.002, v, 0.012, GAP);
        for y in [RUDDER.0 + 0.006, RUDDER.1 - 0.006] {
            o.across(&fin, y, (RUDDER_S, 0.995), v, 0.012, GAP);
        }
        o.along(&fin, (RUDDER.0 + 0.05, RUDDER.1 - 0.05), 0.955, v, 0.004, LINE);
    }
    for y in [8.6f32, 9.5, 10.3, 11.0, 11.55] {
        o.wick(&fin, y);
    }
    for (side, mz) in [(0u32, 1.0f32), (1, -1.0)] {
        let f = |q: f32, s: f32, v: f32| htp(q, s, v) * Vec3::new(1.0, 1.0, mz);
        o.on(Part::Tail, node::THS);
        for v in [1.0f32, -1.0] {
            o.along(&f, (1.0, 6.1), 0.15, v, 0.004, LINE);
            o.along(&f, (2.6, 6.0), BAY_S, v, 0.004, LINE);
            for z in [2.7f32, 4.3] {
                o.across(&f, z, (0.15, BAY_S), v, 0.004, LINE);
            }
            o.add(&Piece::grid(&lin(1.0, 6.18, 12), &lin(0.0, 1.0, 8), |z, u| f(z, 0.022 * u * u, v) + Vec3::new(-0.003, 0.003 * v, 0.0), None), EDGE);
        }
        outline(o, &f, BAY_HTP, (BAY_S, ELEVATOR_S), 2, -1.0);
        if side == 1 {
            outline(o, &f, BAY_HTP, (BAY_S, ELEVATOR_S), 2, 1.0);
        }
        o.on(Part::Tail, node::ELEVATOR + side);
        for v in [1.0f32, -1.0] {
            o.along(&f, ELEVATOR, ELEVATOR_S + 0.002, v, 0.012, GAP);
            for z in [ELEVATOR.0 + 0.006, ELEVATOR.1 - 0.006] {
                o.across(&f, z, (ELEVATOR_S, 0.995), v, 0.012, GAP);
            }
            o.along(&f, (ELEVATOR.0 + 0.05, ELEVATOR.1 - 0.05), 0.95, v, 0.004, LINE);
        }
        for z in [3.6f32, 4.5, 5.2, 5.8] {
            o.wick(&f, z);
        }
    }
    let _ = AILERON;
}

/* ------------------------------------------------------------------ śruba trymera */

/// Śruba przestawiająca statecznik: oś (układ samolotu), dół i góra gwintu, wysokość nakrętki w położeniu środkowym.
const SX: f32 = 32.15;
fn sp(y: f32) -> Vec3 {
    pt(SX, y, 0.0)
}
const SCREW: (f32, f32) = (4.24, 5.34);
const NUT_Y: f32 = 4.75;

fn screw(o: &mut Kit) {
    // gwint: rdzeń i linia śrubowa
    o.on(Part::Tail, N_SCREW);
    o.rod(sp(SCREW.0), sp(SCREW.1), 0.030, CHROME);
    let turns = 26.0;
    let pts: Vec<Vec3> = (0..=26 * 14)
        .map(|k| {
            let u = k as f32 / (26.0 * 14.0);
            let a = u * turns * TAU;
            sp(SCREW.0 + 0.02 + (SCREW.1 - SCREW.0 - 0.04) * u) + Vec3::new(a.cos(), 0.0, a.sin()) * 0.034
        })
        .collect();
    o.add(&helix(&pts, 0.007), STEEL);
    o.rod(sp(SCREW.0 - 0.02), sp(SCREW.0 + 0.01), 0.048, STEEL);
    // nakrętka kulkowa na jarzmie i jasne okucia statecznika z otworami
    o.on(Part::Tail, node::THS);
    let n = sp(NUT_Y);
    o.rod(n - Vec3::Y * 0.09, n + Vec3::Y * 0.09, 0.062, STEEL);
    o.rod(n - Vec3::Y * 0.10, n - Vec3::Y * 0.07, 0.078, DARK);
    o.rod(n + Vec3::Y * 0.07, n + Vec3::Y * 0.10, 0.078, DARK);
    for s in [-1.0f32, 1.0] {
        let f = |u: f32, v: f32| {
            let h = 0.075 + 0.10 * u;
            n + Vec3::new(-0.07 + 0.52 * u, -h * 0.8 + 1.6 * h * v, s * (0.11 + 0.10 * u))
        };
        let (p, _) = holed(&f, (0.62, 0.5, 0.16, 0.24));
        o.add(&p, Mat::new(0xeceae2, 0.4));
        for i in 0..9 {
            for v in [0.10f32, 0.90] {
                let c = f(0.22 + 0.085 * i as f32, v);
                o.rod(c - Vec3::Z * 0.006, c + Vec3::Z * 0.006, 0.010, DARK);
            }
        }
        o.rod(n + Vec3::Z * s * 0.05, n + Vec3::Z * s * 0.15, 0.034, STEEL);
    }
    // keson środkowy łączący obie połówki statecznika: dźwigar z otworem i nitami, blachy z góry i z dołu
    let (x0, x1) = (pt(SX + 0.42, 0.0, 0.0).x, pt(super::a320_apu::FW_X - 0.06, 0.0, 0.0).x);
    let c = |x: f32, v: f32, z: f32| {
        let (a, b) = (htp(0.3, 0.0, 0.0).x, htp(0.3, 1.0, 0.0).x);
        let p = htp(0.3, (x - a) / (b - a), v);
        Vec3::new(p.x, p.y, z)
    };
    let zs = [-0.31f32, 0.31];
    let white = Mat::new(0xeceae2, 0.4);
    for v in [-1.0f32, 1.0] {
        o.add(&Piece::grid(&lin(x0, x1, 8), &zs, |x, z| c(x, v, z), None), white);
    }
    o.add(&Piece::grid(&[-1.0, 1.0], &zs, |v, z| c(x1, v, z), None), white);
    let (web, _) = holed(&|u, v| c(x0, -1.0 + 2.0 * v, -0.31 + 0.62 * u), (0.5, 0.5, 0.13, 0.24));
    o.add(&web, white);
    for z in lin(-0.28, 0.28, 11) {
        for v in [-0.8f32, 0.8] {
            let q = c(x0, v, z);
            o.rod(q, q - Vec3::X * 0.008, 0.009, DARK);
        }
    }
    // napęd u góry: przekładnia zawieszona pod grzbietem, dwa silniki hydrauliczne i trzy elektryczne
    o.on(Part::Tail, node::STATIC);
    let g = sp(5.46);
    o.rod(g - Vec3::Y * 0.12, g + Vec3::Y * 0.10, 0.115, BODY);
    o.rod(g - Vec3::Y * 0.14, g - Vec3::Y * 0.11, 0.135, STEEL);
    for k in 0..10 {
        let a = k as f32 / 10.0 * TAU;
        let q = g + Vec3::new(a.cos() * 0.122, -0.10, a.sin() * 0.122);
        o.rod(q, q + Vec3::Y * 0.02, 0.009, STEEL);
    }
    for (s, h) in [(-1.0f32, 0usize), (1.0, 2)] {
        let c = g + Vec3::new(0.0, 0.0, s * 0.12);
        o.rod(c, c + Vec3::Z * s * 0.20, 0.062, STEEL);
        o.rod(c + Vec3::Z * s * 0.20, c + Vec3::Z * s * 0.24, 0.048, HYD[h]);
        o.block(c + Vec3::new(0.0, 0.085, s * 0.10), Vec3::AXES, Vec3::new(0.05, 0.035, 0.07), BODY);
        for d in [-0.02f32, 0.02] {
            let q = c + Vec3::new(d, 0.12, s * 0.10);
            o.pipe(&[q, q + Vec3::new(0.0, 0.08, 0.0), q + Vec3::new(-0.35, 0.10, s * 0.18), q + Vec3::new(-0.62, 0.02, s * 0.34)], 0.012, HYD[h]);
        }
    }
    for k in 0..3 {
        let c = g + Vec3::new(-0.10, -0.06 + 0.06 * k as f32, -0.07 + 0.07 * k as f32);
        o.rod(c, c - Vec3::X * 0.16, 0.030, DARK);
        o.rod(c - Vec3::X * 0.16, c - Vec3::X * 0.17, 0.024, LABEL);
        o.pipe(&[c - Vec3::X * 0.17, c - Vec3::new(0.26, 0.02, -0.03), c - Vec3::new(0.40, -0.16, 0.05), c - Vec3::new(0.55, -0.20, 0.12)], 0.008, LOOM);
    }
    // zawieszenie na wręgach i skośne zastrzały
    for s in [-1.0f32, 1.0] {
        o.rod(g + Vec3::new(0.06, 0.05, s * 0.09), g + Vec3::new(0.12, 0.33, s * 0.20), 0.022, BODY);
        o.rod(g + Vec3::new(-0.06, 0.05, s * 0.09), g + Vec3::new(-0.16, 0.33, s * 0.20), 0.022, BODY);
    }
}

/// Cienki pręt wzdłuż gęstej linii (bez zaokrąglania narożników).
fn helix(pts: &[Vec3], r: f32) -> Piece {
    let n = pts.len();
    let rows: Vec<Vec<Vec3>> = (0..n)
        .map(|i| {
            let d = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalize();
            let side = Vec3::Y.cross(d).normalize();
            let up = d.cross(side);
            (0..6).map(|k| pts[i] + (side * (k as f32 / 6.0 * TAU).cos() + up * (k as f32 / 6.0 * TAU).sin()) * r).collect()
        })
        .collect();
    Piece::loft(&rows, true)
}

/// Lampa w ogonie nad śrubą trymera (przy zdjętych osłonach).
pub fn lamps() -> Vec<Light> {
    vec![Light { pos: Vec3::new(13.75, 1.2, 1.1), dir: Vec3::Y, rgb: [1.0, 0.96, 0.88], power: 1.8, cone: 0.0, range: 4.0, node: N_LAMP }]
}

/// Osłony, siłowniki i śruba. Wywoływane po ustawieniu sterów (`out` ma już ich macierze).
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    let off = Mat4::ZERO;
    let open = st.ctrl_open;
    out[N_PANEL_AIL as usize] = if open || st.wing_open > 0.5 { off } else { world };
    out[N_PANEL_FIN as usize] = if open { off } else { world };
    out[N_PANEL_HTP as usize] = if open { off } else { out[node::THS as usize] };
    out[N_LAMP as usize] = if open { world } else { off };
    let inv = world.inverse();
    for (i, j) in jacks().iter().enumerate() {
        let base = inv * out[j.base as usize];
        let a = base.transform_point3(j.a);
        let b = (inv * out[j.surf as usize]).transform_point3(j.b);
        let rest = base.transform_vector3(j.b - j.a).normalize();
        let q = Mat4::from_quat(Quat::from_rotation_arc(rest, (b - a).normalize()));
        let turn = q * Mat4::from_mat3(glam::Mat3::from_mat4(base));
        out[N_JACK as usize + 2 * i] = world * Mat4::from_translation(a) * turn * Mat4::from_translation(-j.a);
        out[N_JACK as usize + 2 * i + 1] = world * Mat4::from_translation(b) * turn * Mat4::from_translation(-j.b);
    }
    // śruba obraca się razem z trymem
    let c = sp(0.0);
    out[N_SCREW as usize] = world * Mat4::from_translation(c) * Mat4::from_rotation_y(st.trim * 500.0) * Mat4::from_translation(-c);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::a320::Plane;

    /// Tłoczyska trzymają się sterów w całym zakresie wychyleń i nie wychodzą z cylindrów.
    #[test]
    fn jacks_reach_the_surfaces() {
        let p = Plane::build();
        for k in [-1.0f32, 0.0, 1.0] {
            let st = PlaneState { roll: k, pitch: k, yaw: k, trim: 0.06 * k, ctrl_open: true, ..Default::default() };
            let m = p.pose(&st, 0.0);
            for (i, j) in jacks().iter().enumerate() {
                let end = m[N_JACK as usize + 2 * i + 1].transform_point3(j.b);
                let horn = m[j.surf as usize].transform_point3(j.b);
                assert!((end - horn).length() < 1e-3, "siłownik {i}");
                let a = m[N_JACK as usize + 2 * i].transform_point3(j.a);
                let (l0, l) = ((j.b - j.a).length(), (end - a).length());
                assert!((0.7..1.3).contains(&(l / l0)), "siłownik {i} przy {k}: {l0:.3} → {l:.3}");
            }
        }
    }

    /// Siłowniki mieszczą się pod osłonami.
    #[test]
    fn jacks_fit_under_the_covers() {
        let mut m = MeshBuilder::default();
        let mut o = Kit { m: &mut m, tag: 0 };
        for (i, j) in jacks().iter().enumerate() {
            jack_mesh(&mut o, i, j);
        }
        let mut worst = std::collections::BTreeMap::new();
        for v in &m.verts {
            let p = Vec3::from(v.pos);
            let (n, d) = (node::of(v.part), 0.0f32);
            let over = if v.part & 0xff == Part::Wing.id() {
                let z = p.z.abs();
                let s = (p.x - wing_pt(z, 0.0, true).x) / (wing_pt(z, 1.0, true).x - wing_pt(z, 0.0, true).x);
                (p.y - wing_pt(z, s, true).y).max(wing_pt(z, s, false).y - p.y)
            } else if p.y > 1.6 {
                let y = p.y - super::super::a320::DY;
                let s = (p.x - fin(y, 0.0, 0.0).x) / (fin(y, 1.0, 0.0).x - fin(y, 0.0, 0.0).x);
                p.z.abs() - fin_pt(y, s, 1.0).z
            } else {
                let z = p.z.abs();
                let s = (p.x - htp(z, 0.0, 0.0).x) / (htp(z, 1.0, 0.0).x - htp(z, 0.0, 0.0).x);
                (p.y - htp(z, s, 1.0).y).max(htp(z, s, -1.0).y - p.y)
            };
            if over > 0.004 + d {
                let e = worst.entry(n).or_insert(over);
                *e = e.max(over);
            }
        }
        assert!(worst.is_empty(), "wystaje: {worst:.3?}");
    }
}
