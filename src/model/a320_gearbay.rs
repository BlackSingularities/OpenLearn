//! Wnęki podwozia A320 i ich drzwi. Według zdjęć i opisu instalacji:
//! - wnęki główne leżą pod kadłubem, po obu stronach belki kilowej. Każdą zamykają duże drzwi na zawiasach przy
//!   osi samolotu, otwierane hydraulicznie tylko na czas ruchu goleni; otwór na goleń w spodzie skrzydła zakrywa
//!   osłona przykręcona do goleni i mała klapka na zawiasach obok niej,
//! - wnęka przednia ma długie drzwi przednie (hydrauliczne, zamykane także po wypuszczeniu) z wycięciem na
//!   zastrzał, które zakrywa płytka na goleni, i krótkie drzwi tylne, połączone cięgnem z golenią – na ziemi
//!   zostają otwarte.
//!
//! Wymiary w układzie pomiarów `a320.rs`; lewa strona, prawa jest odbiciem.

use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

use glam::{Mat4, Vec3};

use super::a320::{fus_point, fus_row, hinge, node, pt, wing_pt, Light, Part, PAINT, SPOILER_S};
use crate::geom::{lin, Mat, MeshBuilder, Piece, F_SKIN};

/// Wnęka główna: x od – do, odległość zawiasu drzwi od osi samolotu, wysokość górnej krawędzi otworu, strop.
pub const MAIN_X: (f32, f32) = (16.95, 18.70);
const KEEL_Z: f32 = 0.13;
const MAIN_TOP: f32 = 2.50;
pub const ROOF: f32 = 3.41;
/// Otwór na goleń w spodzie skrzydła: z od – do, podział między osłonę na goleni i klapkę na zawiasach.
pub const LEG_Z: (f32, f32) = (2.05, 3.98);
const LEG_SPLIT: f32 = 3.42;
const LEG_S: (f32, f32) = (SPOILER_S, 0.74);
/// Wnęka przednia: przód drzwi przednich, wycięcie na zastrzał, podział drzwi, tył drzwi tylnych.
pub const NOSE_X: (f32, f32, f32, f32) = (3.20, 4.45, 4.95, 5.75);
/// Połowa szerokości otworu i wycięcia – kąt na obwodzie kadłuba od dolnej linii (wielokrotność podziału siatki).
pub const NOSE_T: f32 = 6.0 / 144.0 * TAU;
const NOTCH_T: f32 = 3.0 / 144.0 * TAU;
const NOSE_WALL: f32 = 0.512;
const NOSE_ROOF: f32 = 3.16;

/// Kąty otwarcia drzwi (stopnie): główne, przednie, klapka przy goleni.
const MAIN_OPEN: f32 = 75.0;
const NOSE_OPEN: f32 = 88.0;
const FLAP_OPEN: f32 = 86.0;

/// Węzły: drzwi główne L/P, klapka przy goleni L/P, drzwi tylne wnęki przedniej L/P, lampy we wnękach.
pub const N_MAIN_DOOR: u32 = 496;
const N_LEG_FLAP: u32 = 498;
const N_NOSE_AFT: u32 = 500;
/// Siłowniki drzwi głównych: cylinder L/P, tłoczysko L/P.
const N_DOOR_JACK: u32 = 212;
pub const N_LAMP: u32 = 511;

const WALL: Mat = Mat::new(0xb4b8aa, 0.28);
const RIB: Mat = Mat::new(0xc6cabd, 0.30);
const INNER: Mat = Mat::new(0xd5d8d4, 0.38);
const ARM: Mat = Mat::new(0xa8adb0, 0.45);
const SEAL: Mat = Mat::new(0x303338, 0.15);
const SLIT: Mat = Mat::new(0x3b4046, 0.2);
const BOLT: Mat = Mat::metal(0x7d8288, 0.6);
const STEEL: Mat = Mat::metal(0x8d9298, 0.6);
const HYD: [Mat; 3] = [Mat::new(0x4f9a5b, 0.45), Mat::new(0x3f73b5, 0.45), Mat::new(0xc9a63a, 0.45)];
const CABLE: Mat = Mat::new(0x24272b, 0.3);
const RED: Mat = Mat::new(0xb3261e, 0.4);

