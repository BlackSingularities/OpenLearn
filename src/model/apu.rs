//! APU w stożku ogonowym (widoczne w przekroju): rozrusznik-prądnica i skrzynka napędów ze zbiornikiem oleju,
//! sprężarka obciążeniowa (powietrze dla samolotu), komora wlotowa, sprężarka napędowa, komora spalania z
//! płomieniówką, turbina, kanał wylotowy z tłumikiem, wlot z klapą na spodzie stożka, przewód upustowy z
//! zaworem i butla gaśnicza. Ruchome: wirnik (wał z wirnikami), klapa wlotu i przepustnica zaworu upustowego.

use glam::{Mat4, Quat, Vec3};

use super::a350::{fus_pt, node, Part, AFT};
use crate::geom::{Mat, MeshBuilder, Piece};

/// Oś APU (y) i położenia elementów wzdłuż osi (x).
pub const AY: f32 = 0.41;
pub const X_WALL: f32 = 32.75 + AFT;
pub const X_GEN: (f32, f32) = (32.92 + AFT, 33.3 + AFT);
pub const X_GB: (f32, f32) = (33.28 + AFT, 33.48 + AFT);
pub const X_LC: (f32, f32) = (33.48 + AFT, 33.76 + AFT);
pub const X_PL: (f32, f32) = (33.76 + AFT, 33.96 + AFT);
pub const X_PC: (f32, f32) = (33.96 + AFT, 34.22 + AFT);
pub const X_CB: (f32, f32) = (34.22 + AFT, 34.58 + AFT);
pub const X_TB: (f32, f32) = (34.58 + AFT, 34.86 + AFT);
pub const X_EXH: f32 = 36.1 + AFT;
/// Klapa wlotu (na spodzie stożka, lewa burta): zakres x i kątów θ (od grzbietu ku lewej burcie).
pub const FLAP: (f32, f32, f32, f32) = (33.62 + AFT, 34.02 + AFT, 2.22, 2.62);
/// Butla gaśnicza i środek przepustnicy zaworu upustowego.
pub const BOTTLE: Vec3 = Vec3::new(32.4 + AFT, 0.75, 0.3);
pub const VALVE: Vec3 = Vec3::new(33.3 + AFT, AY + 0.62, 0.0);

const CASE: Mat = Mat::metal(0x9aa3ad, 0.6);
const CASE_D: Mat = Mat::metal(0x7f8790, 0.55);
const HOT: Mat = Mat::metal(0xb9a07a, 0.6);
const LINER: Mat = Mat::new(0x5a3a22, 0.4);
const TURB: Mat = Mat::metal(0x8d7a66, 0.6);
const EXH: Mat = Mat::metal(0x6c6560, 0.5);
const DUCT: Mat = Mat::metal(0xc7ccd1, 0.65);
const GEN: Mat = Mat::metal(0x5d6b7a, 0.5);
const GB: Mat = Mat::metal(0x7a7f86, 0.5);
const OIL: Mat = Mat::new(0xa07a2c, 0.45);
const ROT: Mat = Mat::metal(0xc0c6cc, 0.75);
const RED: Mat = Mat::new(0xc0262d, 0.5);
const SKIN: Mat = Mat::new(0xe9edf1, 0.5);

fn rev(m: &mut MeshBuilder, prof: &[(f32, f32)], mat: Mat, part: u32) {
    m.add(&Piece::revolve(prof, 48, Vec3::new(0.0, AY, 0.0)), mat, part);
}

/// Łamana z rur (przewody).
fn pipe(m: &mut MeshBuilder, pts: &[Vec3], r: f32, mat: Mat, part: u32) {
    for w in pts.windows(2) {
        m.add(&Piece::tube(w[0], w[1], r, 14), mat, part);
    }
    for q in &pts[1..pts.len() - 1] {
        m.add(&Piece::sphere(*q, r, 8), mat, part);
    }
}

