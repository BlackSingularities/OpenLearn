//! Wnętrze kadłuba A350-1000 (widoczne w przekroju): podłoga kabiny, fotele klasy biznes (1-2-1, jodełka)
//! i ekonomicznej (3-3-3), schowki, kuchnie i toalety przy drzwiach, odpoczynek załogi, kanał klimatyzacji,
//! przedział awioniki, zbiorniki wody, ładownie z kontenerami LD3, centropłat, wnęka podwozia z belką
//! kilową, grodzie i gródź ogniowa APU, wręgi i podłużnice.

use glam::{Mat4, Vec3};

use super::a350::{fus_pt, fus_sec, node, Part, PAX_DOORS};
use crate::geom::{lin, Mat, MeshBuilder, Piece, F_CARGO};

pub const FLOOR: f32 = -1.08;
/// Podłoga ładowni.
pub const HOLD_FLOOR: f32 = -3.05;
/// Kontenery LD3: ładownia przednia i tylna (x początku kolejnych stanowisk).
pub const FWD_SLOTS: [f32; 7] = [-21.2, -19.6, -18.0, -16.4, -14.8, -13.2, -11.6];
pub const AFT_SLOTS: [f32; 6] = [4.2, 5.8, 7.4, 9.0, 10.6, 12.2];
/// Wysunięte drzwi ładowni (prawa burta): środki.
pub const CARGO_DOORS: [f32; 2] = [-17.2, 8.2];

/// Połowa szerokości wnętrza kadłuba na wysokości `y` w miejscu `x`.
pub fn half_w(x: f32, y: f32) -> f32 {
    let (yc, h, w) = fus_sec(x);
    let k = ((y - yc) / h).abs().min(1.0);
    w * (1.0 - k.powf(2.2)).max(0.0).powf(1.0 / 2.2)
}

fn bx(m: &mut MeshBuilder, c: Vec3, half: Vec3, mat: Mat, part: u32) {
    m.add_all(&Piece::cuboid(c, half), mat, part);
}

/// Prostopadłościan obrócony wokół osi pionowej o kąt `a`.
fn bx_rot(m: &mut MeshBuilder, c: Vec3, half: Vec3, a: f32, mat: Mat, part: u32) {
    let r = Mat4::from_translation(c) * Mat4::from_rotation_y(a);
    for pc in Piece::cuboid(Vec3::ZERO, half) {
        m.add(&pc.transformed(|p| r.transform_point3(p)), mat, part);
    }
}

/// Kontener LD3: podstawa 1,56 m, góra 2,01 m (skos ku burcie), wysokość 1,63 m, głębokość 1,53 m.
fn container(m: &mut MeshBuilder, x: f32, side: f32, part: u32) {
    let y0 = HOLD_FLOOR + 0.02;
    let z_in = side * 0.05;
    let prof = [(0.0f32, 0.0f32), (1.56, 0.0), (2.0, 0.65), (2.0, 1.63), (0.0, 1.63)];
    let ring = |xx: f32| -> Vec<Vec3> { prof.iter().map(|&(dz, dy)| Vec3::new(xx, y0 + dy, z_in + side * dz * 0.78)).collect() };
    let shell = Piece::loft(&[ring(x), ring(x + 1.53)], true);
    m.add(&shell, Mat::new(0xb9c0c8, 0.45), part | F_CARGO);
}