/// Kąt na obwodzie, przy którym poszycie w miejscu `x` spełnia warunek malejący `f` (przeszukiwanie połówkami).
fn solve(x: f32, lo: f32, f: impl Fn(f32, f32) -> bool) -> f32 {
    let (mut lo, mut hi) = (lo, PI);
    for _ in 0..32 {
        let m = 0.5 * (lo + hi);
        let (y, z) = fus_point(x, m);
        if f(y, z) { lo = m } else { hi = m }
    }
    0.5 * (lo + hi)
}

/// Obwód otworu drzwi głównych: od krawędzi pod skrzydłem do zawiasu przy belce kilowej.
pub fn main_t() -> (f32, f32) {
    static T: OnceLock<(f32, f32)> = OnceLock::new();
    *T.get_or_init(|| {
        let x = 0.5 * (MAIN_X.0 + MAIN_X.1);
        (solve(x, 0.5, |y, _| y > MAIN_TOP), solve(x, 2.0, |_, z| z > KEEL_Z))
    })
}

/// Otwory do wycięcia w poszyciu: x od – do, kąty na obwodzie od – do (lewa burta).
pub fn skin_cuts() -> [(f32, f32, f32, f32); 2] {
    let (a, b) = main_t();
    [(MAIN_X.0, MAIN_X.1, a, b), (NOSE_X.0, NOSE_X.3, PI - NOSE_T, PI)]
}

/// Otwór wnęki przedniej w poszyciu (x, kąt na obwodzie).
pub fn in_nose_hole(x: f32, t: f32) -> bool {
    x > NOSE_X.0 && x < NOSE_X.3 && (t - PI).abs() < NOSE_T
}
fn in_notch(x: f32, t: f32) -> bool {
    x > NOSE_X.1 && x < NOSE_X.2 && (t - PI).abs() < NOTCH_T
}
/// Wnęka przednia od środka: tu nie ma wręg i podłużnic.
pub fn in_nose_bay(x: f32, y: f32) -> bool {
    x > NOSE_X.0 - 0.06 && x < NOSE_X.3 + 0.06 && y < fus_row(x)[1] + 0.10
}

/// Punkt poszycia na głębokości `d` do środka kadłuba.
fn skin(x: f32, t: f32, d: f32) -> Vec3 {
    let q = |t: f32| { let (y, z) = fus_point(x, t); pt(x, y, z) };
    let a = q(t);
    if d == 0.0 {
        return a;
    }
    let v = q(t + 0.02) - q(t - 0.02);
    let n = Vec3::new(0.0, v.z, -v.y).normalize_or(Vec3::Y);
    let c = pt(x, fus_row(x)[3], 0.0);
    a + if n.dot(c - a) > 0.0 { n } else { -n } * d
}
/// Dolne poszycie skrzydła nad golenią na głębokości `d`.
fn under(z: f32, s: f32, d: f32) -> Vec3 {
    wing_pt(z, s, false) + Vec3::Y * d
}

type Surf<'a> = &'a dyn Fn(f32, f32, f32) -> Vec3;

/// Drzwi z blachy zewnętrznej i wytłoczonej wewnętrznej: ramka z nitami i uszczelką dookoła, wzmocnienia w poprzek.
/// `f(u, v, d)` – powierzchnia z głębokością, `at(p)` – przeniesienie do układu węzła, `ribs` – miejsca wzmocnień (u).
struct Door<'a> {
    f: Surf<'a>,
    us: Vec<f32>,
    vs: Vec<f32>,
    ribs: Vec<f32>,
    deep: f32,
    /// Skąd zaczynają się wzmocnienia (ułamek szerokości) – przy kołach drzwi są cieńsze.
    from: f32,
    skip: Option<&'a dyn Fn(f32, f32) -> bool>,
}