/// Wirnik: tarcza z łopatkami (promieniowa – sprężarka, osiowa – turbina) wokół osi APU.
fn rotor(m: &mut MeshBuilder, x: f32, r: f32, w: f32, blades: usize, radial: bool, part: u32) {
    let (r0, r1) = if radial { (r * 0.55, r * 0.95) } else { (r * 0.45, r * 0.5) };
    m.add(&Piece::revolve(&[(x - w / 2.0, 0.02), (x - w / 2.0, r0), (x + w / 2.0, r1), (x + w / 2.0, 0.02)], 32, Vec3::new(0.0, AY, 0.0)), ROT, part);
    for i in 0..blades {
        let a = i as f32 / blades as f32 * std::f32::consts::TAU;
        let rr = r * 0.72;
        let tw = if radial { 0.25 } else { 0.5 };
        let t = Mat4::from_translation(Vec3::new(x, AY + a.cos() * rr, a.sin() * rr)) * Mat4::from_quat(Quat::from_rotation_x(a) * Quat::from_rotation_y(tw));
        let half = Vec3::new(w * if radial { 0.47 } else { 0.35 }, r * if radial { 0.27 } else { 0.25 }, 0.006);
        for pc in Piece::cuboid(Vec3::ZERO, half) {
            m.add(&pc.transformed(|q| t.transform_point3(q)), ROT, part);
        }
    }
}

/// Zawias klapy wlotu (punkt i oś).
pub fn flap_hinge() -> (Vec3, Vec3) {
    let th = (FLAP.2 + FLAP.3) / 2.0;
    let h = fus_pt(FLAP.1, th, 0.004);
    let axis = (fus_pt(FLAP.1, FLAP.3, 0.0) - fus_pt(FLAP.1, FLAP.2, 0.0)).normalize();
    (h, axis)
}

/// Środek klapy (początek kanału wlotowego).
pub fn flap_mid() -> Vec3 {
    fus_pt((FLAP.0 + FLAP.1) / 2.0, (FLAP.2 + FLAP.3) / 2.0, -0.02)
}

