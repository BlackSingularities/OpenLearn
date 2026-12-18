//! Podwozie A320: przednie (dwa koła 30 × 8,8 cala, chowane do przodu, sterowane) i główne (po dwa koła
//! 46 × 17 cali, goleń z amortyzatorem chowana do środka, do wnęki w owiewce pod kadłubem). Koła głównego
//! podwozia A320 zostają w locie odkryte – wnęki nie mają drzwi, jest tylko osłona na goleni.
//!
//! Wymiary: rozstaw kół 7,59 m, baza 12,64 m (dokumentacja lotniskowa Airbusa); położenie golenia i wnęk –
//! pomiar własnego modelu autora. Układ pomiarów (jak tabele w `a320.rs`).

use std::f32::consts::PI;

use glam::{Mat4, Vec3};

use super::a320::{fus_row, hinge, node, pt, Part, PlaneState};
use crate::geom::{Finish, Mat, MeshBuilder, Piece};

/// Ziemia (układ pomiarów): koła stoją na płycie, amortyzatory ugięte pod ciężarem.
pub const G: f32 = 0.20;
/// Goleń główna: oś obrotu przy chowaniu (w skrzydle) i oś kół.
const MAIN_PIVOT: (f32, f32, f32) = (17.84, 2.95, 3.35);
const MAIN_AXLE: (f32, f32, f32) = (17.84, G + MAIN_R, 3.795);
const MAIN_R: f32 = 0.584;
/// Goleń przednia: oś obrotu w kadłubie i oś kół.
const NOSE_PIVOT: (f32, f32) = (5.25, 2.55);
const NOSE_AXLE: (f32, f32) = (5.20, G + NOSE_R);
const NOSE_R: f32 = 0.381;
/// Drzwi wnęki przedniego podwozia (x od – do, połowa szerokości wnęki).
const NOSE_BAY: (f32, f32, f32) = (3.15, 5.05, 0.34);

/// Węzły: goleń główna L/P, goleń przednia, koła przednie (skręt), drzwi wnęki przedniej L/P.
pub const N_MAIN: u32 = 60;
pub const N_NOSE: u32 = 62;
pub const N_STEER: u32 = 63;
pub const N_NOSE_DOOR: u32 = 64;
/// Holownik z dyszlem (cykl lotu) – bez numeru części, niewidoczny, gdy go nie ma.
pub const N_TUG: u32 = 66;
/// Tłoczysko z kołami goleni głównej (lewa, prawa) – przesuwa się w goleni o ugięcie amortyzatora.
pub const N_MAIN_LOW: u32 = 67;

const TYRE: Mat = Mat::new(0x1c1c1e, 0.15).finish(Finish::Rubber);
const HUB: Mat = Mat::metal(0xb3b7bc, 0.55);
const BRAKE: Mat = Mat::metal(0x5d5650, 0.35);
const STRUT: Mat = Mat::metal(0xc8ccd1, 0.7);
const CHROME: Mat = Mat::metal(0xe4e7ea, 0.9);
const DARK: Mat = Mat::new(0x2a2d31, 0.25);
const PAINT: Mat = Mat::new(0xe9ebee, 0.45);

fn p3(a: (f32, f32, f32)) -> Vec3 {
    pt(a.0, a.1, a.2)
}

/// Koło z oponą (zaokrąglony bark), felgą i tarczą hamulca – oś wzdłuż z.
fn wheel(c: Vec3, r: f32, w: f32, inner: f32) -> Vec<(Piece, Mat)> {
    let h = w * 0.5;
    let tyre: Vec<(f32, f32)> = (0..=12)
        .map(|i| {
            let a = i as f32 / 12.0 * PI;
            // przekrój opony: półkole szerokości w, wysokości bocznej r − r_felgi
            let rim = r * 0.55;
            (h * a.cos(), rim + (r - rim) * (0.35 + 0.65 * a.sin()))
        })
        .collect();
    let axis_z = |p: &Piece| p.transformed(|q| c + Vec3::new(q.y, q.z, q.x));
    let rim = r * 0.55;
    vec![
        (axis_z(&Piece::revolve(&tyre, 36, Vec3::ZERO)), TYRE),
        (axis_z(&Piece::revolve(&[(h * 0.95, 0.0), (h * 0.95, rim * 0.55), (h * 0.8, rim), (-h * 0.8, rim), (-h * 0.95, rim * 0.55), (-h * 0.95, 0.0)], 28, Vec3::ZERO)), HUB),
        (Piece::cylinder(c - Vec3::Z * inner * h * 0.2, Vec3::Z, rim * 0.85, w * 0.7, 20), BRAKE),
    ]
}

