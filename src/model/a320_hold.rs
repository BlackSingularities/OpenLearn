//! Pod podłogą A320: instalacja wody pitnej i ścieków (zbiornik wody za przednią ładownią, zbiornik ścieków za
//! ładownią luzem, rury pod podłogą, maszty odpływowe, panele obsługi), ochrona ładowni przed pożarem (czujniki
//! dymu w stropie, butla z halonem, rury i dysze) oraz sprzęt do załadunku pokazywany tylko w laboratorium:
//! siedem kontenerów LD3-45 jadących na swoje miejsca, bagaż luzem, przy każdych drzwiach ładowni podnośnik
//! z nożycami i wózek z kontenerem.
//!
//! Położenia instalacji – poglądowe, według ogólnodostępnych opisów Airbusa (zbiornik wody 200 l, ścieków
//! 170 l, jedna butla gaśnicza na obie ładownie: jedna dysza w przedniej, dwie w tylnej). Układ pomiarów
//! (jak tabele w `a320.rs`), instalacja po prawej burcie (widać ją w przekroju bez lewej połowy).

use glam::{Mat4, Vec3};

use super::a320::{fus_row, node, pt, Part, PlaneState};
use super::a320_cabin::{container, inner, AFT_CANS, CAN_L, FLOOR, FWD_CANS, HOLD_FLOOR};
use super::a320_skin::CARGO;
use crate::geom::{Mat, MeshBuilder, Piece};

/* ------------------------------------------------------------------ węzły */

/// Kontenery laboratorium załadunku (przednia ładownia 3, tylna 4), bagaż luzem.
pub const N_CANS: u32 = 168;
pub const N_BULK: u32 = 175;
/// Podnośniki: podwozie z wózkiem (przednie, tylne drzwi), pomost, ramiona nożyc (po dwa).
pub const N_LOADER: u32 = 176;
pub const N_DECK: u32 = 178;
pub const N_ARM: u32 = 180;

/* ------------------------------------------------------------------ materiały */

const PIPE_W: Mat = Mat::new(0x3b82f6, 0.35);
const PIPE_G: Mat = Mat::new(0x9ca3af, 0.35);
const PIPE_S: Mat = Mat::new(0x7c5e3c, 0.35);
const WRAP: Mat = Mat::new(0xe2e8f0, 0.2);
const TANK_W: Mat = Mat::metal(0xc7d2dc, 0.5);
const TANK_S: Mat = Mat::new(0x8a8f96, 0.4);
const DARK: Mat = Mat::new(0x23272d, 0.3);
const VALVE: Mat = Mat::new(0xf2c94c, 0.4);
const RED: Mat = Mat::new(0xc62828, 0.4);
const STEEL: Mat = Mat::metal(0x9ba1a8, 0.5);
const PANEL: Mat = Mat::new(0xd8dce0, 0.45);
const MAST: Mat = Mat::new(0xd2d6da, 0.45);
const DETECT: Mat = Mat::new(0xeeeeee, 0.3);
const GSE: Mat = Mat::new(0xe0b02a, 0.45);
const GSE_D: Mat = Mat::new(0x3a3f46, 0.4);
const TYRE: Mat = Mat::new(0x1d1f22, 0.2);
const BAG: [Mat; 4] = [Mat::new(0x23262b, 0.3), Mat::new(0x7a2e2a, 0.3), Mat::new(0x2f4d6b, 0.3), Mat::new(0x5b5e43, 0.3)];

fn q(x: f32, y: f32, z: f32) -> Vec3 {
    pt(x, y, z)
}
fn boxm(m: &mut MeshBuilder, c: Vec3, h: Vec3, mat: Mat, part: u32) {
    for pc in Piece::cuboid(c, h) {
        m.add(&pc, mat, part);
    }
}
/// Rura po łamanej (kolana – kulki), odcinki dzielone co ok. 0,5 m (warianty kadłuba przesuwają trójkąty
/// według ich środka).
fn pipe(m: &mut MeshBuilder, pts: &[Vec3], r: f32, mat: Mat, part: u32) {
    for w in pts.windows(2) {
        let n = ((w[1] - w[0]).length() / 0.5).ceil().max(1.0) as usize;
        for k in 0..n {
            let a = w[0].lerp(w[1], k as f32 / n as f32);
            let b = w[0].lerp(w[1], (k + 1) as f32 / n as f32);
            m.add(&Piece::tube(a, b, r, 10), mat, part);
        }
    }
    for c in &pts[1..pts.len() - 1] {
        m.add(&Piece::sphere(*c, r, 5), mat, part);
    }
}

