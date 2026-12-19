//! APU A320 (Honeywell 131-9A) w stożku ogonowym, widoczne w przekroju – w całości za ścianą ogniową, na osi
//! stożka. Od przodu: rozrusznik-prądnica na skrzynce napędów (z misą olejową, filtrem, wziernikiem oleju, modułem
//! paliwowym i chłodnicą oleju), sprężarka obciążeniowa z kierownicą wlotową (IGV) i ślimakiem zbierającym
//! powietrze dla samolotu, komora wlotowa zasilana kanałem od klapy na prawej burcie stożka, dwustopniowa sprężarka
//! promieniowa części napędowej, pierścieniowa komora spalania z odwróconym przepływem (wtryskiwacze na kolektorze
//! paliwa, dwie świece z przewodami od wzbudnicy), trzystopniowa turbina osiowa z wieńcem termopar EGT, eżektor
//! (zasysa powietrze chłodzące olej), tłumik i rura wylotowa do dyszy na końcu stożka. APU wisi na trzech
//! zastrzałach z amortyzatorami. Przewód upustowy z zaworem idzie przez ścianę ogniową do przodu, odgałęzienie
//! z zaworem przeciwpompażowym zrzuca nadmiar powietrza do eżektora. Butla gaśnicza stoi przed ścianą ogniową,
//! dysza gaśnicza i pętle czujników pożaru – w przedziale.
//!
//! Układ części przeniesiony z modelu APU A350 (ta sama budowa rodziny Honeywell) i pomniejszony do wielkości
//! 131-9A (ok. 1,4 m z tłumikiem, średnica ok. 0,65 m) – rysowany w „układzie APU” (oś na wysokości `AY`, stare
//! położenia wzdłuż osi) i przeniesiony skalą `S` do stożka A320, na prawą burtę (wlot z klapą na prawej burcie).
//! Ruchome: wirnik (wał z wirnikami) i przepustnica zaworu upustowego; klapa wlotu – w `a320_lights`.

use std::f32::consts::PI;

use glam::{Mat4, Quat, Vec3};

use super::a320::{fus_row, fus_shell, node, pt, Part, DX, DY};
use crate::geom::{lin, Mat, MeshBuilder, Piece};

/// Węzły: wirnik, przepustnica zaworu upustowego.
pub const N_ROT: u32 = 92;
pub const N_VALVE: u32 = 93;

/// Układ APU: oś (y) i początek prądnicy (x); w samolocie (układ pomiarów): początek prądnicy, wysokość osi,
/// skala, ściana ogniowa i koniec stożka.
const AY: f32 = 0.45;
const LX0: f32 = 33.36;
const X0: f32 = 33.55;
const Y0: f32 = 4.80;
const S: f32 = 0.72;
pub const FW_X: f32 = 33.30;
const TAIL: f32 = 37.29;

/// Położenia elementów wzdłuż osi (x od–do).
const X_GEN: (f32, f32) = (33.36, 33.66);
const X_GB: (f32, f32) = (33.64, 33.86);
const X_LC: (f32, f32) = (33.86, 34.1);
const X_PL: (f32, f32) = (34.1, 34.28);
const X_PC: (f32, f32) = (34.28, 34.6);
const X_CB: (f32, f32) = (34.6, 34.9);
const X_TB: (f32, f32) = (34.9, 35.12);
const X_EDU: (f32, f32) = (35.2, 35.42);
const X_MUF: (f32, f32) = (35.42, 35.98);
/// Butla gaśnicza (przed ścianą ogniową) i środek przepustnicy zaworu upustowego.
const BOTTLE: Vec3 = Vec3::new(32.78, 0.86, 0.32);
const VALVE: Vec3 = Vec3::new(33.5, AY + 0.66, 0.0);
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
const RUBBER: Mat = Mat::new(0x26292e, 0.2);
const STRUT: Mat = Mat::metal(0x6b7280, 0.5);
const FUEL: Mat = Mat::metal(0xb45309, 0.45);
const WIRE: Mat = Mat::new(0x334155, 0.3);
const LOOP: Mat = Mat::new(0xd9a33a, 0.4);
const DARK: Mat = Mat::new(0x1f2937, 0.4);

