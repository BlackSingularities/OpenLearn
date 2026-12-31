//! APU A320 (Honeywell 131-9A) w stożku ogonowym, za ścianą ogniową, na osi stożka. Od przodu:
//! rozrusznik-prądnica na skrzynce napędów (misa olejowa, filtry, wziernik, moduł paliwowy, chłodnica oleju
//! z wentylatorem), sprężarka obciążeniowa z kierownicą wlotową i ślimakiem, komora wlotowa – blaszana skrzynia
//! z siatką, zasilana z klapy na prawej burcie – jednostopniowa sprężarka promieniowa, pierścieniowa komora
//! spalania pod matą izolacyjną, dwustopniowa turbina osiowa z termoparami EGT, eżektor, tłumik i rura wylotowa.
//! Pomarańczowy kanał bierze powietrze z komory wlotowej do wentylatora chłodnicy oleju.
//!
//! Komora ma od spodu dwoje drzwi na zawiasach. Na prawych siedzą kanał wlotowy z uszczelką i maszt odwadniający,
//! więc po otwarciu odjeżdżają razem z drzwiami. Wygląd według zdjęć 131-9A i otwartej komory A320, wymiary
//! drobnych części przybliżone.
//!
//! Rysowane w „układzie APU” (oś na wysokości `AY`) i przeniesione skalą `S` do stożka A320; `z` dodatnie to prawa
//! burta. Ruchome: wirnik, przepustnica zaworu upustowego, drzwi z podpórkami; klapa wlotu – w `a320_lights`.

use std::f32::consts::{PI, TAU};

use glam::{Mat4, Quat, Vec3};

use super::a320::{fus_row, fus_shell, hinge, node, pt, Light, Part, DX, DY};
use crate::geom::{lin, Mat, MeshBuilder, Piece, F_SKIN};

/// Węzły: wirnik, przepustnica zaworu upustowego.
pub const N_ROT: u32 = 92;
pub const N_VALVE: u32 = 93;
/// Drzwi komory (lewe, prawe) i ich podpórki: cylinder i pręt.
pub const N_DOOR: u32 = 424;
const N_STAY: u32 = 426;
const N_STAY_ROD: u32 = 428;
/// Lampa robocza w komorze (świeci przy otwartych drzwiach i w przekroju).
pub const N_LAMP: u32 = 430;
/// Drzwi komory w poszyciu: x od–do i kąt górnej krawędzi (układ pomiarów, kąt jak w `fus_shell`).
pub const DOOR_X: (f32, f32) = (33.52, 35.32);
pub const DOOR_T: f32 = 44.0 / 144.0 * TAU;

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
const OIL: Mat = Mat::new(0xa07a2c, 0.45);
const ROT: Mat = Mat::metal(0xc0c6cc, 0.75);
const RED: Mat = Mat::new(0xc0262d, 0.5);
const RUBBER: Mat = Mat::new(0x26292e, 0.2);
const STRUT: Mat = Mat::metal(0x6b7280, 0.5);
const FUEL: Mat = Mat::metal(0xb45309, 0.45);
const WIRE: Mat = Mat::new(0x334155, 0.3);
const LOOP: Mat = Mat::new(0xd9a33a, 0.4);
const DARK: Mat = Mat::new(0x1f2937, 0.4);
/// Pomarańczowy kompozyt kanału chłodzenia, czarny wąż, mata izolacyjna, opaski, wiązki w białym oplocie.
const ORANGE: Mat = Mat::new(0xc4502c, 0.35);
const HOSE: Mat = Mat::new(0x2a2522, 0.4);
const BLANKET: Mat = Mat::metal(0xb3b2ab, 0.5);
const SLEEVE: Mat = Mat::new(0xa8452e, 0.35);
const LOOM: Mat = Mat::new(0xe4e1d8, 0.35);
const GREEN: Mat = Mat::metal(0x8b9584, 0.42);
const PLENUM: Mat = Mat::metal(0xc3c1b8, 0.55);
const BOLT: Mat = Mat::metal(0x5f656c, 0.6);
const DOOR_IN: Mat = Mat::new(0x9a9c94, 0.35);
const DOOR_RIB: Mat = Mat::new(0x7f827b, 0.35);
const SEAL: Mat = Mat::new(0x8e2f24, 0.3);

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
    [Vec3::new(APU_FW_X, y + 0.03, 0.0), local(pt(32.6, Y0 + (y - AY) * S + 0.05, 0.42)), local(pt(31.5, Y0 + (y - AY) * S + 0.06, 0.55))]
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

/// Przewód: łamana z zaokrąglonymi narożnikami, poprowadzona jako jedna gładka rura.
fn pipe(m: &mut MeshBuilder, pts: &[Vec3], r: f32, mat: Mat, part: u32) {
    put(m, &sweep(pts, r), mat, part);
}

fn rounded(pts: &[Vec3], r: f32) -> Vec<Vec3> {
    let mut out = vec![pts[0]];
    for k in 1..pts.len() - 1 {
        let (a, p, b) = (pts[k - 1], pts[k], pts[k + 1]);
        let cut = (0.48 * (p - a).length().min((b - p).length())).min(3.5 * r + 0.04);
        let (q0, q1) = (p + (a - p).normalize_or_zero() * cut, p + (b - p).normalize_or_zero() * cut);
        for i in 0..=6 {
            let t = i as f32 / 6.0;
            out.push(q0.lerp(p, t).lerp(p.lerp(q1, t), t));
        }
    }
    out.push(pts[pts.len() - 1]);
    out.dedup_by(|a, b| (*a - *b).length() < 1e-4);
    out
}

pub(crate) fn sweep(pts: &[Vec3], r: f32) -> Piece {
    let line = rounded(pts, r);
    let n = line.len();
    let seg = if r < 0.012 { 6 } else if r < 0.03 { 12 } else { 24 };
    let dir = |i: usize| (line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)]).normalize_or(Vec3::X);
    let mut side = dir(0).any_orthonormal_vector();
    let rows: Vec<Vec<Vec3>> = (0..n)
        .map(|i| {
            let d = dir(i);
            // rama przenoszona wzdłuż przewodu – bez skręcania
            side = (side - d * side.dot(d)).normalize_or(d.any_orthonormal_vector());
            let up = d.cross(side);
            (0..seg).map(|k| {
                let a = k as f32 / seg as f32 * TAU;
                line[i] + (side * a.cos() + up * a.sin()) * r
            }).collect()
        })
        .collect();
    Piece::loft(&rows, true)
}

/// Opaska na przewodzie w połowie odcinka a–b.
fn clamp(m: &mut MeshBuilder, a: Vec3, b: Vec3, t: f32, r: f32, w: f32, mat: Mat, part: u32) {
    let (c, d) = (a.lerp(b, t), (b - a).normalize());
    if r < 0.03 || w > 0.1 {
        put(m, &Piece::cylinder(c, d, r, w, 18), mat, part);
        return;
    }
    // szeroka opaska jest pusta w środku – w przekroju nie zamyka przewodu
    let u = d.any_orthonormal_vector();
    let v = d.cross(u);
    let ring = |r: f32, s: f32| (0..28).map(|k| c + d * s + (u * (k as f32 / 28.0 * TAU).cos() + v * (k as f32 / 28.0 * TAU).sin()) * r).collect::<Vec<_>>();
    let (i, h) = (r * 0.88, w * 0.5);
    put(m, &Piece::loft(&[ring(i, -h), ring(r, -h), ring(r, h), ring(i, h)], false), mat, part);
}

