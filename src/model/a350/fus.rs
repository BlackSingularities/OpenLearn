//! Kadłub A350 jak w dawnej wersji: drobne elementy poszycia (czujniki na nosie, rurki Pitota, łopatki kąta
//! natarcia, wycieraczki, porty ciśnienia statycznego, anteny, maszty odpływowe, wloty klimatyzacji, zawór
//! wylotowy, linie łączeń sekcji i paneli owiewki) oraz malowanie fikcyjnej linii: nazwa nad oknami, znaki
//! rejestracyjne i logo na stateczniku pionowym. Napisy i logo to nakładki z pola odległości (bez tekstur):
//! siatka parametrów przycięta do kształtu liter, z gładkim brzegiem.

use super::{belly_y, fus_pt, fus_sec, fus_theta, fus_theta_z, side_pt, Surf, FUS_DY, NOSE_X, PA, PF};
use crate::geom::{refine, Mat, MeshBuilder, Piece};
use glam::{Mat3, Vec2, Vec3};

const STEEL: Mat = Mat::metal(0xa4adb7, 0.7);
const DARK: Mat = Mat::new(0x3b4048, 0.35);
const WIPER: Mat = Mat::new(0x1d2126, 0.3);
const SENSOR: Mat = Mat::new(0xc6cbd1, 0.5);
const PLATE: Mat = Mat::new(0xe6e9ed, 0.55);
const RED: Mat = Mat::new(0xc8202a, 0.4);
const PORT: Mat = Mat::metal(0xaab1b9, 0.5);
const STATIC: Mat = Mat::metal(0xc9ced4, 0.5);
const ANT: Mat = Mat::new(0xc3c9d0, 0.45);
const MAST: Mat = Mat::new(0x9aa3ad, 0.4);
const INLET: Mat = Mat::new(0x262b31, 0.3);
const OUTFLOW: Mat = Mat::new(0x5b636c, 0.4);
const JOINT: Mat = Mat::new(0xc8cdd3, 0.4);
const BELLY_SEAM: Mat = Mat::new(0x8d96a0, 0.2);
const RADOME: Mat = Mat::new(0xd9dde2, 0.5);

/* ------------------------------------------------------------------ nakładki z pola odległości */

/// Nakładka: siatka (u, v) przycięta do obszaru, gdzie `f(u, v) > 0` (brzeg z interpolacji liniowej –
/// trójkąty siatki obcinane jak w „marching triangles”). `pos` – punkt nakładki w przestrzeni.
pub(super) fn decal(us: &[f32], vs: &[f32], f: &dyn Fn(f32, f32) -> f32, pos: &dyn Fn(f32, f32) -> Vec3) -> Piece {
    let nv = vs.len();
    let val: Vec<f32> = us.iter().flat_map(|&u| vs.iter().map(move |&v| (u, v))).map(|(u, v)| f(u, v)).collect();
    let mut out = Piece::default();
    let mut tri = |p: [(Vec2, f32); 3]| {
        let inside = p.iter().filter(|q| q.1 > 0.0).count();
        if inside == 0 {
            return;
        }
        // obcinanie trójkąta do części, gdzie pole > 0
        let mut poly: Vec<Vec2> = Vec::with_capacity(4);
        for k in 0..3 {
            let (a, fa) = p[k];
            let (b, fb) = p[(k + 1) % 3];
            if fa > 0.0 {
                poly.push(a);
            }
            if (fa > 0.0) != (fb > 0.0) {
                poly.push(a + (b - a) * (fa / (fa - fb)));
            }
        }
        let base = out.pos.len() as u32;
        out.pos.extend(poly.iter().map(|q| pos(q.x, q.y)));
        for k in 1..poly.len() as u32 - 1 {
            out.idx.extend_from_slice(&[base, base + k, base + k + 1]);
        }
    };
    for i in 0..us.len() - 1 {
        for j in 0..nv - 1 {
            let c = |a: usize, b: usize| (Vec2::new(us[a], vs[b]), val[a * nv + b]);
            let (p00, p10, p01, p11) = (c(i, j), c(i + 1, j), c(i, j + 1), c(i + 1, j + 1));
            if p00.1 <= 0.0 && p10.1 <= 0.0 && p01.1 <= 0.0 && p11.1 <= 0.0 {
                continue;
            }
            tri([p00, p10, p11]);
            tri([p00, p11, p01]);
        }
    }
    out
}

/// Odległość punktu od odcinka.
pub(super) fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Łuk elipsy (środek, półosie, kąty w stopniach) jako łamana.
fn arc(c: [f32; 2], r: [f32; 2], a0: f32, a1: f32) -> Vec<Vec2> {
    let n = (((a1 - a0).abs() / 12.0).ceil() as usize).max(2);
    (0..=n)
        .map(|i| {
            let a = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians();
            Vec2::new(c[0] + r[0] * a.cos(), c[1] + r[1] * a.sin())
        })
        .collect()
}

fn line(pts: &[[f32; 2]]) -> Vec<Vec2> {
    pts.iter().map(|p| Vec2::new(p[0], p[1])).collect()
}

