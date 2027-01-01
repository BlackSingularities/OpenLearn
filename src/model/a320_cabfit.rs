//! Wyposażenie kabiny pasażerskiej A320, rysowane od zera według zdjęć prawdziwych kabin: fotele ze stolikami,
//! kieszeniami i pasami, schowki z wypukłymi klapami i bagażem, panele nad fotelami, sufit z podświetleniem,
//! okna z roletami, wyjścia nad skrzydłem, kuchnie z wózkami, toalety, drzwi kokpitu i siedzenie załogi.
//!
//! Ruchome są klapy schowków i drzwi prawej tylnej toalety (`PlaneState::cabin_open`).
//! Wymiary w układzie pomiarów `a320.rs`; z > 0 to lewa burta.

use std::f32::consts::TAU;

use glam::{Mat4, Vec3};

use super::a320::{node, pt, Part, PlaneState};
use super::a320_apu::sweep;
use super::a320_cabin::{block, cube, inner, on_wall, rrect, rrect_n, BIN_X, FLOOR, ROWS, SEAT_Z, X0};
use super::a320_skin::{EXITS, WINDOWS};
use crate::glyph::ink;
use crate::geom::{lin, refine, smooth, Mat, MeshBuilder, Piece};

/// Węzły: klapy schowków (lewe, prawe) i drzwi prawej tylnej toalety.
pub const N_BIN: u32 = 300;
pub const N_LAV: u32 = 302;

/// Sufit nad przejściem i niższy sufit przy drzwiach.
const TOP: f32 = 5.675;
const TOP_LOW: f32 = 5.48;
/// Kabina z wysokim sufitem (x od – do); dalej są strefy drzwi, kuchnie i toalety.
const HIGH_X: (f32, f32) = (5.74, 28.20);
/// Zawias klapy schowka (z, y) i kąt otwarcia.
const BIN_HINGE: (f32, f32) = (0.935, 5.605);
const BIN_OPEN: f32 = 62.0;
/// Spód panelu nad fotelami.
const PSU_Y: f32 = 5.055;
const BINS: usize = 16;
/// Tylne toalety: x od – do, ściana od przejścia, otwór drzwi (x od – do, góra).
pub(super) const LAV_X: (f32, f32) = (28.22, 29.24);
const LAV_Z: f32 = 0.40;
const LAV_DOOR: (f32, f32, f32) = (28.46, 29.02, 5.38);
/// Ścianka z drzwiami kokpitu w przednim korytarzu – tuż za tylną ścianą modelu kokpitu.
pub const COCKPIT_DOOR: f32 = 3.975;
/// Lica kuchni: przednia (patrzy do tyłu) i tylna (patrzy do przodu).
pub(super) const GALLEY_F: f32 = 4.70;
const GALLEY_A: f32 = 30.22;

const STITCH: Mat = Mat::new(0x252d3e, 0.1);
const NET: Mat = Mat::new(0x8c939c, 0.1);
const INK: Mat = Mat::new(0x4a4f56, 0.2);
const COVE: Mat = Mat::emit(0xf6ecd8);
const LEATHER: Mat = Mat::new(0x3f4b62, 0.15);
const COVER: Mat = Mat::new(0xb4c2d6, 0.08);
const SHELL: Mat = Mat::new(0xc6c9cd, 0.4);
const TRAY: Mat = Mat::new(0xdcdedf, 0.45);
const TRIM: Mat = Mat::new(0x8d9298, 0.4);
const DARK: Mat = Mat::new(0x24272c, 0.3);
const BELT: Mat = Mat::new(0x77808c, 0.2);
const STEEL: Mat = Mat::new(0xa9aeb4, 0.6);
const PAPER: Mat = Mat::new(0xe3c64a, 0.35);
const LINING: Mat = Mat::new(0xebe8e0, 0.12);
const PANEL: Mat = Mat::new(0xdfdcd4, 0.12);
const CEILING: Mat = Mat::emit(0xc9c8c3);
const DOOR: Mat = Mat::new(0xe7e4dc, 0.2);
const SEAM: Mat = Mat::new(0x8f908c, 0.25);
const DADO: Mat = Mat::new(0x9a9fa6, 0.25);
const PANE: Mat = Mat::emit(0xbcd3e8);
const GLOW: Mat = Mat::emit(0xfff1d8);
const LAMP: Mat = Mat::emit(0xfff7e6);
const AMBER: Mat = Mat::emit(0xffa726);
const RED: Mat = Mat::new(0xd23a22, 0.4);
const RED_L: Mat = Mat::emit(0xe0402c);
const GREEN_L: Mat = Mat::emit(0x7ed06a);
const BLUE: Mat = Mat::new(0x2f74c0, 0.4);
const ALU: Mat = Mat::new(0xb9bdc1, 0.55);
const TROLLEY: Mat = Mat::new(0xced1d3, 0.5);
const WHITE: Mat = Mat::new(0xf1f1ee, 0.5);
const MIRROR: Mat = Mat::metal(0xd7e0e6, 0.95);
const STRIP: Mat = Mat::new(0xc9cf9a, 0.3);
const BAGS: [Mat; 5] = [Mat::new(0x23262b, 0.3), Mat::new(0x8a322c, 0.3), Mat::new(0x2f4d6b, 0.3), Mat::new(0x5b5e43, 0.3), Mat::new(0x73777d, 0.4)];

/// Wysokość sufitu nad przejściem w miejscu `x`.
pub fn ceiling(x: f32) -> f32 {
    if x > HIGH_X.0 && x < HIGH_X.1 { TOP } else { TOP_LOW }
}

/// Rysuje w układzie pomiarów; `side` = 0 – obie burty, 1 – lewa, −1 – prawa (odbicie lewej).
pub(super) struct Kit<'a> {
    pub(super) m: &'a mut MeshBuilder,
    pub(super) side: i32,
    /// Węzeł lewej strony (prawa ma numer o jeden większy); 0 – nieruchome.
    pub(super) node: u32,
}

impl Kit<'_> {
    pub(super) fn add(&mut self, q: &Piece, mat: Mat) {
        let part = Part::Cabin.id();
        let (l, r) = if self.node == 0 { (0, 0) } else { (node::bits(self.node), node::bits(self.node + 1)) };
        if self.side >= 0 {
            self.m.add(q, mat, part | l);
        }
        if self.side <= 0 {
            self.m.add(&q.mirrored_z(), mat, part | r);
        }
    }
    pub(super) fn cube(&mut self, c: (f32, f32, f32), h: (f32, f32, f32), mat: Mat) {
        for q in cube(c, h) {
            self.add(&q, mat);
        }
    }
    pub(super) fn tube(&mut self, a: Vec3, b: Vec3, r: f32, mat: Mat) {
        self.add(&Piece::tube(a, b, r, if r < 0.014 { 8 } else { 16 }), mat);
    }
    /// Napis czytelny po obu stronach samolotu (`l` – na lewej, `r` – na prawej burcie). `at(a, b)` podaje punkt
    /// lewej strony: `a` w górę, `b` w prawo czytającego.
    pub(super) fn ink(&mut self, (l, r): (&str, &str), h: f32, mat: Mat, at: impl Fn(f32, f32) -> Vec3) {
        let side = self.side;
        self.side = 1;
        if side >= 0 {
            self.add(&ink(l, h, &at), mat);
        }
        self.side = -1;
        if side <= 0 {
            self.add(&ink(r, h, |a, b| at(a, -b)), mat);
        }
        self.side = side;
    }
    fn all(&mut self, v: &[(Piece, Mat)], d: Vec3) {
        for (q, m) in v {
            self.add(&q.transformed(|w| w + d), *m);
        }
    }
    /// Płaski prostokąt w płaszczyźnie prostopadłej do x (lico kuchni, ściany).
    fn face(&mut self, x: f32, y: (f32, f32), z: (f32, f32), mat: Mat) {
        self.add(&Piece::grid(&[y.0, y.1], &[z.0, z.1], |y, z| pt(x, y, z), None), mat);
    }
}

pub fn add(m: &mut MeshBuilder) {
    let mut o = Kit { m, side: 0, node: 0 };
    seats(&mut o);
    bins(&mut o);
    psu(&mut o);
    roof(&mut o);
    walls(&mut o);
    exits(&mut o);
    front(&mut o);
    lavatories(&mut o);
    galley(&mut Kit { m: &mut *o.m, side: -1, node: 0 }, GALLEY_F, 1.0, 0.42);
    galley(&mut o, GALLEY_A, -1.0, 0.0);
    super::a320_cabcrew::add(&mut o);
}

/* ------------------------------------------------------------------ fotele */

/// Punkt oparcia: wysokość `h` wzdłuż oparcia, `n` w przód od jego płaszczyzny, `z` w poprzek.
fn back(h: f32, n: f32, z: f32) -> Vec3 {
    let (s, c) = 0.19f32.sin_cos();
    pt(-0.145 + h * s - n * c, 3.98 + h * c + n * s, z)
}

/// Płytka z zaokrąglonymi rogami na tylnej stronie oparcia (od `n0` do `n1`).
fn on_back(z: f32, h: (f32, f32), w: f32, r: f32, n0: f32, n1: f32) -> Piece {
    let ring = |k: f32, n: f32| rrect(0.0, (h.0 + h.1) * 0.5, w * k, (h.1 - h.0) * k, r * k).into_iter().map(|(a, b)| back(b, n, z + a)).collect::<Vec<_>>();
    Piece::loft(&[ring(1.0, n0), ring(1.0, n1), ring(0.94, n1 - 0.003), ring(0.0005, n1 - 0.003)], false)
}

