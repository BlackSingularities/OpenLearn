//! Szczegóły wnętrza kabiny według planu A350-1000 (konfiguracja ULR, 238 miejsc – zob. `layout`): kuchnie
//! z wózkami, piekarnikami i ekspresami, toalety z umywalką i muszlą, schowek, 14 foteli personelu przy drzwiach,
//! apartamenty pierwszej klasy (1-1-1), fotele biznes w „jodełkę” (1-2-1), premium (2-4-2) i ekonomiczne (3-3-3)
//! z ekranami i stolikami, panele nad fotelami (lampki, nawiewy, przyciski wezwania), zasłonki między klasami,
//! znaki EXIT, wykładziny, chodniki i ścieżki ewakuacyjne, rury wody i ścieków, kanał klimatyzacji z odgałęzieniami,
//! korytka kablowe, przedziały odpoczynku załóg ze schodami (personelu – z wejściem przy drzwiach 4) i regały
//! awioniki z modułami.

use glam::{Mat4, Vec3};

use super::layout::{self, Class, Face, Kind, Mono, CREW_REST_AFT, CREW_REST_FWD, REST_FLOOR, REST_HW, REST_STAIR, REST_STAIR_FWD, REST_TOP};
use super::{half_w, FLOOR, WASTE_X, WATER_X};
use crate::geom::{Mat, MeshBuilder, Piece};
use crate::model::a350::{fus_sec, PAX_DOORS};

const FUS_DY: f32 = -0.67;
/// Wysokość zabudowy (kuchni, toalet, schowka) nad podłogą.
const H: f32 = 1.95;

/// Półszerokość wnętrza (wyłożenia kabiny) na wysokości `y` w miejscu `x`.
fn hw(y: f32, x: f32) -> f32 {
    (half_w(x, y) - 0.14).max(0.0)
}

fn v(a: [f32; 3]) -> Vec3 {
    Vec3::from_array(a)
}

/// Pędzel: dodaje bryły w jednym kolorze do części `p`. Rozmiary są pełne (jak w dawnej wersji), nie połówkowe.
struct K<'a> {
    m: &'a mut MeshBuilder,
    p: u32,
}

impl K<'_> {
    fn mat(col: u32, emit: bool) -> Mat {
        if emit {
            Mat::emit(col)
        } else {
            Mat::new(col, 0.35)
        }
    }
    fn b(&mut self, col: u32, c: [f32; 3], s: [f32; 3]) {
        self.m.add_all(&Piece::cuboid(v(c), v(s) * 0.5), Self::mat(col, false), self.p);
    }
    /// Bryła z dowolnego materiału (metal, szkło).
    fn mb(&mut self, mat: Mat, c: [f32; 3], s: [f32; 3]) {
        self.m.add_all(&Piece::cuboid(v(c), v(s) * 0.5), mat, self.p);
    }
    /// Walec z dowolnego materiału.
    fn mcyl(&mut self, mat: Mat, c: [f32; 3], axis: Vec3, d: f32, len: f32) {
        let seg = if d > 0.2 { 18 } else { 12 };
        self.m.add(&Piece::cylinder(v(c), axis, d / 2.0, len, seg), mat, self.p);
    }
    /// Świecąca bryła (lampka, ekran, dioda).
    fn e(&mut self, col: u32, c: [f32; 3], s: [f32; 3]) {
        self.m.add_all(&Piece::cuboid(v(c), v(s) * 0.5), Self::mat(col, true), self.p);
    }
    /// Bryła obrócona kątami [x, y, z] (kolejność jak w dawnej wersji: najpierw z, potem y, na końcu x).
    fn r(&mut self, col: u32, c: [f32; 3], s: [f32; 3], rot: [f32; 3], emit: bool) {
        let t = Mat4::from_translation(v(c)) * Mat4::from_rotation_x(rot[0]) * Mat4::from_rotation_y(rot[1]) * Mat4::from_rotation_z(rot[2]);
        let mat = Self::mat(col, emit);
        for pc in Piece::cuboid(Vec3::ZERO, v(s) * 0.5) {
            self.m.add(&pc.transformed(|q| t.transform_point3(q)), mat, self.p);
        }
    }
    /// Walec o osi `axis`, średnicy `d` i długości `len`.
    fn cyl(&mut self, col: u32, c: [f32; 3], axis: Vec3, d: f32, len: f32, emit: bool) {
        let seg = if d > 0.2 { 18 } else { 10 };
        self.m.add(&Piece::cylinder(v(c), axis, d / 2.0, len, seg), Self::mat(col, emit), self.p);
    }
}

pub fn build(m: &mut MeshBuilder, p: u32) {
    let mut k = K { m, p };
    for mo in layout::monuments() {
        match mo.kind {
            Kind::Galley => galley(&mut k, &mo),
            Kind::Lav => lavatory(&mut k, &mo),
            Kind::Stowage => stowage(&mut k, &mo),
            Kind::RestStair => rest_stair(&mut k, &mo),
        }
    }
    jump_seats(&mut k);
    water_waste(&mut k);
    for r in layout::rows() {
        let kk = row_k(r.x);
        match r.class {
            Class::First => r.zs.iter().for_each(|&z| first_suite(&mut k, r.x, z * kk)),
            Class::Business => r.zs.iter().for_each(|&z| business_suite(&mut k, r.x, z * kk)),
            _ => pax_row(&mut k, &r),
        }
    }
    cabin_dressing(&mut k);
    closeouts(&mut k);
    class_dividers(&mut k);
    overhead(&mut k);
    crew_rests(&mut k);
    avionics(&mut k);
}

/// Zabudowa w jej własnym układzie: `a` – w głąb od otwartej strony, `y` – od podłogi, `w` – wzdłuż frontu.
/// Strona przy burcie jest przycięta do wyłożenia kabiny.
struct Bay {
    along_x: bool,
    o: f32,
    sg: f32,
    w0: f32,
    w1: f32,
    d: f32,
}

impl Bay {
    fn new(mo: &Mono) -> Self {
        let lim = [mo.x0, mo.x1].iter().map(|&x| hw(FLOOR + 0.02, x).min(hw(FLOOR + H, x))).fold(f32::MAX, f32::min) - 0.03;
        let (z0, z1) = (mo.z0.max(-lim), mo.z1.min(lim));
        let (dx, dz) = (mo.x1 - mo.x0, z1 - z0);
        match mo.face {
            Face::Fwd => Bay { along_x: true, o: mo.x0, sg: 1.0, w0: z0, w1: z1, d: dx },
            Face::Aft => Bay { along_x: true, o: mo.x1, sg: -1.0, w0: z0, w1: z1, d: dx },
            Face::Inboard if z0 > 0.0 => Bay { along_x: false, o: z0, sg: 1.0, w0: mo.x0, w1: mo.x1, d: dz },
            Face::Inboard => Bay { along_x: false, o: z1, sg: -1.0, w0: mo.x0, w1: mo.x1, d: dz },
        }
    }
    fn at(&self, a: f32, y: f32, w: f32) -> [f32; 3] {
        let d = self.o + self.sg * a;
        if self.along_x {
            [d, FLOOR + y, w]
        } else {
            [w, FLOOR + y, d]
        }
    }
    fn sz(&self, sa: f32, sy: f32, sw: f32) -> [f32; 3] {
        if self.along_x {
            [sa, sy, sw]
        } else {
            [sw, sy, sa]
        }
    }
    fn wm(&self) -> f32 {
        (self.w0 + self.w1) / 2.0
    }
    fn ww(&self) -> f32 {
        self.w1 - self.w0
    }
    #[allow(clippy::too_many_arguments)]
    fn b(&self, k: &mut K, col: u32, a: f32, y: f32, w: f32, sa: f32, sy: f32, sw: f32) {
        k.b(col, self.at(a, y, w), self.sz(sa, sy, sw));
    }
    #[allow(clippy::too_many_arguments)]
    fn e(&self, k: &mut K, col: u32, a: f32, y: f32, w: f32, sa: f32, sy: f32, sw: f32) {
        k.e(col, self.at(a, y, w), self.sz(sa, sy, sw));
    }
    #[allow(clippy::too_many_arguments)]
    fn cyl(&self, k: &mut K, col: u32, a: f32, y: f32, w: f32, d: f32, len: f32, emit: bool) {
        k.cyl(col, self.at(a, y, w), Vec3::Y, d, len, emit);
    }
    #[allow(clippy::too_many_arguments)]
    fn m(&self, k: &mut K, mat: Mat, a: f32, y: f32, w: f32, sa: f32, sy: f32, sw: f32) {
        k.mb(mat, self.at(a, y, w), self.sz(sa, sy, sw));
    }
    /// Walec pionowy z materiału `mat`.
    #[allow(clippy::too_many_arguments)]
    fn mv(&self, k: &mut K, mat: Mat, a: f32, y: f32, w: f32, d: f32, len: f32) {
        k.mcyl(mat, self.at(a, y, w), Vec3::Y, d, len);
    }
    /// Walec wzdłuż frontu (poręcze, uchwyty, krawędź blatu).
    #[allow(clippy::too_many_arguments)]
    fn mw(&self, k: &mut K, mat: Mat, a: f32, y: f32, w: f32, d: f32, len: f32) {
        k.mcyl(mat, self.at(a, y, w), if self.along_x { Vec3::Z } else { Vec3::X }, d, len);
    }
    /// Walec w głąb zabudowy (pokrętła, wylewki).
    #[allow(clippy::too_many_arguments)]
    fn ma(&self, k: &mut K, mat: Mat, a: f32, y: f32, w: f32, d: f32, len: f32) {
        k.mcyl(mat, self.at(a, y, w), if self.along_x { Vec3::X } else { Vec3::Z }, d, len);
    }
}

/// Wyposażenie nad blatem kuchni (moduły wstawiane w gniazda – tzw. inserty).
#[derive(Clone, Copy, PartialEq)]
enum Insert {
    Oven,
    Coffee,
    Sink,
    Boiler,
}

/// Kolejność wyposażenia w gniazdach nad blatem – tyle, ile się zmieści (piekarnik zawsze, zlew od trzech gniazd).
fn inserts(n: usize) -> Vec<Insert> {
    use Insert::*;
    let base: &[Insert] = match n {
        0 | 1 => &[Oven],
        2 => &[Oven, Coffee],
        3 => &[Oven, Sink, Coffee],
        4 => &[Oven, Coffee, Sink, Oven],
        _ => &[Oven, Coffee, Sink, Boiler, Oven, Coffee],
    };
    (0..n.max(1)).map(|i| base[i % base.len()]).collect()
}

/// Kuchnia (galley) jak w A350: na dole wnęki z wózkami (aluminiowe wózki z drzwiczkami, uchwytem, hamulcem
/// czerwonym i zielonym, kółkami, pomarańczowymi zatrzaskami nad wnęką i kratką chłodzenia w tle), obok szafka
/// na odpady z klapką; nad nimi blat ze stali z zaokrągloną krawędzią; w gniazdach nad blatem piekarniki parowe
/// (szyba, uchwyt, wyświetlacz), ekspresy z dzbankami, zlew z kranem i bojler; nad nimi szafki ze standardowymi
/// pojemnikami i zatrzaskami, listwa oświetlenia blatu, na bocznych ściankach panel sterowania kuchni
/// z bezpiecznikami i słuchawka interkomu, a na zewnętrznej ściance gaśnica w uchwycie.
fn galley(k: &mut K, mo: &Mono) {
    const WALL: u32 = 0xe9e5dc;
    const DARK: u32 = 0x2b3036;
    const BUMP: u32 = 0x3f454d;
    const LATCH: u32 = 0xf59e0b;
    let steel = Mat::metal(0xc9ced4, 0.6);
    let brushed = Mat::metal(0xa7aeb6, 0.45);
    let chrome = Mat::metal(0xe5e7eb, 0.8);
    let g = Bay::new(mo);
    let (d, wm, ww, w0, w1) = (g.d, g.wm(), g.ww(), g.w0, g.w1);

    // --- korpus: tylna ściana, boki, dach, odbojniki na przednich krawędziach, cokół i mata na podłodze
    g.b(k, WALL, d - 0.03, H / 2.0, wm, 0.06, H, ww);
    for w in [w0 + 0.02, w1 - 0.02] {
        g.b(k, WALL, d / 2.0, H / 2.0, w, d, H, 0.04);
        g.m(k, brushed, 0.012, H / 2.0, w, 0.025, H - 0.02, 0.05); // odbojnik krawędzi
        g.b(k, BUMP, d / 2.0, 0.05, w, d + 0.004, 0.1, 0.046); // cokół
    }
    g.b(k, WALL, d / 2.0, H - 0.02, wm, d, 0.04, ww);
    g.b(k, 0xd9d4c8, 0.02, H - 0.07, wm, 0.04, 0.1, ww); // czoło nad szafkami
    g.e(k, 0xcfe8ff, -0.003, H - 0.035, wm, 0.006, 0.012, ww - 0.12); // listwa nastrojowego światła
    g.b(k, 0x4b5058, d / 2.0, 0.004, wm, d, 0.008, ww - 0.08); // mata antypoślizgowa
    // tył zabudowy od strony kabiny: płycina i cokół
    g.b(k, 0xd9d4c8, d + 0.003, 1.05, wm, 0.006, 1.5, ww - 0.16);
    g.b(k, BUMP, d + 0.004, 0.05, wm, 0.008, 0.1, ww);

    // --- dolna część: wnęki z wózkami (ATLAS: 0,30 × 1,03 × 0,81 m) i szafka na odpady
    let td = (d - 0.1).min(0.81);
    const PITCH: f32 = 0.34;
    let n = (((ww - 0.12) / PITCH).floor() as i32).clamp(1, 8) as usize;
    let rest = ww - 0.08 - n as f32 * PITCH;
    let waste = rest >= 0.24;
    // wózki przy jednym boku, szafka na odpady przy drugim
    let t0 = w0 + 0.04 + if waste { rest } else { rest / 2.0 };
    g.b(k, DARK, d - 0.065, 0.52, (t0 + w1 - 0.04) / 2.0, 0.01, 1.02, w1 - 0.04 - t0); // tło wnęki
    for j in 0..6 {
        // kratka chłodzenia wózków w tle wnęki
        g.b(k, 0x5b636c, d - 0.075, 0.82 + j as f32 * 0.028, (t0 + w1 - 0.04) / 2.0, 0.006, 0.01, w1 - 0.1 - t0);
    }
    for i in 0..n {
        let w = t0 + PITCH * (i as f32 + 0.5);
        let lo = t0 + PITCH * i as f32;
        if i > 0 {
            g.m(k, brushed, td / 2.0 + 0.02, 0.52, lo, td, 1.03, 0.012); // przegroda
        }
        trolley(k, &g, w, td, steel, brushed);
        g.b(k, LATCH, -0.006, 1.008, w, 0.014, 0.022, 0.045); // zatrzask wnęki
        g.b(k, 0x1f2937, -0.002, 1.005, w + 0.05, 0.008, 0.012, 0.012);
    }
    if waste {
        let (ws, we) = (w0 + 0.04, t0);
        let wc = (ws + we) / 2.0;
        let wd = we - ws - 0.02;
        g.b(k, 0xdcd7cc, td / 2.0 + 0.02, 0.52, wc, td, 1.03, wd + 0.02); // szafka na odpady
        g.b(k, 0xe8e4da, -0.004, 0.42, wc, 0.008, 0.72, wd - 0.04); // drzwiczki
        g.m(k, brushed, -0.004, 0.9, wc, 0.01, 0.16, wd - 0.04); // klapka wrzutu
        g.b(k, DARK, -0.01, 0.95, wc, 0.006, 0.02, wd - 0.1);
        g.mw(k, chrome, -0.03, 0.7, wc, 0.018, (wd - 0.1).max(0.06)); // uchwyt
        g.b(k, LATCH, -0.01, 0.12, wc, 0.012, 0.03, 0.05);
    }

    // --- blat ze stali: płyta, zaokrąglona krawędź, spód
    g.m(k, steel, d / 2.0, 1.055, wm, d - 0.02, 0.03, ww - 0.08);
    g.mw(k, brushed, 0.0, 1.055, wm, 0.045, ww - 0.09);
    g.b(k, BUMP, 0.03, 1.03, wm, 0.03, 0.02, ww - 0.09);
    g.b(k, 0xdfe3e7, d - 0.066, 1.36, wm, 0.008, 0.58, ww - 0.1); // ścianka nad blatem

    // --- gniazda nad blatem
    let id = (d - 0.14).min(0.52);
    let af = d - 0.07 - id; // przód wyposażenia
    const SLOT: f32 = 0.5;
    let ns = ((ww - 0.1) / SLOT).floor().max(1.0) as usize;
    let sw = ((ww - 0.1) / ns as f32).min(0.56);
    for (i, ins) in inserts(ns).into_iter().enumerate() {
        let w = wm + (i as f32 - (ns - 1) as f32 / 2.0) * sw;
        match ins {
            Insert::Oven => oven(k, &g, af, id, w, sw, steel, brushed, chrome),
            Insert::Coffee => coffee(k, &g, af, id, w, sw, steel, chrome),
            Insert::Sink => sink(k, &g, af, w, sw, steel, chrome),
            Insert::Boiler => {
                g.mv(k, steel, af + id / 2.0, 1.27, w, 0.24, 0.38);
                g.b(k, 0x111827, af + id / 2.0 - 0.12, 1.36, w, 0.01, 0.06, 0.08);
                g.e(k, 0x22c55e, af + id / 2.0 - 0.126, 1.36, w - 0.02, 0.004, 0.012, 0.012);
                g.e(k, 0xef4444, af + id / 2.0 - 0.126, 1.36, w + 0.02, 0.004, 0.012, 0.012);
                g.ma(k, chrome, af + id / 2.0 - 0.15, 1.15, w, 0.02, 0.07); // kranik
                g.mv(k, chrome, af + id / 2.0 - 0.18, 1.13, w, 0.016, 0.04);
            }
        }
    }

    // --- szafki górne ze standardowymi pojemnikami, oświetlenie blatu
    let cd = (d - 0.1).min(0.42);
    let ca = d - 0.07 - cd;
    g.b(k, 0xd6d1c4, d - 0.07 - cd / 2.0, 1.775, wm, cd, 0.31, ww - 0.08);
    let nc = ((ww - 0.1) / 0.31).floor().max(1.0) as usize;
    let cw = (ww - 0.1) / nc as f32;
    for i in 0..nc {
        let w = wm + (i as f32 - (nc - 1) as f32 / 2.0) * cw;
        g.b(k, 0xeceae4, ca - 0.006, 1.775, w, 0.012, 0.27, cw - 0.025); // drzwiczki
        g.b(k, 0xc9c4b8, ca - 0.013, 1.775, w, 0.004, 0.2, cw - 0.09); // płycina
        g.b(k, LATCH, ca - 0.016, 1.885, w, 0.014, 0.022, 0.05); // zatrzask
        g.b(k, DARK, ca - 0.014, 1.68, w, 0.006, 0.014, cw * 0.4); // uchwyt wpuszczany
    }
    g.e(k, 0xfff4d6, ca + 0.05, 1.615, wm, 0.03, 0.008, ww - 0.12); // światło blatu
    g.m(k, brushed, ca + 0.01, 1.617, wm, 0.03, 0.012, ww - 0.1);

    // --- panel sterowania kuchni z bezpiecznikami i słuchawka interkomu na bocznych ściankach
    let pa = (af - 0.02).clamp(0.12, d * 0.5);
    let pw = w0 + 0.045;
    g.b(k, 0x1f2937, pa, 1.42, pw, 0.17, 0.3, 0.008);
    for r in 0..4 {
        for c in 0..4 {
            g.b(k, 0x6b7280, pa - 0.06 + c as f32 * 0.04, 1.33 + r as f32 * 0.035, pw + 0.006, 0.014, 0.014, 0.008);
        }
    }
    g.e(k, 0x22c55e, pa - 0.06, 1.52, pw + 0.006, 0.012, 0.012, 0.006);
    g.e(k, 0xf59e0b, pa - 0.02, 1.52, pw + 0.006, 0.012, 0.012, 0.006);
    g.e(k, 0x38bdf8, pa + 0.04, 1.52, pw + 0.006, 0.05, 0.02, 0.004);
    let hw_ = w1 - 0.045;
    g.b(k, 0xd1d5db, pa, 1.45, hw_, 0.08, 0.26, 0.01); // podstawa interkomu
    g.b(k, 0x1f2937, pa, 1.45, hw_ - 0.02, 0.05, 0.22, 0.03); // słuchawka
    g.e(k, 0x22c55e, pa, 1.6, hw_ - 0.01, 0.01, 0.01, 0.006);

    // --- gaśnica w uchwycie na zewnętrznej ściance (od przejścia)
    let (ext, out) = if g.along_x && w0.abs() < w1.abs() { (w0, -1.0) } else { (w1, 1.0) };
    let ea = (d * 0.35).max(0.15);
    let ew = ext + out * 0.055;
    g.mv(k, Mat::new(0xdc2626, 0.5), ea, 1.25, ew, 0.09, 0.3);
    g.mv(k, Mat::new(0x111827, 0.4), ea, 1.43, ew, 0.04, 0.06);
    g.b(k, 0x111827, ea + 0.04, 1.44, ew, 0.06, 0.012, 0.012);
    for y in [1.17f32, 1.33] {
        g.m(k, brushed, ea, y, ew, 0.1, 0.02, 0.1); // obejma
    }
    g.b(k, 0xfafafa, ea, 1.58, ext + out * 0.012, 0.1, 0.06, 0.004); // tabliczka
    g.b(k, 0xdc2626, ea, 1.58, ext + out * 0.015, 0.03, 0.03, 0.004);
}