/// Litera prostego, pogrubionego kroju (wysokość wersalików 1, x-height 0,72): kreski i szerokość.
fn glyph(ch: char) -> (Vec<Vec<Vec2>>, f32) {
    match ch {
        'O' => (vec![arc([0.42, 0.5], [0.34, 0.46], 0.0, 360.0)], 0.9),
        'p' => (vec![line(&[[0.1, 0.72], [0.1, -0.28]]), arc([0.36, 0.36], [0.26, 0.33], 0.0, 360.0)], 0.72),
        'e' => {
            let mut a = line(&[[0.08, 0.37], [0.6, 0.37]]);
            a.extend(arc([0.34, 0.36], [0.27, 0.34], 0.0, 315.0));
            (vec![a], 0.7)
        }
        'n' => {
            let mut a = arc([0.34, 0.46], [0.24, 0.25], 180.0, 0.0);
            a.push(Vec2::new(0.58, 0.0));
            (vec![line(&[[0.1, 0.72], [0.1, 0.0]]), a], 0.7)
        }
        'L' => (vec![line(&[[0.1, 1.0], [0.1, 0.0], [0.62, 0.0]])], 0.68),
        'a' => {
            let mut top = arc([0.33, 0.5], [0.23, 0.21], 150.0, 0.0);
            top.push(Vec2::new(0.56, 0.0));
            (vec![top, arc([0.31, 0.22], [0.23, 0.21], 0.0, 360.0)], 0.7)
        }
        'r' => (vec![line(&[[0.1, 0.72], [0.1, 0.0]]), arc([0.34, 0.46], [0.24, 0.25], 180.0, 60.0)], 0.5),
        'S' => {
            let mut a = arc([0.38, 0.74], [0.27, 0.24], 25.0, 270.0);
            a.extend(arc([0.38, 0.26], [0.29, 0.25], 90.0, -155.0));
            (vec![a], 0.78)
        }
        'P' => {
            let mut a = line(&[[0.1, 0.0], [0.1, 1.0], [0.38, 1.0]]);
            a.extend(arc([0.38, 0.74], [0.26, 0.26], 90.0, -90.0));
            a.push(Vec2::new(0.1, 0.48));
            (vec![a], 0.76)
        }
        '-' => (vec![line(&[[0.08, 0.45], [0.42, 0.45]])], 0.52),
        'N' => (vec![line(&[[0.1, 0.0], [0.1, 1.0], [0.7, 0.0], [0.7, 1.0]])], 0.86),
        _ => (vec![], 0.5),
    }
}

/// Napis jako łamane (w jednostkach wysokości wersalików) i jego szerokość.
fn text(s: &str) -> (Vec<Vec<Vec2>>, f32) {
    let mut out = Vec::new();
    let mut x = 0.0;
    for ch in s.chars() {
        let (strokes, adv) = glyph(ch);
        out.extend(strokes.into_iter().map(|l| l.into_iter().map(|p| p + Vec2::new(x, 0.0)).collect::<Vec<_>>()));
        x += adv + 0.06;
    }
    (out, x - 0.06)
}

/// Pole kresek: dodatnie w odległości mniejszej niż `hw` od którejś łamanej.
fn stroke_field(strokes: &[Vec<Vec2>], hw: f32, p: Vec2) -> f32 {
    let mut d = f32::MAX;
    for l in strokes {
        for w in l.windows(2) {
            d = d.min(seg_dist(p, w[0], w[1]));
        }
    }
    hw - d
}

/// Napis na burcie: od `x0` (lewa burta – od nosa ku ogonowi, prawa – lustrzanie), linia pisma na wysokości `y`,
/// wysokość wersalików `h`. Pasek i kropka za napisem (opcjonalnie) w kolorach logo.
fn side_text(m: &mut MeshBuilder, part: u32, s: &str, x0: f32, y: f32, h: f32, col: Mat, bar: Option<(f32, Mat, Mat)>) {
    let (strokes, wid) = text(s);
    let len = wid * h + bar.map(|b| 0.35 * h + b.0 + 0.2 * h).unwrap_or(0.0);
    let res = 0.02;
    let us = refine(&[0.0, len], res);
    let vs = refine(&[-0.4 * h, 1.15 * h], res);
    for side in [1.0f32, -1.0] {
        let at = move |u: f32, v: f32, lift: f32| {
            let x = if side > 0.0 { x0 + u } else { x0 + len - u };
            let p = side_pt(x, y + v, lift);
            Vec3::new(p.x, p.y, p.z * side)
        };
        let f = |u: f32, v: f32| stroke_field(&strokes, 0.095, Vec2::new(u / h, v / h)) * h;
        m.add(&decal(&us, &vs, &f, &|u, v| at(u, v, 0.006)), col, part);
        if let Some((bl, bc, dc)) = bar {
            let bx = wid * h + 0.35 * h;
            let fb = |u: f32, v: f32| seg_dist(Vec2::new(u, v), Vec2::new(bx, 0.42 * h), Vec2::new(bx + bl, 0.42 * h)) * -1.0 + 0.04;
            let fd = |u: f32, v: f32| 0.09 - Vec2::new(u, v).distance(Vec2::new(bx + bl + 0.06, 0.42 * h));
            m.add(&decal(&us, &vs, &fb, &|u, v| at(u, v, 0.006)), bc, part);
            m.add(&decal(&us, &vs, &fd, &|u, v| at(u, v, 0.006)), dc, part);
        }
    }
}

