//! Kabina pasażerska i ładownie A320: podłoga, wykładzina ścian z oknami, sufit, schowki nad głową,
//! 30 rzędów foteli 3+3, kuchnie i toalety przy drzwiach, ściana kokpitu z drzwiami, a pod podłogą ładownie:
//! przednia, tylna i luzem, z kontenerami LD3-45.
//!
//! Położenia: podłoga, rzędy foteli, schowki, kuchnie i toalety – pomiar własnego modelu autora (wnętrze
//! A320neo); kontenery LD3-45 i ładownie – dokumentacja Airbusa (podstawa kontenera 1,56 × 1,53 m, wysokość
//! 1,14 m; przednia ładownia 3 kontenery, tylna 4). Układ pomiarów (jak tabele w `a320.rs`).

use glam::Vec3;

use super::a320::{fus_row, pt, Part};
use super::a320_skin::WINDOWS;
use crate::geom::{lin, Mat, MeshBuilder, Piece, F_CARGO};

/// Podłoga kabiny, sufit, wnętrze kadłuba od – do (ściana kokpitu, tylna przegroda ciśnieniowa).
pub const FLOOR: f32 = 3.52;
pub const CEIL: f32 = 5.80;
pub const X0: f32 = 3.62;
const X1: f32 = 31.30;
/// Grubość ściany (poszycie, wręgi, izolacja, wykładzina).
const WALL: f32 = 0.10;
/// Tylne krawędzie oparć 30 rzędów (pomiar; większy odstęp przy wyjściach nad skrzydłem).
pub const ROWS: [f32; 30] = [
    6.75, 7.45, 8.20, 9.05, 9.75, 10.50, 11.20, 11.90, 12.65, 13.35, 14.10, 15.00, 15.85, 16.60, 17.30, 18.05, 18.75, 19.45, 20.20, 20.95, 21.65, 22.40, 23.10,
    23.80, 24.55, 25.25, 26.00, 26.70, 27.40, 28.15,
];
/// Środki foteli w trójce (|z|): przy przejściu, środkowy, przy oknie.
const SEAT_Z: [f32; 3] = [0.49, 0.99, 1.49];
/// Schowki nad głową.
const BIN_X: (f32, f32) = (5.86, 28.18);
/// Ładownie: podłoga i strop, przednia, tylna, luzem (x od – do).
pub const HOLD_FLOOR: f32 = 2.18;
const HOLD_TOP: f32 = 3.38;
pub const HOLDS: [(f32, f32); 3] = [(7.0, 11.8), (19.85, 26.15), (26.15, 27.95)];
/// Kontenery: początki (x), długość.
pub(crate) const FWD_CANS: [f32; 3] = [7.10, 8.66, 10.22];
pub(crate) const AFT_CANS: [f32; 4] = [19.95, 21.51, 23.07, 24.63];
pub(crate) const CAN_L: f32 = 1.53;

const CARPET: Mat = Mat::new(0x39404d, 0.1);
const LINING: Mat = Mat::new(0xe9e7e1, 0.35);
const CEILING: Mat = Mat::new(0xf3f2ee, 0.3);
const PANE: Mat = Mat::emit(0x9db9d2);
const FRAME: Mat = Mat::new(0xd5d3cc, 0.4);
const FABRIC: Mat = Mat::new(0x27467a, 0.15);
const COVER: Mat = Mat::new(0xd8d4ca, 0.2);
const PLASTIC: Mat = Mat::new(0x3a3e45, 0.35);
const STEEL: Mat = Mat::metal(0x9ba1a8, 0.5);
const GLOW: Mat = Mat::emit(0xfff1d8);
const GALLEY: Mat = Mat::metal(0xb9bec4, 0.55);
const CART: Mat = Mat::metal(0x8f969e, 0.45);
const HOLD_LINING: Mat = Mat::new(0xc4bdab, 0.25);
const ROLLER: Mat = Mat::metal(0x6c7177, 0.5);
const CAN: Mat = Mat::metal(0xb9bdc2, 0.5);
const CAN_EDGE: Mat = Mat::metal(0x7b8188, 0.5);
const BAGS: [Mat; 4] = [Mat::new(0x23262b, 0.3), Mat::new(0x7a2e2a, 0.3), Mat::new(0x2f4d6b, 0.3), Mat::new(0x5b5e43, 0.3)];