/// Holownik przed nosem: niski ciągnik z kabiną z boku i dyszel do osi koła przedniego (układ pomiarów).
fn tug(mesh: &mut MeshBuilder) {
    let n = node::bits(N_TUG);
    let yellow = Mat::new(0xe8b512, 0.4);
    let glass = Mat::new(0x1b2128, 0.9);
    let cube = |mesh: &mut MeshBuilder, c: (f32, f32, f32), h: (f32, f32, f32), m: Mat| mesh.add_all(&Piece::cuboid(p3(c), Vec3::new(h.0, h.1, h.2)), m, n);
    cube(mesh, (-3.4, G + 0.85, 0.0), (2.6, 0.45, 1.25), yellow);
    cube(mesh, (-5.0, G + 1.75, 0.75), (0.55, 0.45, 0.45), yellow);
    cube(mesh, (-4.44, G + 1.8, 0.75), (0.02, 0.3, 0.38), glass);
    cube(mesh, (-0.75, G + 0.6, 0.0), (0.12, 0.12, 0.3), DARK);
    for x in [-1.6f32, -5.2] {
        for z in [1.15f32, -1.15] {
            let c = p3((x, G + 0.5, z));
            for (pc, m) in wheel(c, 0.5, 0.35, 0.0) {
                mesh.add(&pc, m, n);
            }
        }
    }
    // dyszel: od zaczepu holownika do osi koła przedniego
    let a = p3((-0.7, G + 0.6, 0.0));
    let b = p3((NOSE_AXLE.0 - 0.45, NOSE_AXLE.1, 0.0));
    mesh.add(&Piece::tube(a, b, 0.06, 8), DARK, n);
    for z in [0.25f32, -0.25] {
        mesh.add(&Piece::tube(b, p3((NOSE_AXLE.0, NOSE_AXLE.1, z)), 0.04, 6), DARK, n);
    }
}

