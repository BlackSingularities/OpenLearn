//! Silnik CFM56-5B (A320ceo) – budowany z równań, w układzie własnym: początek na osi w płaszczyźnie wlotu,
//! x – wzdłuż osi do tyłu, promień w metrach, kąt od góry ku stronie zewnętrznej. Na samolot trafia przesunięty
//! do miejsca zawieszenia (lewy silnik); prawy ma odbitą gondolę, ale ten sam silnik w środku – wirniki kręcą się
//! w tę samą stronę, a osprzęt (zbiornik oleju po lewej, komputer po prawej) nie jest odbity.
//!
//! Dane: wentylator 1,735 m (68,3 cala), 36 łopat z półką, sprężarka niskiego ciśnienia (booster) 4 stopnie,
//! wysokiego ciśnienia 9 stopni, pierścieniowa komora spalania, turbina wysokiego ciśnienia 1 stopień, niskiego
//! 4 stopnie; dwa wały: N1 (100% = 5000 obr./min) i N2 (100% = 14 460 obr./min). Stosunek obejścia ok. 6:1.
//!
//! Proporcje gondoli i dyszy zmierzone na bocznych zdjęciach A320 z CFM56-5, rozkład stopni – z publicznego rysunku
//! przekroju silnika. Odwracacz ciągu ma czworo obrotowych drzwi z łukowatą tylną krawędzią, każde z własnym
//! siłownikiem. Osłony wentylatora otwierają się na zawiasach przy pylonie; pod nimi jest osprzęt. Wymiary drobnych
//! części i przebieg przewodów – przybliżone.

use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec3};

use super::a320::{hinge, node, Part, PlaneState};
use super::a320_apu::sweep;
use crate::geom::{lin, refine, smooth, Finish, Mat, MeshBuilder, Piece, F_FLAME, F_SKIN};

/// Węzły: wirnik N1 (lewy, prawy = +1), wirnik N2, drzwi odwracacza (lewy silnik 44–47, prawy 48–51).
pub const N1: u32 = 40;
pub const N2: u32 = 42;
pub const REV: u32 = 44;
pub const DOORS: usize = 4;
/// Osłony wentylatora: lewy silnik (zewnętrzna, wewnętrzna), prawy tak samo; potem ich podpórki.
pub const N_COWL: u32 = 470;
const N_STAY: u32 = 474;
/// Siłowniki drzwi odwracacza: cylindry (lewy silnik 4, prawy 4) i tłoczyska.
const N_ACT: u32 = 478;
const N_ROD: u32 = 486;
/// Cały kadłub rdzenia z osprzętem (lewy silnik, prawy) – widoczny tylko przy `PlaneState::dress`.
const N_DRESS: u32 = 494;
/// Przekrój: środek wycinanego odcinka (od wlotu) i jego połowa długości.
pub const CUT_X: f32 = 2.15;
pub const CUT_HALF: f32 = 2.25;
/// Krawędzie wycinka (jak w `scene.wgsl`), minimalnie poza nim.
const CUT_DEG: [f32; 2] = [344.7, 135.3];
pub const N1_RPM: f32 = 5000.0;
pub const N2_RPM: f32 = 14460.0;

/* ------------------------------------------------------------------ obrysy (x, promień) */

type Line = [(f32, f32)];

const OUTER: [(f32, f32); 14] = [(0.0, 0.90), (0.012, 0.935), (0.04, 0.968), (0.12, 1.025), (0.3, 1.087), (0.6, 1.130), (1.0, 1.150), (1.6, 1.146), (2.08, 1.122), (2.4, 1.088), (2.7, 1.043), (3.0, 0.978), (3.28, 0.900), (3.7, 0.900)];
const INLET: [(f32, f32); 7] = [(0.0, 0.90), (0.012, 0.878), (0.05, 0.860), (0.17, 0.845), (0.45, 0.850), (0.80, 0.864), (1.0, 0.868)];
/// Zewnętrzna ściana kanału obejścia (wnętrze gondoli za wentylatorem).
const DUCT: [(f32, f32); 7] = [(1.0, 0.868), (1.5, 0.873), (2.08, 0.885), (2.57, 0.900), (2.9, 0.900), (3.28, 0.885), (3.7, 0.885)];
/// Osłona rdzenia (wewnętrzna ściana kanału obejścia).
const CORE_COWL: [(f32, f32); 9] = [(1.235, 0.468), (1.27, 0.495), (1.45, 0.530), (1.9, 0.550), (2.3, 0.600), (2.7, 0.652), (3.0, 0.655), (3.3, 0.630), (3.56, 0.590)];
/// Dysza rdzenia z zewnątrz.
const NOZZLE: [(f32, f32); 5] = [(3.50, 0.585), (3.62, 0.572), (4.0, 0.528), (4.5, 0.452), (4.82, 0.400)];
/// Kadłub rdzenia: zewnętrzna granica kanału rdzenia (sprężarki, komora, turbiny, dysza).
const CASE: [(f32, f32); 17] = [(1.235, 0.468), (1.40, 0.468), (1.70, 0.442), (1.88, 0.378), (2.02, 0.338), (2.30, 0.308), (2.58, 0.286), (2.63, 0.300), (2.68, 0.392), (2.90, 0.398), (2.97, 0.362), (3.06, 0.366), (3.12, 0.425), (3.32, 0.545), (3.53, 0.555), (4.0, 0.505), (4.82, 0.388)];
/// Bęben: wewnętrzna granica kanału rdzenia.
const DRUM: [(f32, f32); 14] = [(1.20, 0.335), (1.40, 0.352), (1.70, 0.335), (1.88, 0.262), (2.02, 0.212), (2.30, 0.245), (2.58, 0.256), (2.63, 0.250), (2.68, 0.215), (2.90, 0.220), (2.97, 0.292), (3.10, 0.318), (3.32, 0.338), (3.53, 0.330)];
const PLUG: [(f32, f32); 5] = [(3.53, 0.33), (3.80, 0.275), (4.10, 0.165), (4.32, 0.075), (4.36, 0.055)];
const SPINNER: [(f32, f32); 7] = [(0.60, 0.0), (0.612, 0.028), (0.70, 0.112), (0.80, 0.187), (0.92, 0.257), (1.02, 0.300), (1.20, 0.335)];
/// Do tego promienia kołpak jest czarny (stożek z gumy), dalej metalowy.
const TIP_X: f32 = 0.775;

/// Warga wlotu z polerowanego metalu, styk wlotu z osłonami wentylatora, koniec osłon.
const LIP: (f32, f32) = (0.17, 0.25);
const COWL_X: (f32, f32) = (0.71, 2.06);
/// Kąty osłony wentylatora: zawias przy pylonie i zamki na dole.
const COWL_A: (f32, f32) = (15.0, 180.0);
const COWL_OPEN: f32 = 52.0;
/// Tylna krawędź gondoli; przy pylonie ciągnie się dalej jako osłona nad dyszą.
const TE: f32 = 3.28;
const FAN_X: f32 = 1.10;
const TIP_R: f32 = 0.862;

/// Drzwi odwracacza: środki (kąt od góry, ku stronie zewnętrznej), połowa szerokości; przód, tył przy belkach
/// i tył pośrodku; oś obrotu (x, odległość od osi silnika) i pełne wychylenie.
const DOOR_AT: [f32; DOORS] = [53.0, 127.0, 233.0, 307.0];
const DOOR_HALF: f32 = 31.0;
const DOOR_XF: f32 = 2.08;
const DOOR_XS: f32 = 2.57;
const DOOR_XB: f32 = 2.80;
const DOOR_PIVOT: (f32, f32) = (2.57, 0.776);
const DOOR_OPEN: f32 = 50.0;
/// Siłownik drzwi: zaczep na ramie i na drzwiach (x, odległość od osi).
const ACT_A: (f32, f32) = (2.11, 0.965);
const ACT_B: (f32, f32) = (2.42, 0.955);

/// Wartość z tablicy bez załamań (splajn monotoniczny) – gondola nie ma widocznych kantów między punktami.
fn curve(t: &Line, x: f32) -> f32 {
    let n = t.len();
    let i = t.partition_point(|p| p.0 < x).clamp(1, n - 1) - 1;
    let slope = |k: usize| (t[k + 1].1 - t[k].1) / (t[k + 1].0 - t[k].0);
    let tan = |k: usize| {
        if k == 0 {
            return slope(0);
        }
        if k == n - 1 {
            return slope(n - 2);
        }
        let (a, b) = (slope(k - 1), slope(k));
        if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) }
    };
    let h = t[i + 1].0 - t[i].0;
    let u = ((x - t[i].0) / h).clamp(0.0, 1.0);
    let (u2, u3) = (u * u, u * u * u);
    (2.0 * u3 - 3.0 * u2 + 1.0) * t[i].1 + (u3 - 2.0 * u2 + u) * h * tan(i) + (3.0 * u2 - 2.0 * u3) * t[i + 1].1 + (u3 - u2) * h * tan(i + 1)
}

/// Numer drzwi odwracacza pod kątem `deg` i położenie w poprzek drzwi (−1…1).
fn door_of(deg: f32) -> Option<(usize, f32)> {
    DOOR_AT.iter().enumerate().find_map(|(k, &c)| {
        let d = (deg - c + 540.0).rem_euclid(360.0) - 180.0;
        (d.abs() < DOOR_HALF).then_some((k, d / DOOR_HALF))
    })
}
/// Tylna krawędź drzwi: wygięta do tyłu pośrodku, przy belkach cofnięta do zawiasu.
fn door_aft(deg: f32) -> f32 {
    door_of(deg).map_or(DOOR_XS, |(_, t)| DOOR_XS + (DOOR_XB - DOOR_XS) * (1.0 - t.powi(4)))
}
/// Tylna krawędź gondoli pod kątem `deg`.
fn trailing(deg: f32) -> f32 {
    let d = (deg + 180.0).rem_euclid(360.0) - 180.0;
    TE + 0.38 * (1.0 - smooth(9.0, 24.0, d.abs()))
}

/// Punkt: x, promień, kąt od góry (rad) – y w górę, z ku stronie zewnętrznej lewego silnika.
fn rp(x: f32, r: f32, a: f32) -> Vec3 {
    Vec3::new(x, r * a.cos(), r * a.sin())
}
pub fn rd(x: f32, r: f32, deg: f32) -> Vec3 {
    rp(x, r, deg.to_radians())
}

/* ------------------------------------------------------------------ materiały */