fn door(d: &Door, put: &mut dyn FnMut(&Piece, Mat, bool)) {
    let (f, us, vs) = (d.f, &d.us, &d.vs);
    put(&Piece::grid(us, vs, |u, v| f(u, v, 0.0), d.skip), PAINT, true);
    let (u0, u1) = (us[0], us[us.len() - 1]);
    let (v0, v1) = (vs[0], vs[vs.len() - 1]);
    // długości boków w metrach – do ramki stałej szerokości
    let (lu, lv) = ((f(u1, (v0 + v1) / 2.0, 0.0) - f(u0, (v0 + v1) / 2.0, 0.0)).length(), (f((u0 + u1) / 2.0, v1, 0.0) - f((u0 + u1) / 2.0, v0, 0.0)).length());
    let (fu, fv) = ((u1 - u0) * 0.055 / lu, (v1 - v0) * 0.055 / lv);
    let deep = d.deep;
    // wytłoczenie: ramka cienka, środek grubszy, między nimi skos
    let h = |u: f32, v: f32| {
        let e = ((u - u0).min(u1 - u) / fu).min(((v - v0).min(v1 - v)).abs() / fv).max(0.0);
        0.010 + (deep - 0.010) * ((e - 1.0) / 0.7).clamp(0.0, 1.0)
    };
    let dense = |a: f32, b: f32, w: f32, n: usize| {
        let s = (b - a).signum();
        let mut t = vec![a, a + s * w.abs() * 0.98, a + s * w.abs() * 1.7];
        t.extend(lin(a + s * w.abs() * 1.9, b - s * w.abs() * 1.9, n));
        t.extend([b - s * w.abs() * 1.7, b - s * w.abs() * 0.98, b]);
        t
    };
    let (ui, vi) = (dense(u0, u1, fu, us.len()), dense(v0, v1, fv, vs.len()));
    put(&Piece::grid(&ui, &vi, |u, v| f(u, v, h(u, v)), d.skip), INNER, false);
    // uszczelka na krawędziach
    for v in [v0, v1] {
        let inside = v + (0.5 * (v0 + v1) - v) * 0.05;
        put(&Piece::grid(us, &[0.004, 0.012], |u, k| f(u, v, k), Some(&|u: f32, _: f32| d.skip.is_some_and(|s| s(u, inside)))), SEAL, false);
    }
    for u in [u0, u1] {
        let inside = u + (0.5 * (u0 + u1) - u) * 0.05;
        put(&Piece::grid(vs, &[0.004, 0.012], |v, k| f(u, v, k), Some(&|v: f32, _: f32| d.skip.is_some_and(|s| s(inside, v)))), SEAL, false);
    }
    // nity ramki
    let nit = |put: &mut dyn FnMut(&Piece, Mat, bool), u: f32, v: f32| {
        if d.skip.is_some_and(|s| s(u, v)) {
            return;
        }
        let a = f(u, v, 0.010);
        let n = (f(u, v, 0.020) - a).normalize_or(Vec3::Y);
        put(&Piece::cylinder(a, n, 0.0075, 0.007, 6), BOLT, false);
    };
    for u in lin(u0 + fu * 0.5, u1 - fu * 0.5, (lu / 0.09) as usize + 2) {
        nit(put, u, v0 + fv * 0.5);
        nit(put, u, v1 - fv * 0.5);
    }
    for v in lin(v0 + fv * 0.5, v1 - fv * 0.5, (lv / 0.09) as usize + 2) {
        nit(put, u0 + fu * 0.5, v);
        nit(put, u1 - fu * 0.5, v);
    }
    // wzmocnienia w poprzek
    for &u in &d.ribs {
        let w = 0.016 * (u1 - u0) / lu;
        let vv: Vec<f32> = lin((v0 + (v1 - v0) * d.from).max(v0 + 1.4 * fv), v1 - 1.4 * fv, vs.len());
        for (a, b) in [(-w, -w), (w, w)] {
            put(&Piece::grid(&vv, &[0.0, 1.0], |v, k| f(u + a + (b - a) * k, v, deep - 0.004 + 0.034 * k), None), INNER, false);
        }
        put(&Piece::grid(&vv, &[-w * 1.6, w * 1.6], |v, e| f(u + e, v, deep + 0.030), None), INNER, false);
    }
}

/// Ramię zawiasu w kształcie haka (jak na zdjęciach drzwi): od `foot` na drzwiach łukiem do sworznia `pin`.
fn hook(put: &mut dyn FnMut(&Piece, Mat, bool), foot: [Vec3; 2], pin: Vec3, up: Vec3) {
    let mid = foot[1] + up * 0.09;
    let line = [foot[0], foot[1] + up * 0.03, mid.lerp(pin, 0.45) + up * 0.05, pin];
    let ax = Vec3::X;
    let hw = 0.013;
    let pts: Vec<Vec3> = lin(0.0, 1.0, 15)
        .into_iter()
        .map(|t| {
            let a = line[0].lerp(line[1], t);
            let b = line[1].lerp(line[2], t);
            let c = line[2].lerp(line[3], t);
            a.lerp(b, t).lerp(b.lerp(c, t), t)
        })
        .collect();
    let rows: Vec<Vec<Vec3>> = (0..pts.len())
        .map(|i| {
            let d = (pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::Y);
            let n = d.cross(ax).normalize_or(Vec3::Y) * 0.030;
            vec![pts[i] - ax * hw - n, pts[i] + ax * hw - n, pts[i] + ax * hw + n, pts[i] - ax * hw + n]
        })
        .collect();
    put(&Piece::loft(&rows, true), ARM, false);
    put(&Piece::cylinder(pin, ax, 0.034, 0.05, 18), ARM, false);
    put(&Piece::cylinder(pin, ax, 0.014, 0.075, 12), BOLT, false);
}