/// Jedna trójka foteli (lewa strona), tylna krawędź oparcia w x = 0.
fn triple() -> Vec<(Piece, Mat)> {
    let mut v: Vec<(Piece, Mat)> = Vec::new();
    let us = [-1.0f32, -0.985, -0.94, -0.88, -0.76, -0.6, -0.3, 0.0, 0.3, 0.6, 0.76, 0.88, 0.94, 0.985, 1.0];
    // zaokrąglenie boków poduszek: 0 na krawędzi, 1 w środku
    let soft = |u: f32| (1.0 - ((u.abs() - 0.82).max(0.0) / 0.18).powi(2)).max(0.0).sqrt();
    let half = 0.222f32;
    for z in SEAT_Z {
        // oparcie z podparciem lędźwi i zagłówkiem
        let front = [(0.0f32, 0.055f32), (0.10, 0.075), (0.22, 0.082), (0.38, 0.060), (0.52, 0.052), (0.62, 0.064), (0.70, 0.052)];
        let thick = |u: f32| 0.30 + 0.70 * soft(u);
        let side = |u: f32| 0.016 * smooth(0.45, 0.85, u.abs());
        let y = |h: f32, u: f32| if h < 0.5 { h } else { 0.5 + (h - 0.5) * (1.0 - 0.34 * u.abs().powi(5)) };
        let zz = |h: f32, u: f32| z + u * half * (1.0 - 0.07 * smooth(0.45, 0.72, h));
        let rows: Vec<Vec<Vec3>> = us
            .iter()
            .map(|&u| {
                let k = thick(u);
                let y = |h: f32| y(h, u);
                let zz = |h: f32| zz(h, u);
                let mut r: Vec<Vec3> = front.iter().map(|&(h, n)| back(y(h), (n + side(u)) * k, zz(h))).collect();
                r.extend([(0.724f32, 0.040f32), (0.737, 0.016), (0.734, -0.010)].map(|(h, n)| back(y(h), n * k, zz(0.72))));
                r.extend([0.72f32, 0.6, 0.4, 0.2, 0.0].iter().map(|&h| back(y(h), -0.028 * k, zz(h))));
                r
            })
            .collect();
        v.push((Piece::loft(&rows, true), LEATHER));
        // szwy na oparciu
        let skin = |h: f32, u: f32, off: f32| back(y(h, u), (crate::geom::lerp_table(&front, h) + side(u)) * thick(u) + off, zz(h, u));
        for u in [-0.62f32, 0.62] {
            v.push((Piece::grid(&lin(0.04, 0.50, 8), &[u - 0.010, u + 0.010], |h, u| skin(h, u, 0.0015), None), STITCH));
        }
        for h in [0.17f32, 0.34] {
            v.push((Piece::grid(&[h - 0.002, h + 0.002], &[-0.62, -0.3, 0.0, 0.3, 0.62], |h, u| skin(h, u, 0.0015), None), STITCH));
        }
        // pokrowiec: biegnie od przodu zagłówka przez górę na tył oparcia
        let cloth = |i: f32, u: f32| match i as usize {
            0 => skin(0.52, u, 0.004),
            1 => skin(0.62, u, 0.004),
            2 => skin(0.70, u, 0.005),
            3 => back(y(0.728, u), 0.042 * thick(u), zz(0.72, u)),
            4 => back(y(0.742, u), 0.016 * thick(u), zz(0.72, u)),
            5 => back(y(0.739, u), -0.012 * thick(u), zz(0.72, u)),
            6 => back(y(0.724, u), -0.028 * thick(u) - 0.005, zz(0.72, u)),
            _ => back(y(0.645, u), -0.028 * thick(u) - 0.004, zz(0.645, u)),
        };
        v.push((Piece::grid(&[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0], &us[3..12], cloth, None), COVER));
        // tylna skorupa, stolik z zatrzaskiem, kieszeń z gazetą, siatka na dole
        v.push((on_back(z, (0.08, 0.64), 0.37, 0.05, -0.020, -0.034), SHELL));
        v.push((on_back(z, (0.254, 0.491), 0.357, 0.028, -0.034, -0.037), INK));
        v.push((on_back(z, (0.26, 0.485), 0.345, 0.025, -0.034, -0.046), TRAY));
        // obrotowy zatrzask stolika, zawias i ramiona po bokach
        v.push((on_back(z, (0.494, 0.524), 0.064, 0.014, -0.034, -0.044), SHELL));
        v.push((on_back(z, (0.462, 0.518), 0.022, 0.010, -0.044, -0.058), TRIM));
        v.push((Piece::tube(back(0.252, -0.043, z - 0.168), back(0.252, -0.043, z + 0.168), 0.006, 8), STEEL));
        for s in [-0.180f32, 0.180] {
            v.push((on_back(z + s, (0.05, 0.275), 0.013, 0.006, -0.026, -0.046), TRIM));
        }
        v.push((on_back(z, (0.535, 0.60), 0.29, 0.012, -0.034, -0.050), TRIM));
        v.push((on_back(z, (0.55, 0.625), 0.20, 0.004, -0.032, -0.040), PAPER));
        v.push((on_back(z, (0.095, 0.235), 0.33, 0.03, -0.034, -0.048), DARK));
        let thread = |h: (f32, f32), a: (f32, f32)| Piece::grid(&[h.0, h.1], &[a.0, a.1], |h, a| back(h, -0.0525, z + a), None);
        for i in 0..9 {
            let a = -0.14 + 0.035 * i as f32;
            v.push((thread((0.110, 0.225), (a - 0.0012, a + 0.0012)), NET));
        }
        for h in [0.125f32, 0.150, 0.175, 0.200] {
            v.push((thread((h - 0.0012, h + 0.0012), (-0.15, 0.15)), NET));
        }
        v.push((Piece::tube(back(0.232, -0.049, z - 0.155), back(0.232, -0.049, z + 0.155), 0.006, 8), COVER));
        // siedzisko z zaokrąglonym przodem
        let sec = [(-0.14f32, 3.90f32), (-0.14, 4.015), (-0.25, 4.030), (-0.42, 4.040), (-0.54, 4.042), (-0.595, 4.020), (-0.615, 3.975), (-0.595, 3.93), (-0.52, 3.905), (-0.30, 3.90)];
        let rows: Vec<Vec<Vec3>> = us
            .iter()
            .map(|&u| {
                let k = 0.45 + 0.55 * soft(u);
                sec.iter().map(|&(x, y)| pt(-0.36 + (x + 0.36) * (0.95 + 0.05 * k), 3.965 + (y - 3.965) * k, z + u * half)).collect()
            })
            .collect();
        v.push((Piece::loft(&rows, true), LEATHER));
        // pas: dwie taśmy i klamra
        for s in [-1.0f32, 1.0] {
            v.push((Piece::grid(&lin(0.0, 1.0, 6), &[-0.022, 0.022], |t, w| pt(-0.19 - 0.12 * t + w, 4.040 + 0.016 * (t * 3.1).sin() + 0.008 * t, z + s * (0.205 - 0.185 * t)), None), BELT));
        }
        for q in cube((-0.31, 4.052, z), (0.019, 0.005, 0.024)) {
            v.push((q, STEEL));
        }
        // uchylna klapka klamry i szwy siedziska
        for q in cube((-0.31, 4.059, z + 0.005), (0.014, 0.002, 0.014)) {
            v.push((q, TRIM));
        }
        for u in [-0.62f32, 0.62] {
            v.push((Piece::grid(&[-0.54, -0.42, -0.25, -0.16], &[u - 0.010, u + 0.010], |x, u| pt(x, crate::geom::lerp_table(&[(-0.54, 4.042), (-0.42, 4.040), (-0.25, 4.030), (-0.14, 4.015)], x) + 0.0015, z + u * half), None), STITCH));
        }
    }
    // podłokietniki
    for (i, z) in [0.25f32, 0.74, 1.24, 1.735].into_iter().enumerate() {
        let rows: Vec<Vec<Vec3>> = [(-0.535f32, 0.3f32), (-0.525, 0.8), (-0.50, 1.0), (-0.20, 1.0), (-0.15, 0.9), (-0.135, 0.4)]
            .iter()
            .map(|&(x, k)| rrect(z, 4.195 - 0.012 * smooth(-0.3, -0.53, x), 0.046 * k, 0.034 * k, 0.014 * k).into_iter().map(|(a, b)| pt(x, b, a)).collect())
            .collect();
        v.push((Piece::loft(&rows, true), TRIM));
        // miękka nakładka i przycisk, który zwalnia oparcie
        v.push((Piece::grid(&lin(-0.48, -0.17, 5), &[-0.016, 0.016], |x, d| pt(x, 4.2132 - 0.012 * smooth(-0.3, -0.53, x), z + d), None), DARK));
        if i < 3 {
            v.push((Piece::tube(pt(-0.475, 4.186, z + 0.018), pt(-0.475, 4.186, z + 0.027), 0.010, 12), STEEL));
        }
        if i == 0 || i == 3 {
            // jasna osłona boczna, która łączy podłokietnik z ramą siedziska
            let side = [(-0.13f32, 4.19f32), (-0.24, 4.18), (-0.275, 4.08), (-0.34, 4.00), (-0.56, 3.955), (-0.58, 3.92), (-0.54, 3.885), (-0.28, 3.875), (-0.16, 3.93), (-0.115, 4.05)];
            let flat: Vec<[f32; 2]> = side.iter().map(|q| [q.0, q.1]).collect();
            let row = |d: f32| side.iter().map(|&(x, y)| pt(x, y, z + d)).collect::<Vec<_>>();
            for d in [-0.011f32, 0.011] {
                v.push((Piece::polygon(&row(d), &flat), SHELL));
            }
            v.push((Piece::loft(&[row(-0.011), row(0.011)], false), SHELL));
        } else {
            v.push((Piece::tube(pt(-0.16, 3.98, z), pt(-0.17, 4.19, z), 0.014, 8), TRIM));
        }
    }
    // rama: dwie belki w poprzek, nogi na szynach podłogi i pałąk, który trzyma bagaż pod fotelem
    for x in [-0.48f32, -0.22] {
        v.push((Piece::tube(pt(x, 3.885, 0.26), pt(x, 3.885, 1.73), 0.020, 10), STEEL));
    }
    for z in [0.62f32, 1.38] {
        v.push((Piece::tube(pt(-0.47, 3.56, z), pt(-0.48, 3.88, z), 0.016, 8), STEEL));
        v.push((Piece::tube(pt(-0.10, 3.56, z), pt(-0.46, 3.87, z), 0.016, 8), STEEL));
        v.push((Piece::tube(pt(-0.10, 3.56, z), pt(-0.22, 3.88, z), 0.013, 8), STEEL));
        for x in [-0.47f32, -0.10] {
            for q in cube((x, 3.553, z), (0.045, 0.012, 0.018)) {
                v.push((q, STEEL));
            }
        }
    }
    v.push((sweep(&[pt(-0.48, 3.87, 0.32), pt(-0.56, 3.66, 0.32), pt(-0.565, 3.62, 0.36), pt(-0.565, 3.62, 1.64), pt(-0.56, 3.66, 1.68), pt(-0.48, 3.87, 1.68)], 0.009), STEEL));
    // kamizelki ratunkowe w pokrowcach pod siedziskami
    for z in SEAT_Z {
        for q in cube((-0.35, 3.845, z), (0.09, 0.028, 0.12)) {
            v.push((q, DARK));
        }
        for q in cube((-0.442, 3.845, z), (0.003, 0.014, 0.030)) {
            v.push((q, RED));
        }
    }
    v
}