/// Wózek w wnęce: korpus, drzwiczki z żebrami, odboje, uchwyt, zamek z plombą, okienko na kartkę, kółka i hamulce.
fn trolley(k: &mut K, g: &Bay, w: f32, td: f32, steel: Mat, brushed: Mat) {
    let a0 = 0.03;
    g.m(k, steel, a0 + td / 2.0, 0.53, w, td, 0.92, 0.3);
    g.m(k, Mat::metal(0xd6dbe0, 0.5), a0 - 0.004, 0.53, w, 0.008, 0.84, 0.27); // drzwiczki
    for y in [0.3f32, 0.53, 0.76] {
        g.b(k, 0x9aa1a8, a0 - 0.009, y, w, 0.004, 0.012, 0.25); // przetłoczenia
    }
    for y in [0.09f32, 0.975] {
        g.b(k, 0x3f454d, a0 + td / 2.0, y, w, td + 0.012, 0.03, 0.31); // odboje
    }
    g.mw(k, brushed, a0 - 0.03, 0.93, w, 0.022, 0.22); // uchwyt
    for dw in [-0.1f32, 0.1] {
        g.m(k, brushed, a0 - 0.016, 0.93, w + dw, 0.03, 0.02, 0.016);
    }
    g.b(k, 0x6b7280, a0 - 0.012, 0.82, w + 0.1, 0.012, 0.06, 0.03); // zamek
    g.b(k, 0xdc2626, a0 - 0.018, 0.79, w + 0.1, 0.006, 0.014, 0.01); // plomba
    g.b(k, 0xf3f4f6, a0 - 0.01, 0.66, w - 0.05, 0.004, 0.06, 0.09); // okienko na kartkę
    for (aa, dw) in [(0.08f32, -0.11f32), (0.08, 0.11), (td - 0.05, -0.11), (td - 0.05, 0.11)] {
        g.ma(k, Mat::new(0x1f2937, 0.3), a0 + aa, 0.035, w + dw, 0.06, 0.024); // kółko (oś wzdłuż)
    }
    g.b(k, 0xdc2626, a0 - 0.01, 0.04, w + 0.07, 0.03, 0.02, 0.07); // hamulec
    g.b(k, 0x16a34a, a0 - 0.01, 0.04, w - 0.07, 0.03, 0.02, 0.07); // zwolnienie hamulca
}

/// Piekarnik parowy: obudowa, drzwiczki z szybą, uchwyt, pasek sterowania z wyświetlaczem i przyciskami, zatrzask.
#[allow(clippy::too_many_arguments)]
fn oven(k: &mut K, g: &Bay, af: f32, id: f32, w: f32, sw: f32, steel: Mat, brushed: Mat, chrome: Mat) {
    let bw = sw - 0.04;
    g.m(k, steel, af + id / 2.0, 1.33, w, id, 0.5, bw);
    g.b(k, 0x374151, af - 0.006, 1.29, w, 0.012, 0.34, bw - 0.06); // drzwiczki
    k.mb(Mat::glass(0x0f172a), g.at(af - 0.014, 1.28, w), g.sz(0.004, 0.2, bw - 0.16)); // szyba
    g.b(k, 0x1e293b, af - 0.009, 1.28, w, 0.004, 0.24, bw - 0.12); // ramka szyby
    g.mw(k, chrome, af - 0.04, 1.44, w, 0.02, bw - 0.12);
    for dw in [-(bw - 0.14) / 2.0, (bw - 0.14) / 2.0] {
        g.m(k, brushed, af - 0.022, 1.44, w + dw, 0.035, 0.018, 0.016);
    }
    g.b(k, 0x111827, af - 0.004, 1.53, w, 0.008, 0.07, bw - 0.02); // pasek sterowania
    g.e(k, 0x38bdf8, af - 0.009, 1.53, w - bw * 0.22, 0.004, 0.03, 0.09); // wyświetlacz
    for (i, c) in [0x22c55e, 0xf59e0b, 0xe5e7eb].into_iter().enumerate() {
        g.e(k, c, af - 0.009, 1.53, w + 0.04 + i as f32 * 0.045, 0.004, 0.018, 0.025);
    }
    g.b(k, 0xf59e0b, af - 0.012, 1.44, w + bw / 2.0 - 0.03, 0.012, 0.05, 0.02); // zatrzask drzwiczek
}

/// Ekspres do kawy: kolumna z tyłu, głowica parzenia z panelem, podstawka z kratką, dzbanek z pokrywką i uchwytem.
#[allow(clippy::too_many_arguments)]
fn coffee(k: &mut K, g: &Bay, af: f32, id: f32, w: f32, sw: f32, steel: Mat, chrome: Mat) {
    let bw = sw - 0.08;
    g.m(k, steel, af + id * 0.75, 1.32, w, id * 0.5, 0.52, bw); // kolumna
    g.m(k, steel, af + id / 2.0, 1.48, w, id, 0.2, bw); // głowica
    g.b(k, 0x111827, af - 0.004, 1.5, w, 0.008, 0.1, bw - 0.04); // panel
    g.e(k, 0x22c55e, af - 0.009, 1.52, w - 0.08, 0.004, 0.016, 0.016);
    g.e(k, 0xef4444, af - 0.009, 1.52, w - 0.05, 0.004, 0.016, 0.016);
    g.e(k, 0x38bdf8, af - 0.009, 1.49, w + 0.04, 0.004, 0.025, 0.08);
    g.mv(k, chrome, af + id * 0.3, 1.375, w, 0.09, 0.02); // dysza
    g.m(k, Mat::metal(0x6b7280, 0.4), af + id * 0.3, 1.08, w, id * 0.5, 0.012, bw - 0.04); // kratka
    g.mv(k, Mat::glass(0x334155), af + id * 0.3, 1.18, w, 0.13, 0.18); // dzbanek
    g.mv(k, chrome, af + id * 0.3, 1.18, w, 0.135, 0.06); // obejma
    g.mv(k, Mat::new(0x111827, 0.4), af + id * 0.3, 1.28, w, 0.1, 0.025); // pokrywka
    g.b(k, 0x111827, af + id * 0.3 - 0.085, 1.2, w, 0.02, 0.11, 0.025); // uchwyt
}

/// Zlew w blacie: obrzeże i misa, odpływ, kran z wylewką i dwoma pokrętłami, podajnik ręczników na ściance.
#[allow(clippy::too_many_arguments)]
fn sink(k: &mut K, g: &Bay, af: f32, w: f32, sw: f32, steel: Mat, chrome: Mat) {
    let (sa, sl, sww) = ((af + g.d - 0.07) / 2.0 - 0.04, 0.3, (sw - 0.14).min(0.34));
    g.m(k, chrome, sa, 1.072, w, sl + 0.04, 0.006, sww + 0.04); // obrzeże
    g.b(k, 0x6b7280, sa, 1.075, w, sl, 0.004, sww); // misa
    g.b(k, 0x1f2937, sa, 1.078, w, 0.04, 0.003, 0.04); // odpływ
    let ta = sa + sl / 2.0 + 0.05;
    g.mv(k, chrome, ta, 1.16, w, 0.03, 0.16); // kran
    g.ma(k, chrome, ta - 0.07, 1.24, w, 0.022, 0.14); // wylewka
    for dw in [-0.07f32, 0.07] {
        g.mv(k, chrome, ta, 1.1, w + dw, 0.035, 0.04);
        g.b(k, if dw < 0.0 { 0xef4444 } else { 0x3b82f6 }, ta, 1.123, w + dw, 0.02, 0.006, 0.02);
    }
    g.m(k, steel, g.d - 0.09, 1.45, w, 0.04, 0.2, 0.2); // podajnik ręczników
    g.b(k, 0xf8fafc, g.d - 0.112, 1.36, w, 0.004, 0.03, 0.14);
}

/// Toaleta przy burcie, drzwiami do przejścia, jak w A350: ściany z pasem dekoru i listwami, podłoga z odpływem,
/// oświetlenie nastrojowe u sufitu i pod szafką; muszla z osłoną zespołu próżniowego, deską i podniesioną klapą,
/// podświetlany przycisk spłukiwania, papier na rolce, poręcz, podajnik nakładek i złożony przewijak; szafka
/// z blatem, umywalką, kranem z czujnikiem, mydłem, chusteczkami, klapką na odpady i kosmetykami; lustro w ramie
/// ze światłem, podajnik ręczników; w suficie lampa, czujka dymu i schowek z maskami tlenowymi; znak „wróć na
/// miejsce” i przycisk wezwania personelu. Toalety po stronie patrzącego w przekroju (lewa burta) bez ściany od
/// przejścia, drzwi złożone; pozostałe z zamkniętymi drzwiami: zamek ze wskaźnikiem, uchwyt, popielniczka, znaki.
fn lavatory(k: &mut K, mo: &Mono) {
    const WALL: u32 = 0xeeeae2;
    const DECOR: u32 = 0x9db8c9;
    const TRIM: u32 = 0xc8c3b8;
    let chrome = Mat::metal(0xe2e8f0, 0.85);
    let porcelain = Mat::new(0xf8fafc, 0.8);
    let g = Bay::new(mo);
    let (d, wm, ww, w0, w1) = (g.d, g.wm(), g.ww(), g.w0, g.w1);
    // --- ściany, sufit, podłoga, listwy, pas dekoru
    g.b(k, WALL, d - 0.02, H / 2.0, wm, 0.04, H, ww); // ściana od burty
    for w in [w0 + 0.02, w1 - 0.02] {
        g.b(k, WALL, d / 2.0, H / 2.0, w, d, H, 0.04);
    }
    g.b(k, WALL, d / 2.0, H - 0.02, wm, d, 0.04, ww); // sufit
    g.b(k, 0x475569, d / 2.0, 0.01, wm, d - 0.04, 0.02, ww - 0.04); // podłoga
    for j in 0..((d - 0.1) / 0.12) as i32 {
        g.b(k, 0x3f4b5c, 0.08 + j as f32 * 0.12, 0.021, wm, 0.012, 0.002, ww - 0.1); // rowki antypoślizgowe
    }
    g.mv(k, chrome, d * 0.4, 0.022, wm, 0.08, 0.004); // odpływ w podłodze
    g.b(k, TRIM, d - 0.045, 0.05, wm, 0.01, 0.1, ww - 0.08); // listwy przypodłogowe
    for w in [w0 + 0.045, w1 - 0.045] {
        g.b(k, TRIM, d / 2.0, 0.05, w, d - 0.08, 0.1, 0.01);
    }
    g.b(k, DECOR, d - 0.042, 1.02, wm, 0.006, 0.06, ww - 0.08); // pas dekoru
    g.b(k, DECOR, d / 2.0 + 0.1, 1.02, w1 - 0.042, d - 0.3, 0.06, 0.006);
    g.e(k, 0xcfe6ff, d - 0.05, H - 0.07, wm, 0.01, 0.012, ww - 0.12); // światło nastrojowe u sufitu
    g.e(k, 0xcfe6ff, d / 2.0, H - 0.07, w1 - 0.05, d - 0.2, 0.012, 0.01);

    // --- drzwi
    if mo.z0 > 0.0 {
        // otwarte drzwi składane (przy przedniej ściance), nadproże z lampką „wolne”
        g.b(k, 0xe7e2d6, 0.22, 0.97, w0 + 0.07, 0.4, 1.86, 0.04);
        g.b(k, 0xd6d1c4, 0.22, 0.97, w0 + 0.1, 0.36, 1.86, 0.02);
        g.mv(k, chrome, 0.4, 1.0, w0 + 0.12, 0.02, 0.3); // uchwyt
        g.b(k, WALL, 0.02, H - 0.1, wm, 0.04, 0.2, ww);
        g.e(k, 0x22c55e, -0.005, H - 0.1, w0 + 0.3, 0.01, 0.06, 0.12);
        g.e(k, 0xf8fafc, -0.005, H - 0.1, wm + 0.15, 0.008, 0.08, 0.12); // znak toalety
    } else {
        g.b(k, WALL, 0.02, H / 2.0, wm, 0.04, H, ww);
        let dw = ww - 0.2;
        g.b(k, 0xd6d1c4, -0.005, 0.97, wm, 0.01, 1.86, dw); // drzwi składane
        g.b(k, 0xb8b2a6, -0.011, 0.97, wm, 0.004, 1.84, 0.008); // zgięcie skrzydeł
        for dy in [0.45f32, 1.45] {
            g.b(k, 0xe4dfd4, -0.012, dy, wm - dw / 4.0, 0.003, 0.7, dw / 2.0 - 0.1); // płyciny
            g.b(k, 0xe4dfd4, -0.012, dy, wm + dw / 4.0, 0.003, 0.7, dw / 2.0 - 0.1);
        }
        let hw_ = w0 + 0.2;
        g.mv(k, chrome, -0.04, 1.0, hw_, 0.022, 0.32); // uchwyt
        for dy in [0.86f32, 1.14] {
            g.m(k, chrome, -0.025, dy, hw_, 0.03, 0.02, 0.02);
        }
        g.b(k, 0x1f2937, -0.013, 1.25, hw_, 0.006, 0.05, 0.1); // zamek ze wskaźnikiem
        g.e(k, 0x22c55e, -0.017, 1.25, hw_, 0.003, 0.03, 0.07); // „wolne”
        g.m(k, chrome, -0.02, 0.72, hw_ + 0.03, 0.03, 0.06, 0.1); // popielniczka
        g.b(k, 0xf8fafc, -0.012, 1.5, wm + 0.05, 0.003, 0.1, 0.1); // znak „nie palić”
        g.b(k, 0xdc2626, -0.014, 1.5, wm + 0.05, 0.002, 0.06, 0.06);
        g.e(k, 0x22c55e, -0.012, H - 0.1, w0 + 0.3, 0.01, 0.06, 0.12);
        g.e(k, 0xf8fafc, -0.012, H - 0.1, wm + 0.15, 0.008, 0.08, 0.12); // znak toalety
    }

    // --- muszla przy ścianie w1: osłona zespołu próżniowego, misa, deska, klapa, spłukiwanie
    let ta = (d * 0.55).max(0.4);
    let tw = w1 - 0.3;
    g.b(k, 0xe5e7eb, ta, 0.38, w1 - 0.1, 0.48, 0.76, 0.16); // osłona przy ścianie
    g.b(k, 0xd1d5db, ta, 0.765, w1 - 0.1, 0.5, 0.02, 0.17);
    g.b(k, 0xe5e7eb, ta, 0.2, tw + 0.04, 0.36, 0.4, 0.26); // cokół muszli
    g.mv(k, porcelain, ta, 0.2, tw - 0.02, 0.36, 0.4); // przód misy
    g.mv(k, Mat::new(0xf1f5f9, 0.5), ta, 0.415, tw - 0.01, 0.4, 0.03); // deska
    g.mv(k, Mat::new(0x94a3b8, 0.6), ta, 0.432, tw - 0.01, 0.25, 0.006); // otwór
    g.b(k, 0xf1f5f9, ta, 0.72, w1 - 0.2, 0.38, 0.5, 0.03); // podniesiona klapa
    g.b(k, 0xcbd5e1, ta, 0.47, w1 - 0.215, 0.1, 0.03, 0.03); // zawiasy
    g.b(k, 0x1e3a8a, ta + 0.25, 1.1, w1 - 0.044, 0.11, 0.07, 0.008); // przycisk spłukiwania
    g.e(k, 0x60a5fa, ta + 0.25, 1.1, w1 - 0.049, 0.07, 0.035, 0.003);
    // papier na rolce, poręcz, podajnik nakładek, przewijak, wezwanie personelu
    g.m(k, chrome, d - 0.07, 0.68, w1 - 0.26, 0.06, 0.13, 0.16);
    g.mw(k, porcelain, d - 0.11, 0.65, w1 - 0.26, 0.11, 0.12);
    g.mw(k, chrome, d - 0.07, 0.98, w1 - 0.45, 0.03, 0.42); // poręcz
    for dw in [-0.2f32, 0.2] {
        g.m(k, chrome, d - 0.055, 0.98, w1 - 0.45 + dw, 0.03, 0.04, 0.03);
    }
    g.b(k, 0xf1f5f9, d - 0.05, 1.35, w1 - 0.28, 0.02, 0.32, 0.26); // podajnik nakładek na deskę
    g.b(k, 0x94a3b8, d - 0.062, 1.47, w1 - 0.28, 0.004, 0.012, 0.18);
    g.b(k, 0xe9e4d8, ta, 1.45, w1 - 0.07, 0.62, 0.5, 0.06); // złożony przewijak
    g.b(k, 0xd6d1c4, ta, 1.45, w1 - 0.1, 0.56, 0.44, 0.004);
    g.b(k, 0x3b82f6, ta, 1.6, w1 - 0.103, 0.08, 0.08, 0.003); // znak przewijaka
    g.m(k, chrome, ta, 1.71, w1 - 0.11, 0.18, 0.03, 0.03); // uchwyt przewijaka
    g.b(k, 0xf1f5f9, ta - 0.34, 1.2, w1 - 0.043, 0.07, 0.07, 0.006); // wezwanie personelu
    g.e(k, 0xf59e0b, ta - 0.34, 1.2, w1 - 0.047, 0.035, 0.035, 0.003);

    // --- szafka z umywalką przy ścianie w0
    let sa = d * 0.42;
    let sl = (d * 0.55).min(0.72);
    g.b(k, 0xded8cc, sa, 0.43, w0 + 0.2, sl, 0.8, 0.32);
    g.e(k, 0xcfe6ff, sa, 0.035, w0 + 0.365, sl - 0.04, 0.008, 0.008); // światło pod szafką
    g.b(k, 0x9ca3af, sa, 0.04, w0 + 0.35, sl - 0.02, 0.06, 0.01); // cokół szafki
    g.b(k, 0xece7dc, sa - sl / 4.0, 0.38, w0 + 0.363, sl / 2.0 - 0.02, 0.6, 0.008); // drzwiczki
    g.m(k, chrome, sa - sl / 4.0 + sl / 4.0 - 0.06, 0.55, w0 + 0.372, 0.015, 0.12, 0.012);
    g.m(k, chrome, sa + sl / 4.0, 0.62, w0 + 0.366, sl / 2.0 - 0.06, 0.22, 0.008); // klapka na odpady
    g.b(k, 0x111827, sa + sl / 4.0, 0.7, w0 + 0.371, sl / 2.0 - 0.12, 0.02, 0.003);
    g.b(k, 0xe8e2d6, sa, 0.8, w0 + 0.362, sl - 0.04, 0.06, 0.006); // pas z otworem na chusteczki
    g.b(k, 0x1f2937, sa - sl / 4.0, 0.8, w0 + 0.366, 0.14, 0.015, 0.003);
    g.b(k, 0xf8fafc, sa, 0.85, w0 + 0.2, sl + 0.02, 0.04, 0.35); // blat
    g.b(k, 0xf8fafc, sa, 0.92, w0 + 0.05, sl + 0.02, 0.1, 0.02); // rant przy ścianie
    g.mv(k, porcelain, sa, 0.865, w0 + 0.21, 0.27, 0.012); // umywalka
    g.mv(k, Mat::new(0xb6c2cf, 0.7), sa, 0.872, w0 + 0.21, 0.22, 0.004);
    g.mv(k, chrome, sa, 0.876, w0 + 0.21, 0.035, 0.002); // odpływ
    g.mv(k, chrome, sa, 0.94, w0 + 0.08, 0.04, 0.14); // kran
    g.mw(k, chrome, sa, 1.0, w0 + 0.13, 0.025, 0.11); // wylewka
    g.b(k, 0x111827, sa, 0.965, w0 + 0.102, 0.012, 0.012, 0.004); // czujnik
    g.mv(k, chrome, sa + 0.18, 0.92, w0 + 0.08, 0.05, 0.1); // mydło
    g.m(k, chrome, sa + 0.18, 0.98, w0 + 0.1, 0.02, 0.012, 0.04);
    for (i, c) in [0x7c3aed, 0x0f766e].into_iter().enumerate() {
        g.mv(k, Mat::glass(c), sa - 0.2 + i as f32 * 0.06, 0.93, w0 + 0.08, 0.04, 0.11); // kosmetyki
        g.mv(k, chrome, sa - 0.2 + i as f32 * 0.06, 0.995, w0 + 0.08, 0.025, 0.02);
    }
    // lustro w ramie ze światłem, podajnik ręczników
    let ml = (sl - 0.02).min(0.7);
    g.m(k, chrome, sa, 1.45, w0 + 0.044, ml + 0.03, 0.71, 0.01);
    k.mb(Mat::glass(0xc7dcef), g.at(sa, 1.45, w0 + 0.051), g.sz(ml - 0.02, 0.66, 0.004));
    g.e(k, 0xfff2cc, sa, 1.84, w0 + 0.06, ml - 0.06, 0.03, 0.02);
    for da in [-(ml / 2.0 + 0.03), ml / 2.0 + 0.03] {
        g.e(k, 0xfff7e0, sa + da, 1.45, w0 + 0.046, 0.015, 0.6, 0.006); // światła przy lustrze
    }
    let pa = (sa + ml / 2.0 + 0.16).min(d - 0.12);
    g.m(k, chrome, pa, 1.3, w0 + 0.06, 0.24, 0.34, 0.04); // podajnik ręczników
    g.b(k, 0x111827, pa, 1.15, w0 + 0.081, 0.16, 0.012, 0.003);
    g.b(k, 0xf8fafc, pa, 1.14, w0 + 0.085, 0.13, 0.03, 0.004);
    // --- sufit: lampa, czujka dymu, maski tlenowe, znak „wróć na miejsce”
    g.e(k, 0xfff2cc, d / 2.0, H - 0.05, wm, 0.22, 0.01, 0.42);
    g.b(k, 0xd1d5db, d / 2.0, H - 0.044, wm, 0.26, 0.004, 0.46);
    g.cyl(k, 0xf8fafc, d * 0.3, H - 0.06, wm + 0.25, 0.1, 0.03, false);
    g.e(k, 0xef4444, d * 0.3 + 0.03, H - 0.076, wm + 0.25, 0.008, 0.004, 0.008);
    g.b(k, 0xe5e7eb, d * 0.7, H - 0.045, wm - 0.2, 0.26, 0.012, 0.16); // schowek z maskami
    g.b(k, 0x9ca3af, d * 0.7, H - 0.052, wm - 0.2, 0.2, 0.003, 0.004);
    g.b(k, 0xf8fafc, d - 0.045, 1.72, wm + 0.18, 0.006, 0.1, 0.22); // znak „wróć na miejsce”
    g.e(k, 0xf59e0b, d - 0.049, 1.72, wm + 0.12, 0.003, 0.05, 0.05);
}