/// Logo na stateczniku pionowym (koło z torem lotu, skrzydłem i słońcem), po obu stronach.
fn fin_logo(m: &mut MeshBuilder, part: u32) {
    let st = Surf::Vtp.st(5.9);
    let xc = st.x + 0.4 * st.c;
    let size = 5.4;
    let y0 = 3.2;
    // współrzędne obrazka 512 × 512 (y w dół) → (u, v) w metrach na płaszczyźnie statecznika
    let px = |x: f32, y: f32| Vec2::new(x / 512.0 * size, (1.0 - y / 512.0) * size);
    let inside_fin = |x: f32, y: f32| {
        let s = Surf::Vtp.st(y);
        let q = (x - s.x) / s.c;
        // ster kierunku (od ok. 0,7 cięciwy) się wychyla – logo tylko na stałej części
        (q - 0.03).min(0.66 - q) * s.c
    };
    let us = refine(&[0.0, size], 0.025);
    let vs = refine(&[0.0, size], 0.025);
    let wing: Vec<Vec2> = [(150.0, 300.0), (380.0, 175.0), (330.0, 235.0), (360.0, 330.0), (310.0, 270.0)].iter().map(|&(x, y)| px(x, y)).collect();
    let in_poly = |p: Vec2| {
        let mut c = false;
        for i in 0..wing.len() {
            let (a, b) = (wing[i], wing[(i + 1) % wing.len()]);
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
                c = !c;
            }
        }
        let d = (0..wing.len()).map(|i| seg_dist(p, wing[i], wing[(i + 1) % wing.len()])).fold(f32::MAX, f32::min);
        if c { d } else { -d }
    };
    let arc_pts: Vec<Vec2> = (0..=24).map(|i| {
        let a = std::f32::consts::PI * (1.22 + 0.56 * i as f32 / 24.0);
        px(256.0 + 230.0 * a.cos(), 420.0 + 230.0 * a.sin())
    }).collect();
    let disc_c = px(256.0, 250.0);
    let disc_r = 170.0 / 512.0 * size;
    let sun_c = px(372.0, 160.0);
    let sun_r = 22.0 / 512.0 * size;
    let arc_hw = 13.0 / 512.0 * size;
    for side in [1.0f32, -1.0] {
        let at = move |u: f32, v: f32, lift: f32| {
            let x = xc - size / 2.0 + if side > 0.0 { u } else { size - u };
            let y = y0 + v;
            let s = Surf::Vtp.st(y);
            let p = Surf::Vtp.pt(y, ((x - s.x) / s.c).clamp(0.0, 1.0), true);
            Vec3::new(x, y, (p.z + lift) * side)
        };
        let clip = move |u: f32, v: f32, f: f32| {
            let x = xc - size / 2.0 + if side > 0.0 { u } else { size - u };
            f.min(inside_fin(x, y0 + v))
        };
        let fd = |u: f32, v: f32| clip(u, v, disc_r - Vec2::new(u, v).distance(disc_c));
        // koło z pionowym przejściem od jasnego do ciemnego błękitu
        let mut disc = decal(&us, &vs, &fd, &|u, v| at(u, v, 0.008));
        let cols = disc.pos.iter().map(|p| {
            let t = ((p.y - y0) / size).clamp(0.0, 1.0);
            let lo = Vec3::new(0x0b as f32, 0x3a as f32, 0x82 as f32);
            let hi = Vec3::new(0x1d as f32, 0x6f as f32, 0xd6 as f32);
            let c = lo.lerp(hi, ((t - 0.14) / 0.7).clamp(0.0, 1.0));
            Mat { rgb: [c.x as u8, c.y as u8, c.z as u8], gloss: 0.5, flags: 0 }
        }).collect();
        disc.cols = Some(cols);
        m.add(&disc, Mat::new(0x1d6fd6, 0.5), part);
        let white = Mat::new(0xf5f7fa, 0.5);
        let fa = |u: f32, v: f32| clip(u, v, stroke_field(std::slice::from_ref(&arc_pts), arc_hw, Vec2::new(u, v)));
        m.add(&decal(&us, &vs, &fa, &|u, v| at(u, v, 0.014)), white, part);
        let fw = |u: f32, v: f32| clip(u, v, in_poly(Vec2::new(u, v)));
        m.add(&decal(&us, &vs, &fw, &|u, v| at(u, v, 0.014)), white, part);
        let fs = |u: f32, v: f32| clip(u, v, sun_r - Vec2::new(u, v).distance(sun_c));
        m.add(&decal(&us, &vs, &fs, &|u, v| at(u, v, 0.02)), Mat::new(0xffb020, 0.5), part);
    }
}

