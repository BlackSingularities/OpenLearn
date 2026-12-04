//! APU w stożku ogonowym (Honeywell HGT1700, pochodna rodziny 331), widoczne w przekroju – w całości za ścianą
//! ogniową, na osi stożka. Od przodu: rozrusznik-prądnica na skrzynce napędów (z misą olejową, filtrem, wziernikiem
//! oleju, modułem paliwowym i chłodnicą oleju), sprężarka obciążeniowa z kierownicą wlotową (IGV) i ślimakiem
//! zbierającym powietrze dla samolotu, komora wlotowa zasilana kanałem od klapy w spodzie stożka, dwustopniowa
//! sprężarka promieniowa części napędowej, pierścieniowa komora spalania z odwróconym przepływem (wtryskiwacze na
//! kolektorze paliwa, dwie świece z przewodami od wzbudnicy), trzystopniowa turbina osiowa z wieńcem termopar
//! EGT, eżektor (zasysa powietrze chłodzące olej), tłumik i rura wylotowa do dyszy na końcu stożka.
//! APU wisi na trzech zastrzałach z amortyzatorami przy wręgach przedziału. Przewód upustowy z zaworem idzie przez
//! ścianę ogniową do przodu, odgałęzienie z zaworem przeciwpompażowym zrzuca nadmiar powietrza do eżektora. Butla
//! gaśnicza stoi przed ścianą ogniową, dysza gaśnicza i pętle czujników pożaru – w przedziale.
//! Ruchome: wirnik (wał z wirnikami), klapa wlotu i przepustnica zaworu upustowego.

use glam::{Mat4, Quat, Vec3};

use super::a350::{fus_pt, fus_sec, node, Part, TAIL_X};
use super::cabin::APU_FW_X;
use crate::geom::{lin, Mat, MeshBuilder, Piece};

/// Oś APU (y) – oś stożka ogonowego w miejscu APU.
pub const AY: f32 = 0.45;
/// Położenia elementów wzdłuż osi (x od–do).
pub const X_GEN: (f32, f32) = (33.36, 33.66);
pub const X_GB: (f32, f32) = (33.64, 33.86);
pub const X_LC: (f32, f32) = (33.86, 34.1);
pub const X_PL: (f32, f32) = (34.1, 34.28);
pub const X_PC: (f32, f32) = (34.28, 34.6);
pub const X_CB: (f32, f32) = (34.6, 34.9);
pub const X_TB: (f32, f32) = (34.9, 35.12);
pub const X_EDU: (f32, f32) = (35.2, 35.42);
pub const X_MUF: (f32, f32) = (35.42, 35.98);
/// Klapa wlotu (na spodzie stożka, lewa burta): zakres x i kątów θ (od grzbietu ku lewej burcie).
pub const FLAP: (f32, f32, f32, f32) = (33.98, 34.38, 2.22, 2.62);
/// Butla gaśnicza (przed ścianą ogniową) i środek przepustnicy zaworu upustowego.
pub const BOTTLE: Vec3 = Vec3::new(32.78, 0.86, 0.32);
pub const VALVE: Vec3 = Vec3::new(33.5, AY + 0.66, 0.0);
/// Wysokość przewodu upustowego nad osią.
const BLEED_Y: f32 = AY + 0.66;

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
const RUBBER: Mat = Mat::new(0x26292e, 0.2);
const STRUT: Mat = Mat::metal(0x6b7280, 0.5);
const FUEL: Mat = Mat::metal(0xb45309, 0.45);
const WIRE: Mat = Mat::new(0x334155, 0.3);
const LOOP: Mat = Mat::new(0xd9a33a, 0.4);
const FRAME: Mat = Mat::new(0x7fa8a3, 0.35);
const DARK: Mat = Mat::new(0x1f2937, 0.4);

fn c0() -> Vec3 {
    Vec3::new(0.0, AY, 0.0)
}

fn rev(m: &mut MeshBuilder, prof: &[(f32, f32)], mat: Mat, part: u32) {
    m.add(&Piece::revolve(prof, 48, c0()), mat, part);
}