fn seats(o: &mut Kit) {
    let t = triple();
    for &x in &ROWS {
        o.all(&t, Vec3::X * x);
        for z in SEAT_Z {
            o.ink(("FASTEN SEAT BELT", "FASTEN SEAT BELT"), 0.0085, INK, |a, b| back(0.283 + a, -0.0502, z - b) + Vec3::X * x);
        }
    }
    // numer rzędu i świecący pasek wzdłuż przejścia
    let xs = along(&[5.74, 28.16], 0.45);
    o.add(&Piece::grid(&xs, &[0.215, 0.235], |x, z| pt(x, FLOOR + 0.004, z), None), STRIP);
}

/* ------------------------------------------------------------------ schowki, panele nad fotelami, sufit */

/// Przekrój klapy schowka (z, y) od dolnej krawędzi do zawiasu.
const LID: [(f32, f32); 7] = [(0.955, 5.155), (0.915, 5.22), (0.886, 5.30), (0.873, 5.39), (0.878, 5.47), (0.900, 5.545), (0.932, 5.60)];

/// Głębokość |z| klapy schowka na wysokości `y`.
fn lid_z(y: f32) -> f32 {
    crate::geom::lerp_table(&LID.map(|(z, y)| (y, z)), y)
}

/// Podział wzdłuż kabiny: podane granice, cięcia wariantów kadłuba (`a320_variant`) i krok najwyżej `step`.
fn along(ends: &[f32], step: f32) -> Vec<f32> {
    let (a, b) = (ends[0], ends[ends.len() - 1]);
    let mut v = ends.to_vec();
    v.extend(super::a320_variant::stations().into_iter().filter(|x| *x > a + 0.01 && *x < b - 0.01));
    v.sort_by(f32::total_cmp);
    v.dedup_by(|x, y| (*x - *y).abs() < 0.004);
    refine(&v, step)
}

/// Rząd foteli, do którego należy mała część kabiny o środku `c` (układ pomiarów): fotel albo panel nad nim.
pub fn row_of(c: Vec3) -> Option<usize> {
    let z = c.z.abs();
    let seat = (FLOOR + 0.02..4.80).contains(&c.y) && z > 0.24 && z < inner(c.x, c.y) - 0.06;
    let panel = (5.0..5.13).contains(&c.y) && (1.0..1.5).contains(&z);
    if !(seat || panel) || c.x < 5.76 || c.x > HIGH_X.1 {
        return None;
    }
    ROWS.iter().position(|&r| c.x < if seat { r + 0.05 } else { r })
}

fn bin_x(k: usize) -> f32 {
    BIN_X.0 + (BIN_X.1 - BIN_X.0) * k as f32 / BINS as f32
}

fn bins(o: &mut Kit) {
    let zw = |x: f32, y: f32| inner(x, y) - 0.012;
    let bx = along(&(0..=BINS).map(bin_x).collect::<Vec<_>>(), 0.5);
    // skrzynia: dno, tylna ściana, wierzch i zaokrąglona listwa pod klapami
    o.add(&Piece::grid(&bx, &[0.0, 1.0], |x, t| pt(x, 5.15, 0.95 + (zw(x, 5.15) - 0.95) * t), None), PANEL);
    o.add(&Piece::grid(&bx, &lin(5.15, 5.605, 5), |x, y| pt(x, y, zw(x, y)), None), PANEL);
    o.add(&Piece::grid(&bx, &[0.0, 1.0], |x, t| pt(x, 5.607, 0.935 + (zw(x, 5.607).max(0.94) - 0.935) * t), None), PANEL);
    let lip = [(1.02f32, PSU_Y), (0.985, 5.060), (0.962, 5.080), (0.953, 5.115), (0.952, 5.150)];
    o.add(&Piece::grid(&bx, &[0.0, 1.0, 2.0, 3.0, 4.0], |x, i| pt(x, lip[i as usize].1, lip[i as usize].0), None), LINING);
    // przegrody między schowkami; na końcach pełne ściany
    for k in 0..=BINS {
        let x = bin_x(k);
        let w = if k == 0 || k == BINS { 0.02 } else { 0.009 };
        let ring = |x: f32| {
            let mut r: Vec<Vec3> = LID.iter().map(|&(z, y)| pt(x, y, z + 0.004)).collect();
            r.extend(lin(5.60, 5.15, 5).into_iter().map(|y| pt(x, y, zw(x, y).max(0.945))));
            r
        };
        o.add(&Piece::loft(&[ring(x - w), ring(x + w)], true), LINING);
    }
    // klapy z uchwytem; za nimi bagaż
    for k in 0..BINS {
        let (a, b) = (bin_x(k) + 0.012, bin_x(k + 1) - 0.012);
        let xs = along(&[a, b], 0.47);
        o.node = N_BIN;
        let ring = |x: f32| {
            let mut r: Vec<Vec3> = LID.iter().map(|&(z, y)| pt(x, y, z)).collect();
            r.extend(LID.iter().rev().map(|&(z, y)| pt(x, y, z + 0.016)));
            r
        };
        o.add(&Piece::loft(&xs.iter().map(|&x| ring(x)).collect::<Vec<_>>(), true), DOOR);
        let c = 0.5 * (a + b);
        // półokrągła wnęka z dźwignią przy dolnej krawędzi
        let arc = |k: f32, off: f32| {
            (0..=16)
                .map(|i| {
                    let a = i as f32 / 16.0 * std::f32::consts::PI;
                    let (dx, y) = (0.085 * k * a.cos(), 5.176 + 0.006 * (1.0 - k) / 0.12 + 0.052 * k * a.sin());
                    pt(c + dx, y, lid_z(y) - off)
                })
                .collect::<Vec<_>>()
        };
        o.add(&Piece::loft(&[arc(1.0, 0.001), arc(0.97, 0.006), arc(0.88, 0.006), arc(0.86, 0.002)], false), TRIM);
        let mid = pt(c, 5.20, lid_z(5.20) - 0.002);
        o.add(&Piece::loft(&[arc(0.87, 0.002), vec![mid; 17]], false), DARK);
        o.cube((c, 5.189, lid_z(5.189) - 0.008), (0.052, 0.006, 0.006), STEEL);
        o.node = 0;
        // rozkład bagażu zależy od numeru schowka, więc jest różny, ale stały
        let mut x = a + 0.06;
        for j in 0..4 {
            let n = (k * 7 + j * 5) % 11;
            let (w, h) = (0.11 + 0.012 * (n % 5) as f32, 0.075 + 0.010 * (n % 3) as f32);
            x += w;
            if x + w > b - 0.04 {
                break;
            }
            if n != 4 {
                // środek walizki: przy końcach kabiny ściana jest bliżej, więc walizka stoi płycej
                let zc = (inner(x, 5.40) - 0.165).min(1.145);
                let body: Vec<Vec<Vec3>> = [(-0.15f32, 0.9f32), (-0.14, 1.0), (0.14, 1.0), (0.15, 0.9)]
                    .iter()
                    .map(|&(d, s)| rrect(x, 5.157 + h, 2.0 * w * s, 2.0 * h * s, 0.03).into_iter().map(|(px, py)| pt(px, py, zc + d)).collect())
                    .collect();
                o.add(&Piece::loft(&body, true), BAGS[n % 5]);
                o.cube((x, 5.157 + h, zc - 0.152), (0.05, 0.008, 0.006), DARK);
            }
            x += w + 0.03;
        }
    }
}