/// Półszerokość wnętrza kadłuba na wysokości `y` (bez owiewki, z odjętą grubością ściany).
pub fn inner(x: f32, y: f32) -> f32 {
    let [top, bot, hw, yw, nu, nl] = fus_row(x);
    let (r, n) = if y >= yw { ((y - yw) / (top - WALL - yw), nu) } else { ((yw - y) / (yw - bot - WALL), nl) };
    let r = r.clamp(0.0, 1.0);
    (hw - WALL) * (1.0 - r.powf(n)).max(0.0).powf(1.0 / n)
}

fn p(x: f32, y: f32, z: f32) -> Vec3 {
    pt(x, y, z)
}

/// Prostopadłościan w układzie pomiarów: środek i połowy wymiarów.
fn cube(c: (f32, f32, f32), h: (f32, f32, f32)) -> Vec<Piece> {
    Piece::cuboid(p(c.0, c.1, c.2), Vec3::new(h.0, h.1, h.2))
}

/// Zaokrąglony prostokąt w płaszczyźnie (x, y).
fn rrect(cx: f32, cy: f32, w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    let (hx, hy) = (w * 0.5 - r, h * 0.5 - r);
    let mut v = Vec::new();
    for (k, (sx, sy)) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].into_iter().enumerate() {
        for i in 0..=4 {
            let a = (k as f32 + i as f32 / 4.0) * std::f32::consts::FRAC_PI_2;
            v.push((cx + sx * hx + r * a.cos(), cy + sy * hy + r * a.sin()));
        }
    }
    v
}

/// Płaski wielokąt (x, y) położony na wykładzinie lewej ściany, odsunięty o `off` do środka kabiny.
fn on_wall(o: &[(f32, f32)], off: f32) -> Piece {
    let n = o.len() as f32;
    let c = o.iter().fold((0.0, 0.0), |s, q| (s.0 + q.0 / n, s.1 + q.1 / n));
    let rows: Vec<Vec<Vec3>> = (0..=3)
        .map(|k| {
            let s = k as f32 / 3.0;
            o.iter()
                .map(|&(x, y)| {
                    let (x, y) = (c.0 + (x - c.0) * s, c.1 + (y - c.1) * s);
                    p(x, y, inner(x, y) - off)
                })
                .collect()
        })
        .collect();
    Piece::loft(&rows, false)
}

/// Zabudowa dopasowana do ściany (kuchnia, toaleta): od x0 do x1, od |z| = zin do ściany, od podłogi do `top`.
fn block(x0: f32, x1: f32, zin: f32, top: f32) -> Piece {
    let ring = |x: f32| {
        let ys: Vec<f32> = lin(FLOOR, top, 10).into_iter().filter(|&y| inner(x, y) - 0.02 > zin).collect();
        let yt = *ys.last().unwrap_or(&FLOOR);
        let mut r = vec![p(x, FLOOR, zin), p(x, FLOOR, zin)];
        for &y in &ys {
            r.push(p(x, y, inner(x, y) - 0.02));
        }
        r.push(p(x, yt, zin));
        r.push(p(x, yt, zin));
        r
    };
    let rows = vec![ring(x0), ring(x0), ring(x1), ring(x1)];
    // pierwsza i ostatnia para pierścieni – ostra krawędź przy zaślepkach
    Piece::loft(&rows, true)
}