/// Cienka rurka z ceglastymi osłonami na odcinkach (jak na zdjęciach 131-9A).
fn sleeved(m: &mut MeshBuilder, pts: &[Vec3], r: f32, part: u32) {
    pipe(m, pts, r, DUCT, part);
    for w in pts.windows(2) {
        if (w[1] - w[0]).length() > 0.12 {
            clamp(m, w[0], w[1], 0.5, r * 1.7, 0.06, SLEEVE, part);
        }
    }
}

/// Wiązka przewodów w białym oplocie z ceglastymi obejmami.
fn loom(m: &mut MeshBuilder, pts: &[Vec3], part: u32) {
    for (dy, dz) in [(0.0f32, 0.0f32), (0.012, 0.004), (0.003, 0.013), (-0.009, 0.009)] {
        let v: Vec<Vec3> = pts.iter().map(|q| *q + Vec3::new(dy * 0.5, dy, dz)).collect();
        pipe(m, &v, 0.007, LOOM, part);
    }
    for w in pts.windows(2) {
        clamp(m, w[0], w[1], 0.5, 0.021, 0.02, SLEEVE, part);
    }
}

/// Kanał o przekroju zaokrąglonego prostokąta: (środek, półoś u, półoś v) kolejnych przekrojów.
fn channel(rows: &[(Vec3, Vec3, Vec3)], sharp: f32) -> Piece {
    let sp = |v: f32| v.signum() * v.abs().powf(sharp);
    let rows: Vec<Vec<Vec3>> = rows
        .iter()
        .map(|(c, u, v)| (0..40).map(|k| {
            let a = k as f32 / 40.0 * TAU;
            *c + *u * sp(a.cos()) + *v * sp(a.sin())
        }).collect())
        .collect();
    Piece::loft(&rows, false)
}

/// Wieniec śrub na kołnierzu obudowy.
fn bolts(m: &mut MeshBuilder, x: f32, r: f32, n: usize, part: u32) {
    for k in 0..n {
        put(m, &Piece::cylinder(ring_pt(x, r, (k as f32 + 0.5) / n as f32 * TAU), Vec3::X, 0.009, 0.034, 6), BOLT, part);
    }
}

fn bx(m: &mut MeshBuilder, c: Vec3, half: Vec3, mat: Mat, part: u32) {
    put_all(m, &Piece::cuboid(c, half), mat, part);
}

/// Wirnik promieniowy: powietrze wchodzi osiowo w `x0`, wychodzi na obwodzie w `x1`. Piasta wyprofilowana, łopatki
/// zakrzywione, co druga krótsza (zaczyna się dalej).
fn impeller(m: &mut MeshBuilder, x0: f32, x1: f32, (rh, rt, ro): (f32, f32, f32), n: usize, part: u32) {
    let dir = (x1 - x0).signum();
    let hub = |u: f32| (x0 + (x1 - x0) * (u * PI / 2.0).sin(), rh + (ro - rh) * (1.0 - (u * PI / 2.0).cos()));
    let tip = |u: f32| (x0 + (x1 - x0 - dir * 0.028) * (u * PI / 2.0).sin(), rt + (ro - rt) * (1.0 - (u * PI / 2.0).cos()));
    let mut prof = vec![(x0, 0.03)];
    prof.extend(lin(0.0, 1.0, 10).into_iter().map(hub));
    prof.extend([(x1 + dir * 0.012, ro), (x1 + dir * 0.012, 0.03)]);
    put(m, &Piece::revolve(&prof, 48, c0()), ROT, part);
    for k in 0..2 * n {
        let from = if k % 2 == 0 { 0.02 } else { 0.38 };
        let a0 = k as f32 / (2 * n) as f32 * TAU;
        put(m, &Piece::grid(&lin(from, 1.0, 9), &[0.0, 0.5, 1.0], |u, v| {
            let (h, t) = (hub(u), tip(u));
            let a = a0 + 0.55 * (1.0 - u).powi(2) - 0.25 * u;
            ring_pt(h.0 + (t.0 - h.0) * v, h.1 + (t.1 - h.1) * v, a)
        }, None), ROT, part);
    }
}

/// Wieniec łopatek osiowych: `x` – środek, `w` – szerokość, promienie nasady i końca, `turn` – skręt profilu.
fn vanes(m: &mut MeshBuilder, x: f32, w: f32, (r0, r1): (f32, f32), n: usize, turn: f32, mat: Mat, part: u32) {
    for k in 0..n {
        let a0 = k as f32 / n as f32 * TAU;
        put(m, &Piece::grid(&lin(0.0, 1.0, 5), &[0.0, 1.0], |u, v| {
            let r = r0 + (r1 - r0) * v;
            ring_pt(x + (u - 0.5) * w, r, a0 + turn * (u - 0.5 + 1.1 * (u * u - u)) * r0 / r)
        }, None), mat, part);
    }
}

/// Stopień turbiny: tarcza z piastą i wieniec łopatek.
fn turbine_stage(m: &mut MeshBuilder, x: f32, r: f32, part: u32) {
    let d = r * 0.66;
    put(m, &Piece::revolve(&[(x - 0.035, 0.03), (x - 0.035, 0.07), (x - 0.012, 0.09), (x - 0.02, d), (x + 0.02, d), (x + 0.012, 0.09), (x + 0.035, 0.07), (x + 0.035, 0.03)], 40, c0()), TURB, part);
    vanes(m, x, 0.042, (d, r), 34, 0.32, ROT, part);
}

/// Kierunek od osi APU do klapy wlotu (w prawo i w dół) i prostopadły do niego.
fn inlet_dir() -> (Vec3, Vec3) {
    let q = flap_mid_l() - Vec3::new(LX0, AY, 0.0);
    let d = Vec3::new(0.0, q.y, q.z).normalize();
    (d, Vec3::X.cross(d))
}
/// Środek komory wlotowej na osi.
fn plenum_c() -> Vec3 {
    Vec3::new((X_PL.0 + X_PL.1) / 2.0, AY, 0.0)
}
/// Odległość wylotu skrzyni wlotowej (kołnierza z siatką) od osi.
const MOUTH: f32 = 0.62;

/// Kanał wlotowy: od klapy do komory wlotowej (od dołu, po lewej).
fn inlet_path() -> Vec<Vec3> {
    let (d, _) = inlet_dir();
    vec![flap_mid_l(), plenum_c() + d * 0.75, plenum_c() + d * 0.32]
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
    let p = Part::Apu.id();
    front(m, p);
    core(m, p);
    exhaust(m, p);
    services(m, p);
    doors(m);
}