/// Zawiasy (początek, koniec osi, układ programu): drzwi główne, przednie, tylne wnęki przedniej, klapka goleni.
fn main_hinge() -> Vec3 {
    skin(MAIN_X.0, main_t().1, 0.03)
}
fn nose_hinge(x: f32) -> (Vec3, Vec3) {
    let (a, b) = if x < NOSE_X.2 { (NOSE_X.0, NOSE_X.2) } else { (NOSE_X.2, NOSE_X.3) };
    (skin(a, PI - NOSE_T, 0.03), skin(b, PI - NOSE_T, 0.03))
}
fn flap_hinge() -> (Vec3, Vec3) {
    (under(LEG_Z.1, LEG_S.0, 0.03), under(LEG_Z.1, LEG_S.1, 0.03))
}

/// Drzwi i wnęki. `leg_main`, `leg_nose` – przeniesienie części z położenia schowanego do postoju (osłony goleni),
/// `n_main`, `n_nose` – węzły goleni.
pub fn add(mesh: &mut MeshBuilder, leg_main: Mat4, leg_nose: Mat4, n_main: u32, n_nose: u32, n_nose_door: u32) {
    let gear = Part::Gear.id();
    let fus = Part::Fuselage.id();
    let mut pair = |n: u32, m: Mat4, p: &Piece, mat: Mat, outer: bool| {
        let id = if outer { fus | F_SKIN } else { gear };
        let q = p.transformed(|v| m.transform_point3(v));
        mesh.add(&q, mat, id | node::bits(n));
        mesh.add(&q.mirrored_z(), mat, id | node::bits(n + 1));
    };
    let gap = 0.006;

    // drzwi główne: od belki kilowej po skrzydło
    let (ta, tb) = main_t();
    let f = |x: f32, t: f32, d: f32| skin(x, t, d);
    let main = Door {
        f: &f,
        us: lin(MAIN_X.0 + gap, MAIN_X.1 - gap, 22),
        vs: lin(ta + 0.004, tb - 0.004, 40),
        ribs: vec![17.30, 17.62, 18.02, 18.35],
        deep: 0.036,
        from: 0.30,
        skip: None,
    };
    let id = Mat4::IDENTITY;
    door(&main, &mut |p, m, o| pair(N_MAIN_DOOR, id, p, m, o));
    let hm = main_hinge();
    for x in [17.12f32, 17.82, 18.52] {
        let pin = Vec3::new(pt(x, 0.0, 0.0).x, hm.y + 0.03, hm.z);
        hook(&mut |p, m, o| pair(N_MAIN_DOOR, id, p, m, o), [skin(x, tb - 0.22, 0.05), skin(x, tb - 0.10, 0.06)], pin, Vec3::Y);
    }
    // zaczep siłownika i zamek na drzwiach
    for (x, t) in [(17.95f32, tb - 0.30), (17.05, ta + 0.35), (18.6, ta + 0.35)] {
        for c in Piece::cuboid(skin(x, t, 0.075), Vec3::new(0.045, 0.03, 0.03)) {
            pair(N_MAIN_DOOR, id, &c, STEEL, false);
        }
    }

    // osłona na goleni i klapka obok niej
    let g = |z: f32, s: f32, d: f32| under(z, s, d);
    let ss = lin(LEG_S.0 + 0.002, LEG_S.1 - 0.001, 8);
    let leg = Door { f: &g, us: lin(LEG_Z.0 + gap, LEG_SPLIT - gap, 14), vs: ss.clone(), ribs: vec![2.35, 2.68, 3.05], deep: 0.030, from: 0.0, skip: None };
    door(&leg, &mut |p, m, o| pair(n_main, leg_main, p, m, o));
    let flap = Door { f: &g, us: lin(LEG_SPLIT + gap, LEG_Z.1 - gap, 8), vs: ss, ribs: vec![3.70], deep: 0.030, from: 0.0, skip: None };
    door(&flap, &mut |p, m, o| pair(N_LEG_FLAP, id, p, m, o));

    // drzwi przednie z wycięciem, tylne i płytka na goleni
    let ts = lin(PI - NOSE_T + 0.002, PI - 0.002, 13);
    let notch = |x: f32, t: f32| in_notch(x, t);
    let mut xs = lin(NOSE_X.0 + gap, NOSE_X.1, 24);
    xs.extend(lin(NOSE_X.1, NOSE_X.2 - gap, 9).into_iter().skip(1));
    // podział dokładnie na krawędzi wycięcia
    let mut tn: Vec<f32> = ts.iter().copied().filter(|t| (t - (PI - NOTCH_T)).abs() > 0.008).collect();
    tn.push(PI - NOTCH_T);
    tn.sort_by(f32::total_cmp);
    let fwd = Door { f: &f, us: xs, vs: tn, ribs: vec![3.62, 4.10], deep: 0.030, from: 0.0, skip: Some(&notch) };
    door(&fwd, &mut |p, m, o| pair(n_nose_door, id, p, m, o));
    let aft = Door { f: &f, us: lin(NOSE_X.2 + gap, NOSE_X.3 - gap, 12), vs: ts, ribs: vec![], deep: 0.030, from: 0.0, skip: None };
    door(&aft, &mut |p, m, o| pair(N_NOSE_AFT, id, p, m, o));
    for (n, xs) in [(n_nose_door, vec![3.36f32, 3.86, 4.66]), (N_NOSE_AFT, vec![5.10, 5.60])] {
        for x in xs {
            let (a, b) = nose_hinge(x);
            let k = (pt(x, 0.0, 0.0).x - a.x) / (b.x - a.x);
            let pin = a.lerp(b, k) + Vec3::Y * 0.04;
            hook(&mut |p, m, o| pair(n, id, p, m, o), [skin(x, PI - NOSE_T + 0.13, 0.03), skin(x, PI - NOSE_T + 0.05, 0.04)], pin, Vec3::Y);
        }
    }
    // cięgno, które łączy drzwi tylne z golenią
    pair(N_NOSE_AFT, id, &Piece::tube(skin(5.35, PI - NOSE_T + 0.12, 0.03), skin(5.35, PI - NOSE_T + 0.12, 0.24), 0.017, 14), ARM, false);

    let single = |mesh: &mut MeshBuilder, p: &Piece, mat: Mat, outer: bool| {
        let id = if outer { fus | F_SKIN } else { gear };
        mesh.add(&p.transformed(|v| leg_nose.transform_point3(v)), mat, id | node::bits(n_nose));
    };
    let plate = Door { f: &f, us: lin(NOSE_X.1 + gap, NOSE_X.2 - gap, 8), vs: lin(PI - NOTCH_T + 0.003, PI + NOTCH_T - 0.003, 12), ribs: vec![], deep: 0.026, from: 0.0, skip: None };
    door(&plate, &mut |p, m, o| single(mesh, p, m, o));

    wells(mesh);

    // szczeliny dookoła zamkniętych drzwi
    let gap = |mesh: &mut MeshBuilder, p: Piece| mesh.add_sym(&p, SLIT, fus | F_SKIN);
    let xs = lin(MAIN_X.0, MAIN_X.1, 22);
    for t in [ta, tb] {
        gap(mesh, Piece::grid(&xs, &[-0.0028, 0.0028], |x, d| skin(x, t + d, -0.002), None));
    }
    for x in [MAIN_X.0, MAIN_X.1] {
        gap(mesh, Piece::grid(&[-0.004, 0.004], &lin(ta, tb, 48), |d, t| skin(x + d, t, -0.002), None));
    }
    gap(mesh, Piece::grid(&lin(NOSE_X.0, NOSE_X.3, 40), &[-0.0022, 0.0022], |x, d| skin(x, PI - NOSE_T + d, -0.002), None));
    for x in [NOSE_X.0, NOSE_X.3] {
        gap(mesh, Piece::grid(&[-0.004, 0.004], &lin(PI - NOSE_T, PI, 14), |d, t| skin(x + d, t, -0.002), None));
    }
}