/// Panele nad fotelami: lampki, nawiewy, przyciski, znaki i głośnik (klapkę masek rysuje `a320_air`).
fn psu(o: &mut Kit) {
    let y = PSU_Y;
    let bx = along(&[BIN_X.0, BIN_X.1], 0.45);
    o.add(&Piece::grid(&bx, &[0.0, 1.0], |x, t| pt(x, y, 1.02 + (inner(x, y) - 1.02) * t), None), LINING);
    // światło, które spływa po ścianie nad oknami
    o.add(&Piece::grid(&bx, &[0.075, 0.03], |x, d| pt(x, y - 0.003, inner(x, y) - d), None), GLOW);
    for &row in &ROWS {
        let x = row - 0.53;
        let plate: Vec<(f32, f32)> = rrect(x, 1.24, 0.26, 0.42, 0.02);
        let ring = |k: f32, yy: f32| plate.iter().map(|&(a, b)| pt(x + (a - x) * k, yy, 1.24 + (b - 1.24) * k)).collect::<Vec<_>>();
        o.add(&Piece::loft(&[ring(1.0, y), ring(1.0, y - 0.006), ring(0.0005, y - 0.006)], false), PANEL);
        let down = |x: f32, z: f32, a: f32, b: f32| (pt(x, y - a, z), pt(x, y - b, z));
        for i in 0..3 {
            let d = i as f32;
            // lampka do czytania w oprawce, obok nawiew z pokrętłem
            let (a, b) = down(x - 0.085, 1.09 + 0.055 * d, 0.004, 0.012);
            o.tube(a, b, 0.021, TRIM);
            let (a, b) = down(x - 0.085, 1.09 + 0.055 * d, 0.010, 0.013);
            o.tube(a, b, 0.015, LAMP);
            let (a, b) = down(x - 0.085, 1.29 + 0.055 * d, 0.004, 0.018);
            o.tube(a, b, 0.021, TRIM);
            let (a, b) = down(x - 0.085, 1.29 + 0.055 * d, 0.016, 0.020);
            o.tube(a, b, 0.011, DARK);
            let (a, b) = down(x - 0.085, 1.29 + 0.055 * d, 0.019, 0.022);
            o.tube(a, b, 0.006, TRIM);
            // litera miejsca przy wyłączniku: od przejścia do okna
            let n = i as usize;
            o.ink((["C", "B", "A"][n], ["D", "E", "F"][n]), 0.012, INK, |a, b| pt(x - 0.052 + a, y - 0.0066, 1.09 + 0.055 * d - b));
            // wyłączniki lampek
            o.cube((x - 0.030, y - 0.008, 1.09 + 0.055 * d), (0.011, 0.003, 0.011), WHITE);
        }
        // przycisk wezwania załogi
        o.cube((x - 0.030, y - 0.008, 1.30), (0.014, 0.004, 0.014), BLUE);
        // podświetlone znaki: nie palić, zapiąć pasy
        o.cube((x + 0.045, y - 0.007, 1.16), (0.040, 0.002, 0.085), DARK);
        for z in [1.12f32, 1.20] {
            let (a, b) = down(x + 0.045, z, 0.008, 0.0105);
            o.tube(a, b, 0.024, AMBER);
            let (a, b) = down(x + 0.045, z, 0.010, 0.0115);
            o.tube(a, b, 0.017, DARK);
            let mut slash = |w: f32, l: f32, turn: f32, dx: f32, dz: f32| {
                let (s, c) = turn.sin_cos();
                o.add(&Piece::grid(&[-w, w], &[-l, l], |a, b| pt(x + 0.045 + dx + a * c - b * s, y - 0.0122, z + dz + a * s + b * c), None), AMBER);
            };
            if z < 1.15 {
                // papieros przekreślony
                slash(0.0022, 0.012, 0.0, 0.0, 0.0);
                slash(0.0020, 0.017, 0.8, 0.0, 0.0);
            } else {
                // dwie taśmy pasa i klamra
                slash(0.0018, 0.016, 0.0, 0.0, 0.0);
                slash(0.0060, 0.0055, 0.0, 0.0, 0.0);
            }
        }
        // głośnik
        for i in 0..5 {
            o.cube((x + 0.015 + 0.015 * i as f32, y - 0.0065, 1.36), (0.0035, 0.001, 0.055), DARK);
        }
        // szczeliny między panelami
        for d in [-0.145f32, 0.145] {
            o.add(&Piece::grid(&[x + d - 0.003, x + d + 0.003], &[0.0, 1.0], |x, t| pt(x, y - 0.002, 1.02 + (inner(x, y) - 1.12) * t), None), SEAM);
        }
    }
}

/// Sufit: środkowe płyty, pochylone boki, światło ukryte przy schowkach; przy drzwiach niższy, płaski.
fn roof(o: &mut Kit) {
    let xs = along(&[HIGH_X.0, HIGH_X.1], 0.45);
    let sec = [(0.0f32, TOP), (0.20, TOP - 0.001), (0.395, TOP - 0.006), (0.42, TOP - 0.016), (0.64, TOP - 0.022), (0.855, TOP - 0.036)];
    o.add(&Piece::grid(&xs, &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0], |x, i| pt(x, sec[i as usize].1, sec[i as usize].0), None), CEILING);
    o.add(&Piece::grid(&xs, &[0.855, 0.95], |x, z| pt(x, TOP - 0.032, z.min(inner(x, TOP - 0.032) - 0.004)), None), GLOW);
    o.add(&Piece::grid(&xs, &[0.0, 1.0], |x, t| pt(x, 5.607 + 0.036 * t, 0.935 + 0.003 * t), None), LINING);
    for z in [0.40f32] {
        o.add(&Piece::grid(&xs, &[z - 0.004, z + 0.004], |x, z| pt(x, TOP - 0.013, z), None), SEAM);
    }
    // jasne pola po bokach: światło wychodzi spod krawędzi schowków i rozlewa się po płytach sufitu
    let n = ((HIGH_X.1 - HIGH_X.0) / 1.075) as usize;
    for k in 0..n {
        let a = HIGH_X.0 + 1.075 * k as f32;
        let b = if k + 1 == n { HIGH_X.1 } else { a + 1.075 };
        let f = |x: f32, i: f32| {
            let edge = ((x - a).min(b - x) / 0.16).clamp(0.0, 1.0);
            let z = [0.855, 0.76, 0.70 - 0.05 * edge][i as usize];
            pt(x, crate::geom::lerp_table(&sec, z) - 0.0015, z)
        };
        o.add(&Piece::grid(&along(&[a + 0.03, a + 0.19, b - 0.19, b - 0.03], 0.3), &[0.0, 1.0, 2.0], f, None), COVE);
    }
    let mut x = HIGH_X.0 + 1.075;
    while x < HIGH_X.1 - 0.5 {
        o.add(&Piece::grid(&[x - 0.003, x + 0.003], &lin(0.0, 0.855, 7), |x, z| pt(x, crate::geom::lerp_table(&sec, z) - 0.002, z), None), SEAM);
        x += 1.075;
    }
    // uskok do niższego sufitu i sam niższy sufit z płaskimi lampami
    for x in [HIGH_X.0, HIGH_X.1] {
        o.face(x, (TOP_LOW, TOP), (0.0, 0.94), LINING);
    }
    for (a, b) in [(X0, HIGH_X.0), (HIGH_X.1, 31.28)] {
        let xs = along(&[a, b], 0.4);
        o.add(&Piece::grid(&xs, &[0.0, 0.5, 1.0], |x, t| pt(x, TOP_LOW, t * inner(x, TOP_LOW)), None), CEILING);
    }
    for (x, l) in [(5.15f32, 0.28f32), (28.72, 0.30), (29.73, 0.28)] {
        o.add(&Piece::grid(&[x - l, x + l], &[0.0, 0.16], |x, z| pt(x, TOP_LOW - 0.003, z), None), GLOW);
    }
    // podświetlane znaki wyjścia nad przejściem
    for x in [5.80f32, 14.52, 28.12] {
        o.cube((x, TOP - 0.065, 0.0), (0.016, 0.050, 0.16), WHITE);
        for s in [-1.0f32, 1.0] {
            o.cube((x + s * 0.017, TOP - 0.065, 0.0), (0.001, 0.038, 0.145), RED_L);
            // napis czytany z obu stron: w prawo od patrzącego
            for (i, c) in "EXIT".chars().enumerate() {
                letter(o.m, c, |a, b| pt(x + s * 0.0185, TOP - 0.065 + a, s * (0.086 - 0.057 * i as f32 - b)));
            }
        }
    }
}

/// Litera znaku wyjścia; `at(a, b)` – punkt lica `a` w górę i `b` w prawo (od patrzącego) od środka litery.
fn letter(m: &mut MeshBuilder, l: char, at: impl Fn(f32, f32) -> Vec3) {
    let (w, h, t) = (0.017f32, 0.024f32, 0.0035f32);
    // `a` – w górę, `b` – w prawo patrzącego
    let mut bar = |a: f32, b: f32, ha: f32, hb: f32| {
        let q = Piece::grid(&[a - ha, a + ha], &[b - hb, b + hb], &at, None);
        m.add(&q, WHITE, Part::Cabin.id());
    };
    match l {
        'E' => {
            bar(0.0, t - w, h, t);
            for a in [t - h, 0.0, h - t] {
                bar(a, 0.0, t, w);
            }
        }
        'X' => {
            for k in 0..9 {
                let u = k as f32 / 4.0 - 1.0;
                bar(u * (h - t), u * (w - t), t, t);
                bar(u * (h - t), -u * (w - t), t, t);
            }
        }
        'I' => bar(0.0, 0.0, h, t),
        _ => {
            bar(h - t, 0.0, t, w);
            bar(0.0, 0.0, h, t);
        }
    }
}

/* ------------------------------------------------------------------ ściany, okna, wyjścia */

/// Wycięcie okna w wykładzinie (połowa szerokości, połowa wysokości) i środek okna.
pub const WIN_HOLE: (f32, f32) = (0.17, 0.235);
pub const WIN_Y: f32 = 4.57;
/// Ostatnie okna zasłaniają toalety.
pub fn has_window(x: f32) -> bool {
    x < 28.15
}