/// Spód kadłuba (y) w miejscu x.
fn bottom(x: f32) -> f32 {
    fus_row(x)[1]
}

/* ------------------------------------------------------------------ woda i ścieki */

/// Zbiornik wody pitnej (środek, promień, połowa długości w poprzek kadłuba): za przednią ładownią, pod mieszalnikiem.
pub const WATER_TANK: ([f32; 3], f32, f32) = ([12.25, 2.40, 0.0], 0.2, 0.75);
/// Zbiornik ścieków: za ładownią luzem.
pub const WASTE_X: f32 = 28.55;
const WASTE_R: f32 = 0.3;
const WASTE_HL: f32 = 0.32;
/// Wysokość rur pod podłogą, odległość od osi: woda, szara woda, ścieki.
const UF_Y: f32 = 3.45;
const Z_W: f32 = -1.42;
const Z_G: f32 = -1.32;
const Z_S: f32 = -1.22;
/// Odgałęzienia: kuchnia przednia (prawa), toaleta tylna prawa, kuchnia tylna; toaleta przednia (lewa).
const GALLEY_F: [f32; 3] = [4.25, FLOOR, -1.0];
const LAV_A: [f32; 3] = [28.84, FLOOR, -1.47];
const GALLEY_A: [f32; 3] = [30.45, FLOOR, -0.55];
const LAV_F: [f32; 3] = [4.2, FLOOR, 1.0];
/// Maszty odpływowe (x).
const MAST_X: [f32; 2] = [6.55, 29.25];
/// Panele obsługi: woda (napełnianie i spust), toalety.
const WATER_PANEL_X: f32 = 26.45;
const WASTE_PANEL_X: f32 = 28.95;
/// Sprężarka powietrza zbiornika wody.
const COMPRESSOR: [f32; 3] = [12.78, 2.36, -0.5];

fn v(a: [f32; 3]) -> Vec3 {
    q(a[0], a[1], a[2])
}
pub fn water_tank() -> Vec3 {
    v(WATER_TANK.0)
}
pub fn waste_tank() -> Vec3 {
    q(WASTE_X, waste_y(), 0.0)
}
fn waste_y() -> f32 {
    bottom(WASTE_X) + WASTE_R + 0.08
}
pub fn compressor() -> Vec3 {
    v(COMPRESSOR)
}
pub fn lav() -> Vec3 {
    v(LAV_A) + Vec3::Y * 0.6
}
pub fn galley() -> Vec3 {
    v(GALLEY_F) + Vec3::Y * 0.6
}
pub fn mast(k: usize) -> Vec3 {
    let x = MAST_X[k];
    q(x + 0.12, bottom(x) - 0.12, -0.25)
}
pub fn water_panel() -> Vec3 {
    let x = WATER_PANEL_X;
    q(x, bottom(x) + 0.02, -0.35)
}
pub fn waste_panel() -> Vec3 {
    let x = WASTE_PANEL_X;
    q(x, bottom(x) + 0.02, -0.3)
}