/// Prądnica, skrzynka napędów z osprzętem i chłodzenie oleju.
fn front(m: &mut MeshBuilder, p: u32) {
    // rozrusznik-prądnica: korpus z żebrami, kołnierz, skrzynka zacisków, grube przewody do przodu
    rev(m, &[(X_GEN.0, 0.03), (X_GEN.0, 0.10), (X_GEN.0 + 0.02, 0.145), (X_GEN.0 + 0.05, 0.16), (X_GEN.1 - 0.05, 0.165), (X_GEN.1 - 0.03, 0.185), (X_GEN.1, 0.185), (X_GEN.1, 0.03)], GEN, p);
    for x in lin(X_GEN.0 + 0.07, X_GEN.1 - 0.08, 9) {
        torus(m, x, 0.163, 0.005, CASE_D, p);
    }
    bolts(m, X_GEN.1 - 0.02, 0.172, 12, p);
    let tb = Vec3::new(X_GEN.0 + 0.12, AY + 0.19, 0.0);
    bx(m, tb, Vec3::new(0.07, 0.035, 0.06), DARK, p);
    for dz in [-0.035f32, 0.0, 0.035] {
        put(m, &Piece::cylinder(tb + Vec3::new(-0.02, 0.04, dz), Vec3::Y, 0.012, 0.03, 8), Mat::metal(0xc88a4a, 0.6), p);
        pipe(m, &[tb + Vec3::new(-0.02, 0.05, dz), Vec3::new(X_GEN.0 - 0.04, AY + 0.30, dz + 0.1), Vec3::new(APU_FW_X, AY + 0.36, dz + 0.16), Vec3::new(32.4, AY + 0.42, dz + 0.2)], 0.012, WIRE, p);
    }

    // skrzynka napędów: odlew z użebrowaniem, pokrywy na śrubach, misa olejowa
    let gx = (X_GB.0 + X_GB.1) / 2.0;
    rev(m, &[(X_GB.0, 0.03), (X_GB.0, 0.235), (X_GB.0 + 0.02, 0.26), (X_GB.0 + 0.05, 0.265), (X_GB.1 - 0.06, 0.275), (X_GB.1 - 0.04, 0.30), (X_GB.1, 0.30), (X_GB.1, 0.03)], GREEN, p);
    bolts(m, X_GB.1 - 0.02, 0.288, 24, p);
    bolts(m, X_GB.0, 0.215, 16, p);
    for k in 0..10 {
        let a = k as f32 / 10.0 * TAU + 0.2;
        pipe(m, &[ring_pt(X_GB.0 + 0.03, 0.262, a), ring_pt(X_GB.1 - 0.05, 0.274, a)], 0.008, GREEN, p);
    }
    let sump = [(0.22f32, 0.10f32, 0.20f32), (0.32, 0.10, 0.19), (0.39, 0.085, 0.13)].map(|(y, hx, hz)| (Vec3::new(gx, AY - y, 0.0), Vec3::X * hx, Vec3::Z * hz));
    put(m, &channel(&sump, 0.35), GREEN, p);
    bx(m, Vec3::new(gx, AY - 0.392, 0.0), Vec3::new(0.08, 0.006, 0.12), CASE_D, p);
    put(m, &Piece::cylinder(Vec3::new(gx, AY - 0.405, 0.05), Vec3::Y, 0.018, 0.02, 6), BOLT, p); // korek spustowy
    // pokrywa napędu od przodu, wziernik oleju, korek wlewu
    put(m, &Piece::cylinder(Vec3::new(X_GB.0 - 0.012, AY - 0.13, 0.14), Vec3::X, 0.055, 0.025, 18), CASE_D, p);
    put(m, &Piece::cylinder(Vec3::new(X_GB.0 + 0.04, AY - 0.18, 0.225), Vec3::Z, 0.03, 0.02, 16), BOLT, p);
    put(m, &Piece::cylinder(Vec3::new(X_GB.0 + 0.04, AY - 0.18, 0.236), Vec3::Z, 0.022, 0.012, 14), Mat::new(0xf2c94c, 0.8), p);
    put(m, &Piece::cylinder(Vec3::new(gx + 0.03, AY + 0.29, 0.10), Vec3::Y, 0.03, 0.05, 12), DARK, p);
    // filtry: dwa srebrne wkłady i czarny, z rurkami w ceglastych osłonach
    for (k, (x, z, mat)) in [(gx - 0.09, -0.27f32, CASE), (gx + 0.0, -0.29, CASE), (gx + 0.09, -0.30, HOSE), (gx - 0.02, 0.27, OIL)].into_iter().enumerate() {
        let c = Vec3::new(x, AY - 0.19, z);
        put(m, &Piece::cylinder(c + Vec3::Y * 0.085, Vec3::Y, 0.045, 0.04, 18), GREEN, p);
        put(m, &Piece::cylinder(c, Vec3::Y, 0.036, 0.15, 18), mat, p);
        put(m, &Piece::sphere(c - Vec3::Y * 0.075, 0.034, 12), mat, p);
        put(m, &Piece::cylinder(c - Vec3::Y * 0.11, Vec3::Y, 0.012, 0.03, 6), if k == 3 { RED } else { BOLT }, p);
        if k < 3 {
            sleeved(m, &[c - Vec3::Y * 0.12, c + Vec3::new(0.0, -0.19, 0.03), Vec3::new(x + 0.15, AY - 0.41, z + 0.09), Vec3::new(X_PC.0, AY - 0.45, z + 0.12)], 0.007, p);
        }
    }
    // moduł paliwowy na prawym boku, przewód paliwa od ściany ogniowej
    let fcu = Vec3::new(gx, AY - 0.02, 0.32);
    bx(m, fcu, Vec3::new(0.085, 0.07, 0.045), CASE, p);
    put(m, &Piece::cylinder(fcu + Vec3::new(-0.03, -0.01, 0.05), Vec3::Z, 0.045, 0.05, 18), CASE_D, p);
    put(m, &Piece::cylinder(fcu + Vec3::new(0.05, 0.02, 0.05), Vec3::Z, 0.022, 0.05, 12), DARK, p);
    bx(m, fcu + Vec3::new(0.0, 0.09, 0.0), Vec3::new(0.035, 0.022, 0.03), DARK, p);
    let fuel_in = Vec3::new(APU_FW_X, AY - 0.55, 0.62);
    pipe(m, &[fuel_in, Vec3::new(APU_FW_X + 0.25, fuel_in.y + 0.05, 0.58), fcu + Vec3::new(-0.08, -0.12, 0.06), fcu + Vec3::new(-0.04, -0.05, 0.02)], 0.016, FUEL, p);
    clamp(m, fuel_in, fuel_in + Vec3::X, 0.03, 0.028, 0.04, BOLT, p);

    // chłodzenie oleju: pomarańczowy kanał z komory wlotowej, wentylator z ceglastymi opaskami, czarny wąż, chłodnica
    let duct = [
        (Vec3::new(34.24, AY + 0.36, 0.20), 0.13f32, 0.09f32),
        (Vec3::new(34.23, AY + 0.47, 0.23), 0.13, 0.085),
        (Vec3::new(34.17, AY + 0.565, 0.255), 0.10, 0.08),
        (Vec3::new(34.05, AY + 0.60, 0.27), 0.075, 0.075),
        (Vec3::new(33.95, AY + 0.585, 0.27), 0.068, 0.07),
        (Vec3::new(33.87, AY + 0.55, 0.265), 0.066, 0.066),
    ];
    let turns = [0.0f32, 0.15, 0.75, 1.35, 1.75, 1.75];
    let rows: Vec<_> = duct.iter().zip(turns).map(|(&(c, a, b), t)| (c, Vec3::new(t.cos(), t.sin(), 0.0) * a, Vec3::Z * b)).collect();
    // gładkie przejście między przekrojami (krzywa Catmulla–Roma)
    let cr = |a: Vec3, b: Vec3, c: Vec3, d: Vec3, t: f32| 0.5 * (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t * t * t);
    let last = rows.len() - 1;
    let fine: Vec<_> = (0..=last * 6)
        .map(|k| {
            let i = (k / 6).min(last - 1);
            let t = k as f32 / 6.0 - i as f32;
            let g = |f: fn(&(Vec3, Vec3, Vec3)) -> Vec3| cr(f(&rows[i.saturating_sub(1)]), f(&rows[i]), f(&rows[i + 1]), f(&rows[(i + 2).min(last)]), t);
            (g(|r| r.0), g(|r| r.1), g(|r| r.2))
        })
        .collect();
    put(m, &channel(&fine, 0.7), ORANGE, p);
    torus_at(m, Vec3::new(34.24, AY + 0.375, 0.20), Vec3::Y, 0.125, 0.008, BOLT, p);
    let (f0, f1) = (Vec3::new(33.88, AY + 0.552, 0.265), Vec3::new(33.62, AY + 0.50, 0.25));
    clamp(m, f0, f1, 0.5, 0.066, 0.26, DARK, p);
    for (t, mat, w) in [(0.02f32, SLEEVE, 0.05f32), (0.3, CASE, 0.03), (0.62, CASE, 0.02), (0.98, SLEEVE, 0.05)] {
        clamp(m, f0, f1, t, 0.074, w, mat, p);
    }
    let oc = Vec3::new(gx, AY + 0.36, -0.13);
    let hose = [f1, Vec3::new(33.36, AY + 0.52, 0.24), Vec3::new(33.30, AY + 0.60, 0.05), Vec3::new(33.36, AY + 0.60, -0.13), Vec3::new(33.52, AY + 0.52, -0.14), oc + Vec3::new(-0.10, 0.04, 0.0)];
    pipe(m, &hose, 0.062, HOSE, p);
    for k in 1..4 {
        clamp(m, hose[k], hose[k + 1], 0.5, 0.066, 0.02, SLEEVE, p);
    }
    bx(m, oc, Vec3::new(0.10, 0.06, 0.12), CASE, p);
    for k in 0..12 {
        bx(m, oc + Vec3::new(-0.09 + k as f32 * 0.016, 0.063, 0.0), Vec3::new(0.003, 0.005, 0.11), DARK, p);
    }
    let oc_duct = [oc + Vec3::new(0.10, 0.0, 0.0), Vec3::new(X_PL.1, AY + 0.48, -0.14), Vec3::new(X_TB.0, AY + 0.47, -0.12), Vec3::new(X_EDU.0 + 0.02, AY + 0.31, -0.06)];
    pipe(m, &oc_duct, 0.055, DUCT, p);
    for w in oc_duct.windows(2) {
        clamp(m, w[0], w[1], 0.5, 0.061, 0.025, CASE_D, p);
    }
}