/// Pierścień wokół okna: kolejne obrysy (szerokość, wysokość, promień, odsunięcie do kabiny).
fn funnel(x: f32, rings: &[(f32, f32, f32, f32)]) -> Piece {
    let rows: Vec<Vec<Vec3>> = rings.iter().map(|&(w, h, r, off)| rrect_n(x, WIN_Y, w, h, r, 9).into_iter().map(|(a, b)| pt(a, b, inner(a, b) - off)).collect()).collect();
    Piece::loft(&rows, false)
}

fn walls(o: &mut Kit) {
    for (k, x) in WINDOWS.into_iter().filter(|&x| has_window(x)).enumerate() {
        // rama okna zagłębia się w ścianę jak lejek, na dnie jest szyba
        o.add(&funnel(x, &[(0.370, 0.500, 0.045, 0.0012), (0.335, 0.465, 0.10, 0.005), (0.315, 0.445, 0.12, 0.007)]), PANEL);
        o.add(&funnel(x, &[(0.315, 0.445, 0.12, 0.007), (0.285, 0.400, 0.12, -0.010), (0.250, 0.355, 0.10, -0.045)]), LINING);
        o.add(&on_wall(&rrect_n(x, WIN_Y, 0.252, 0.357, 0.10, 9), -0.045), PANE);
        // otworek w środkowej szybie, który wyrównuje ciśnienie
        o.add(&on_wall(&rrect(x, WIN_Y - 0.135, 0.007, 0.007, 0.0034), -0.0435), DARK);
        // roleta: część opuszczona, część tylko wystaje z ramy
        let down = [0.03f32, 0.03, 0.14, 0.03, 0.03, 0.20, 0.03, 0.09][(k * 3) % 8];
        o.add(&Piece::grid(&[x - 0.118, x + 0.118], &lin(WIN_Y + 0.172 - down, WIN_Y + 0.172, 4), |x, y| pt(x, y, inner(x, y) + 0.036), None), WHITE);
        o.add(&Piece::grid(&[x - 0.030, x + 0.030], &[0.004, 0.014], |x, d| pt(x, WIN_Y + 0.172 - down + d, inner(x, WIN_Y) + 0.032), None), TRIM);
    }
    // łączenia paneli ściennych co drugie okno i ciemniejszy pas przy podłodze
    let exit = |x: f32| EXITS.iter().any(|e| (x - e.0).abs() < 0.34);
    for w in WINDOWS.windows(2).step_by(2) {
        let x = 0.5 * (w[0] + w[1]);
        if x < 28.1 && !exit(x) {
            o.add(&Piece::grid(&[x - 0.003, x + 0.003], &lin(3.81, 5.05, 8), |x, y| pt(x, y, inner(x, y) - 0.003), None), SEAM);
        }
    }
    let xs = along(&[5.72, 28.20], 0.4);
    o.add(&Piece::grid(&xs, &lin(3.525, 3.80, 4), |x, y| pt(x, y, inner(x, y) - 0.005), None), DADO);
    o.add(&Piece::grid(&xs, &[3.80, 3.815], |x, y| pt(x, y, inner(x, y) - 0.007), None), TRIM);
}

/// Wyjścia nad skrzydłem od środka: obrys klapy, pokrywa uchwytu z instrukcją, chwyt na dole i znak.
fn exits(o: &mut Kit) {
    for e in EXITS {
        let (x, y) = (e.0, e.1);
        let ring = |w: f32, h: f32, r: f32, off: f32| rrect(x, y, w, h, r).into_iter().map(|(a, b)| pt(a, b, inner(a, b) - off)).collect::<Vec<_>>();
        o.add(&Piece::loft(&[ring(e.2 + 0.030, e.3 + 0.030, 0.13, 0.004), ring(e.2 + 0.012, e.3 + 0.012, 0.125, 0.009), ring(e.2, e.3, 0.12, 0.004)], false), DARK);
        // pokrywa uchwytu: trzeba ją oderwać, żeby pociągnąć za klamkę
        o.add(&on_wall(&rrect(x, 4.862, 0.34, 0.062, 0.02), 0.014), TRIM);
        o.add(&on_wall(&rrect(x - 0.10, 4.862, 0.09, 0.040, 0.004), 0.017), RED);
        o.ink(("PULL", "PULL"), 0.020, WHITE, |a, b| pt(x - 0.10 - b, 4.862 + a, inner(x, 4.862 + a) - 0.0185));
        for k in 0..3 {
            o.add(&on_wall(&rrect(x + 0.02 + 0.055 * k as f32, 4.862, 0.045, 0.040, 0.004), 0.017), WHITE);
            o.add(&on_wall(&rrect(x + 0.02 + 0.055 * k as f32, 4.858, 0.018, 0.022, 0.004), 0.019), RED);
        }
        // chwyt do wyjęcia klapy
        o.add(&on_wall(&rrect(x, 4.13, 0.14, 0.045, 0.02), 0.008), TRIM);
        o.add(&on_wall(&rrect(x, 4.13, 0.11, 0.025, 0.012), 0.011), DARK);
        // znak nad wyjściem
        o.add(&on_wall(&rrect(x, 4.975, 0.19, 0.055, 0.008), 0.010), WHITE);
        o.add(&on_wall(&rrect(x, 4.975, 0.165, 0.035, 0.004), 0.013), RED_L);
        // napis czytany z przejścia: po prawej burcie w stronę ogona, po lewej w stronę nosa
        for s in [-1.0f32, 1.0] {
            for (i, c) in "EXIT".chars().enumerate() {
                let x = x - s * (0.030 * i as f32 - 0.045);
                letter(o.m, c, |a, b| pt(x - s * b * 0.55, 4.975 + a * 0.55, s * (inner(x, 4.975 + a * 0.55) - 0.016)));
            }
        }
    }
}

/* ------------------------------------------------------------------ przód: drzwi kokpitu, toaleta, ścianki */

fn front(o: &mut Kit) {
    // drzwi kokpitu: wzmocniona płyta, wizjer, klawiatura, kratki odpowietrzające
    let x = COCKPIT_DOOR;
    o.face(x - 0.01, (FLOOR, TOP_LOW), (0.0, LAV_Z), LINING);
    o.cube((x, 4.47, 0.0), (0.02, 0.95, 0.36), TRIM);
    o.cube((x + 0.022, 4.46, 0.0), (0.008, 0.92, 0.32), SHELL);
    o.tube(pt(x + 0.03, 5.06, 0.0), pt(x + 0.038, 5.06, 0.0), 0.014, DARK);
    for y in [3.66f32, 3.70, 3.74, 3.78] {
        o.cube((x + 0.031, y, 0.0), (0.002, 0.008, 0.20), DARK);
    }
    let mut r = Kit { m: &mut *o.m, side: -1, node: 0 };
    r.tube(pt(x + 0.03, 4.50, 0.26), pt(x + 0.07, 4.50, 0.26), 0.022, STEEL);
    r.cube((x + 0.03, 4.80, 0.375), (0.006, 0.055, 0.030), DARK);
    for i in 0..4 {
        for j in 0..3 {
            r.cube((x + 0.037, 4.835 - 0.022 * i as f32, 0.357 + 0.018 * j as f32), (0.001, 0.007, 0.006), WHITE);
        }
    }
    // toaleta przednia (lewa): drzwi z tabliczką; siedzenie załogi obok rysuje `a320_cabcrew`
    let mut l = Kit { m: &mut *o.m, side: 1, node: 0 };
    l.add(&block(3.66, GALLEY_F, LAV_Z, TOP_LOW), LINING);
    let x = GALLEY_F;
    l.cube((x + 0.004, 4.44, 0.665), (0.006, 0.93, 0.240), SEAM);
    l.cube((x + 0.012, 4.44, 0.665), (0.008, 0.915, 0.225), DOOR);
    lav_trim(&mut l, |d, y, t| pt(x + 0.020 + d, y, 0.44 + 0.45 * t), 0.45, true);
    // ścianki przed pierwszym rzędem, z ramką i kieszenią na gazety
    for (d, m) in [(0.0f32, LINING), (0.03, LINING)] {
        o.add(&Piece::grid(&lin(0.0, 1.0, 6), &lin(FLOOR, 5.05, 6), |u, y| pt(5.68 + d, y, 0.42 + (inner(5.7, y) - 0.42) * u), None), m);
    }
    o.cube((5.695, 4.285, 0.418), (0.018, 0.765, 0.008), TRIM);
    o.add(&Piece::grid(&lin(0.0, 1.0, 6), &[-0.018, 0.018], |u, d| pt(5.695 + d, 5.052, 0.42 + (inner(5.7, 5.05) - 0.42) * u), None), TRIM);
    o.cube((5.718, 4.28, 0.95), (0.006, 0.12, 0.34), TRIM);
    for z in [0.72f32, 0.95, 1.18] {
        o.cube((5.716, 4.36, z), (0.003, 0.11, 0.085), if z < 0.9 { PAPER } else { WHITE });
    }
}