pub fn add(mesh: &mut MeshBuilder) {
    tug(mesh);
    let part = Part::Gear.id();
    let mut put = |p: &Piece, m: Mat, l: u32, r: u32| {
        mesh.add(p, m, part | node::bits(l));
        mesh.add(&p.mirrored_z(), m, part | node::bits(r));
    };
    // --- główne: goleń skośna (oś obrotu w skrzydle, koła na zewnątrz), amortyzator, nożyce, zastrzał
    let piv = p3(MAIN_PIVOT);
    let axle = p3(MAIN_AXLE);
    let along = (axle - piv).normalize();
    let mid = piv + (axle - piv) * 0.55;
    let mut main: Vec<(Piece, Mat)> = vec![
        (Piece::tube(piv + Vec3::Y * 0.1, mid, 0.13, 20), STRUT),
        // oś obrotu golenia (poprzeczka w skrzydle)
        (Piece::tube(piv - Vec3::X * 0.5, piv + Vec3::X * 0.5, 0.09, 14), STRUT),
        // zastrzał boczny do kadłuba i nożyce przed amortyzatorem
        (Piece::tube(piv + (axle - piv) * 0.4, pt(17.84, 2.55, 1.95), 0.06, 12), STRUT),
        (Piece::tube(mid + Vec3::new(-0.16, 0.05, 0.0), axle + Vec3::new(-0.16, 0.35, 0.0), 0.03, 8), STRUT),
    ];
    // tłoczysko (głęboko w cylindrze – przy wysuniętym amortyzatorze nie powstaje szpara), oś i koła
    let mut low: Vec<(Piece, Mat)> = vec![
        (Piece::tube(mid - along * 0.6, axle + along * 0.05, 0.085, 18), CHROME),
        (Piece::tube(axle - Vec3::Z * 0.55, axle + Vec3::Z * 0.55, 0.075, 14), STRUT),
    ];
    for s in [-1.0f32, 1.0] {
        low.extend(wheel(axle + Vec3::Z * 0.465 * s, MAIN_R, 0.42, s));
    }
    for (p, m) in &low {
        put(p, *m, N_MAIN_LOW, N_MAIN_LOW + 1);
    }
    // osłona na goleni (zamyka wnękę od strony skrzydła po schowaniu)
    let side = Vec3::new(0.0, along.z, -along.y).normalize() * 0.17;
    main.push((Piece::grid(&[-0.45, 0.45], &[0.05, 0.62], |u, v| piv + (axle - piv) * v + Vec3::X * u + side, None), PAINT));
    for (p, m) in &main {
        put(p, *m, N_MAIN, N_MAIN + 1);
    }
    // wnęki kół głównych w owiewce: ciemne zagłębienia pod kadłubem
    let well = Piece::grid(&[17.2, 18.5], &[0.6, 1.75], |x, z| pt(x, 1.746, z), None);
    mesh.add(&well, DARK, part);
    mesh.add(&well.mirrored_z(), DARK, part);

    // --- przednie: goleń z amortyzatorem, dwa koła na skręcanej osi, światła kołowania na goleni
    let np = pt(NOSE_PIVOT.0, NOSE_PIVOT.1, 0.0);
    let na = pt(NOSE_AXLE.0, NOSE_AXLE.1, 0.0);
    let nm = np + (na - np) * 0.5;
    let leg = [
        (Piece::tube(np, nm, 0.1, 18), STRUT),
        (Piece::tube(np - Vec3::Z * 0.35, np + Vec3::Z * 0.35, 0.07, 12), STRUT),
        // zastrzał do przodu
        (Piece::tube(np + (na - np) * 0.35, pt(NOSE_PIVOT.0 - 1.1, NOSE_PIVOT.1 + 0.1, 0.0), 0.045, 10), STRUT),
    ];
    for (p, m) in &leg {
        mesh.add(p, *m, part | node::bits(N_NOSE));
    }
    let mut steer: Vec<(Piece, Mat)> = vec![(Piece::tube(nm - (na - np).normalize() * 0.45, na, 0.07, 16), CHROME), (Piece::tube(na - Vec3::Z * 0.34, na + Vec3::Z * 0.34, 0.05, 12), STRUT)];
    for s in [-1.0f32, 1.0] {
        steer.extend(wheel(na + Vec3::Z * 0.27 * s, NOSE_R, 0.23, s));
    }
    for (p, m) in &steer {
        mesh.add(p, *m, part | node::bits(N_STEER));
    }
    // drzwi wnęki przedniej: dwie podłużne klapy pod kadłubem
    let (x0, x1, hw) = NOSE_BAY;
    let bottom = |x: f32| fus_row(x)[1];
    let bay = Piece::grid(&crate::geom::lin(x0, x1, 8), &[0.0, 1.0], |x, v| pt(x, bottom(x) + 0.004, hw * v), None);
    mesh.add(&Piece::grid(&crate::geom::lin(x0, x1, 8), &[-1.0, 1.0], |x, v| pt(x, bottom(x) + 0.002, hw * 1.04 * v), None), DARK, part);
    mesh.add(&bay, PAINT, part | node::bits(N_NOSE_DOOR));
    mesh.add(&bay.mirrored_z(), PAINT, part | node::bits(N_NOSE_DOOR + 1));
}

/// Punkt na goleni przedniej (do świateł kołowania): `k` – ułamek od osi obrotu do osi kół.
pub fn nose_leg_point(k: f32) -> Vec3 {
    let np = pt(NOSE_PIVOT.0, NOSE_PIVOT.1, 0.0);
    let na = pt(NOSE_AXLE.0, NOSE_AXLE.1, 0.0);
    np + (na - np) * k
}

pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    let up = st.gear_up.clamp(0.0, 1.0);
    let mirror = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
    // główne: obrót do środka wokół osi wzdłuż kadłuba (100°)
    let piv = p3(MAIN_PIVOT);
    let m = hinge(piv, piv + Vec3::X, up * 100f32.to_radians());
    out[N_MAIN as usize] = world * m;
    out[(N_MAIN + 1) as usize] = world * mirror * m * mirror;
    // ugięcie amortyzatora: tłoczysko z kołami wsuwa się w cylinder wzdłuż goleni (o `stroke` w pionie)
    let along = (p3(MAIN_AXLE) - piv).normalize();
    let push = |s: f32| Mat4::from_translation(-along * (s / along.y.abs().max(0.3)) * (1.0 - up));
    let low = m * push(st.stroke);
    out[N_MAIN_LOW as usize] = world * low;
    out[(N_MAIN_LOW + 1) as usize] = world * mirror * low * mirror;
    // przednie: obrót do przodu (95°), koła skręcane wokół osi goleni (na ziemi, do ±75°)
    let np = pt(NOSE_PIVOT.0, NOSE_PIVOT.1, 0.0);
    let leg = hinge(np, np + Vec3::Z, -up * 95f32.to_radians());
    out[N_NOSE as usize] = world * leg;
    let na = pt(NOSE_AXLE.0, NOSE_AXLE.1, 0.0);
    let steer = hinge(na, np, st.steer.clamp(-1.0, 1.0) * 75f32.to_radians() * (1.0 - up));
    let dir = (np - na).normalize();
    let push = Mat4::from_translation(dir * (st.stroke_nose / dir.y.abs().max(0.3)) * (1.0 - up));
    out[N_STEER as usize] = world * leg * push * steer;
    // drzwi wnęki przedniej: otwarte, gdy goleń przechodzi (w obu położeniach krańcowych zamknięte)
    let open = (up * PI).sin().max(0.0).powf(0.4);
    let (x0, _, hw) = NOSE_BAY;
    let h = pt(x0, fus_row(x0)[1], hw);
    let d = hinge(h, h + Vec3::X, -open * 85f32.to_radians());
    out[N_NOSE_DOOR as usize] = world * d;
    // holownik: podpięty jedzie z samolotem, po odczepieniu odjeżdża do przodu i w bok
    out[N_TUG as usize] = if st.tug < 0.5 {
        Mat4::ZERO
    } else {
        let k = (st.tug - 1.0).max(0.0);
        world * Mat4::from_translation(Vec3::new(-35.0 * k, 0.0, 12.0 * k * k))
    };
    out[(N_NOSE_DOOR + 1) as usize] = world * mirror * d * mirror;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(up: f32) -> PlaneState {
        PlaneState { gear_up: up, ..Default::default() }
    }

    #[test]
    fn gear_on_ground_and_tucked_away() {
        let mut out = [Mat4::IDENTITY; node::COUNT];
        pose(&mut out, Mat4::IDENTITY, &st(1.0));
        // schowane koło główne leży w owiewce pod kadłubem (|z| < 1,8 m, nad spodem owiewki)
        let a = out[N_MAIN as usize].transform_point3(p3(MAIN_AXLE));
        assert!(a.z.abs() < 1.4 && a.y > pt(0.0, 2.3, 0.0).y, "{a}");
        // schowane koło przednie w nosie przed wnęką
        let n = out[N_NOSE as usize].transform_point3(pt(NOSE_AXLE.0, NOSE_AXLE.1, 0.0));
        assert!(n.x < pt(4.0, 0.0, 0.0).x && n.y > pt(0.0, 2.4, 0.0).y, "{n}");
        // wypuszczone – drzwi wnęki zamknięte
        pose(&mut out, Mat4::IDENTITY, &st(0.0));
        assert!(out[N_NOSE_DOOR as usize].abs_diff_eq(Mat4::IDENTITY, 1e-5));
    }
}