/// Ściana ogniowa w układzie APU.
const APU_FW_X: f32 = LX0 + (FW_X - X0) / S;

/// Z układu APU do układu samolotu (program), prawa burta.
fn w(q: Vec3) -> Vec3 {
    pt(X0 + (q.x - LX0) * S, Y0 + (q.y - AY) * S, -q.z * S)
}
/// Z układu samolotu (program, lewa burta) do układu APU.
fn local(p: Vec3) -> Vec3 {
    Vec3::new(LX0 + (p.x - DX - X0) / S, AY + (p.y - DY - Y0) / S, p.z / S)
}
fn wv(v: Vec<Vec3>) -> Vec<Vec3> {
    v.into_iter().map(w).collect()
}

fn put(m: &mut MeshBuilder, pc: &Piece, mat: Mat, part: u32) {
    m.add(&pc.transformed(|q| {
        let p = w(q);
        Vec3::new(p.x, p.y, -p.z)
    }).mirrored_z(), mat, part);
}
fn put_all(m: &mut MeshBuilder, ps: &[Piece], mat: Mat, part: u32) {
    for pc in ps {
        put(m, pc, mat, part);
    }
}

/// Punkt poszycia stożka (x w układzie APU, kąt od grzbietu ku burcie, odsunięcie wzdłuż promienia – ujemne do
/// środka) w układzie APU.
fn shell(lx: f32, th: f32, off: f32) -> Vec3 {
    let x = X0 + (lx - LX0) * S;
    let (y, z) = fus_shell(x, th);
    let r = fus_row(x);
    let c = Vec3::new(x, 0.5 * (r[0] + r[1]), 0.0);
    let p = Vec3::new(x, y, z);
    let q = p + (p - c).normalize() * off;
    local(pt(q.x, q.y, q.z))
}

/// Klapa wlotu (`a320_lights`): środek i zawias w układzie APU.
fn flap_mid_l() -> Vec3 {
    let (p, n) = super::a320_skin::at_angle(34.03, 129.0);
    local(p - n * 0.02)
}
fn flap_hinge_l() -> Vec3 {
    local(super::a320_skin::at_angle(34.35, 129.0).0)
}
/// Dysza wylotu na końcu stożka (układ APU).
fn nozzle_l() -> Vec3 {
    local(pt(TAIL, fus_row(TAIL)[3], 0.0))
}
/// Przewód upustowy od zaworu do przodu: przez ścianę ogniową, nad grodzią tylną do kadłuba (układ APU).
fn bleed_fwd_l() -> [Vec3; 3] {
    let y = BLEED_Y;
    [Vec3::new(APU_FW_X, y + 0.03, 0.0), local(pt(32.6, Y0 + (y - AY) * S + 0.05, 0.0)), local(pt(31.7, Y0 + (y - AY) * S + 0.12, 0.0))]
}

/* ------------------------------------------------------------------ punkty dla nakładki (układ samolotu) */

pub fn flow_cold() -> Vec<Vec3> {
    wv(flow_cold_l())
}
pub fn flow_hot() -> Vec<Vec3> {
    wv(flow_hot_l())
}
pub fn flow_bleed(open: bool) -> Vec<Vec3> {
    wv(flow_bleed_l(open))
}
pub fn stations() -> [Vec3; 5] {
    stations_l().map(w)
}
pub fn burners() -> Vec<Vec3> {
    wv(burners_l())
}
pub fn gen_center() -> Vec3 {
    w(gen_center_l())
}
pub fn bay_center() -> Vec3 {
    w(bay_center_l())
}
pub fn bleed_end() -> Vec3 {
    w(bleed_end_l())
}
pub fn bottle() -> Vec3 {
    w(BOTTLE)
}
pub fn valve() -> Vec3 {
    w(VALVE)
}
/// Oś APU (punkt na osi).
pub fn axis() -> Vec3 {
    w(Vec3::new(LX0, AY, 0.0))
}

fn c0() -> Vec3 {
    Vec3::new(0.0, AY, 0.0)
}

fn rev(m: &mut MeshBuilder, prof: &[(f32, f32)], mat: Mat, part: u32) {
    put(m, &Piece::revolve(prof, 48, c0()), mat, part);
}