/// Napełnianie: od panelu w spodzie w górę i wzdłuż prawej burty do zbiornika.
pub fn fill_line() -> Vec<Vec3> {
    let p = water_panel();
    let t = water_tank();
    vec![p, q(WATER_PANEL_X, 2.6, -0.35), q(WATER_PANEL_X, 2.6, -1.05), q(19.9, 2.6, -1.05), q(19.9, UF_Y, -1.48), q(12.6, UF_Y, -1.48), q(12.6, 2.4, -1.0), t + Vec3::new(0.0, 0.0, -WATER_TANK.2)]
}
/// Powietrze do zbiornika: od upustu przy pakiecie albo ze sprężarki, do górnej części zbiornika.
pub fn air_line() -> Vec<Vec3> {
    let c = compressor();
    let t = water_tank();
    vec![q(13.05, 2.30, -1.0), q(12.95, 2.36, -0.5), c, q(12.5, 2.36, -0.3), t + Vec3::new(0.0, WATER_TANK.1, -0.3)]
}
/// Woda do przodu (kuchnia przednia, toaleta przednia) i do tyłu (toaleta i kuchnia tylna).
pub fn supply_fwd() -> Vec<Vec3> {
    let t = water_tank();
    vec![t + Vec3::new(-0.1, WATER_TANK.1 - 0.02, -0.4), q(12.1, UF_Y, Z_W), q(GALLEY_F[0], UF_Y, Z_W), q(GALLEY_F[0], UF_Y, GALLEY_F[2]), v(GALLEY_F) + Vec3::Y * 0.5]
}
pub fn supply_lav_f() -> Vec<Vec3> {
    vec![q(LAV_F[0] + 0.3, UF_Y, Z_W), q(LAV_F[0] + 0.3, UF_Y, LAV_F[2]), v(LAV_F) + Vec3::Y * 0.5]
}
pub fn supply_aft() -> Vec<Vec3> {
    let t = water_tank();
    vec![t + Vec3::new(0.1, WATER_TANK.1 - 0.02, -0.4), q(12.4, UF_Y, Z_W), q(LAV_A[0], UF_Y, Z_W), q(LAV_A[0], UF_Y, LAV_A[2]), v(LAV_A) + Vec3::Y * 0.5]
}
pub fn supply_galley_a() -> Vec<Vec3> {
    vec![q(LAV_A[0], UF_Y, Z_W), q(GALLEY_A[0], UF_Y, Z_W), q(GALLEY_A[0], UF_Y, GALLEY_A[2]), v(GALLEY_A) + Vec3::Y * 0.5]
}
/// Szara woda: kuchnia przednia do przedniego masztu, toaleta i kuchnia tylna do tylnego.
pub fn grey_fwd() -> Vec<Vec3> {
    let m = mast(0);
    vec![v(GALLEY_F) + Vec3::Y * 0.3, q(GALLEY_F[0] + 0.15, UF_Y, GALLEY_F[2]), q(GALLEY_F[0] + 0.15, UF_Y, Z_G), q(MAST_X[0], UF_Y, Z_G), q(MAST_X[0], 2.6, -0.6), q(MAST_X[0], bottom(MAST_X[0]) + 0.25, -0.25), m]
}
pub fn grey_aft() -> Vec<Vec3> {
    let m = mast(1);
    vec![v(GALLEY_A) + Vec3::Y * 0.3, q(GALLEY_A[0] - 0.1, UF_Y, GALLEY_A[2]), q(GALLEY_A[0] - 0.1, UF_Y, Z_G), q(LAV_A[0] + 0.15, UF_Y, Z_G), q(MAST_X[1], UF_Y, Z_G), q(MAST_X[1], bottom(MAST_X[1]) + 0.25, -0.25), m]
}
pub fn grey_lav() -> Vec<Vec3> {
    vec![v(LAV_A) + Vec3::new(0.1, 0.3, 0.0), q(LAV_A[0] + 0.1, UF_Y, LAV_A[2]), q(LAV_A[0] + 0.15, UF_Y, Z_G)]
}
/// Ścieki: z toalety przedniej (lewej) przez całą długość kadłuba, z tylnej – krótko w dół.
pub fn waste_fwd() -> Vec<Vec3> {
    let w = waste_tank();
    vec![v(LAV_F) + Vec3::new(0.25, 0.25, -0.2), q(LAV_F[0] + 0.25, UF_Y, 0.8), q(LAV_F[0] + 0.25, UF_Y, Z_S), q(27.0, UF_Y, Z_S), q(28.2, 3.1, -0.4), w + Vec3::new(-0.15, WASTE_R, 0.0)]
}
pub fn waste_lav() -> Vec<Vec3> {
    let w = waste_tank();
    vec![v(LAV_A) + Vec3::new(-0.15, 0.25, 0.0), q(LAV_A[0] - 0.15, UF_Y, LAV_A[2]), q(LAV_A[0] - 0.15, UF_Y, -0.75), q(LAV_A[0] - 0.15, 3.0, -0.3), w + Vec3::new(0.1, WASTE_R, 0.0)]
}
/// Odpowietrzenie zbiornika ścieków za burtę (źródło podciśnienia w locie).
pub fn vent_line() -> Vec<Vec3> {
    let w = waste_tank();
    let x = WASTE_X + 0.55;
    vec![w + Vec3::new(0.15, WASTE_R, -0.1), q(x, w.y - super::a320::DY + WASTE_R + 0.1, -0.55), q(x, bottom(x) + 0.35, -0.75), q(x + 0.3, bottom(x + 0.3) + 0.15, -0.65)]
}
/// Generator podciśnienia (dmuchawa) na rurze odpowietrzenia.
pub fn vac_gen() -> Vec3 {
    vent_line()[1]
}
/// Spust ścieków do wozu i woda do płukania zbiornika.
pub fn waste_drain() -> Vec<Vec3> {
    let w = waste_tank();
    vec![w - Vec3::Y * WASTE_R, q(WASTE_X, bottom(WASTE_X) + 0.08, -0.05), q(WASTE_PANEL_X, bottom(WASTE_PANEL_X) + 0.06, -0.3), waste_panel()]
}
pub fn rinse_line() -> Vec<Vec3> {
    let w = waste_tank();
    vec![waste_panel(), q(WASTE_PANEL_X, bottom(WASTE_PANEL_X) + 0.25, -0.45), w + Vec3::new(0.0, 0.1, -WASTE_HL)]
}
/// Spust wody pitnej (zimą): odwrotnie niż napełnianie.
pub fn drain_line() -> Vec<Vec3> {
    let mut p = fill_line();
    p.reverse();
    p
}