/// Jedna trójka foteli (lewa strona), tylna krawędź oparcia w x = 0.
fn triple() -> Vec<(Piece, Mat)> {
    let mut v: Vec<(Piece, Mat)> = Vec::new();
    let tilt = 0.19f32; // pochylenie oparcia (rad)
    for &z in &SEAT_Z {
        for q in cube((-0.37, 3.99, z), (0.23, 0.05, 0.215)) {
            v.push((q, FABRIC));
        }
        // oparcie: płyta obrócona wokół dolnej krawędzi
        let back = |c: (f32, f32, f32), h: (f32, f32, f32), m: Mat, v: &mut Vec<(Piece, Mat)>| {
            for q in cube(c, h) {
                let pivot = p(-0.12, 4.02, 0.0);
                v.push((q.transformed(|w| pivot + glam::Quat::from_rotation_z(-tilt) * (w - pivot)), m));
            }
        };
        back((-0.10, 4.40, z), (0.045, 0.37, 0.215), FABRIC, &mut v);
        back((-0.155, 4.62, z), (0.012, 0.13, 0.2), COVER, &mut v);
        back((-0.05, 4.38, z), (0.012, 0.33, 0.2), PLASTIC, &mut v);
    }
    // podłokietniki i rama
    for z in [0.25f32, 0.74, 1.24, 1.735] {
        for q in cube((-0.33, 4.19, z), (0.21, 0.025, 0.025)) {
            v.push((q, PLASTIC));
        }
        v.push((Piece::tube(p(-0.15, 3.96, z), p(-0.17, 4.18, z), 0.015, 6), PLASTIC));
    }
    for z in [0.62f32, 1.36] {
        v.push((Piece::tube(p(-0.52, FLOOR, z), p(-0.45, 3.9, z), 0.022, 8), STEEL));
        v.push((Piece::tube(p(-0.12, FLOOR, z), p(-0.22, 3.9, z), 0.022, 8), STEEL));
    }
    for x in [-0.5f32, -0.2] {
        v.push((Piece::tube(p(x, 3.91, 0.26), p(x, 3.91, 1.73), 0.022, 8), STEEL));
    }
    v
}

/// Kontener LD3-45 (z obciętymi górnymi narożnikami pod obrys kadłuba): od x do x + CAN_L.
pub(crate) fn container(x: f32) -> Vec<(Piece, Mat)> {
    let y0 = HOLD_FLOOR + 0.03;
    let sec = [(0.78f32, y0), (0.78, y0), (1.16, y0 + 0.45), (1.16, y0 + 0.45), (1.16, y0 + 1.13), (1.16, y0 + 1.13)];
    let ring = |x: f32| -> Vec<Vec3> {
        let mut r: Vec<Vec3> = sec.iter().map(|&(z, y)| p(x, y, -z)).collect();
        r.extend(sec.iter().rev().map(|&(z, y)| p(x, y, z)));
        r
    };
    let body = Piece::loft(&[ring(x + 0.01), ring(x + 0.01), ring(x + CAN_L - 0.01), ring(x + CAN_L - 0.01)], true);
    let mut v = vec![(body, CAN)];
    // listwy na krawędziach i drzwi (płachta) od strony burty
    for k in [x + 0.02, x + CAN_L - 0.02] {
        v.push((Piece::tube(p(k, y0 + 1.135, -1.16), p(k, y0 + 1.135, 1.16), 0.02, 6), CAN_EDGE));
        v.push((Piece::tube(p(k, y0, -0.78), p(k, y0, 0.78), 0.02, 6), CAN_EDGE));
    }
    v.push((Piece::grid(&[x + 0.12, x + CAN_L - 0.12], &[0.05, 0.95], |xx, t| p(xx, y0 + 0.08 + t * 0.98, -1.165), None), Mat::new(0x2d5f8c, 0.3)));
    v
}