/// Pierścień wokół dowolnej osi.
fn torus_at(m: &mut MeshBuilder, c: Vec3, axis: Vec3, big: f32, small: f32, mat: Mat, p: u32) {
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let pts: Vec<Vec3> = (0..=28).map(|k| {
        let a = k as f32 / 28.0 * TAU;
        c + (u * a.cos() + v * a.sin()) * big
    }).collect();
    pipe(m, &pts, small, mat, p);
}

/// Sprężarki, komora wlotowa, komora spalania i turbina.
fn core(m: &mut MeshBuilder, p: u32) {
    let rot = p | node::bits(N_ROT);
    // sprężarka obciążeniowa: obudowa, ślimak o rosnącym przekroju, dyfuzor, kierownica wlotowa z siłownikiem
    rev(m, &[(X_LC.0, 0.24), (X_LC.0 + 0.03, 0.30), (X_LC.0 + 0.10, 0.335), (X_LC.0 + 0.17, 0.33), (X_LC.1 - 0.02, 0.30), (X_LC.1, 0.31), (X_LC.1, 0.20)], CASE, p);
    let sx = (X_LC.0 + X_LC.1) / 2.0 - 0.02;
    let scroll: Vec<Vec<Vec3>> = (0..=48)
        .map(|k| {
            let u = k as f32 / 48.0;
            let r = 0.030 + 0.052 * u;
            (0..20).map(|i| {
                let b = i as f32 / 20.0 * TAU;
                ring_pt(sx + r * b.cos(), 0.315 + r * 0.8 + r * b.sin(), u * TAU)
            }).collect()
        })
        .collect();
    put(m, &Piece::loft(&scroll, true), CASE, p);
    let riser = [ring_pt(sx, 0.36, 0.0), Vec3::new(sx, BLEED_Y, 0.0)];
    pipe(m, &riser, 0.082, DUCT, p);
    clamp(m, riser[0], riser[1], 0.45, 0.092, 0.03, BOLT, p);
    impeller(m, X_LC.1 - 0.01, X_LC.0 + 0.07, (0.06, 0.15, 0.26), 11, rot);
    vanes(m, X_LC.1 + 0.015, 0.03, (0.07, 0.16), 18, 0.25, CASE_D, p);
    let act = ring_pt(X_LC.1 - 0.05, 0.37, 1.15);
    put(m, &Piece::cylinder(act, Vec3::X, 0.026, 0.15, 14), STRUT, p);
    pipe(m, &[act + Vec3::X * 0.07, act + Vec3::new(0.12, -0.02, -0.01), ring_pt(X_LC.1 + 0.02, 0.24, 1.2)], 0.008, BOLT, p);

    // komora wlotowa: blaszana skrzynia od wału ku klapie, kołnierz z uszczelką, siatka
    let (d, side) = inlet_dir();
    let c = plenum_c();
    let sect = |r: f32, hx: f32, ht: f32| (c + d * r, Vec3::X * hx, side * ht);
    rev(m, &[(X_PL.0, 0.31), (X_PL.0 + 0.02, 0.42), (X_PL.1 - 0.02, 0.42), (X_PL.1, 0.33)], PLENUM, p);
    put(m, &channel(&[sect(0.05, 0.125, 0.41), sect(0.22, 0.135, 0.40), sect(0.42, 0.155, 0.33), sect(MOUTH - 0.03, 0.17, 0.30), sect(MOUTH, 0.17, 0.30)], 0.22), PLENUM, p);
    put(m, &channel(&[sect(MOUTH - 0.012, 0.17, 0.30), sect(MOUTH - 0.012, 0.20, 0.33), sect(MOUTH + 0.012, 0.20, 0.33), sect(MOUTH + 0.012, 0.168, 0.298), sect(MOUTH - 0.012, 0.166, 0.296)], 0.14), ORANGE, p);
    let plate = |u: f32, v: f32| c + d * (MOUTH - 0.035) + Vec3::X * u + side * v;
    put(m, &Piece::grid(&[-0.168, 0.168], &[-0.298, 0.298], plate, None), DARK, p);
    for k in 0..13 {
        let v = -0.27 + k as f32 * 0.045;
        pipe(m, &[plate(-0.165, v) + d * 0.012, plate(0.165, v) + d * 0.012], 0.005, CASE, p);
    }
    for k in 0..7 {
        let u = -0.14 + k as f32 * 0.0467;
        pipe(m, &[plate(u, -0.295) + d * 0.018, plate(u, 0.295) + d * 0.018], 0.003, CASE, p);
    }
    // przetłoczenia i tabliczka na skrzyni
    for v in [-0.18f32, 0.0, 0.18] {
        for s in [-1.0f32, 1.0] {
            pipe(m, &[c + d * 0.25 + side * v + Vec3::X * 0.138 * s, c + d * 0.42 + side * v + Vec3::X * 0.156 * s, c + d * (MOUTH - 0.04) + side * v * 0.9 + Vec3::X * 0.171 * s], 0.007, PLENUM, p);
        }
    }
    bx(m, c + d * 0.47 + Vec3::X * 0.162, Vec3::new(0.003, 0.03, 0.035), Mat::new(0xf1efe6, 0.5), p);

    // część napędowa: jedna sprężarka promieniowa z dyfuzorem łopatkowym
    rev(m, &[(X_PC.0, 0.20), (X_PC.0, 0.31), (X_PC.0 + 0.02, 0.34), (X_PC.0 + 0.04, 0.31), (X_PC.0 + 0.10, 0.30), (X_PC.0 + 0.20, 0.35), (X_PC.1 - 0.05, 0.39), (X_PC.1 - 0.02, 0.41), (X_PC.1, 0.41)], CASE, p);
    bolts(m, X_PC.0 + 0.02, 0.325, 20, p);
    impeller(m, X_PC.0 + 0.03, X_PC.1 - 0.07, (0.055, 0.145, 0.265), 12, rot);
    vanes(m, X_PC.1 - 0.085, 0.035, (0.275, 0.365), 24, 0.18, CASE_D, p);

    // komora spalania: gorąca obudowa pod srebrną matą, płomieniówka z rzędami otworów, wtryskiwacze i świece
    rev(m, &[(X_CB.0, 0.41), (X_CB.0 + 0.03, 0.425), (X_CB.1 - 0.04, 0.425), (X_CB.1, 0.37), (X_CB.1, 0.30)], HOT, p);
    rev(m, &[(X_CB.0 + 0.05, 0.436), (X_CB.0 + 0.07, 0.447), (X_CB.1 - 0.09, 0.447), (X_CB.1 - 0.075, 0.436)], BLANKET, p);
    for x in lin(X_CB.0 + 0.07, X_CB.1 - 0.09, 3) {
        torus(m, x, 0.447, 0.005, BOLT, p);
    }
    for k in 0..16 {
        let a = k as f32 / 16.0 * TAU;
        pipe(m, &[ring_pt(X_CB.0 + 0.06, 0.446, a), ring_pt(X_CB.1 - 0.08, 0.446, a)], 0.003, CASE_D, p);
    }
    bolts(m, X_CB.0 + 0.01, 0.418, 28, p);
    let liner = [(X_CB.0 + 0.04, 0.27f32), (X_CB.0 + 0.07, 0.345), (X_CB.0 + 0.12, 0.37), (X_CB.1 - 0.07, 0.37), (X_CB.1 - 0.035, 0.34), (X_CB.1 - 0.035, 0.29), (X_CB.1 - 0.07, 0.265)];
    rev(m, &liner, LINER, p);
    rev(m, &[(X_CB.0 + 0.045, 0.265), (X_CB.0 + 0.10, 0.25), (X_CB.1 - 0.06, 0.255)], LINER, p);
    for (r, x) in [(0.371f32, X_CB.0 + 0.14), (0.371, X_CB.0 + 0.19)] {
        for k in 0..30 {
            let a = k as f32 / 30.0 * TAU;
            let q = ring_pt(x, r, a);
            put(m, &Piece::cylinder(q, (q - ring_pt(x, 0.0, a)).normalize(), 0.009, 0.006, 8), DARK, p);
        }
    }
    let xn = X_CB.1 - 0.05;
    torus(m, xn, 0.475, 0.011, FUEL, p);
    for k in 0..10 {
        let a = k as f32 / 10.0 * TAU;
        pipe(m, &[ring_pt(xn, 0.475, a), ring_pt(xn, 0.36, a)], 0.012, FUEL, p);
        put(m, &Piece::cylinder(ring_pt(xn, 0.435, a), ring_pt(0.0, 1.0, a) - ring_pt(0.0, 0.0, a), 0.024, 0.02, 6), BOLT, p);
    }
    let exc = ring_pt(X_PC.0 + 0.1, 0.47, 1.05);
    bx(m, exc, Vec3::new(0.07, 0.045, 0.035), WIRE, p);
    for a in [0.8f32, 1.5] {
        let plug = ring_pt(X_CB.0 + 0.12, 0.455, a);
        put(m, &Piece::cylinder(plug, (plug - ring_pt(X_CB.0 + 0.12, 0.0, a)).normalize(), 0.018, 0.06, 6), CASE, p);
        pipe(m, &[exc + Vec3::X * 0.06, ring_pt(X_PC.1 - 0.05, 0.50, 0.5 * (a + 1.05)), ring_pt(X_CB.0 + 0.10, 0.52, a), plug], 0.008, DUCT, p);
    }

    // turbina: dwa stopnie z kierownicami, obudowa z kołnierzami, termopary temperatury spalin
    rev(m, &[(X_TB.0, 0.315), (X_TB.0 + 0.02, 0.335), (X_TB.0 + 0.04, 0.31), (X_TB.1 - 0.03, 0.30), (X_TB.1 - 0.015, 0.325), (X_TB.1, 0.325), (X_TB.1, 0.28)], TURB, p);
    bolts(m, X_TB.1 - 0.008, 0.312, 24, p);
    for (k, r) in [0.262f32, 0.275].into_iter().enumerate() {
        let x = X_TB.0 + 0.065 + k as f32 * 0.09;
        vanes(m, x - 0.045, 0.034, (r * 0.68, r + 0.012), 26, -0.28, HOT, p);
        turbine_stage(m, x, r, rot);
    }
    let tx = X_TB.1 + 0.03;
    torus(m, tx, 0.335, 0.008, CASE, p);
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU;
        pipe(m, &[ring_pt(tx, 0.335, a), ring_pt(tx, 0.21, a)], 0.006, CASE, p);
        put(m, &Piece::cylinder(ring_pt(tx, 0.32, a), ring_pt(0.0, 1.0, a) - ring_pt(0.0, 0.0, a), 0.013, 0.03, 6), BOLT, p);
    }
    // wał z łożyskami
    put(m, &Piece::tube(Vec3::new(X_GEN.0 + 0.02, AY, 0.0), Vec3::new(X_TB.1 + 0.02, AY, 0.0), 0.034, 20), ROT, rot);
    for x in [X_GB.1 - 0.02, X_PL.0 + 0.02, X_TB.0 - 0.02] {
        put(m, &Piece::cylinder(Vec3::new(x, AY, 0.0), Vec3::X, 0.058, 0.035, 24), BOLT, p);
    }
}