/// Schowek (np. na wózki inwalidzkie i bagaż załogi): zamknięta szafa z drzwiami górnymi i dolnymi.
fn stowage(k: &mut K, mo: &Mono) {
    let g = Bay::new(mo);
    let (d, wm, ww) = (g.d, g.wm(), g.ww());
    g.b(k, 0xe2ddd0, d / 2.0, H / 2.0, wm, d, H, ww);
    for y in [0.5f32, 1.45] {
        g.b(k, 0xece7dc, -0.005, y, wm, 0.01, 0.88, ww - 0.08);
        g.b(k, 0x9ca3af, -0.015, y + 0.35, wm, 0.015, 0.03, 0.2);
    }
}

/// 14 foteli personelu jak na planie: za każdymi drzwiami po obu burtach (przodem do drzwi), przed drzwiami 2 i 3
/// po obu burtach i przed drzwiami 1 i 4 przy prawej burcie (tyłem do kierunku lotu).
fn jump_seats(k: &mut K) {
    let d = PAX_DOORS;
    let mut list = Vec::new();
    for dx in d {
        for s in [-1.0f32, 1.0] {
            list.push((dx + 0.79, -1.0, s));
        }
    }
    for dx in [d[1], d[2]] {
        for s in [-1.0f32, 1.0] {
            list.push((dx - 0.79, 1.0, s));
        }
    }
    for dx in [d[0], d[3]] {
        list.push((dx - 0.79, 1.0, -1.0));
    }
    for (xp, dir, sg) in list {
        jump_seat(k, xp, dir, sg);
    }
}

/// Składany fotel personelu na ściance `xp` (dir -1 – przodem do przodu samolotu) z szelkami, słuchawką
/// interkomu i latarką.
fn jump_seat(k: &mut K, xp: f32, dir: f32, sg: f32) {
    let fl = FLOOR;
    let x = |o: f32| xp + dir * o;
    let jz = (1.62f32).min(hw(fl + 0.05, xp) - 0.35) * sg;
    k.b(0xe7e2d6, [xp, fl + 1.0, jz], [0.08, 2.0, 0.62]); // panel ścienny
    k.b(0x334155, [x(0.07), fl + 0.93, jz], [0.07, 0.55, 0.44]); // oparcie
    k.b(0x334155, [x(0.07), fl + 1.33, jz], [0.07, 0.2, 0.3]); // zagłówek
    k.b(0x334155, [x(0.24), fl + 0.56, jz], [0.34, 0.07, 0.44]); // siedzisko
    for dz in [0.23f32, -0.23] {
        k.b(0x9ca3af, [x(0.19), fl + 0.52, jz + dz], [0.3, 0.04, 0.02]); // wsporniki
    }
    for dz in [0.1f32, -0.1] {
        k.b(0x64748b, [x(0.11), fl + 0.95, jz + dz], [0.02, 0.52, 0.05]); // szelki
    }
    k.b(0x64748b, [x(0.26), fl + 0.61, jz], [0.02, 0.05, 0.44]); // pas biodrowy
    k.b(0x1f2937, [x(0.045), fl + 1.6, jz - 0.22 * sg], [0.04, 0.18, 0.07]); // słuchawka interkomu
    k.b(0xf59e0b, [x(0.045), fl + 0.25, jz - 0.22 * sg], [0.05, 0.2, 0.07]); // latarka
    k.e(0x22c55e, [x(0.07), fl + 0.37, jz - 0.22 * sg], [0.01, 0.02, 0.02]);
}

/// Rura wzdłuż łamanej `pts` (promień `r`) z kulkami na załamaniach.
fn tube(k: &mut K, pts: &[Vec3], r: f32, mat: Mat) {
    for w in pts.windows(2) {
        if w[0].distance(w[1]) > 1e-4 {
            k.m.add(&Piece::tube(w[0], w[1], r, 10), mat, k.p);
        }
    }
    for q in &pts[1..pts.len().saturating_sub(1)] {
        k.m.add(&Piece::sphere(*q, r, 6), mat, k.p);
    }
}

/// Obejmy co `step` m wzdłuż łamanej (pierścienie trochę grubsze od rury).
fn clamps(k: &mut K, pts: &[Vec3], r: f32, step: f32, mat: Mat) {
    for w in pts.windows(2) {
        let d = w[1] - w[0];
        let l = d.length();
        if l < step {
            continue;
        }
        let n = (l / step) as usize;
        for i in 1..=n {
            let q = w[0] + d * (i as f32 / (n + 1) as f32);
            k.m.add(&Piece::cylinder(q, d, r + 0.008, 0.025, 10), mat, k.p);
        }
    }
}

/// Taśma grzewcza: brązowe opaski nawinięte gęsto na odcinek rury (od `a` do `b`).
fn heat_tape(k: &mut K, a: Vec3, b: Vec3, r: f32) {
    let d = b - a;
    let n = (d.length() / 0.06) as usize;
    for i in 0..=n {
        let q = a + d * (i as f32 / n.max(1) as f32);
        k.m.add(&Piece::cylinder(q, d, r + 0.004, 0.02, 10), Mat::new(0x9a3412, 0.35), k.p);
    }
}

/// Instalacja wody i ścieków (przebiegi z `plumbing`): dwa zbiorniki wody pitnej ze sprężarką powietrza,
/// izolowana magistrala do każdej kuchni i toalety z zaworami odcinającymi, odpływy szarej wody do dwóch
/// podgrzewanych masztów, rura podciśnieniowa od muszli do dwóch zbiorników ścieków z separatorem,
/// generatorem podciśnienia i odpowietrzeniem za burtę, rury spustu, płukania i napełniania do paneli obsługi.
fn water_waste(k: &mut K) {
    use super::plumbing as pl;
    let wx = WATER_X;
    let insul = Mat::new(0xe2e8f0, 0.25); // otulina wody pitnej
    let cold = Mat::metal(0x7dd3fc, 0.5); // odsłonięte złącza wody pitnej
    let grey = Mat::new(0x94a3b8, 0.35); // szara woda
    let vac = Mat::metal(0xb6bcc4, 0.55); // rura podciśnieniowa (tytan)
    let clamp = Mat::new(0x475569, 0.4);
    let valve = Mat::metal(0x9ca3af, 0.6);
    let handle = Mat::new(0xeab308, 0.4);
    // --- zbiorniki wody pitnej
    for z in [pl::TANK_Z, -pl::TANK_Z] {
        let c = Vec3::new(wx, pl::TANK_Y, z);
        tank(k, c, 0.38, 1.3, Mat::new(0xdbeafe, 0.45), Mat::new(0x475569, 0.4));
        // na górze: przetwornik ilości wody (z wtyczką i kablem), przyłącze powietrza i zawór odpowietrzający
        k.mb(Mat::new(0x64748b, 0.4), [wx + 0.25, pl::TANK_Y + 0.42, z], [0.16, 0.08, 0.12]);
        k.cyl(0x1f2937, [wx + 0.25, pl::TANK_Y + 0.48, z + 0.05], Vec3::Y, 0.04, 0.05, false);
        tube(k, &[Vec3::new(wx + 0.25, pl::TANK_Y + 0.5, z + 0.05), Vec3::new(wx + 0.25, pl::TANK_Y + 0.66, z + 0.05), Vec3::new(wx + 0.6, pl::TANK_Y + 0.66, z + 0.05)], 0.008, Mat::new(0x1f2937, 0.2));
        k.cyl(0x9ca3af, [wx - 0.3, pl::TANK_Y + 0.41, z], Vec3::Y, 0.07, 0.06, false);
        tube(k, &[Vec3::new(wx - 0.3, pl::TANK_Y + 0.44, z), Vec3::new(wx - 0.3, pl::TANK_Y + 0.62, z), Vec3::new(wx - 0.3, pl::TANK_Y + 0.62, 0.0)], 0.014, Mat::metal(0x93c5fd, 0.5));
        k.cyl(0x64748b, [wx + 0.55, pl::TANK_Y + 0.4, z], Vec3::Y, 0.05, 0.08, false); // zawór odpowietrzający
        // na dole: zawór napełniania i spustu z siłownikiem
        k.cyl(0x9ca3af, [wx + 0.2, pl::TANK_Y - 0.42, z], Vec3::Y, 0.08, 0.07, false);
        k.mb(Mat::new(0x334155, 0.35), [wx + 0.2, pl::TANK_Y - 0.48, z + 0.08], [0.08, 0.06, 0.1]);
        tube(k, &[Vec3::new(wx + 0.2, pl::TANK_Y - 0.45, z), Vec3::new(wx + 0.2, pl::TANK_Y - 0.5, z), Vec3::new(wx + 0.2, pl::TANK_Y - 0.5, 0.0)], 0.022, cold);
    }
    supports(k, wx, 1.3, pl::TANK_Z, pl::TANK_Y - 0.38);
    // sprężarka powietrza (silnik, głowica, filtr wlotu) na podstawie przy grodzi i przewód do zbiorników
    let c = pl::COMPRESSOR;
    k.mcyl(Mat::new(0x64748b, 0.4), c.to_array(), Vec3::Z, 0.22, 0.32);
    k.mcyl(Mat::metal(0x9ca3af, 0.5), (c + Vec3::new(0.0, 0.0, 0.2)).to_array(), Vec3::Z, 0.16, 0.1);
    k.mb(Mat::new(0x334155, 0.4), (c + Vec3::new(-0.12, 0.13, 0.0)).to_array(), [0.1, 0.08, 0.12]);
    k.mcyl(Mat::new(0x1f2937, 0.3), (c + Vec3::new(0.0, 0.0, -0.22)).to_array(), Vec3::Z, 0.12, 0.08); // filtr wlotu
    for dz in [-0.12f32, 0.12] {
        k.mb(Mat::new(0x475569, 0.4), (c + Vec3::new(0.0, -0.13, dz)).to_array(), [0.24, 0.04, 0.05]);
    }
    k.mb(Mat::new(0x475569, 0.4), (c + Vec3::new(0.0, -0.3, 0.0)).to_array(), [0.06, 0.3, 0.06]);
    tube(k, &pl::air_line(), 0.014, Mat::metal(0x93c5fd, 0.5));
    // rura napełniania i spustu do panelu w spodzie kadłuba, grzana taśmą przy poszyciu
    let fl = pl::fill_line();
    tube(k, &fl, 0.024, cold);
    heat_tape(k, fl[0], fl[1], 0.024);
    k.mb(Mat::new(0x334155, 0.4), (fl[0] + Vec3::Y * 0.02).to_array(), [0.2, 0.03, 0.16]); // złącze panelu od środka
    // --- magistrala wody pitnej w otulinie, obejmy, odgałęzienia z zaworami odcinającymi
    let main = pl::supply_main();
    tube(k, &main, 0.03, insul);
    clamps(k, &main, 0.03, 0.9, clamp);
    for o in pl::outlets() {
        let r = pl::supply_riser(&o);
        tube(k, &r, 0.022, insul);
        let vq = pl::supply_valve(&o);
        k.mcyl(valve, vq.to_array(), Vec3::Z, 0.06, 0.09);
        k.mb(handle, (vq + Vec3::Y * 0.045).to_array(), [0.012, 0.03, 0.08]); // dźwignia zaworu
        k.mcyl(cold, r[2].to_array(), Vec3::Y, 0.05, 0.03); // złącze pod podłogą
        // odpływ szarej wody: syfon pod podłogą i rura do magistrali
        let d = pl::drain_drop(&o);
        tube(k, &d, 0.02, grey);
        k.mcyl(grey, (d[1] + Vec3::Y * 0.04).to_array(), Vec3::Y, 0.06, 0.06);
    }
    // grzane odcinki magistrali wody tuż przy drzwiach (tam w locie najzimniej)
    for x in PAX_DOORS {
        heat_tape(k, Vec3::new(x - 0.6, pl::SUPPLY_Y, pl::SUPPLY_Z), Vec3::new(x + 0.6, pl::SUPPLY_Y, pl::SUPPLY_Z), 0.03);
    }
    // --- szara woda: magistrale do masztów, zejścia wzdłuż ściany ładowni, zawory i grzałki masztów
    for (m, mainl) in pl::drain_mains().iter().enumerate() {
        tube(k, mainl, 0.025, grey);
        clamps(k, mainl, 0.025, 1.0, clamp);
        let leg = pl::mast_leg(m);
        tube(k, &leg, 0.025, grey);
        clamps(k, &leg, 0.025, 0.5, clamp);
        let n = leg.len();
        heat_tape(k, leg[n - 2], leg[n - 1], 0.025);
        // zawór odpływu przy maszcie (zamknięty na ziemi, gdy maszt nie grzeje) i skrzynka sterownika grzałki
        let vq = leg[n - 2].lerp(leg[n - 1], 0.3);
        k.mcyl(valve, vq.to_array(), Vec3::X, 0.07, 0.1);
        k.mb(Mat::new(0x334155, 0.35), (leg[n - 3] + Vec3::new(0.18, 0.0, 0.0)).to_array(), [0.14, 0.1, 0.08]);
    }
    // --- ścieki: odgałęzienia od muszli z zaworami spłukiwania, rura podciśnieniowa, rozwidlenie do zbiorników
    for o in pl::lavs() {
        let br = pl::vac_branch(&o);
        tube(k, &br, 0.026, vac);
        // zawór spłukiwania (z siłownikiem) tuż pod muszlą i przewód wody do płukania misy
        k.mcyl(valve, (br[0] - Vec3::Y * 0.09).to_array(), Vec3::Y, 0.09, 0.08);
        k.mb(Mat::new(0x334155, 0.35), (br[0] + Vec3::new(0.08, -0.09, 0.0)).to_array(), [0.07, 0.06, 0.05]);
    }
    let vm = pl::vac_main();
    tube(k, &vm, 0.035, vac);
    clamps(k, &vm, 0.035, 0.9, clamp);
    for t in pl::vac_tees() {
        tube(k, &t, 0.035, vac);
    }
    // --- zbiorniki ścieków
    let sx = WASTE_X;
    for z in [pl::WASTE_Z, -pl::WASTE_Z] {
        let c = Vec3::new(sx, pl::WASTE_Y, z);
        tank(k, c, 0.4, 1.1, Mat::new(0xa8a29e, 0.4), Mat::new(0x44403c, 0.4));
        // na górze: wlot rury podciśnieniowej, separator powietrza (oddziela ścieki od powietrza)
        k.cyl(0x78716c, [sx - 0.2, pl::WASTE_Y + 0.44, z], Vec3::Y, 0.14, 0.08, false);
        k.cyl(0x78716c, [sx + 0.25, pl::WASTE_Y + 0.48, z], Vec3::Y, 0.18, 0.16, false);
        // dysze płukania: rurka z dyszami na górze zbiornika (płucze wnętrze po opróżnieniu)
        for dx in [-0.35f32, 0.0, 0.35] {
            k.cyl(0x9ca3af, [sx + dx, pl::WASTE_Y + 0.41, z + 0.2 * z.signum()], Vec3::Y, 0.035, 0.05, false);
        }
        k.b(0x60a5fa, [sx, pl::WASTE_Y + 0.45, z + 0.2 * z.signum()], [0.75, 0.025, 0.025]);
        // czujniki poziomu: dwa punktowe z boku i ciągły na górze
        for dy in [0.15f32, -0.1] {
            k.cyl(0x1f2937, [sx - 0.35, pl::WASTE_Y + dy, z + 0.41 * z.signum()], Vec3::Z, 0.05, 0.04, false);
        }
        k.mb(Mat::new(0x64748b, 0.4), [sx + 0.05, pl::WASTE_Y + 0.43, z - 0.12 * z.signum()], [0.14, 0.08, 0.1]);
        // na dole: zawór spustowy z dźwignią
        k.cyl(0x9ca3af, [sx + 0.3, pl::WASTE_Y - 0.44, z], Vec3::Y, 0.12, 0.08, false);
        k.b(0xb91c1c, [sx + 0.3, pl::WASTE_Y - 0.5, z + 0.08], [0.03, 0.03, 0.14]);
    }
    // odpowietrzenie z separatorów przez generator podciśnienia za burtę
    tube(k, &pl::vent_line(), 0.03, Mat::metal(0xa8a29e, 0.5));
    let mirror = pl::vent_line().iter().take(3).map(|q| *q * Vec3::new(1.0, 1.0, -1.0)).collect::<Vec<_>>();
    tube(k, &mirror, 0.03, Mat::metal(0xa8a29e, 0.5));
    tube(k, &[mirror[2], Vec3::new(pl::VAC_GEN.x, pl::WASTE_Y + 0.7, pl::WASTE_Z)], 0.03, Mat::metal(0xa8a29e, 0.5));
    // generator podciśnienia: dmuchawa w obudowie i silnik, zawór zwrotny na wylocie
    let g = pl::VAC_GEN;
    k.cyl(0x94a3b8, g.to_array(), Vec3::X, 0.3, 0.32, false);
    k.cyl(0x475569, [g.x - 0.23, g.y, g.z], Vec3::X, 0.2, 0.2, false);
    for i in 0..6 {
        k.cyl(0x334155, [g.x - 0.17 - i as f32 * 0.02, g.y, g.z], Vec3::X, 0.22, 0.008, false); // żebra silnika
    }
    k.mcyl(valve, (g + Vec3::new(-0.1, -0.24, 0.0)).to_array(), Vec3::Y, 0.08, 0.08);
    supports(k, sx, 1.1, pl::WASTE_Z, pl::WASTE_Y - 0.4);
    // spust do panelu obsługi toalet i rura płukania zbiorników
    tube(k, &pl::waste_drain(), 0.04, Mat::metal(0x8b8378, 0.45));
    let wd = pl::waste_drain();
    tube(k, &[Vec3::new(sx + 0.3, wd[0].y, -pl::WASTE_Z), Vec3::new(sx + 0.3, wd[0].y, wd[1].z)], 0.04, Mat::metal(0x8b8378, 0.45));
    k.mb(Mat::new(0x334155, 0.4), (wd[3] + Vec3::Y * 0.02).to_array(), [0.24, 0.03, 0.2]); // złącze panelu
    tube(k, &pl::rinse_line(), 0.016, Mat::metal(0x60a5fa, 0.5));
}

