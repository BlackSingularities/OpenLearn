//! Wnętrze kadłuba A350-1000 (widoczne w przekroju): podłoga kabiny, fotele czterech klas (pierwsza 1-1-1,
//! biznes 1-2-1 w jodełkę, premium 2-4-2, ekonomiczna 3-3-3 – zob. `layout`), schowki, kuchnie i toalety
//! przy drzwiach, odpoczynek załogi, kanał klimatyzacji, przedział awioniki, zbiorniki wody, ładownie
//! z kontenerami LD3, centropłat, wnęka podwozia z belką kilową, grodzie i gródź ogniowa APU, wręgi i podłużnice.

use glam::Vec3;

mod detail;
pub mod layout;

pub use detail::row_k;

use super::a350::{fus_pt, fus_sec, node, Part};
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

/// Kontener LD3: podstawa 1,56 m, góra 2,01 m (skos ku burcie), wysokość 1,63 m, głębokość 1,53 m.
fn container(m: &mut MeshBuilder, x: f32, side: f32, part: u32) {
    let y0 = HOLD_FLOOR + 0.02;
    let z_in = side * 0.05;
    let prof = [(0.0f32, 0.0f32), (1.56, 0.0), (2.0, 0.65), (2.0, 1.63), (0.0, 1.63)];
    let ring = |xx: f32| -> Vec<Vec3> { prof.iter().map(|&(dz, dy)| Vec3::new(xx, y0 + dy, z_in + side * dz * 0.78)).collect() };
    let shell = Piece::loft(&[ring(x), ring(x + 1.53)], true);
    m.add(&shell, Mat::new(0xb9c0c8, 0.45), part | F_CARGO);
}

/// Jak daleko punkt jest od osi przekroju kadłuba w x (1 – na poszyciu, mniej – w środku).
fn skin_s(x: f32, y: f32, z: f32) -> f32 {
    let (yc, h, w) = fus_sec(x);
    ((y - yc) / h).abs().powf(2.2) + (z / w).abs().powf(2.2)
}

/// Wnętrze nigdzie nie wychodzi przez poszycie: punkt za poszyciem dociągnięty do jego wewnętrznej strony
/// (np. pasy podłogi i krawędź grodzi przy zwężeniu ogona).
fn keep_inside(m: &mut MeshBuilder, from: usize) {
    const LIM: f32 = 0.985;
    for v in &mut m.verts[from..] {
        let [x, y, z] = v.pos;
        let s = skin_s(x, y, z);
        if s > LIM {
            let (yc, _, _) = fus_sec(x);
            let k = (LIM / s).powf(1.0 / 2.2);
            v.pos = [x, yc + (y - yc) * k, z * k];
        }
    }
}

pub fn build(m: &mut MeshBuilder) {
    let from = m.verts.len();
    build_parts(m);
    keep_inside(m, from);
}

fn build_parts(m: &mut MeshBuilder) {
    let p = Part::Fuselage.id();
    let floor_m = Mat::new(0x6b7078, 0.2);
    let carpet = Mat::new(0x3b4a63, 0.1);
    let bins = Mat::new(0xe8eaed, 0.35);
    let dark = Mat::new(0x4b525b, 0.35);
    let wingbox = Mat::new(0x6b7a6b, 0.35);
    let frame = Mat::new(0x7fa8a3, 0.35);
    let stringer = Mat::new(0xb59a52, 0.35);

    // podłoga kabiny (pasy co 0,5 m – idzie za zwężeniem kadłuba)
    for x in lin(-30.3, 23.8, 108) {
        let hw = half_w(x, FLOOR) - 0.08;
        bx(m, Vec3::new(x, FLOOR - 0.05, 0.0), Vec3::new(0.26, 0.05, hw), floor_m, p);
        bx(m, Vec3::new(x, FLOOR + 0.002, 0.0), Vec3::new(0.26, 0.002, (hw - 0.05).max(0.1)), carpet, p);
    }
    // schowki nad fotelami: po bokach i pośrodku
    for x in lin(-26.0, 22.0, 64) {
        let y = FLOOR + 1.85;
        let hw = half_w(x, y);
        for s in [-1.0f32, 1.0] {
            let z = s * (hw - 0.4);
            if layout::bin_free(x, z) {
                bx(m, Vec3::new(x, y, z), Vec3::new(0.38, 0.18, 0.28), bins, p);
            }
        }
        if layout::centre_bins(x) && layout::bin_free(x, 0.0) {
            bx(m, Vec3::new(x, y + 0.08, 0.0), Vec3::new(0.38, 0.16, 0.5), bins, p);
        }
    }
    // kuchnie, toalety, fotele, panele, instalacje, odpoczynek załóg, awionika
    detail::build(m, p);
    // ładownie: podłoga i kontenery LD3 (po dwa obok siebie)
    for (x0, x1) in [(-21.6f32, -9.8f32), (3.8, 14.0)] {
        bx(m, Vec3::new((x0 + x1) / 2.0, HOLD_FLOOR - 0.03, 0.0), Vec3::new((x1 - x0) / 2.0, 0.03, half_w((x0 + x1) / 2.0, HOLD_FLOOR) - 0.05), floor_m, p);
    }
    for x in FWD_SLOTS.iter().chain(AFT_SLOTS.iter()) {
        for s in [-1.0f32, 1.0] {
            container(m, *x, s, p);
        }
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
    // maski tlenowe nad fotelami (wypadają przy dekompresji) – rzędy nad skrzydłem: tylny przedział biznes i premium
    let mp = p | (node::MASKS << 16);
    for r in layout::rows().iter().filter(|r| r.x > -11.0 && r.x < 2.0) {
        for z in r.zs.iter().map(|z| z * detail::row_k(r.x)) {
            bx(m, Vec3::new(r.x + 0.1, FLOOR + 1.62, z), Vec3::new(0.05, 0.035, 0.05), Mat::new(0xf2c94c, 0.4), mp);
        }
    }
}


#[cfg(test)]
mod tests {
    /// Nic z wnętrza kabiny nie przebija poszycia kadłuba (wcześniej panele nad fotelami, podłoga i gródź
    /// wystawały na zewnątrz).
    #[test]
    fn interior_inside_skin() {
        let mut m = crate::geom::MeshBuilder::default();
        super::build(&mut m);
        let worst = m.verts.iter().map(|v| super::skin_s(v.pos[0], v.pos[1], v.pos[2])).fold(0.0f32, f32::max);
        assert!(worst <= 0.99, "wnętrze wychodzi przez poszycie: {worst}");
    }
}
