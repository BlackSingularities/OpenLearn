//! Koła podwozia A320 rysowane od zera według zdjęć: główne 46×17R20 z pakietem tarcz hamulca z węgla, przednie
//! 30×8.8R15 z białą felgą. Obręcz jest skręcona z dwóch połówek śrubami, opona ma rowki wokół bieżnika
//! (odprowadzają wodę) i na postoju jest lekko spłaszczona przy ziemi.

use std::f32::consts::TAU;

use glam::{Mat4, Vec3};

use crate::geom::{lin, Finish, Mat, MeshBuilder, Piece};

const TYRE: Mat = Mat::new(0x262628, 0.16).finish(Finish::Rubber);
const RIM: Mat = Mat::new(0xb9bcbf, 0.5);
const RIM_W: Mat = Mat::new(0xe6e8ea, 0.5);
const CAP: Mat = Mat::metal(0xa9adb2, 0.6);
const BOLT: Mat = Mat::metal(0x6d7278, 0.6);
const HOLE: Mat = Mat::new(0x17181a, 0.05);
const CARBON: Mat = Mat::new(0x2b2b2e, 0.28);
const ROTOR: Mat = Mat::new(0x47474b, 0.35);
const STEEL: Mat = Mat::metal(0x7c8086, 0.5);

/// Wymiary koła (m): promień swobodny opony, pół szerokości, promień osadzenia opony na feldze, rowki bieżnika
/// (odległość od środka), promień do ziemi na postoju.
pub struct Size {
    r: f32,
    hw: f32,
    seat: f32,
    grooves: &'static [f32],
    pub load: f32,
}

pub const MAIN: Size = Size { r: 0.575, hw: 0.212, seat: 0.254, grooves: &[-0.110, -0.037, 0.037, 0.110], load: 0.567 };
pub const NOSE: Size = Size { r: 0.372, hw: 0.110, seat: 0.190, grooves: &[-0.038, 0.038], load: 0.366 };

/// Przekrój opony: (wzdłuż osi, promień) od jednej stopki przez bieżnik do drugiej.
fn tyre(s: &Size) -> Vec<(f32, f32)> {
    let (r, hw, seat) = (s.r, s.hw, s.seat);
    let h = r - seat;
    let crown = |z: f32| r - 0.10 * h * (z / hw).powi(2) * 2.0;
    // bok: stopka, wybrzuszenie, bark
    let side: Vec<(f32, f32)> = [(0.76, 0.02), (0.84, 0.07), (0.92, 0.18), (0.98, 0.33), (1.0, 0.47), (0.985, 0.60), (0.94, 0.72), (0.875, 0.81), (0.80, 0.865)]
        .iter()
        .map(|&(a, b)| (a * hw, seat + b * h))
        .collect();
    let edge = 0.72 * hw;
    let mut mid = vec![(-edge, crown(edge))];
    let (w, d) = (0.0080f32, 0.013f32);
    for &g in s.grooves {
        let c = crown(g);
        mid.extend([(g - w - 0.002, c), (g - w, c - 0.003), (g - w * 0.8, c - d), (g + w * 0.8, c - d), (g + w, c - 0.003), (g + w + 0.002, c)]);
    }
    mid.push((edge, crown(edge)));
    // szczyt bieżnika między rowkami
    mid.push((0.0, r));
    mid.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut v: Vec<(f32, f32)> = side.iter().map(|&(z, q)| (-z, q)).collect();
    v.extend(mid);
    v.extend(side.iter().rev());
    v
}

/// Punkt w układzie koła: oś wzdłuż z, `out` – strona zewnętrzna (+1 albo −1).
fn axis(p: &Piece, c: Vec3, out: f32) -> Piece {
    let q = p.transformed(|q| c + Vec3::new(q.z, q.y, q.x * out));
    if out > 0.0 { q.flipped() } else { q }
}