const NACELLE: Mat = Mat::new(0xf2f3f5, 0.55);
const POLISHED: Mat = Mat::metal(0xc6c9cd, 0.72);
const LINER: Mat = Mat::new(0x8f9398, 0.3).finish(Finish::AcousticLiner);
const CREAM: Mat = Mat::new(0xc9c4ae, 0.35);
const DUCT_MAT: Mat = Mat::new(0xa4a8ad, 0.35);
const COWL_MAT: Mat = Mat::metal(0xa3a6a8, 0.45);
const NOZZLE_MAT: Mat = Mat::metal(0x7a6d61, 0.55);
const CASE_MAT: Mat = Mat::metal(0x70757b, 0.45);
const DRUM_MAT: Mat = Mat::metal(0x7d8288, 0.5);
const FAN_MAT: Mat = Mat::metal(0x8e9094, 0.62).finish(Finish::Brushed);
const SPIN_METAL: Mat = Mat::metal(0xa2a5a6, 0.6);
const SPIN_BLACK: Mat = Mat::new(0x16181b, 0.45);
const WHITE: Mat = Mat::new(0xf4f4f2, 0.4);
const COLD: Mat = Mat::metal(0xbcc0c4, 0.6);
const STATOR: Mat = Mat::metal(0x92979d, 0.45);
const HOT: Mat = Mat::metal(0x9b8574, 0.5);
const EXHAUST: Mat = Mat::metal(0x6b645d, 0.45);
/// Wał N1 (niebieskawy) i N2 (miedziany) – łatwe do odróżnienia w przekroju.
const SHAFT_N1: Mat = Mat::metal(0x5b8fd6, 0.6);
const SHAFT_N2: Mat = Mat::metal(0xd98a4a, 0.6);
const FLAME: Mat = Mat { rgb: [255, 150, 60], gloss: 0.0, flags: F_FLAME };
/// Szczeliny między blachami, nity, czerwone obrzeża drzwi odwracacza i napisy.
const SEAM: Mat = Mat::new(0x565a5f, 0.2);
const RIVET: Mat = Mat::new(0x7b7f84, 0.3);
const RED: Mat = Mat::new(0xb63a2c, 0.4);
const DARK: Mat = Mat::new(0x202327, 0.3);
const FRAME: Mat = Mat::metal(0x8b9095, 0.4);
const PRIMER: Mat = Mat::new(0x9ba468, 0.35);
const CORE_FILL: Mat = Mat::new(0xc7b88f, 0.25);
/// Osprzęt pod osłonami wentylatora.
const FAN_CASE: Mat = Mat::metal(0x767b80, 0.45);
const TANK: Mat = Mat::metal(0x7d7f79, 0.4);
const GEARBOX: Mat = Mat::metal(0x9da19c, 0.45);
const STEEL: Mat = Mat::metal(0xb8bbbe, 0.6);
const CHROME: Mat = Mat::metal(0xdcdfe2, 0.85);
const HOSE: Mat = Mat::new(0x7a3b30, 0.35);
const WIRE: Mat = Mat::new(0x24272b, 0.3);
const ECU: Mat = Mat::new(0x6d7680, 0.35);
/// Układ zapłonowy i wiązka EGT, klapki upustowe, wziernik oleju, zawieszenie silnika.
const IGN: Mat = Mat::metal(0xb08a4e, 0.45);
const HATCH: Mat = Mat::metal(0x9fb0bd, 0.5);
const AMBER_GLASS: Mat = Mat::new(0xd9982e, 0.7);
const THRUST: Mat = Mat::metal(0x5f6f5a, 0.45);

/* ------------------------------------------------------------------ zbieranie kawałków */

/// Kto porusza kawałkiem.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Mover {
    Fixed,
    N1,
    N2,
    Door(usize),
    /// Osłona wentylatora: 0 – zewnętrzna, 1 – wewnętrzna; podpórka osłony.
    Cowl(usize),
    Stay(usize),
    Act(usize),
    Rod(usize),
    Dress,
}

/// Kawałek silnika: siatka, materiał, napęd, czy znika w przekroju i czy w prawym silniku jest odbity.
struct Bit {
    p: Piece,
    mat: Mat,
    mv: Mover,
    skin: bool,
    mirror: bool,
}

struct Kit {
    v: Vec<Bit>,
    mv: Mover,
    skin: bool,
    mirror: bool,
}

