//! Lotniskowa cysterna paliwowa (tankowiec) pod prawym skrzydłem: kabina nad przednią osią, rama, eliptyczny
//! zbiornik z wypukłymi dnami, opaskami, pasem, tablicami ostrzegawczymi, włazami i pomostem, tylna szafa z bębnem
//! węża i licznikami, przednie koła pojedyncze, tylny tandem z kołami podwójnymi, osłony boczne i podnoszona
//! nożycowo platforma, z której wąż sięga do złącza pod skrzydłem. Przód – ku −x.

use glam::Vec3;

use super::{DARK, STEEL, TYRE};
use crate::geom::{lin, Mat, MeshBuilder, Piece};

const RED: Mat = Mat::new(0xb8241c, 0.55);
const TANK: Mat = Mat::new(0xe6e9ec, 0.45);
const ALU: Mat = Mat::metal(0xc4cbd2, 0.55);
const RUBBER: Mat = Mat::new(0x15171a, 0.1);
const YEL: Mat = Mat::new(0xf1c40f, 0.4);
const GLASS: Mat = Mat::glass(0x1d2a39);

/// Pierścień zaokrąglonego prostokąta w płaszczyźnie (y, z) w miejscu x.
fn rr(x: f32, yb: f32, yt: f32, hz: f32, zc: f32, r: f32) -> Vec<Vec3> {
    let mut out = Vec::new();
    let corners = [(hz - r, yt - r, 0.0f32), (-(hz - r), yt - r, 90.0), (-(hz - r), yb + r, 180.0), (hz - r, yb + r, 270.0)];
    for (cz, cy, a0) in corners {
        for k in 0..=4 {
            let a = (a0 + k as f32 * 22.5).to_radians();
            out.push(Vec3::new(x, cy + r * a.sin(), zc + cz + r * a.cos()));
        }
    }
    out
}

/// Pierścień elipsy (półosie `hy`, `hz`) w miejscu x.
fn ell(x: f32, yc: f32, zc: f32, hy: f32, hz: f32, n: usize) -> Vec<Vec3> {
    (0..n).map(|k| {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        Vec3::new(x, yc + hy * a.cos(), zc + hz * a.sin())
    }).collect()
}