/// Pierścień o przekroju kołowym wokół osi APU: w `x`, promień `big`, grubość `small`.
fn torus(m: &mut MeshBuilder, x: f32, big: f32, small: f32, mat: Mat, part: u32) {
    let prof: Vec<(f32, f32)> = (0..=12).map(|k| {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        (x + small * a.cos(), big + small * a.sin())
    }).collect();
    put(m, &Piece::revolve(&prof, 40, c0()), mat, part);
}

/// Punkt na okręgu wokół osi APU: `x`, promień `r`, kąt `a` (0 – w górę, π/2 – ku lewej burcie).
fn ring_pt(x: f32, r: f32, a: f32) -> Vec3 {
    Vec3::new(x, AY + r * a.cos(), r * a.sin())
}

/// Łamana z rur (przewody).
fn pipe(m: &mut MeshBuilder, pts: &[Vec3], r: f32, mat: Mat, part: u32) {
    for w in pts.windows(2) {
        put(m, &Piece::tube(w[0], w[1], r, 14), mat, part);
    }
    for q in &pts[1..pts.len() - 1] {
        put(m, &Piece::sphere(*q, r, 8), mat, part);
    }
}

fn bx(m: &mut MeshBuilder, c: Vec3, half: Vec3, mat: Mat, part: u32) {
    put_all(m, &Piece::cuboid(c, half), mat, part);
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
            put(m, &pc.transformed(|q| t.transform_point3(q)), mat, part);
        }
    }
}

/// Wirnik promieniowy: tarcza z piastą wyprofilowaną ku wlotowi (`dir` – strona wlotu: −1 przód, +1 tył) i łopatki.
fn impeller(m: &mut MeshBuilder, x: f32, r: f32, w: f32, dir: f32, part: u32) {
    let (front, back) = (x + dir * w / 2.0, x - dir * w / 2.0);
    put(m, &Piece::revolve(&[(front, 0.03), (front, r * 0.32), (back, r), (back - dir * 0.012, r), (back - dir * 0.012, 0.03)], 32, c0()), ROT, part);
    blades(m, x, r, w, 13, true, ROT, part);
}

/// Stopień turbiny: tarcza i wieniec łopatek.
fn turbine_stage(m: &mut MeshBuilder, x: f32, r: f32, part: u32) {
    put(m, &Piece::cylinder(Vec3::new(x, AY, 0.0), Vec3::X, r * 0.55, 0.035, 28), ROT, part);
    blades(m, x, r, 0.045, 26, false, ROT, part);
}



/// Kanał wlotowy: od klapy do komory wlotowej (od dołu, po lewej).
fn inlet_path() -> Vec<Vec3> {
    let xm = (X_PL.0 + X_PL.1) / 2.0;
    vec![flap_mid_l(), Vec3::new(xm, AY - 0.5, 0.36), Vec3::new(xm, AY - 0.4, 0.16)]
}