impl Kit {
    fn on(&mut self, mv: Mover, skin: bool, mirror: bool) -> &mut Self {
        (self.mv, self.skin, self.mirror) = (mv, skin, mirror);
        self
    }
    fn add(&mut self, p: Piece, mat: Mat) {
        self.v.push(Bit { p, mat, mv: self.mv, skin: self.skin, mirror: self.mirror });
    }
    fn rev(&mut self, prof: &Line, mat: Mat) {
        self.add(Piece::revolve(prof, 72, Vec3::ZERO), mat);
    }
    fn tube(&mut self, a: Vec3, b: Vec3, r: f32, mat: Mat) {
        self.add(Piece::tube(a, b, r, if r < 0.012 { 8 } else { 20 }), mat);
    }
    fn pipe(&mut self, pts: &[Vec3], r: f32, mat: Mat) {
        self.add(sweep(pts, r), mat);
    }
    /// Prostopadłościan ustawiony stycznie do obwodu: środek (x, promień, kąt), połowy (wzdłuż, po promieniu, w poprzek).
    fn block(&mut self, (x, r, deg): (f32, f32, f32), h: Vec3, mat: Mat) {
        let a = deg.to_radians();
        let (er, et) = (Vec3::new(0.0, a.cos(), a.sin()), Vec3::new(0.0, -a.sin(), a.cos()));
        for p in Piece::cuboid(Vec3::ZERO, h) {
            self.add(p.transformed(|q| rp(x, r, a) + Vec3::X * q.x + er * q.y + et * q.z), mat);
        }
    }
    /// Pasek na poszyciu gondoli wzdłuż linii (x, kąt).
    fn strip(&mut self, line: &[(f32, f32)], w: f32, off: f32, mat: Mat) {
        let n = line.len();
        let at = |i: usize| rd(line[i].0, curve(&OUTER, line[i].0) + off, line[i].1);
        let mut pos = Vec::new();
        for i in 0..n {
            let a = line[i].1.to_radians();
            let d = at((i + 1).min(n - 1)) - at(i.saturating_sub(1));
            let side = Vec3::new(0.0, a.cos(), a.sin()).cross(d).normalize_or(Vec3::X) * (w * 0.5);
            pos.extend([at(i) + side, at(i) - side]);
        }
        let idx = (0..n as u32 - 1).flat_map(|i| [2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 2, 2 * i + 1, 2 * i + 3]).collect();
        self.add(Piece { pos, idx, cols: None }, mat);
    }
    /// Szczelina dookoła (między kątami) i wzdłuż osi.
    fn hoop(&mut self, x: f32, (a, b): (f32, f32), w: f32, mat: Mat) {
        let n = ((b - a).abs() / 3.0).ceil().max(2.0) as usize;
        self.strip(&lin(a, b, n).into_iter().map(|d| (x, d)).collect::<Vec<_>>(), w, 0.002, mat);
    }
    fn axial(&mut self, deg: f32, (a, b): (f32, f32), w: f32, mat: Mat) {
        self.strip(&lin(a, b, 10).into_iter().map(|x| (x, deg)).collect::<Vec<_>>(), w, 0.002, mat);
    }
    /// Obrys klapki na poszyciu: środek (x, kąt), połowa długości i połowa kąta.
    fn hatch(&mut self, (x, d): (f32, f32), (hx, hd): (f32, f32)) {
        self.hoop(x - hx, (d - hd, d + hd), 0.005, SEAM);
        self.hoop(x + hx, (d - hd, d + hd), 0.005, SEAM);
        self.axial(d - hd, (x - hx, x + hx), 0.005, SEAM);
        self.axial(d + hd, (x - hx, x + hx), 0.005, SEAM);
    }
    /// Rząd nitów dookoła.
    fn rivets(&mut self, x: f32, prof: &Line, off: f32, n: usize) {
        let mut out = Piece::default();
        for k in 0..n {
            let a = k as f32 / n as f32 * TAU;
            let c = rp(x, curve(prof, x) + off, a);
            let t = Vec3::new(0.0, -a.sin(), a.cos()) * 0.0045;
            let base = out.pos.len() as u32;
            out.pos.extend([c - t, c + Vec3::X * 0.0045, c + t, c - Vec3::X * 0.0045]);
            out.idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
        self.add(out, RIVET);
    }
    /// Ścianka na krawędzi wycinka: między dwoma obrysami, `x` od–do.
    fn wall(&mut self, deg: f32, (a, b): (f32, f32), lo: impl Fn(f32) -> f32, hi: impl Fn(f32) -> f32, mat: Mat) {
        let n = ((b - a) / 0.05).ceil() as usize;
        self.add(Piece::grid(&lin(a, b, n), &[0.0, 1.0], |x, t| rd(x, lo(x) + (hi(x) - lo(x)) * t, deg), None), mat);
    }
}

/// Kąty siatki gondoli: trafiają w krawędzie drzwi, belek i osłon.
fn degs() -> Vec<f32> {
    let mut v = vec![0.0, COWL_A.0, COWL_A.1, 180.0, 360.0 - COWL_A.1, 360.0 - COWL_A.0, 360.0];
    for c in DOOR_AT {
        v.extend([c - DOOR_HALF, c + DOOR_HALF]);
    }
    refine(&v, 2.5)
}

/// Poszycie za osłonami (z oknami drzwi) po obrysie `t`: siatka wygięta tak, że krawędzie okien leżą na jej liniach.
fn aft_shell(t: &'static Line, x0: f32) -> Piece {
    // u: 0–1 przed drzwiami, 1–2 okno, 2–3 za drzwiami
    let us = [lin(0.0, 1.0, 8), lin(1.0, 2.0, 12)[1..].to_vec(), lin(2.0, 3.0, 12)[1..].to_vec()].concat();
    let x_of = |u: f32, d: f32| {
        if u <= 1.0 {
            x0 + (DOOR_XF - x0) * u
        } else if u <= 2.0 {
            DOOR_XF + (door_aft(d) - DOOR_XF) * (u - 1.0)
        } else {
            door_aft(d) + (trailing(d) - door_aft(d)) * (u - 2.0)
        }
    };
    let skip = |u: f32, d: f32| u > 1.0 && u < 2.0 && door_of(d).is_some();
    Piece::grid(&us, &degs(), |u, d| rd(x_of(u, d), curve(t, x_of(u, d)), d), Some(&skip))
}

/// Powierzchnia obrotowa z wygładzonego obrysu między `a` i `b`.
fn turned(t: &Line, a: f32, b: f32, step: f32) -> Piece {
    let mut xs: Vec<f32> = t.iter().map(|p| p.0).filter(|&x| x > a && x < b).collect();
    xs.extend([a, b]);
    let prof: Vec<(f32, f32)> = refine(&xs, step).into_iter().map(|x| (x, curve(t, x))).collect();
    Piece::revolve(&prof, 144, Vec3::ZERO)
}

/* ------------------------------------------------------------------ gondola */

fn nacelle(o: &mut Kit) {
    use Mover::*;
    let ds = degs();
    o.on(Fixed, true, true);
    // wlot: metalowa warga, dalej poszycie i wykładzina tłumiąca hałas, przed wentylatorem jasny pierścień
    o.add(turned(&OUTER, 0.0, LIP.1, 0.02), POLISHED);
    o.add(turned(&INLET, 0.0, LIP.0, 0.015), POLISHED);
    o.add(turned(&OUTER, LIP.1, COWL_X.0, 0.05), NACELLE);
    o.add(turned(&INLET, LIP.0, 0.88, 0.06), LINER);
    o.add(turned(&INLET, 0.88, 1.0, 0.03), CREAM);
    o.add(turned(&DUCT, 1.0, 1.30, 0.05), CREAM);
    o.add(turned(&DUCT, 1.30, COWL_X.1, 0.08), DUCT_MAT);
    o.rivets(LIP.1 + 0.018, &OUTER, 0.0015, 200);
    o.rivets(LIP.1 - 0.018, &OUTER, 0.0015, 200);
    o.rivets(LIP.0 + 0.018, &INLET, -0.0015, 180);
    // trzy łączenia wykładziny wlotu
    for d in [90.0, 210.0, 330.0] {
        let p = Piece::grid(&lin(LIP.0, 0.88, 10), &[-0.35, 0.35], |x, t| rd(x, curve(&INLET, x) - 0.002, d + t), None);
        o.add(p, SEAM);
    }
    o.hoop(LIP.1, (0.0, 360.0), 0.004, SEAM);
    // pasek poszycia pod pylonem, między osłonami wentylatora
    let fixed = |_: f32, d: f32| {
        let q = if d > 180.0 { 360.0 - d } else { d };
        q > COWL_A.0 && q < COWL_A.1
    };
    o.add(Piece::grid(&lin(COWL_X.0, COWL_X.1, 20), &ds, |x, d| rd(x, curve(&OUTER, x), d), Some(&fixed)), NACELLE);
    // tylna część z oknami drzwi i ściana kanału
    o.add(aft_shell(&OUTER, COWL_X.1), NACELLE);
    o.add(aft_shell(&DUCT, COWL_X.1), DUCT_MAT);
    o.add(Piece::grid(&ds, &[0.0, 1.0], |d, t| { let x = trailing(d); rd(x, curve(&DUCT, x) + (curve(&OUTER, x) - curve(&DUCT, x)) * t, d) }, None), FRAME);
    // wręgi zamykające przestrzeń pod osłonami
    for (x, m) in [(COWL_X.0 - 0.015, PRIMER), (COWL_X.1 + 0.004, PRIMER)] {
        let r0 = if x < 1.0 { curve(&INLET, x) } else { curve(&DUCT, x) };
        o.add(Piece::revolve(&[(x, r0), (x, curve(&OUTER, x) - 0.004)], 96, Vec3::ZERO), m);
    }
    // ściany okien: przód (rama z zaokrągleniem), boki belek i tył
    for &c in &DOOR_AT {
        let vs = lin(c - DOOR_HALF, c + DOOR_HALF, 24);
        let t5 = lin(0.0, 1.0, 5);
        o.add(Piece::grid(&vs, &t5, |d, t| {
            let (a, b) = (curve(&DUCT, DOOR_XF), curve(&OUTER, DOOR_XF));
            rd(DOOR_XF - 0.05 * (1.0 - (1.0 - t).powi(2)).sqrt() * (1.0 - t).sqrt(), a + (b - a) * t, d)
        }, None), FRAME);
        o.add(Piece::grid(&vs, &[0.0, 1.0], |d, t| { let x = door_aft(d.clamp(c - DOOR_HALF + 0.01, c + DOOR_HALF - 0.01)); rd(x, curve(&DUCT, x) + (curve(&OUTER, x) - curve(&DUCT, x)) * t, d) }, None), FRAME);
        for d in [c - DOOR_HALF, c + DOOR_HALF] {
            o.add(Piece::grid(&lin(DOOR_XF, DOOR_XS, 8), &[0.0, 1.0], |x, t| rd(x, curve(&DUCT, x) + (curve(&OUTER, x) - curve(&DUCT, x)) * t, d), None), FRAME);
            // okucie zawiasu drzwi na belce
            let s = if d < c { -1.0 } else { 1.0 };
            o.block((DOOR_XS - 0.02, 0.985, d + s * 1.2), Vec3::new(0.055, 0.05, 0.018), STEEL);
        }
        // zamek: hak na ramie obok siłownika
        o.block((DOOR_XF + 0.012, 1.055, c + 9.0), Vec3::new(0.02, 0.028, 0.03), DARK);
        o.tube(rd(DOOR_XF, 1.055, c + 9.0), rd(DOOR_XF + 0.055, 1.055, c + 9.0), 0.011, STEEL);
    }
    // linie poszycia: styk wlotu, osłon wentylatora i części z odwracaczem, belki między drzwiami
    o.hoop(COWL_X.0, (0.0, 360.0), 0.007, SEAM);
    o.hoop(COWL_X.1, (0.0, 360.0), 0.007, SEAM);
    for d in [90.0, 270.0] {
        o.axial(d, (COWL_X.1, DOOR_XF + 0.01), 0.005, SEAM);
        o.hatch((DOOR_XS + 0.10, d), (0.055, 3.4));
    }
    o.axial(180.0, (COWL_X.1, TE), 0.007, SEAM);
    // wlot: wylot powietrza odladzającego wargę i klapka nadciśnienia
    for d in [118.0, 242.0] {
        o.strip(&lin(0.42, 0.56, 6).into_iter().map(|x| (x, d)).collect::<Vec<_>>(), 0.07, 0.002, DARK);
        o.hatch((0.49, d), (0.10, 3.4));
        let e: Vec<(f32, f32)> = lin(-1.0, 1.0, 10).into_iter().map(|t| (0.47 + 0.05 * t, d + 9.0)).collect();
        o.strip(&e, 0.05, 0.002, DARK);
    }
    // maszt odwadniający na spodzie
    let foot = curve(&OUTER, 1.62);
    o.add(Piece::loft(&[0.0f32, 1.0].map(|t| (0..16).map(|k| {
        let a = k as f32 / 16.0 * TAU;
        Vec3::new(1.62 + 0.10 * t + (0.085 - 0.03 * t) * a.cos(), -foot + 0.02 - 0.13 * t, 0.016 * a.sin())
    }).collect::<Vec<_>>()), true), FRAME);
    o.tube(rd(1.62, 1.0, 180.0), rd(1.62, foot - 0.01, 180.0), 0.022, STEEL);
    o.tube(rd(1.58, 1.0, 180.0), rd(1.60, foot - 0.01, 180.0), 0.010, HOSE);
    // przegrody kanału obejścia: na górze (pylon) i na dole
    for (d, w) in [(0.0f32, 0.10f32), (180.0, 0.055)] {
        let s = if d == 0.0 { 1.0 } else { -1.0 };
        let xe = if d == 0.0 { 3.5 } else { 3.30 };
        o.add(Piece::grid(&lin(0.0, 1.0, 24), &[0.0, 1.0], |t, h| {
            // obieg profilu: nosek z przodu, tył zwężony
            let a = t * TAU;
            let x = 1.95 + (xe - 1.95) * 0.5 * (1.0 - a.cos());
            let k = (x - 1.95) / (xe - 1.95);
            let y = w * (4.0 * k).min(1.0).sqrt() * (1.0 - 0.75 * smooth(0.6, 1.0, k)) * a.sin().signum();
            let (r0, r1) = (curve(&CORE_COWL, x) - 0.02, curve(&DUCT, x) + 0.01);
            Vec3::new(x, s * (r0 + (r1 - r0) * h), y)
        }, None), DUCT_MAT);
    }
    cowls(o);
    doors(o);
    // przekrój: grubość ścianek na krawędziach wycinka
    o.on(Fixed, false, true);
    for d in CUT_DEG {
        o.wall(d, (0.03, COWL_X.0), |x| curve(&OUTER, x) - 0.022, |x| curve(&OUTER, x), CORE_FILL);
        o.wall(d, (0.03, 1.0), |x| curve(&INLET, x), |x| curve(&INLET, x) + 0.032, CORE_FILL);
        o.wall(d, (1.0, COWL_X.1), |x| curve(&DUCT, x), |x| curve(&DUCT, x) + 0.032, CORE_FILL);
        let from = if door_of(d).is_some() { door_aft(d) } else { COWL_X.1 };
        o.wall(d, (from, trailing(d)), |x| curve(&DUCT, x), |x| curve(&OUTER, x), CORE_FILL);
        o.wall(d, (1.30, 3.55), |x| curve(&CORE_COWL, x) - 0.02, |x| curve(&CORE_COWL, x), CORE_FILL);
    }
}

/// Osłony wentylatora na zawiasach przy pylonie; w środku wręgi i zielony podkład.
fn cowls(o: &mut Kit) {
    for side in 0..2 {
        let sg = |d: f32| if side == 0 { d } else { 360.0 - d };
        o.on(Mover::Cowl(side), true, true);
        let vs = lin(COWL_A.0 + 0.15, COWL_A.1 - 0.15, 64);
        let xs = lin(COWL_X.0 + 0.003, COWL_X.1 - 0.003, 20);
        o.add(Piece::grid(&xs, &vs, |x, d| rd(x, curve(&OUTER, x), sg(d)), None), NACELLE);
        o.add(Piece::grid(&xs, &vs, |x, d| rd(x, curve(&OUTER, x) - 0.022, sg(d)), None), PRIMER);
        for x in [xs[0], xs[20]] {
            o.add(Piece::grid(&vs, &[0.0, 0.022], |d, t| rd(x, curve(&OUTER, x) - t, sg(d)), None), FRAME);
        }
        for d in [vs[0], vs[64]] {
            o.add(Piece::grid(&xs, &[0.0, 0.022], |x, t| rd(x, curve(&OUTER, x) - t, sg(d)), None), FRAME);
        }
        // usztywnienia od środka
        for x in [0.95, 1.38, 1.80] {
            o.add(Piece::grid(&vs, &[0.0, 0.5, 1.0], |d, t| rd(x + 0.05 * (t - 0.5), curve(&OUTER, x) - 0.022 - 0.022 * (1.0 - (2.0 * t - 1.0).powi(2)), sg(d)), None), PRIMER);
        }
        // styk osłon na dole, zawiasy, zamki, klapka dostępu do oleju
        for x in [0.86, 1.38, 1.92] {
            o.block((x, curve(&OUTER, x) - 0.03, sg(COWL_A.0 + 1.5)), Vec3::new(0.035, 0.02, 0.03), STEEL);
        }
        if side == 0 {
            o.axial(179.8, (COWL_X.0, COWL_X.1), 0.007, SEAM);
            for x in [0.86, 1.18, 1.52, 1.88] {
                o.block((x, curve(&OUTER, x) - 0.004, 177.0), Vec3::new(0.022, 0.006, 0.055), STEEL);
            }
        }
        o.hatch((1.72, sg(97.0)), (0.13, 7.0));
        o.hatch((1.20, sg(140.0)), (0.09, 5.0));
        // kratka wentylacji
        for k in 0..3 {
            let x = 1.62 + 0.04 * k as f32;
            o.hoop(x, (sg(149.0), sg(153.5)), 0.022, DARK);
        }
        // czerwona linia strefy zasysania z zakazem wstępu
        o.strip(&lin(72.0, 118.0, 20).into_iter().map(|d| (1.45, sg(d))).collect::<Vec<_>>(), 0.030, 0.003, RED);
        let r = curve(&OUTER, 1.33);
        let ring: Vec<(f32, f32)> = (0..=28).map(|k| { let a = k as f32 / 28.0 * TAU; (1.33 + 0.05 * a.cos(), sg(76.0 + (0.05 * a.sin() / r).to_degrees())) }).collect();
        o.strip(&ring, 0.013, 0.003, RED);
        o.strip(&[(1.298, sg(76.0 - 1.7)), (1.362, sg(76.0 + 1.7))], 0.012, 0.003, RED);
        // podpórki otwartej osłony (jednostkowe, rozciągane w `pose`)
        o.on(Mover::Stay(side), true, true);
        for x in [0.92, 1.86] {
            o.tube(Vec3::new(x, 0.0, 0.0), Vec3::new(x, 0.62, 0.0), 0.016, STEEL);
            o.tube(Vec3::new(x, 0.55, 0.0), Vec3::new(x, 1.0, 0.0), 0.010, CHROME);
        }
    }
}

/// Czworo drzwi odwracacza z siłownikami.
fn doors(o: &mut Kit) {
    for (k, &c) in DOOR_AT.iter().enumerate() {
        o.on(Mover::Door(k), true, true);
        let g = 0.35;
        let vs = lin(c - DOOR_HALF + g, c + DOOR_HALF - g, 28);
        let ss = lin(0.0, 1.0, 14);
        let x_of = |s: f32, d: f32| DOOR_XF + 0.006 + (door_aft(d) - 0.006 - DOOR_XF - 0.006) * s;
        let out = |s: f32, d: f32| rd(x_of(s, d), curve(&OUTER, x_of(s, d)), d);
        let inn = |s: f32, d: f32| rd(x_of(s, d), curve(&DUCT, x_of(s, d)), d);
        o.add(Piece::grid(&ss, &vs, out, None), NACELLE);
        // spód: szara wykładzina kanału, z przodu i po bokach czerwony pas (widać go po otwarciu)
        let band = |s: f32, d: f32| s < 0.14 || (d - c).abs() > DOOR_HALF - 4.5;
        o.add(Piece::grid(&ss, &vs, inn, Some(&band)), DUCT_MAT);
        o.add(Piece::grid(&ss, &vs, inn, Some(&|s, d| !band(s, d))), RED);
        let t2 = [0.0, 1.0];
        for d in [vs[0], vs[28]] {
            o.add(Piece::grid(&ss, &t2, |s, t| inn(s, d).lerp(out(s, d), t), None), RED);
        }
        o.add(Piece::grid(&vs, &t2, |d, t| inn(0.0, d).lerp(out(0.0, d), t), None), RED);
        o.add(Piece::grid(&vs, &t2, |d, t| inn(1.0, d).lerp(out(1.0, d), t), None), FRAME);
        // linie szczelin dookoła drzwi
        o.hoop(DOOR_XF + 0.003, (vs[0], vs[28]), 0.007, SEAM);
        o.strip(&vs.iter().map(|&d| (door_aft(d) - 0.004, d)).collect::<Vec<_>>(), 0.007, 0.002, SEAM);
        for d in [vs[0], vs[28]] {
            o.axial(d, (DOOR_XF, DOOR_XS), 0.007, SEAM);
        }
        // ucho siłownika i gniazdo zamka od spodu
        o.block((ACT_B.0, curve(&DUCT, ACT_B.0) - 0.004, c), Vec3::new(0.05, 0.012, 0.035), STEEL);
        o.block((DOOR_XF + 0.05, curve(&DUCT, 2.13) - 0.004, c + 9.0), Vec3::new(0.03, 0.010, 0.028), DARK);
        // drzwi rozcięte w przekroju
        if door_of(CUT_DEG[1]).is_some_and(|(i, _)| i == k) {
            o.skin = false;
            let d = CUT_DEG[1];
            o.wall(d, (DOOR_XF + 0.006, door_aft(d) - 0.006), |x| curve(&DUCT, x), |x| curve(&OUTER, x), CORE_FILL);
            o.skin = true;
        }
        // siłownik: cylinder zawieszony na ramie, wysuwane tłoczysko
        let (a, b) = act_ends(k, 0.0);
        let u = (b - a).normalize();
        o.on(Mover::Act(k), true, true);
        o.tube(a, a + u * 0.23, 0.026, STEEL);
        o.tube(a + u * 0.20, a + u * 0.245, 0.032, DARK);
        o.tube(a - u * 0.03, a + u * 0.02, 0.033, DARK);
        o.on(Mover::Rod(k), true, true);
        o.tube(a + u * 0.03, b, 0.013, CHROME);
        o.tube(b - u * 0.025, b + u * 0.02, 0.021, STEEL);
    }
}

/// Zaczepy siłownika drzwi `k` (na ramie i na drzwiach) przy otwarciu `rev`.
fn act_ends(k: usize, rev: f32) -> (Vec3, Vec3) {
    let d = DOOR_AT[k];
    (rd(ACT_A.0, ACT_A.1, d), door_mat(k, rev, Vec3::ZERO).transform_point3(rd(ACT_B.0, ACT_B.1, d)))
}

/// Obrót drzwi: tył wchodzi do kanału obejścia (zamyka go), przód wychyla się na zewnątrz.
fn door_mat(k: usize, rev: f32, c: Vec3) -> Mat4 {
    let a = DOOR_AT[k].to_radians();
    let p = c + rp(DOOR_PIVOT.0, DOOR_PIVOT.1, a);
    hinge(p, p + Vec3::new(0.0, -a.sin(), a.cos()), -rev.clamp(0.0, 1.0) * DOOR_OPEN.to_radians())
}

/// Obrót osłony wentylatora wokół zawiasu przy pylonie.
fn cowl_mat(side: usize, open: f32, c: Vec3) -> Mat4 {
    let s = if side == 0 { 1.0 } else { -1.0 };
    let p = c + rd(1.0, curve(&OUTER, 1.38), s * COWL_A.0);
    hinge(p, p + Vec3::X, -s * open.clamp(0.0, 1.0) * COWL_OPEN.to_radians())
}

/* ------------------------------------------------------------------ wnętrze */

/// Wieniec łopatek: `n` płaskich, skręconych łopatek w miejscu `x` od piasty `hub` do końca `tip`.
/// Kąt ustawienia (od osi) rośnie od `st.0` u nasady do `st.1` na końcu.
fn blades(x: f32, hub: f32, tip: f32, n: usize, chord: f32, st: (f32, f32)) -> Piece {
    let mut out = Piece::default();
    for k in 0..n {
        let phi = k as f32 / n as f32 * TAU;
        let b = Piece::grid(&[hub, 0.5 * (hub + tip), tip], &[-0.5, 0.0, 0.5], |r, u| {
            let beta = (st.0 + (st.1 - st.0) * (r - hub) / (tip - hub)).to_radians();
            // lekkie wygięcie profilu
            let bow = 0.10 * chord * (1.0 - 4.0 * u * u);
            let (ax, tg) = (u * chord * beta.cos() + bow * beta.sin(), u * chord * beta.sin() - bow * beta.cos());
            rp(x + ax, r, phi + tg / r)
        }, None);
        let base = out.pos.len() as u32;
        out.pos.extend(b.pos);
        out.idx.extend(b.idx.iter().map(|i| i + base));
    }
    out
}

/// Łopata wentylatora: szeroka, skręcona, z profilem o prawdziwej grubości.
fn fan() -> Piece {
    let rs = lin(0.0, 1.0, 12);
    let ws = lin(0.0, TAU, 14);
    let mut out = Piece::default();
    for k in 0..36 {
        let phi = k as f32 / 36.0 * TAU;
        let b = Piece::grid(&rs, &ws, |f, w| {
            let beta = (24.0 + 40.0 * f.powf(0.85)).to_radians();
            let chord = 0.165 + 0.085 * f;
            let u = 0.5 * w.cos();
            let thick = 0.5 * (0.020 - 0.013 * f) * w.sin();
            let off = 0.09 * chord * (1.0 - 0.7 * f) * (1.0 - 4.0 * u * u) + thick;
            let (ax, tg) = (u * chord * beta.cos() + off * beta.sin(), u * chord * beta.sin() - off * beta.cos());
            let root = curve(&SPINNER, FAN_X + ax) - 0.01;
            let r = root + (TIP_R - root) * f;
            rp(FAN_X + ax + 0.02 * f * f, r, phi + tg / r)
        }, None);
        let base = out.pos.len() as u32;
        out.pos.extend(b.pos);
        out.idx.extend(b.idx.iter().map(|i| i + base));
    }
    out
}

/// Tarcza wirnika między wałem a bębnem: cienka, z grubszą piastą i wieńcem.
fn disk(x: f32, r0: f32, r1: f32, w: f32) -> Piece {
    let d = r1 - r0;
    let p = [(w, r0), (w, r0 + 0.22 * d), (0.35 * w, r0 + 0.4 * d), (0.35 * w, r0 + 0.82 * d), (w, r0 + 0.92 * d), (w, r1)];
    let mut prof: Vec<(f32, f32)> = p.iter().map(|q| (x - q.0, q.1)).collect();
    prof.extend(p.iter().rev().map(|q| (x + q.0, q.1)));
    Piece::revolve(&prof, 48, Vec3::ZERO)
}

/// Stopnie: osie wirników sprężarek i turbin.
fn booster(i: usize) -> f32 {
    1.31 + 0.105 * i as f32
}
fn hpc(i: usize) -> f32 {
    2.055 + 0.058 * i as f32
}
const HPT: f32 = 3.025;
fn lpt(i: usize) -> f32 {
    3.135 + 0.06 * i as f32
}

fn core(o: &mut Kit) {
    use Mover::*;
    let hub = |x: f32| curve(&DRUM, x);
    let tip = |x: f32| curve(&CASE, x) - 0.005;
    // osłona rdzenia, dysza, kadłub i bęben
    o.on(Fixed, true, true);
    o.add(turned(&CORE_COWL, 1.235, 3.56, 0.05), COWL_MAT);
    o.add(turned(&NOZZLE, 3.50, 4.82, 0.08), NOZZLE_MAT);
    for (x, n) in [(3.60, 110), (3.95, 100), (4.30, 90), (4.62, 80)] {
        o.rivets(x, &NOZZLE, 0.0015, n);
    }
    o.add(turned(&CASE, 1.235, 4.82, 0.03), CASE_MAT);
    o.add(turned(&DRUM, 1.20, 3.53, 0.03), DRUM_MAT);
    o.on(Fixed, false, true);
    o.rev(&[(4.82, 0.386), (4.826, 0.393), (4.82, 0.402)], NOZZLE_MAT);
    o.add(turned(&PLUG, 3.53, 4.36, 0.04), EXHAUST);
    // rura odpowietrzenia wystająca ze środka dyszy
    o.rev(&[(4.30, 0.055), (4.98, 0.055), (4.98, 0.045), (4.55, 0.045), (4.55, 0.0)], NOZZLE_MAT);
    for d in CUT_DEG {
        o.wall(d, (1.25, 4.40), |x| curve(&CASE, x), |x| curve(&CASE, x) + 0.012, STEEL);
    }
    // kołpak: czarny czubek z białą spiralą, dalej metal z wieńcem śrub
    o.on(N1, false, false);
    o.add(turned(&SPINNER, 0.60, TIP_X, 0.012), SPIN_BLACK);
    o.add(turned(&SPINNER, TIP_X, 1.20, 0.03), SPIN_METAL);
    let x_at = |r: f32| (0..60).map(|i| 0.60 + 0.175 * i as f32 / 59.0).find(|&x| curve(&SPINNER, x) >= r).unwrap_or(TIP_X);
    o.add(Piece::grid(&lin(0.0, 1.0, 40), &[-1.0, 1.0], |t, s| {
        // przecinek: zwija się od brzegu do środka i zwęża na końcu
        let r = 0.034 + 0.078 * t + s * 0.017 * (1.0 - t).min(0.35).max(0.02) / 0.35;
        rp(x_at(r) - 0.003, r, 2.4 + 4.6 * t)
    }, None), WHITE);
    for k in 0..12 {
        let p = rp(TIP_X + 0.012, curve(&SPINNER, TIP_X + 0.012), k as f32 / 12.0 * TAU);
        o.add(Piece::cylinder(p, Vec3::new(-0.6, p.y, p.z), 0.006, 0.006, 8), DARK);
    }
    o.add(fan(), FAN_MAT);
    // półki łopat: razem tworzą pierścień w ok. 2/3 wysokości
    o.rev(&[(FAN_X - 0.022, 0.655), (FAN_X, 0.662), (FAN_X + 0.028, 0.655), (FAN_X, 0.650), (FAN_X - 0.022, 0.655)], FAN_MAT);
    // kierownice za wentylatorem i żebra ramy
    o.on(Fixed, true, false);
    o.add(blades(1.56, 0.530, 0.874, 70, 0.13, (-12.0, -8.0)), STATOR);
    o.add(blades(1.86, 0.545, 0.880, 12, 0.22, (0.0, 0.0)), FRAME);
    o.add(blades(1.84, hub(1.84) - 0.01, tip(1.84) + 0.01, 12, 0.10, (0.0, 0.0)), FRAME);
    o.add(blades(3.44, 0.325, 0.555, 12, 0.10, (0.0, 0.0)), HOT);
    let row = |o: &mut Kit, x: f32, n: usize, chord: f32, st: (f32, f32), m: Mat, mv: Mover| {
        o.on(mv, mv == Fixed, false).add(blades(x, hub(x), tip(x), n, chord, st), m);
    };
    // sprężarka niskiego ciśnienia (booster) – 4 stopnie na wale N1, z kierownicami
    for i in 0..4 {
        let x = booster(i);
        row(o, x, 60, 0.052, (42.0, 52.0), COLD, N1);
        row(o, x + 0.052, 70, 0.036, (-18.0, -14.0), STATOR, Fixed);
    }
    // sprężarka wysokiego ciśnienia – 9 stopni na wale N2, łopatki coraz krótsze
    for i in 0..9 {
        let x = hpc(i);
        row(o, x, 38 + 5 * i, 0.034 - 0.001 * i as f32, (44.0, 56.0), COLD, N2);
        row(o, x + 0.029, 50 + 5 * i, 0.021, (-20.0, -16.0), STATOR, Fixed);
    }
    // nastawne kierownice przed pierwszym stopniem sprężarki wysokiego ciśnienia
    row(o, 2.022, 36, 0.024, (-24.0, -12.0), STATOR, Fixed);
    // turbina wysokiego ciśnienia (1 stopień, przed nią kierownice) – N2
    row(o, HPT - 0.045, 42, 0.036, (-42.0, -38.0), HOT, Fixed);
    row(o, HPT, 80, 0.038, (48.0, 58.0), HOT, N2);
    // turbina niskiego ciśnienia – 4 stopnie na wale N1, łopatki coraz dłuższe
    for i in 0..4 {
        let x = lpt(i);
        row(o, x - 0.031, 90, 0.024, (-38.0, -32.0), HOT, Fixed);
        row(o, x, 110, 0.032, (40.0, 56.0), HOT, N1);
    }
    // komora spalania: ścianki, wtryskiwacze paliwa i płomień
    o.on(Fixed, false, false);
    o.rev(&[(2.70, 0.262), (2.73, 0.248), (2.90, 0.262), (2.96, 0.296)], HOT);
    o.skin = true;
    o.rev(&[(2.70, 0.352), (2.73, 0.366), (2.90, 0.366), (2.96, 0.358)], HOT);
    o.skin = false;
    let flame: Vec<(f32, f32)> = (0..32).map(|i| {
        let a = i as f32 / 32.0 * TAU;
        (2.825 - 0.095 * a.cos(), 0.310 + 0.036 * a.sin())
    }).collect();
    o.rev(&flame, FLAME);
    for k in 0..20 {
        let a = k as f32 / 20.0 * TAU;
        o.pipe(&[rp(2.66, 0.415, a), rp(2.67, 0.335, a), rp(2.715, 0.308, a)], 0.0085, STEEL);
        o.tube(rp(2.705, 0.310, a), rp(2.735, 0.308, a), 0.018, STATOR);
    }
    // wały: N1 (cienki, przez cały silnik) i N2 (gruby, krótszy – wokół N1), tarcze wirników
    o.on(N1, false, false);
    o.tube(Vec3::new(1.02, 0.0, 0.0), Vec3::new(3.44, 0.0, 0.0), 0.055, SHAFT_N1);
    o.add(disk(FAN_X, 0.055, 0.315, 0.055), SHAFT_N1);
    o.rev(&[(1.16, 0.16), (1.24, 0.22), (1.30, 0.325), (1.66, 0.322)], SHAFT_N1);
    for i in 0..4 {
        o.add(disk(booster(i), 0.24, hub(booster(i)) - 0.003, 0.014), SHAFT_N1);
        o.add(disk(lpt(i), if i == 2 { 0.055 } else { 0.17 }, hub(lpt(i)) - 0.003, 0.014), SHAFT_N1);
    }
    o.rev(&[(lpt(0), 0.235), (lpt(3), 0.235)], SHAFT_N1);
    o.on(N2, false, false);
    o.tube(Vec3::new(1.88, 0.0, 0.0), Vec3::new(3.05, 0.0, 0.0), 0.085, SHAFT_N2);
    for i in 0..9 {
        o.add(disk(hpc(i), 0.085, hub(hpc(i)) - 0.003, 0.011), SHAFT_N2);
    }
    o.add(disk(HPT, 0.085, hub(HPT) - 0.003, 0.026), SHAFT_N2);
    o.rev(&[(hpc(8), 0.20), (2.62, 0.185), (2.94, 0.185), (HPT, 0.20)], SHAFT_N2);
    // wałek pionowy do skrzynki napędów
    o.on(Fixed, true, false);
    o.tube(rd(1.97, 0.115, 180.0), rd(1.97, 0.95, 180.0), 0.018, SHAFT_N2);
}

/* ------------------------------------------------------------------ osprzęt pod osłonami wentylatora */

fn accessories(o: &mut Kit) {
    o.on(Mover::Fixed, true, false);
    // obudowa wentylatora z kołnierzami
    let mut prof = vec![(0.70, 0.905)];
    for x in [0.74, 0.98, 1.24, 1.62, 1.98] {
        prof.extend([(x - 0.012, 0.915), (x - 0.012, 0.942), (x + 0.012, 0.942), (x + 0.012, 0.915)]);
    }
    prof.push((2.05, 0.915));
    for w in prof.windows(2) {
        o.rev(w, FAN_CASE);
    }
    for (x, n) in [(0.98, 60), (1.62, 60), (1.98, 72)] {
        for k in 0..n {
            o.tube(rp(x - 0.018, 0.933, k as f32 / n as f32 * TAU), rp(x + 0.018, 0.933, k as f32 / n as f32 * TAU), 0.006, STEEL);
        }
    }
    // zbiornik oleju po lewej stronie silnika: wysoka, zaokrąglona skrzynia przytulona do obudowy
    let tank = |s: f32| -> Vec<Vec3> {
        (0..40).map(|k| {
            let a = k as f32 / 40.0 * TAU;
            let sp = |v: f32| v.signum() * v.abs().powf(0.45);
            rd(1.80 + 0.135 * s * sp(a.cos()), 1.0, 101.0 + 17.0 * s * sp(a.sin()))
        }).collect()
    };
    let at_r = |ring: Vec<Vec3>, r: f32| -> Vec<Vec3> { ring.into_iter().map(|p| Vec3::new(p.x, p.y * r, p.z * r)).collect() };
    o.add(Piece::loft(&[at_r(tank(1.0), 0.935), at_r(tank(1.0), 1.050), at_r(tank(0.95), 1.075), at_r(tank(0.8), 1.085)], true), TANK);
    o.block((1.80, 1.02, 81.5), Vec3::new(0.03, 0.035, 0.03), STEEL);
    for d in [90.0, 112.0] {
        o.add(Piece::grid(&lin(1.655, 1.945, 6), &[-0.7, 0.7], |x, t| rd(x, 1.087 - 1.6 * (x - 1.80f32).powi(2), d + t), None), STEEL);
    }
    // komputer silnika (ECU) po prawej stronie
    o.block((1.36, 1.015, 243.0), Vec3::new(0.155, 0.055, 0.19), ECU);
    for k in 0..6 {
        o.block((1.36, 1.072, 236.0 + 2.8 * k as f32), Vec3::new(0.14, 0.003, 0.008), DARK);
        let x = 1.24 + 0.045 * k as f32;
        o.pipe(&[rd(x, 1.02, 254.5), rd(x, 1.0, 258.0), rd(x + 0.02, 0.96, 266.0), rd(1.50 + 0.02 * k as f32, 0.955, 292.0)], 0.009, WIRE);
    }
    // skrzynka napędów pod obudową: łukowata, z wieńcami śrub
    let box_a = lin(142.0, 218.0, 30);
    let rows: Vec<Vec<Vec3>> = box_a.iter().map(|&d| {
        let e = smooth(0.0, 9.0, (d - 142.0f32).min(218.0 - d));
        [(1.40, 0.935), (1.60, 0.935), (1.60, 1.0 + 0.05 * e), (1.575, 1.02 + 0.055 * e), (1.425, 1.02 + 0.055 * e), (1.40, 1.0 + 0.05 * e)].map(|(x, r)| rd(x, r, d)).to_vec()
    }).collect();
    o.add(Piece::loft(&rows, true), GEARBOX);
    // na skrzynce: rozrusznik, pompa hydrauliczna, prądniczka sterująca z przodu, pompa paliwa i olejowa z tyłu
    for (x0, x1, r, d, rad, m) in [
        (1.17, 1.40, 1.000, 193.0, 0.072, STEEL),
        (1.12, 1.40, 0.998, 166.5, 0.058, DARK),
        (1.28, 1.40, 1.010, 179.0, 0.045, GEARBOX),
        (1.60, 1.82, 1.000, 155.0, 0.070, STEEL),
        (1.60, 1.78, 1.005, 191.0, 0.060, GEARBOX),
        (1.60, 1.76, 1.005, 202.0, 0.050, TANK),
    ] {
        let (a, b) = (rd(x0, r, d), rd(x1, r, d));
        o.tube(a, b, rad, m);
        let j = if x1 <= 1.41 { b } else { a };
        o.tube(j - Vec3::X * 0.014, j + Vec3::X * 0.014, rad + 0.012, DARK);
    }
    // regulator paliwa (HMU) obok pompy
    o.block((1.70, 1.02, 166.0), Vec3::new(0.07, 0.045, 0.05), GEARBOX);
    // przewód powietrza do rozrusznika: od pylonu po prawej stronie w dół
    let arc = |x0: f32, x1: f32, r: f32, a: f32, b: f32| -> Vec<Vec3> { lin(0.0, 1.0, 14).into_iter().map(|t| rd(x0 + (x1 - x0) * t, r, a + (b - a) * t)).collect() };
    let mut start = arc(1.12, 1.08, 0.995, 345.0, 230.0);
    start.extend([rd(1.32, 0.99, 221.0), rd(1.32, 0.99, 208.0), rd(1.32, 1.0, 197.0)]);
    o.pipe(&start, 0.038, STEEL);
    for d in [320.0, 285.0, 250.0] {
        o.add(Piece::cylinder(rd(1.10, 0.995, d), rd(0.0, 1.0, d + 90.0), 0.046, 0.03, 18), HOSE);
    }
    // przewody i wiązki po lewej stronie
    for (k, (x0, x1, a, b, r, m)) in [
        (1.10, 1.18, 16.0, 142.0, 0.020, STEEL),
        (1.17, 1.27, 20.0, 150.0, 0.013, STEEL),
        (1.30, 1.34, 18.0, 146.0, 0.024, HOSE),
        (1.38, 1.44, 24.0, 138.0, 0.012, STEEL),
        (1.47, 1.50, 16.0, 140.0, 0.016, WIRE),
        (1.55, 1.56, 30.0, 82.0, 0.014, HOSE),
        (0.86, 0.90, 14.0, 160.0, 0.015, WIRE),
        (1.90, 1.93, 20.0, 78.0, 0.022, STEEL),
        (0.84, 0.88, 346.0, 205.0, 0.014, WIRE),
        (1.56, 1.52, 346.0, 222.0, 0.024, STEEL),
        (1.70, 1.66, 340.0, 215.0, 0.016, HOSE),
        (1.86, 1.80, 344.0, 205.0, 0.020, STEEL),
        (1.93, 1.90, 330.0, 200.0, 0.011, STEEL),
    ].into_iter().enumerate() {
        let rr = 0.945 + r + 0.012 * (k % 3) as f32;
        o.pipe(&arc(x0, x1, rr, a, b), r, m);
        // obejmy
        for i in 1..5 {
            let t = i as f32 / 5.0;
            let (x, d) = (x0 + (x1 - x0) * t, a + (b - a) * t);
            o.block((x, 0.935 + 0.5 * (rr - 0.935), d), Vec3::new(r + 0.008, 0.5 * (rr - 0.92), 0.008), STEEL);
        }
    }
    // odcinki wzdłuż osi i drobne puszki
    for (d, r, m) in [(38.0f32, 0.010f32, STEEL), (56.0, 0.014, HOSE), (71.0, 0.009, STEEL), (124.0, 0.012, HOSE), (134.0, 0.010, STEEL), (300.0, 0.012, STEEL), (318.0, 0.010, WIRE), (272.0, 0.012, HOSE)] {
        o.pipe(&[rd(0.80, 0.95, d), rd(0.86, 1.012, d), rd(1.40, 1.022, d + 2.0), rd(1.90, 1.012, d - 1.0), rd(2.0, 0.95, d)], r, m);
    }
    for (x, d, h, m) in [
        (1.62, 52.0, Vec3::new(0.09, 0.045, 0.07), GEARBOX),
        (0.90, 66.0, Vec3::new(0.05, 0.035, 0.08), ECU),
        (0.90, 112.0, Vec3::new(0.055, 0.04, 0.06), STEEL),
        (1.30, 128.0, Vec3::new(0.05, 0.05, 0.05), GEARBOX),
        (1.74, 268.0, Vec3::new(0.07, 0.045, 0.09), GEARBOX),
        (1.62, 296.0, Vec3::new(0.05, 0.04, 0.06), ECU),
        (0.92, 230.0, Vec3::new(0.06, 0.04, 0.08), STEEL),
    ] {
        o.block((x, 0.94 + h.y, d), h, m);
    }
    // przekładnia pod ramą wentylatora: odbiera napęd z wałka pionowego i podaje go do skrzynki napędów
    o.block((1.965, 0.975, 180.0), Vec3::new(0.055, 0.05, 0.07), GEARBOX);
    o.tube(rd(1.59, 0.975, 180.0), rd(1.93, 0.975, 180.0), 0.020, SHAFT_N2);
    o.tube(rd(1.885, 0.975, 180.0), rd(1.915, 0.975, 180.0), 0.040, DARK);
    // walec z dekielkami: wymienniki ciepła i filtry wzdłuż osi
    let can = |o: &mut Kit, (x0, x1): (f32, f32), r: f32, d: f32, rad: f32, m: Mat| {
        o.tube(rd(x0, r, d), rd(x1, r, d), rad, m);
        for x in [x0 + 0.012, x1 - 0.012] {
            o.tube(rd(x - 0.008, r, d), rd(x + 0.008, r, d), rad + 0.008, STEEL);
        }
    };
    // wymiennik paliwo–olej, podgrzewacz paliwa sterującego, filtr paliwa, chłodnica oleju prądnicy
    can(o, (1.64, 1.96), 1.010, 140.0, 0.052, GEARBOX);
    can(o, (1.66, 1.90), 1.000, 129.0, 0.036, STEEL);
    can(o, (1.64, 1.80), 1.010, 147.5, 0.036, TANK);
    can(o, (1.62, 1.88), 1.055, 224.0, 0.040, GEARBOX);
    // olej: ze zbiornika do pompy, z wymiennika z powrotem; paliwo z pylonu przez przepływomierz
    o.pipe(&[rd(1.86, 1.0, 119.0), rd(1.93, 0.955, 124.0), rd(1.99, 0.955, 140.0), rd(1.93, 0.955, 165.0), rd(1.85, 0.965, 172.0), rd(1.84, 0.985, 190.0), rd(1.77, 1.005, 191.0)], 0.013, STEEL);
    o.pipe(&[rd(1.64, 1.01, 140.0), rd(1.62, 0.99, 134.0), rd(1.645, 0.985, 124.0), rd(1.70, 0.985, 119.0)], 0.012, STEEL);
    can(o, (1.40, 1.56), 1.045, 72.0, 0.030, STEEL);
    // zawór rozrusznika na przewodzie powietrza
    o.add(Piece::cylinder(rd(1.105, 0.995, 268.0), rd(0.0, 1.0, 358.0), 0.056, 0.10, 22), GEARBOX);
    o.tube(rd(1.105, 1.03, 268.0), rd(1.105, 1.092, 268.0), 0.034, STEEL);
    // dwie skrzynki zapłonowe i ekranowane przewody do świec w rdzeniu
    for (i, d) in [258.0f32, 275.0].into_iter().enumerate() {
        o.block((0.90, 0.978, d), Vec3::new(0.075, 0.036, 0.055), IGN);
        o.pipe(&[rd(0.96, 0.985, d), rd(1.02, 0.955, d + 2.0), rd(1.40, 0.950, 281.0 + 3.0 * i as f32), rd(2.0, 0.950, 281.0 + 3.0 * i as f32)], 0.008, STEEL);
    }
    // czujniki pożaru: cienkie pętle dookoła obudowy na izolowanych uchwytach
    for x in [1.03, 2.015] {
        o.pipe(&arc(x, x, 0.965, 20.0, 340.0), 0.005, STEEL);
        for k in 0..12 {
            o.block((x, 0.952, 25.0 + 28.0 * k as f32), Vec3::new(0.008, 0.018, 0.010), HOSE);
        }
    }
    // hydraulika odwracacza: blok zaworów i cztery przewody do drzwi
    o.block((1.76, 0.985, 28.0), Vec3::new(0.08, 0.042, 0.06), GEARBOX);
    for k in 0..4 {
        let d = 24.0 + 2.6 * k as f32;
        o.pipe(&[rd(1.83, 0.99, d), rd(1.90, 0.985, d), rd(2.03, 0.975, d + 1.5 * k as f32)], 0.007, STEEL);
    }
    // wlew oleju i wziernik poziomu na zbiorniku
    o.tube(rd(1.72, 1.04, 86.0), rd(1.72, 1.098, 86.0), 0.024, DARK);
    o.block((1.895, 1.074, 101.0), Vec3::new(0.012, 0.010, 0.07), AMBER_GLASS);
    // zawór odladzania wlotu na przewodzie gorącego powietrza
    o.pipe(&[rd(2.02, 0.97, 306.0), rd(1.92, 1.050, 306.0), rd(0.86, 1.055, 306.0), rd(0.735, 0.985, 306.0)], 0.026, STEEL);
    o.tube(rd(1.34, 1.055, 306.0), rd(1.46, 1.055, 306.0), 0.042, GEARBOX);
    o.block((1.40, 1.03, 300.5), Vec3::new(0.035, 0.03, 0.045), STEEL);
}

/// Odladzanie wlotu: rura z zaworu przez ścianę grodzi do pierścienia z otworkami w metalowej wardze; czujnik
/// temperatury powietrza w kanale wlotu.
fn anti_ice(o: &mut Kit) {
    o.on(Mover::Fixed, true, false);
    o.add(Piece::revolve(&[(LIP.1, curve(&INLET, LIP.1)), (LIP.1, curve(&OUTER, LIP.1) - 0.003)], 96, Vec3::ZERO), PRIMER);
    o.pipe(&[rd(0.70, 0.985, 306.0), rd(0.45, 0.975, 306.0), rd(0.13, 0.935, 306.0)], 0.026, STEEL);
    o.pipe(&lin(0.0, 360.0, 96).into_iter().map(|d| rd(0.115, 0.930, d)).collect::<Vec<_>>(), 0.020, HOT);
    let r = curve(&INLET, 0.52);
    o.tube(rd(0.52, r + 0.005, 40.0), rd(0.52, r - 0.055, 40.0), 0.009, STEEL);
    o.block((0.52, r - 0.002, 40.0), Vec3::new(0.035, 0.004, 0.022), STEEL);
}

/* ------------------------------------------------------------------ łożyska i osprzęt rdzenia */

/// Łożyska wałów: (x, promień wewnętrzny, zewnętrzny, kulkowe). Pierwsze trzy z przodu, dwa przy turbinach.
const BEARINGS: [(f32, f32, f32, bool); 5] = [(1.46, 0.075, 0.130, true), (1.70, 0.075, 0.125, false), (1.915, 0.085, 0.140, true), (3.085, 0.055, 0.092, false), (3.41, 0.055, 0.100, false)];

fn bearings(o: &mut Kit) {
    use Mover::*;
    let ring = |x: f32, a: f32, b: f32, w: f32| Piece::revolve(&[(x - w, a), (x - w, b), (x + w, b), (x + w, a), (x - w, a)], 48, Vec3::ZERO);
    // przedni czop wału N1, na którym siedzą dwa pierwsze łożyska, i stożek do wentylatora
    o.on(N1, false, false);
    o.add(Piece::revolve(&[(1.15, 0.16), (1.36, 0.075), (1.76, 0.075), (1.77, 0.055)], 48, Vec3::ZERO), SHAFT_N1);
    for (k, &(x, a, b, ball)) in BEARINGS.iter().enumerate() {
        let w = if ball { 0.024 } else { 0.018 };
        let t = 0.22 * (b - a);
        o.on(if k == 2 { N2 } else { N1 }, false, false);
        o.add(ring(x, a, a + t, w), CHROME);
        let (m, rr) = (0.5 * (a + b), 0.5 * (b - a) - t);
        let n = (TAU * m / (2.5 * rr)) as usize;
        for i in 0..n {
            let q = rp(x, m, i as f32 / n as f32 * TAU);
            o.add(if ball { Piece::sphere(q, rr, 8) } else { Piece::tube(q - Vec3::X * 0.013, q + Vec3::X * 0.013, rr, 10) }, STEEL);
        }
        // zewnętrzny pierścień stoi; czwarte łożysko siedzi między wałami, więc jego pierścień kręci się z N2
        o.on(if k == 3 { N2 } else { Fixed }, k != 3, false);
        o.add(ring(x, b - t, b, w), CHROME);
    }
    // czwarte łożysko w tylnym czopie wału N2
    o.on(N2, false, false);
    o.add(Piece::revolve(&[(3.05, 0.085), (3.055, 0.096), (3.105, 0.096), (3.105, 0.092)], 48, Vec3::ZERO), SHAFT_N2);
    // stożki, które przenoszą obciążenie z łożysk na ramę wentylatora i ramę turbiny
    o.on(Fixed, true, false);
    let hub = |x: f32| curve(&DRUM, x);
    for p in [
        vec![(1.44, 0.132), (1.72, 0.132), (1.79, 0.20), (1.83, hub(1.83) - 0.003)],
        vec![(1.90, 0.142), (1.935, 0.142), (1.90, 0.19), (1.875, hub(1.875) - 0.003)],
        vec![(3.395, 0.102), (3.425, 0.102), (3.455, 0.20), (3.455, hub(3.455) - 0.003)],
    ] {
        o.add(Piece::revolve(&p, 48, Vec3::ZERO), FRAME);
    }
    // przekładnia kątowa: koło stożkowe na wale N2 i zębnik na wałku pionowym
    o.on(N2, false, false);
    o.add(Piece::revolve(&[(1.985, 0.085), (1.985, 0.128), (2.006, 0.128), (2.022, 0.085)], 40, Vec3::ZERO), GEARBOX);
    for k in 0..30 {
        let a = k as f32 / 30.0 * TAU;
        o.tube(rp(1.981, 0.096, a), rp(1.981, 0.127, a), 0.005, STEEL);
    }
    o.on(Fixed, false, false);
    o.add(Piece::revolve(&[(0.0, 0.012), (0.0, 0.026), (0.03, 0.036), (0.04, 0.018)], 20, Vec3::ZERO).transformed(|p| Vec3::new(1.957 + p.y * 0.4, -0.118 - p.x, p.z)), STEEL);
}

/// Pierścienie sterujące nastawnymi kierownicami sprężarki.
const VSV_X: [f32; 4] = [2.040, 2.100, 2.158, 2.216];

/// Osprzęt na kadłubie rdzenia, pod osłoną rdzenia. Wszystko mieści się między `CASE` a `CORE_COWL`.
fn dressing(o: &mut Kit) {
    let cs = |x: f32| curve(&CASE, x);
    let hoop = |x: f32, r: f32| lin(0.0, 360.0, 72).into_iter().map(|d| rd(x, r, d)).collect::<Vec<_>>();
    let arc = |x: f32, r: f32, a: f32, b: f32| lin(a, b, 14).into_iter().map(|d| rd(x, r, d)).collect::<Vec<_>>();
    // kołnierze łączące części kadłuba, ze śrubami
    for (x, n) in [(1.72f32, 48), (1.99, 40), (2.612, 48), (2.945, 48), (3.105, 56), (3.525, 64)] {
        let (r, h) = (cs(x), 0.020);
        o.rev(&[(x - 0.010, r - 0.01), (x - 0.010, r + h), (x + 0.010, r + h), (x + 0.010, r - 0.01)], STEEL);
        for k in 0..n {
            let a = k as f32 / n as f32 * TAU;
            o.tube(rp(x - 0.017, r + 0.6 * h, a), rp(x + 0.017, r + 0.6 * h, a), 0.0045, DARK);
        }
    }
    // zawory upustowe za boosterem (VBV): 12 klapek dookoła
    for k in 0..12 {
        let d = 15.0 + 30.0 * k as f32;
        o.add(Piece::grid(&lin(1.765, 1.865, 4), &lin(-8.0, 8.0, 6), |x, t| rd(x, cs(x) + 0.006, d + t), None), HATCH);
        o.block((1.765, cs(1.765) + 0.010, d), Vec3::new(0.006, 0.006, 0.055), STEEL);
        o.tube(rd(1.835, cs(1.835), d), rd(1.905, cs(1.835) + 0.055, d), 0.007, STEEL);
    }
    o.pipe(&hoop(1.905, cs(1.835) + 0.055), 0.008, STEEL);
    // nastawne kierownice (VSV): pierścień i dźwigienki każdego rzędu, z dwóch stron siłowniki paliwowe
    for (i, &x) in VSV_X.iter().enumerate() {
        let r = cs(x) + 0.044;
        o.rev(&[(x - 0.007, r - 0.006), (x - 0.007, r + 0.006), (x + 0.007, r + 0.006), (x + 0.007, r - 0.006), (x - 0.007, r - 0.006)], CHROME);
        let n = 30 + 4 * i;
        for k in 0..n {
            let a = k as f32 / n as f32 * TAU;
            let xv = x - 0.020;
            o.tube(rp(xv, cs(xv) - 0.004, a), rp(xv, r, a), 0.0055, STEEL);
            o.tube(rp(xv, r, a), rp(x, r, a + 0.03), 0.0045, STEEL);
        }
    }
    for d in [72.0f32, 252.0] {
        let r = cs(2.04) + 0.085;
        o.tube(rd(1.80, 0.485, d), rd(1.98, 0.455, d), 0.024, GEARBOX);
        o.tube(rd(1.97, 0.457, d), rd(2.05, r, d), 0.011, CHROME);
        o.tube(rd(2.03, r, d), rd(2.23, cs(2.216) + 0.085, d), 0.012, STEEL);
        for &x in &VSV_X {
            o.tube(rd(x, cs(x) + 0.086, d), rd(x, cs(x) + 0.044, d + 3.0), 0.007, STEEL);
        }
    }
    // kolektor upustu powietrza dla samolotu (od niego idzie rura do pylonu) i króćce na kadłubie
    o.pipe(&hoop(2.40, cs(2.40) + 0.034), 0.022, STEEL);
    for k in 0..4 {
        let d = 45.0 + 90.0 * k as f32;
        o.tube(rd(2.40, cs(2.40) - 0.01, d), rd(2.40, cs(2.40) + 0.03, d), 0.018, STEEL);
    }
    // paliwo: przewód z ramy, pierścień dookoła komory spalania i odnogi do 20 wtryskiwaczy
    let rf = 0.452;
    o.pipe(&hoop(2.640, rf), 0.010, STEEL);
    o.pipe(&[rd(1.93, 0.47, 106.0), rd(2.05, 0.475, 106.0), rd(2.50, 0.475, 106.0), rd(2.64, rf, 106.0)], 0.012, STEEL);
    for k in 0..20 {
        let d = 18.0 * k as f32;
        o.block((2.672, cs(2.68) + 0.010, d), Vec3::new(0.018, 0.012, 0.020), GEARBOX);
        o.pipe(&[rd(2.64, rf, d + 6.0), rd(2.66, rf + 0.006, d + 2.0), rd(2.672, cs(2.68) + 0.018, d)], 0.006, STEEL);
    }
    // dwie świece zapłonowe z ekranowanymi przewodami
    for d in [118.0f32, 242.0] {
        o.tube(rd(2.755, 0.352, d), rd(2.755, 0.470, d), 0.012, CHROME);
        o.tube(rd(2.755, 0.395, d), rd(2.755, 0.425, d), 0.022, STEEL);
        o.pipe(&[rd(2.755, 0.465, d), rd(2.755, 0.500, d), rd(2.68, 0.510, d), rd(2.20, 0.500, d), rd(1.93, 0.480, d)], 0.009, IGN);
    }
    // chłodzenie kadłuba turbin zimnym powietrzem: pierścień wysokiego i sześć niskiego ciśnienia, przewody z zaworami
    o.pipe(&hoop(3.035, cs(3.035) + 0.040), 0.015, STEEL);
    let lp: Vec<f32> = (0..6).map(|k| 3.205 + 0.052 * k as f32).collect();
    for &x in &lp {
        o.pipe(&hoop(x, cs(x) + 0.013), 0.007, STEEL);
    }
    for d in [38.0f32, 218.0] {
        let line: Vec<Vec3> = lp.iter().map(|&x| rd(x, cs(x) + 0.026, d)).collect();
        o.pipe(&[vec![rd(2.30, 0.465, d), rd(2.42, 0.475, d), rd(2.90, 0.500, d), rd(3.10, 0.500, d)], line].concat(), 0.016, STEEL);
        o.tube(rd(2.34, 0.468, d), rd(2.44, 0.474, d), 0.034, GEARBOX);
    }
    o.pipe(&[rd(2.30, 0.465, 62.0), rd(2.42, 0.475, 62.0), rd(2.90, 0.490, 62.0), rd(3.0, 0.460, 62.0), rd(3.035, cs(3.035) + 0.045, 62.0)], 0.018, STEEL);
    o.tube(rd(2.34, 0.468, 62.0), rd(2.44, 0.474, 62.0), 0.036, GEARBOX);
    // sondy temperatury spalin (EGT) i ich wiązka
    let xe = 3.150;
    for k in 0..9 {
        let d = 20.0 + 40.0 * k as f32;
        o.tube(rd(xe, cs(xe) - 0.05, d), rd(xe, cs(xe) + 0.060, d), 0.007, CHROME);
        o.block((xe, cs(xe) + 0.012, d), Vec3::new(0.014, 0.008, 0.018), STEEL);
    }
    o.pipe(&hoop(xe, cs(xe) + 0.060), 0.007, IGN);
    // olej do tylnych łożysk i odpływ z powrotem
    for (d, r) in [(150.0f32, 0.012f32), (156.0, 0.016)] {
        o.pipe(&[rd(1.93, 0.47, d), rd(2.45, 0.480, d), rd(3.00, 0.520, d), rd(3.30, 0.592, d), rd(3.44, 0.592, d), rd(3.45, 0.540, d)], r, STEEL);
    }
    // wiązki elektryczne
    for (d, a) in [(92.0f32, 60.0f32), (196.0, 165.0)] {
        o.pipe(&[rd(1.93, 0.46, d), rd(2.25, 0.455, d), rd(2.55, 0.440, d)], 0.008, WIRE);
        o.pipe(&arc(2.55, 0.440, a, d), 0.007, WIRE);
    }
    // cięgna ciągu: przenoszą siłę silnika z ramy wentylatora na tylne zawieszenie pod pylonem
    for s in [1.0f32, -1.0] {
        let (a, b) = (rd(1.95, 0.445, 30.0 * s), rd(3.43, 0.578, 8.0 * s));
        o.tube(a, b, 0.017, THRUST);
        for p in [a, b] {
            o.add(Piece::sphere(p, 0.022, 10), STEEL);
        }
    }
    o.block((3.45, 0.570, 0.0), Vec3::new(0.030, 0.020, 0.09), THRUST);
    o.block((1.92, 0.470, 0.0), Vec3::new(0.045, 0.050, 0.10), THRUST);
}

/// Wszystkie kawałki silnika w jego układzie.
fn pieces() -> Vec<Bit> {
    let mut o = Kit { v: Vec::new(), mv: Mover::Fixed, skin: false, mirror: true };
    nacelle(&mut o);
    core(&mut o);
    bearings(&mut o);
    o.on(Mover::Fixed, true, false);
    dressing(&mut o);
    o.on(Mover::Dress, false, false);
    dressing(&mut o);
    o.add(turned(&CASE, 1.235, 3.53, 0.03), CASE_MAT);
    accessories(&mut o);
    anti_ice(&mut o);
    o.v
}

/* ------------------------------------------------------------------ na samolocie */

/// Dokłada oba silniki do siatki samolotu: lewy z osią w punkcie `c` (wlot), prawy – odbita gondola i ten sam silnik.
pub fn add(mesh: &mut MeshBuilder, c: Vec3) {
    let part = Part::Engine.id();
    for b in pieces() {
        let (l, r) = match b.mv {
            Mover::Fixed => (node::STATIC, node::STATIC),
            Mover::N1 => (N1, N1 + 1),
            Mover::N2 => (N2, N2 + 1),
            Mover::Door(k) => (REV + k as u32, REV + (DOORS + k) as u32),
            Mover::Cowl(k) => (N_COWL + k as u32, N_COWL + 2 + k as u32),
            Mover::Stay(k) => (N_STAY + k as u32, N_STAY + 2 + k as u32),
            Mover::Act(k) => (N_ACT + k as u32, N_ACT + (DOORS + k) as u32),
            Mover::Rod(k) => (N_ROD + k as u32, N_ROD + (DOORS + k) as u32),
            Mover::Dress => (N_DRESS, N_DRESS + 1),
        };
        let flags = part | if b.skin { F_SKIN } else { 0 };
        // podpórki osłon są jednostkowe: całe położenie daje macierz węzła
        let at = if matches!(b.mv, Mover::Stay(_)) { Vec3::ZERO } else { c };
        let p = b.p.transformed(|q| q + at);
        mesh.add(&p, b.mat, flags | node::bits(l));
        let right = if b.mirror { p.mirrored_z() } else { b.p.transformed(|q| q + Vec3::new(c.x, c.y, -c.z)) };
        mesh.add(&right, b.mat, flags | node::bits(r));
    }
}

/// Obroty wirników, drzwi odwracacza z siłownikami i osłony wentylatora w bieżącym stanie.
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState, c: Vec3) {
    let mirror = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
    // patrząc od tyłu wirniki obu silników kręcą się zgodnie z ruchem wskazówek zegara
    let spin = |c: Vec3, a: f32| Mat4::from_translation(c) * Mat4::from_rotation_x(-a) * Mat4::from_translation(-c);
    for (i, e) in [c, Vec3::new(c.x, c.y, -c.z)].into_iter().enumerate() {
        out[N1 as usize + i] = world * spin(e, st.n1_turn);
        out[N2 as usize + i] = world * spin(e, st.n2_turn);
        // schowany kadłub zwija się do punktu na osi
        out[N_DRESS as usize + i] = if st.dress > 0.5 { world } else { world * Mat4::from_translation(e) * Mat4::from_scale(Vec3::ZERO) };
    }
    let mut set = |n: u32, rn: u32, m: Mat4| {
        out[n as usize] = world * m;
        out[rn as usize] = world * mirror * m * mirror;
    };
    let rev = st.reverser;
    for k in 0..DOORS {
        let d = k as u32;
        set(REV + d, REV + DOORS as u32 + d, door_mat(k, rev, c));
        let ((a, b0), (_, b1)) = (act_ends(k, 0.0), act_ends(k, rev));
        let (u0, u1) = ((b0 - a).normalize(), (b1 - a).normalize());
        let turn = Mat4::from_translation(c + a) * Mat4::from_quat(Quat::from_rotation_arc(u0, u1)) * Mat4::from_translation(-(c + a));
        set(N_ACT + d, N_ACT + DOORS as u32 + d, turn);
        set(N_ROD + d, N_ROD + DOORS as u32 + d, Mat4::from_translation(u1 * ((b1 - a).length() - (b0 - a).length())) * turn);
    }
    for side in 0..2 {
        let d = side as u32;
        let m = cowl_mat(side, st.cowl, c);
        set(N_COWL + d, N_COWL + 2 + d, m);
        // podpórka: od obudowy wentylatora do wewnętrznej strony osłony
        let s = if side == 0 { 1.0 } else { -1.0 };
        let (a, b) = (c + rd(0.0, 0.95, s * 62.0), m.transform_point3(c + rd(0.0, 1.10, s * 108.0)));
        // przy zamkniętej osłonie podpórka leży złożona pod spodem – nie widać jej
        let v = if st.cowl > 0.01 { b - a } else { Vec3::ZERO };
        let w = if st.cowl > 0.01 { 1.0 } else { 0.0 };
        set(N_STAY + d, N_STAY + 2 + d, Mat4::from_translation(a) * Mat4::from_rotation_x(v.z.atan2(v.y)) * Mat4::from_scale(Vec3::new(w, v.length(), w)));
    }
}