/// Pierścień o przekroju kołowym wokół osi APU: w `x`, promień `big`, grubość `small`.
fn torus(m: &mut MeshBuilder, x: f32, big: f32, small: f32, mat: Mat, part: u32) {
    let prof: Vec<(f32, f32)> = (0..=12).map(|k| {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        (x + small * a.cos(), big + small * a.sin())
    }).collect();
    m.add(&Piece::revolve(&prof, 40, c0()), mat, part);
}

/// Punkt na okręgu wokół osi APU: `x`, promień `r`, kąt `a` (0 – w górę, π/2 – ku lewej burcie).
fn ring_pt(x: f32, r: f32, a: f32) -> Vec3 {
    Vec3::new(x, AY + r * a.cos(), r * a.sin())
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

fn bx(m: &mut MeshBuilder, c: Vec3, half: Vec3, mat: Mat, part: u32) {
    m.add_all(&Piece::cuboid(c, half), mat, part);
}

/// Wieniec łopatek wokół osi: wirnik promieniowy (sprężarka) albo osiowy (turbina, kierownica).
fn blades(m: &mut MeshBuilder, x: f32, r: f32, w: f32, n: usize, radial: bool, mat: Mat, part: u32) {
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let rr = if radial { r * 0.68 } else { r * 0.8 };
        let tw = if radial { 0.25 } else { 0.55 };
        let t = Mat4::from_translation(Vec3::new(x, AY + a.cos() * rr, a.sin() * rr)) * Mat4::from_quat(Quat::from_rotation_x(a) * Quat::from_rotation_y(tw));
        let half = Vec3::new(w * if radial { 0.47 } else { 0.4 }, r * if radial { 0.3 } else { 0.2 }, 0.005);
        for pc in Piece::cuboid(Vec3::ZERO, half) {
            m.add(&pc.transformed(|q| t.transform_point3(q)), mat, part);
        }
    }
}

/// Wirnik promieniowy: tarcza z piastą wyprofilowaną ku wlotowi (`dir` – strona wlotu: −1 przód, +1 tył) i łopatki.
fn impeller(m: &mut MeshBuilder, x: f32, r: f32, w: f32, dir: f32, part: u32) {
    let (front, back) = (x + dir * w / 2.0, x - dir * w / 2.0);
    m.add(&Piece::revolve(&[(front, 0.03), (front, r * 0.32), (back, r), (back - dir * 0.012, r), (back - dir * 0.012, 0.03)], 32, c0()), ROT, part);
    blades(m, x, r, w, 13, true, ROT, part);
}

