//! Światła zewnętrzne A320 i APU w stożku ogonowym.
//!
//! Rozmieszczenie według opisu świateł zewnętrznych w dokumentacji Airbusa i zdjęć: na końcu skrzydła, w krawędzi
//! natarcia, pod wspólnym przezroczystym kloszem – światło pozycyjne (czerwone z lewej, zielone z prawej) i lampa
//! błyskowa; pod wylotem APU – białe światło pozycyjne i druga lampa błyskowa; dwa czerwone beacony (na grzbiecie
//! i pod brzuchem – położenie z własnego modelu autora); pod nasadą każdego skrzydła reflektor lądowania na
//! zawiasie, chowany we wnęce; na goleni przedniej reflektory startu i kołowania (u góry) i dwa do zjazdu z pasa
//! (niżej, odchylone na boki); lampy logo na stateczniku poziomym; reflektory skrzydła i silnika na kadłubie.
//! Wymiary lamp, wnęki i wnętrza kloszy są przybliżone.
//!
//! APU (Honeywell 131-9A): silnik pomocniczy w stożku ogonowym, wlot powietrza z klapą na prawej burcie,
//! wylot spalin na końcu stożka.

use glam::{Mat4, Vec3};

use super::a320::{fus_row, BOX_MAT, hinge, htp_pt, node, pt, wing_le, wing_pt, wing_te, Lamp, Light, Part, PlaneState, DX, WING_TIP};
use super::a320_gear::{LAMP_TAKEOFF, LAMP_TAXI, LAMP_TURNOFF, N_NOSE};
use super::a320_skin::{at_angle, at_height};
use crate::geom::{lin, Finish, Mat, MeshBuilder, Piece};

/// Węzły świateł (włączone – macierz świata albo golenia, wyłączone – zerowa skala).
pub const N_NAV: u32 = 80;
pub const N_BEACON: u32 = 81;
/// Lampy błyskowe na końcach skrzydeł (ogonowa błyska osobno – `N_STROBE_T`).
pub const N_STROBE: u32 = 82;
pub const N_TAXI: u32 = 84;
pub const N_TURNOFF: u32 = 85;
pub const N_LOGO: u32 = 86;
pub const N_WING: u32 = 87;
/// Pozycyjne zielone i białe (czerwone – `N_NAV`), żeby pokazać tylko sektor widziany przez obserwatora.
pub const N_NAV_G: u32 = 88;
pub const N_NAV_W: u32 = 89;
/// Klapa wlotu APU i płomień/żar wylotu APU (widoczny, gdy pracuje).
pub const N_APU_DOOR: u32 = 90;
pub const N_APU_RUN: u32 = 91;
pub const N_TAKEOFF: u32 = 310;
pub const N_STROBE_T: u32 = 311;
/// Ramię reflektora lądowania i jego świecąca szyba (lewe, prawe).
pub const N_LL: u32 = 312;
pub const N_LANDING: u32 = 314;

const RED: [u8; 3] = [255, 40, 30];
const GREEN: [u8; 3] = [40, 255, 110];
const WHITE: [u8; 3] = [255, 244, 225];
const XENON: [u8; 3] = [236, 244, 255];

/// Przezroczysty klosz, lustro odbłyśnika, obudowa, pierścień mocujący, lakier, stal i rurka lampy.
const CLEAR: Mat = Mat::glass(0xdfe8ee).finish(Finish::OpticalGlass);
const MIRROR: Mat = Mat::metal(0xd6dade, 0.82);
const CASE: Mat = Mat::new(0x2b2e33, 0.25);
const RIM: Mat = Mat::new(0x8b8f95, 0.2);
const PAINT: Mat = Mat::new(0xc9ccd0, 0.35);
const STEEL: Mat = Mat::metal(0xaab0b6, 0.6);
const TUBE: Mat = Mat::new(0xe9eef2, 0.8);

const MZ: Vec3 = Vec3::new(1.0, 1.0, -1.0);