/// Znaki na drzwiach toalety: `at(d, y, t)` – punkt `d` przed licem, na wysokości `y`, w ułamku szerokości `t`.
fn lav_trim(o: &mut Kit, at: impl Fn(f32, f32, f32) -> Vec3, w: f32, free: bool) {
    let plate = |d: f32, y0: f32, y1: f32, t0: f32, t1: f32| Piece::grid(&[y0, y1], &[t0, t1], |y, t| at(d, y, t), None);
    o.add(&plate(0.002, 4.98, 5.10, 0.30, 0.70), BLUE);
    // postacie na znaku
    for t in [0.42f32, 0.58] {
        o.add(&plate(0.004, 5.005, 5.050, t - 0.035, t + 0.035), WHITE);
        o.add(&plate(0.004, 5.058, 5.078, t - 0.02, t + 0.02), WHITE);
    }
    o.ink(("LAVATORY", "LAVATORY"), 0.030, INK, |a, b| at(0.003, 5.135 + a, 0.5 - b / w));
    // zakaz palenia: czerwony pierścień, papieros i kreska
    o.add(&plate(0.002, 4.80, 4.92, 0.385, 0.615), WHITE);
    let disc = |r0: f32, r1: f32| {
        let ring = |r: f32| (0..28).map(|k| { let a = k as f32 / 28.0 * TAU; at(0.004, 4.86 + r * a.sin(), 0.5 - r * a.cos() / w) }).collect::<Vec<_>>();
        Piece::loft(&[ring(r0), ring(r1)], false)
    };
    o.add(&disc(0.050, 0.041), RED);
    o.add(&Piece::grid(&[-0.005, 0.005], &[-0.028, 0.028], |a, b| at(0.003, 4.86 + a, 0.5 - b / w), None), DARK);
    o.add(&Piece::grid(&[-0.004, 0.004], &[-0.043, 0.043], |a, b| at(0.005, 4.86 + (a - b) * 0.707, 0.5 - (a + b) * 0.707 / w), None), RED);
    // zasuwka z okienkiem wolne / zajęte, klamka, popielniczka (wymagana, choć palić nie wolno)
    o.add(&plate(0.002, 4.555, 4.605, 0.74, 0.95), STEEL);
    o.add(&plate(0.004, 4.565, 4.595, 0.76, 0.93), if free { GREEN_L } else { RED_L });
    let (a, b) = (at(0.002, 4.58, 0.90), at(0.020, 4.58, 0.90));
    o.tube(a, b, 0.017, STEEL);
    let (a, b) = (at(0.03, 4.50, 0.80), at(0.03, 4.50, 0.93));
    o.tube(a, b, 0.010, STEEL);
    o.add(&plate(0.003, 4.36, 4.42, 0.76, 0.94), STEEL);
    for k in 0..4 {
        o.add(&plate(0.002, 3.62 + 0.03 * k as f32, 3.635 + 0.03 * k as f32, 0.2, 0.8), DARK);
    }
}

/* ------------------------------------------------------------------ toalety tylne */

fn lavatories(o: &mut Kit) {
    let (x0, x1) = LAV_X;
    let (d0, d1, top) = LAV_DOOR;
    let zi = LAV_Z;
    // ściany: przednia, tylna, od przejścia z otworem drzwi; podłoga i sufit w środku
    o.add(&block(x0, x0 + 0.02, zi, TOP_LOW), LINING);
    o.add(&block(x1 - 0.02, x1, zi, TOP_LOW), LINING);
    for (a, b, y0, y1) in [(x0, d0, FLOOR, TOP_LOW), (d1, x1, FLOOR, TOP_LOW), (d0, d1, top, TOP_LOW)] {
        o.cube((0.5 * (a + b), 0.5 * (y0 + y1), zi + 0.01), (0.5 * (b - a), 0.5 * (y1 - y0), 0.01), LINING);
    }
    let xs = [x0 + 0.02, x1 - 0.02];
    let wide = |x: f32, y: f32, t: f32| pt(x, y, zi + 0.02 + (inner(x, y) - 0.012 - zi - 0.02) * t);
    o.add(&Piece::grid(&xs, &[0.0, 1.0], |x, t| wide(x, FLOOR + 0.006, t), None), DARK);
    o.add(&Piece::grid(&xs, &lin(FLOOR, TOP_LOW, 9), |x, y| pt(x, y, inner(x, y) - 0.03), None), PANEL);
    o.add(&Piece::grid(&[x0 + 0.30, x1 - 0.30], &[0.15, 0.55], |x, t| wide(x, TOP_LOW - 0.006, t), None), GLOW);
    // muszla: korpus, deska, ciemne wnętrze i podniesiona klapa
    let (cx, cz) = (28.90f32, 1.06f32);
    let oval = |y: f32, rx: f32, rz: f32| (0..28).map(|k| { let a = k as f32 / 28.0 * TAU; pt(cx + rx * a.sin(), y, cz + rz * a.cos()) }).collect::<Vec<_>>();
    o.add(&Piece::loft(&[oval(FLOOR + 0.01, 0.12, 0.17), oval(3.66, 0.13, 0.19), oval(3.82, 0.175, 0.225), oval(3.925, 0.185, 0.235)], false), SHELL);
    o.add(&Piece::loft(&[oval(3.925, 0.190, 0.240), oval(3.942, 0.190, 0.240), oval(3.952, 0.170, 0.220), oval(3.950, 0.125, 0.170), oval(3.935, 0.115, 0.160)], false), WHITE);
    o.add(&Piece::loft(&[oval(3.935, 0.116, 0.161), oval(3.86, 0.100, 0.135), oval(3.76, 0.050, 0.065), oval(3.745, 0.002, 0.002)], false), DARK);
    let lid = |d: f32, k: f32| (0..28).map(|i| { let a = i as f32 / 28.0 * TAU; pt(cx + 0.185 * k * a.sin(), 4.175 + 0.225 * k * a.cos(), 1.300 + d + 0.05 * k * a.cos()) }).collect::<Vec<_>>();
    o.add(&Piece::loft(&[lid(0.012, 1.0), lid(0.0, 1.0), lid(-0.006, 0.95), lid(-0.006, 0.02)], true), WHITE);
    // obudowa za muszlą z przyciskiem spłukiwania i półką
    o.add(&Piece::loft(&[x0 + 0.40, x1 - 0.021].map(|x| vec![pt(x, FLOOR, 1.33), pt(x, 4.02, 1.33), pt(x, 4.46, 1.40), pt(x, 4.49, 1.42), pt(x, 4.49, inner(x, 4.49) - 0.013), pt(x, FLOOR, inner(x, FLOOR) - 0.013)]), true), SHELL);
    o.cube((cx - 0.24, 4.38, 1.383), (0.050, 0.034, 0.006), BLUE);
    o.tube(pt(cx - 0.24, 4.370, 1.378), pt(cx - 0.24, 4.370, 1.370), 0.015, WHITE);
    o.ink(("FLUSH", "FLUSH"), 0.013, WHITE, |a, b| pt(cx - 0.24 - b, 4.400 + a, 1.3765));
    // zawiasy, gumowe odbojniki klapy i naklejka: nie wrzucać niczego do muszli
    let on_lid = |u: f32, v: f32, d: f32| pt(cx + 0.185 * u, 4.175 + 0.225 * v, 1.294 + 0.05 * v - d);
    for s in [-1.0f32, 1.0] {
        o.tube(pt(cx + s * 0.055, 3.955, 1.262), pt(cx + s * 0.105, 3.955, 1.262), 0.012, STEEL);
        for v in [-0.55f32, 0.60] {
            o.tube(on_lid(s * 0.62, v, 0.0), on_lid(s * 0.62, v, 0.012), 0.013, TRIM);
        }
    }
    o.add(&Piece::grid(&[-0.20, 0.20], &[-0.24, 0.24], |v, u| on_lid(u, v, 0.003), None), WHITE);
    o.add(&Piece::grid(&[-0.10, 0.02], &[-0.10, 0.10], |v, u| on_lid(u, v, 0.0045), None), DARK);
    for s in [-1.0f32, 1.0] {
        o.add(&Piece::grid(&[-0.025, 0.025], &[-0.2, 0.2], |w, l| on_lid((l * 0.85 + w) * s, l * 0.75 - w, 0.006), None), RED);
    }
    // czujnik dymu i kratka wyciągu w suficie, uchwyt na ścianie
    o.tube(pt(x0 + 0.16, TOP_LOW - 0.028, 0.75), pt(x0 + 0.16, TOP_LOW, 0.75), 0.050, WHITE);
    o.tube(pt(x0 + 0.16, TOP_LOW - 0.036, 0.75), pt(x0 + 0.16, TOP_LOW - 0.028, 0.75), 0.030, TRIM);
    o.tube(pt(x0 + 0.16, TOP_LOW - 0.038, 0.765), pt(x0 + 0.16, TOP_LOW - 0.036, 0.765), 0.005, RED_L);
    for k in 0..5 {
        o.cube((x1 - 0.17 + 0.022 * k as f32, TOP_LOW - 0.003, 0.72), (0.006, 0.002, 0.07), DARK);
    }
    o.add(&sweep(&[pt(x1 - 0.02, 4.62, 0.62), pt(x1 - 0.065, 4.62, 0.63), pt(x1 - 0.065, 4.62, 0.95), pt(x1 - 0.02, 4.62, 0.96)], 0.012), STEEL);
    o.cube((cx, 4.56, 1.44), (0.06, 0.035, 0.012), WHITE);
    o.cube((cx, 4.56, 1.427), (0.035, 0.018, 0.002), RED);
    // papier przy tylnej ścianie, kosz i ręczniki
    for z in [0.72f32, 0.86] {
        o.tube(pt(x1 - 0.075, 4.16, z), pt(x1 - 0.075, 4.16, z + 0.10), 0.048, WHITE);
        o.tube(pt(x1 - 0.075, 4.16, z - 0.01), pt(x1 - 0.075, 4.16, z + 0.11), 0.014, TRIM);
    }
    o.cube((x1 - 0.045, 4.235, 0.84), (0.025, 0.012, 0.17), TRIM);
    // umywalka z blatem wzdłuż przedniej ściany, nad nią lustro i lampa
    let (sx0, sx1) = (x0 + 0.021, x0 + 0.36);
    o.cube((0.5 * (sx0 + sx1) - 0.02, 3.88, 0.96), (0.5 * (sx1 - sx0) - 0.02, 0.35, 0.42), PANEL);
    // blat z wtopioną misą: obrys prostokąta przechodzi w owal
    let (bx, bz) = (sx0 + 0.19, 0.88f32);
    let ring = |f: &dyn Fn(f32, f32) -> (f32, f32), y: f32| {
        (0..64)
            .map(|i| {
                let a = i as f32 / 64.0 * TAU;
                let (x, z) = f(a.sin(), a.cos());
                pt(x, y, z)
            })
            .collect::<Vec<_>>()
    };
    let rim = |s: f32, c: f32| {
        let tx = if s > 0.0 { (sx1 - bx) / s.max(1e-4) } else { (sx0 - bx) / s.min(-1e-4) };
        let tz = if c > 0.0 { (1.40 - bz) / c.max(1e-4) } else { (0.50 - bz) / c.min(-1e-4) };
        let t = tx.min(tz);
        (bx + s * t, bz + c * t)
    };
    let oval2 = |k: f32| move |s: f32, c: f32| (bx + 0.115 * k * s, bz + 0.17 * k * c);
    o.add(&Piece::loft(&[ring(&rim, 4.24), ring(&rim, 4.363)], false), SHELL);
    o.add(&Piece::loft(&[ring(&rim, 4.363), ring(&oval2(1.06), 4.363)], false), SHELL);
    o.add(&Piece::loft(&[ring(&oval2(1.06), 4.3635), ring(&oval2(1.03), 4.368), ring(&oval2(0.98), 4.361)], false), STEEL);
    o.add(&Piece::loft(&[ring(&oval2(0.98), 4.361), ring(&oval2(0.92), 4.315), ring(&oval2(0.72), 4.278), ring(&oval2(0.35), 4.268), ring(&oval2(0.05), 4.266)], false), ALU);
    o.tube(pt(sx0 + 0.19, 4.264, 0.88), pt(sx0 + 0.19, 4.270, 0.88), 0.016, DARK);
    o.add(&sweep(&[pt(sx0 + 0.045, 4.36, 0.88), pt(sx0 + 0.045, 4.47, 0.88), pt(sx0 + 0.075, 4.50, 0.88), pt(sx0 + 0.135, 4.47, 0.88)], 0.011), STEEL);
    for (z, m) in [(0.82f32, RED), (0.94, BLUE)] {
        o.tube(pt(sx0 + 0.045, 4.36, z), pt(sx0 + 0.045, 4.392, z), 0.014, STEEL);
        o.tube(pt(sx0 + 0.045, 4.392, z), pt(sx0 + 0.045, 4.395, z), 0.009, m);
    }
    o.tube(pt(sx0 + 0.05, 4.36, 1.15), pt(sx0 + 0.05, 4.46, 1.15), 0.022, WHITE);
    o.cube((sx0 + 0.004, 4.90, 0.88), (0.004, 0.33, 0.33), STEEL);
    o.cube((sx0 + 0.009, 4.90, 0.88), (0.002, 0.315, 0.315), MIRROR);
    o.cube((sx0 + 0.02, 5.28, 0.88), (0.018, 0.025, 0.30), GLOW);
    // ręczniki papierowe i chusteczki obok lustra
    for (y, h) in [(4.98f32, 0.085f32), (4.72, 0.050)] {
        o.cube((sx0 + 0.005, y, 1.30), (0.005, h, 0.065), STEEL);
        o.cube((sx0 + 0.011, y - h * 0.35, 1.30), (0.001, 0.012, 0.048), DARK);
        o.cube((sx0 + 0.016, y - h * 0.35 - 0.018, 1.30), (0.004, 0.018, 0.036), WHITE);
    }
    o.ink(("TOWELS", "TOWELS"), 0.013, INK, |a, b| pt(sx0 + 0.0115, 5.035 + a, 1.30 - b));
    o.ink(("WASTE", "WASTE"), 0.014, INK, |a, b| pt(sx1 - 0.0335, 4.285 + a, 0.70 - b));
    o.cube((sx1 - 0.038, 4.20, 0.70), (0.004, 0.07, 0.11), TRIM);
    o.cube((sx1 - 0.033, 4.22, 0.70), (0.002, 0.035, 0.085), DARK);
    // drzwi: lewe zamknięte, prawe na węźle (otwierane)
    for side in [1, -1] {
        let mut d = Kit { m: &mut *o.m, side, node: if side < 0 { N_LAV - 1 } else { 0 } };
        let (c, h) = (0.5 * (d0 + d1), 0.5 * (d1 - d0) - 0.004);
        d.cube((c, 0.5 * (FLOOR + top) + 0.006, zi - 0.010), (h, 0.5 * (top - FLOOR) - 0.010, 0.012), DOOR);
        lav_trim(&mut d, |e, y, t| pt(d0 + 0.004 + 2.0 * h * t, y, zi - 0.022 - e), 2.0 * h, true);
    }
}