fn water(m: &mut MeshBuilder) {
    let p = Part::Hold.id();
    // zbiornik wody: walec w poprzek kadłuba z dennicami, opaski, czujnik poziomu
    let (c, r, hl) = WATER_TANK;
    let c = v(c);
    m.add(&Piece::tube(c - Vec3::Z * hl, c + Vec3::Z * hl, r, 22), TANK_W, p);
    for s in [-1.0f32, 1.0] {
        m.add(&Piece::sphere(c + Vec3::Z * s * hl, r, 10).transformed(|w| c + Vec3::Z * s * hl + Vec3::new(w.x - c.x, w.y - c.y, (w.z - c.z - s * hl) * 0.35)), TANK_W, p);
    }
    for dz in [-0.45f32, 0.0, 0.45] {
        m.add(&Piece::cylinder(c + Vec3::Z * dz, Vec3::Z, r + 0.012, 0.04, 22), STEEL, p);
    }
    m.add(&Piece::cylinder(c + Vec3::new(0.0, r + 0.04, 0.3), Vec3::Y, 0.035, 0.08, 10), DARK, p);
    // sprężarka
    let k = compressor();
    m.add(&Piece::cylinder(k, Vec3::X, 0.09, 0.22, 14), STEEL, p);
    boxm(m, k - Vec3::Y * 0.09, Vec3::new(0.14, 0.02, 0.1), DARK, p);
    // zbiornik ścieków: krótki walec w poprzek, z separatorem na górze
    let w = waste_tank();
    m.add(&Piece::tube(w - Vec3::Z * WASTE_HL, w + Vec3::Z * WASTE_HL, WASTE_R, 22), TANK_S, p);
    for s in [-1.0f32, 1.0] {
        m.add(&Piece::cylinder(w + Vec3::Z * s * WASTE_HL, Vec3::Z, WASTE_R, 0.02, 22), STEEL, p);
    }
    m.add(&Piece::cylinder(w + Vec3::new(0.15, WASTE_R + 0.06, -0.1), Vec3::Y, 0.08, 0.12, 12), STEEL, p);
    // generator podciśnienia
    m.add(&Piece::cylinder(vac_gen(), Vec3::X, 0.1, 0.2, 14), DARK, p);
    // rury: woda z otuliną (biała opaska co pół metra), szara woda, ścieki
    for path in [supply_fwd(), supply_lav_f(), supply_aft(), supply_galley_a(), fill_line()] {
        pipe(m, &path, 0.018, PIPE_W, p);
    }
    let mut x = 5.0;
    while x < 28.0 {
        m.add(&Piece::cylinder(q(x, UF_Y, Z_W), Vec3::X, 0.026, 0.06, 10), WRAP, p);
        x += 0.5;
    }
    for path in [grey_fwd(), grey_aft(), grey_lav()] {
        pipe(m, &path, 0.02, PIPE_G, p);
    }
    for path in [waste_fwd(), waste_lav(), vent_line()] {
        pipe(m, &path, 0.03, PIPE_S, p);
    }
    pipe(m, &air_line(), 0.015, STEEL, p);
    pipe(m, &rinse_line(), 0.012, PIPE_W, p);
    pipe(m, &waste_drain(), 0.035, PIPE_S, p);
    // żółte dźwignie zaworów odcinających przy odgałęzieniach
    for a in [GALLEY_F, LAV_A, GALLEY_A, LAV_F] {
        let c = q(a[0], UF_Y + 0.03, a[2] * 0.75 + Z_W * 0.25);
        m.add(&Piece::cylinder(c, Vec3::Y, 0.025, 0.03, 10), VALVE, p);
        m.add(&Piece::tube(c + Vec3::Y * 0.015, c + Vec3::new(0.08, 0.015, 0.0), 0.006, 6), VALVE, p);
    }
    // maszty odpływowe: płetwy pod kadłubem
    for (k, &x) in MAST_X.iter().enumerate() {
        let b = bottom(x);
        let rows: Vec<Vec<Vec3>> = [0.0f32, 1.0]
            .iter()
            .map(|&t| {
                let y = b + 0.04 - t * 0.2;
                let x0 = x + t * 0.14;
                vec![q(x0, y, -0.25), q(x0 + 0.06, y, -0.235), q(x0 + 0.16 - t * 0.06, y, -0.25), q(x0 + 0.06, y, -0.265)]
            })
            .collect();
        m.add(&Piece::loft(&rows, true), MAST, p);
        let _ = k;
    }
    // panele obsługi: płytki w poszyciu
    for c in [water_panel(), waste_panel()] {
        boxm(m, c - Vec3::Y * 0.012, Vec3::new(0.2, 0.008, 0.14), PANEL, p);
        m.add(&Piece::cylinder(c - Vec3::Y * 0.022, Vec3::Y, 0.04, 0.01, 12), DARK, p);
    }
}