/// Malowanie: nazwa linii nad oknami w przedniej części, znaki rejestracyjne z tyłu, logo na stateczniku.
pub fn livery(m: &mut MeshBuilder, part_fus: u32, part_tail: u32) {
    side_text(m, part_fus, "OpenLearn", -25.6, 0.58, 0.57, Mat::new(0x0b3a82, 0.5), Some((2.3, Mat::new(0x1d6fd6, 0.5), Mat::new(0xffb020, 0.5))));
    side_text(m, part_fus, "SP-OLN", 19.2, 0.4, 0.27, Mat::new(0x2b3038, 0.45), None);
    fin_logo(m, part_tail);
}

/* ------------------------------------------------------------------ drobne elementy poszycia */

/// Normalna poszycia kadłuba (na zewnątrz) w (x, θ).
fn fus_n(x: f32, th: f32) -> Vec3 {
    let e = 0.01;
    let a = fus_pt(x, th + e, 0.0) - fus_pt(x, th - e, 0.0);
    let b = fus_pt(x + e, th, 0.0) - fus_pt(x - e, th, 0.0);
    let n = a.cross(b).normalize();
    let p = fus_pt(x, th, 0.0);
    let (yc, _, _) = fus_sec(x);
    if n.dot(Vec3::new(0.0, p.y - yc, p.z)) < 0.0 { -n } else { n }
}

/// Prostopadłościan o środku `c`, osiach `ex`, `ey`, `ez` i półwymiarach `h`.
fn obox(c: Vec3, ex: Vec3, ey: Vec3, ez: Vec3, h: Vec3) -> Vec<Piece> {
    let r = Mat3::from_cols(ex, ey, ez);
    Piece::cuboid(Vec3::ZERO, h).into_iter().map(|p| p.transformed(|v| c + r * v)).collect()
}

/// Płaski element na poszyciu w (x, θ): oś y wzdłuż normalnej, oś x wzdłuż kadłuba; środek uniesiony o `lift`.
fn flat(x: f32, th: f32, size: Vec3, lift: f32) -> Vec<Piece> {
    let n = fus_n(x, th);
    let ex = (Vec3::X - n * n.x).normalize();
    let ez = ex.cross(n);
    obox(fus_pt(x, th, lift + size.y / 2.0), ex, n, ez, size / 2.0)
}

/// Okrągła płytka na poszyciu (podstawa czujnika, port statyczny).
fn disc(x: f32, th: f32, d: f32, hgt: f32, lift: f32) -> Piece {
    let n = fus_n(x, th);
    Piece::cylinder(fus_pt(x, th, lift + hgt / 2.0), n, d / 2.0, hgt, 20)
}

/// Bryła obrotowa wzdłuż osi `axis` od punktu `o`: profil (odległość wzdłuż osi, promień), zamknięta na końcach.
fn along(o: Vec3, axis: Vec3, prof: &[(f32, f32)], seg: usize) -> Piece {
    let a = axis.normalize();
    let u = a.any_orthonormal_vector();
    let v = a.cross(u);
    let rows: Vec<Vec<Vec3>> = prof
        .iter()
        .map(|&(d, r)| (0..seg).map(|k| { let t = k as f32 / seg as f32 * std::f32::consts::TAU; o + a * d + (u * t.cos() + v * t.sin()) * r }).collect())
        .collect();
    Piece::loft(&rows, true)
}

/// Opływowy maszt (przekrój eliptyczny, cięciwa wzdłuż `chord`) od `a` do `b`, zwężający się ku górze.
fn mast(a: Vec3, b: Vec3, chord: Vec3, c: (f32, f32), t: (f32, f32)) -> Piece {
    let ch = chord.normalize();
    let up = (b - a).normalize();
    let side = up.cross(ch).normalize();
    let ch = side.cross(up);
    let rows: Vec<Vec<Vec3>> = (0..=4)
        .map(|i| {
            let f = i as f32 / 4.0;
            let (cc, tt) = (c.0 + (c.1 - c.0) * f, t.0 + (t.1 - t.0) * f);
            let o = a.lerp(b, f);
            // profil kroplowy: zaokrąglony przód (−cięciwa), ostry tył
            (0..16).map(|k| {
                let th = k as f32 / 16.0 * std::f32::consts::TAU;
                let x = th.cos();
                let w = th.sin() * if x < 0.0 { 1.0 } else { 1.0 - 0.6 * x };
                o + ch * (x * cc) + side * (w * tt)
            }).collect()
        })
        .collect();
    Piece::loft(&rows, true)
}