/// Zbiornik leżący wzdłuż x: walec z wypukłymi dnami (kompozyt nawijany), dwie obejmy z rzymskimi śrubami
/// i linie nawoju; `c` – środek, `r` – promień, `len` – długość części walcowej.
fn tank(k: &mut K, c: Vec3, r: f32, len: f32, mat: Mat, strap: Mat) {
    let tau = std::f32::consts::TAU;
    let ring = |dx: f32, rr: f32| -> Vec<Vec3> { (0..24).map(|i| { let a = i as f32 / 24.0 * tau; c + Vec3::new(dx, rr * a.sin(), rr * a.cos()) }).collect() };
    let mut rows = Vec::new();
    for i in 0..=6 {
        // dno: elipsa o głębokości 0,35 promienia
        let t = i as f32 / 6.0 * std::f32::consts::FRAC_PI_2;
        rows.push(ring(-len / 2.0 - 0.35 * r * t.cos(), (r * t.sin()).max(0.01)));
    }
    for i in 0..=6 {
        let t = (6 - i) as f32 / 6.0 * std::f32::consts::FRAC_PI_2;
        rows.push(ring(len / 2.0 + 0.35 * r * t.cos(), (r * t.sin()).max(0.01)));
    }
    k.m.add(&Piece::loft(&rows, true), mat, k.p);
    // linie nawoju (cienkie pierścienie) i obejmy z napinaczami na górze
    for i in 1..6 {
        let dx = -len / 2.0 + len * i as f32 / 6.0;
        k.m.add(&Piece::cylinder(c + Vec3::X * dx, Vec3::X, r + 0.002, 0.008, 24), Mat::new(0xc7d2dc, 0.4), k.p);
    }
    for dx in [-len * 0.3, len * 0.3] {
        k.m.add(&Piece::cylinder(c + Vec3::X * dx, Vec3::X, r + 0.012, 0.05, 24), strap, k.p);
        k.m.add_all(&Piece::cuboid(c + Vec3::new(dx, r + 0.03, 0.0), Vec3::new(0.03, 0.02, 0.06)), strap, k.p);
        k.m.add(&Piece::cylinder(c + Vec3::new(dx, r + 0.03, 0.0), Vec3::Z, 0.01, 0.16, 8), Mat::metal(0xb8bec6, 0.6), k.p);
    }
}

/// Podpora pary zbiorników (w x od `x - len/2` do `x + len/2`, w `±z`): siodła pod obejmami, belki poprzeczne
/// i słupki do wręgów w dnie kadłuba (zbiorniki nie wiszą w powietrzu).
fn supports(k: &mut K, x: f32, len: f32, z: f32, y_top: f32) {
    let steel = Mat::new(0x64748b, 0.4);
    let (yc, h, w) = crate::model::a350::fus_sec(x);
    for dx in [-len * 0.3, len * 0.3] {
        let xx = x + dx;
        // siodła (wyprofilowane pod zbiornik) i belka poprzeczna pod nimi
        for s in [1.0f32, -1.0] {
            k.mb(steel, [xx, y_top - 0.04, s * z], [0.08, 0.1, 0.5]);
        }
        let yb = y_top - 0.12;
        k.mb(steel, [xx, yb, 0.0], [0.08, 0.06, 2.0 * z + 0.6]);
        // słupki z belki do dna kadłuba (do wręgu od środka) ze stopkami
        for zz in [-z - 0.25, -0.15, 0.15, z + 0.25] {
            let kz = (zz.abs() / (w - 0.15)).powf(2.2);
            let yf = yc - (h - 0.15) * (1.0 - kz).max(0.0).powf(1.0 / 2.2);
            if yf < yb - 0.05 {
                k.mb(steel, [xx, (yb + yf) / 2.0, zz], [0.05, yb - yf, 0.05]);
                k.mb(steel, [xx, yf + 0.015, zz], [0.12, 0.03, 0.1]);
            }
        }
    }
}

/// Skala rozstawu foteli w zwężającym się kadłubie.
pub fn row_k(x: f32) -> f32 {
    ((hw(FLOOR + 0.6, x) - 0.12) / 2.75).min(1.0)
}

/// Zespoły foteli w rzędzie (pierwszy i ostatni środek fotela) – fotele stykające się podłokietnikami.
pub(super) fn groups(zs: &[f32], w: f32) -> Vec<(f32, f32)> {
    let mut out: Vec<(f32, f32)> = Vec::new();
    for &z in zs {
        match out.last_mut() {
            Some(g) if z - g.1 < w + 0.15 => g.1 = z,
            _ => out.push((z, z)),
        }
    }
    out
}

/// Nogi zespołu foteli (i szyny w podłodze pod nimi).
fn legs(g: (f32, f32), w: f32) -> [f32; 2] {
    [g.0 - w * 0.25, g.1 + w * 0.25]
}

/// Panele nad rzędem foteli premium albo ekonomicznych (PSU) – same fotele są z moda kabiny (`shell`).
fn pax_row(k: &mut K, r: &layout::Row) {
    let fl = FLOOR;
    let x = r.x;
    // panel nad fotelami (PSU) pod schowkami bocznymi (tuż pod dnem schowka, który idzie od 2,2 do 2,62 m od osi)
    let y = fl + 1.455;
    let bin_z = 2.41 * half_w(x, y) / half_w(0.0, y);
    let len = if r.class == Class::Premium { 1.1 } else { 0.8 } - 0.006;
    for sg in [1.0f32, -1.0] {
        let n = r.zs.iter().filter(|z| z.abs() > 1.3 && z.signum() == sg).count();
        psu(k, x, y + 0.015, bin_z * sg, len, 0.4, n, -sg);
    }
    bin_details(k, r);
}

/// Wysokość sufitu kabiny nad podłogą w odległości `z` od osi (bez schowków środkowych) – z bloków moda kabiny.
fn ceiling_at(z: f32) -> f32 {
    const PROF: [(f32, f32); 9] = [(0.0, 2.42), (0.86, 2.44), (0.9, 2.56), (1.14, 2.58), (1.46, 2.52), (1.52, 2.48), (1.58, 2.44), (1.62, 2.4), (1.7, 2.3)];
    let z = z.abs();
    for w in PROF.windows(2) {
        if z <= w[1].0 {
            let t = ((z - w[0].0) / (w[1].0 - w[0].0)).clamp(0.0, 1.0);
            return w[0].1 + (w[1].1 - w[0].1) * t;
        }
    }
    PROF[8].1
}

/// Zabudowa nad kuchniami i toaletami aż do sufitu (w samolocie nie ma nad nimi pustej szczeliny): płyta nad
/// dachem zabudowy z jasną listwą na styku.
fn closeouts(k: &mut K) {
    let fl = FLOOR;
    for mo in layout::monuments().iter().filter(|m| m.kind != Kind::RestStair) {
        let (z0, z1) = (mo.z0.max(-1.66), mo.z1.min(1.66));
        if z1 - z0 < 0.05 {
            continue;
        }
        let xc = (mo.x0 + mo.x1) / 2.0;
        let lx = mo.x1 - mo.x0;
        let n = ((z1 - z0) / 0.08).ceil() as usize;
        let dz = (z1 - z0) / n as f32;
        for i in 0..n {
            let z = z0 + dz * (i as f32 + 0.5);
            let top = ceiling_at(z) * half_w(xc, fl + 2.4) / half_w(0.0, fl + 2.4) + (1.0 - half_w(xc, fl + 2.4) / half_w(0.0, fl + 2.4)) * 0.0;
            let top = top.min(ceiling_at(z)) + 0.01;
            if top > H + 0.02 {
                k.b(0xe4e0d6, [xc, fl + (H + top) / 2.0, z], [lx, top - H, dz + 0.002]);
            }
        }
        k.b(0xcfcabd, [xc, fl + H + 0.008, (z0 + z1) / 2.0], [lx + 0.012, 0.016, z1 - z0]); // listwa na styku
    }
}

/// Przegrody między klasami (pierwsza–biznes, biznes–premium): ścianki przed pierwszym rzędem każdego bloku
/// foteli – przy burtach wygięte wzdłuż ściany kabiny, pośrodku do dna schowków; w przejściach szyna z zasłoną
/// zebraną przy przegrodzie. Od strony następnej klasy płyty z mocowaniami kołysek i kieszenie na gazety.
fn class_dividers(k: &mut K) {
    let fl = FLOOR;
    let d = PAX_DOORS;
    const WALL: u32 = 0xe9e5dc;
    for (x, aisle) in [(d[0] + 6.2, 0.95f32), (d[1] + 9.3, 1.36)] {
        let ah = 0.27; // pół szerokości przejścia
        let th = 0.05;
        // blok środkowy: od podłogi aż do sufitu (jak w kabinach A350 – pełna ściana z logo linii)
        let cz = aisle - ah;
        let ctop = ceiling_at(0.0) + 0.01;
        k.b(WALL, [x, fl + ctop / 2.0, 0.0], [th, ctop, 2.0 * cz]);
        for s in [1.0f32, -1.0] {
            k.m.add(&Piece::cylinder(Vec3::new(x, fl + ctop / 2.0, s * cz), Vec3::Y, th / 2.0, ctop, 10), Mat::new(WALL, 0.3), k.p);
            // bok: warstwy do ściany kabiny
            let z0 = aisle + ah;
            let mut y = 0.0f32;
            while y < 1.9 {
                let h = 0.1f32.min(1.9 - y);
                let zw = (half_w(x, fl + y + h / 2.0) - 0.07).min(ceiling_side(y + h));
                if zw > z0 + 0.05 {
                    k.b(WALL, [x, fl + y + h / 2.0, s * (z0 + zw) / 2.0], [th, h + 0.002, zw - z0]);
                }
                y += h;
            }
            k.m.add(&Piece::cylinder(Vec3::new(x, fl + 0.95, s * z0), Vec3::Y, th / 2.0, 1.9, 10), Mat::new(WALL, 0.3), k.p);
            // szyna zasłony nad przejściem i zebrana zasłona przy przegrodzie
            let ry = fl + ceiling_at(aisle) - 0.03;
            k.mb(Mat::metal(0xb8bec6, 0.5), [x, ry, s * aisle], [0.02, 0.02, 2.0 * ah + 0.1]);
            // zasłona od szyny do podłogi, zebrana przy przegrodzie (fałdy) i spięta opaską
            for (j, dz) in [0.0f32, 0.07, 0.14].iter().enumerate() {
                let zc = s * (aisle + ah - 0.05 - dz);
                let len = ry - fl - 0.03;
                k.m.add(&Piece::cylinder(Vec3::new(x + if j % 2 == 0 { 0.0 } else { 0.03 }, fl + 0.02 + len / 2.0, zc), Vec3::Y, 0.045, len, 12), Mat::new(0x334155, 0.1), k.p);
            }
            k.m.add(&Piece::cylinder(Vec3::new(x + 0.015, fl + 1.0, s * (aisle + ah - 0.12)), Vec3::Y, 0.12, 0.03, 14), Mat::metal(0xc7cbd1, 0.5), k.p); // opaska
        }
        // od strony następnej klasy: płyty mocowań kołysek i kieszenie
        // logo linii na środkowej ścianie od strony następnej klasy (jasna tabliczka)
        k.mb(Mat::new(0xd4d0c6, 0.5), [x + th / 2.0 + 0.004, fl + 1.95, 0.0], [0.006, 0.12, 0.6]);
        for z in [-cz * 0.5, cz * 0.5] {
            k.mb(Mat::metal(0x9ca3af, 0.5), [x + th / 2.0 + 0.004, fl + 1.25, z], [0.008, 0.1, 0.32]);
            for e in [-0.12f32, 0.12] {
                k.mb(Mat::new(0x374151, 0.3), [x + th / 2.0 + 0.01, fl + 1.25, z + e], [0.006, 0.03, 0.03]);
            }
            k.b(0x1f2937, [x + th / 2.0 + 0.012, fl + 0.6, z], [0.02, 0.25, 0.36]); // kieszeń
        }
        for s in [1.0f32, -1.0] {
            k.b(0x1f2937, [x + th / 2.0 + 0.012, fl + 0.6, s * (aisle + ah + 0.5)], [0.02, 0.25, 0.36]);
        }
    }
}

/// Zasięg przegrody bocznej ku burcie na wysokości `y` nad podłogą: do dna schowka bocznego.
fn ceiling_side(y: f32) -> f32 {
    if y > 1.45 { 2.15 } else { 9.0 }
}

/// Uchwyt drzwiczek schowka: wgłębienie z drążkiem w środku, zaokrąglone końce.
fn grip(k: &mut K, c: Vec3) {
    let dark = Mat::new(0x30343b, 0.4);
    k.mb(dark, [c.x, c.y, c.z], [0.13, 0.022, 0.004]);
    for s in [1.0f32, -1.0] {
        k.m.add(&Piece::cylinder(c + Vec3::X * s * 0.065, Vec3::Z, 0.011, 0.004, 12), dark, k.p);
    }
    k.m.add(&Piece::cylinder(c, Vec3::X, 0.006, 0.12, 10), Mat::metal(0xc7cbd1, 0.6), k.p);
}

/// Panel obsługi pasażera (PSU) przyklejony spodem do powierzchni na wysokości `y`: płyta z zaokrąglonymi brzegami,
/// nad każdym z `n` foteli lampka do czytania w oprawce, obrotowy nawiew (kulka w pierścieniu) i okrągły przycisk
/// wezwania; w środku głośnik i podświetlany panel znaków (zapiąć pasy, zakaz palenia); z przodu klapka masek
/// z wpuszczoną szczeliną i zamkiem. `aisle` – strona przejścia (z), ku której są przyciski (0 – środek).
#[allow(clippy::too_many_arguments)]
fn psu(k: &mut K, x: f32, y: f32, zc: f32, len: f32, wide: f32, n: usize, aisle: f32) {
    let _ = aisle;
    let body = Mat::new(0xe7e5e0, 0.35);
    let th = 0.026;
    let yc = y - th / 2.0;
    // płyta z zaokrąglonymi brzegami (wałki wzdłuż obu krawędzi)
    k.mb(body, [x, yc, zc], [len, th, wide - th]);
    for s in [1.0f32, -1.0] {
        k.m.add(&Piece::cylinder(Vec3::new(x, yc, zc + s * (wide - th) / 2.0), Vec3::X, th / 2.0, len, 10), body, k.p);
    }
    let yb = y - th; // spód panelu
    let dark = Mat::new(0x2b2f36, 0.5);
    let bezel = Mat::metal(0xc7cbd1, 0.6);
    // klapka masek z przodu: wpuszczona szczelina dookoła i zamek
    let (mx, ml, mw) = (x - 0.01, 0.17, wide - 0.06);
    for (c, sz) in [
        ([mx - ml / 2.0, zc], [0.004, mw]),
        ([mx + ml / 2.0, zc], [0.004, mw]),
        ([mx, zc - mw / 2.0], [ml, 0.004]),
        ([mx, zc + mw / 2.0], [ml, 0.004]),
    ] {
        k.mb(dark, [c[0], yb - 0.0005, c[1]], [sz[0], 0.002, sz[1]]);
    }
    k.mb(dark, [mx + ml / 2.0 - 0.03, yb - 0.001, zc], [0.012, 0.003, 0.05]);
    // nad każdym fotelem: lampka, nawiew, wezwanie
    let n = n.max(1);
    let step = (wide - 0.08) / n as f32;
    let lx = x - len * 0.3;
    for i in 0..n {
        let z = zc - (wide - 0.08) / 2.0 + step * (i as f32 + 0.5);
        k.m.add(&Piece::cylinder(Vec3::new(lx, yb - 0.003, z - 0.035), Vec3::Y, 0.034, 0.006, 16), bezel, k.p);
        k.cyl(0xfff3d6, [lx, yb - 0.0065, z - 0.035], Vec3::Y, 0.05, 0.002, true); // soczewka lampki
        k.m.add(&Piece::cylinder(Vec3::new(lx, yb - 0.004, z + 0.035), Vec3::Y, 0.028, 0.008, 16), dark, k.p);
        k.m.add(&Piece::sphere(Vec3::new(lx, yb - 0.01, z + 0.035), 0.019, 10), bezel, k.p); // kulka nawiewu
        k.m.add(&Piece::cylinder(Vec3::new(lx, yb - 0.028, z + 0.035), Vec3::Y, 0.008, 0.012, 10), dark, k.p);
        // przyciski: wezwanie (niebieski) i włącznik lampki – okrągłe, przy tylnej krawędzi
        k.m.add(&Piece::cylinder(Vec3::new(lx - 0.085, yb - 0.002, z - 0.02), Vec3::Y, 0.014, 0.004, 14), bezel, k.p);
        k.cyl(0x60a5fa, [lx - 0.085, yb - 0.0045, z - 0.02], Vec3::Y, 0.02, 0.002, true);
        k.m.add(&Piece::cylinder(Vec3::new(lx - 0.085, yb - 0.002, z + 0.02), Vec3::Y, 0.014, 0.004, 14), bezel, k.p);
        k.cyl(0xe5e7eb, [lx - 0.085, yb - 0.0045, z + 0.02], Vec3::Y, 0.02, 0.002, true);
    }
    // panel znaków: ciemna zaokrąglona tabliczka z dwoma podświetlonymi symbolami
    let sx = x + len * 0.3;
    let sw = 0.2f32.min(wide * 0.5);
    k.mb(dark, [sx, yb - 0.003, zc], [0.06, 0.006, sw - 0.06]);
    for s in [1.0f32, -1.0] {
        k.m.add(&Piece::cylinder(Vec3::new(sx, yb - 0.003, zc + s * (sw - 0.06) / 2.0), Vec3::Y, 0.03, 0.006, 14), dark, k.p);
        let iz = zc + s * sw * 0.22;
        k.cyl(0xf8fafc, [sx, yb - 0.0065, iz], Vec3::Y, 0.026, 0.001, true);
    }
    // głośnik (kratka) przy jednej krawędzi
    let gz = zc + if wide > 0.6 { 0.3 } else { 0.13 };
    k.m.add(&Piece::cylinder(Vec3::new(sx, yb - 0.002, gz), Vec3::Y, 0.032, 0.004, 16), Mat::new(0xa1a1aa, 0.3), k.p);
    for d in [0.012f32, 0.022] {
        k.m.add(&Piece::cylinder(Vec3::new(sx, yb - 0.0045, gz), Vec3::Y, d, 0.001, 16), dark, k.p);
    }
}