pub fn add(mesh: &mut MeshBuilder) {
    let cabin = Part::Cabin.id();
    let hold = Part::Hold.id();
    let both = |mesh: &mut MeshBuilder, q: &Piece, m: Mat, part: u32| {
        mesh.add(q, m, part);
        mesh.add(&q.mirrored_z(), m, part);
    };
    // otwory drzwi w wykładzinie (krawędzie otworu w poszyciu)
    let holes = super::a320_doors::skin_holes();
    let mut breaks = vec![X0, BIN_X.0, BIN_X.1, X1];
    breaks.extend(holes.iter().flat_map(|h| [h.0, h.1]));
    breaks.sort_by(f32::total_cmp);
    let xs = crate::geom::refine(&breaks, 0.4);

    // --- podłoga, ściany, sufit
    mesh.add(&Piece::grid(&xs, &lin(-1.0, 1.0, 12), |x, u| p(x, FLOOR, u * inner(x, FLOOR)), None), CARPET, cabin);
    let mut ys = lin(FLOOR, CEIL, 16);
    ys.retain(|y| holes.iter().all(|h| (y - h.3).abs() > 0.05));
    ys.extend(holes.iter().map(|h| h.3));
    ys.sort_by(f32::total_cmp);
    ys.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    let door = |x: f32, y: f32| holes.iter().any(|h| x > h.0 && x < h.1 && y < h.3);
    let wall = Piece::grid(&xs, &ys, |x, y| p(x, y, inner(x, y)), Some(&door));
    both(mesh, &wall, LINING, cabin);
    mesh.add(&Piece::grid(&xs, &lin(-1.0, 1.0, 10), |x, u| p(x, CEIL, u * inner(x, CEIL)), None), CEILING, cabin);
    // ściana kokpitu z drzwiami i tylna przegroda
    for (x, s) in [(X0, 1.0f32), (X1, -1.0)] {
        let w = Piece::grid(&lin(-1.0, 1.0, 10), &lin(FLOOR, CEIL, 10), |u, y| p(x, y, u * inner(x, y)), None);
        mesh.add(&w, LINING, cabin);
        if s > 0.0 {
            for q in cube((x + 0.03, 4.55, 0.0), (0.02, 1.0, 0.4)) {
                mesh.add(&q, Mat::new(0xbfc3c8, 0.4), cabin);
            }
        }
    }
    // okna w wykładzinie: ramka i jasna szyba
    for x in WINDOWS {
        both(mesh, &on_wall(&rrect(x, 4.57, 0.34, 0.47, 0.13), 0.004), FRAME, cabin);
        both(mesh, &on_wall(&rrect(x, 4.57, 0.25, 0.36, 0.1), 0.008), PANE, cabin);
    }
    // drzwi od środka – na skrzydle drzwi (`a320_doors`)

    // --- schowki nad głową: dno od ściany do krawędzi, wypukła klapa, górą do sufitu
    let bx = crate::geom::refine(&[BIN_X.0, BIN_X.1], 0.5);
    let ring = |x: f32| -> Vec<Vec3> {
        let zw = |y: f32| inner(x, y) - 0.01;
        vec![
            p(x, 5.06, zw(5.06)),
            p(x, 5.06, zw(5.06)),
            p(x, 5.11, 0.97),
            p(x, 5.11, 0.97),
            p(x, 5.38, 0.935),
            p(x, 5.62, 0.945),
            p(x, CEIL - 0.01, 0.99),
            p(x, CEIL - 0.01, 0.99),
            p(x, CEIL - 0.01, zw(CEIL - 0.01)),
            p(x, CEIL - 0.01, zw(CEIL - 0.01)),
        ]
    };
    let rows: Vec<Vec<Vec3>> = bx.iter().map(|&x| ring(x)).collect();
    both(mesh, &Piece::loft(&rows, true), LINING, cabin);
    // podziały klap co ~1,4 m, zamki, panel nad fotelami (światła do czytania) i listwa świetlna
    let n = ((BIN_X.1 - BIN_X.0) / 1.4).round() as usize;
    for k in 0..=n {
        let x = BIN_X.0 + (BIN_X.1 - BIN_X.0) * k as f32 / n as f32;
        let seam = Piece::grid(&[x - 0.006, x + 0.006], &lin(0.0, 1.0, 5), |xx, t| {
            let (y, z) = (5.12 + 0.66 * t, 0.966 - 0.03 * (t * std::f32::consts::PI).sin() + 0.015 * t);
            p(xx, y, z - 0.004)
        }, None);
        both(mesh, &seam, Mat::new(0xb4b5b0, 0.3), cabin);
        if k < n {
            let xm = x + (BIN_X.1 - BIN_X.0) / n as f32 * 0.5;
            for q in cube((xm, 5.70, 0.95), (0.1, 0.018, 0.012)) {
                both(mesh, &q, PLASTIC, cabin);
            }
        }
    }
    both(mesh, &Piece::grid(&bx, &[1.12, 1.5], |x, z| p(x, 5.055, z), None), Mat::new(0xd9d7d0, 0.3), cabin);
    for &xb in &ROWS {
        for z in [1.0f32, 1.5] {
            both(mesh, &Piece::cylinder(p(xb - 0.45, 5.05, z), Vec3::Y, 0.03, 0.006, 10), GLOW, cabin);
        }
    }
    both(mesh, &Piece::grid(&bx, &[0.0, 1.0], |x, t| p(x, CEIL - 0.015, 1.0 + t * 0.07), None), GLOW, cabin);

    // --- fotele
    let t = triple();
    for &xb in &ROWS {
        for (q, m) in &t {
            let r = q.transformed(|w| w + Vec3::X * xb);
            both(mesh, &r, *m, cabin);
        }
    }
    // ścianka przed pierwszym rzędem
    let part_wall = |x: f32| Piece::grid(&lin(0.42, 1.0, 6), &lin(FLOOR, 5.05, 6), |u, y| p(x, y, 0.42 + (inner(x, y) - 0.42) * (u - 0.42) / 0.58), None);
    both(mesh, &part_wall(5.70), LINING, cabin);

    // --- kuchnie i toalety: z przodu toaleta po lewej i kuchnia po prawej, z tyłu dwie toalety i kuchnia
    mesh.add(&block(3.66, 4.70, 0.40, 5.70), LINING, cabin);
    mesh.add(&block(3.66, 4.70, 0.40, 5.70).mirrored_z(), GALLEY, cabin);
    both(mesh, &block(28.22, 29.24, 0.40, 5.70), LINING, cabin);
    let aft = Piece::loft(
        &[30.22f32, 30.22, 31.26, 31.26]
            .iter()
            .map(|&x| {
                let ys: Vec<f32> = lin(FLOOR, 5.70, 12);
                let mut r = Vec::new();
                for &y in &ys {
                    r.push(p(x, y, -(inner(x, y) - 0.02)));
                }
                for &y in ys.iter().rev() {
                    r.push(p(x, y, inner(x, y) - 0.02));
                }
                r
            })
            .collect::<Vec<_>>(),
        true,
    );
    mesh.add(&aft, GALLEY, cabin);
    // wózki (trolleys) i piekarniki na frontach kuchni, drzwi toalet ze znakiem
    for (x, s, z0, z1) in [(4.71f32, 1.0f32, -1.45f32, -0.45f32), (30.21, -1.0, -1.25, 1.25)] {
        let nc = ((z1 - z0) / 0.33) as usize;
        for k in 0..nc {
            let z = z0 + 0.165 + k as f32 * 0.33;
            for q in cube((x + 0.012 * s, 4.06, z), (0.01, 0.5, 0.15)) {
                mesh.add(&q, CART, cabin);
            }
            for q in cube((x + 0.012 * s, 4.95, z), (0.01, 0.12, 0.14)) {
                mesh.add(&q, PLASTIC, cabin);
            }
        }
    }
    for (x, z) in [(4.71f32, 0.85f32), (28.21, 0.85), (28.21, -0.85)] {
        let s = if x < 5.0 { 1.0 } else { -1.0 };
        for q in cube((x + 0.012 * s, 4.45, z), (0.01, 0.92, 0.3)) {
            mesh.add(&q, Mat::new(0xdcdad4, 0.4), cabin);
        }
        mesh.add(&Piece::cylinder(p(x + 0.03 * s, 5.2, z), Vec3::X, 0.04, 0.01, 10), Mat::emit(0x7ed06a), cabin);
    }

    // --- ładownie: wykładzina dopasowana do kadłuba, rolki w podłodze, kontenery i bagaż luzem
    for (x0, x1) in HOLDS {
        let ring = |x: f32| -> Vec<Vec3> {
            let ys = lin(HOLD_FLOOR, HOLD_TOP, 8);
            let l = |y: f32| p(x, y, -inner(x, y));
            let r = |y: f32| p(x, y, inner(x, y));
            let mut v = vec![l(HOLD_FLOOR)];
            v.extend(ys.iter().map(|&y| l(y)));
            v.push(l(HOLD_TOP));
            v.push(r(HOLD_TOP));
            v.extend(ys.iter().rev().map(|&y| r(y)));
            v.push(r(HOLD_FLOOR));
            v
        };
        let rows: Vec<Vec<Vec3>> = [x0, x0].iter().chain(crate::geom::refine(&[x0, x1], 0.5).iter()).chain([x1, x1].iter()).map(|&x| ring(x)).collect();
        mesh.add(&Piece::loft(&rows, true), HOLD_LINING, hold);
        for z in [-0.55f32, -0.2, 0.2, 0.55] {
            mesh.add(&Piece::tube(p(x0 + 0.05, HOLD_FLOOR + 0.012, z), p(x1 - 0.05, HOLD_FLOOR + 0.012, z), 0.012, 6), ROLLER, hold);
        }
    }
    for x in FWD_CANS.into_iter().chain(AFT_CANS) {
        for (q, m) in container(x) {
            mesh.add(&q, m, hold | F_CARGO);
        }
    }
    // bagaż luzem w małej ładowni za tylną
    let mut k = 0;
    for (i, x) in lin(26.35, 27.6, 4).into_iter().enumerate() {
        for (j, z) in [-0.55f32, -0.05, 0.45].into_iter().enumerate() {
            let h = 0.12 + 0.04 * ((i + j) % 3) as f32;
            for q in cube((x, HOLD_FLOOR + h + 0.01, z), (0.17, h, 0.24)) {
                mesh.add(&q, BAGS[k % 4], hold | F_CARGO);
            }
            k += 1;
        }
    }
}