/// Zaczepy siłownika drzwi głównych: na belce kilowej i na zamkniętych drzwiach.
fn door_jack() -> [Vec3; 2] {
    [pt(17.95, 3.05, KEEL_Z + 0.06), skin(17.95, main_t().1 - 0.30, 0.10)]
}

/// Ściany wnęk: blachy, usztywnienia, przewody hydrauliki i wiązki, siłowniki drzwi, zaczepy goleni.
fn wells(mesh: &mut MeshBuilder) {
    let part = Part::Gear.id();
    let wall = |mesh: &mut MeshBuilder, a: Vec3, u: Vec3, v: Vec3, n: Vec3| {
        // ściana z usztywnieniami w poprzek i rzędami nitów
        mesh.add(&Piece::grid(&lin(0.0, 1.0, 8), &lin(0.0, 1.0, 8), |s, t| a + u * s + v * t, None), WALL, part);
        let k = (u.length() / 0.27).round().max(1.0) as usize;
        let du = u.normalize() * 0.012;
        for i in 0..=k {
            let c = a + u * (i as f32 / k as f32) + n * 0.022 + v * 0.06;
            let b = c + v * 0.94;
            let q = |s: f32, h: f32| c + du * s + n * h;
            let r = |s: f32, h: f32| b + du * s + n * h;
            let row = |f: &dyn Fn(f32, f32) -> Vec3| vec![f(-1.0, -0.022), f(1.0, -0.022), f(1.0, 0.022), f(-1.0, 0.022)];
            mesh.add(&Piece::loft(&[row(&q), row(&r)], true), RIB, part);
        }
    };
    let both = |mesh: &mut MeshBuilder, p: &Piece, m: Mat| mesh.add_sym(p, m, part);
    let (x0, x1) = MAIN_X;
    let floor = |x: f32, z: f32| {
        let t = solve(x, 1.6, |_, q| q > z);
        fus_point(x, t).0 + 0.004
    };
    // wnęki główne: ściana przednia i tylna z obrysem owiewki, belka kilowa, strop
    for (x, n) in [(x0 - 0.02, 1.0f32), (x1 + 0.02, -1.0)] {
        let out = if n > 0.0 { 1.70 } else { 1.86 };
        let zs = lin(KEEL_Z - 0.02, out, 24);
        both(mesh, &Piece::grid(&zs, &lin(0.0, 1.0, 6), |z, k| { let y0 = floor(x, z); pt(x, y0 + (ROOF - y0) * k, z) }, None), WALL);
        for z in lin(KEEL_Z + 0.05, out - 0.04, 6) {
            let y0 = floor(x, z) + 0.05;
            for p in Piece::cuboid(pt(x + n * 0.025, (y0 + ROOF) / 2.0, z), Vec3::new(0.025, (ROOF - y0) / 2.0, 0.010)) {
                both(mesh, &p, RIB);
            }
        }
        for y in [2.35f32, 2.90] {
            for p in Piece::cuboid(pt(x + n * 0.014, y, (KEEL_Z + out.min(1.62)) / 2.0), Vec3::new(0.014, 0.018, (out.min(1.62) - KEEL_Z) / 2.0)) {
                both(mesh, &p, RIB);
            }
        }
    }
    // burta nad otworem: blacha od środka z wręgami
    let (t0, t1) = (solve(17.8, 0.5, |y, _| y > ROOF), main_t().0 - 0.004);
    both(mesh, &Piece::grid(&lin(x0 - 0.02, x1 + 0.02, 12), &lin(t0, t1, 10), |x, t| skin(x, t, 0.02), None), WALL);
    for x in lin(x0 + 0.12, x1 - 0.12, 6) {
        for (a, b) in [(-0.010f32, -0.010f32), (0.010, 0.010)] {
            both(mesh, &Piece::grid(&lin(t0, t1, 10), &[0.02, 0.055], |t, d| skin(x + a, t, d) + Vec3::X * (b - a), None), RIB);
        }
        both(mesh, &Piece::grid(&lin(t0, t1, 10), &[-0.016, 0.016], |t, e| skin(x + e, t, 0.055), None), RIB);
    }
    let l = x1 - x0;
    wall_sym(mesh, &wall, pt(x0, floor(x0, KEEL_Z), KEEL_Z - 0.02), Vec3::X * l, Vec3::Y * (ROOF - floor(x0, KEEL_Z)), Vec3::Z);
    wall_sym(mesh, &wall, pt(x0, ROOF, KEEL_Z - 0.02), Vec3::X * l, Vec3::Z * 1.78, -Vec3::Y * 0.35);
    // przewody trzech instalacji hydraulicznych i wiązka na ścianie tylnej oraz przy stropie
    for (k, m) in HYD.into_iter().enumerate() {
        let d = k as f32 * 0.045;
        let run = [pt(x1 - 0.06, 2.05 + d * 0.4, 0.26 + d), pt(x1 - 0.06, 3.38 - d, 0.26 + d), pt(x1 - 0.06, 3.38 - d, 1.55), pt(x1 - 0.30, 3.40 - d, 1.72)];
        both(mesh, &super::a320_apu::sweep(&run, 0.010), m);
        let fwd = [pt(x0 + 0.05, 3.40 - d, 1.50), pt(x0 + 0.05, 3.40 - d, 0.20 + d), pt(x1 - 0.10, 3.40 - d * 0.5, 0.20 + d)];
        both(mesh, &super::a320_apu::sweep(&fwd, 0.008), m);
    }
    both(mesh, &super::a320_apu::sweep(&[pt(x0 + 0.06, 2.2, 0.30), pt(x0 + 0.06, 2.75, 0.34), pt(x0 + 0.07, 3.1, 1.2), pt(x0 + 0.07, 3.35, 1.6)], 0.014), CABLE);
    // rozdzielacz hydrauliki na ścianie tylnej
    for p in Piece::cuboid(pt(x1 - 0.07, 2.62, 0.86), Vec3::new(0.06, 0.11, 0.17)) {
        both(mesh, &p, STEEL);
    }
    for z in lin(0.74, 0.98, 4) {
        both(mesh, &Piece::cylinder(pt(x1 - 0.14, 2.62, z), Vec3::X, 0.026, 0.06, 14), BOLT);
        both(mesh, &super::a320_apu::sweep(&[pt(x1 - 0.07, 2.73, z), pt(x1 - 0.07, 2.95, z), pt(x1 - 0.06, 3.2, z + 0.04)], 0.007), HYD[((z * 100.0) as usize) % 3]);
    }
    // siłownik drzwi: cylinder na ścianie belki kilowej, tłoczysko na zaczepie drzwi (narysowany przy zamkniętych)
    let [a, b] = door_jack();
    let mut one = MeshBuilder::default();
    super::a320_wheel::jack(&mut one, a, b, 0.95, 0.98, 0.032, |n| part | node::bits(n), (N_DOOR_JACK, N_DOOR_JACK + 2));
    mesh.append_pair(one);
    // zaczep, który trzyma schowaną goleń (uplock): hak na stropie
    for p in Piece::cuboid(pt(17.50, ROOF - 0.045, 1.05), Vec3::new(0.05, 0.045, 0.06)) {
        both(mesh, &p, ARM);
    }
    both(mesh, &Piece::cylinder(pt(17.50, ROOF - 0.085, 1.05), Vec3::X, 0.022, 0.13, 14), RED);

    // wnęka przednia: boki, strop, ściany przednia i tylna
    let (n0, n1) = (NOSE_X.0 - 0.02, NOSE_X.3 + 0.02);
    let ny = |x: f32| fus_point(x, PI - NOSE_T).0;
    let zw = NOSE_WALL;
    both(mesh, &Piece::grid(&lin(n0, n1, 20), &lin(0.0, 1.0, 6), |x, k| pt(x, ny(x) + (NOSE_ROOF - ny(x)) * k, zw), None), WALL);
    mesh.add(&Piece::grid(&lin(n0, n1, 20), &lin(-1.0, 1.0, 8), |x, k| pt(x, NOSE_ROOF, zw * k), None), WALL, part);
    for (x, s) in [(n0, 1.0f32), (n1, -1.0)] {
        mesh.add(&Piece::grid(&lin(-1.0, 1.0, 16), &lin(0.0, 1.0, 6), |u, k| { let y0 = fus_point(x, PI - NOSE_T * u.abs()).0; pt(x, y0 + (NOSE_ROOF - y0) * k, zw * u) }, None), WALL, part);
        for z in [-0.30f32, 0.0, 0.30] {
            for p in Piece::cuboid(pt(x + s * 0.018, (NOSE_ROOF + 2.12) / 2.0, z), Vec3::new(0.018, (NOSE_ROOF - 2.12) / 2.0, 0.010)) {
                mesh.add(&p, RIB, part);
            }
        }
    }
    for x in lin(n0 + 0.16, n1 - 0.10, 9) {
        let y0 = ny(x) + 0.03;
        for p in Piece::cuboid(pt(x, (NOSE_ROOF + y0) / 2.0, zw - 0.016), Vec3::new(0.010, (NOSE_ROOF - y0) / 2.0, 0.016)) {
            both(mesh, &p, RIB);
        }
        for p in Piece::cuboid(pt(x, NOSE_ROOF - 0.016, 0.0), Vec3::new(0.010, 0.016, zw)) {
            mesh.add(&p, RIB, part);
        }
    }
    both(mesh, &super::a320_apu::sweep(&[pt(n1 - 0.05, 2.25, 0.44), pt(n1 - 0.05, 3.08, 0.44), pt(n0 + 0.10, 3.08, 0.44), pt(n0 + 0.10, 2.35, 0.44)], 0.009), HYD[0]);
    both(mesh, &super::a320_apu::sweep(&[pt(n1 - 0.05, 2.3, 0.38), pt(n1 - 0.05, 3.10, 0.40), pt(n0 + 0.3, 3.10, 0.40)], 0.012), CABLE);
}