pub fn build(m: &mut MeshBuilder) {
    let p = Part::Fuselage.id();
    let floor_m = Mat::new(0x6b7078, 0.2);
    let carpet = Mat::new(0x3b4a63, 0.1);
    let seat_b = Mat::new(0x2f3e57, 0.3);
    let shell_b = Mat::new(0xd9dde2, 0.4);
    let seat_e = Mat::new(0x31527a, 0.25);
    let bins = Mat::new(0xe8eaed, 0.35);
    let galley = Mat::new(0xc9cdd3, 0.45);
    let dark = Mat::new(0x4b525b, 0.35);
    let wingbox = Mat::new(0x6b7a6b, 0.35);
    let duct = Mat::new(0xc3ced6, 0.4);
    let frame = Mat::new(0x7fa8a3, 0.35);
    let stringer = Mat::new(0xb59a52, 0.35);

    // podłoga kabiny (pasy co 0,5 m – idzie za zwężeniem kadłuba)
    for x in lin(-30.3, 23.8, 108) {
        let hw = half_w(x, FLOOR) - 0.08;
        bx(m, Vec3::new(x, FLOOR - 0.05, 0.0), Vec3::new(0.26, 0.05, hw), floor_m, p);
        bx(m, Vec3::new(x, FLOOR + 0.002, 0.0), Vec3::new(0.26, 0.002, (hw - 0.05).max(0.1)), carpet, p);
    }
    // klasa biznes: 1-2-1 skośnie (jodełka), rzędy co ok. 2 m
    let mut x = -25.2;
    while x < -16.6 {
        for (z, a) in [(2.0f32, 0.5f32), (0.5, -0.5), (-0.5, 0.5), (-2.0, -0.5)] {
            bx_rot(m, Vec3::new(x, FLOOR + 0.55, z), Vec3::new(0.65, 0.55, 0.36), a, shell_b, p);
            bx_rot(m, Vec3::new(x - 0.05, FLOOR + 0.45, z), Vec3::new(0.5, 0.08, 0.27), a, seat_b, p);
        }
        x += 2.05;
    }
    // klasa ekonomiczna: 3-3-3, rzędy co 0,81 m (bez stref przy drzwiach)
    let zs = [-2.05f32, -1.57, -1.09, -0.48, 0.0, 0.48, 1.09, 1.57, 2.05];
    let mut x = -14.4;
    while x < 21.5 {
        let near_door = PAX_DOORS.iter().any(|d| (x - d).abs() < 1.5);
        if !near_door {
            for z in zs {
                if z.abs() > half_w(x, FLOOR + 0.6) - 0.3 {
                    continue;
                }
                bx(m, Vec3::new(x, FLOOR + 0.42, z), Vec3::new(0.24, 0.06, 0.22), seat_e, p);
                bx(m, Vec3::new(x + 0.22, FLOOR + 0.78, z), Vec3::new(0.05, 0.36, 0.22), seat_e, p);
            }
        }
        x += 0.81;
    }
    // schowki nad fotelami: po bokach i pośrodku
    for x in lin(-26.0, 22.0, 64) {
        let y = FLOOR + 1.85;
        let hw = half_w(x, y);
        for s in [-1.0f32, 1.0] {
            bx(m, Vec3::new(x, y, s * (hw - 0.4)), Vec3::new(0.38, 0.18, 0.28), bins, p);
        }
        if x > -14.0 {
            bx(m, Vec3::new(x, y + 0.08, 0.0), Vec3::new(0.38, 0.16, 0.5), bins, p);
        }
    }
    // kuchnie i toalety przy drzwiach
    for (i, d) in PAX_DOORS.iter().enumerate() {
        let gx = if i == 0 { d + 1.1 } else { d - 1.1 };
        for s in [-1.0f32, 1.0] {
            bx(m, Vec3::new(gx, FLOOR + 1.0, s * 1.1), Vec3::new(0.45, 1.0, 0.7), galley, p);
        }
    }
    // odpoczynek załogi: pilotów (za kokpitem) i personelu (nad tylną kabiną)
    bx(m, Vec3::new(-28.8, 1.95, 0.0), Vec3::new(1.0, 0.32, 1.0), Mat::new(0x9aa3ad, 0.3), p);
    bx(m, Vec3::new(18.8, 1.85, 0.0), Vec3::new(2.3, 0.3, 1.1), Mat::new(0x9aa3ad, 0.3), p);
    // kanał klimatyzacji nad sufitem
    m.add(&Piece::tube(Vec3::new(-27.0, 2.18, 0.3), Vec3::new(22.0, 2.18, 0.3), 0.2, 16), duct, p);
    // przedział awioniki pod kokpitem: regały z komputerami
    for z in [-0.75f32, 0.75] {
        bx(m, Vec3::new(-28.6, -2.15, z), Vec3::new(0.9, 0.65, 0.3), dark, p);
        for k in 0..4 {
            bx(m, Vec3::new(-28.6, -2.6 + k as f32 * 0.3, z - z.signum() * 0.31), Vec3::new(0.85, 0.01, 0.02), Mat::new(0x9ca3af, 0.4), p);
        }
    }
    // zbiorniki wody pitnej pod podłogą
    for z in [-0.55f32, 0.55] {
        m.add(&Piece::cylinder(Vec3::new(-25.3, -2.2, z), Vec3::X, 0.38, 1.3, 20), Mat::new(0xdde3ea, 0.4), p);
    }
    // ładownie: podłoga i kontenery LD3 (po dwa obok siebie)
    for (x0, x1) in [(-21.6f32, -9.8f32), (3.8, 14.0)] {
        bx(m, Vec3::new((x0 + x1) / 2.0, HOLD_FLOOR - 0.03, 0.0), Vec3::new((x1 - x0) / 2.0, 0.03, half_w((x0 + x1) / 2.0, HOLD_FLOOR) - 0.05), floor_m, p);
    }
    for x in FWD_SLOTS.iter().chain(AFT_SLOTS.iter()) {
        for s in [-1.0f32, 1.0] {
            container(m, *x, s, p);
        }
    }
    // bagaż luzem i zbiorniki ścieków
    for z in [-0.5f32, 0.5] {
        m.add(&Piece::cylinder(Vec3::new(20.0, -2.0, z), Vec3::X, 0.4, 1.2, 18), Mat::new(0x9ca3af, 0.4), p);
    }
    // centropłat (zbiornik centralny) i wnęka podwozia z belką kilową
    bx(m, Vec3::new(-4.3, -2.1, 0.0), Vec3::new(2.4, 0.85, 2.6), wingbox, p);
    bx(m, Vec3::new(1.4, -1.4, 0.0), Vec3::new(2.6, 0.03, 2.2), dark, p);
    bx(m, Vec3::new(1.4, -3.45, 0.0), Vec3::new(2.6, 0.12, 0.14), Mat::new(0xbe7a9a, 0.4), p);
    // gródź ciśnieniowa tylna – kopuła wypukła ku ogonowi
    {
        let (r, apex) = (3.2f32, 24.6f32);
        let c = Vec3::new(apex - r, fus_sec(23.0).0, 0.0);
        let ts = lin(0.0, 1.0, 14);
        let ps = lin(0.0, std::f32::consts::TAU, 48);
        let tmax = (half_w(23.0, c.y) / r).min(0.99).asin();
        m.add(&Piece::grid(&ts, &ps, |t, ph| {
            let a = t * tmax;
            c + Vec3::new(r * a.cos(), r * a.sin() * ph.cos(), r * a.sin() * ph.sin())
        }, None), Mat::new(0xd8b4c8, 0.35), p);
    }
    // gródź ogniowa APU
    {
        let x = 33.2;
        let (yc, _, _) = fus_sec(x);
        let ths = lin(-std::f32::consts::PI, std::f32::consts::PI, 48);
        m.add(&Piece::grid(&lin(0.0, 1.0, 4), &ths, |u, th| {
            let rim = fus_pt(x, th, -0.03);
            Vec3::new(x, yc + (rim.y - yc) * u, rim.z * u)
        }, None), Mat::new(0xa6adb5, 0.6), p);
    }
    // wręgi co 0,635 m i podłużnice (szkielet kadłuba widoczny w przekroju)
    let ths = lin(-std::f32::consts::PI, std::f32::consts::PI, 64);
    let mut x = -29.8;
    while x < 23.0 {
        let ring = |xx: f32, off: f32| -> Vec<Vec3> { ths.iter().map(|&t| fus_pt(xx, t, off)).collect() };
        let rows = vec![ring(x - 0.025, -0.015), ring(x - 0.025, -0.13), ring(x + 0.025, -0.13), ring(x + 0.025, -0.015)];
        m.add(&Piece::loft(&rows, false), frame, p);
        x += 0.635;
    }
    for k in 0..36 {
        let t = -std::f32::consts::PI + (k as f32 + 0.5) / 36.0 * std::f32::consts::TAU;
        // w pasie okien podłużnic nie ma (są ramy okien)
        if (t.abs() - std::f32::consts::FRAC_PI_2).abs() < 0.18 {
            continue;
        }
        let xs = lin(-29.8, 23.0, 60);
        m.add(&Piece::grid(&xs, &[t - 0.012, t + 0.012], |xx, tt| fus_pt(xx, tt, -0.05), None), stringer, p);
    }
    // maski tlenowe nad fotelami (wypadają przy dekompresji) – rzędy nad skrzydłem
    let mp = p | (node::MASKS << 16);
    let mut x = -8.5;
    while x < -2.0 {
        for z in zs {
            bx(m, Vec3::new(x + 0.1, FLOOR + 1.62, z), Vec3::new(0.05, 0.035, 0.05), Mat::new(0xf2c94c, 0.4), mp);
        }
        x += 0.81;
    }
}