/* ------------------------------------------------------------------ kuchnie */

/// Ściana kuchni z licem w `xf`; `s` – kierunek, w który patrzy; zabudowa od |z| = `zi` do burty.
fn galley(o: &mut Kit, xf: f32, s: f32, zi: f32) {
    let (a, b) = if s > 0.0 { (3.66, xf) } else { (xf, 31.26) };
    o.add(&block(a, b, zi, TOP_LOW), ALU);
    let edge = |y: f32| inner(xf, y) - 0.05;
    let d = |t: f32| xf + s * t;
    let w = 0.305f32;
    let cols = ((edge(3.60).min(edge(4.70)) - zi) / w).floor() as usize;
    for k in 0..cols {
        let (z0, z1) = (zi + k as f32 * w, zi + (k + 1) as f32 * w);
        let z = 0.5 * (z0 + z1);
        // słupek między przegrodami
        o.cube((d(0.014), 4.08, z1), (0.014, 0.55, 0.006), STEEL);
        // wózek: płyta z uchwytem, pedały hamulca, czerwone blokady u góry
        let label = |t: f32, yc: f32, zc: f32| move |a: f32, b: f32| pt(d(t), yc + a, zc - s * b);
        o.cube((d(0.008), 4.060, z), (0.008, 0.485, 0.5 * w - 0.014), STEEL);
        o.cube((d(0.013), 4.065, z), (0.010, 0.462, 0.5 * w - 0.030), TROLLEY);
        o.cube((d(0.024), 4.40, z), (0.002, 0.030, 0.066), STEEL);
        o.cube((d(0.0265), 4.40, z), (0.001, 0.020, 0.054), DARK);
        o.cube((d(0.030), 4.411, z), (0.004, 0.005, 0.050), STEEL);
        // tabliczka z kartą zawartości i kółka
        o.cube((d(0.024), 4.24, z), (0.001, 0.050, 0.075), WHITE);
        let what = if k + 1 == cols { "WASTE" } else if k % 2 == 0 { "MEALS" } else { "DRINKS" };
        o.ink((what, what), 0.018, INK, label(0.0255, 4.262, z));
        for (i, l) in [0.050f32, 0.038].into_iter().enumerate() {
            o.cube((d(0.0255), 4.235 - 0.016 * i as f32, z), (0.0005, 0.0022, l), TRIM);
        }
        for e in [-0.095f32, 0.095] {
            o.tube(pt(d(0.006), 3.546, z + e - 0.012), pt(d(0.006), 3.546, z + e + 0.012), 0.025, DARK);
        }
        o.cube((d(0.022), 3.60, z - 0.045), (0.010, 0.010, 0.020), RED);
        o.cube((d(0.022), 3.60, z + 0.045), (0.010, 0.010, 0.020), Mat::new(0x3f9a50, 0.4));
        for e in [-0.09f32, 0.09] {
            o.cube((d(0.030), 4.555, z + e), (0.008, 0.042, 0.011), RED);
            o.tube(pt(d(0.02), 4.59, z + e), pt(d(0.042), 4.59, z + e), 0.015, RED);
        }
        // pas nad blatem: ekspresy i czajniki od środka, piekarniki dalej
        if k < cols.div_ceil(2) {
            o.face(d(0.003), (4.665, 5.06), (z0 + 0.008, z1 - 0.008), DARK);
            o.cube((d(0.045), 4.93, z), (0.040, 0.105, 0.095), STEEL);
            o.cube((d(0.087), 4.96, z), (0.002, 0.022, 0.070), DARK);
            for (i, m) in [GREEN_L, AMBER, WHITE].into_iter().enumerate() {
                o.cube((d(0.090), 4.96, z - 0.04 + 0.04 * i as f32), (0.001, 0.007, 0.007), m);
            }
            o.ink(("BREW HOT", "BREW HOT"), 0.012, WHITE, label(0.0895, 4.938, z));
            // dzbanek: brzuch, szyjka, pokrywka, dziobek i ucho; pod nim kratka ociekowa, nad nim wylew
            let c = (d(0.062), z);
            let ring = |y: f32, r: f32| (0..28).map(|i| { let a = i as f32 / 28.0 * TAU; pt(c.0 + r * a.cos(), y, c.1 + r * a.sin()) }).collect::<Vec<_>>();
            o.add(&Piece::loft(&[ring(4.672, 0.040), ring(4.680, 0.047), ring(4.715, 0.050), ring(4.745, 0.043), ring(4.762, 0.034), ring(4.775, 0.036)], true), STEEL);
            o.add(&Piece::loft(&[ring(4.775, 0.037), ring(4.786, 0.035), ring(4.790, 0.012), ring(4.800, 0.010)], true), DARK);
            o.add(&sweep(&[pt(d(0.095), 4.765, z), pt(d(0.128), 4.760, z), pt(d(0.134), 4.735, z), pt(d(0.126), 4.695, z), pt(d(0.108), 4.690, z)], 0.007), DARK);
            o.add(&sweep(&[pt(d(0.062), 4.752, z + 0.034), pt(d(0.062), 4.768, z + 0.052)], 0.009), STEEL);
            o.tube(pt(d(0.062), 4.808, z), pt(d(0.062), 4.830, z), 0.012, DARK);
            o.cube((d(0.060), 4.665, z), (0.052, 0.003, 0.085), TRIM);
        } else {
            o.cube((d(0.010), 4.865, z), (0.010, 0.190, 0.5 * w - 0.014), ALU);
            // stalowe drzwi pieca z dźwignią; okienka nie ma, temperaturę pokazuje sterownik
            o.cube((d(0.021), 4.825, z), (0.003, 0.122, 0.5 * w - 0.030), STEEL);
            o.cube((d(0.025), 4.825, z), (0.002, 0.098, 0.5 * w - 0.050), ALU);
            o.cube((d(0.029), 4.90, z), (0.002, 0.014, 0.055), WHITE);
            o.ink(("OVEN", "OVEN"), 0.016, INK, label(0.0315, 4.90, z));
            for i in 0..4 {
                o.cube((d(0.0275), 4.765 + 0.010 * i as f32, z), (0.0006, 0.0025, 0.050), DARK);
            }
            o.cube((d(0.021), 5.00, z), (0.002, 0.030, 0.120), TRIM);
            o.cube((d(0.024), 5.00, z - 0.06), (0.001, 0.016, 0.038), DARK);
            o.ink(("180", "180"), 0.020, GREEN_L, label(0.0258, 5.00, z - 0.06));
            o.tube(pt(d(0.024), 5.00, z + 0.05), pt(d(0.036), 5.00, z + 0.05), 0.013, DARK);
            o.tube(pt(d(0.042), 4.73, z - 0.09), pt(d(0.042), 4.73, z + 0.09), 0.008, STEEL);
        }
        // skrzynki na zapasy pod sufitem, węższe przy burcie
        let z1 = z1.min(edge(5.42));
        if z1 - z0 > 0.12 {
            let (c, h) = (0.5 * (z0 + z1), 0.5 * (z1 - z0) - 0.010);
            o.cube((d(0.012), 5.255, c), (0.012, 0.155, h), if k % 3 == 1 { TROLLEY } else { ALU });
            o.cube((d(0.025), 5.255, c), (0.002, 0.138, h - 0.016), TROLLEY);
            o.cube((d(0.028), 5.325, c), (0.001, 0.024, 0.052), STEEL);
            o.cube((d(0.030), 5.325, c), (0.001, 0.015, 0.042), DARK);
            o.cube((d(0.034), 5.332, c), (0.003, 0.004, 0.040), STEEL);
            o.cube((d(0.028), 5.20, c), (0.001, 0.036, h * 0.55), WHITE);
            let n = k.min(5);
            o.ink((["101", "102", "103", "104", "105", "106"][n], ["107", "108", "109", "110", "111", "112"][n]), 0.024, INK, label(0.0295, 5.212, c));
            o.cube((d(0.0295), 5.182, c), (0.0005, 0.0025, h * 0.40), TRIM);
            for e in [-0.5f32, 0.5] {
                o.cube((d(0.034), 5.408, c + e * h), (0.007, 0.032, 0.010), RED);
                o.tube(pt(d(0.026), 5.435, c + e * h), pt(d(0.045), 5.435, c + e * h), 0.013, RED);
            }
        }
    }
    // blat z listwą i półka nad nim
    let zs = lin(zi, edge(4.64), 5);
    o.add(&Piece::loft(&zs.iter().map(|&z| vec![pt(d(0.0), 4.618, z), pt(d(0.060), 4.618, z), pt(d(0.066), 4.640, z), pt(d(0.060), 4.662, z), pt(d(0.0), 4.662, z)]).collect::<Vec<_>>(), true), DARK);
    o.cube((d(0.014), 5.080, 0.5 * (zi + edge(5.08))), (0.014, 0.010, 0.5 * (edge(5.08) - zi)), STEEL);
    // światło robocze pod półką
    o.cube((d(0.030), 5.072, 0.5 * (zi + edge(5.08))), (0.010, 0.005, 0.5 * (edge(5.08) - zi) - 0.03), GLOW);
}