/// Stopień turbiny: tarcza i wieniec łopatek.
fn turbine_stage(m: &mut MeshBuilder, x: f32, r: f32, part: u32) {
    m.add(&Piece::cylinder(Vec3::new(x, AY, 0.0), Vec3::X, r * 0.55, 0.035, 28), ROT, part);
    blades(m, x, r, 0.045, 26, false, ROT, part);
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

/// Kanał wlotowy: od klapy do komory wlotowej (od dołu, po lewej).
fn inlet_path() -> Vec<Vec3> {
    let xm = (X_PL.0 + X_PL.1) / 2.0;
    vec![flap_mid(), Vec3::new(xm, AY - 0.5, 0.36), Vec3::new(xm, AY - 0.4, 0.16)]
}

/// Środek wylotu spalin na końcu stożka.
pub fn nozzle() -> Vec3 {
    Vec3::new(TAIL_X - 0.02, fus_sec(TAIL_X).0, 0.0)
}

/// Droga powietrza do spalania: klapa → komora wlotowa → dwie sprężarki napędowe → komora spalania.
pub fn flow_cold() -> Vec<Vec3> {
    let mut v = inlet_path();
    v.extend([
        Vec3::new(X_PC.0 + 0.04, AY - 0.2, 0.12),
        Vec3::new(X_PC.0 + 0.16, AY - 0.3, 0.12),
        Vec3::new(X_PC.1 - 0.04, AY - 0.34, 0.12),
        Vec3::new(X_CB.0 + 0.04, AY - 0.38, 0.12),
    ]);
    v
}

/// Droga spalin: komora spalania (z zawróceniem) → turbina → eżektor i tłumik → dysza.
pub fn flow_hot() -> Vec<Vec3> {
    let n = nozzle();
    vec![
        Vec3::new(X_CB.0 + 0.04, AY - 0.38, 0.12),
        Vec3::new(X_CB.1 - 0.04, AY - 0.36, 0.12),
        Vec3::new(X_CB.1 - 0.06, AY - 0.27, 0.11),
        Vec3::new(X_TB.0, AY - 0.22, 0.1),
        Vec3::new(X_TB.1, AY - 0.18, 0.08),
        Vec3::new(X_EDU.1, AY - 0.04, 0.05),
        Vec3::new(X_MUF.1, AY + 0.03, 0.03),
        n,
    ]
}

/// Powietrze dla samolotu: komora wlotowa → sprężarka obciążeniowa → ślimak → przewód upustowy (do zaworu,
/// a przy otwartym zaworze – przez ścianę ogniową do przodu).
pub fn flow_bleed(open: bool) -> Vec<Vec3> {
    let xm = (X_LC.0 + X_LC.1) / 2.0;
    let mut v = inlet_path();
    v.extend([
        Vec3::new(X_LC.1 + 0.02, AY - 0.2, 0.12),
        Vec3::new(X_LC.1 - 0.06, AY - 0.06, 0.1),
        Vec3::new(xm, AY + 0.3, 0.06),
        Vec3::new(xm, BLEED_Y, 0.02),
        VALVE,
    ]);
    if open {
        v.extend(bleed_fwd());
    }
    v
}

/// Przewód upustowy od zaworu do przodu (przez ścianę ogniową).
fn bleed_fwd() -> [Vec3; 3] {
    [Vec3::new(APU_FW_X, BLEED_Y + 0.03, 0.0), Vec3::new(32.2, BLEED_Y + 0.1, 0.0), Vec3::new(30.6, BLEED_Y + 0.25, 0.0)]
}

/// Koniec przewodu upustowego w kadłubie (dalej do klimatyzacji i silników).
pub fn bleed_end() -> Vec3 {
    bleed_fwd()[2]
}

/// Stacje z liczbami ciśnienia i temperatury: wlot, za sprężarką, przed turbiną, wylot, powietrze dla samolotu.
pub fn stations() -> [Vec3; 5] {
    [
        flap_mid() + Vec3::new(0.0, -0.25, 0.1),
        Vec3::new(X_PC.0 + 0.1, AY + 0.82, 0.2),
        Vec3::new(X_TB.1, AY + 0.4, 0.3),
        Vec3::new(X_MUF.1, AY + 0.42, 0.0),
        Vec3::new(VALVE.x - 0.2, BLEED_Y + 0.22, 0.0),
    ]
}

/// Wtryskiwacze komory spalania (żar przy pracy): punkty na obwodzie od strony patrzącego.
pub fn burners() -> Vec<Vec3> {
    (0..6).map(|k| ring_pt((X_CB.0 + X_CB.1) / 2.0, 0.31, k as f32 / 5.0 * std::f32::consts::PI)).collect()
}

/// Środek rozrusznika-prądnicy.
pub fn gen_center() -> Vec3 {
    Vec3::new((X_GEN.0 + X_GEN.1) / 2.0, AY, 0.0)
}

/// Środek przedziału APU (pożar, środek gaśniczy).
pub fn bay_center() -> Vec3 {
    Vec3::new((X_LC.0 + X_TB.1) / 2.0, AY, 0.25)
}

pub fn build(m: &mut MeshBuilder) {
    use std::f32::consts::PI;
    let p = Part::Apu.id();
    let rot = p | (node::APU_ROT << 16);
    let flap = p | (node::APU_FLAP << 16);
    let valve = p | (node::APU_VALVE << 16);

    // ---- przedział: wręgi stożka za ścianą ogniową (z ognioodporną wykładziną na wewnętrznej stronie)
    for x in lin(APU_FW_X + 0.4, TAIL_X - 0.35, 6) {
        let ths = lin(-PI, PI, 48);
        let ring = |off: f32, dx: f32| -> Vec<Vec3> { ths.iter().map(|&t| fus_pt(x + dx, t, off)).collect() };
        m.add(&Piece::loft(&[ring(-0.012, -0.02), ring(-0.07, -0.02), ring(-0.07, 0.02), ring(-0.012, 0.02)], false), FRAME, p);
    }

    // ---- rozrusznik-prądnica: obudowa z żebrami chłodzącymi, skrzynka zacisków, przewody zasilające do przodu
    rev(m, &[(X_GEN.0, 0.03), (X_GEN.0, 0.1), (X_GEN.0 + 0.03, 0.16), (X_GEN.1 - 0.03, 0.17), (X_GEN.1, 0.19), (X_GEN.1, 0.03)], GEN, p);
    for x in lin(X_GEN.0 + 0.06, X_GEN.1 - 0.06, 6) {
        torus(m, x, 0.17, 0.008, GEN, p);
    }
    let tb = Vec3::new(X_GEN.0 + 0.12, AY + 0.2, 0.0);
    bx(m, tb, Vec3::new(0.07, 0.04, 0.06), DARK, p);
    for dz in [-0.03f32, 0.0, 0.03] {
        pipe(m, &[tb + Vec3::new(-0.04, 0.03, dz), Vec3::new(X_GEN.0 - 0.06, AY + 0.32, dz + 0.1), Vec3::new(APU_FW_X, AY + 0.36, dz + 0.16), Vec3::new(32.4, AY + 0.42, dz + 0.2)], 0.012, WIRE, p);
    }

    // ---- skrzynka napędów: obudowa, misa olejowa, filtr z czerwonym wskaźnikiem, wziernik, korek wlewu
    let gx = (X_GB.0 + X_GB.1) / 2.0;
    rev(m, &[(X_GB.0, 0.03), (X_GB.0, 0.24), (X_GB.0 + 0.04, 0.27), (X_GB.1 - 0.03, 0.27), (X_GB.1, 0.22), (X_GB.1, 0.03)], GB, p);
    bx(m, Vec3::new(gx, AY - 0.3, 0.0), Vec3::new(0.1, 0.07, 0.2), GB, p); // misa olejowa
    m.add(&Piece::cylinder(Vec3::new(gx, AY - 0.32, 0.25), Vec3::Y, 0.045, 0.14, 16), OIL, p); // filtr oleju
    m.add(&Piece::cylinder(Vec3::new(gx, AY - 0.24, 0.25), Vec3::Y, 0.012, 0.02, 10), RED, p); // wskaźnik zatkania
    m.add(&Piece::cylinder(Vec3::new(X_GB.0 + 0.04, AY - 0.18, 0.22), Vec3::Z, 0.025, 0.012, 14), Mat::new(0xf2c94c, 0.8), p); // wziernik oleju
    m.add(&Piece::cylinder(Vec3::new(gx, AY + 0.3, 0.12), Vec3::Y, 0.03, 0.05, 12), DARK, p); // korek wlewu
    // moduł paliwowy (pompa i dozownik) na boku skrzynki, z przewodem od ściany ogniowej
    let fcu = Vec3::new(gx, AY - 0.05, 0.3);
    bx(m, fcu, Vec3::new(0.09, 0.08, 0.05), Mat::metal(0x9ca3af, 0.55), p);
    bx(m, fcu + Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.04, 0.025, 0.03), DARK, p); // złącze elektryczne
    let fuel_in = fus_pt(APU_FW_X, PI - 0.55, -0.2);
    pipe(m, &[fuel_in, Vec3::new(APU_FW_X + 0.25, fuel_in.y + 0.1, 0.42), fcu + Vec3::new(-0.05, -0.08, 0.04)], 0.016, FUEL, p);
    // chłodnica oleju na skrzynce z kanałem powietrza do eżektora (powietrze zasysa wylot spalin)
    let oc = Vec3::new(gx, AY + 0.34, -0.12);
    bx(m, oc, Vec3::new(0.11, 0.06, 0.12), Mat::metal(0x8a9199, 0.5), p);
    for k in 0..8 {
        bx(m, oc + Vec3::new(-0.09 + k as f32 * 0.026, 0.065, 0.0), Vec3::new(0.004, 0.006, 0.11), DARK, p); // żeberka
    }
    let oc_duct = [oc + Vec3::new(0.11, 0.0, 0.0), Vec3::new(X_PL.1, AY + 0.47, -0.1), Vec3::new(X_TB.1, AY + 0.44, -0.08), Vec3::new(X_EDU.0 + 0.05, AY + 0.32, -0.05)];
    pipe(m, &oc_duct, 0.06, DUCT, p);
    for w in oc_duct.windows(2) {
        for t in [0.33f32, 0.66] {
            m.add(&Piece::sphere(w[0].lerp(w[1], t), 0.066, 8), CASE_D, p); // opaski kanału
        }
    }

    // ---- sprężarka obciążeniowa: kierownica wlotowa (IGV) z siłownikiem, obudowa, ślimak zbierający powietrze
    rev(m, &[(X_LC.0, 0.22), (X_LC.0 + 0.04, 0.29), (X_LC.0 + 0.12, 0.33), (X_LC.1, 0.3), (X_LC.1, 0.22)], CASE, p);
    torus(m, (X_LC.0 + X_LC.1) / 2.0 - 0.02, 0.34, 0.075, CASE, p); // ślimak
    let lc_out = ring_pt((X_LC.0 + X_LC.1) / 2.0 - 0.02, 0.38, 0.0);
    pipe(m, &[lc_out, Vec3::new(lc_out.x, BLEED_Y, 0.0)], 0.085, DUCT, p);
    impeller(m, X_LC.1 - 0.07, 0.27, 0.1, 1.0, rot); // wlot od tyłu (od komory wlotowej)
    for k in 0..16 {
        let a = k as f32 / 16.0 * std::f32::consts::TAU;
        let q = ring_pt(X_LC.1 - 0.01, 0.17, a);
        let t = Mat4::from_translation(q) * Mat4::from_quat(Quat::from_rotation_x(a) * Quat::from_rotation_y(0.4));
        for pc in Piece::cuboid(Vec3::ZERO, Vec3::new(0.02, 0.05, 0.003)) {
            m.add(&pc.transformed(|v| t.transform_point3(v)), CASE_D, p); // łopatki kierownicy wlotowej
        }
    }
    let act = ring_pt(X_LC.1 - 0.02, 0.33, 1.1);
    m.add(&Piece::cylinder(act + Vec3::new(-0.08, 0.0, 0.0), Vec3::X, 0.025, 0.16, 12), Mat::metal(0x6b7280, 0.5), p); // siłownik IGV
    pipe(m, &[act + Vec3::new(0.0, -0.03, 0.0), ring_pt(X_LC.1 - 0.01, 0.24, 1.2)], 0.008, STRUT, p);

    // ---- komora wlotowa (wspólna dla obu sprężarek) z siatką ochronną i kanałem od klapy
    rev(m, &[(X_PL.0, 0.3), (X_PL.0 + 0.03, 0.44), (X_PL.1 - 0.03, 0.44), (X_PL.1, 0.32)], CASE_D, p);
    let ip = inlet_path();
    pipe(m, &ip, 0.12, DUCT, p);
    m.add(&Piece::sphere(ip[2], 0.125, 10), Mat::new(0x4b5563, 0.3), p); // siatka na wejściu do komory
    // siłownik klapy wlotu
    let (hinge, _) = flap_hinge();
    pipe(m, &[hinge + Vec3::new(-0.15, 0.22, -0.1), flap_mid() + Vec3::new(0.0, 0.06, -0.03)], 0.018, STRUT, p);
    m.add(&Piece::sphere(hinge + Vec3::new(-0.15, 0.22, -0.1), 0.035, 10), DARK, p);

    // ---- część napędowa: dwie sprężarki promieniowe z dyfuzorami i kanałem przejściowym
    rev(m, &[(X_PC.0, 0.26), (X_PC.0 + 0.06, 0.34), (X_PC.0 + 0.14, 0.36), (X_PC.0 + 0.18, 0.3), (X_PC.1 - 0.1, 0.37), (X_PC.1, 0.39)], CASE, p);
    impeller(m, X_PC.0 + 0.08, 0.27, 0.09, -1.0, rot);
    impeller(m, X_PC.0 + 0.24, 0.27, 0.09, -1.0, rot);
    for k in 0..6 {
        let a = 0.2 + k as f32 / 6.0 * std::f32::consts::TAU;
        pipe(m, &[ring_pt(X_PC.0 + 0.12, 0.35, a), ring_pt(X_PC.0 + 0.16, 0.39, a + 0.1), ring_pt(X_PC.0 + 0.2, 0.33, a + 0.2)], 0.022, CASE_D, p); // kanały przejściowe
    }

    // ---- komora spalania: obudowa, płomieniówka, kolektor paliwa z wtryskiwaczami, świece z przewodami
    rev(m, &[(X_CB.0, 0.39), (X_CB.0 + 0.04, 0.42), (X_CB.1 - 0.04, 0.42), (X_CB.1, 0.36), (X_CB.1, 0.3)], HOT, p);
    rev(m, &[(X_CB.0 + 0.04, 0.27), (X_CB.0 + 0.1, 0.35), (X_CB.1 - 0.06, 0.36), (X_CB.1 - 0.03, 0.31), (X_CB.1 - 0.06, 0.26)], LINER, p);
    let xn = X_CB.1 - 0.06;
    torus(m, xn, 0.46, 0.012, FUEL, p); // kolektor paliwa
    for k in 0..10 {
        let a = k as f32 / 10.0 * std::f32::consts::TAU;
        pipe(m, &[ring_pt(xn, 0.46, a), ring_pt(xn, 0.4, a)], 0.012, FUEL, p); // wtryskiwacze
    }
    pipe(m, &[fcu + Vec3::new(0.05, -0.08, 0.04), Vec3::new(X_PL.0, AY - 0.25, 0.42), ring_pt(xn, 0.46, 2.0)], 0.012, FUEL, p);
    let exc = Vec3::new(X_PL.0 + 0.06, AY + 0.25, 0.38);
    bx(m, exc, Vec3::new(0.07, 0.05, 0.035), Mat::new(0x334155, 0.45), p); // wzbudnica zapłonu
    for a in [0.9f32, 2.1] {
        let plug = ring_pt(X_CB.0 + 0.12, 0.43, a);
        m.add(&Piece::cylinder(plug, (plug - ring_pt(X_CB.0 + 0.12, 0.0, a)).normalize(), 0.018, 0.05, 10), Mat::metal(0xe5e7eb, 0.6), p);
        pipe(m, &[exc + Vec3::new(0.06, 0.0, 0.0), Vec3::new(X_PC.1, AY + 0.3, 0.45), plug], 0.008, Mat::metal(0xc0c6cc, 0.5), p);
    }

    // ---- turbina: trzy stopnie wirnika, kierownice między nimi, obudowa, wieniec termopar EGT
    rev(m, &[(X_TB.0, 0.32), (X_TB.0 + 0.1, 0.31), (X_TB.1, 0.29), (X_TB.1, 0.27)], TURB, p);
    for (k, r) in [0.25f32, 0.26, 0.27].iter().enumerate() {
        let x = X_TB.0 + 0.035 + k as f32 * 0.07;
        turbine_stage(m, x, *r, rot);
        blades(m, x - 0.033, *r, 0.02, 20, false, TURB, p); // kierownica
    }
    let tx = X_TB.1 + 0.03;
    torus(m, tx, 0.32, 0.008, Mat::metal(0xc0c6cc, 0.5), p);
    for k in 0..8 {
        let a = k as f32 / 8.0 * std::f32::consts::TAU;
        pipe(m, &[ring_pt(tx, 0.32, a), ring_pt(tx, 0.22, a)], 0.006, Mat::metal(0xc0c6cc, 0.5), p); // termopary
    }

    // ---- wylot: zbieracz, eżektor (szczelina zasysająca powietrze chłodzące), tłumik z komorami, rura do dyszy
    rev(m, &[(X_TB.1, 0.27), (X_EDU.0, 0.22)], EXH, p);
    rev(m, &[(X_EDU.0 - 0.04, 0.34), (X_EDU.0, 0.3), (X_EDU.1, 0.28), (X_MUF.0, 0.28)], EXH, p);
    rev(m, &[(X_MUF.0, 0.28), (X_MUF.0 + 0.03, 0.3), (X_MUF.1 - 0.03, 0.3), (X_MUF.1, 0.24)], EXH, p);
    for x in lin(X_MUF.0 + 0.08, X_MUF.1 - 0.08, 5) {
        torus(m, x, 0.305, 0.012, Mat::metal(0x57534e, 0.5), p); // opaski komór tłumika
    }
    let n = nozzle();
    m.add(&Piece::tube(Vec3::new(X_MUF.1, AY + 0.03, 0.0), n, 0.2, 24), EXH, p);
    m.add(&Piece::tube(Vec3::new(X_EDU.0 - 0.03, AY, 0.0), Vec3::new(X_MUF.1, AY + 0.03, 0.0), 0.2, 24), Mat::metal(0x4a4642, 0.4), p); // rura wewnętrzna (perforowana)

    // ---- wał z wirnikami (ruchomy), łożysko przednie
    m.add(&Piece::tube(Vec3::new(X_GEN.0 + 0.02, AY, 0.0), Vec3::new(X_TB.1, AY, 0.0), 0.035, 12), ROT, rot);
    m.add(&Piece::cylinder(Vec3::new(X_GEN.1 - 0.02, AY, 0.0), Vec3::X, 0.06, 0.04, 16), DARK, rot);

    // ---- mocowanie: trzy zastrzały z amortyzatorami (dwa przednie przy skrzynce, jeden tylny przy turbinie)
    for (x, th, at) in [(gx, 0.7f32, ring_pt(gx, 0.27, 0.7)), (gx, -0.7, ring_pt(gx, 0.27, -0.7)), (X_TB.0 + 0.05, 0.0, ring_pt(X_TB.0 + 0.05, 0.33, 0.0))] {
        let fp = fus_pt(x - 0.1, th, -0.075);
        pipe(m, &[fp, at], 0.018, STRUT, p);
        m.add(&Piece::cylinder(fp, (at - fp).normalize(), 0.045, 0.05, 14), RUBBER, p);
        m.add(&Piece::sphere(at, 0.03, 10), RUBBER, p);
    }

    // ---- przewód upustowy z zaworem i zaworem przeciwpompażowym (zrzut do eżektora)
    let lcx = lc_out.x;
    pipe(m, &[Vec3::new(lcx, BLEED_Y, 0.0), VALVE + Vec3::new(0.05, 0.0, 0.0)], 0.075, DUCT, p);
    let fwd = bleed_fwd();
    pipe(m, &[VALVE - Vec3::new(0.05, 0.0, 0.0), fwd[0], fwd[1], fwd[2]], 0.075, DUCT, p);
    m.add(&Piece::cylinder(VALVE, Vec3::X, 0.095, 0.08, 16), Mat::metal(0x4b5563, 0.5), p);
    bx(m, VALVE + Vec3::new(0.0, 0.13, 0.0), Vec3::new(0.05, 0.04, 0.05), DARK, p); // siłownik zaworu
    m.add(&Piece::cylinder(VALVE, Vec3::X, 0.07, 0.012, 16), RED, valve);
    let scv = Vec3::new(lcx + 0.3, BLEED_Y + 0.02, 0.18);
    pipe(m, &[Vec3::new(lcx, BLEED_Y, 0.05), Vec3::new(lcx + 0.1, BLEED_Y + 0.02, 0.18), scv, Vec3::new(X_CB.1, AY + 0.5, 0.2), Vec3::new(X_EDU.0 - 0.02, AY + 0.3, 0.12)], 0.045, DUCT, p);
    m.add(&Piece::cylinder(scv, Vec3::X, 0.065, 0.07, 14), Mat::metal(0x4b5563, 0.5), p);
    bx(m, scv + Vec3::new(0.0, 0.09, 0.0), Vec3::new(0.035, 0.03, 0.035), DARK, p);

    // ---- gaśnica: butla przed ścianą ogniową (z nabojem i manometrem), przewód przez ścianę do dyszy w przedziale
    m.add(&Piece::sphere(BOTTLE, 0.15, 14), RED, p);
    m.add(&Piece::cylinder(BOTTLE + Vec3::new(0.0, -0.17, 0.0), Vec3::Y, 0.03, 0.05, 12), Mat::metal(0x9ca3af, 0.5), p); // nabój
    m.add(&Piece::cylinder(BOTTLE + Vec3::new(0.0, 0.0, 0.16), Vec3::Z, 0.03, 0.02, 14), Mat::new(0xf8fafc, 0.6), p); // manometr
    for (dz, dy) in [(0.08f32, 0.13f32), (-0.08, 0.13)] {
        bx(m, BOTTLE + Vec3::new(0.0, dy, dz), Vec3::new(0.02, 0.05, 0.015), STRUT, p); // uchwyty
    }
    let nz = Vec3::new(X_LC.0, AY + 0.48, 0.3);
    pipe(m, &[BOTTLE + Vec3::new(0.0, -0.19, 0.0), Vec3::new(BOTTLE.x + 0.1, BOTTLE.y - 0.2, 0.32), Vec3::new(APU_FW_X + 0.1, AY + 0.5, 0.32), nz], 0.016, DUCT, p);
    m.add(&Piece::cylinder(nz, Vec3::X, 0.025, 0.04, 10), DARK, p); // dysza gaśnicza
    // pętle czujników pożaru na ścianach przedziału (góra i dół, z obejmami)
    for (y, z) in [(AY + 0.52, 0.4f32), (AY - 0.48, 0.38)] {
        let pts = [Vec3::new(X_GB.0, y, z), Vec3::new(X_PC.1, y + (y - AY) * 0.08, z), Vec3::new(X_TB.1 + 0.1, y - (y - AY) * 0.15, z - 0.05)];
        pipe(m, &pts, 0.009, LOOP, p);
        for w in pts.windows(2) {
            for t in lin(0.2, 0.8, 3) {
                m.add(&Piece::sphere(w[0].lerp(w[1], t), 0.016, 6), DARK, p);
            }
        }
    }
    // maszt odwadniający przedziału: krótka łopatka pod spodem stożka, przewód z misy olejowej
    let dm = fus_pt(X_GB.1 + 0.06, PI, 0.0);
    bx(m, dm + Vec3::new(0.02, -0.035, 0.0), Vec3::new(0.045, 0.035, 0.006), STRUT, p);
    pipe(m, &[Vec3::new(X_GB.1 - 0.04, AY - 0.37, 0.0), Vec3::new(X_GB.1 + 0.06, AY - 0.4, 0.0), dm], 0.01, DUCT, p);

    // ---- klapa wlotu: płat poszycia z zawiasem na tylnej krawędzi (rysowany względem zawiasu) i ramka otworu
    let xs: Vec<f32> = (0..=4).map(|i| FLAP.0 + (FLAP.1 - FLAP.0) * i as f32 / 4.0).collect();
    let ts: Vec<f32> = (0..=5).map(|j| FLAP.2 + (FLAP.3 - FLAP.2) * j as f32 / 5.0).collect();
    m.add(&Piece::grid(&xs, &ts, |x, t| fus_pt(x, t, 0.006), None), SKIN, flap);
    m.add(&Piece::grid(&xs, &ts, |x, t| fus_pt(x, t, -0.01), None), CASE_D, flap); // usztywnienie od środka
    for (a, b) in [((FLAP.0, FLAP.2), (FLAP.1, FLAP.2)), ((FLAP.0, FLAP.3), (FLAP.1, FLAP.3)), ((FLAP.0, FLAP.2), (FLAP.0, FLAP.3))] {
        let pts: Vec<Vec3> = lin(0.0, 1.0, 5).iter().map(|&u| fus_pt(a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u, -0.02)).collect();
        pipe(m, &pts, 0.012, CASE_D, p); // ramka otworu
    }
}

/// Macierze ruchomych części APU: obrót wirnika (rad), otwarcie klapy (0–1), otwarcie zaworu (0–1).
pub fn pose(out: &mut [Mat4], rot_a: f32, flap_open: f32, valve_open: f32) {
    let c = c0();
    out[node::APU_ROT as usize] = Mat4::from_translation(c) * Mat4::from_rotation_x(rot_a) * Mat4::from_translation(-c);
    let (h, axis) = flap_hinge();
    out[node::APU_FLAP as usize] = Mat4::from_translation(h) * Mat4::from_axis_angle(axis, -flap_open * 0.62) * Mat4::from_translation(-h);
    out[node::APU_VALVE as usize] = Mat4::from_translation(VALVE) * Mat4::from_rotation_z((1.0 - valve_open) * std::f32::consts::FRAC_PI_2) * Mat4::from_translation(-VALVE);
}