/// Wszystkie detale osłony obracają się razem z nią w lekcji o radarze.
pub(super) fn radome_details(m: &mut MeshBuilder, angles: &[f32], part: u32) {
    let edge = super::RADOME_X;
    let joint = Piece::grid(&[edge - 0.005, edge], angles, |x, th| fus_pt(x, th, 0.002), None);
    m.add(&joint, Mat::new(0x959a9e, 0.25), part);
    // Wewnętrzny kołnierz i uszczelka widoczne po podniesieniu owiewki.
    for (r, mat) in [(0.0, SENSOR), (-0.024, WIPER)] {
        m.add(&Piece::grid(&[r - 0.024, r], angles, |u, th| fus_pt(edge, th, u), None), mat, part);
    }
    for side in [-1.0, 1.0] {
        for angle in [0.46, 1.21, 1.94, 2.67] {
            let th = angle * side;
            // Krótkie, wpuszczone w poszycie zamki wzdłuż szwu.
            let inset = |w: f32, lift: f32| Piece::grid(&[edge - 0.123, edge - 0.072, edge - 0.021],
                &[th - w, th + w], |x, t| fus_pt(x, t, lift), None);
            m.add(&inset(0.013, 0.003), WIPER, part);
            m.add(&inset(0.008, 0.005), STATIC, part);
            for offset in [0.035, 0.109] {
                m.add(&disc(edge - offset, th, 0.012, 0.002, 0.006), DARK, part);
            }
        }
    }
}

pub(super) fn radar_details(m: &mut MeshBuilder, angles: &[f32], pivot: Vec3, plate: Vec3, part: u32, ant: u32) {
    let edge = super::RADOME_X;
    let yc = fus_sec(edge).0;
    let at = |depth, y, z| Vec3::new(edge - depth, yc + y, z);
    // Obwód grodzi, pierścień uszczelniający i punkty mocowania osłony.
    for (r, mat) in [(0.0, WIPER), (-0.015, SENSOR)] {
        m.add(&Piece::grid(&[r - 0.022, r], angles, |u, th| fus_pt(edge, th, u), None), mat, part);
    }
    for i in 0..36 {
        let th = i as f32 * std::f32::consts::TAU / 36.0;
        m.add(&Piece::cylinder(fus_pt(edge, th, -0.052), Vec3::X, 0.009, 0.018, 6), DARK, part);
    }
    for side in [-1.0, 1.0] {
        let z = |v: f32| side * v;
        for angle in [0.46, 1.21, 1.94, 2.67] {
            let c = fus_pt(edge, side * angle, -0.076);
            m.add_all(&Piece::cuboid(c, Vec3::new(0.025, 0.025, 0.027)), STEEL, part);
            m.add(&Piece::cylinder(c - Vec3::X * 0.026, Vec3::X, 0.013, 0.013, 8), DARK, part);
        }
        let hinge = super::radome_hinge() + Vec3::new(0.0, -0.024, z(0.16));
        m.add(&Piece::cylinder(hinge, Vec3::Z, 0.025, 0.10, 16), STEEL, part);
        m.add(&Piece::tube(hinge, at(0.024, 0.84, z(0.16)), 0.019, 10), DARK, part);
        // Okrągłe pokrywy po obu stronach zespołu napędowego.
        for (y, dz, r) in [(-0.37, 0.66, 0.103), (0.18, 0.49, 0.076), (0.53, 0.24, 0.057)] {
            let c = at(0.004, y, z(dz));
            m.add(&Piece::cylinder(c, Vec3::X, r + 0.014, 0.02, 32), STEEL, part);
            m.add(&Piece::cylinder(c - Vec3::X * 0.012, Vec3::X, r, 0.012, 32), WIPER, part);
        }
        let c = at(0.11, -0.44, z(0.218));
        m.add_all(&Piece::cuboid(c, Vec3::new(0.114, 0.117, 0.096)), DARK, part);
        m.add_all(&Piece::cuboid(c - Vec3::X * 0.117, Vec3::new(0.006, 0.099, 0.082)), STATIC, part);
        for k in -3..=3 {
            m.add_all(&Piece::cuboid(c + Vec3::new(-0.126, k as f32 * 0.022, 0.0), Vec3::new(0.005, 0.005, 0.061)), WIPER, part);
        }
        // Wsporniki, obudowa przegubu i wiązki na nieruchomej grodzi.
        for y in [-0.19, 0.28] {
            m.add(&Piece::tube(at(0.0, y, z(0.22)), pivot + Vec3::Z * z(0.092), 0.025, 10), STEEL, part);
        }
        m.add(&Piece::cylinder(pivot + Vec3::Z * z(0.12), Vec3::Z, 0.079, 0.056, 20), STATIC, part);
        for offset in [0.0, 0.027] {
            let route = [at(0.225, -0.42, z(0.29)), at(0.24, -0.36, z(0.36 + offset)),
                at(0.11, -0.22, z(0.43 + offset)), at(0.065, 0.05, z(0.38 + offset)),
                at(0.10, 0.18, z(0.28 + offset)), at(0.18, 0.11, z(0.11))];
            for w in route.windows(2) {
                m.add(&Piece::tube(w[0], w[1], 0.011, 8), WIPER, part);
            }
        }
    }
    // Obręcz i żebra tylnej strony anteny obracają się z płytą.
    for i in 0..16 {
        let th = i as f32 * std::f32::consts::TAU / 16.0;
        let dir = Vec3::new(0.0, th.cos(), th.sin());
        let c = plate + dir * (super::RADAR_R - 0.012);
        m.add(&Piece::cylinder(c, Vec3::X, 0.009, 0.043, 8), DARK, ant);
        if i % 2 == 0 {
            m.add(&Piece::tube(plate + Vec3::X * 0.07, c + Vec3::X * 0.019, 0.01, 8), STEEL, ant);
        }
    }
}