/* ------------------------------------------------------------------ pożar ładowni */

/// Butla z halonem (przy prawej burcie za przednią ładownią) i dysze w stropie ładowni (x).
const BOTTLE: [f32; 3] = [12.32, 2.62, -1.02];
const BOTTLE_R: f32 = 0.13;
pub const NOZZLE_X: [f32; 3] = [9.4, 21.6, 24.6];
/// Czujniki dymu (pary) w stropie: przednia ładownia, tylna.
pub const DETECT_X: [f32; 4] = [8.0, 10.7, 21.0, 24.3];
const TOP: f32 = 3.38;

pub fn bottle() -> Vec3 {
    v(BOTTLE)
}
pub fn nozzle(k: usize) -> Vec3 {
    q(NOZZLE_X[k], TOP - 0.03, -0.25)
}
pub fn detector(k: usize, j: usize) -> Vec3 {
    q(DETECT_X[k], TOP - 0.04, if j == 0 { 0.16 } else { -0.16 })
}
/// Rura gaśnicza: od butli do przedniej (0) albo tylnej (1) ładowni.
pub fn discharge(aft: bool) -> Vec<Vec3> {
    let b = bottle();
    let up = q(BOTTLE[0], 3.44, -1.02);
    if aft {
        vec![b + Vec3::X * 0.3, q(BOTTLE[0] + 0.3, 3.44, -1.02), q(NOZZLE_X[1], 3.44, -1.02), q(NOZZLE_X[1], 3.44, -0.25), nozzle(1)]
    } else {
        vec![b - Vec3::X * 0.3, up - Vec3::X * 0.3, q(NOZZLE_X[0], 3.44, -1.02), q(NOZZLE_X[0], 3.44, -0.25), nozzle(0)]
    }
}

fn fire(m: &mut MeshBuilder) {
    let p = Part::Hold.id();
    let b = bottle();
    m.add(&Piece::tube(b - Vec3::X * 0.24, b + Vec3::X * 0.24, BOTTLE_R, 18), RED, p);
    for s in [-1.0f32, 1.0] {
        m.add(&Piece::sphere(b + Vec3::X * s * 0.24, BOTTLE_R, 8).transformed(|w| b + Vec3::X * s * 0.24 + Vec3::new((w.x - b.x - s * 0.24) * 0.5, w.y - b.y, w.z - b.z)), RED, p);
        // głowice z ładunkiem pirotechnicznym
        m.add(&Piece::cylinder(b + Vec3::X * s * 0.34, Vec3::X, 0.045, 0.08, 10), STEEL, p);
    }
    m.add(&Piece::cylinder(b + Vec3::new(0.0, BOTTLE_R + 0.03, 0.0), Vec3::Y, 0.03, 0.05, 10), DARK, p);
    pipe(m, &discharge(false), 0.016, STEEL, p);
    pipe(m, &discharge(true), 0.016, STEEL, p);
    pipe(m, &[q(NOZZLE_X[1], 3.44, -1.02), q(NOZZLE_X[2], 3.44, -1.02), q(NOZZLE_X[2], 3.44, -0.25), nozzle(2)], 0.016, STEEL, p);
    for k in 0..3 {
        m.add(&Piece::cylinder(nozzle(k), Vec3::Y, 0.035, 0.04, 10), STEEL, p);
    }
    for k in 0..4 {
        for j in 0..2 {
            let d = detector(k, j);
            boxm(m, d, Vec3::new(0.1, 0.03, 0.07), DETECT, p);
            m.add(&Piece::cylinder(d - Vec3::Y * 0.03, Vec3::Y, 0.03, 0.01, 10), DARK, p);
        }
    }
}

/* ------------------------------------------------------------------ załadunek */