/// Wylot: zbieracz, eżektor ze szczeliną, tłumik z perforowaną rurą, rura do dyszy i metalowa obręcz na stożku.
fn exhaust(m: &mut MeshBuilder, p: u32) {
    rev(m, &[(X_TB.1, 0.28), (X_TB.1 + 0.06, 0.265), (X_EDU.0, 0.225)], EXH, p);
    rev(m, &[(X_TB.1, 0.17), (X_TB.1 + 0.07, 0.10), (X_EDU.0 + 0.06, 0.005)], TURB, p); // stożek za turbiną
    rev(m, &[(X_EDU.0 - 0.05, 0.36), (X_EDU.0 - 0.03, 0.365), (X_EDU.0, 0.31), (X_EDU.1, 0.28), (X_MUF.0, 0.28)], CASE_D, p);
    rev(m, &[(X_MUF.0, 0.27), (X_MUF.0 + 0.03, 0.30), (X_MUF.1 - 0.03, 0.30), (X_MUF.1, 0.24)], BLANKET, p);
    for x in lin(X_MUF.0 + 0.08, X_MUF.1 - 0.08, 4) {
        torus(m, x, 0.302, 0.009, BOLT, p);
    }
    let n = nozzle_l();
    let (a, b) = (Vec3::new(X_EDU.0 - 0.03, AY, 0.0), Vec3::new(X_MUF.1, AY + 0.03, 0.0));
    // rura jako sama ścianka: przez dyszę widać jej wnętrze
    let wall = |a: Vec3, b: Vec3, r: f32| {
        let q = Quat::from_rotation_arc(Vec3::X, (b - a).normalize());
        let ring = |c: Vec3| (0..36).map(|k| c + q * Vec3::new(0.0, (k as f32 / 36.0 * TAU).cos(), (k as f32 / 36.0 * TAU).sin()) * r).collect::<Vec<_>>();
        Piece::loft(&[ring(a), ring(b)], false)
    };
    put(m, &wall(b, n, 0.215), EXH, p);
    put(m, &wall(a, b, 0.20), Mat::metal(0x4a4642, 0.4), p);
    for i in 0..14 {
        for k in 0..20 {
            let c = Vec3::new(X_MUF.0 + 0.04 + i as f32 * 0.036, AY + 0.015, 0.0);
            let t = (k as f32 + 0.5 * (i % 2) as f32) / 20.0 * TAU;
            let o = Vec3::new(0.0, t.cos(), t.sin());
            put(m, &Piece::cylinder(c + o * 0.202, o, 0.008, 0.008, 6), Mat::new(0x15130f, 0.2), p);
        }
    }
    // obręcz wylotu: goły, przypalony metal
    let r = EXIT_R / S;
    put(m, &Piece::revolve(&[(n.x - 0.02, r), (n.x + 0.035, r), (n.x + 0.035, r + 0.035), (n.x + 0.016, r + 0.05)], 40, Vec3::new(0.0, n.y, 0.0)), Mat::metal(0x8d8378, 0.55), p);
}