pub fn build(m: &mut MeshBuilder) {
    let p = Part::Apu.id();
    let rot = p | (node::APU_ROT << 16);
    let flap = p | (node::APU_FLAP << 16);
    let valve = p | (node::APU_VALVE << 16);
    // rozrusznik-prądnica i skrzynka napędów ze zbiornikiem oleju
    rev(m, &[(X_GEN.0, 0.02), (X_GEN.0, 0.08), (X_GEN.0 + 0.03, 0.17), (X_GEN.1 - 0.03, 0.18), (X_GEN.1, 0.15), (X_GEN.1, 0.02)], GEN, p);
    m.add_all(&Piece::cuboid(Vec3::new((X_GB.0 + X_GB.1) / 2.0, AY - 0.12, 0.0), Vec3::new(0.1, 0.31, 0.23)), GB, p);
    m.add_all(&Piece::cuboid(Vec3::new(X_GB.0 + 0.02, AY - 0.36, 0.3), Vec3::new(0.13, 0.1, 0.07)), OIL, p);
    // obudowy: sprężarka obciążeniowa, komora wlotowa, sprężarka napędowa, komora spalania, turbina
    rev(m, &[(X_LC.0, 0.2), (X_LC.0 + 0.06, 0.3), (X_LC.0 + 0.16, 0.37), (X_LC.1, 0.36), (X_LC.1, 0.22)], CASE, p);
    rev(m, &[(X_PL.0, 0.36), (X_PL.0 + 0.1, 0.4), (X_PL.1, 0.37)], CASE_D, p);
    rev(m, &[(X_PC.0, 0.3), (X_PC.0 + 0.1, 0.38), (X_PC.1, 0.39)], CASE, p);
    rev(m, &[(X_CB.0, 0.4), (X_CB.0 + 0.15, 0.42), (X_CB.1, 0.4), (X_CB.1, 0.33)], HOT, p);
    rev(m, &[(X_CB.0 + 0.04, 0.28), (X_CB.0 + 0.14, 0.34), (X_CB.1 - 0.06, 0.33), (X_CB.1 - 0.02, 0.27)], LINER, p);
    rev(m, &[(X_TB.0, 0.33), (X_TB.0 + 0.12, 0.31), (X_TB.1, 0.29)], TURB, p);
    // kanał wylotowy z tłumikiem do wylotu na końcu stożka
    pipe(m, &[Vec3::new(X_TB.1 - 0.02, AY, 0.0), Vec3::new(35.3 + AFT, AY + 0.03, 0.0), Vec3::new(35.8 + AFT, AY + 0.08, 0.0), Vec3::new(X_EXH + 0.2, 0.53, 0.0)], 0.2, EXH, p);
    m.add(&Piece::tube(Vec3::new(35.05 + AFT, AY + 0.02, 0.0), Vec3::new(35.6 + AFT, AY + 0.06, 0.0), 0.26, 20), EXH, p);
    // wlot: od klapy do komory wlotowej między sprężarkami
    pipe(m, &[flap_mid(), Vec3::new(33.82 + AFT, -0.05, 0.32), Vec3::new((X_PL.0 + X_PL.1) / 2.0, AY - 0.3, 0.1)], 0.11, DUCT, p);
    // przewód upustowy: od sprężarki obciążeniowej przez zawór i gródź do przodu
    pipe(m, &[Vec3::new(X_LC.0 + 0.14, AY + 0.36, 0.0), Vec3::new(X_LC.0 + 0.1, AY + 0.55, 0.0), Vec3::new(33.0 + AFT, AY + 0.62, 0.0), Vec3::new(32.0 + AFT, AY + 0.7, 0.0), Vec3::new(30.6 + AFT, AY + 0.82, 0.0)], 0.075, DUCT, p);
    m.add(&Piece::cylinder(VALVE, Vec3::X, 0.095, 0.06, 16), Mat::metal(0x4b5563, 0.5), p);
    m.add(&Piece::cylinder(VALVE, Vec3::X, 0.07, 0.012, 16), RED, valve);
    // wał z wirnikami: sprężarka obciążeniowa, napędowa, turbina
    m.add(&Piece::tube(Vec3::new(X_GEN.0, AY, 0.0), Vec3::new(X_TB.1, AY, 0.0), 0.035, 12), ROT, rot);
    rotor(m, X_LC.0 + 0.14, 0.3, 0.14, 14, true, rot);
    rotor(m, X_PC.0 + 0.13, 0.3, 0.14, 14, true, rot);
    rotor(m, X_TB.0 + 0.14, 0.28, 0.08, 24, false, rot);
    // butla gaśnicza z przewodem do przedziału i pętla czujnika pożaru
    m.add(&Piece::sphere(BOTTLE, 0.14, 12), RED, p);
    pipe(m, &[BOTTLE + Vec3::new(0.12, -0.05, 0.0), Vec3::new(X_WALL + 0.1, 0.62, 0.3), Vec3::new(33.6 + AFT, 0.85, 0.25)], 0.018, DUCT, p);
    pipe(m, &[Vec3::new(33.0 + AFT, AY + 0.45, 0.42), Vec3::new(34.4 + AFT, AY + 0.5, 0.36), Vec3::new(34.4 + AFT, AY - 0.42, 0.36), Vec3::new(33.0 + AFT, AY - 0.45, 0.42)], 0.012, Mat::new(0xd9a33a, 0.4), p);
    // klapa wlotu: płat poszycia z zawiasem na tylnej krawędzi (rysowany względem zawiasu)
    let (h, _) = flap_hinge();
    let xs: Vec<f32> = (0..=4).map(|i| FLAP.0 + (FLAP.1 - FLAP.0) * i as f32 / 4.0).collect();
    let ts: Vec<f32> = (0..=5).map(|j| FLAP.2 + (FLAP.3 - FLAP.2) * j as f32 / 5.0).collect();
    let g = Piece::grid(&xs, &ts, |x, t| fus_pt(x, t, 0.006), None);
    m.add(&g, SKIN, flap);
    let _ = h;
}

/// Macierze ruchomych części APU: obrót wirnika (rad), otwarcie klapy (0–1), otwarcie zaworu (0–1).
pub fn pose(out: &mut [Mat4], rot_a: f32, flap_open: f32, valve_open: f32) {
    let c = Vec3::new(0.0, AY, 0.0);
    out[node::APU_ROT as usize] = Mat4::from_translation(c) * Mat4::from_rotation_x(rot_a) * Mat4::from_translation(-c);
    let (h, axis) = flap_hinge();
    out[node::APU_FLAP as usize] = Mat4::from_translation(h) * Mat4::from_axis_angle(axis, -flap_open * 0.62) * Mat4::from_translation(-h);
    out[node::APU_VALVE as usize] = Mat4::from_translation(VALVE) * Mat4::from_rotation_z((1.0 - valve_open) * std::f32::consts::FRAC_PI_2) * Mat4::from_translation(-VALVE);
}