/// Nad rzędem premium i ekonomicznym: panel pod schowkiem środkowym (fotele środkowe też mają lampki, nawiewy,
/// wezwanie i klapkę masek), uchwyty drzwiczek schowków, szwy między drzwiczkami, numer rzędu pod schowkiem
/// bocznym i listwy światła LED wzdłuż schowków. Przekrój schowków i sufitu – z bloków moda kabiny
/// (odległość od osi, wysokość nad podłogą): dno schowka środkowego 2,02 m do ±0,52 m, jego drzwiczki do
/// (±0,9 m, 2,52 m); drzwiczki schowka bocznego od (1,72 m, 2,26 m) do (2,24 m, 1,54 m).
fn bin_details(k: &mut K, r: &layout::Row) {
    let fl = FLOOR;
    let x = r.x;
    let pitch = if r.class == Class::Premium { 1.1 } else { 0.8 };
    let s = |z: f32, y: f32| z * half_w(x, fl + y) / half_w(0.0, fl + y);
    let centre = layout::centre_bins(x) && layout::bin_free(x, 0.0);
    // pod schowkiem środkowym, a pod odpoczynkiem personelu – na obniżonym suficie: ten sam panel na całą szerokość
    // czwórki środkowej
    let under_rest = layout::rest_zone(x);
    if centre || under_rest {
        let y = if under_rest { fl + REST_BIN_Y } else { fl + 2.02 };
        let n = r.zs.iter().filter(|z| z.abs() < 1.3).count();
        psu(k, x, y, 0.0, pitch - 0.006, 0.9, n, 0.0);
    }
    if centre {
        // drzwiczki schowka środkowego: uchwyt przy dolnej krawędzi i szwy (co drugi rząd) po obu stronach
        for sg in [1.0f32, -1.0] {
            grip(k, Vec3::new(x, fl + 2.05, sg * (s(0.6, 2.05) + 0.004)));
            if r.zs.len() > 1 {
                let xs = x + pitch / 2.0;
                let prof = [(0.52f32, 2.04f32), (0.66, 2.08), (0.76, 2.16), (0.84, 2.24), (0.86, 2.3), (0.9, 2.5)];
                for w in prof.windows(2) {
                    let a = Vec3::new(xs, fl + w[0].1 - 0.004, sg * (s(w[0].0, w[0].1) + 0.004));
                    let b = Vec3::new(xs, fl + w[1].1 - 0.004, sg * (s(w[1].0, w[1].1) + 0.004));
                    k.m.add(&Piece::tube(a, b, 0.004, 4), Mat::new(0x9ca3af, 0.3), k.p);
                }
            }
            // listwa LED nad schowkiem środkowym (świeci na sufit)
            k.e(0xdbeafe, [x, fl + 2.5, sg * s(0.92, 2.5)], [pitch, 0.012, 0.02]);
        }
    }
    for sg in [1.0f32, -1.0] {
        // schowek boczny: uchwyt drzwiczek przy dolnej krawędzi, szew, listwa LED u góry
        grip(k, Vec3::new(x, fl + 1.6, sg * (s(2.12, 1.6) - 0.006)));
        let xs = x + pitch / 2.0;
        let prof = [(1.72f32, 2.26f32), (1.78, 2.1), (1.82, 1.96), (1.86, 1.88), (1.9, 1.82), (2.04, 1.7), (2.18, 1.58), (2.24, 1.54)];
        for w in prof.windows(2) {
            let a = Vec3::new(xs, fl + w[0].1 - 0.004, sg * (s(w[0].0, w[0].1) - 0.004));
            let b = Vec3::new(xs, fl + w[1].1 - 0.004, sg * (s(w[1].0, w[1].1) - 0.004));
            k.m.add(&Piece::tube(a, b, 0.004, 4), Mat::new(0x9ca3af, 0.3), k.p);
        }
        k.e(0xdbeafe, [x, fl + 2.29, sg * s(1.69, 2.29)], [pitch, 0.012, 0.02]);
        // numer rzędu: jasna tabliczka na dolnej krawędzi drzwiczek, od strony przejścia
        let nz = sg * s(2.2, 1.57);
        k.m.add(&Piece::cylinder(Vec3::new(x - 0.25, fl + 1.57, nz), Vec3::Z, 0.016, 0.004, 14), Mat::new(0xe5e7eb, 0.4), k.p);
        k.m.add(&Piece::cylinder(Vec3::new(x - 0.21, fl + 1.57, nz), Vec3::Z, 0.016, 0.004, 14), Mat::new(0xe5e7eb, 0.4), k.p);
        k.mb(Mat::new(0xe5e7eb, 0.4), [x - 0.23, fl + 1.57, nz], [0.04, 0.032, 0.004]);
        for (dx, h) in [(-0.245f32, 0.016f32), (-0.225, 0.016), (-0.205, 0.016)] {
            k.mb(Mat::new(0x1f2937, 0.3), [x + dx, fl + 1.57, nz - sg * 0.0025], [0.004, h, 0.002]); // numer rzędu i litery miejsc
        }
    }
    ceiling_row(k, x, pitch, centre);
}

/// Sufit nad przejściem (między schowkiem bocznym a środkowym, a bez schowka środkowego – nad całą szerokością):
/// szwy paneli co rząd, szczelina wywiewu klimatyzacji, co kilka rzędów głośnik i czujka dymu, a pośrodku
/// (bez schowka środkowego) pas światła.
fn ceiling_row(k: &mut K, x: f32, pitch: f32, centre: bool) {
    let fl = FLOOR;
    // przekrój sufitu nad przejściem (od osi, nad podłogą) – z bloku moda kabiny
    const PROF: [(f32, f32); 8] = [(0.82, 2.62), (1.14, 2.58), (1.46, 2.52), (1.52, 2.48), (1.58, 2.44), (1.62, 2.4), (1.66, 2.36), (1.7, 2.3)];
    let cy = |z: f32| -> f32 {
        for w in PROF.windows(2) {
            if z <= w[1].0 {
                let t = ((z - w[0].0) / (w[1].0 - w[0].0)).clamp(0.0, 1.0);
                return w[0].1 + (w[1].1 - w[0].1) * t;
            }
        }
        PROF[7].1
    };
    let sc = |z: f32, y: f32| z * half_w(x, fl + y) / half_w(0.0, fl + y);
    let n = (x / pitch).round() as i32;
    let seam = Mat::new(0xb8bcc4, 0.3);
    for sg in [1.0f32, -1.0] {
        let z0 = if centre { 0.95 } else { 0.0 };
        // szew między panelami sufitu (na granicy rzędów)
        let xs = x + pitch / 2.0;
        let pts: Vec<Vec3> = (0..=6)
            .map(|i| {
                let z = z0 + (1.68 - z0) * i as f32 / 6.0;
                let y = if z < 0.82 { 2.62 } else { cy(z) };
                Vec3::new(xs, fl + y - 0.006, sg * sc(z, y))
            })
            .collect();
        for w in pts.windows(2) {
            k.m.add(&Piece::tube(w[0], w[1], 0.004, 4), seam, k.p);
        }
        // szczelina nawiewu wzdłuż sufitu tuż nad listwą światła schowka
        k.b(0x374151, [x, fl + cy(1.6) - 0.005, sg * sc(1.6, cy(1.6))], [pitch - 0.04, 0.01, 0.03]);
        // głośnik (okrągła kratka) co trzeci rząd, czujka dymu co piąty
        if n.rem_euclid(3) == 0 {
            let z = 1.25;
            let y = cy(z);
            k.cyl(0x9ca3af, [x, fl + y - 0.006, sg * sc(z, y)], Vec3::Y, 0.14, 0.012, false);
            for d in [0.03f32, 0.06] {
                k.m.add(&Piece::cylinder(Vec3::new(x, fl + y - 0.013, sg * sc(z, y)), Vec3::Y, d, 0.004, 16), Mat::new(0x4b5563, 0.3), k.p);
            }
        }
        if n.rem_euclid(5) == 0 && sg > 0.0 {
            let z = 1.05;
            let y = cy(z);
            k.cyl(0xf3f4f6, [x + 0.2, fl + y - 0.015, sc(z, y)], Vec3::Y, 0.11, 0.03, false);
            k.e(0x22c55e, [x + 0.2, fl + y - 0.032, sc(z, y) + 0.03], [0.008, 0.004, 0.008]);
        }
    }
    if !centre {
        // pas światła pośrodku sufitu
        k.e(0xe0f2fe, [x, fl + 2.415, 0.0], [pitch, 0.01, 0.16]);
    }
}

/// Apartament pierwszej klasy (1-1-1) jak w A350-1000 JAL: wysokie jasne ścianki z zaokrągloną krawędzią,
/// brązową listwą, światłem LED i falistą fakturą od środka; od przejścia przesuwne drzwi z kratką w stylu shoji
/// i szafa z lustrem; szeroki fotel z pikowanej bordowej skóry z zagłówkiem i poduszką; przed nim czerwony puf
/// (także siedzisko dla gościa, z pasem) z kocem i dywanik; na przedniej ściance duży ekran (43″); przy burcie
/// blat z brązową krawędzią, pilotem dotykowym, lampką, wodą i kosmetyczką.
fn first_suite(k: &mut K, x: f32, z: f32) {
    const SHELL: u32 = 0xdfe2e6;
    const TILE: u32 = 0xeceef0;
    const LEATHER: u32 = 0x6e2f37;
    const SEAM: u32 = 0x4f1f27;
    const RED: u32 = 0x9b2335;
    const TOP: u32 = 0xf5f3ef;
    const DOORWOOD: u32 = 0x5e3d2b;
    let bronze = Mat::metal(0x9c7650, 0.55);
    let chrome = Mat::metal(0xd9dde2, 0.8);
    let fl = FLOOR;
    const WH: f32 = 1.38; // wysokość ścianek
    // strona „zewnętrzna” (do burty; środkowy apartament ma ją po lewej); `p` – punkt w układzie apartamentu:
    // dx wzdłuż kabiny (przód = −), y od podłogi, dz w poprzek (+ do strony zewnętrznej)
    let s = if z.abs() < 0.3 { 1.0 } else { z.signum() };
    let p = |dx: f32, y: f32, dz: f32| [x + dx, fl + y, z + dz * s];
    let sz = |a: f32, b: f32, c: f32| [a, b, c];
    // szerokość: środkowy 1,1 m, przy burtach do wyłożenia kabiny (najwyżej 1,2 m)
    let (ha, ho) = if s.abs() > 0.5 && z.abs() > 0.3 {
        (0.6, (hw(fl + WH, x) - 0.06 - z.abs()).clamp(0.45, 0.6))
    } else {
        (0.55, 0.55)
    };
    let zc = (ho - ha) / 2.0; // środek wnętrza (dz)
    let wi = ha + ho; // szerokość wnętrza
    let (xf, xb) = (-0.95, 0.95); // przód i tył
    let len = xb - xf;

    // --- ścianka: płyta, zaokrąglona krawędź, brązowa listwa, cokół; `dz` – jej położenie, `a`,`b` – od–do (dx)
    let wall_x = |k: &mut K, dz: f32, a: f32, b: f32| {
        let (m, l) = ((a + b) / 2.0, b - a);
        k.b(SHELL, p(m, WH / 2.0, dz), sz(l, WH, 0.05));
        k.mcyl(Mat::new(SHELL, 0.4), p(m, WH, dz), Vec3::X, 0.05, l);
        k.mb(bronze, p(m, WH - 0.07, dz), sz(l, 0.018, 0.056));
        k.b(0x3f3a3a, p(m, 0.04, dz), sz(l, 0.08, 0.056));
    };
    let wall_z = |k: &mut K, dx: f32| {
        k.b(SHELL, p(dx, WH / 2.0, zc), sz(0.06, WH, wi + 0.05));
        k.mcyl(Mat::new(SHELL, 0.4), p(dx, WH, zc), Vec3::Z, 0.06, wi + 0.05);
        k.mb(bronze, p(dx, WH - 0.07, zc), sz(0.066, 0.018, wi + 0.05));
    };
    wall_z(k, xb - 0.03); // tylna
    wall_z(k, xf + 0.03); // przednia
    wall_x(k, ho, xf, xb); // zewnętrzna
    // od przejścia: z przodu szafa, pośrodku przejście z drzwiami, z tyłu stała ścianka
    let (d0, d1) = (-0.42, 0.33);
    wall_x(k, -ha, xf, d0);
    wall_x(k, -ha, d1, xb);
    k.mb(bronze, p(d0, WH / 2.0, -ha), sz(0.03, WH, 0.06)); // ościeżnica
    k.mb(bronze, p(d1, WH / 2.0, -ha), sz(0.03, WH, 0.06));
    // pasek LED od środka pod krawędzią ścianek
    k.e(0xfff1dc, p(0.0, WH - 0.1, ho - 0.03), sz(len - 0.1, 0.012, 0.006));
    k.e(0xfff1dc, p(xb - 0.065, WH - 0.1, zc), sz(0.006, 0.012, wi - 0.1));
    // falista faktura ścianki zewnętrznej od środka: płytki ustawione na przemian pod kątem
    for i in 0..7 {
        for j in 0..4 {
            let a = if (i + j) % 2 == 0 { 0.16 } else { -0.16 };
            let dx = xf + 0.55 + i as f32 * 0.19;
            k.r(TILE, p(dx, 0.82 + j as f32 * 0.12, ho - 0.032), sz(0.17, 0.105, 0.008), [0.0, a * s, 0.0], false);
        }
    }

    // --- przesuwne drzwi shoji: rama z ciemnego drewna, mleczna płycina, kratka; część apartamentów zamknięta
    let open = z < 0.3;
    let dw = d1 - d0 + 0.04;
    let dm = if open { d1 + dw / 2.0 - 0.05 } else { (d0 + d1) / 2.0 };
    let dz = -ha - 0.045;
    k.b(DOORWOOD, p(dm, 0.66, dz), sz(dw, 1.24, 0.03));
    k.b(0xf3efe6, p(dm, 0.7, dz), sz(dw - 0.08, 1.0, 0.034));
    for i in 1..4 {
        k.b(DOORWOOD, p(dm - dw / 2.0 + 0.04 + i as f32 * (dw - 0.08) / 4.0, 0.7, dz), sz(0.012, 1.0, 0.038));
    }
    for j in 0..6 {
        k.b(DOORWOOD, p(dm, 0.2 + j as f32 * 0.2, dz), sz(dw - 0.08, 0.012, 0.038));
    }
    k.mb(bronze, p(dm - dw / 2.0 + 0.06, 0.95, dz - 0.025), sz(0.02, 0.22, 0.015)); // uchwyt
    k.mb(chrome, p((d0 + xb) / 2.0, 1.31, -ha - 0.045), sz(xb - d0, 0.015, 0.03)); // prowadnica
    // numer apartamentu na ściance od przejścia
    k.b(0x2b2b2b, p(xf + 0.25, WH - 0.2, -ha - 0.03), sz(0.14, 0.07, 0.006));
    k.e(0xf5f5f4, p(xf + 0.25, WH - 0.2, -ha - 0.034), sz(0.09, 0.035, 0.004));

    // --- szafa z lustrem (przy przejściu, z przodu); drzwi zwrócone do fotela
    let (wx0, wx1, wd) = (xf + 0.06, d0 - 0.02, 0.3);
    let wm = (wx0 + wx1) / 2.0;
    let wz = -ha + wd / 2.0 + 0.03;
    k.b(SHELL, p(wm, 0.64, wz), sz(wx1 - wx0, 1.28, wd));
    k.b(TOP, p(wx1 + 0.005, 0.64, wz), sz(0.012, 1.18, wd - 0.04)); // drzwiczki
    k.mb(Mat::glass(0xc7d2dc), p(wx1 + 0.013, 0.86, wz), sz(0.006, 0.55, wd - 0.1)); // lustro
    k.mb(bronze, p(wx1 + 0.02, 0.62, wz + wd / 2.0 - 0.05), sz(0.02, 0.2, 0.018)); // uchwyt
    k.mb(bronze, p(wm, 1.285, wz), sz(wx1 - wx0, 0.012, wd)); // brązowy daszek
    k.e(0xfff1dc, p(wx1 + 0.01, 1.22, wz), sz(0.006, 0.01, wd - 0.06));

    // --- dywanik i puf z poduszką w czerwieni (siedzisko dla gościa, z pasem), złożony koc
    k.b(RED, p(-0.3, 0.004, zc), sz(1.1, 0.006, wi - 0.1));
    // między szafą a ścianką zewnętrzną
    let free0 = -ha + 0.03 + wd;
    let (ox, ow) = (xf + 0.4, (ho - free0 - 0.08).min(0.62));
    let oz = (free0 + ho) / 2.0;
    k.b(0x3f3a3a, p(ox, 0.2, oz), sz(0.56, 0.4, ow));
    k.b(RED, p(ox, 0.43, oz), sz(0.58, 0.07, ow + 0.02));
    for i in 0..3 {
        k.b(0x7d1a2a, p(ox - 0.2 + i as f32 * 0.2, 0.468, oz), sz(0.008, 0.004, ow)); // przeszycia
    }
    k.b(0x4b5563, p(ox + 0.12, 0.47, oz - ow / 2.0 + 0.05), sz(0.06, 0.01, 0.08)); // klamra pasa
    k.b(0xe7e2d6, p(ox - 0.08, 0.49, oz), sz(0.34, 0.05, ow - 0.12)); // koc
    k.b(0xc9c2b4, p(ox - 0.08, 0.517, oz), sz(0.34, 0.006, ow - 0.12));

    // --- ekran 43″ na przedniej ściance (nad pufem), obraz z niebem o zmierzchu i rozkładem lotu
    let (sw, sh) = ((wi - 0.12).min(0.86), 0.5);
    let sz0 = oz;
    k.b(0x111418, p(xf + 0.075, 1.0, sz0), sz(0.03, sh + 0.04, sw + 0.04));
    k.e(0x3c3f7a, p(xf + 0.092, 1.13, sz0), sz(0.006, sh * 0.48, sw));
    k.e(0xa0583f, p(xf + 0.092, 0.88, sz0), sz(0.006, sh * 0.48, sw));
    k.e(0xe9a86b, p(xf + 0.094, 0.99, sz0), sz(0.006, 0.02, sw));
    k.e(0xffd38a, p(xf + 0.095, 1.02, sz0 + sw * 0.22 * s), sz(0.004, 0.05, 0.05)); // słońce
    k.e(0xffffff, p(xf + 0.096, 1.17, sz0 - sw * 0.3 * s), sz(0.004, 0.05, 0.2));
    k.e(0xdc2626, p(xf + 0.096, 1.07, sz0 - sw * 0.33 * s), sz(0.004, 0.035, 0.12));

    // --- fotel: obudowa, siedzisko i oparcie z pikowanej skóry (przeszycia w poprzek), zagłówek, poduszka
    let (sx, sw2) = (0.28, (wi - 0.36).clamp(0.62, 0.74));
    let sc = zc - 0.06;
    k.b(SHELL, p(sx + 0.05, 0.15, sc), sz(0.84, 0.3, sw2 + 0.04));
    k.mb(bronze, p(sx + 0.05, 0.3, sc), sz(0.85, 0.012, sw2 + 0.05));
    k.b(LEATHER, p(sx, 0.43, sc), sz(0.7, 0.14, sw2));
    for i in 0..4 {
        k.b(SEAM, p(sx - 0.24 + i as f32 * 0.16, 0.502, sc), sz(0.008, 0.004, sw2 - 0.04));
    }
    let back = [x + sx + 0.4, fl + 0.82, z + sc * s];
    let th: f32 = -0.2;
    let at = |lx: f32, ly: f32| [back[0] + lx * th.cos() - ly * th.sin(), back[1] + lx * th.sin() + ly * th.cos(), back[2]];
    k.r(LEATHER, back, [0.15, 0.7, sw2], [0.0, 0.0, th], false);
    for j in 0..5 {
        k.r(SEAM, at(-0.077, -0.26 + j as f32 * 0.13), [0.004, 0.008, sw2 - 0.04], [0.0, 0.0, th], false);
    }
    k.r(LEATHER, at(0.0, 0.42), [0.17, 0.15, sw2 - 0.12], [0.0, 0.0, th], false); // zagłówek
    k.r(0xf8f7f4, at(-0.14, 0.12), [0.1, 0.26, sw2 - 0.26], [0.0, 0.0, th - 0.1], false); // poduszka
    // podłokietnik od przejścia: skóra i brązowa listwa
    let az = sc - sw2 / 2.0 - 0.06;
    k.b(SHELL, p(sx + 0.08, 0.32, az), sz(0.72, 0.64, 0.1));
    k.b(LEATHER, p(sx + 0.08, 0.66, az), sz(0.7, 0.05, 0.11));
    k.mb(bronze, p(sx + 0.08, 0.63, az - 0.056), sz(0.72, 0.012, 0.004));

    // --- blat przy burcie: obudowa, blat z brązową krawędzią, pilot dotykowy, lampka, woda, kosmetyczka
    let cz = ho - 0.13;
    let (c0, c1) = (-0.2, 0.88);
    let cm = (c0 + c1) / 2.0;
    k.b(SHELL, p(cm, 0.36, cz), sz(c1 - c0, 0.72, 0.18));
    k.b(TOP, p(cm, 0.735, cz), sz(c1 - c0 + 0.02, 0.03, 0.2));
    k.mcyl(bronze, p(cm, 0.735, cz - 0.1), Vec3::X, 0.03, c1 - c0 + 0.02);
    k.r(0x15181d, p(0.0, 0.79, cz + 0.02), [0.16, 0.012, 0.1], [0.0, 0.0, 0.5], false); // pilot
    for i in 0..3 {
        k.e(0xef4444, p(-0.02 + i as f32 * 0.025, 0.8, cz + 0.02), sz(0.014, 0.012, 0.06));
    }
    k.mcyl(bronze, p(0.62, 0.77, cz + 0.03), Vec3::Y, 0.06, 0.012); // lampka: podstawa,
    k.mcyl(bronze, p(0.62, 0.9, cz + 0.03), Vec3::Y, 0.014, 0.26); // ramię
    k.mcyl(Mat::emit(0xfff2cc), p(0.58, 1.03, cz + 0.03), Vec3::Y, 0.09, 0.03); // klosz
    k.mb(bronze, p(0.6, 1.045, cz + 0.03), sz(0.1, 0.012, 0.1));
    k.mcyl(Mat::glass(0xbfdbfe), p(0.35, 0.83, cz + 0.05), Vec3::Y, 0.06, 0.18); // woda
    k.mcyl(Mat::new(0x1d4ed8, 0.4), p(0.35, 0.93, cz + 0.05), Vec3::Y, 0.03, 0.03);
    k.b(0x7c2d12, p(0.12, 0.79, cz + 0.03), sz(0.2, 0.08, 0.1)); // kosmetyczka
    k.b(0xd6b17a, p(0.12, 0.835, cz + 0.03), sz(0.18, 0.006, 0.006));
    // przycisk wezwania i gniazda na boku blatu
    k.e(0x60a5fa, p(-0.3, 0.6, cz - 0.092), sz(0.03, 0.03, 0.004));
    k.b(0x111827, p(-0.2, 0.6, cz - 0.092), sz(0.05, 0.03, 0.004));
}