/// Promień otworu wylotu na końcu stożka (m).
pub const EXIT_R: f32 = 0.155;

/// Upust powietrza, mocowanie, gaśnica, czujniki pożaru, wiązki i drobne przewody.
fn services(m: &mut MeshBuilder, p: u32) {
    let valve = p | node::bits(N_VALVE);
    let gx = (X_GB.0 + X_GB.1) / 2.0;
    // trzy zastrzały z amortyzatorami
    for (x, th, at) in [(gx, 0.95f32, ring_pt(gx, 0.27, 0.95)), (gx, -0.8, ring_pt(gx, 0.27, -0.8)), (X_TB.0 + 0.02, 0.0, ring_pt(X_TB.0 + 0.02, 0.33, 0.0))] {
        let fp = shell(x - 0.1, th, -0.075);
        pipe(m, &[fp, at], 0.018, STRUT, p);
        clamp(m, fp, at, 0.06, 0.045, 0.05, RUBBER, p);
        clamp(m, fp, at, 0.90, 0.030, 0.05, BOLT, p);
        put(m, &Piece::sphere(at, 0.032, 12), RUBBER, p);
        bx(m, fp, Vec3::new(0.05, 0.02, 0.05), STRUT, p);
    }
    // przewód upustowy z zaworem, zrzut nadmiaru powietrza do eżektora (lewa strona)
    let lcx = (X_LC.0 + X_LC.1) / 2.0 - 0.02;
    let fwd = bleed_fwd_l();
    pipe(m, &[Vec3::new(lcx, BLEED_Y - 0.10, 0.0), Vec3::new(lcx, BLEED_Y, 0.0), VALVE + Vec3::new(0.05, 0.0, 0.0)], 0.075, DUCT, p);
    pipe(m, &[VALVE - Vec3::new(0.05, 0.0, 0.0), fwd[0], fwd[1], fwd[2]], 0.075, DUCT, p);
    for dx in [-0.055f32, 0.055] {
        clamp(m, VALVE, VALVE + Vec3::X, dx, 0.095, 0.02, BOLT, p);
    }
    put(m, &Piece::tube(VALVE - Vec3::X * 0.05, VALVE + Vec3::X * 0.05, 0.082, 24), CASE, p);
    put(m, &Piece::cylinder(VALVE + Vec3::Y * 0.10, Vec3::Y, 0.02, 0.05, 10), BOLT, p);
    put(m, &Piece::cylinder(VALVE + Vec3::Y * 0.155, Vec3::X, 0.05, 0.12, 18), DARK, p);
    put(m, &Piece::cylinder(VALVE, Vec3::X, 0.07, 0.012, 20), RED, valve);
    for x in [0.35f32, 0.75] {
        clamp(m, fwd[0], fwd[1], x, 0.084, 0.03, BOLT, p);
    }
    let scv = Vec3::new(lcx + 0.3, BLEED_Y + 0.02, -0.2);
    pipe(m, &[Vec3::new(lcx, BLEED_Y, -0.03), Vec3::new(lcx + 0.1, BLEED_Y + 0.02, -0.2), scv, Vec3::new(X_CB.1, AY + 0.56, -0.22), Vec3::new(X_EDU.0 - 0.02, AY + 0.30, -0.14)], 0.045, DUCT, p);
    put(m, &Piece::cylinder(scv, Vec3::X, 0.062, 0.07, 18), CASE_D, p);
    put(m, &Piece::cylinder(scv + Vec3::Y * 0.09, Vec3::Y, 0.032, 0.07, 14), DARK, p);

    // wiązki w białym oplocie: od ściany ogniowej po obudowie do turbiny, z odejściami
    loom(m, &[Vec3::new(APU_FW_X, AY + 0.2, 0.5), Vec3::new(33.4, AY + 0.17, 0.42), Vec3::new(gx, AY + 0.17, 0.32), ring_pt(X_LC.0 + 0.1, 0.42, 1.35), ring_pt(X_LC.1 + 0.03, 0.47, 1.3), ring_pt(X_PC.1, 0.47, 1.35), ring_pt(X_CB.1, 0.49, 1.5), ring_pt(X_TB.1 + 0.02, 0.36, 1.5)], p);
    loom(m, &[Vec3::new(APU_FW_X, AY + 0.1, -0.45), Vec3::new(33.5, AY + 0.05, -0.36), ring_pt(X_LC.0 + 0.05, 0.40, -1.4), ring_pt(X_PC.0, 0.46, -1.5), ring_pt(X_CB.0, 0.47, -1.6), ring_pt(X_TB.0, 0.42, -1.7)], p);
    // rurki smarowania i paliwa wzdłuż spodu
    let fcu = Vec3::new(gx, AY - 0.09, 0.32);
    sleeved(m, &[fcu, Vec3::new(gx + 0.05, AY - 0.36, 0.22), Vec3::new(X_PL.0, AY - 0.47, -0.10), Vec3::new(X_PC.1, AY - 0.47, -0.10), ring_pt(X_CB.1 - 0.05, 0.475, PI + 0.25)], 0.011, p);
    for (k, a) in [3.35f32, 3.6, 3.85, 4.1].into_iter().enumerate() {
        let r = 0.37 + 0.02 * k as f32;
        sleeved(m, &[ring_pt(X_GB.1 - 0.03, 0.27, a), ring_pt(X_LC.0 + 0.06, r + 0.06, a), ring_pt(X_PL.1, r + 0.08, a + 0.08), ring_pt(X_PC.1 - 0.05, r + 0.08, a), ring_pt(X_TB.0 + 0.02, 0.33, a)], 0.0075, p);
    }

    // gaśnica: butla przed ścianą ogniową, przewód do dyszy w komorze
    put(m, &Piece::sphere(BOTTLE, 0.15, 22), RED, p);
    torus_at(m, BOTTLE, Vec3::Y, 0.152, 0.007, BOLT, p);
    put(m, &Piece::cylinder(BOTTLE + Vec3::new(0.0, -0.17, 0.0), Vec3::Y, 0.03, 0.05, 12), CASE, p);
    put(m, &Piece::cylinder(BOTTLE + Vec3::new(0.0, 0.0, 0.16), Vec3::Z, 0.03, 0.02, 14), Mat::new(0xf8fafc, 0.6), p);
    for (dz, dy) in [(0.08f32, 0.13f32), (-0.08, 0.13)] {
        bx(m, BOTTLE + Vec3::new(0.0, dy, dz), Vec3::new(0.02, 0.05, 0.015), STRUT, p);
    }
    let nz = Vec3::new(X_LC.0, AY + 0.62, 0.58);
    pipe(m, &[BOTTLE + Vec3::new(0.0, -0.19, 0.0), Vec3::new(BOTTLE.x + 0.1, BOTTLE.y - 0.22, 0.36), Vec3::new(APU_FW_X + 0.1, AY + 0.6, 0.55), nz], 0.016, DUCT, p);
    put(m, &Piece::cylinder(nz, Vec3::X, 0.025, 0.04, 10), DARK, p);
    // pętle czujników pożaru na ścianach komory
    for (y, z) in [(0.72f32, 0.72f32), (0.70, -0.74), (-0.22, 0.98), (-0.22, -0.98)] {
        let pts = [Vec3::new(X_GB.0, AY + y, z), Vec3::new(X_PC.1, AY + y * 0.96, z * 0.93), Vec3::new(X_TB.1 + 0.3, AY + y * 0.9, z * 0.82)];
        pipe(m, &pts, 0.009, LOOP, p);
        for w in pts.windows(2) {
            for t in lin(0.15, 0.85, 3) {
                put(m, &Piece::sphere(w[0].lerp(w[1], t), 0.016, 6), DARK, p);
            }
        }
    }
    // tylna ściana komory z otworem na tłumik
    let x = DOOR_X.1 + 0.02;
    let c = pt(x, Y0, 0.0);
    let ring = |r: f32| lin(0.0, TAU, 64).into_iter().map(|t| c + Vec3::new(0.0, t.cos(), t.sin()) * r).collect::<Vec<_>>();
    let rim: Vec<Vec3> = lin(0.0, TAU, 64).into_iter().map(|t| skin(x, t, 0.02)).collect();
    m.add(&Piece::loft(&[rim, ring(0.245)], false), Mat::metal(0x77736c, 0.4), p);
    m.add(&Piece::loft(&[ring(0.245), ring(0.225)], false), SEAL, p);
    // rynienka odwadniająca z misy olejowej w stronę prawych drzwi
    pipe(m, &[Vec3::new(gx, AY - 0.41, 0.05), Vec3::new(gx + 0.02, AY - 0.47, 0.09), Vec3::new(gx + 0.08, AY - 0.50, 0.14)], 0.012, DUCT, p);
}