fn emit(rgb: [u8; 3]) -> Mat {
    Mat::emit(((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | rgb[2] as u32)
}

/// Bryła obrotowa wokół osi `n` przez `c`: profil (wzdłuż osi, promień).
fn lathe(c: Vec3, n: Vec3, prof: &[(f32, f32)], seg: usize) -> Piece {
    let n = n.normalize();
    let (a, b) = n.any_orthonormal_pair();
    let us = lin(0.0, (prof.len() - 1) as f32, prof.len() - 1);
    Piece::grid(&us, &lin(0.0, std::f32::consts::TAU, seg), |u, v| {
        let (d, r) = prof[u.round() as usize];
        c + n * d + (a * v.cos() + b * v.sin()) * r
    }, None)
}
/// To samo z ostrymi krawędziami: każdy odcinek profilu osobno.
fn turned(c: Vec3, n: Vec3, prof: &[(f32, f32)], seg: usize) -> Vec<Piece> {
    prof.windows(2).map(|w| lathe(c, n, w, seg)).collect()
}
/// Wypukła szyba o promieniu `r` i wysokości `h`.
fn dome(c: Vec3, n: Vec3, r: f32, h: f32) -> Piece {
    let prof: Vec<(f32, f32)> = (0..=8).map(|i| (i as f32 / 8.0 * std::f32::consts::FRAC_PI_2).sin_cos()).map(|(s, k)| (h * s, r * k)).collect();
    lathe(c, n, &prof, 24)
}
/// Odbłyśnik: czasza od krawędzi `r` w głąb `h`.
fn bowl(c: Vec3, n: Vec3, r: f32, h: f32) -> Piece {
    let prof: Vec<(f32, f32)> = (0..=8).map(|i| i as f32 / 8.0).map(|u| (-h * (1.0 - u * u), (r * u).max(0.001))).collect();
    lathe(c, n, &prof, 28)
}

/* ------------------------------------------------------------------ końce skrzydeł */

/// Klosz w krawędzi natarcia końcówki: od końca slotu do końca skrzydła, `TIP_CUT` cięciwy w głąb.
pub(crate) const TIP_CUT: f32 = 0.085;
const TIP_Z: (f32, f32) = (16.805, WING_TIP);

/// Tylna ścianka klosza w połowie grubości (lewe skrzydło).
fn tip_wall(z: f32) -> Vec3 {
    (wing_pt(z, TIP_CUT, true) + wing_pt(z, TIP_CUT, false)) * 0.5
}
/// Środek światła pozycyjnego i lampy błyskowej pod kloszem lewego skrzydła.
pub fn tip_nav() -> Vec3 {
    tip_wall(16.955) - Vec3::X * 0.05
}
pub fn tip_strobe() -> Vec3 {
    tip_wall(16.865) - Vec3::X * 0.045
}
fn wing_tip(mesh: &mut MeshBuilder, part: u32) {
    let w = lin(0.0, 1.0, 20);
    let skin = |z: f32, s: f32, k: f32| wing_pt(z, s, k > 0.0);
    let cover = Piece::grid(&lin(TIP_Z.0, TIP_Z.1, 3), &w, |z, w| {
        let k = w * 2.0 - 1.0;
        skin(z, TIP_CUT * k * k, k)
    }, None);
    // zaokrąglony koniec klosza przed wingtip fence (samolot z sharkletami go nie ma)
    let end = Piece::grid(&lin(0.0, 1.45, 6), &w, |e, w| {
        let k = w * 2.0 - 1.0;
        let s = TIP_CUT * (1.0 - (1.0 - k * k) * e.cos());
        let (lo, hi) = (wing_pt(WING_TIP, s, false), wing_pt(WING_TIP, s, true));
        let mid = (lo + hi) * 0.5;
        mid + (skin(WING_TIP, s, k) - mid) * e.cos() + Vec3::Z * 0.05 * e.sin()
    }, None);
    // ścianka od strony slotu i ramka z wkrętami wokół klosza
    let rib = Piece::grid(&lin(0.0, 1.0, 10), &[0.0, 1.0], |u, v| wing_pt(TIP_Z.0 + 0.001, TIP_CUT * u * u, false).lerp(wing_pt(TIP_Z.0 + 0.001, TIP_CUT * u * u, true), v), None);
    mesh.add_sym(&cover, CLEAR, part);
    mesh.add_sym(&rib, PAINT, part);
    for (p, n) in [(end.clone(), node::FENCE), (end.mirrored_z(), node::FENCE + 1)] {
        mesh.add(&p, CLEAR, part | node::bits(n));
    }
    for upper in [true, false] {
        let up = if upper { Vec3::Y } else { -Vec3::Y };
        mesh.add_sym(&Piece::grid(&lin(TIP_Z.0, TIP_Z.1, 3), &[TIP_CUT - 0.003, TIP_CUT + 0.012], |z, s| wing_pt(z, s, upper) + up * 0.002, None), RIM, part);
        for k in 0..5 {
            let q = wing_pt(TIP_Z.0 + 0.02 + 0.038 * k as f32, TIP_CUT + 0.0045, upper);
            mesh.add_sym(&Piece::cylinder(q + up * 0.003, Vec3::Y, 0.004, 0.003, 8), STEEL, part);
        }
    }
    // światło pozycyjne: dwie lampy (główna i zapasowa) w kolorowych kloszach, wspólna podstawa
    let n = Vec3::new(-0.86, 0.0, 0.5);
    for (s, glass, rgb, nd) in [(Vec3::ONE, 0x86140f, RED, N_NAV), (MZ, 0x0d6a35, GREEN, N_NAV_G)] {
        for dy in [-0.022f32, 0.022] {
            let c = (tip_nav() + Vec3::new(0.02, dy, 0.0)) * s;
            mesh.add_all(&turned(c, -Vec3::X, &[(-0.045, 0.017), (0.0, 0.017), (0.0, 0.012)], 14), CASE, part);
            mesh.add(&dome(c, n * s, 0.0155, 0.030), Mat::new(glass, 0.85), part);
            mesh.add(&dome(c, n * s, 0.0165, 0.032), emit(rgb), part | node::bits(nd));
        }
        // lampa błyskowa: odbłyśnik i zwinięta rurka ksenonowa
        let c = tip_strobe() * s;
        mesh.add(&bowl(c, -Vec3::X, 0.036, 0.022), MIRROR, part);
        mesh.add_all(&turned(c, -Vec3::X, &[(-0.045, 0.030), (-0.002, 0.038), (0.002, 0.038), (0.002, 0.035)], 20), CASE, part);
        coil(mesh, c - Vec3::X * 0.004, -Vec3::X, 0.018, part, N_STROBE);
    }
}
/// Zwinięta rurka lampy błyskowej i jej błysk (osobny węzeł).
fn coil(mesh: &mut MeshBuilder, c: Vec3, n: Vec3, r: f32, part: u32, nd: u32) {
    let (a, b) = n.any_orthonormal_pair();
    let pts: Vec<Vec3> = (0..=28).map(|i| i as f32 / 28.0).map(|u| {
        let t = u * 2.0 * std::f32::consts::TAU;
        c + (a * t.cos() + b * t.sin()) * r + n * (u - 0.5) * r * 0.9
    }).collect();
    mesh.add(&super::a320_apu::sweep(&pts, r * 0.17), TUBE, part);
    mesh.add(&Piece::sphere(c, r * 1.35, 8), emit(XENON), part | node::bits(nd));
}

/* ------------------------------------------------------------------ ogon i beacony */

/// Lampa na końcu stożka ogonowego, pod wylotem APU: środek podstawy klosza.
pub fn tail_lamp() -> Vec3 {
    pt(37.30, 4.785, 0.0)
}
fn tail(mesh: &mut MeshBuilder, part: u32) {
    let (c, n) = (tail_lamp(), Vec3::X);
    mesh.add_all(&turned(c, n, &[(-0.03, 0.094), (0.012, 0.094), (0.016, 0.088), (0.016, 0.0)], 28), RIM, part);
    for k in 0..6 {
        let a = std::f32::consts::TAU * (k as f32 + 0.5) / 6.0;
        mesh.add(&Piece::cylinder(c + Vec3::new(0.016, a.sin() * 0.085, a.cos() * 0.085), n, 0.004, 0.004, 8), STEEL, part);
    }
    mesh.add(&dome(c + n * 0.016, n, 0.078, 0.060), CLEAR, part);
    let nav = c + Vec3::new(0.03, 0.0, 0.034);
    mesh.add_all(&turned(nav, n, &[(-0.014, 0.018), (0.0, 0.018), (0.0, 0.012)], 14), CASE, part);
    mesh.add(&dome(nav, n, 0.014, 0.026), Mat::new(0xe6e8e6, 0.8), part);
    mesh.add(&dome(nav, n, 0.015, 0.028), emit(WHITE), part | node::bits(N_NAV_W));
    let st = c + Vec3::new(0.038, 0.0, -0.030);
    mesh.add(&bowl(st, n, 0.034, 0.018), MIRROR, part);
    coil(mesh, st + n * 0.004, n, 0.016, part, N_STROBE_T);
}

/// Beacony: podstawa na poszyciu i kierunek na zewnątrz (grzbiet, brzuch).
pub fn beacons() -> [(Vec3, Vec3); 2] {
    let top = fus_row(15.0)[0];
    [(pt(15.0, top, 0.0), Vec3::Y), (pt(15.0, 1.747, 0.0), -Vec3::Y)]
}
fn beacon(mesh: &mut MeshBuilder, c: Vec3, n: Vec3, part: u32) {
    // podstawa z uszczelką i śrubami
    mesh.add_all(&turned(c, n, &[(-0.02, 0.125), (0.006, 0.125), (0.014, 0.100), (0.014, 0.0)], 32), RIM, part);
    for k in 0..8 {
        let a = std::f32::consts::TAU * k as f32 / 8.0;
        mesh.add(&Piece::cylinder(c + n * 0.011 + Vec3::new(a.cos(), 0.0, a.sin()) * 0.109, n, 0.006, 0.008, 8), STEEL, part);
    }
    mesh.add(&lathe(c, n, &[(0.014, 0.088), (0.022, 0.088), (0.028, 0.080)], 28), CASE, part);
    // czerwony klosz, pod nim odbłyśnik i zwinięta rurka lampy błyskowej
    mesh.add(&lathe(c, n, &[(0.022, 0.080), (0.060, 0.078), (0.085, 0.068), (0.102, 0.046), (0.110, 0.020), (0.111, 0.001)], 28), Mat::glass(0xd21a10), part);
    mesh.add(&lathe(c, n, &[(0.016, 0.066), (0.030, 0.030), (0.036, 0.001)], 24), MIRROR, part);
    let (a, b) = n.any_orthonormal_pair();
    let pts: Vec<Vec3> = (0..=36).map(|i| i as f32 / 36.0).map(|u| {
        let t = u * 2.5 * std::f32::consts::TAU;
        c + (a * t.cos() + b * t.sin()) * 0.030 + n * (0.042 + 0.040 * u)
    }).collect();
    mesh.add(&super::a320_apu::sweep(&pts, 0.005), TUBE, part);
    mesh.add(&lathe(c, n, &[(0.024, 0.076), (0.060, 0.074), (0.083, 0.064), (0.098, 0.044), (0.106, 0.018), (0.107, 0.001)], 24), emit([255, 70, 45]), part | node::bits(N_BEACON));
}

/* ------------------------------------------------------------------ reflektory lądowania */

/// Wnęka reflektora w dolnym poszyciu przy kadłubie: środek (układ pomiarów) i połowa otworu (x, z).
const LL: (f32, f32) = (16.34, 2.75);
const LL_HOLE: (f32, f32) = (0.135, 0.130);
const LL_R: f32 = 0.095;
/// Wysunięty reflektor patrzy do przodu i o 6° w dół.
const LL_SWING: f32 = 84.0;

fn under(x: f32, z: f32) -> Vec3 {
    wing_pt(z, (x - wing_le(z)) / (wing_te(z) - wing_le(z)), false)
}
/// Wycięcie w poszyciu skrzydła: zakres rozpiętości i ułamków cięciwy (brzeg przykrywa blacha wokół wnęki).
pub(crate) fn landing_cut() -> [(f32, f32); 2] {
    let s = |x: f32| (x - wing_le(LL.1)) / (wing_te(LL.1) - wing_le(LL.1));
    [(LL.1 - 0.16, LL.1 + 0.16), (s(LL.0 - 0.195), s(LL.0 + 0.195))]
}
/// Reflektor schowany (lewy): środek szyby, kierunek świecenia (w dół), oś zawiasu – przednia krawędź wnęki.
fn landing() -> (Vec3, Vec3, [Vec3; 2]) {
    let c = under(LL.0, LL.1);
    let t = (under(LL.0, LL.1 + 0.1) - under(LL.0, LL.1 - 0.1)).normalize();
    let f = (under(LL.0 + 0.1, LL.1) - under(LL.0 - 0.1, LL.1)).normalize();
    let n = f.cross(t).normalize();
    let n = if n.y > 0.0 { -n } else { n };
    let h = c - f * (LL_R + 0.028) - n * 0.012;
    (c, n, [h - t * 0.1, h + t * 0.1])
}
fn landing_arm(ext: f32) -> Mat4 {
    let (_, _, [a, b]) = landing();
    hinge(a, b, -ext.clamp(0.0, 1.0) * LL_SWING.to_radians())
}
/// Środek szyby wysuniętego reflektora (lewy).
pub fn landing_out() -> Vec3 {
    landing_arm(1.0).transform_point3(landing().0)
}
/// Środek silnika pod stropem wnęki, nad schowaną lampą.
fn landing_motor() -> Vec3 {
    under(LL.0 + 0.075, LL.1) + Vec3::Y * 0.150
}
fn landing_light(mesh: &mut MeshBuilder, part: u32) {
    let (x0, z0) = LL;
    let (hx, hz) = LL_HOLE;
    // blacha wokół wnęki, ścianki i dno
    let xs = crate::geom::refine(&[x0 - 0.255, x0 - hx, x0 + hx, x0 + 0.255], 0.07);
    let zs = crate::geom::refine(&[z0 - 0.19, z0 - hz, z0 + hz, z0 + 0.19], 0.07);
    let hole = |x: f32, z: f32| (x - x0).abs() < hx && (z - z0).abs() < hz;
    mesh.add_sym(&Piece::grid(&xs, &zs, |x, z| under(x, z) - Vec3::Y * 0.003, Some(&hole)), BOX_MAT, part);
    let top = under(x0, z0).y + 0.19;
    let wall = |a: (f32, f32), b: (f32, f32)| Piece::grid(&lin(0.0, 1.0, 3), &[0.0, 1.0], |u, v| {
        let q = under(a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u) - Vec3::Y * 0.003;
        Vec3::new(q.x, q.y + (top - q.y) * v, q.z)
    }, None);
    let k = [(x0 - hx, z0 - hz), (x0 + hx, z0 - hz), (x0 + hx, z0 + hz), (x0 - hx, z0 + hz)];
    for i in 0..4 {
        mesh.add_sym(&wall(k[i], k[(i + 1) % 4]), Mat::new(0x777d70, 0.12), part);
    }
    mesh.add_sym(&Piece::grid(&[x0 - hx, x0 + hx], &[z0 - hz, z0 + hz], |x, z| Vec3::new(x + DX, top, z), None), Mat::new(0x5e6358, 0.12), part);
    for (i, &(x, z)) in k.iter().enumerate() {
        let (sx, sz) = (if i == 1 || i == 2 { 1.0 } else { -1.0 }, if i > 1 { 1.0 } else { -1.0 });
        for (dx, dz) in [(0.03, 0.03), (-0.10, 0.03), (0.03, -0.09)] {
            mesh.add_sym(&Piece::cylinder(under(x + sx * dx, z + sz * dz) - Vec3::Y * 0.004, Vec3::Y, 0.006, 0.004, 8), STEEL, part);
        }
    }
    // silnik elektryczny z przekładnią pod stropem wnęki, przekładnia przy ściance i wał zawiasu
    let (c, n, [a, b]) = landing();
    let ax = (b - a).normalize();
    let mid = (a + b) * 0.5;
    mesh.add_sym(&Piece::tube(mid - ax * 0.126, mid + ax * 0.126, 0.010, 12), STEEL, part);
    let motor = landing_motor();
    mesh.add_sym(&Piece::tube(motor - ax * 0.085, motor + ax * 0.04, 0.030, 18), CASE, part);
    mesh.add_sym(&Piece::tube(motor + ax * 0.04, motor + ax * 0.095, 0.036, 18), RIM, part);
    mesh.add_sym(&Piece::tube(motor + ax * 0.116, mid + ax * 0.116, 0.011, 10), RIM, part);
    mesh.add_sym(&Piece::tube(motor + ax * 0.09, motor + ax * 0.126, 0.018, 12), STEEL, part);

    // ruchomy reflektor: szyba, odbłyśnik, żarówka, obudowa z żebrami i dwa ramiona do wału
    let mut left = MeshBuilder::default();
    let arm = part | node::bits(N_LL);
    left.add(&dome(c, n, LL_R, 0.014), CLEAR, arm);
    left.add(&bowl(c - n * 0.002, n, LL_R - 0.002, 0.062), MIRROR, arm);
    left.add(&Piece::tube(c - n * 0.058, c - n * 0.018, 0.009, 12), TUBE, arm);
    left.add_all(&turned(c, n, &[(0.002, LL_R - 0.003), (0.004, LL_R + 0.004), (0.002, LL_R + 0.012), (-0.022, LL_R + 0.012), (-0.022, LL_R + 0.002)], 32), RIM, arm);
    left.add_all(&turned(c, n, &[(-0.022, LL_R + 0.004), (-0.055, 0.082), (-0.080, 0.050), (-0.100, 0.046), (-0.100, 0.0)], 32), CASE, arm);
    for d in [-0.036f32, -0.050, -0.064] {
        let r = LL_R + 0.008 + (d + 0.036) * 0.9;
        left.add_all(&turned(c, n, &[(d, r - 0.03), (d, r), (d - 0.004, r), (d - 0.004, r - 0.03)], 32), CASE, arm);
    }
    for s in [-1.0f32, 1.0] {
        let side = ax * s * (LL_R + 0.015);
        for w in [(mid + side, c + side - n * 0.012), (c + side - n * 0.012, c + side * 0.75 - n * 0.075)] {
            left.add(&Piece::tube(w.0, w.1, 0.008, 10), STEEL, arm);
        }
        left.add(&Piece::tube(mid + side * 0.93, mid + side * 1.07, 0.018, 14), STEEL, arm);
    }
    left.add(&dome(c, n, LL_R - 0.003, 0.0155), emit(WHITE), part | node::bits(N_LANDING));
    mesh.append_pair(left);
}

/* ------------------------------------------------------------------ logo, skrzydło, goleń */

/// Lampa logo: na nieruchomej części statecznika poziomego, przed sterem wysokości.
pub fn logo() -> Vec3 {
    htp_pt(1.95, 0.40, 1.0)
}
pub fn wing_scan() -> (Vec3, Vec3) {
    at_height(12.6, 4.25)
}
/// Lampa wpuszczona w poszycie: pierścień z wkrętami, odbłyśnik z żarówką i szyba.
fn flush(mesh: &mut MeshBuilder, c: Vec3, n: Vec3, r: f32, part: u32, lit: u32) {
    mesh.add_all(&turned(c, n, &[(-0.01, r * 1.32), (0.004, r * 1.30), (0.005, r), (0.002, r)], 28), RIM, part);
    mesh.add(&lathe(c, n, &[(0.002, r), (0.0035, r * 0.6), (0.003, r * 0.25), (0.006, 0.001)], 28), MIRROR, part);
    mesh.add(&dome(c + n * 0.003, n, r * 0.2, r * 0.16), TUBE, part);
    mesh.add(&dome(c + n * 0.004, n, r, r * 0.20), CLEAR, part);
    mesh.add(&dome(c + n * 0.004, n, r * 0.97, r * 0.21), emit(WHITE), lit);
    let (a, b) = n.any_orthonormal_pair();
    for k in 0..6 {
        let t = std::f32::consts::TAU * k as f32 / 6.0;
        mesh.add(&Piece::cylinder(c + n * 0.005 + (a * t.cos() + b * t.sin()) * r * 1.16, n, r * 0.055, 0.003, 8), STEEL, part);
    }
}
/// Kierunek świecenia reflektorów zjazdu z pasa (lewy): prostopadle do szyby, lekko w dół.
fn turnoff_dir() -> Vec3 {
    Vec3::new(-1.0, -0.13, 0.62).normalize()
}

pub fn add(mesh: &mut MeshBuilder, lamps: &mut Vec<Lamp>, lights: &mut Vec<Light>) {
    let part = Part::Lights.id();
    wing_tip(mesh, part);
    tail(mesh, part);
    for (c, n) in beacons() {
        beacon(mesh, c, n, part);
    }
    landing_light(mesh, part);
    let up = (htp_pt(1.95, 0.42, 1.0) - htp_pt(1.95, 0.38, 1.0)).cross(htp_pt(2.0, 0.40, 1.0) - htp_pt(1.9, 0.40, 1.0)).normalize();
    let up = if up.y < 0.0 { -up } else { up };
    let (w, wn) = wing_scan();
    for s in [Vec3::ONE, MZ] {
        flush(mesh, logo() * s, up * s, 0.05, part | node::bits(node::THS), part | node::bits(N_LOGO));
        flush(mesh, w * s, wn * s, 0.062, part, part | node::bits(N_WING));
        // świecące szyby reflektorów na goleni (same lampy są częścią modelu podwozia)
        mesh.add(&dome(LAMP_TURNOFF * s, Vec3::new(-1.0, 0.0, 0.57) * s, 0.052, 0.008), emit(WHITE), part | node::bits(N_TURNOFF));
    }
    mesh.add(&dome(LAMP_TAKEOFF, -Vec3::X, 0.098, 0.010), emit(WHITE), part | node::bits(N_TAKEOFF));
    mesh.add(&dome(LAMP_TAXI, -Vec3::X, 0.078, 0.008), emit(WHITE), part | node::bits(N_TAXI));

    // poświaty: kierunek i połowa kąta, z którego lampę widać
    let mut glow = |pos: Vec3, rgb: [u8; 3], node: u32, dir: Vec3, half: f32, size: f32| lamps.push(Lamp { pos, rgb, node, dir: dir.normalize(), half, size });
    // pozycyjne: czerwone i zielone od nosa do 110° na bok, białe 70° na każdą stronę od ogona
    let side = Vec3::new(-55f32.to_radians().cos(), 0.0, 55f32.to_radians().sin());
    glow(tip_nav(), RED, N_NAV, side, 55.0, 1.0);
    glow(tip_nav() * MZ, GREEN, N_NAV_G, side * MZ, 55.0, 1.0);
    glow(tail_lamp() + Vec3::new(0.05, 0.0, 0.034), WHITE, N_NAV_W, Vec3::X, 70.0, 1.0);
    for s in [Vec3::ONE, MZ] {
        glow(tip_strobe() * s, XENON, N_STROBE, Vec3::new(-0.5, 0.0, 0.86) * s, 130.0, 2.6);
    }
    glow(tail_lamp() + Vec3::new(0.05, 0.0, -0.03), XENON, N_STROBE_T, Vec3::X, 100.0, 2.4);
    for (c, n) in beacons() {
        glow(c + n * 0.07, [255, 60, 35], N_BEACON, n, 100.0, 1.7);
    }
    let (lc, ln, _) = landing();
    for (k, s) in [Vec3::ONE, MZ].into_iter().enumerate() {
        glow((lc + ln * 0.014) * s, WHITE, N_LANDING + k as u32, ln * s, 62.0, 2.8);
        glow(LAMP_TURNOFF * s, WHITE, N_TURNOFF, turnoff_dir() * s, 65.0, 1.5);
        glow(logo() * s, WHITE, N_LOGO, Vec3::Y, 75.0, 0.6);
        glow((w + wn * 0.012) * s, WHITE, N_WING, (scan_aim() - w) * s, 60.0, 0.9);
    }
    glow(LAMP_TAKEOFF, WHITE, N_TAKEOFF, -Vec3::X, 62.0, 2.4);
    glow(LAMP_TAXI, WHITE, N_TAXI, -Vec3::X, 65.0, 1.9);

    // źródła światła sceny
    let point = |pos: Vec3, rgb: [f32; 3], power: f32, range: f32, n: u32| Light { pos, dir: Vec3::Y, rgb, power, cone: 0.0, range, node: n };
    let spot = |pos: Vec3, dir: Vec3, cone: f32, power: f32, range: f32, n: u32| Light { pos, dir: dir.normalize(), rgb: [1.0, 0.95, 0.84], power, cone, range, node: n };
    lights.push(point(tip_nav() + Vec3::new(-0.14, 0.0, 0.10), [1.0, 0.15, 0.1], 0.25, 8.0, N_NAV));
    lights.push(point((tip_nav() + Vec3::new(-0.14, 0.0, 0.10)) * MZ, [0.15, 1.0, 0.4], 0.25, 8.0, N_NAV_G));
    lights.push(point(tail_lamp() + Vec3::new(0.25, 0.0, 0.03), [1.0, 1.0, 1.0], 0.12, 8.0, N_NAV_W));
    for s in [Vec3::ONE, MZ] {
        lights.push(point((tip_strobe() + Vec3::new(-0.25, 0.0, 0.12)) * s, [0.95, 0.97, 1.0], 16.0, 50.0, N_STROBE));
    }
    lights.push(point(tail_lamp() + Vec3::X * 0.3, [0.95, 0.97, 1.0], 14.0, 45.0, N_STROBE_T));
    for (c, n) in beacons() {
        lights.push(point(c + n * 0.25, [1.0, 0.1, 0.05], 6.0, 25.0, N_BEACON));
    }
    for (k, s) in [Vec3::ONE, MZ].into_iter().enumerate() {
        lights.push(spot((lc + ln * 0.10) * s, ln * s, 15.0, 2200.0, 600.0, N_LANDING + k as u32));
        let aim = pt(33.6, 8.6, 0.0);
        lights.push(spot((logo() + Vec3::Y * 0.08) * s, (aim - logo()) * s, 58.0, 11.0, 20.0, N_LOGO));
        lights.push(spot((w + wn * 0.08) * s, (scan_aim() - w) * s, 15.0, 130.0, 50.0, N_WING));
        // źródła światła z goleni stoją przed drzwiami i zastrzałem, żeby nie ucinały snopa
        let q = LAMP_TURNOFF;
        lights.push(spot(Vec3::new(-14.2, q.y, q.z + 0.25) * s, turnoff_dir() * s, 36.0, 150.0, 110.0, N_TURNOFF));
    }
    lights.push(spot(LAMP_TAKEOFF - Vec3::X * 1.8, Vec3::new(-1.0, -0.035, 0.0), 15.0, 380.0, 350.0, N_TAKEOFF));
    lights.push(spot(LAMP_TAXI - Vec3::X * 1.8, Vec3::new(-1.0, -0.06, 0.0), 32.0, 200.0, 170.0, N_TAXI));

    // APU: wylot spalin i wlot z klapą (samo APU – `a320_apu`)
    let apu = Part::Apu.id();
    // wylot spalin: ciemny otwór na końcu stożka i żar w środku, gdy APU pracuje
    let tip = fus_row(37.3);
    let exit = pt(37.302, tip[3], 0.0);
    mesh.add(&Piece::cylinder(exit - Vec3::X * 0.7, Vec3::X, 0.15, 0.004, 24), Mat::new(0x101113, 0.2), apu);
    mesh.add(&Piece::cylinder(exit - Vec3::X * 0.66, Vec3::X, 0.13, 0.01, 16), Mat::emit(0xff7a2a), apu | node::bits(N_APU_RUN));
    // wlot powietrza na prawej burcie stożka z klapą zawiasowaną z tyłu (otwiera się do przodu jak czerpak)
    let (x0, x1) = (33.7, 34.35);
    let deg = (118.0, 140.0);
    let grid = |off: f32| Piece::grid(&crate::geom::lin(x0, x1, 6), &crate::geom::lin(deg.0, deg.1, 4), |x, d| {
        let (p, n) = at_angle(x, d);
        p + n * off
    }, None);
    mesh.add(&grid(0.003).mirrored_z(), Mat::new(0x101113, 0.2), apu | node::bits(super::a320_apu::N_DOOR + 1));
    mesh.add(&grid(0.01).mirrored_z(), Mat::new(0xf2f3f5, 0.55), apu | node::bits(N_APU_DOOR));
}

/// Klapa wlotu APU (lewa strona; na samolocie – odbicie na prawą burtę).
fn apu_door(open: f32) -> Mat4 {
    let (a, _) = at_angle(34.35, 118.0);
    let (b, _) = at_angle(34.35, 140.0);
    hinge(a, b, -open.clamp(0.0, 1.0) * 30f32.to_radians())
}

/// Punkt, w który celuje reflektor skrzydła (krawędź natarcia za silnikiem).
pub fn scan_aim() -> Vec3 {
    wing_pt(9.0, 0.0, true) + Vec3::Y * 0.2
}

/// Miejsca podpisów w zakładkach z lampami z bliska.
pub fn marks_tip() -> [Vec3; 4] {
    [wing_pt(16.9, 0.004, true), tip_nav() + Vec3::new(-0.02, 0.02, 0.0), tip_strobe() - Vec3::X * 0.01, wing_pt(16.82, TIP_CUT + 0.005, true)]
}
pub fn marks_tail() -> [Vec3; 4] {
    let c = tail_lamp();
    [c + Vec3::new(0.05, 0.0, 0.034), c + Vec3::new(0.05, 0.0, -0.03), c + Vec3::new(0.05, 0.05, -0.03), pt(37.30, fus_row(37.3)[3] + 0.10, 0.06)]
}
pub fn marks_beacon() -> [Vec3; 4] {
    let (c, _) = beacons()[0];
    [c + Vec3::new(0.0, 0.085, 0.066), c + Vec3::new(0.0, 0.065, 0.02), c + Vec3::new(0.02, 0.025, 0.05), c + Vec3::new(0.109, 0.014, 0.0)]
}
pub fn marks_landing() -> [Vec3; 6] {
    let (c, n, [a, b]) = landing();
    let m = landing_arm(1.0);
    let ax = (b - a).normalize();
    let mid = (a + b) * 0.5;
    [
        m.transform_point3(c + n * 0.014),
        m.transform_point3(c - n * 0.05 + ax * 0.088),
        m.transform_point3(mid.lerp(c, 0.5) + ax * 0.11),
        landing_motor() - Vec3::Y * 0.03 + ax * 0.075,
        mid + ax * 0.12,
        under(LL.0 + 0.2, LL.1 + 0.1),
    ]
}
/// Lampy na goleni przedniej: start, kołowanie, zjazd w lewo i w prawo.
pub fn marks_nose() -> [Vec3; 4] {
    [LAMP_TAKEOFF, LAMP_TAXI, LAMP_TURNOFF, LAMP_TURNOFF * MZ]
}

pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState, time: f32) {
    use crate::ll::{beacon_on, strobe_on, strobe_tail_on};
    let off = Mat4::from_scale(Vec3::ZERO);
    let mirror = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
    let (leg, ths) = (out[N_NOSE as usize], out[node::THS as usize]);
    let arm = [world * landing_arm(st.landing_ext), world * mirror * landing_arm(st.landing_ext) * mirror];
    // reflektory lądowania zapalają się dopiero po wysunięciu, a te na goleni gasną razem z jej chowaniem
    let (ready, down) = (st.landing && st.landing_ext > 0.97, st.gear_up < 0.05);
    let lit = [
        (N_NAV, st.nav && st.nav_vis[0], world),
        (N_NAV_G, st.nav && st.nav_vis[1], world),
        (N_NAV_W, st.nav && st.nav_vis[2], world),
        (N_BEACON, st.beacon && beacon_on(time), world),
        (N_STROBE, st.strobe && strobe_on(time), world),
        (N_STROBE_T, st.strobe && strobe_tail_on(time), world),
        (N_LANDING, ready, arm[0]),
        (N_LANDING + 1, ready, arm[1]),
        // przełącznik NOSE w położeniu T.O. (pas) zapala oba górne reflektory, w położeniu TAXI – jeden
        (N_TAKEOFF, st.taxi && st.landing && down, leg),
        (N_TAXI, st.taxi && down, leg),
        (N_TURNOFF, st.turnoff && down, leg),
        (N_LOGO, st.logo, ths),
        (N_WING, st.wing_light, world),
        (N_APU_RUN, st.apu > 0.6, world),
    ];
    for (n, on, m) in lit {
        out[n as usize] = if on { m } else { off };
    }
    (out[N_LL as usize], out[N_LL as usize + 1]) = (arm[0], arm[1]);
    // klapa otwiera się przed rozruchem APU i zostaje otwarta, dopóki pracuje
    let flap = st.apu_lab.map_or((st.apu * 3.0).min(1.0), |a| a[1]);
    out[N_APU_DOOR as usize] = world * mirror * super::a320_apu::door(st.apu_doors) * apu_door(flap) * mirror;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn posed(f: impl Fn(&mut PlaneState), t: f32) -> [Mat4; node::COUNT] {
        let mut st = PlaneState::default();
        f(&mut st);
        let mut out = [Mat4::IDENTITY; node::COUNT];
        pose(&mut out, Mat4::IDENTITY, &st, t);
        out
    }
    fn on(m: &[Mat4; node::COUNT], n: u32) -> bool {
        m[n as usize].determinant().abs() > 1e-6
    }

    #[test]
    fn landing_light_folds_into_wing() {
        // schowany leży w skrzydle, wysunięty wisi pod nim i patrzy do przodu, trochę w dół
        let (c, n, _) = landing();
        assert!(n.y < -0.95);
        let back = landing_arm(0.0).transform_point3(c - n * 0.10);
        assert!(back.y > c.y + 0.08);
        let (q, d) = (landing_out(), landing_arm(1.0).transform_vector3(n));
        assert!(q.y < c.y - 0.10, "{q}");
        assert!(d.x < -0.98 && d.y < -0.05 && d.y > -0.15, "{d}");
        // obudowa nie dotyka poszycia
        assert!(q.y + LL_R + 0.012 < under(LL.0 - 0.1, LL.1 + LL_R).y + 0.02);
        let [z, s] = landing_cut();
        assert!(z.0 > 2.05 && s.1 < super::super::a320_wing::SPAR_R);
    }

    #[test]
    fn landing_light_waits_for_extension() {
        let on_at = |ext: f32| on(&posed(|p| (p.landing, p.landing_ext) = (true, ext), 0.0), N_LANDING);
        assert!(!on_at(0.0) && !on_at(0.5) && on_at(1.0));
        let mut live = PlaneState::default();
        let goal = PlaneState { landing: true, ..live };
        for _ in 0..240 {
            live.approach(&goal, 1.0 / 60.0);
        }
        assert!(live.landing_ext > 0.97);
    }

    #[test]
    fn nose_lamps_need_gear() {
        let all = |p: &mut PlaneState| (p.taxi, p.landing, p.landing_ext, p.turnoff) = (true, true, 1.0, true);
        let m = posed(all, 0.0);
        assert!(on(&m, N_TAKEOFF) && on(&m, N_TAXI) && on(&m, N_TURNOFF));
        let m = posed(|p| { all(p); p.gear_up = 1.0 }, 0.0);
        assert!(!on(&m, N_TAKEOFF) && !on(&m, N_TAXI) && !on(&m, N_TURNOFF) && on(&m, N_LANDING));
        // samo kołowanie – bez reflektora startu
        assert!(!on(&posed(|p| p.taxi = true, 0.0), N_TAKEOFF));
    }

    #[test]
    fn flash_rhythm() {
        let count = |n: u32| {
            let lit = |k: i32| on(&posed(|p| (p.beacon, p.strobe) = (true, true), k as f32 * 0.01), n);
            (1..6600).filter(|&k| lit(k) && !lit(k - 1)).count()
        };
        // 66 s: beacon ok. 55 razy na minutę, skrzydła błyskają podwójnie, ogon pojedynczo
        assert!((59..=62).contains(&count(N_BEACON)), "{}", count(N_BEACON));
        assert_eq!(count(N_STROBE), 2 * count(N_STROBE_T));
    }

    #[test]
    fn lamps_sit_on_the_plane() {
        let p = super::super::a320::Plane::build();
        for l in &p.lamps {
            // każda lampa ma tuż obok siebie świecącą szybę i nieruchomą albo ruchomą oprawę
            let near = |lit: bool| p.mesh.verts.iter().any(|v| (v.part & crate::geom::F_EMIT != 0) == lit && (Vec3::from(v.pos) - l.pos).length() < 0.12 && (!lit || node::of(v.part) as u32 == l.node));
            assert!(near(true) && near(false), "lampa {} {}", l.node, l.pos);
        }
        // pozycyjne i błyskowe w krawędzi natarcia, tuż przed wingtip fence
        assert!(tip_nav().x < wing_pt(16.955, TIP_CUT, true).x && tip_nav().x > wing_pt(16.955, 0.0, true).x);
        assert!(tip_strobe().x > wing_pt(16.865, 0.0, true).x);
    }
}