/// Węzły wirników (do rozmycia ruchu): N1 i N2 obu silników.
pub const ROTORS: [u32; 4] = [N1, N1 + 1, N2, N2 + 1];

/// Drogi powietrza (układ silnika) do pokazu odwracacza: zimny strumień przy otwarciu drzwi `rev` i gorący z rdzenia.
pub fn streams(rev: f32) -> (Vec<Vec<Vec3>>, Vec<Vec<Vec3>>) {
    let mut cold = Vec::new();
    for c in DOOR_AT {
        for i in -2i32..=2 {
            let d = c + i as f32 * 11.0;
            let mut v = vec![rd(-1.6, 1.15, d), rd(-0.5, 0.85, d), rd(0.3, 0.72, d), rd(1.1, 0.70, d), rd(1.9, 0.72, d)];
            if rev > 0.45 {
                v.extend([rd(2.20, 0.78, d), rd(2.36, 0.92, d), rd(2.34, 1.12, d), rd(2.12, 1.38, d), rd(1.70, 1.70, d), rd(1.10, 2.05, d), rd(0.30, 2.40, d)]);
            } else {
                v.extend([rd(2.5, 0.77, d), rd(3.3, 0.76, d), rd(4.6, 0.74, d), rd(7.5, 0.80, d)]);
            }
            cold.push(v);
        }
    }
    let hot = (0..8).map(|k| {
        let d = 22.5 + 45.0 * k as f32;
        vec![rd(3.6, 0.44, d), rd(4.3, 0.36, d), rd(4.9, 0.28, d), rd(7.2, 0.34, d)]
    }).collect();
    (cold, hot)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn radius(p: Vec3) -> f32 {
        p.y.hypot(p.z)
    }

    #[test]
    fn fan_fits_its_case() {
        // wentylator 68,3 cala, łopaty mieszczą się w obudowie, gondola ok. 2,3 m średnicy
        assert!((2.0 * TIP_R - 1.735).abs() < 0.02);
        let f = fan();
        let hi = f.pos.iter().map(|p| radius(*p)).fold(0.0, f32::max);
        assert!((hi - TIP_R).abs() < 1e-3);
        for x in [0.95, 1.0, 1.1, 1.25] {
            assert!(if x < 1.0 { curve(&INLET, x) } else { curve(&DUCT, x) } > TIP_R, "x = {x}");
        }
        assert!((2.0 * curve(&OUTER, 1.0) - 2.30).abs() < 0.05);
    }

    #[test]
    fn rotor_rows_sit_in_the_core_channel() {
        for x in (0..4).map(booster).chain((0..9).map(hpc)).chain([HPT]).chain((0..4).map(lpt)) {
            assert!(curve(&DRUM, x) < curve(&CASE, x) - 0.02, "kanał rdzenia w x = {x}");
            assert!(curve(&CASE, x) < curve(&CORE_COWL, x), "rdzeń pod osłoną w x = {x}");
        }
        // dysza obejmuje kanał spalin
        for x in [3.6, 4.0, 4.4, 4.8] {
            assert!(curve(&CASE, x) < curve(&NOZZLE, x), "dysza w x = {x}");
        }
    }

    #[test]
    fn reverser_door_closes_the_bypass_duct() {
        for (k, &a) in DOOR_AT.iter().enumerate() {
            let m = door_mat(k, 1.0, Vec3::ZERO);
            // tylna krawędź wchodzi do kanału aż do osłony rdzenia, przednia wychodzi na zewnątrz
            let aft = m.transform_point3(rd(DOOR_XB, curve(&DUCT, DOOR_XB), a));
            let fwd = m.transform_point3(rd(DOOR_XF, curve(&OUTER, DOOR_XF), a));
            let gap = radius(aft) - curve(&CORE_COWL, aft.x);
            assert!((0.0..0.08).contains(&gap), "szczelina przy rdzeniu {gap}");
            assert!(radius(fwd) > curve(&OUTER, DOOR_XF) + 0.1);
            // tłoczysko mieści się w cylindrze i nie wypada z niego
            let len = |r: f32| { let (a, b) = act_ends(k, r); (b - a).length() };
            assert!(len(0.0) > 0.25 && len(1.0) > len(0.0) + 0.1 && len(1.0) < 0.55, "{} {}", len(0.0), len(1.0));
        }
        // w całym ruchu żaden punkt drzwi nie przechodzi przez osłonę rdzenia
        for b in pieces().iter().filter(|b| matches!(b.mv, Mover::Door(_))) {
            let Mover::Door(k) = b.mv else { continue };
            for s in 0..=10 {
                let m = door_mat(k, s as f32 / 10.0, Vec3::ZERO);
                for p in &b.p.pos {
                    let q = m.transform_point3(*p);
                    assert!(radius(q) > curve(&CORE_COWL, q.x) - 0.005, "drzwi {k} w rdzeniu: {q}");
                }
            }
        }
    }

    #[test]
    fn core_dressing_fits_between_case_and_cowl() {
        let mut o = Kit { v: Vec::new(), mv: Mover::Fixed, skin: true, mirror: false };
        dressing(&mut o);
        for (i, b) in o.v.iter().enumerate() {
            for p in &b.p.pos {
                let r = radius(*p);
                assert!(p.x > 1.7 && p.x < 3.55 && r < curve(&CORE_COWL, p.x) - 0.002, "{i}: wystaje przez osłonę rdzenia: {p}, r = {r}");
                assert!(r > curve(&CASE, p.x) - 0.06, "{i}: w kanale rdzenia: {p}, r = {r}");
            }
        }
    }

    #[test]
    fn bearings_sit_between_the_shafts_and_the_drum() {
        for (x, a, b, _) in BEARINGS {
            assert!(a < b && b < curve(&DRUM, x), "łożysko w x = {x}");
        }
    }

    #[test]
    fn accessories_fit_under_the_fan_cowls() {
        let mut o = Kit { v: Vec::new(), mv: Mover::Fixed, skin: false, mirror: true };
        accessories(&mut o);
        for b in &o.v {
            for p in &b.p.pos {
                assert!(p.x > COWL_X.0 - 0.02 && p.x < COWL_X.1, "poza osłonami: {p}");
                assert!(radius(*p) < curve(&OUTER, p.x) - 0.024, "wystaje przez osłonę: {p}, r = {}", radius(*p));
                assert!(radius(*p) > 0.87, "w kanale wentylatora: {p}");
            }
        }
    }

    #[test]
    fn closed_nacelle_is_at_rest_and_cowls_swing_out() {
        let c = Vec3::new(-6.0, -2.0, 5.77);
        let mut out = [Mat4::IDENTITY; node::COUNT];
        pose(&mut out, Mat4::IDENTITY, &PlaneState::default(), c);
        for n in (REV..REV + 8).chain(N_COWL..N_COWL + 4).chain(N_ACT..N_ROD + 8) {
            assert!(out[n as usize].abs_diff_eq(Mat4::IDENTITY, 1e-4), "węzeł {n}");
        }
        pose(&mut out, Mat4::IDENTITY, &PlaneState { cowl: 1.0, ..Default::default() }, c);
        for (side, s) in [(0u32, 1.0f32), (1, -1.0)] {
            let low = c + rd(1.4, 1.14, s * 170.0);
            let q = out[(N_COWL + side) as usize].transform_point3(low);
            assert!((q.z - c.z) * s > 0.7 && q.y > low.y + 0.1, "{low} → {q}");
        }
    }
}