/// Punkt poszycia stożka (układ pomiarów `x`, kąt `t`) cofnięty o `d` do środka – w układzie samolotu.
fn skin(x: f32, t: f32, d: f32) -> Vec3 {
    let (y, z) = fus_shell(x, t);
    let c = Vec3::new(0.0, fus_row(x)[3], 0.0);
    let q = Vec3::new(0.0, y, z);
    let q = q - (q - c).normalize_or_zero() * d;
    pt(x, q.y, q.z)
}

/// Lampy robocze oświetlające komorę: od spodu i od lewej.
pub fn lamps() -> Vec<Light> {
    [(Vec3::new(16.0, -0.75, 0.55), 2.2f32), (Vec3::new(16.9, 1.35, 1.0), 1.6)]
        .into_iter()
        .map(|(pos, power)| Light { pos, dir: Vec3::Y, rgb: [1.0, 0.96, 0.88], power, cone: 0.0, range: 4.5, node: N_LAMP })
        .collect()
}

/// Zaczepy podpórki drzwi (lewa strona): na konstrukcji i na drzwiach.
fn stay() -> (Vec3, Vec3) {
    let x = DOOR_X.1 - 0.10;
    (skin(x, DOOR_T - 0.12, 0.10), skin(x, 2.45, 0.05))
}