/// Miejsca kontenerów (początek x): przednia, tylna.
pub fn slots() -> [f32; 7] {
    [FWD_CANS[0], FWD_CANS[1], FWD_CANS[2], AFT_CANS[0], AFT_CANS[1], AFT_CANS[2], AFT_CANS[3]]
}
/// Kolejność ładowania: najpierw miejsca dalej od drzwi, na końcu przy drzwiach.
pub const ORDER: [[usize; 4]; 2] = [[0, 2, 1, usize::MAX], [3, 4, 6, 5]];
/// Pomost przy drzwiach `d` (0 – przednie, 1 – tylne): początek x kontenera stojącego w drzwiach, środek z pomostu
/// i wózka, wysokość wózka.
pub fn door_x(d: usize) -> f32 {
    CARGO[d].0 - CAN_L / 2.0
}
pub fn deck_z(d: usize) -> f32 {
    -(inner(CARGO[d].0, HOLD_FLOOR + 0.5) + 0.1 + 1.55)
}
pub fn dolly_z(d: usize) -> f32 {
    deck_z(d) - 2.75
}
pub const DOLLY_Y: f32 = 0.55;
pub const DECK_LOW: f32 = 0.58;
const CHASSIS_Y: f32 = 0.45;
const ARM_L: f32 = 1.9;
const DECK_HX: f32 = 1.05;
const DECK_HZ: f32 = 1.35;
const DECK_T: f32 = 0.1;

/// Stan załadunku: przesunięcie kontenera `k` względem jego miejsca (None – nie ma go), wysokość pomostów (m).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Loading {
    pub cans: [Option<Vec3>; 7],
    pub deck: [f32; 2],
    pub bulk: bool,
    /// Kontener w ruchu przy drzwiach `d` (indeks) i jego faza: 0 – na wózku, 1 – zjeżdża na pomost, 2 – w górę,
    /// 3 – przez drzwi, 4 – po rolkach na miejsce.
    pub moving: [Option<(usize, u8)>; 2],
}

/// Czasy faz jednego kontenera (s): zjazd z wózka, podnoszenie, przejazd przez drzwi, opuszczenie pomostu.
const T_SLIDE: f32 = 1.2;
const T_LIFT: f32 = 1.6;
const T_IN: f32 = 1.6;
const T_DOWN: f32 = 1.4;
const ROLL_V: f32 = 0.9;
/// Odstęp między kontenerami jednych drzwi.
pub const PERIOD: f32 = T_SLIDE + T_LIFT + T_IN + T_DOWN;

/// Czas pełnego ładowania drzwi `d` (bez przyspieszenia).
pub fn hold_time(d: usize) -> f32 {
    let n = ORDER[d].iter().filter(|&&k| k != usize::MAX).count();
    let last = ORDER[d][n - 1];
    (n - 1) as f32 * PERIOD + T_SLIDE + T_LIFT + T_IN + (slots()[last] - door_x(d)).abs() / ROLL_V + 0.4
}

/// Stan w chwili: `tf`, `ta` – czas od początku ładowania przedniej i tylnej ładowni (ujemny – jeszcze nie).
pub fn loading(tf: f32, ta: f32, bulk: bool) -> Loading {
    let mut out = Loading { bulk, ..Default::default() };
    let sl = slots();
    for (d, t) in [(0usize, tf), (1, ta)] {
        let order: Vec<usize> = ORDER[d].iter().copied().filter(|&k| k != usize::MAX).collect();
        let dx = door_x(d);
        let (zp, zd) = (deck_z(d), dolly_z(d));
        let mut deck = 0.0f32;
        for (i, &k) in order.iter().enumerate() {
            let u = t - i as f32 * PERIOD;
            let at = |x: f32, y: f32, z: f32| Vec3::new(x - sl[k], y - HOLD_FLOOR, z);
            let lift = |s: f32| DECK_LOW + (HOLD_FLOOR - DECK_LOW) * crate::story::sm(s);
            let roll = (sl[k] - dx).abs() / ROLL_V;
            let p = if u < 0.0 {
                // czeka na wózku tylko następny
                if i == 0 || u > -PERIOD + T_SLIDE {
                    out.moving[d] = Some((k, 0));
                    Some(at(dx, DOLLY_Y, zd))
                } else {
                    None
                }
            } else if u < T_SLIDE {
                out.moving[d] = Some((k, 1));
                Some(at(dx, DOLLY_Y + (DECK_LOW - DOLLY_Y) * u / T_SLIDE, zd + (zp - zd) * crate::story::sm(u / T_SLIDE)))
            } else if u < T_SLIDE + T_LIFT {
                let s = (u - T_SLIDE) / T_LIFT;
                deck = deck.max(crate::story::sm(s));
                out.moving[d] = Some((k, 2));
                Some(at(dx, lift(s), zp))
            } else if u < T_SLIDE + T_LIFT + T_IN {
                let s = (u - T_SLIDE - T_LIFT) / T_IN;
                deck = 1.0;
                out.moving[d] = Some((k, 3));
                Some(at(dx, HOLD_FLOOR, zp * (1.0 - crate::story::sm(s))))
            } else {
                let s = u - T_SLIDE - T_LIFT - T_IN;
                deck = deck.max(1.0 - crate::story::sm(s / T_DOWN));
                if s < roll {
                    out.moving[d] = Some((k, 4));
                    let x = dx + (sl[k] - dx) * crate::story::sm(s / roll);
                    Some(at(x, HOLD_FLOOR, 0.0))
                } else {
                    Some(Vec3::ZERO)
                }
            };
            out.cans[k] = p;
        }
        out.deck[d] = DECK_LOW + (HOLD_FLOOR - DECK_LOW) * deck;
    }
    out
}