/// Cysterna: `g` – wysokość płyty, `zc` – środek pojazdu w z, `tp` – numer części z węzłem cysterny.
pub fn build(m: &mut MeshBuilder, tp: u32, g: f32, zc: f32) {
    let bx = |m: &mut MeshBuilder, c: Vec3, size: Vec3, mat: Mat| m.add_all(&Piece::cuboid(c, size / 2.0), mat, tp);
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, g + y, zc + z);

    // ---- rama: dwie podłużnice z poprzeczkami
    for s in [-1.0f32, 1.0] {
        bx(m, p(-1.4, 0.92, s * 0.48), Vec3::new(11.4, 0.26, 0.1), DARK);
    }
    for x in lin(-6.8, 4.0, 7) {
        bx(m, p(x, 0.92, 0.0), Vec3::new(0.1, 0.18, 0.9), DARK);
    }

    // ---- kabina nad przednią osią (zaokrąglona bryła) z szybą, oknami, drzwiami i stopniami
    let cab = Piece::loft(&[rr(-7.63, g + 1.02, g + 2.86, 1.16, zc, 0.24), rr(-7.55, g + 0.96, g + 2.96, 1.23, zc, 0.22), rr(-5.45, g + 0.96, g + 3.0, 1.25, zc, 0.2)], true);
    m.add(&cab, RED, tp);
    // dach: lekko wypukła pokrywa i kogut
    bx(m, p(-6.5, 3.03, 0.0), Vec3::new(1.9, 0.06, 2.2), RED);
    m.add(&Piece::cylinder(p(-6.0, 3.1, 0.0), Vec3::Y, 0.11, 0.08, 14), DARK, tp);
    m.add(&Piece::sphere(p(-6.0, 3.2, 0.0), 0.1, 8), Mat::emit(0xffa020), tp);
    // szyba czołowa w gumowej ramce, wycieraczki, osłona przeciwsłoneczna
    bx(m, p(-7.638, 2.38, 0.0), Vec3::new(0.012, 0.86, 2.08), RUBBER);
    bx(m, p(-7.648, 2.38, 0.0), Vec3::new(0.012, 0.76, 1.98), GLASS);
    for z in [-0.45f32, 0.45] {
        m.add(&Piece::tube(p(-7.66, 2.02, z - 0.05), p(-7.66, 2.55, z + 0.12), 0.012, 6), RUBBER, tp);
    }
    bx(m, p(-7.68, 2.86, 0.0), Vec3::new(0.12, 0.05, 2.2), DARK);
    // kratka chłodnicy z listwami, światła, kierunkowskazy i zderzak
    bx(m, p(-7.64, 1.55, 0.0), Vec3::new(0.02, 0.5, 1.3), DARK);
    for k in 0..5 {
        bx(m, p(-7.655, 1.36 + k as f32 * 0.095, 0.0), Vec3::new(0.012, 0.025, 1.26), STEEL);
    }
    for s in [-1.0f32, 1.0] {
        bx(m, p(-7.645, 1.45, s * 0.97), Vec3::new(0.03, 0.2, 0.3), STEEL);
        bx(m, p(-7.66, 1.45, s * 0.97), Vec3::new(0.012, 0.15, 0.25), Mat::emit(0xfff4d6));
        bx(m, p(-7.66, 1.68, s * 0.97), Vec3::new(0.012, 0.08, 0.25), Mat::emit(0xffa020));
    }
    bx(m, p(-7.72, 1.08, 0.0), Vec3::new(0.2, 0.26, 2.5), DARK);
    for k in 0..6 {
        let z = -1.05 + k as f32 * 0.42;
        bx(m, p(-7.825, 1.08, z), Vec3::new(0.01, 0.2, 0.2), if k % 2 == 0 { RED } else { Mat::new(0xf4f4f4, 0.5) });
    }
    for s in [-1.0f32, 1.0] {
        let zs = s * 1.255;
        // okno w drzwiach i szyba boczna za nimi
        bx(m, p(-6.85, 2.42, zs), Vec3::new(0.95, 0.66, 0.012), RUBBER);
        bx(m, p(-6.85, 2.42, zs + s * 0.006), Vec3::new(0.88, 0.6, 0.01), GLASS);
        bx(m, p(-5.95, 2.42, zs + s * 0.006), Vec3::new(0.55, 0.6, 0.01), GLASS);
        // szczeliny drzwi, klamka
        for (x, y, sx, sy) in [(-7.38f32, 1.95f32, 0.012f32, 1.75f32), (-6.32, 1.95, 0.012, 1.75), (-6.85, 2.83, 1.06, 0.012), (-6.85, 1.08, 1.06, 0.012)] {
            bx(m, p(x, y, zs + s * 0.004), Vec3::new(sx, sy, 0.01), DARK);
        }
        bx(m, p(-6.45, 1.95, zs + s * 0.02), Vec3::new(0.14, 0.035, 0.03), STEEL);
        // stopnie pod drzwiami i uchwyt
        for (y, d) in [(0.78f32, 0.18f32), (0.5, 0.3)] {
            bx(m, p(-6.85, y, s * (1.12 + d / 2.0)), Vec3::new(0.62, 0.04, d), DARK);
        }
        m.add(&Piece::tube(p(-6.27, 1.3, s * 1.29), p(-6.27, 2.5, s * 1.29), 0.018, 8), STEEL, tp);
        // lusterko na wysięgniku
        m.add(&Piece::tube(p(-7.5, 2.75, s * 1.2), p(-7.62, 2.7, s * 1.55), 0.02, 8), DARK, tp);
        m.add(&Piece::tube(p(-7.62, 2.7, s * 1.55), p(-7.62, 2.2, s * 1.55), 0.02, 8), DARK, tp);
        bx(m, p(-7.6, 2.45, s * 1.56), Vec3::new(0.06, 0.38, 0.22), RUBBER);
        bx(m, p(-7.635, 2.45, s * 1.56), Vec3::new(0.01, 0.33, 0.18), Mat::glass(0x9fb8c8));
        // wnęka przedniego koła
        bx(m, p(-6.3, 1.05, s * 1.0), Vec3::new(1.25, 0.12, 0.5), RUBBER);
    }
    // rura wydechowa za kabiną
    m.add(&Piece::tube(p(-5.33, 1.0, -0.95), p(-5.33, 3.35, -0.95), 0.06, 10), STEEL, tp);
    m.add(&Piece::tube(p(-5.33, 3.35, -0.95), p(-5.25, 3.42, -0.95), 0.06, 10), STEEL, tp);
    // zbiornik paliwa pojazdu i skrzynka akumulatorów pod ramą
    m.add(&Piece::cylinder(p(-4.75, 0.78, -1.0), Vec3::X, 0.26, 0.7, 16), ALU, tp);
    bx(m, p(-4.75, 0.78, 1.0), Vec3::new(0.7, 0.42, 0.42), DARK);

    // ---- zbiornik: przekrój eliptyczny, wypukłe dna
    let (yc, hy, hz) = (g + 2.15, 1.05, 1.25);
    let (x0, x1) = (-5.2f32, 3.0f32);
    let dome = 0.38;
    let mut rows = Vec::new();
    for k in 0..=5 {
        let t = k as f32 / 5.0;
        let s = 0.3 + 0.7 * (1.0 - (1.0 - t) * (1.0 - t)).sqrt();
        rows.push(ell(x0 + t * dome, yc, zc, hy * s, hz * s, 40));
    }
    for k in (0..=5).rev() {
        let t = k as f32 / 5.0;
        let s = 0.3 + 0.7 * (1.0 - (1.0 - t) * (1.0 - t)).sqrt();
        rows.push(ell(x1 - t * dome, yc, zc, hy * s, hz * s, 40));
    }
    m.add(&Piece::loft(&rows, true), TANK, tp);
    // opaski mocujące
    for x in [-4.2f32, -0.9, 2.2] {
        m.add(&Piece::loft(&[ell(x - 0.05, yc, zc, hy + 0.012, hz + 0.012, 40), ell(x + 0.05, yc, zc, hy + 0.012, hz + 0.012, 40)], false), DARK, tp);
    }
    // podstawy pod zbiornik na ramie
    for x in [-4.2f32, -0.9, 2.2] {
        bx(m, p(x, 1.13, 0.0), Vec3::new(0.25, 0.2, 1.5), DARK);
    }
    // pas barw i tablice ostrzegawcze (pomarańczowe, z czarnym obrzeżem) na bokach
    let side_z = |dy: f32| hz * (1.0 - (dy / hy).powi(2)).max(0.0).sqrt();
    for s in [-1.0f32, 1.0] {
        let zr = side_z(-0.28) + 0.008;
        bx(m, Vec3::new((x0 + x1) / 2.0 + 0.1, yc - 0.28, zc + s * zr), Vec3::new(x1 - x0 - 0.9, 0.2, 0.012), RED);
        let zb = side_z(-0.43) + 0.008;
        bx(m, Vec3::new((x0 + x1) / 2.0 + 0.1, yc - 0.43, zc + s * zb), Vec3::new(x1 - x0 - 0.9, 0.05, 0.012), Mat::new(0x1d4ed8, 0.5));
        let zp = side_z(0.12) + 0.01;
        for x in [-4.6f32, 2.45] {
            bx(m, Vec3::new(x, yc + 0.12, zc + s * zp), Vec3::new(0.44, 0.32, 0.012), RUBBER);
            bx(m, Vec3::new(x, yc + 0.12, zc + s * (zp + 0.004)), Vec3::new(0.4, 0.28, 0.012), Mat::new(0xf08a00, 0.5));
            bx(m, Vec3::new(x, yc + 0.12, zc + s * (zp + 0.008)), Vec3::new(0.4, 0.015, 0.012), RUBBER);
        }
    }
    // na grzbiecie: włazy, pomost z kratą i składane barierki
    let top = yc + hy;
    bx(m, Vec3::new(-1.0, top + 0.03, zc - 0.3), Vec3::new(7.0, 0.04, 0.5), DARK);
    for k in 0..28 {
        let x = -4.45 + k as f32 * 0.25;
        bx(m, Vec3::new(x, top + 0.055, zc - 0.3), Vec3::new(0.03, 0.012, 0.48), STEEL);
    }
    for x in [-3.6f32, -0.2, 1.9] {
        m.add(&Piece::cylinder(Vec3::new(x, top + 0.02, zc + 0.35), Vec3::Y, 0.3, 0.1, 24), ALU, tp);
        m.add(&Piece::cylinder(Vec3::new(x, top + 0.08, zc + 0.35), Vec3::Y, 0.22, 0.04, 20), STEEL, tp);
        m.add(&Piece::tube(Vec3::new(x - 0.12, top + 0.12, zc + 0.35), Vec3::new(x + 0.12, top + 0.12, zc + 0.35), 0.015, 6), DARK, tp);
    }
    for x in lin(-4.4, 2.5, 6) {
        m.add(&Piece::tube(Vec3::new(x, top + 0.05, zc - 0.58), Vec3::new(x, top + 0.55, zc - 0.58), 0.02, 6), YEL, tp);
    }
    m.add(&Piece::tube(Vec3::new(-4.4, top + 0.55, zc - 0.58), Vec3::new(2.5, top + 0.55, zc - 0.58), 0.022, 6), YEL, tp);
    // drabina na tylnej ścianie szafy (obok bębna węża) – wejście na dach szafy i pomost zbiornika
    for dz in [0.98f32, 1.18] {
        m.add(&Piece::tube(p(4.43, 0.95, dz), p(4.43, 3.05, dz), 0.025, 8), STEEL, tp);
    }
    for k in 0..8 {
        let y = 1.15 + k as f32 * 0.26;
        m.add(&Piece::tube(p(4.43, y, 0.98), p(4.43, y, 1.18), 0.018, 6), STEEL, tp);
    }

    // ---- tylna szafa: rolowane drzwi po bokach, z tyłu bęben węża, licznik i panel sterowania
    bx(m, p(3.72, 1.95, 0.0), Vec3::new(1.3, 2.1, 2.44), ALU);
    for s in [-1.0f32, 1.0] {
        for k in 0..14 {
            bx(m, p(3.72, 1.05 + k as f32 * 0.13, s * 1.222), Vec3::new(1.15, 0.012, 0.01), Mat::metal(0x9aa3ad, 0.5));
        }
    }
    // tył otwarty: wnęka z bębnem węża, licznikiem i panelem
    bx(m, p(4.38, 1.95, 0.0), Vec3::new(0.02, 1.9, 2.2), DARK);
    m.add(&Piece::cylinder(p(4.1, 2.3, 0.35), Vec3::Z, 0.5, 1.1, 28), Mat::new(0xb8241c, 0.5), tp);
    m.add(&Piece::cylinder(p(4.1, 2.3, 0.35), Vec3::Z, 0.42, 1.0, 28), RUBBER, tp);
    for dz in [-0.2f32, 0.9] {
        m.add(&Piece::cylinder(p(4.1, 2.3, dz), Vec3::Z, 0.55, 0.04, 28), STEEL, tp);
    }
    bx(m, p(4.4, 1.55, -0.75), Vec3::new(0.06, 0.55, 0.6), Mat::new(0x23272d, 0.4));
    bx(m, p(4.435, 1.65, -0.75), Vec3::new(0.01, 0.2, 0.44), Mat::emit(0x6ee7b7));
    for (k, z) in [-0.92f32, -0.75, -0.58].iter().enumerate() {
        m.add(&Piece::cylinder(p(4.44, 1.4, *z), Vec3::X, 0.05, 0.02, 14), if k == 1 { Mat::new(0xe11d48, 0.4) } else { Mat::new(0xf4f4f4, 0.5) }, tp);
    }
    // tylny zderzak z pasami, światła
    bx(m, p(4.45, 0.82, 0.0), Vec3::new(0.15, 0.22, 2.4), DARK);
    for k in 0..8 {
        let z = -1.05 + k as f32 * 0.3;
        bx(m, p(4.53, 0.82, z), Vec3::new(0.01, 0.18, 0.15), if k % 2 == 0 { RED } else { Mat::new(0xf4f4f4, 0.5) });
    }
    for s in [-1.0f32, 1.0] {
        bx(m, p(4.4, 1.05, s * 1.0), Vec3::new(0.05, 0.14, 0.3), Mat::emit(0xff2a20));
        bx(m, p(4.4, 1.05, s * 0.66), Vec3::new(0.05, 0.14, 0.14), Mat::emit(0xffa020));
    }
    m.add(&Piece::sphere(p(3.72, 3.05, 0.9), 0.09, 8), Mat::emit(0xffa020), tp);

    // ---- koła: przód pojedyncze, tył tandem z podwójnymi; błotniki
    let wheel = |m: &mut MeshBuilder, x: f32, z: f32, dual: bool| {
        let r = 0.53;
        let c = p(x, r, z);
        m.add(&Piece::cylinder(c, Vec3::Z, r, 0.32, 24), TYRE, tp);
        m.add(&Piece::cylinder(c, Vec3::Z, r * 0.6, 0.34, 18), STEEL, tp);
        m.add(&Piece::cylinder(c, Vec3::Z, r * 0.22, 0.38, 12), DARK, tp);
        if dual {
            let c2 = c - Vec3::Z * z.signum() * 0.34;
            m.add(&Piece::cylinder(c2, Vec3::Z, r, 0.32, 24), TYRE, tp);
        }
    };
    for s in [-1.0f32, 1.0] {
        wheel(m, -6.3, s * 1.0, false);
        for x in [1.45f32, 2.6] {
            wheel(m, x, s * 1.0, true);
        }
        // błotnik nad tandemem: łuk z gumy z chlapaczem
        let arch = Piece::grid(&lin(0.0, std::f32::consts::PI, 12), &[s * 0.66, s * 1.22], |a, z| p(2.02 - 1.15 * a.cos(), 0.55 + 0.68 * a.sin().max(0.12), z), None);
        m.add(&arch, RUBBER, tp);
        bx(m, p(3.25, 0.5, s * 0.95), Vec3::new(0.02, 0.5, 0.55), RUBBER);
        // osłona boczna (dwie poziome listwy) i skrzynka narzędziowa między osiami
        for y in [0.55f32, 0.85] {
            bx(m, p(-2.3, y, s * 1.18), Vec3::new(5.3, 0.08, 0.04), ALU);
        }
        for x in [-4.9f32, 0.3] {
            m.add(&Piece::tube(p(x, 0.5, s * 1.18), p(x, 0.92, s * 0.55), 0.03, 6), DARK, tp);
        }
        bx(m, p(-3.5, 1.15, s * 1.08), Vec3::new(1.2, 0.38, 0.3), ALU);
        bx(m, p(-3.5, 1.15, s * 1.235), Vec3::new(1.1, 0.012, 0.01), DARK);
    }

    // ---- podnoszona platforma: pomost z kratą, barierka, nożyce i siłownik
    let deck = p(-2.0, 3.55, 1.0);
    bx(m, deck, Vec3::new(2.0, 0.1, 1.6), YEL);
    for k in 0..9 {
        bx(m, deck + Vec3::new(-0.9 + k as f32 * 0.225, 0.055, 0.0), Vec3::new(0.03, 0.012, 1.5), DARK);
    }
    for x in [-2.95f32, -1.05] {
        m.add(&Piece::tube(p(x, 3.6, 0.22), p(x, 4.6, 0.22), 0.03, 8), YEL, tp);
        m.add(&Piece::tube(p(x, 3.6, 1.78), p(x, 4.6, 1.78), 0.03, 8), YEL, tp);
        m.add(&Piece::tube(p(x, 4.6, 0.22), p(x, 4.6, 1.78), 0.03, 8), YEL, tp);
        m.add(&Piece::tube(p(x, 4.1, 0.22), p(x, 4.1, 1.78), 0.025, 8), YEL, tp);
    }
    m.add(&Piece::tube(p(-2.95, 4.6, 0.22), p(-1.05, 4.6, 0.22), 0.03, 8), YEL, tp);
    m.add(&Piece::tube(p(-2.95, 4.1, 0.22), p(-1.05, 4.1, 0.22), 0.025, 8), YEL, tp);
    for z in [1.55f32, 1.75] {
        m.add(&Piece::tube(p(-2.85, 1.0, z), p(-1.15, 3.48, z), 0.045, 8), STEEL, tp);
        m.add(&Piece::tube(p(-1.15, 1.0, z), p(-2.85, 3.48, z), 0.045, 8), STEEL, tp);
    }
    m.add(&Piece::tube(p(-2.85, 1.0, 1.55), p(-2.85, 1.0, 1.75), 0.05, 8), STEEL, tp);
    m.add(&Piece::tube(p(-1.15, 1.0, 1.55), p(-1.15, 1.0, 1.75), 0.05, 8), STEEL, tp);
    bx(m, p(-2.0, 0.96, 1.4), Vec3::new(2.0, 0.1, 0.6), DARK);
    m.add(&Piece::tube(p(-2.6, 1.05, 1.65), p(-1.6, 2.6, 1.65), 0.07, 10), Mat::metal(0xd0d6dc, 0.7), tp);
    // bęben przewodu uziemiającego przy ramie
    m.add(&Piece::cylinder(p(-0.4, 1.0, 1.25), Vec3::Z, 0.18, 0.12, 18), Mat::new(0x2ecc71, 0.4), tp);
}