/// Ściana lewej i prawej strony.
fn wall_sym(mesh: &mut MeshBuilder, wall: &dyn Fn(&mut MeshBuilder, Vec3, Vec3, Vec3, Vec3), a: Vec3, u: Vec3, v: Vec3, n: Vec3) {
    let r = |p: Vec3| Vec3::new(p.x, p.y, -p.z);
    wall(mesh, a, u, v, n);
    wall(mesh, r(a), r(u), r(v), r(n));
}

/// Miejsca podpisów części wnęki głównej przy otwartych drzwiach (lewa strona, układ programu).
pub fn marks() -> [Vec3; 7] {
    let d = main_door(1.0);
    let tb = main_t().1;
    let [a, b] = door_jack();
    [
        d.transform_point3(skin(17.30, tb - 0.55, 0.05)),
        d.transform_point3(skin(17.12, tb - 0.12, 0.13)),
        a.lerp(d.transform_point3(b), 0.62),
        pt(18.42, 2.10, KEEL_Z),
        pt(MAIN_X.1 - 0.06, 2.95, 0.30),
        pt(MAIN_X.1 - 0.12, 2.62, 0.86),
        under(2.25, 0.68, 0.0),
    ]
}

/// Światło we wnękach – świeci, gdy drzwi są otwarte.
pub fn lamps() -> Vec<Light> {
    [(pt(17.35, 3.20, 0.75), 1.1f32), (pt(17.35, 3.20, -0.75), 1.1), (pt(4.5, 2.95, 0.0), 0.8)]
        .into_iter()
        .map(|(pos, power)| Light { pos, dir: Vec3::Y, rgb: [1.0, 0.96, 0.88], power, cone: 0.0, range: 3.0, node: N_LAMP })
        .collect()
}