/// Fotel biznes w „jodełkę” (1-2-1, rozstaw 46″): fotel skośnie, osłona prywatności, konsola z lampką,
/// podnóżek pod ekranem wsunięty obok fotela z przodu, pościel.
fn business_suite(k: &mut K, x: f32, z: f32) {
    const LEATHER: u32 = 0x6b4f3f;
    const SHELL: u32 = 0xddd5c6;
    const WOOD: u32 = 0x8b6b4a;
    // skrócenie wzdłuż fotela, żeby rzędy co 1,05 m zachodziły na siebie jak w prawdziwej jodełce
    const S: f32 = 0.72;
    let th = z.signum() * if z.abs() > 1.0 { -0.36 } else { 0.36 };
    let at = |dx: f32, dy: f32, dz0: f32| -> [f32; 3] {
        let (dx, dz) = (dx * S, dz0 * z.signum());
        [x + dx * th.cos() + dz * th.sin(), FLOOR + dy, z - dx * th.sin() + dz * th.cos()]
    };
    let r = |rz: f32| [0.0, th, rz];
    let sz = |s: [f32; 3]| [s[0] * S, s[1], s[2]];
    let win = z.abs() > 1.0;
    let (shl, shx) = if win { (1.5, 0.12) } else { (2.0, -0.1) };
    k.r(0x3b2f28, at(0.15, 0.13, 0.0), sz([1.0, 0.26, 0.56]), r(0.0), false);
    k.r(LEATHER, at(0.12, 0.44, 0.0), sz([0.62, 0.12, 0.54]), r(0.0), false);
    k.r(LEATHER, at(0.56, 0.86, 0.0), [0.13, 0.78, 0.54], r(-0.22), false);
    k.r(0xe7e2d6, at(0.68, 1.33, 0.0), [0.11, 0.24, 0.44], r(-0.22), false);
    k.r(LEATHER, at(0.2, 0.64, -0.33), sz([0.62, 0.08, 0.1]), r(0.0), false);
    // podnóżek i ścianka przednia z ekranem
    k.r(0x4a3a30, at(-0.78, 0.33, 0.0), sz([0.44, 0.36, 0.5]), r(0.0), false);
    k.r(LEATHER, at(-0.78, 0.52, 0.0), sz([0.42, 0.04, 0.48]), r(0.0), false);
    k.r(0xcfc7b8, at(-1.02, 0.55, 0.0), [0.05, 1.1, 0.66], r(0.0), false);
    k.r(0x1f2937, at(-0.995, 0.98, 0.0), [0.02, 0.42, 0.62], r(0.0), false);
    k.r(0x12304f, at(-0.985, 0.98, 0.0), [0.01, 0.36, 0.56], r(0.0), true);
    // osłona prywatności z listwą z drewna, schowek z lusterkiem
    k.r(SHELL, at(shx, 0.62, 0.37), sz([shl, 1.24, 0.05]), r(0.0), false);
    k.r(WOOD, at(shx, 1.25, 0.37), sz([shl, 0.035, 0.1]), r(0.0), false);
    k.r(0xcfc7b8, at(0.62, 0.92, 0.31), sz([0.32, 0.26, 0.1]), r(0.0), false);
    k.r(0xc7d2fe, at(0.62, 0.92, 0.255), sz([0.24, 0.18, 0.01]), r(0.0), false);
    // konsola od przejścia: blat, lampka, panel sterowania fotelem
    k.r(SHELL, at(0.55, 0.36, -0.42), sz([0.55, 0.72, 0.2]), r(0.0), false);
    k.r(WOOD, at(0.55, 0.735, -0.42), sz([0.57, 0.03, 0.22]), r(0.0), false);
    k.cyl(0x9ca3af, at(0.72, 0.85, -0.44), Vec3::Y, 0.03, 0.2, false);
    k.cyl(0xfff2cc, at(0.72, 0.97, -0.44), Vec3::Y, 0.1, 0.05, true);
    k.r(0x1f2937, at(0.32, 0.69, -0.34), sz([0.14, 0.01, 0.06]), r(0.0), false);
    k.r(0x3b82f6, at(0.32, 0.696, -0.34), sz([0.1, 0.005, 0.04]), r(0.0), true);
    // poduszka na oparciu, złożony koc na podnóżku
    k.r(0xf1f5f9, at(0.45, 0.63, 0.0), [0.12, 0.22, 0.38], r(-0.25), false);
    k.r(0x475569, at(-0.78, 0.57, 0.0), sz([0.36, 0.05, 0.44]), r(0.0), false);
}

/// Wykładziny klas, zasłonki między klasami, znaki EXIT nad drzwiami, chodniki i ścieżki ewakuacyjne
/// w przejściach, szyny foteli, światła nad schowkami i sufitu, listwa pod oknami.
fn cabin_dressing(k: &mut K) {
    let fl = FLOOR;
    let zones = layout::zones();
    // zasłonki: pierwsza klasa | biznes, biznes | premium
    for x in [zones[0].x1, zones[3].x0] {
        let a = zones[1].aisle;
        for sg in [1.0f32, -1.0] {
            k.b(0x9ca3af, [x, fl + 1.98, (a + 0.15) * sg], [0.03, 0.03, 0.7]); // szyna
            k.b(0x4b5a78, [x, fl + 1.0, (a + 0.45) * sg], [0.03, 1.94, 0.1]); // zasłonka (odsunięta pod ścianę foteli)
        }
    }
    for dx in PAX_DOORS {
        for sg in [1.0f32, -1.0] {
            let z = (hw(fl + 2.0, dx) - 0.7).max(0.4) * sg;
            k.b(0xe5e7eb, [dx + 0.02, fl + 2.0, z], [0.03, 0.15, 0.38]);
            k.e(0x22c55e, [dx, fl + 2.0, z], [0.03, 0.12, 0.34]);
        }
    }
    for zn in &zones {
        let (x0, x1) = (zn.x0, zn.x1);
        let (xm, len) = ((x0 + x1) / 2.0, x1 - x0);
        let carpet = match zn.class {
            Class::First => Some(0x4a3b36),
            Class::Business => Some(0x5a4a42),
            Class::Premium => Some(0x463f55),
            Class::Economy => None,
        };
        match carpet {
            Some(col) => {
                let w = hw(fl, x0).min(hw(fl, x1)) - 0.05;
                k.b(col, [xm, fl + 0.006, 0.0], [len, 0.004, 2.0 * w]);
            }
            None => {
                for sg in [1.0f32, -1.0] {
                    k.b(0x2f3b52, [xm, fl + 0.006, zn.aisle * sg], [len, 0.004, 0.52]); // chodnik
                }
            }
        }
        for sg in [1.0f32, -1.0] {
            k.e(0xfacc15, [xm, fl + 0.012, (zn.aisle - 0.25) * sg], [len, 0.006, 0.03]); // ścieżka ewakuacyjna
        }
        let (zs, w): (&[f32], f32) = match zn.class {
            Class::Premium => (&layout::PREM_Z, layout::PREM_W),
            Class::Economy => (&layout::ECO_Z, layout::ECO_W),
            _ => continue,
        };
        for g in groups(zs, w) {
            for zr in legs(g, w) {
                k.b(0x9ca3af, [xm, fl + 0.008, zr], [len, 0.006, 0.03]); // szyny foteli
            }
        }
    }
    // światło sufitu (w szczelinie pośrodku) – do obniżonego sufitu pod odpoczynkiem personelu
    let (cx0, cx1) = ((PAX_DOORS[0] + 1.5).max(CREW_REST_FWD[1] + 0.1), CREW_REST_AFT[0]);
    let mid = (cx0 + cx1) / 2.0;
    k.e(0x93c5fd, [mid, 2.14 + FUS_DY, 0.0], [cx1 - cx0, 0.02, 0.28]);
}

/// Instalacje nad sufitem: kanał klimatyzacji z kołnierzami, wieszakami i odgałęzieniami do nawiewów;
/// korytka kablowe z wiązkami zasilania i światłowodem.
fn overhead(k: &mut K) {
    let (d0, d1) = ((PAX_DOORS[0] + 2.1).max(CREW_REST_FWD[1] + 0.3), PAX_DOORS[3] + 1.5);
    let dy = 2.42 + FUS_DY;
    let dr = 0.22;
    let mut x = d0;
    let mut seg = 0;
    // przy przedziale odpoczynku personelu kanał rozdziela się na dwa mniejsze, biegnące za jego ścianami
    let split = |xm: f32| xm > CREW_REST_AFT[0] - 0.7 && xm < CREW_REST_AFT[1] + 0.7;
    let (sy, sz) = (FLOOR + 2.75, REST_HW + 0.25);
    while x < d1 - 0.6 {
        let xm = x + 0.62;
        let (yc, h, _) = fus_sec(xm);
        let top = yc + h;
        if split(xm) {
            for s in [1.0f32, -1.0] {
                k.cyl(0xc3ced6, [xm, sy, sz * s], Vec3::X, 0.26, 1.2, false);
                k.cyl(0x7b8a96, [x, sy, sz * s], Vec3::X, 0.31, 0.05, false);
                k.b(0x8b939c, [xm, sy + 0.16, sz * s], [0.05, 0.06, 0.3]); // obejma do wręgi
            }
            // rozgałęzienie (przed przedziałem) i połączenie (za nim): poprzeczny kanał od środka do burt
            for (edge, other) in [(x, xm - 1.24), (x + 1.24, xm + 1.24)] {
                if !split(other) {
                    k.cyl(0xc3ced6, [edge, (dy + sy) / 2.0, 0.0], Vec3::Z, 0.3, 2.0 * sz + 0.26, false);
                }
            }
            x += 1.24;
            seg += 1;
            continue;
        }
        let y = dy;
        k.cyl(0xc3ced6, [xm, y, 0.0], Vec3::X, 2.0 * dr, 1.2, false); // odcinek (izolacja)
        k.cyl(0x7b8a96, [x, y, 0.0], Vec3::X, 2.0 * dr + 0.05, 0.05, false); // kołnierz
        let hang = (top - 0.08 - y - dr).max(0.02);
        for z in [0.16f32, -0.16] {
            k.b(0x8b939c, [xm, y + dr + hang / 2.0, z], [0.025, hang, 0.025]); // wieszak
        }
        k.b(0x8b939c, [xm, y + dr + 0.01, 0.0], [0.05, 0.02, 0.4]); // obejma
        if seg % 2 == 0 {
            for s in [1.0f32, -1.0] {
                // odgałęzienie do nawiewów nad fotelami (kończy się nad sufitem)
                k.r(0xc3ced6, [xm, dy - 0.17, 0.55 * s], [0.13, 0.13, 0.75], [0.5 * s, 0.0, 0.0], false);
            }
        }
        x += 1.24;
        seg += 1;
    }
    let (t0, t1) = (PAX_DOORS[0], PAX_DOORS[3] - 1.0);
    let mid = (t0 + t1) / 2.0;
    for s in [1.0f32, -1.0] {
        let z = 1.32 * s;
        k.b(0x6b7280, [mid, 2.15 + FUS_DY, z], [t1 - t0, 0.015, 0.3]); // dno korytka
        for dz in [0.15f32, -0.15] {
            k.b(0x6b7280, [mid, 2.19 + FUS_DY, z + dz], [t1 - t0, 0.08, 0.012]);
        }
        for (dz, d, col, lift) in [(-0.08f32, 0.06f32, 0xd1d5dbu32, 0.0f32), (0.0, 0.07, 0x4b5563, 0.0), (0.08, 0.05, 0xe5e7eb, 0.0), (0.03, 0.035, 0x3b82f6, 0.05)] {
            k.cyl(col, [mid, 2.19 + FUS_DY + lift, z + dz * s], Vec3::X, d, t1 - t0, false);
        }
        let mut x = t0 + 0.3;
        while x < t1 {
            k.b(0x9ca3af, [x, 2.27 + FUS_DY, z], [0.03, 0.26, 0.34]); // wspornik
            x += 1.24;
        }
    }
}

/// Dno schowka środkowego pod przedziałem odpoczynku (nad podłogą kabiny): na tej samej wysokości co zwykły
/// schowek środkowy – przedział leży nad schowkami, więc linia schowków biegnie przez całą kabinę bez uskoku.
pub const REST_BIN_Y: f32 = 2.02;

/// Schowki środkowe pod przedziałem odpoczynku (od `x0` do `x1`): ten sam kształt co zwykły schowek środkowy
/// (płaskie dno, zaokrąglone boki), ale płytszy i zawieszony pod obniżonym sufitem; drzwiczki co rząd ze szwami
/// i uchwytami, zaślepki na końcach.
fn rest_bins(k: &mut K, x0: f32, x1: f32) {
    let fl = FLOOR;
    let top = REST_FLOOR - 0.06 - fl; // tuż nad spodem obniżonego sufitu
    let b = REST_BIN_Y;
    // profil prawej połowy (od osi, nad podłogą): dno, zaokrąglenie, bok drzwiczek
    let half: [(f32, f32); 8] = [(0.0, b), (0.3, b), (0.52, b + 0.02), (0.66, b + 0.06), (0.76, b + 0.14), (0.84, b + 0.22), (0.88, b + 0.3), (0.9, top)];
    let mut ring: Vec<(f32, f32)> = half.iter().rev().map(|&(z, y)| (z, y)).collect();
    ring.extend(half.iter().skip(1).map(|&(z, y)| (-z, y)));
    ring.push((0.0, top)); // góra (zamyka przekrój)
    let body = Mat::new(0xe9e6df, 0.35);
    let row = |x: f32, rev: bool| -> Vec<Vec3> {
        let mut v: Vec<Vec3> = ring.iter().map(|&(z, y)| Vec3::new(x, fl + y, z)).collect();
        if rev {
            v.reverse();
        }
        v
    };
    for rev in [false, true] {
        k.m.add(&Piece::loft(&[row(x0, rev), row(x1, rev)], true), body, k.p);
    }
    // szwy drzwiczek i uchwyty co rząd foteli ekonomicznych (0,8 m), zaślepki końców
    let seam = Mat::new(0x9ca3af, 0.3);
    let mut x = x0 + 0.8;
    while x < x1 - 0.1 {
        for sg in [1.0f32, -1.0] {
            for w in half[2..].windows(2) {
                let a = Vec3::new(x, fl + w[0].1 - 0.003, sg * (w[0].0 + 0.003));
                let c = Vec3::new(x, fl + w[1].1 - 0.003, sg * (w[1].0 + 0.003));
                k.m.add(&Piece::tube(a, c, 0.004, 4), seam, k.p);
            }
        }
        x += 0.8;
    }
    let mut x = x0 + 0.4;
    while x < x1 - 0.2 {
        for sg in [1.0f32, -1.0] {
            grip(k, Vec3::new(x, fl + b + 0.035, sg * 0.605));
        }
        x += 0.8;
    }
    for xe in [x0, x1] {
        k.mb(Mat::new(0xd9d5cb, 0.35), [xe, fl + (b + top) / 2.0, 0.0], [0.02, top - b, 1.8]);
    }
}

/// Od strony kabiny obniżony sufit pod przedziałem odpoczynku nie kończy się pionową ścianą: jak w samolocie
/// przechodzi łagodnym, zaokrąglonym łukiem w sufit nad przejściami (podobnie jak boki schowka środkowego),
/// a z przodu i z tyłu – pochyłą osłoną w zwykły sufit. Profil (od osi, wysokość nad podłogą kabiny).
fn rest_fairing(k: &mut K, x0: f32, x1: f32, yb: f32) {
    let fl = FLOOR;
    let lo = yb - fl; // spód obniżonego sufitu nad podłogą
    let mat = Mat::new(0xeeeae0, 0.35);
    // łuk boczny: od krawędzi obniżonego sufitu do sufitu nad przejściem
    let prof = |zt: f32| -> Vec<(f32, f32)> {
        let top = ceiling_at(zt);
        (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                let a = t * std::f32::consts::FRAC_PI_2;
                // ćwiartka elipsy: najpierw poziomo na zewnątrz, potem stromo w górę
                (REST_HW + (zt - REST_HW) * a.sin(), lo + (top - lo) * (1.0 - a.cos()))
            })
            .collect()
    };
    let zt = 1.5f32;
    let ramp = 0.45f32; // długość pochyłej osłony z przodu i z tyłu
    let p = prof(zt);
    for s in [1.0f32, -1.0] {
        // wzdłuż przedziału: loft profilu, z przodu i z tyłu dociągnięty do sufitu
        let row = |x: f32, lift: f32| -> Vec<Vec3> {
            let mut v: Vec<Vec3> = p.iter().map(|&(z, y)| Vec3::new(x, fl + y + (ceiling_at(z) - y) * lift, s * z)).collect();
            // druga (górna) strona powłoki – żeby z każdej strony była widoczna
            let back: Vec<Vec3> = p.iter().rev().map(|&(z, y)| Vec3::new(x, fl + y + (ceiling_at(z) - y) * lift + 0.012, s * (z + 0.012))).collect();
            v.extend(back);
            v
        };
        let mut rows = Vec::new();
        for i in 0..=6 {
            let t = i as f32 / 6.0;
            rows.push(row(x0 - ramp * (1.0 - t), (1.0 - t).powi(2)));
        }
        rows.push(row(x1, 0.0));
        for i in 0..=6 {
            let t = i as f32 / 6.0;
            rows.push(row(x1 + ramp * t, t.powi(2)));
        }
        k.m.add(&Piece::loft(&rows, false), mat, k.p);
    }
    // pochyła osłona z przodu i z tyłu nad środkiem (|z| < REST_HW): od obniżonego sufitu do zwykłego
    for (xe, dir) in [(x0, -1.0f32), (x1, 1.0)] {
        let n = 8;
        let mut rows = Vec::new();
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let x = xe + dir * ramp * t;
            let mut v = Vec::new();
            for j in 0..=10 {
                let z = -REST_HW + 2.0 * REST_HW * j as f32 / 10.0;
                let top = ceiling_at(z);
                v.push(Vec3::new(x, fl + lo + (top - lo) * (1.0 - (1.0 - t).powi(2)), z));
            }
            for j in (0..=10).rev() {
                let z = -REST_HW + 2.0 * REST_HW * j as f32 / 10.0;
                let top = ceiling_at(z);
                v.push(Vec3::new(x, fl + lo + (top - lo) * (1.0 - (1.0 - t).powi(2)) + 0.012, z));
            }
            rows.push(v);
        }
        k.m.add(&Piece::loft(&rows, false), mat, k.p);
    }
}