/* ------------------------------------------------------------------ ruch i miejsca podpisów */

pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    let t = smooth(0.0, 1.0, st.cabin_open.clamp(0.0, 1.0));
    for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
        let h = pt(0.0, BIN_HINGE.1, s * BIN_HINGE.0);
        out[N_BIN as usize + k] = world * Mat4::from_translation(h) * Mat4::from_rotation_x(s * t * BIN_OPEN.to_radians()) * Mat4::from_translation(-h);
    }
    let h = pt(LAV_DOOR.0, 0.0, -LAV_Z + 0.022);
    out[N_LAV as usize] = world * Mat4::from_translation(h) * Mat4::from_rotation_y(-t * 92f32.to_radians()) * Mat4::from_translation(-h);
}

/// Punkt na fotelu rzędu `row` po prawej stronie.
fn right(v: Vec3, row: usize) -> Vec3 {
    Vec3::new(v.x + ROWS[row], v.y, -v.z)
}

/// Podpisy fotela: stolik, kieszeń, podłokietnik, pas, noga, siatka, zatrzask stolika.
pub fn marks_seat() -> [Vec3; 7] {
    [
        right(back(0.37, -0.05, 0.49), 11),
        right(back(0.60, -0.045, 0.49), 11),
        right(pt(-0.36, 4.21, 0.25), 12),
        right(pt(-0.31, 4.06, 0.49), 12),
        right(pt(-0.10, 3.58, 1.38), 11),
        right(back(0.16, -0.05, 0.99), 11),
        right(back(0.49, -0.058, 0.99), 11),
    ]
}

/// Podpisy schowków (prawa strona, klapy otwarte): klapa, bagaż, światło sufitu, panel nad fotelem.
pub fn marks_bins() -> [Vec3; 4] {
    let k = 5;
    let x = 0.5 * (bin_x(k) + bin_x(k + 1));
    [pt(x, 5.53, -0.72), pt(bin_x(k) + 0.24, 5.24, -0.95), pt(x + 1.0, TOP - 0.032, -0.90), pt(ROWS[9] - 0.53, PSU_Y - 0.01, -1.20)]
}

/// Podpisy panelu nad fotelem: lampki, nawiewy, przycisk, znaki, głośnik, klapka masek.
pub fn marks_psu() -> [Vec3; 6] {
    let x = ROWS[10] - 0.53;
    let y = PSU_Y - 0.014;
    [pt(x - 0.085, y, -1.145), pt(x - 0.085, y, -1.345), pt(x - 0.030, y, -1.30), pt(x + 0.045, y, -1.16), pt(x + 0.045, y, -1.37), pt(x + 0.31, y, -1.31)]
}

/// Podpisy okna z zakładki „Okno z bliska” (prawa strona): roleta, szyba, otworek.
pub fn marks_window() -> [Vec3; 3] {
    let w = |dx: f32, y: f32| pt(WINDOWS[6] + dx, y, -(inner(WINDOWS[6], y) + 0.04));
    [w(-0.06, WIN_Y + 0.11), w(-0.07, WIN_Y - 0.04), w(0.0, WIN_Y - 0.135)]
}

/// Podpisy wyjść nad skrzydłem (prawa strona).
pub fn marks_exit() -> [Vec3; 4] {
    let x = EXITS[0].0;
    let w = |x: f32, y: f32| pt(x, y, -(inner(x, y) - 0.02));
    [w(x + 0.19, 4.30), w(x, 4.862), w(x, 4.13), w(x, 4.975)]
}

/// Podpisy tylnej kuchni: wózek, blokada, ekspres, piekarnik, skrzynki.
pub fn marks_galley() -> [Vec3; 5] {
    let x = GALLEY_A;
    [pt(x - 0.02, 4.28, -0.46), pt(x - 0.04, 4.57, -0.37), pt(x - 0.085, 4.90, -0.15), pt(x - 0.02, 4.83, -1.07), pt(x - 0.02, 5.14, -0.46)]
}

/// Podpisy toalety (tylna prawa): muszla, spłukiwanie, umywalka, lustro, klapa kosza.
pub fn marks_lav() -> [Vec3; 4] {
    [pt(28.90, 3.95, -1.20), pt(28.66, 4.38, -1.376), pt(28.43, 4.37, -0.88), pt(28.25, 4.74, -0.80)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Otwarte klapy schowków nie przechodzą przez sufit, a pod nimi da się przejść.
    #[test]
    fn open_bins_stay_under_the_ceiling() {
        for k in 0..=20 {
            let a = (k as f32 / 20.0 * BIN_OPEN).to_radians();
            for (z, y) in LID {
                let (dz, dy) = (z - BIN_HINGE.0, y - BIN_HINGE.1);
                let (yy, zz) = (BIN_HINGE.1 + dy * a.cos() - dz * a.sin(), BIN_HINGE.0 + dz * a.cos() + dy * a.sin());
                assert!(yy < TOP - 0.03, "klapa w suficie: {yy} przy {a}");
                assert!(zz > 0.4 && yy > FLOOR + 1.6, "klapa w przejściu: {zz} {yy}");
            }
        }
    }

    /// Schowki i sufit mieszczą się w kadłubie na całej długości.
    #[test]
    fn bins_fit_the_fuselage() {
        for x in lin(BIN_X.0, BIN_X.1, 40) {
            assert!(inner(x, 5.607) > 0.94, "zawias {x}: {}", inner(x, 5.607));
            assert!(inner(x, TOP - 0.032) > 0.92, "światło {x}: {}", inner(x, TOP - 0.032));
        }
    }

    /// Fotele nie zachodzą na rząd za nimi.
    #[test]
    fn rows_do_not_overlap() {
        let t = triple();
        let (lo, hi) = t.iter().flat_map(|(q, _)| &q.pos).fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.x), b.max(p.x)));
        let gap = ROWS.windows(2).map(|w| w[1] - w[0]).fold(9f32, f32::min);
        assert!(hi - lo < gap + 0.02, "fotel {} m, odstęp {gap}", hi - lo);
    }
}