/// Drzwi komory od środka: blacha, wręgi z nitami, ramka, zamki; na prawych – kanał wlotowy i maszt odwadniający.
fn doors(m: &mut MeshBuilder) {
    let p = Part::Apu.id();
    let (x0, x1) = (DOOR_X.0 + 0.012, DOOR_X.1 - 0.012);
    let (t0, t1) = (DOOR_T + 0.012, PI - 0.010);
    let both = |m: &mut MeshBuilder, pc: &Piece, mat: Mat, n: u32| {
        m.add(pc, mat, p | F_SKIN | node::bits(n));
        m.add(&pc.mirrored_z(), mat, p | F_SKIN | node::bits(n + 1));
    };
    let (xs, ts) = (lin(x0, x1, 12), lin(t0, t1, 20));
    both(m, &Piece::grid(&xs, &ts, |x, t| skin(x, t, 0.022), None), DOOR_IN, N_DOOR);
    for t in [t0, t1] {
        both(m, &Piece::grid(&xs, &[0.0, 0.045], |x, d| skin(x, t, d), None), DOOR_RIB, N_DOOR);
    }
    for x in [x0, x1] {
        both(m, &Piece::grid(&ts, &[0.0, 0.045], |t, d| skin(x, t, d), None), DOOR_RIB, N_DOOR);
    }
    for x in lin(x0 + 0.28, x1 - 0.28, 3) {
        both(m, &Piece::grid(&ts, &[0.02, 0.055], |t, d| skin(x, t, d), None), DOOR_RIB, N_DOOR);
        both(m, &Piece::grid(&ts, &[-0.018, 0.018], |t, d| skin(x + d, t, 0.055), None), DOOR_RIB, N_DOOR);
        for t in lin(t0 + 0.05, t1 - 0.05, 11) {
            for d in [-0.032f32, 0.032] {
                let a = skin(x + d, t, 0.022);
                both(m, &Piece::cylinder(a, a - skin(x + d, t, 0.0), 0.006, 0.006, 6), BOLT, N_DOOR);
            }
        }
    }
    // zawiasy na górnej krawędzi i zamki na dolnej
    for x in lin(x0 + 0.12, x1 - 0.12, 3) {
        let a = skin(x, DOOR_T, 0.035);
        for pc in Piece::cuboid(a, Vec3::new(0.06, 0.022, 0.016)) {
            m.add_sym(&pc, STRUT, p);
        }
        let b = skin(x, t1 - 0.05, 0.05);
        for pc in Piece::cuboid(b, Vec3::new(0.05, 0.018, 0.028)) {
            both(m, &pc, CASE, N_DOOR);
        }
        for pc in Piece::cuboid(skin(x, t1 - 0.045, -0.001), Vec3::new(0.055, 0.004, 0.022)) {
            both(m, &pc, CASE_D, N_DOOR);
        }
    }
    // szczelina dookoła drzwi w zamkniętym poszyciu
    let gap = Mat::new(0x3b4046, 0.2);
    let strip = |m: &mut MeshBuilder, pc: Piece| m.add_sym(&pc, gap, p | F_SKIN);
    strip(m, Piece::grid(&xs, &[-0.004, 0.004], |x, d| skin(x, DOOR_T + d, -0.002), None));
    strip(m, Piece::grid(&xs, &[-0.005, 0.0], |x, d| skin(x, PI + d, -0.002), None));
    for x in [DOOR_X.0, DOOR_X.1] {
        strip(m, Piece::grid(&lin(DOOR_T, PI, 28), &[-0.004, 0.004], |t, d| skin(x + d, t, -0.002), None));
    }
    // podpórki
    let (a, b) = stay();
    let d = (b - a).normalize();
    both(m, &Piece::tube(a, a + d * 0.42, 0.016, 12), CASE, N_STAY);
    both(m, &Piece::sphere(a, 0.026, 10), BOLT, N_STAY);
    both(m, &Piece::tube(b - d * 0.60, b, 0.010, 10), DUCT, N_STAY_ROD);
    both(m, &Piece::sphere(b, 0.022, 10), BOLT, N_STAY_ROD);

    // prawe drzwi: skrzynia wlotu od klapy do kołnierza komory wlotowej, z uszczelką
    let right = p | node::bits(N_DOOR + 1);
    let (dir, side) = inlet_dir();
    let (f, c) = (flap_mid_l(), plenum_c());
    let far = (f - Vec3::new(f.x, AY, 0.0)).length();
    let sect = |r: f32, x: f32, hx: f32, ht: f32| (Vec3::new(x, c.y, c.z) + dir * r, Vec3::X * hx, side * ht);
    let box_rows = [sect(MOUTH + 0.03, c.x, 0.185, 0.315), sect(MOUTH + 0.12, c.x, 0.185, 0.31), sect(far - 0.06, f.x, 0.40, 0.29), sect(far - 0.03, f.x, 0.43, 0.32)];
    put(m, &channel(&box_rows, 0.18), DOOR_RIB, right);
    let seal = [sect(MOUTH + 0.028, c.x, 0.185, 0.315), sect(MOUTH + 0.028, c.x, 0.215, 0.345), sect(MOUTH + 0.055, c.x, 0.215, 0.345), sect(MOUTH + 0.055, c.x, 0.185, 0.315)];
    put(m, &channel(&seal, 0.14), SEAL, right);
    // siłownik klapy wlotu na skrzyni
    let h = flap_hinge_l();
    pipe(m, &[h - dir * 0.30 + side * 0.05, h - dir * 0.05 + side * 0.02], 0.02, STRUT, right);
    put(m, &Piece::sphere(h - dir * 0.30 + side * 0.05, 0.04, 12), DARK, right);
    // maszt odwadniający: mała łopatka pod drzwiami
    let q = skin(33.86, PI - 0.16, 0.0);
    let q = Vec3::new(q.x, q.y, -q.z);
    let blade: Vec<_> = [(0.03f32, 0.05f32, 0.010f32), (-0.05, 0.045, 0.009), (-0.10, 0.035, 0.007)].into_iter().map(|(y, hx, hz)| (q + Vec3::new(-y * 0.5, y, 0.0), Vec3::X * hx, Vec3::Z * hz)).collect();
    m.add(&channel(&blade, 1.0), CASE, right);
}

/// Położenie drzwi komory (lewa strona, układ samolotu): 0 – zamknięte, 1 – otwarte.
pub fn door(open: f32) -> Mat4 {
    hinge(skin(DOOR_X.0, DOOR_T, 0.0), skin(DOOR_X.1, DOOR_T, 0.0), -open.clamp(0.0, 1.0) * 98f32.to_radians())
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
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, rot_a: f32, valve_open: f32, doors: f32) {
    let c = axis();
    out[N_ROT as usize] = world * Mat4::from_translation(c) * Mat4::from_rotation_x(rot_a) * Mat4::from_translation(-c);
    let v = valve();
    out[N_VALVE as usize] = world * Mat4::from_translation(v) * Mat4::from_rotation_z((1.0 - valve_open) * std::f32::consts::FRAC_PI_2) * Mat4::from_translation(-v);
    // drzwi komory i ich podpórki (prawa strona to odbicie lewej)
    let d = door(doors);
    let (a, b) = stay();
    let to = d.transform_point3(b);
    let q = Mat4::from_quat(Quat::from_rotation_arc((b - a).normalize(), (to - a).normalize()));
    let cyl = Mat4::from_translation(a) * q * Mat4::from_translation(-a);
    let bar = Mat4::from_translation(to) * q * Mat4::from_translation(-b);
    let mirror = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
    for (n, m) in [(N_DOOR, d), (N_STAY, cyl), (N_STAY_ROD, bar)] {
        out[n as usize] = world * m;
        out[n as usize + 1] = world * mirror * m * mirror;
    }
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
        // otwarte drzwi odchylają się na boki i w dół, podpórka sięga do nich
        let (a, b) = stay();
        let to = door(1.0).transform_point3(b);
        assert!(to.z > b.z + 0.3, "{b} → {to}");
        assert!((to - a).length() < 0.98, "podpórka za krótka: {}", (to - a).length());
        let n = nozzle_l();
        assert!((w(n).x - pt(TAIL, 0.0, 0.0).x).abs() < 0.01);
    }
}