/// Granice widoczności kontenerów dla shadera (przednia ładownia: widoczne x < pierwsza, tylna: x > druga),
/// `load` – 0 puste ładownie, 1 załadowane. Kontenery pojawiają się po jednym (przednia od przodu, tylna od tyłu).
pub fn cargo_limits(load: f32) -> (f32, f32) {
    let l = load.clamp(0.0, 1.0);
    let f = (l * FWD_CANS.len() as f32 + 0.001).floor() as usize;
    let a = (l * (AFT_CANS.len() + 1) as f32 + 0.001).floor() as usize;
    let fwd = if f == 0 { FWD_CANS[0] - 0.1 } else { FWD_CANS[f - 1] + CAN_L + 0.02 };
    // tylna: najpierw bagaż luzem, potem kontenery od tyłu
    let aft = if a == 0 { 28.0 } else if a == 1 { 26.2 } else { AFT_CANS[AFT_CANS.len() + 1 - a] - 0.02 };
    (pt(fwd, 0.0, 0.0).x, pt(aft, 0.0, 0.0).x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cabin_fits_inside_fuselage() {
        // fotel przy oknie mieści się przy ścianie, schowek nad przejściem zostawia ok. 1,9 m wysokości
        assert!(inner(15.0, 4.2) > 1.49 + 0.25, "{}", inner(15.0, 4.2));
        assert!(5.11 - FLOOR > 1.55);
        // kontener mieści się w ładowni (górny narożnik w obrysie)
        for x in [7.1f32, 11.7, 19.9, 26.1] {
            assert!(inner(x, HOLD_FLOOR + 1.16) > 1.17, "x {x}: {}", inner(x, HOLD_FLOOR + 1.16));
            assert!(inner(x, HOLD_FLOOR + 0.03) > 0.79, "x {x}: {}", inner(x, HOLD_FLOOR + 0.03));
        }
        // rzędy co 0,7–0,9 m
        for w in ROWS.windows(2) {
            assert!((0.68..0.92).contains(&(w[1] - w[0])));
        }
    }

    #[test]
    fn containers_appear_one_by_one() {
        let (f0, a0) = cargo_limits(0.0);
        let (f1, a1) = cargo_limits(1.0);
        assert!(f0 < pt(FWD_CANS[0], 0.0, 0.0).x && a0 > pt(27.95, 0.0, 0.0).x);
        assert!(f1 > pt(FWD_CANS[2] + CAN_L, 0.0, 0.0).x && a1 < pt(AFT_CANS[0], 0.0, 0.0).x);
    }
}