/// Wysokość poszycia od środka (bez wręg) nad punktem `z` przekroju w miejscu `x`.
fn skin_y(x: f32, z: f32) -> f32 {
    let (yc, h, w) = fus_sec(x);
    yc + h * (1.0 - (z.abs() / w).min(1.0).powf(2.2)).max(0.0).powf(1.0 / 2.2)
}

/// Strop przedziału odpoczynku: pod wręgami, pośrodku najwyżej, ku ścianom bocznym (|z| = `REST_HW`) niżej.
fn rest_roof(x: f32, z: f32) -> f32 {
    let c = (skin_y(x, 0.3) - 0.17).min(REST_TOP);
    let e = (skin_y(x, REST_HW) - 0.17).min(c);
    c + (e - c) * (z.abs() / REST_HW).min(1.0)
}

/// Płyta `outer` (x od–do, z od–do) na wysokości `y` z prostokątnym otworem `hole`.
fn slab_with_hole(k: &mut K, col: u32, y: f32, th: f32, o: [f32; 4], h: [f32; 4]) {
    let h = [h[0].max(o[0]), h[1].min(o[1]), h[2].max(o[2]), h[3].min(o[3])];
    let mut part = |x0: f32, x1: f32, z0: f32, z1: f32| {
        if x1 - x0 > 0.005 && z1 - z0 > 0.005 {
            k.b(col, [(x0 + x1) / 2.0, y, (z0 + z1) / 2.0], [x1 - x0, th, z1 - z0]);
        }
    };
    part(o[0], h[0], o[2], o[3]);
    part(h[1], o[1], o[2], o[3]);
    part(h[0], h[1], o[2], h[2]);
    part(h[0], h[1], h[3], o[3]);
}

/// Przedział odpoczynku załogi nad obniżonym sufitem kabiny.
struct Rest {
    x0: f32,
    x1: f32,
    /// Zabudowa schodów pod przedziałem (x od–do, z od–do).
    stair: [f32; 4],
    /// Schody wychodzą do przodu (wyjście przy `stair[0]`), inaczej do tyłu (przy `stair[1]`).
    up_fwd: bool,
    /// Środki koi (po jednej przy każdej burcie).
    bunks: &'static [f32],
    /// Fotel w przedsionku (odpoczynek pilotów).
    seat: bool,
}

/// Odpoczynek załóg: personelu nad tylną kabiną (wejście przy drzwiach 4) i pilotów nad wejściem przy drzwiach 1.
fn crew_rests(k: &mut K) {
    const AFT_BUNKS: [f32; 3] = [CREW_REST_AFT[0] + 1.02, CREW_REST_AFT[0] + 3.0, CREW_REST_AFT[0] + 4.98];
    const FWD_BUNKS: [f32; 1] = [CREW_REST_FWD[1] - 1.02];
    rest_room(k, &Rest { x0: CREW_REST_AFT[0], x1: CREW_REST_AFT[1], stair: REST_STAIR, up_fwd: true, bunks: &AFT_BUNKS, seat: false });
    rest_bins(k, CREW_REST_AFT[0], REST_STAIR[0] - 0.05);
    rest_room(k, &Rest { x0: CREW_REST_FWD[0], x1: CREW_REST_FWD[1], stair: REST_STAIR_FWD, up_fwd: false, bunks: &FWD_BUNKS, seat: true });
}

/// Koja wzdłuż samolotu (środek `bx`, poduszka z przodu): rama, materac, poduszka, koc, pas, lampka do czytania
/// i zasłona od przejścia. `w` – szerokość, `h` – wysokość przedziału nad podłogą `yf`.
fn bunk(k: &mut K, bx: f32, yf: f32, z: f32, w: f32, h: f32) {
    let s = z.signum();
    k.b(0x4f6b8a, [bx, yf + 0.06, z], [1.95, 0.12, w]); // rama
    k.b(0xe2e8f0, [bx, yf + 0.15, z], [1.9, 0.07, w - 0.04]); // materac
    k.b(0xf8fafc, [bx - 0.78, yf + 0.22, z], [0.3, 0.08, (w - 0.2).max(0.3)]); // poduszka
    k.b(0x1e3a8a, [bx + 0.3, yf + 0.195, z], [1.2, 0.025, w - 0.02]); // koc
    k.b(0x334155, [bx - 0.1, yf + 0.215, z], [0.06, 0.01, w + 0.01]); // pas
    k.e(0xfff2cc, [bx - 0.6, yf + h - 0.03, z + s * 0.15], [0.1, 0.02, 0.1]); // lampka
    // zasłona od przejścia zsunięta w harmonijkę przy wezgłowiu, z szyną pod stropem
    k.b(0x8b9bb4, [bx - 0.86, yf + h / 2.0 + 0.05, z - s * (w / 2.0 + 0.01)], [0.18, h - 0.12, 0.04]);
    k.b(0x9ca3af, [bx, yf + h - 0.04, z - s * (w / 2.0 + 0.01)], [1.9, 0.015, 0.015]);
    // siatka na drobiazgi przy ścianie
    k.b(0x7c8aa0, [bx + 0.35, yf + 0.4, z + s * (w / 2.0 - 0.02)], [0.45, 0.16, 0.012]);
}

/// Przedział odpoczynku nad obniżonym sufitem kabiny: od spodu obniżony panel sufitu (z otworem nad zabudową
/// schodów), podłoga z otworem na schody, strop pod wręgami, ściany. Schody wychodzą do przedsionka
/// (poręcz wokół otworu, schowki na rzeczy osobiste, panel z interkomem i światłem, gaśnica, kaptur
/// przeciwdymny, u pilotów fotel); od przedsionka zasłona do części z kojami (przegrody, maski tlenowe,
/// lampki, siatki). W przekroju połowę zdejmuje cięcie.
fn rest_room(k: &mut K, r: &Rest) {
    const WALL: u32 = 0xe8e3d8;
    const HW: f32 = REST_HW;
    let (x0, x1, yf) = (r.x0, r.x1, REST_FLOOR);
    let cy = yf - 0.07;
    let st = r.stair;
    // otwór nad schodami: tyle, ile stopnie (szerokość jak w `rest_stair`)
    let zc = (st[2] + st[3]) / 2.0;
    let sw = (st[3] - st[2] - 0.16).min(0.84);
    let hatch = [st[0], st[1], zc - sw / 2.0 - 0.05, zc + sw / 2.0 + 0.05];
    // obniżony sufit kabiny (z otworem nad zabudową) i podłoga przedziału (z otworem nad schodami)
    slab_with_hole(k, 0xeeeae0, cy, 0.03, [x0, x1, -HW, HW], st);
    slab_with_hole(k, 0xc8c2b6, yf - 0.025, 0.05, [x0, x1, -HW, HW], hatch);
    rest_fairing(k, x0, x1, cy - 0.015);
    // strop i ściany boczne odcinkami, za poszyciem
    let n = ((x1 - x0) / 0.35).ceil() as usize;
    let dx = (x1 - x0) / n as f32;
    for i in 0..n {
        let xm = x0 + dx * (i as f32 + 0.5);
        let (c, e) = (rest_roof(xm, 0.0), rest_roof(xm, HW));
        let l = HW.hypot(c - e);
        let ang = ((c - e) / l).asin();
        for s in [1.0f32, -1.0] {
            k.r(WALL, [xm, (c + e) / 2.0 + 0.015, s * HW / 2.0], [dx + 0.004, 0.03, l], [s * ang, 0.0, 0.0], false);
            k.b(WALL, [xm, (cy + e) / 2.0, s * HW], [dx + 0.004, e - cy, 0.05]);
        }
        k.e(0xfff2cc, [xm, c - 0.02, 0.0], [dx * 0.7, 0.01, 0.05]); // światło w przejściu
    }
    // ściany czołowe: do krawędzi stropu i schodkowo pod jego skosem
    for x in [x0, x1] {
        let (c, e) = (rest_roof(x, 0.0), rest_roof(x, HW));
        k.b(WALL, [x, (cy + e) / 2.0, 0.0], [0.04, e - cy, 2.0 * HW]);
        for j in 0..4 {
            let (ya, yb) = (e + (c - e) * j as f32 / 4.0, e + (c - e) * (j + 1) as f32 / 4.0);
            k.b(WALL, [x, (ya + yb) / 2.0, 0.0], [0.04, yb - ya, 2.0 * HW * (1.0 - (j + 1) as f32 / 4.0)]);
        }
    }
    // koje (poduszką do przodu), przegrody między nimi, maski tlenowe
    let bz = HW - 0.37;
    let (bmin, bmax) = (r.bunks.iter().fold(f32::MAX, |a, &b| a.min(b)) - 0.99, r.bunks.iter().fold(f32::MIN, |a, &b| a.max(b)) + 0.99);
    for &b in r.bunks {
        for z in [bz, -bz] {
            let h = rest_roof(b, z.abs() + 0.2) - yf;
            bunk(k, b, yf, z, 0.7, h);
            let ry = rest_roof(b, z.abs());
            k.b(0x94a3b8, [b - 0.15, ry - 0.025, z], [0.3, 0.02, 0.2]); // schowek masek tlenowych
            k.e(0x22c55e, [b - 0.3, ry - 0.03, z + 0.12], [0.02, 0.01, 0.02]);
        }
    }
    let mut ends: Vec<f32> = r.bunks.iter().flat_map(|&b| [b - 0.99, b + 0.99]).collect();
    ends.sort_by(f32::total_cmp);
    ends.dedup_by(|a, b| (*a - *b).abs() < 0.05);
    for x in ends {
        for z in [bz, -bz] {
            let h = rest_roof(x, z.abs() + 0.35) - yf;
            k.b(0xd6d1c4, [x, yf + h / 2.0, z], [0.03, h, 0.72]); // przegroda
        }
    }
    k.b(0x334155, [(bmin + bmax) / 2.0, yf + 0.004, 0.0], [bmax - bmin - 0.1, 0.008, 0.6]); // chodnik
    // przegroda przedsionka z przejściem i zasłoną zsuniętą na bok
    let xd = if r.up_fwd { bmax + 0.02 } else { bmin - 0.02 };
    let side = if r.up_fwd { -1.0 } else { 1.0 };
    for s in [1.0f32, -1.0] {
        let h = rest_roof(xd, HW) - yf;
        k.b(0xd6d1c4, [xd, yf + h / 2.0, s * (HW + 0.4) / 2.0], [0.04, h, HW - 0.4]);
    }
    let hd = rest_roof(xd, 0.4) - yf;
    k.b(0x8b9bb4, [xd + side * 0.03, yf + hd / 2.0, 0.33], [0.04, hd - 0.06, 0.14]); // zasłona
    k.b(0x9ca3af, [xd + side * 0.03, yf + hd - 0.03, 0.0], [0.015, 0.015, 0.8]); // szyna zasłony
    // przedsionek: poręcz wokół otworu (od strony wyjścia otwarta)
    let rail = 0xd1d5db;
    let (ry, rh) = (yf + 0.45, 0.45);
    for z in [hatch[2] - 0.03, hatch[3] + 0.03] {
        if z.abs() < HW - 0.03 {
            k.b(rail, [(hatch[0] + hatch[1]) / 2.0, ry, z], [hatch[1] - hatch[0], 0.03, 0.03]);
            for x in [hatch[0] + 0.03, hatch[1] - 0.03] {
                k.b(rail, [x, yf + rh / 2.0, z], [0.03, rh, 0.03]);
            }
        }
    }
    let xb = if r.up_fwd { hatch[1] - 0.03 } else { hatch[0] + 0.03 };
    k.b(rail, [xb, ry, (hatch[2] + hatch[3]) / 2.0], [0.03, 0.03, hatch[3] - hatch[2] + 0.06]);
    // schowki na rzeczy osobiste wzdłuż ścian obok otworu (gdzie jest miejsce)
    for s in [1.0f32, -1.0] {
        let (za, zb) = if s > 0.0 { (hatch[3] + 0.08, HW - 0.03) } else { (-HW + 0.03, hatch[2] - 0.08) };
        if zb - za < 0.3 || (r.seat && s < 0.0) {
            continue;
        }
        let dz = (zb - za).min(0.45);
        let z = if s > 0.0 { zb - dz / 2.0 } else { za + dz / 2.0 };
        let h = (rest_roof((hatch[0] + hatch[1]) / 2.0, HW) - yf - 0.08).min(0.6);
        let len = hatch[1] - hatch[0] - 0.1;
        let xm = (hatch[0] + hatch[1]) / 2.0;
        k.b(0xd9d4c7, [xm, yf + h / 2.0, z], [len, h, dz]);
        let face = z - s * dz / 2.0 - s * 0.004;
        let nd = (len / 0.4).round().max(1.0) as i32;
        for j in 0..nd {
            let xj = xm - len / 2.0 + len * (j as f32 + 0.5) / nd as f32;
            k.b(0xb8b2a4, [xj + len / nd as f32 / 2.0 - 0.005, yf + h / 2.0, face], [0.006, h - 0.04, 0.006]); // szczelina drzwiczek
            k.b(0x6b7280, [xj, yf + h - 0.08, face - s * 0.006], [0.1, 0.02, 0.012]); // uchwyt
        }
    }
    // przegroda od strony przedsionka: panel z interkomem i przełącznikami światła, gaśnica i kaptur przeciwdymny
    let sx = if r.up_fwd { 1.0 } else { -1.0 };
    let xw = xd + sx * 0.025;
    let zp = -0.7;
    k.b(0x1f2937, [xw, yf + 0.42, zp], [0.02, 0.16, 0.2]); // panel
    k.e(0x22c55e, [xw + sx * 0.012, yf + 0.46, zp + 0.05], [0.004, 0.015, 0.015]);
    k.e(0xef4444, [xw + sx * 0.012, yf + 0.46, zp - 0.05], [0.004, 0.015, 0.015]);
    for dz in [-0.06f32, 0.0, 0.06] {
        k.b(0x9ca3af, [xw + sx * 0.012, yf + 0.38, zp + dz], [0.01, 0.03, 0.03]); // przełączniki
    }
    k.cyl(0xdc2626, [xw + sx * 0.07, yf + 0.25, 0.65], Vec3::Y, 0.11, 0.4, false); // gaśnica
    k.b(0x1f2937, [xw + sx * 0.07, yf + 0.47, 0.65], [0.05, 0.05, 0.05]);
    k.b(0x9ca3af, [xw + sx * 0.02, yf + 0.25, 0.65], [0.02, 0.06, 0.14]); // uchwyt gaśnicy
    k.b(0xf59e0b, [xw + sx * 0.06, yf + 0.3, 0.92], [0.1, 0.22, 0.18]); // kaptur przeciwdymny (PBE)
    // czujka dymu i światło awaryjne nad przedsionkiem
    let xv = (xw + xd) / 2.0;
    k.cyl(0xf8fafc, [xv, rest_roof(xv, 0.0) - 0.03, 0.0], Vec3::Y, 0.1, 0.03, false);
    k.e(0xfde68a, [xv, rest_roof(xv, 0.6) - 0.03, -0.6], [0.16, 0.02, 0.05]);
    // fotel w przedsionku pilotów: przy prawej ścianie, przodem do środka, z pasem i lampką
    if r.seat {
        let xs = (hatch[1].max(hatch[0]) + xd) / 2.0 + if r.up_fwd { -0.3 } else { 0.0 };
        let zs = -HW + 0.3;
        let top = (rest_roof(xs, HW) - yf - 0.05).min(0.8);
        k.b(0x334155, [xs, yf + 0.15, zs], [0.6, 0.3, 0.5]); // podstawa
        k.b(0x3b4a63, [xs, yf + 0.33, zs + 0.02], [0.56, 0.08, 0.46]); // siedzisko
        k.b(0x3b4a63, [xs, yf + 0.33 + (top - 0.33) / 2.0, -HW + 0.08], [0.56, top - 0.33, 0.1]); // oparcie
        k.b(0x1f2937, [xs, yf + 0.38, zs + 0.05], [0.05, 0.01, 0.44]); // pas
        k.e(0xfff2cc, [xs, rest_roof(xs, HW - 0.3) - 0.03, zs], [0.1, 0.02, 0.1]); // lampka
        k.b(0x9ca3af, [xs + 0.45, yf + 0.5, -HW + 0.1], [0.3, 0.02, 0.18]); // półka składana
    }
}

/// Wejście do odpoczynku: zabudowa od podłogi do przedziału nad obniżonym sufitem, drzwi z zamkiem na kod
/// i tabliczką, w środku strome schody (na całą szerokość, z policzkami i poręczami na wspornikach) – w górę
/// od drzwi do otworu w podłodze przedziału. Zamknięta ze wszystkich stron (w przekroju połowę zdejmuje cięcie).
fn rest_stair(k: &mut K, mo: &Mono) {
    const WALL: u32 = 0xe7e2d6;
    let g = Bay::new(mo);
    let (d, wm, ww) = (g.d, g.wm(), g.ww());
    let top = REST_FLOOR - FLOOR;
    g.b(k, WALL, d - 0.03, top / 2.0, wm, 0.06, top, ww); // ściana naprzeciw drzwi
    for w in [g.w1 - 0.02, g.w0 + 0.02] {
        g.b(k, WALL, d / 2.0, top / 2.0, w, d, top, 0.04); // ściany boczne
    }
    // ściana z drzwiami: nadproże, drzwi, zamek na kod, klamka, tabliczka
    g.b(k, WALL, 0.03, (H + 0.05 + top) / 2.0, wm, 0.06, top - H - 0.05, ww);
    for w in [g.w0 + 0.06, g.w1 - 0.06] {
        g.b(k, WALL, 0.03, H / 2.0, w, 0.06, H + 0.05, 0.12);
    }
    g.b(k, 0xd6d1c4, 0.02, H / 2.0 + 0.02, wm, 0.03, H - 0.04, ww - 0.24); // drzwi
    let wl = if ww > 0.8 { g.w1 - 0.22 } else { g.w1 - 0.14 };
    g.b(k, 0x1f2937, -0.005, 1.12, wl, 0.02, 0.14, 0.08); // zamek na kod
    g.e(k, 0x22c55e, -0.016, 1.17, wl, 0.005, 0.015, 0.015);
    g.b(k, 0x9ca3af, -0.01, 1.0, wl, 0.03, 0.03, 0.14); // klamka
    g.b(k, 0x1e3a8a, -0.005, H - 0.15, wm, 0.01, 0.12, (ww - 0.3).min(0.5)); // tabliczka „CREW REST”
    g.e(k, 0xf8fafc, -0.011, H - 0.15, wm, 0.004, 0.025, (ww - 0.4).min(0.36));
    // schody: od drzwi w górę w głąb zabudowy, do otworu w podłodze przedziału
    let (a0, a1) = (0.3, d - 0.14);
    let (rise, run) = (top, a1 - a0);
    let sw = (ww - 0.16).min(0.84);
    let sg = g.sg;
    let xa = |a: f32| g.o + sg * a;
    const N: usize = 10;
    for i in 1..=N {
        let f = i as f32 / N as f32;
        let x = xa(a0 + run * f);
        k.b(0x9ca3af, [x, FLOOR + rise * f - 0.02, wm], [0.17, 0.035, sw]); // stopnie
        k.b(0xfacc15, [x + sg * 0.075, FLOOR + rise * f - 0.002, wm], [0.02, 0.004, sw]); // pasek krawędzi
    }
    let len = run.hypot(rise);
    let ang = sg * rise.atan2(run);
    // prostopadle do biegu, w górę: poręcz ok. 0,9 m nad krawędziami stopni
    let (nx, ny) = (-sg * rise / len, run / len);
    let mid = [xa((a0 + a1) / 2.0), FLOOR + rise / 2.0];
    let rz = ww / 2.0 - 0.07;
    for s in [1.0f32, -1.0] {
        k.r(0x6b7280, [mid[0], mid[1] - 0.03, wm + s * (sw / 2.0 + 0.02)], [len, 0.14, 0.04], [0.0, 0.0, ang], false); // policzki
        // poręcz od pierwszego stopnia do otworu (nie wychodzi przez drzwi ani pod podłogę)
        let a = [xa(a0 + run * 0.1) + 0.3 * nx, FLOOR + rise * 0.1 + 0.3 * ny];
        let b = [xa(a1) + 0.3 * nx, FLOOR + rise + 0.3 * ny];
        let rl = (a[0] - b[0]).hypot(a[1] - b[1]);
        k.r(0xd1d5db, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, wm + s * rz], [rl, 0.03, 0.03], [0.0, 0.0, ang], false);
        for t in [0.15f32, 0.5, 0.85] {
            let (x, y) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
            k.b(0x9ca3af, [x, y, wm + s * (rz + 0.035)], [0.025, 0.025, 0.07]); // wspornik do ściany
        }
    }
    g.e(k, 0xfff2cc, d / 2.0, top - 0.15, g.w1 - 0.05, 0.4, 0.03, 0.02); // światło
}