/// Opona, obręcz i osprzęt koła o środku `c` (na postoju); `out` – strona zewnętrzna. `m` przenosi części
/// z położenia postoju do układu węzła.
pub fn add(mesh: &mut MeshBuilder, s: &Size, c: Vec3, out: f32, main: bool, part: u32) {
    // opona: przy ziemi spłaszczona ciężarem samolotu
    let mut t = axis(&Piece::revolve(&tyre(s), 112, Vec3::ZERO), c, out);
    for p in &mut t.pos {
        let floor = c.y - s.load;
        if p.y < floor {
            p.y = floor;
        }
    }
    mesh.add(&t, TYRE, part);
    let (hw, seat) = (s.hw, s.seat);
    let ring = |mesh: &mut MeshBuilder, prof: &[(f32, f32)], m: Mat| {
        // osobne kawałki między załamaniami: ostre krawędzie felgi
        for w in prof.windows(2) {
            mesh.add(&axis(&Piece::revolve(w, 72, Vec3::ZERO), c, out), m, part);
        }
    };
    let dots = |mesh: &mut MeshBuilder, n: usize, r: f32, z: f32, rad: f32, h: f32, seg: usize, turn: f32, m: Mat| {
        for k in 0..n {
            let a = (k as f32 + turn) / n as f32 * TAU;
            mesh.add(&Piece::cylinder(c + Vec3::new(r * a.cos(), r * a.sin(), z * out), Vec3::Z, rad, h, seg), m, part);
        }
    };
    let paint = if main { RIM } else { RIM_W };
    let f = 0.76 * hw;
    let lip = seat + 0.030 * seat / 0.254;
    // obrzeża obu połówek obręczy
    for k in [1.0f32, -1.0] {
        let flange = [(k * f, seat - 0.004), (k * f, lip), (k * (f + 0.007), lip + 0.003), (k * (f + 0.014), lip), (k * (f + 0.014), seat - 0.016), (k * (f - 0.010), seat - 0.022)];
        ring(mesh, &flange, paint);
    }
    if main {
        // połówka zewnętrzna: głęboka misa, tarcza z otworami wentylacyjnymi i pierścieniem śrub, piasta
        ring(mesh, &[(f - 0.010, seat - 0.022), (0.105, 0.222), (0.088, 0.212)], paint);
        ring(mesh, &[(0.088, 0.212), (0.070, 0.150), (0.078, 0.112)], paint);
        ring(mesh, &[(0.078, 0.112), (0.128, 0.094), (0.136, 0.086)], paint);
        // kołpak z osłoną wentylatora i czujnika prędkości koła
        ring(mesh, &[(0.136, 0.086), (0.150, 0.080), (0.158, 0.062), (0.160, 0.0)], CAP);
        dots(mesh, 6, 0.068, 0.158, 0.005, 0.008, 6, 0.0, BOLT);
        dots(mesh, 1, 0.0, 0.162, 0.024, 0.010, 20, 0.0, STEEL);
        dots(mesh, 9, 0.176, 0.0795, 0.0165, 0.004, 18, 0.5, HOLE);
        dots(mesh, 18, 0.200, 0.089, 0.0085, 0.020, 6, 0.0, BOLT);
        // zawór do pompowania
        mesh.add(&Piece::tube(c + Vec3::new(0.0, 0.150, 0.075 * out), c + Vec3::new(0.0, 0.158, 0.112 * out), 0.006, 8), CAP, part);
        // połówka wewnętrzna: bęben, w którym siedzi hamulec
        ring(mesh, &[(-f + 0.010, seat - 0.022), (-0.10, 0.234), (0.030, 0.230), (0.060, 0.205)], paint);
        // pakiet tarcz: na przemian nieruchome (stojany) i kręcące się z kołem (wirniki)
        for k in 0..9 {
            let z = -0.128 + k as f32 * 0.0185;
            let rotor = k % 2 == 1;
            let (r0, r1) = if rotor { (0.128, 0.222) } else { (0.112, 0.208) };
            let h = 0.0080;
            ring(mesh, &[(z - h, r0), (z - h, r1), (z + h, r1), (z + h, r0)], if rotor { ROTOR } else { CARBON });
        }
        // kliny, które pchają wirniki razem z kołem, i rura momentu na osi
        for k in 0..9 {
            let a = (k as f32 + 0.5) / 9.0 * TAU;
            let d = Vec3::new(a.cos(), a.sin(), 0.0);
            mesh.add(&Piece::tube(c + d * 0.225 + Vec3::Z * (-0.150 * out), c + d * 0.225 + Vec3::Z * (0.030 * out), 0.008, 8), STEEL, part);
        }
        ring(mesh, &[(-0.150, 0.108), (0.045, 0.108)], STEEL);
    } else {
        // koło przednie: biała misa z dziesięcioma śrubami i niską piastą
        ring(mesh, &[(f - 0.010, seat - 0.016), (0.044, 0.158), (0.030, 0.140)], paint);
        ring(mesh, &[(0.030, 0.140), (0.036, 0.072)], paint);
        ring(mesh, &[(0.036, 0.072), (0.074, 0.062), (0.079, 0.055), (0.080, 0.0)], paint);
        dots(mesh, 3, 0.046, 0.080, 0.0045, 0.006, 6, 0.0, BOLT);
        dots(mesh, 10, 0.120, 0.034, 0.0080, 0.022, 6, 0.0, BOLT);
        dots(mesh, 5, 0.146, 0.037, 0.0080, 0.005, 12, 0.3, HOLE);
        // strona wewnętrzna: gładka misa i piasta na osi
        ring(mesh, &[(-f + 0.010, seat - 0.016), (-0.030, 0.158), (-0.012, 0.140), (-0.020, 0.064), (-0.070, 0.056), (-0.070, 0.030)], paint);
        dots(mesh, 10, 0.120, -0.022, 0.0075, 0.018, 6, 0.0, BOLT);
        mesh.add(&Piece::tube(c + Vec3::new(0.0, 0.092, 0.032 * out), c + Vec3::new(0.0, 0.098, 0.062 * out), 0.005, 8), CAP, part);
    }
}