fn loaders(m: &mut MeshBuilder) {
    let h = Part::Hold.id();
    let g = super::a320::GROUND - super::a320::DY;
    for d in 0..2 {
        let xc = CARGO[d].0;
        let (zp, zd) = (deck_z(d), dolly_z(d));
        let base = h | node::bits(N_LOADER + d as u32);
        // podwozie podnośnika: rama, koła
        boxm(m, q(xc, (g + CHASSIS_Y) / 2.0 + 0.1, zp), Vec3::new(DECK_HX + 0.1, (CHASSIS_Y - g) / 2.0 - 0.1, DECK_HZ), GSE_D, base);
        for sx in [-1.0f32, 1.0] {
            for sz in [-1.0f32, 1.0] {
                m.add(&Piece::cylinder(q(xc + sx * (DECK_HX - 0.15), g + 0.16, zp + sz * (DECK_HZ + 0.05)), Vec3::Z, 0.16, 0.14, 14), TYRE, base);
            }
        }
        // wózek z kontenerem: platforma z rolkami, dyszel, koła
        boxm(m, q(xc, DOLLY_Y - 0.06, zd), Vec3::new(0.85, 0.06, 1.3), GSE, base);
        for dz in [-0.9f32, -0.3, 0.3, 0.9] {
            m.add(&Piece::tube(q(xc - 0.8, DOLLY_Y + 0.005, zd + dz), q(xc + 0.8, DOLLY_Y + 0.005, zd + dz), 0.012, 6), STEEL, base);
        }
        for sx in [-1.0f32, 1.0] {
            for sz in [-1.0f32, 1.0] {
                m.add(&Piece::cylinder(q(xc + sx * 0.6, g + 0.15, zd + sz * 1.0), Vec3::X, 0.15, 0.1, 12), TYRE, base);
            }
        }
        m.add(&Piece::tube(q(xc - 0.85, DOLLY_Y - 0.1, zd), q(xc - 1.8, g + 0.35, zd), 0.03, 6), GSE_D, base);
        // pomost: płyta z rolkami i barierkami po bokach (od strony samolotu otwarta)
        let dp = h | node::bits(N_DECK + d as u32);
        let top = DECK_LOW;
        boxm(m, q(xc, top - DECK_T / 2.0, zp), Vec3::new(DECK_HX, DECK_T / 2.0, DECK_HZ), GSE, dp);
        for dz in [-1.0f32, -0.5, 0.0, 0.5, 1.0] {
            m.add(&Piece::tube(q(xc - DECK_HX + 0.05, top + 0.005, zp + dz), q(xc + DECK_HX - 0.05, top + 0.005, zp + dz), 0.014, 6), STEEL, dp);
        }
        for sx in [-1.0f32, 1.0] {
            let x = xc + sx * (DECK_HX - 0.03);
            for zz in [zp - DECK_HZ + 0.05, zp + DECK_HZ - 0.4] {
                m.add(&Piece::tube(q(x, top, zz), q(x, top + 0.9, zz), 0.02, 6), GSE, dp);
            }
            m.add(&Piece::tube(q(x, top + 0.9, zp - DECK_HZ + 0.05), q(x, top + 0.9, zp + DECK_HZ - 0.4), 0.02, 6), GSE, dp);
        }
        // ramiona nożyc (płasko, na wysokości podwozia – pozy obracają je wokół środka)
        for (j, s) in [(0u32, 1.0f32), (1, -1.0)] {
            let ap = h | node::bits(N_ARM + 2 * d as u32 + j);
            for sz in [-1.0f32, 1.0] {
                let z = zp + sz * (DECK_HZ - 0.2) + s * 0.06;
                boxm(m, q(xc, CHASSIS_Y, z), Vec3::new(ARM_L / 2.0, 0.04, 0.03), GSE_D, ap);
            }
        }
    }
    // kontenery (z bagażem w środku nie widać – zamknięte) i bagaż luzem
    for (k, x) in slots().into_iter().enumerate() {
        for (pc, mat) in container(x) {
            m.add(&pc, mat, h | node::bits(N_CANS + k as u32));
        }
    }
    let mut k = 0;
    for x in crate::geom::lin(26.35, 27.6, 4) {
        for z in [-0.55f32, -0.05, 0.45] {
            let hh = 0.12 + 0.04 * (k % 3) as f32;
            boxm(m, q(x, HOLD_FLOOR + hh + 0.01, z), Vec3::new(0.17, hh, 0.24), BAG[k % 4], h | node::bits(N_BULK));
            k += 1;
        }
    }
}