/// Przedział awioniki pod kokpitem (główne centrum wyposażenia): regały ze słupkami, półkami, kapturami chłodzenia
/// i tabliczkami; moduły LRU różnej szerokości (ARINC 600) z uchwytem, pokrętłami mocującymi, tabliczką, gniazdem
/// testowym i diodami; przełącznik sieci AFDX z rzędem gniazd; centrum dystrybucji energii ze stycznikami, szynami
/// i bezpiecznikami; akumulatory z zaciskami i przetwornica statyczna; korytka z wiązkami kabli i zejściami do
/// regałów; kanały chłodzenia z odgałęzieniami, wentylator wyciągowy, filtr i czujka dymu; lampy; krata pomostu
/// z żółtymi krawędziami, obramowanie luku w spodzie, drabinka i poręcze.
fn avionics(k: &mut K) {
    let frame = Mat::metal(0x9ca3af, 0.45);
    let chrome = Mat::metal(0xd4d8dd, 0.75);
    let duct = Mat::metal(0xc3ced6, 0.5);
    const RACKS: [f32; 5] = [-30.6, -29.95, -29.3, -28.65, -28.0];
    const TOP: f32 = -1.58;
    for (ri, &x) in RACKS.iter().enumerate() {
        for sg in [1.0f32, -1.0] {
            let z = 1.05 * sg;
            let face = z - 0.255 * sg;
            // rama regału: słupki z otworami, górna i dolna rama, ściany boczne
            for dx in [-0.27f32, 0.27] {
                for dz in [-0.23f32, 0.23] {
                    k.mb(frame, [x + dx, -2.04, z + dz], [0.03, 0.92, 0.03]);
                    for j in 0..8 {
                        k.b(0x374151, [x + dx, -2.42 + j as f32 * 0.11, z + dz - 0.016 * sg], [0.012, 0.012, 0.003]);
                    }
                }
                k.b(0x4b5563, [x + dx, -2.04, z + 0.01 * sg], [0.008, 0.88, 0.42]); // ścianka boczna
            }
            k.b(0x6b7280, [x, -2.49, z], [0.57, 0.03, 0.5]);
            k.b(0x6b7280, [x, TOP + 0.01, z], [0.57, 0.03, 0.5]);
            k.b(0xf3f4f6, [x - 0.15, TOP - 0.025, face - 0.012 * sg], [0.12, 0.035, 0.004]); // tabliczka regału
            k.b(0x111827, [x - 0.15, TOP - 0.025, face - 0.015 * sg], [0.08, 0.008, 0.002]);
            // kaptur chłodzenia na regale i odgałęzienie od kanału
            k.mb(duct, [x, TOP + 0.06, z], [0.5, 0.07, 0.4]);
            k.mcyl(duct, [x, -1.46, z - 0.14 * sg], Vec3::Y, 0.08, 0.14);
            k.mcyl(duct, [x, -1.42, 0.79 * sg + (z - 0.14 * sg - 0.79 * sg) / 2.0], Vec3::Z, 0.08, (z - 0.14 * sg - 0.79 * sg).abs() + 0.04);
            k.b(0x111827, [x + 0.1, -1.49, z - 0.14 * sg], [0.05, 0.025, 0.08]); // zawór regulacyjny
            if ri == 0 && sg > 0.0 {
                power_centre(k, x, z, face, sg);
            } else if ri == 0 {
                // przy luku 811 w spodzie: BAT 1 i BAT EMER 1 (dokumentacja Airbusa: „access via access door 811”)
                batteries(k, x, z, face, sg, true);
            } else if ri == RACKS.len() - 1 && sg < 0.0 {
                // przy ładowni przedniej: BAT 2 i BAT EMER 2 („access via fwd cargo compartment door”)
                batteries(k, x, z, face, sg, false);
            } else {
                for (si, y) in [-2.48f32, -2.18, -1.88].into_iter().enumerate() {
                    k.mb(frame, [x, y, z], [0.55, 0.02, 0.5]); // półka
                    k.b(0x52525b, [x, y + 0.012, face - 0.01 * sg], [0.53, 0.008, 0.02]); // listwa prowadząca
                    if ri == 2 && si == 2 {
                        afdx(k, x, y, z, face, sg);
                        continue;
                    }
                    const PAT: [&[f32]; 4] = [&[0.25, 0.25], &[0.125, 0.125, 0.25], &[0.165, 0.165, 0.165], &[0.375, 0.125]];
                    let ws = PAT[(ri * 3 + si) % PAT.len()];
                    let mut x0 = x - 0.255;
                    for (li, &w) in ws.iter().enumerate() {
                        lru(k, x0 + w / 2.0, y, z, face, sg, w - 0.01, (ri + si + li) % 4, chrome);
                        x0 += w + 0.005;
                    }
                }
            }
            // zejście wiązki z korytka do regału
            k.cyl(0xd6d3c4, [x + 0.22, (TOP + 0.1 - 1.3) / 2.0, z + 0.12 * sg], Vec3::Y, 0.05, -1.3 - TOP - 0.1, false);
            k.cyl(0x6b8e6b, [x + 0.245, (TOP + 0.1 - 1.3) / 2.0, z + 0.12 * sg], Vec3::Y, 0.025, -1.3 - TOP - 0.1, false);
        }
    }
    let (x0, x1) = (RACKS[0] - 0.4, RACKS[4] + 0.35);
    let (xm, xl) = ((x0 + x1) / 2.0, x1 - x0);
    for sg in [1.0f32, -1.0] {
        // kanał chłodzenia z opaskami
        k.mcyl(duct, [xm, -1.42, 0.79 * sg], Vec3::X, 0.16, xl);
        let mut xx = x0 + 0.3;
        while xx < x1 {
            k.mcyl(frame, [xx, -1.42, 0.79 * sg], Vec3::X, 0.175, 0.02);
            xx += 0.5;
        }
        // korytko kablowe (dno i burty) z wiązkami i uchwytami
        k.mb(frame, [xm, -1.3, 1.05 * sg], [xl, 0.008, 0.3]);
        for dz in [-0.15f32, 0.15] {
            k.mb(frame, [xm, -1.27, 1.05 * sg + dz], [xl, 0.06, 0.006]);
        }
        for (i, (c, d)) in [(0xe5e0d0u32, 0.05f32), (0x9ca38f, 0.04), (0xd6d3c4, 0.045), (0x52525b, 0.03), (0xb45309, 0.025)].into_iter().enumerate() {
            k.cyl(c, [xm, -1.296 + d / 2.0, 1.05 * sg - 0.11 + i as f32 * 0.055], Vec3::X, d, xl - 0.02, false);
        }
        let mut xx = x0 + 0.2;
        while xx < x1 {
            k.b(0x1f2937, [xx, -1.27, 1.05 * sg], [0.015, 0.07, 0.31]); // opaska / uchwyt korytka
            xx += 0.4;
        }
    }
    // wentylator wyciągowy z kolektorem, filtr wlotowy, czujka dymu
    let fx = x1 + 0.05;
    k.mb(duct, [fx, -1.42, 0.0], [0.18, 0.18, 1.6]);
    k.cyl(0x5b7a99, [fx - 0.2, -1.42, 0.0], Vec3::X, 0.26, 0.22, false);
    k.cyl(0x334155, [fx - 0.36, -1.42, 0.0], Vec3::X, 0.16, 0.12, false); // silnik
    k.cyl(0x111827, [fx - 0.43, -1.42, 0.0], Vec3::X, 0.06, 0.03, false); // złącze
    k.b(0xfacc15, [fx - 0.2, -1.28, 0.0], [0.08, 0.004, 0.12]); // tabliczka
    k.b(0xd1d5db, [x0 - 0.05, -1.48, 0.0], [0.2, 0.28, 0.6]); // filtr
    for j in 0..6 {
        k.b(0x6b7280, [x0 + 0.055, -1.6 + j as f32 * 0.045, 0.0], [0.006, 0.015, 0.52]); // kratka filtra
    }
    k.cyl(0xf8fafc, [fx, -1.525, 0.3], Vec3::Y, 0.08, 0.03, false); // czujka dymu
    k.e(0xef4444, [fx, -1.542, 0.33], [0.01, 0.004, 0.01]);
    // lampy pod sufitem
    for lx in [RACKS[0] + 0.3, RACKS[2], RACKS[4] - 0.3] {
        k.b(0xd1d5db, [lx, -1.27, 0.0], [0.6, 0.035, 0.09]);
        k.e(0xeaf6ff, [lx, -1.29, 0.0], [0.56, 0.008, 0.06]);
    }
    // pomost: krata z żółtymi krawędziami
    k.b(0x4b5563, [xm, -2.5, 0.0], [xl, 0.02, 1.05]);
    let mut gz = -0.48f32;
    while gz <= 0.48 {
        k.b(0x374151, [xm, -2.487, gz], [xl, 0.006, 0.012]);
        gz += 0.08;
    }
    for sg in [1.0f32, -1.0] {
        k.b(0xfacc15, [xm, -2.486, 0.51 * sg], [xl, 0.008, 0.04]);
    }
    // luk w spodzie (6,54 m od nosa): obramowanie, drabinka, poręcze
    let hx = crate::model::a350::NOSE_X + 6.54;
    for (c, s) in [([hx, -2.483, 0.33], [0.62, 0.015, 0.04]), ([hx, -2.483, -0.33], [0.62, 0.015, 0.04]), ([hx - 0.31, -2.483, 0.0], [0.04, 0.015, 0.66]), ([hx + 0.31, -2.483, 0.0], [0.04, 0.015, 0.66])] {
        k.mb(frame, c, s);
    }
    k.b(0x111827, [hx, -2.488, 0.0], [0.58, 0.006, 0.62]); // otwór
    for i in 0..4 {
        k.mb(frame, [hx, -2.62 - i as f32 * 0.12, 0.0], [0.45, 0.02, 0.04]);
    }
    for dx in [-0.25f32, 0.25] {
        k.mcyl(frame, [hx + dx, -2.75, 0.02], Vec3::Y, 0.03, 0.5); // pochwyty drabinki
        k.cyl(0xfacc15, [hx + dx, -2.15, 0.36], Vec3::Y, 0.035, 0.66, false); // poręcz
    }
    k.cyl(0xfacc15, [hx, -1.82, 0.36], Vec3::X, 0.035, 0.53, false);
}

/// Moduł LRU (ARINC 600) na półce: obudowa, czoło z uchwytem, dwa pokrętła mocujące, tabliczka, gniazdo testowe, diody.
#[allow(clippy::too_many_arguments)]
fn lru(k: &mut K, x: f32, y: f32, z: f32, face: f32, sg: f32, w: f32, var: usize, chrome: Mat) {
    let body = [0x2f343c, 0x3f4752, 0x1f2937, 0x4b5563][var];
    let h = [0.22f32, 0.2, 0.22, 0.19][var];
    k.b(body, [x, y + 0.01 + h / 2.0, z + 0.01 * sg], [w, h, 0.44]);
    k.b(0x111827, [x, y + 0.01 + h / 2.0, face - 0.006 * sg], [w - 0.01, h - 0.01, 0.006]); // czoło
    k.mcyl(chrome, [x, y + h - 0.025, face - 0.03 * sg], Vec3::X, 0.014, (w - 0.05).max(0.04)); // uchwyt
    for dx in [-(w / 2.0 - 0.025), w / 2.0 - 0.025] {
        k.b(0x6b7280, [x + dx, y + h - 0.025, face - 0.016 * sg], [0.012, 0.012, 0.022]);
        k.mcyl(chrome, [x + dx, y + 0.035, face - 0.02 * sg], Vec3::Z, 0.028, 0.03); // pokrętło mocujące
    }
    k.b(0xe5e7eb, [x - w * 0.15, y + h * 0.55, face - 0.01 * sg], [(w * 0.45).min(0.1), 0.03, 0.003]); // tabliczka
    k.cyl(0x52525b, [x + w * 0.2, y + h * 0.45, face - 0.012 * sg], Vec3::Z, 0.03, 0.012, false); // gniazdo testowe
    let led = [0x22c55e, 0x22c55e, 0xf59e0b, 0x22c55e][var];
    k.e(led, [x + w / 2.0 - 0.035, y + 0.06, face - 0.011 * sg], [0.018, 0.018, 0.004]);
    if w > 0.2 {
        k.e(0x22c55e, [x + w / 2.0 - 0.065, y + 0.06, face - 0.011 * sg], [0.018, 0.018, 0.004]);
    }
}

/// Przełącznik sieci AFDX: niska obudowa z dwoma rzędami gniazd i diodą przy każdym.
fn afdx(k: &mut K, x: f32, y: f32, z: f32, face: f32, sg: f32) {
    k.b(0x334155, [x, y + 0.08, z + 0.01 * sg], [0.52, 0.14, 0.44]);
    k.b(0x1e293b, [x, y + 0.08, face - 0.006 * sg], [0.5, 0.13, 0.006]);
    for r in 0..2 {
        for c in 0..10 {
            let (px, py) = (x - 0.21 + c as f32 * 0.04, y + 0.05 + r as f32 * 0.05);
            k.b(0x0b0f14, [px, py, face - 0.01 * sg], [0.026, 0.022, 0.004]);
            if (c + r * 3) % 4 != 3 {
                k.e(if c % 3 == 0 { 0xf59e0b } else { 0x22c55e }, [px + 0.009, py + 0.017, face - 0.011 * sg], [0.006, 0.006, 0.003]);
            }
        }
    }
    k.b(0xe5e7eb, [x + 0.2, y + 0.13, face - 0.01 * sg], [0.06, 0.02, 0.003]);
}

/// Centrum dystrybucji energii: szafa z drzwiami, styczniki, miedziane szyny, rzędy bezpieczników, tabliczka
/// ostrzegawcza i grube przewody zasilające u góry.
fn power_centre(k: &mut K, x: f32, z: f32, face: f32, sg: f32) {
    k.b(0x6b7280, [x, -2.04, z + 0.01 * sg], [0.53, 0.88, 0.46]);
    k.b(0x52525b, [x, -2.04, face - 0.005 * sg], [0.52, 0.86, 0.006]);
    for r in 0..2 {
        for c in 0..3 {
            let (px, py) = (x - 0.16 + c as f32 * 0.16, -2.3 + r as f32 * 0.2);
            k.b(0xd6c9a8, [px, py, face - 0.04 * sg], [0.12, 0.15, 0.07]); // stycznik
            k.b(0x1f2937, [px, py + 0.06, face - 0.076 * sg], [0.1, 0.025, 0.004]);
        }
    }
    for j in 0..3 {
        k.mb(Mat::metal(0xb87333, 0.6), [x, -2.43 + j as f32 * 0.035, face - 0.02 * sg], [0.48, 0.015, 0.02]); // szyny
    }
    for r in 0..3 {
        for c in 0..9 {
            let (px, py) = (x - 0.2 + c as f32 * 0.05, -1.95 + r as f32 * 0.07);
            k.cyl(0x111827, [px, py, face - 0.02 * sg], Vec3::Z, 0.022, 0.028, false); // bezpiecznik
            k.b(0xf8fafc, [px, py - 0.022, face - 0.009 * sg], [0.03, 0.008, 0.002]);
        }
    }
    k.b(0xfacc15, [x, -1.69, face - 0.01 * sg], [0.24, 0.05, 0.003]); // tabliczka „wysokie napięcie”
    k.b(0x111827, [x - 0.08, -1.69, face - 0.012 * sg], [0.03, 0.03, 0.002]);
    for dz in [-0.12f32, 0.0, 0.12] {
        k.cyl(0x111827, [x + 0.18, -1.45, z + dz], Vec3::Y, 0.045, 0.26, false); // przewody zasilające
    }
}

/// Para akumulatorów na dolnej półce regału: główny (BAT) i awaryjny (BAT EMER), jak w dokumentacji Airbusa
/// (BAT 1 i BAT EMER 1 przy luku 811, BAT 2 i BAT EMER 2 od strony ładowni przedniej). Główny akumulator
/// litowo-jonowy ma szczelną obudowę: gazy z ewentualnej awarii ogniwa uchodzą rurą na zewnątrz samolotu przez
/// płytkę bezpieczeństwa (burst disk) w poszyciu. Wyżej: przy pierwszej parze przetwornica statyczna z żebrami.
fn batteries(k: &mut K, x: f32, z: f32, face: f32, sg: f32, inverter: bool) {
    let frame = Mat::metal(0x9ca3af, 0.45);
    let y = -2.48f32;
    k.mb(frame, [x, y, z], [0.55, 0.02, 0.5]);
    for (i, dx) in [-0.13f32, 0.13].into_iter().enumerate() {
        let main = i == 0;
        let (h, col) = if main { (0.26f32, 0x334155u32) } else { (0.2, 0x3f3f46) };
        k.b(col, [x + dx, y + h / 2.0 + 0.01, z], [0.24, h, 0.36]);
        // obudowa: żeberka i zatrzaski pokrywy
        for e in [-0.08f32, 0.0, 0.08] {
            k.b(0x1f2937, [x + dx + e, y + h / 2.0 + 0.01, face - 0.071 * sg], [0.012, h - 0.04, 0.004]);
        }
        k.b(0xfacc15, [x + dx, y + h - 0.03, face - 0.074 * sg], [0.18, 0.04, 0.003]); // tabliczka BAT / BAT EMER
        k.b(0x111827, [x + dx - 0.05, y + h - 0.03, face - 0.076 * sg], [0.05, 0.012, 0.002]);
        k.b(0xd4d4d8, [x + dx, y + 0.06, face - 0.075 * sg], [0.08, 0.03, 0.02]); // uchwyt
        // złącze zasilania z przodu (szybkozłącze z dźwignią)
        k.cyl(0x52525b, [x + dx + 0.07, y + 0.12, face - 0.09 * sg], Vec3::Z, 0.06, 0.05, false);
        k.b(0xdc2626, [x + dx + 0.07, y + 0.16, face - 0.11 * sg], [0.015, 0.05, 0.01]);
        if main {
            // rura odprowadzania gazów: z obudowy w dół do poszycia, na końcu płytka bezpieczeństwa
            let (yc, hh, w) = fus_sec(x + dx);
            let zz = z * 0.8;
            let kz = (zz.abs() / w).min(0.99).powf(2.2);
            let yb = yc - hh * (1.0 - kz).powf(1.0 / 2.2);
            let top = Vec3::new(x + dx, y + h + 0.01, z + 0.12 * sg);
            let mid = Vec3::new(x + dx, y + h + 0.06, zz);
            let pipe = Mat::metal(0xb8bec6, 0.5);
            k.m.add(&Piece::tube(top, mid, 0.018, 8), pipe, k.p);
            k.m.add(&Piece::tube(mid, Vec3::new(x + dx, yb + 0.05, zz), 0.018, 8), pipe, k.p);
            k.cyl(0xd1d5db, [x + dx, yb + 0.03, zz], Vec3::Y, 0.09, 0.03, false); // kołnierz z płytką bezpieczeństwa
            k.cyl(0x22c55e, [x + dx, yb + 0.012, zz], Vec3::Y, 0.06, 0.006, false); // zielona płytka (cała)
        }
    }
    if inverter {
        let y = -1.88;
        k.mb(frame, [x, y, z], [0.55, 0.02, 0.5]);
        k.b(0x9ca3af, [x, y + 0.11, z], [0.44, 0.18, 0.4]);
        for j in 0..9 {
            k.b(0x6b7280, [x - 0.2 + j as f32 * 0.05, y + 0.11, face - 0.05 * sg], [0.012, 0.16, 0.02]); // żebra
        }
        k.e(0x22c55e, [x + 0.19, y + 0.17, face - 0.05 * sg], [0.015, 0.015, 0.004]);
    }
}