/// Położenie drzwi: `leg` – schowanie goleni (0–1), `open` – otwarcie drzwi hydraulicznych (0–1).
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, leg: f32, open: f32, n_nose_door: u32) {
    let mirror = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
    let mut pair = |n: u32, m: Mat4| {
        out[n as usize] = world * m;
        out[n as usize + 1] = world * mirror * m * mirror;
    };
    pair(N_MAIN_DOOR, main_door(open));
    let [a, b] = door_jack();
    let e = main_door(open).transform_point3(b);
    pair(N_DOOR_JACK, super::a320_wheel::aim(a, b, a, e));
    pair(N_DOOR_JACK + 2, super::a320_wheel::aim(b, a, e, a));
    let (a, b) = flap_hinge();
    pair(N_LEG_FLAP, hinge(a, b, -(1.0 - leg) * FLAP_OPEN.to_radians()));
    let (a, b) = nose_hinge(NOSE_X.0);
    pair(n_nose_door, hinge(a, b, -open * NOSE_OPEN.to_radians()));
    let (a, b) = nose_hinge(NOSE_X.3);
    pair(N_NOSE_AFT, hinge(a, b, -(1.0 - leg) * NOSE_OPEN.to_radians()));
    out[N_LAMP as usize] = if open > 0.3 { world } else { Mat4::ZERO };
}
pub fn main_door(open: f32) -> Mat4 {
    let h = main_hinge();
    hinge(h, h + Vec3::X, open * MAIN_OPEN.to_radians())
}