pub fn add(m: &mut MeshBuilder) {
    water(m);
    fire(m);
    loaders(m);
}

/// Pozy: załadunek tylko w laboratorium (`st.loading`), poza nim sprzęt i kontenery ukryte.
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    let hide = world * Mat4::from_scale(Vec3::ZERO);
    let Some(l) = st.loading else {
        for n in N_CANS..N_ARM + 4 {
            out[n as usize] = hide;
        }
        return;
    };
    for (k, c) in l.cans.iter().enumerate() {
        out[(N_CANS + k as u32) as usize] = match c {
            Some(d) => world * Mat4::from_translation(*d),
            None => hide,
        };
    }
    out[N_BULK as usize] = if l.bulk { world } else { hide };
    for d in 0..2 {
        out[(N_LOADER + d as u32) as usize] = world;
        let top = l.deck[d];
        out[(N_DECK + d as u32) as usize] = world * Mat4::from_translation(Vec3::Y * (top - DECK_LOW));
        // nożyce: ramiona długości ARM_L między podwoziem a spodem pomostu
        let hgt = (top - DECK_T - CHASSIS_Y).clamp(0.0, ARM_L * 0.95);
        let a = (hgt / ARM_L).asin();
        let c0 = q(CARGO[d].0, CHASSIS_Y, 0.0);
        let c1 = c0 + Vec3::Y * hgt / 2.0;
        for (j, s) in [(0u32, 1.0f32), (1, -1.0)] {
            out[(N_ARM + 2 * d as u32 + j) as usize] = world * Mat4::from_translation(c1) * Mat4::from_rotation_z(s * a) * Mat4::from_translation(-c0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tanks_fit_under_floor() {
        let w = WATER_TANK.0;
        assert!(w[1] - WATER_TANK.1 > bottom(w[0]) + 0.05, "zbiornik wody wystaje pod kadłub");
        assert!(w[1] + WATER_TANK.1 < 3.38);
        assert!(WATER_TANK.2 + WATER_TANK.1 * 0.35 < inner(w[0], w[1]));
        let y = waste_y();
        assert!(y + WASTE_R < FLOOR - 0.05, "zbiornik ścieków sięga podłogi");
        assert!(WASTE_HL < inner(WASTE_X, y));
        // pojemności ok. 200 l i 170 l
        let vw = std::f32::consts::PI * WATER_TANK.1.powi(2) * 2.0 * WATER_TANK.2;
        let vs = std::f32::consts::PI * WASTE_R.powi(2) * 2.0 * WASTE_HL;
        assert!((vw - 0.2).abs() < 0.03 && (vs - 0.17).abs() < 0.03, "{vw} {vs}");
    }

    #[test]
    fn containers_end_in_slots() {
        let l = loading(hold_time(0) + 1.0, hold_time(1) + 1.0, true);
        assert!(l.cans.iter().all(|c| c.is_some_and(|d| d.length() < 1e-4)));
        let l = loading(-1.0, -1.0, false);
        assert_eq!(l.cans.iter().filter(|c| c.is_some()).count(), 2, "na wózkach czekają po jednym");
        // kontener zawsze wjeżdża przez drzwi: w chwili przejazdu jego x mieści się w otworze
        for d in 0..2 {
            let w = CARGO[d].2;
            assert!(door_x(d) >= CARGO[d].0 - w / 2.0 && door_x(d) + CAN_L <= CARGO[d].0 + w / 2.0);
        }
    }
}