/// Droga powietrza do spalania: klapa → komora wlotowa → dwie sprężarki napędowe → komora spalania.
fn flow_cold_l() -> Vec<Vec3> {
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
fn flow_hot_l() -> Vec<Vec3> {
    let n = nozzle_l();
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
fn flow_bleed_l(open: bool) -> Vec<Vec3> {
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
        v.extend(bleed_fwd_l());
    }
    v
}


/// Koniec przewodu upustowego w kadłubie (dalej do klimatyzacji i silników).
fn bleed_end_l() -> Vec3 {
    bleed_fwd_l()[2]
}

/// Stacje z liczbami ciśnienia i temperatury: wlot, za sprężarką, przed turbiną, wylot, powietrze dla samolotu.
fn stations_l() -> [Vec3; 5] {
    [
        flap_mid_l() + Vec3::new(0.0, -0.25, 0.1),
        Vec3::new(X_PC.0 + 0.1, AY + 0.82, 0.2),
        Vec3::new(X_TB.1, AY + 0.4, 0.3),
        Vec3::new(X_MUF.1, AY + 0.42, 0.0),
        Vec3::new(VALVE.x - 0.2, BLEED_Y + 0.22, 0.0),
    ]
}

/// Wtryskiwacze komory spalania (żar przy pracy): punkty na obwodzie od strony patrzącego.
fn burners_l() -> Vec<Vec3> {
    (0..6).map(|k| ring_pt((X_CB.0 + X_CB.1) / 2.0, 0.31, k as f32 / 5.0 * std::f32::consts::PI)).collect()
}

/// Środek rozrusznika-prądnicy.
fn gen_center_l() -> Vec3 {
    Vec3::new((X_GEN.0 + X_GEN.1) / 2.0, AY, 0.0)
}

/// Środek przedziału APU (pożar, środek gaśniczy).
fn bay_center_l() -> Vec3 {
    Vec3::new((X_LC.0 + X_TB.1) / 2.0, AY, 0.25)
}

pub fn add(m: &mut MeshBuilder) {
    use std::f32::consts::PI;
    let p = Part::Apu.id();
    let rot = p | node::bits(N_ROT);
    let valve = p | node::bits(N_VALVE);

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
    put(m, &Piece::cylinder(Vec3::new(gx, AY - 0.32, 0.25), Vec3::Y, 0.045, 0.14, 16), OIL, p); // filtr oleju
    put(m, &Piece::cylinder(Vec3::new(gx, AY - 0.24, 0.25), Vec3::Y, 0.012, 0.02, 10), RED, p); // wskaźnik zatkania
    put(m, &Piece::cylinder(Vec3::new(X_GB.0 + 0.04, AY - 0.18, 0.22), Vec3::Z, 0.025, 0.012, 14), Mat::new(0xf2c94c, 0.8), p); // wziernik oleju
    put(m, &Piece::cylinder(Vec3::new(gx, AY + 0.3, 0.12), Vec3::Y, 0.03, 0.05, 12), DARK, p); // korek wlewu
    // moduł paliwowy (pompa i dozownik) na boku skrzynki, z przewodem od ściany ogniowej
    let fcu = Vec3::new(gx, AY - 0.05, 0.3);
    bx(m, fcu, Vec3::new(0.09, 0.08, 0.05), Mat::metal(0x9ca3af, 0.55), p);
    bx(m, fcu + Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.04, 0.025, 0.03), DARK, p); // złącze elektryczne
    let fuel_in = shell(APU_FW_X, PI - 0.55, -0.2);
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
            put(m, &Piece::sphere(w[0].lerp(w[1], t), 0.066, 8), CASE_D, p); // opaski kanału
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
            put(m, &pc.transformed(|v| t.transform_point3(v)), CASE_D, p); // łopatki kierownicy wlotowej
        }
    }
    let act = ring_pt(X_LC.1 - 0.02, 0.33, 1.1);
    put(m, &Piece::cylinder(act + Vec3::new(-0.08, 0.0, 0.0), Vec3::X, 0.025, 0.16, 12), Mat::metal(0x6b7280, 0.5), p); // siłownik IGV
    pipe(m, &[act + Vec3::new(0.0, -0.03, 0.0), ring_pt(X_LC.1 - 0.01, 0.24, 1.2)], 0.008, STRUT, p);

    // ---- komora wlotowa (wspólna dla obu sprężarek) z siatką ochronną i kanałem od klapy
    rev(m, &[(X_PL.0, 0.3), (X_PL.0 + 0.03, 0.44), (X_PL.1 - 0.03, 0.44), (X_PL.1, 0.32)], CASE_D, p);
    let ip = inlet_path();
    pipe(m, &ip, 0.12, DUCT, p);
    put(m, &Piece::sphere(ip[2], 0.125, 10), Mat::new(0x4b5563, 0.3), p); // siatka na wejściu do komory
    // siłownik klapy wlotu
    let hinge = flap_hinge_l();
    pipe(m, &[hinge + Vec3::new(-0.15, 0.22, -0.1), flap_mid_l() + Vec3::new(0.0, 0.06, -0.03)], 0.018, STRUT, p);
    put(m, &Piece::sphere(hinge + Vec3::new(-0.15, 0.22, -0.1), 0.035, 10), DARK, p);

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
        put(m, &Piece::cylinder(plug, (plug - ring_pt(X_CB.0 + 0.12, 0.0, a)).normalize(), 0.018, 0.05, 10), Mat::metal(0xe5e7eb, 0.6), p);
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
    let n = nozzle_l();
    put(m, &Piece::tube(Vec3::new(X_MUF.1, AY + 0.03, 0.0), n, 0.2, 24), EXH, p);
    put(m, &Piece::tube(Vec3::new(X_EDU.0 - 0.03, AY, 0.0), Vec3::new(X_MUF.1, AY + 0.03, 0.0), 0.2, 24), Mat::metal(0x4a4642, 0.4), p); // rura wewnętrzna (perforowana)

    // ---- wał z wirnikami (ruchomy), łożysko przednie
    put(m, &Piece::tube(Vec3::new(X_GEN.0 + 0.02, AY, 0.0), Vec3::new(X_TB.1, AY, 0.0), 0.035, 12), ROT, rot);
    put(m, &Piece::cylinder(Vec3::new(X_GEN.1 - 0.02, AY, 0.0), Vec3::X, 0.06, 0.04, 16), DARK, rot);

    // ---- mocowanie: trzy zastrzały z amortyzatorami (dwa przednie przy skrzynce, jeden tylny przy turbinie)
    for (x, th, at) in [(gx, 0.7f32, ring_pt(gx, 0.27, 0.7)), (gx, -0.7, ring_pt(gx, 0.27, -0.7)), (X_TB.0 + 0.05, 0.0, ring_pt(X_TB.0 + 0.05, 0.33, 0.0))] {
        let fp = shell(x - 0.1, th, -0.075);
        pipe(m, &[fp, at], 0.018, STRUT, p);
        put(m, &Piece::cylinder(fp, (at - fp).normalize(), 0.045, 0.05, 14), RUBBER, p);
        put(m, &Piece::sphere(at, 0.03, 10), RUBBER, p);
    }

    // ---- przewód upustowy z zaworem i zaworem przeciwpompażowym (zrzut do eżektora)
    let lcx = lc_out.x;
    pipe(m, &[Vec3::new(lcx, BLEED_Y, 0.0), VALVE + Vec3::new(0.05, 0.0, 0.0)], 0.075, DUCT, p);
    let fwd = bleed_fwd_l();
    pipe(m, &[VALVE - Vec3::new(0.05, 0.0, 0.0), fwd[0], fwd[1], fwd[2]], 0.075, DUCT, p);
    put(m, &Piece::cylinder(VALVE, Vec3::X, 0.095, 0.08, 16), Mat::metal(0x4b5563, 0.5), p);
    bx(m, VALVE + Vec3::new(0.0, 0.13, 0.0), Vec3::new(0.05, 0.04, 0.05), DARK, p); // siłownik zaworu
    put(m, &Piece::cylinder(VALVE, Vec3::X, 0.07, 0.012, 16), RED, valve);
    let scv = Vec3::new(lcx + 0.3, BLEED_Y + 0.02, 0.18);
    pipe(m, &[Vec3::new(lcx, BLEED_Y, 0.05), Vec3::new(lcx + 0.1, BLEED_Y + 0.02, 0.18), scv, Vec3::new(X_CB.1, AY + 0.5, 0.2), Vec3::new(X_EDU.0 - 0.02, AY + 0.3, 0.12)], 0.045, DUCT, p);
    put(m, &Piece::cylinder(scv, Vec3::X, 0.065, 0.07, 14), Mat::metal(0x4b5563, 0.5), p);
    bx(m, scv + Vec3::new(0.0, 0.09, 0.0), Vec3::new(0.035, 0.03, 0.035), DARK, p);

    // ---- gaśnica: butla przed ścianą ogniową (z nabojem i manometrem), przewód przez ścianę do dyszy w przedziale
    put(m, &Piece::sphere(BOTTLE, 0.15, 14), RED, p);
    put(m, &Piece::cylinder(BOTTLE + Vec3::new(0.0, -0.17, 0.0), Vec3::Y, 0.03, 0.05, 12), Mat::metal(0x9ca3af, 0.5), p); // nabój
    put(m, &Piece::cylinder(BOTTLE + Vec3::new(0.0, 0.0, 0.16), Vec3::Z, 0.03, 0.02, 14), Mat::new(0xf8fafc, 0.6), p); // manometr
    for (dz, dy) in [(0.08f32, 0.13f32), (-0.08, 0.13)] {
        bx(m, BOTTLE + Vec3::new(0.0, dy, dz), Vec3::new(0.02, 0.05, 0.015), STRUT, p); // uchwyty
    }
    let nz = Vec3::new(X_LC.0, AY + 0.48, 0.3);
    pipe(m, &[BOTTLE + Vec3::new(0.0, -0.19, 0.0), Vec3::new(BOTTLE.x + 0.1, BOTTLE.y - 0.2, 0.32), Vec3::new(APU_FW_X + 0.1, AY + 0.5, 0.32), nz], 0.016, DUCT, p);
    put(m, &Piece::cylinder(nz, Vec3::X, 0.025, 0.04, 10), DARK, p); // dysza gaśnicza
    // pętle czujników pożaru na ścianach przedziału (góra i dół, z obejmami)
    for (y, z) in [(AY + 0.52, 0.4f32), (AY - 0.48, 0.38)] {
        let pts = [Vec3::new(X_GB.0, y, z), Vec3::new(X_PC.1, y + (y - AY) * 0.08, z), Vec3::new(X_TB.1 + 0.1, y - (y - AY) * 0.15, z - 0.05)];
        pipe(m, &pts, 0.009, LOOP, p);
        for w in pts.windows(2) {
            for t in lin(0.2, 0.8, 3) {
                put(m, &Piece::sphere(w[0].lerp(w[1], t), 0.016, 6), DARK, p);
            }
        }
    }
    // maszt odwadniający przedziału: krótka łopatka pod spodem stożka, przewód z misy olejowej
    let dm = shell(X_GB.1 + 0.06, PI, 0.0);
    bx(m, dm + Vec3::new(0.02, -0.035, 0.0), Vec3::new(0.045, 0.035, 0.006), STRUT, p);
    pipe(m, &[Vec3::new(X_GB.1 - 0.04, AY - 0.37, 0.0), Vec3::new(X_GB.1 + 0.06, AY - 0.4, 0.0), dm], 0.01, DUCT, p);

}