/// Gładki, błyszczący walec tłoczyska od `a` do `b` z pierścieniem zgarniacza przy końcu `a`.
pub fn piston(mesh: &mut MeshBuilder, a: Vec3, b: Vec3, r: f32, part: u32) {
    const CHROME: Mat = Mat::metal(0xe3e7ea, 0.92);
    mesh.add(&Piece::tube(a, b, r, 40), CHROME, part);
}

/// Siłownik z tłoczyskiem: cylinder przy `a` (długość `l`), tłoczysko przy `b` (długość `k`), węzły `n.0`, `n.1`.
pub fn jack(mesh: &mut MeshBuilder, a: Vec3, b: Vec3, l: f32, k: f32, r: f32, part: impl Fn(u32) -> u32, n: (u32, u32)) {
    let d = (b - a).normalize();
    let (cyl, rod) = (part(n.0), part(n.1));
    mesh.add(&Piece::tube(a, a + d * l, r, 24), STEEL, cyl);
    for t in lin(0.0, 1.0, 3) {
        mesh.add(&Piece::cylinder(a + d * (0.03 + (l - 0.06) * t), d, r * 1.18, 0.035, 24), CAP, cyl);
    }
    mesh.add(&Piece::sphere(a, r * 0.95, 12), BOLT, cyl);
    piston(mesh, b - d * k, b, r * 0.5, rod);
    mesh.add(&Piece::sphere(b, r * 0.85, 12), BOLT, rod);
    // przewody zasilania
    let side = d.any_orthonormal_vector();
    let q = |t: f32, h: f32| a + d * (l * t) + side * (r * h);
    mesh.add(&super::a320_apu::sweep(&[q(0.08, 0.9), q(0.08, 1.7), q(0.92, 1.7), q(0.92, 0.9)], r * 0.16), STEEL, cyl);
}

/// Przeniesienie odcinka a0–b0 (w modelu) na a–b: koniec `a` na miejsce, kierunek na b.
pub fn aim(a0: Vec3, b0: Vec3, a: Vec3, b: Vec3) -> Mat4 {
    let q = glam::Quat::from_rotation_arc((b0 - a0).normalize(), (b - a).normalize());
    Mat4::from_translation(a) * Mat4::from_quat(q) * Mat4::from_translation(-a0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheels_have_real_size() {
        for (s, d, w) in [(&MAIN, 1.17, 0.43), (&NOSE, 0.76, 0.224)] {
            assert!((s.r * 2.0 - d).abs() < 0.03 && (s.hw * 2.0 - w).abs() < 0.01);
            let mut m = MeshBuilder::default();
            add(&mut m, s, Vec3::ZERO, 1.0, d > 1.0, 0);
            let lo = m.verts.iter().fold(9f32, |a, v| a.min(v.pos[1]));
            assert!((lo + s.load).abs() < 1e-4, "spód opony {lo}");
            // ćwierć obrotu dalej opona jest okrągła
            let r = m.verts.iter().fold(0f32, |a, v| a.max(v.pos[0]));
            assert!((r - s.r).abs() < 0.004, "promień {r}");
        }
    }
}