pub fn details(m: &mut MeshBuilder, part: u32) {
    let tip = NOSE_X;
    for side in [1.0f32, -1.0] {
        // rurki Pitota: po dwie na burcie ok. 1,95 m za czubkiem nosa – okrągła podstawa, opływowy maszt
        // pochylony do przodu i rurka równoległa do kadłuba, z wąskim wlotem z przodu
        for y in [-0.64f32, -0.96] {
            let x = tip + 1.98;
            let th = fus_theta(x, y + FUS_DY) * side;
            let p = fus_pt(x, th, 0.0);
            let n = fus_n(x, th);
            let fwd = (-Vec3::X - n * n.dot(-Vec3::X)).normalize();
            let top = p + n * 0.11 + fwd * 0.05;
            m.add(&disc(x, th, 0.161, 0.004, 0.0), DARK, part);
            m.add(&disc(x, th, 0.15, 0.006, 0.003), SENSOR, part);
            let center = fus_pt(x, th, 0.012);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let mark = Piece::grid(&[0.094, 0.100], &[a, a + 0.2, a + 0.4],
                    |r, t| fus_pt(x + r * t.cos(), th + r * t.sin() / fus_sec(x).1, 0.004), None);
                m.add(&mark, RED, part);
            }
            for k in 0..6 {
                let a = k as f32 * std::f32::consts::TAU / 6.0;
                let bolt = center + (fwd * a.cos() + n.cross(fwd) * a.sin()) * 0.061;
                m.add(&Piece::cylinder(bolt, n, 0.005, 0.004, 8), DARK, part);
            }
            m.add(&mast(p - n * 0.01, top, fwd, (0.05, 0.03), (0.014, 0.01)), STEEL, part);
            let tube = along(top - fwd * 0.05, -Vec3::X, &[(0.0, 0.004), (0.01, 0.012), (0.04, 0.016), (0.17, 0.016), (0.215, 0.012), (0.23, 0.007), (0.232, 0.0)], 14);
            m.add(&tube, STEEL, part);
            m.add(&Piece::cylinder(top - fwd * 0.05 - Vec3::X * 0.231, Vec3::X, 0.0045, 0.004, 8), DARK, part);
        }
        // łopatka kąta natarcia: okrągła podstawa i cienka płetwa ustawiona z wiatrem (do tyłu)
        let xv = tip + 1.98;
        let thv = fus_theta(xv, -1.42 + FUS_DY) * side;
        let pv = fus_pt(xv, thv, 0.0);
        let nv = fus_n(xv, thv);
        m.add(&disc(xv, thv, 0.13, 0.005, 0.0), SENSOR, part);
        m.add(&mast(pv + Vec3::X * 0.02, pv + nv * 0.085 + Vec3::X * 0.06, Vec3::X, (0.045, 0.025), (0.006, 0.004)), DARK, part);
        // płytka pod szybą boczną: jasna, z czerwoną przerywaną obwódką (strefa „nie stawać”) i okrągłym czujnikiem
        let xs = tip + 2.35;
        let ths = fus_theta(xs, -0.12 + FUS_DY) * side;
        m.add_all(&flat(xs, ths, Vec3::new(0.45, 0.002, 0.35), 0.0), PLATE, part);
        {
            let n = fus_n(xs, ths);
            let ex = (Vec3::X - n * n.x).normalize();
            let ez = ex.cross(n);
            let c = fus_pt(xs, ths, 0.0035);
            let (hx, hz) = (0.205, 0.155);
            // kreski obwódki: po 4 na dłuższym boku, po 3 na krótszym
            for (len, cnt, dir, off) in [(2.0 * hx, 4, ex, ez * hz), (2.0 * hx, 4, ex, -ez * hz), (2.0 * hz, 3, ez, ex * hx), (2.0 * hz, 3, ez, -ex * hx)] {
                let step = len / cnt as f32;
                for k in 0..cnt {
                    let mid = c + off + dir * (-len / 2.0 + step * (k as f32 + 0.5));
                    let other = if dir == ex { ez } else { ex };
                    m.add_all(&obox(mid, dir, n, other, Vec3::new(step * 0.3, 0.0008, 0.008)), RED, part);
                }
            }
            m.add(&Piece::cylinder(c + ex * 0.04, n, 0.085, 0.003, 24), PORT, part);
            m.add(&Piece::cylinder(c + ex * 0.04 + n * 0.0015, n, 0.03, 0.003, 16), DARK, part);
        }
        // Dwie wycieraczki spoczywają na słupku. Osie są rozstawione szerzej niż pióra.
        let ck = super::Part::Cockpit.id();
        let at = |d: f32, z: f32, lift: f32| fus_pt(tip + d, fus_theta_z(tip + d, z) * side, lift);
        let x = tip + 1.508;
        let th = fus_theta_z(x, 0.151) * side;
        let axis = fus_n(x, th);
        let pivot = fus_pt(x, th, 0.012);
        m.add_all(&flat(x, th, Vec3::new(0.077, 0.006, 0.069), 0.006), SENSOR, ck);
        m.add(&Piece::cylinder(pivot, axis, 0.023, 0.028, 20), WIPER, ck);
        let hub = pivot + axis * 0.030;
        m.add(&Piece::cylinder(hub, axis, 0.018, 0.035, 16), DARK, ck);
        m.add(&Piece::cylinder(hub + axis * 0.020, axis, 0.009, 0.007, 6), STEEL, ck);
        let arm = Mat::new(0x777a7b, 0.48);
        let elbow = at(1.625, 0.051, 0.065);
        let joint = at(1.722, 0.044, 0.060);
        let clamp = at(1.952, 0.042, 0.046);
        m.add(&Piece::tube(hub, elbow, 0.011, 10), arm, ck);
        m.add(&Piece::tube(elbow, joint, 0.014, 10), arm, ck);
        m.add(&Piece::tube(joint, clamp, 0.008, 10), DARK, ck);
        m.add(&Piece::cylinder(clamp, Vec3::Z, 0.012, 0.026, 12), WIPER, ck);
        let blade = |d: f32| at(d, 0.048, 0.024);
        for span in refine(&[1.701, 2.245], 0.025).windows(2) {
            m.add(&Piece::tube(blade(span[0]), blade(span[1]), 0.008, 8), WIPER, ck);
        }
        for d in [1.804, 2.116] {
            m.add(&Piece::tube(blade(d), clamp, 0.005, 8), WIPER, ck);
        }
        let nozzle = at(1.515, 0.267, 0.009);
        m.add(&Piece::tube(nozzle, nozzle + axis * 0.018, 0.006, 8), STEEL, ck);
        // porty ciśnienia statycznego: niemalowane płytki równo z poszyciem, z małym otworkiem pośrodku
        for (d, y) in [(5.55f32, -0.3f32), (5.8, -0.3), (5.55, -0.55)] {
            let x = tip + d;
            let th = fus_theta(x, y + FUS_DY) * side;
            m.add(&disc(x, th, 0.11, 0.002, 0.0), STATIC, part);
            m.add(&disc(x, th, 0.014, 0.002, 0.0015), DARK, part);
        }
    }
    // Trzy niewielkie występy nad linią podziału osłony.
    for z in [-0.31f32, 0.0, 0.31] {
        let x = tip + 1.45;
        let th = fus_theta_z(x, z.abs()) * z.signum();
        let n = fus_n(x, th);
        let c = fus_pt(x, th, 0.0);
        m.add(&disc(x, th, 0.112, 0.007, 0.0), SENSOR, part);
        m.add(&Piece::cylinder(c + n * 0.014, n, 0.029, 0.025, 12), STEEL, part);
        m.add(&Piece::tube(c + n * 0.018, c + n * 0.081 + Vec3::X * 0.023, 0.012, 8), DARK, part);
    }
    // Panel dostępowy pod nosem, od obrzeża grodzi do wnęki goleni.
    let x0 = super::RADOME_X + 0.045;
    let x1 = tip + 3.24;
    let pi = std::f32::consts::PI;
    let angle = |x: f32| 0.78 - 0.34 * (x - x0) / (x1 - x0);
    for side in [-1.0, 1.0] {
        m.add(&Piece::grid(&refine(&[x0, x1], 0.026), &[-0.005, 0.005],
            |x, u| fus_pt(x, pi + side * angle(x) + u, 0.004), None), DARK, part);
        let th = fus_theta(tip + 1.98, FUS_DY - 1.69) * side;
        m.add(&disc(tip + 1.98, th, 0.081, 0.014, 0.0), WIPER, part);
    }
    for x in [x0, x1] {
        m.add(&Piece::grid(&[x, x + 0.012], &refine(&[pi - angle(x), pi + angle(x)], 0.024),
            |d, th| fus_pt(d, th, 0.004), None), DARK, part);
    }
    // panel na grzbiecie za kokpitem: zaokrąglony prostokąt (linia styku) z małą anteną-płetwą w środku
    {
        let (x, z) = (tip + 3.72, 0.35);
        let th = fus_theta_z(x, z);
        let n = fus_n(x, th);
        let ex = (Vec3::X - n * n.x).normalize();
        let ez = ex.cross(n);
        let c = fus_pt(x, th, 0.002);
        let (hx, hz, r) = (0.32, 0.17, 0.06);
        let pts: Vec<Vec3> = [(1.0f32, 1.0f32, 0.0f32), (-1.0, 1.0, 90.0), (-1.0, -1.0, 180.0), (1.0, -1.0, 270.0)]
            .iter()
            .flat_map(|&(sx, sz, a0)| (0..=4).map(move |k| {
                let a = (a0 + k as f32 * 22.5).to_radians();
                (sx * (hx - r) + r * a.cos(), sz * (hz - r) + r * a.sin())
            }))
            .map(|(u, v)| c + ex * u + ez * v)
            .collect();
        for i in 0..pts.len() {
            m.add(&Piece::tube(pts[i], pts[(i + 1) % pts.len()], 0.004, 4), BELLY_SEAM, part);
        }
        let b = fus_pt(x, th, 0.0);
        m.add(&mast(b - n * 0.01 + ex * 0.04, b + n * 0.09 + ex * 0.08, ex, (0.09, 0.04), (0.012, 0.007)), ANT, part);
    }
    // owiewka anteny łączności satelitarnej (internet na pokładzie): płaski garb z kompozytu na grzbiecie za
    // skrzydłem, przed drzwiami 3 – tępy z przodu, dłuższy i łagodniejszy z tyłu; pod nim płaska antena
    // obracana silnikami w stronę satelity
    {
        let (xc, hf, hr, hw, h) = (4.0f32, 1.1f32, 1.7f32, 0.62f32, 0.36f32);
        let rs = refine(&[0.0, 0.6, 1.0], 0.06);
        let phis = refine(&[0.0, std::f32::consts::TAU], 0.1);
        m.add(
            &Piece::grid(&rs, &phis, |r, phi| {
                let (c, sn) = (phi.cos(), phi.sin());
                let x = xc + r * c * if c > 0.0 { hr } else { hf };
                let z = r * sn * hw;
                let e = (1.0 - r * r).max(0.0);
                let lift = 0.002 + h * e.sqrt() * crate::geom::smooth(0.0, 0.3, 1.0 - r);
                fus_pt(x, fus_theta_z(x, z.abs()) * z.signum(), lift)
            }, None),
            RADOME,
            part,
        );
    }
    // anteny łopatkowe na grzbiecie i pod kadłubem: opływowe płetwy wyrastające z poszycia, odchylone do tyłu
    // (wcześniej obrócone prostopadłościany – pod kadłubem wyglądały jak wiszące ciemne kwadraty)
    let fin = |m: &mut MeshBuilder, x: f32, th: f32, hgt: f32, chord: (f32, f32), thick: (f32, f32), mat: Mat| {
        let base = fus_pt(x, th, 0.0);
        let n = fus_n(x, th);
        let top = base + n * hgt + Vec3::X * hgt * 0.45;
        m.add(&mast(base - n * 0.02, top, Vec3::X, chord, thick), mat, part);
    };
    for x in [-21.5 - PF, -9.5, 0.5, 13.0 + PA] {
        fin(m, x, 0.0, 0.3, (0.22, 0.12), (0.02, 0.011), ANT);
    }
    for x in [-24.0 - PF, -20.5 - PF, 13.5 + PA] {
        fin(m, x, std::f32::consts::PI, 0.26, (0.2, 0.11), (0.02, 0.011), ANT);
    }
    // maszty odpływowe: małe płetwy pod kadłubem, mocniej odchylone do tyłu
    for x in [-19.5 - PF, 12.6 + PA] {
        fin(m, x, std::f32::consts::PI, 0.16, (0.12, 0.06), (0.016, 0.009), MAST);
    }
    // wloty powietrza do pakietów klimatyzacji: płaskie, zagłębione wloty pod owiewką centropłata
    for z in [0.95f32, -0.95] {
        for (xc, hx, hz, lift) in [(-6.6f32, 0.525f32, 0.13f32, 0.006f32), (-6.85, 0.25, 0.08, 0.01)] {
            let xs = refine(&[xc - hx, xc + hx], 0.1);
            let zs = refine(&[z - hz, z + hz], 0.05);
            m.add(&Piece::grid(&xs, &zs, |x, zz| Vec3::new(x, belly_y(x, zz) - lift, zz), None), INLET, part);
        }
    }
    // zawór wylotowy ciśnienia w kabinie: prostokątna klapka na spodzie tylnej części (prawa strona)
    let xo = 15.2 + PA;
    let tho = -(std::f32::consts::PI - 0.5);
    m.add(&Piece::grid(&refine(&[xo - 0.275, xo + 0.275], 0.05), &refine(&[tho - 0.07, tho + 0.07], 0.02), |x, th| fus_pt(x, th, 0.008), None), OUTFLOW, part);
    // linie łączeń sekcji kadłuba (obwodowe) – subtelne
    let ths = refine(&[-std::f32::consts::PI, std::f32::consts::PI], 0.06);
    for x in [-24.5 - PF, -6.2, 6.0 + PA, 21.0 + PA] {
        m.add(&Piece::grid(&[x - 0.015, x + 0.015], &ths, |x, th| fus_pt(x, th, 0.006), None), JOINT, part);
    }
    // łączenia paneli owiewki centropłata: wzdłużne i poprzeczne
    let bz = 0.15f32;
    let bx0 = 1.3 - 2.25;
    for z in [bz, -bz] {
        m.add(&Piece::grid(&refine(&[-12.5, bx0 - 0.1], 0.3), &[z - 0.0125, z + 0.0125], |x, zz| Vec3::new(x, belly_y(x, zz) - 0.012, zz), None), BELLY_SEAM, part);
    }
    for x in [-11.5f32, -7.5, -4.0, 6.0] {
        m.add(&Piece::grid(&[x - 0.0125, x + 0.0125], &refine(&[-2.6, 2.6], 0.1), |xx, z| Vec3::new(xx, belly_y(xx, z) - 0.012, z), None), BELLY_SEAM, part);
    }
}