/// Ściana ogniowa: tarcza w przekroju stożka (stal nierdzewna), z obu stron.
pub fn firewall(m: &mut MeshBuilder) {
    let p = Part::Apu.id();
    let ths = lin(0.0, 2.0 * PI, 64);
    let r = fus_row(FW_X);
    let c = pt(FW_X, 0.5 * (r[0] + r[1]), 0.0);
    let rim: Vec<Vec3> = ths.iter().map(|&t| {
        let (y, z) = fus_shell(FW_X, t);
        let q = pt(FW_X, y, z);
        q + (c - q).normalize() * 0.03
    }).collect();
    let mid: Vec<Vec3> = rim.iter().map(|q| c + (*q - c) * 0.5).collect();
    m.add(&Piece::loft(&[rim, mid, vec![c; ths.len()]], false), Mat::metal(0xa8a29e, 0.55), p);
}

/// Wirnik (obrót, rad) i przepustnica zaworu upustowego (otwarcie 0–1).
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, rot_a: f32, valve_open: f32) {
    let c = axis();
    out[N_ROT as usize] = world * Mat4::from_translation(c) * Mat4::from_rotation_x(rot_a) * Mat4::from_translation(-c);
    let v = valve();
    out[N_VALVE as usize] = world * Mat4::from_translation(v) * Mat4::from_rotation_z((1.0 - valve_open) * std::f32::consts::FRAC_PI_2) * Mat4::from_translation(-v);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apu_fits_in_tail_cone() {
        // największy promień APU (ok. 0,46 w układzie APU) mieści się w stożku przy komorze spalania
        let x = X0 + ((X_CB.0 + X_CB.1) / 2.0 - LX0) * S;
        let r = fus_row(x);
        let rr = 0.46 * S;
        assert!(Y0 + rr < r[0] - 0.1 && Y0 - rr > r[1] + 0.1 && rr < r[2] - 0.1, "x {x}: {r:?}");
        assert!(w(Vec3::new(X_GEN.0, AY, 0.0)).x > pt(FW_X, 0.0, 0.0).x);
        let n = nozzle_l();
        assert!((w(n).x - pt(TAIL, 0.0, 0.0).x).abs() < 0.01);
    }
}
