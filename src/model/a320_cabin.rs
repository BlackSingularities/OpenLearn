//! Kabina pasażerska i ładownie A320: podłoga, wykładzina ścian z otworami okien i drzwi, ściana kokpitu,
//! a pod podłogą ładownie: przednia, tylna i luzem, z kontenerami LD3-45. Wyposażenie kabiny (30 rzędów foteli
//! 3+3, schowki, sufit, kuchnie i toalety) rysuje `a320_cabfit`.
//!
//! Położenia: podłoga, rzędy foteli, schowki, kuchnie i toalety – pomiar własnego modelu autora (wnętrze
//! A320neo); kontenery LD3-45 i ładownie – dokumentacja Airbusa (podstawa kontenera 1,56 × 1,53 m, wysokość
//! 1,14 m; przednia ładownia 3 kontenery, tylna 4). Układ pomiarów (jak tabele w `a320.rs`).

use glam::Vec3;

use super::a320::{fus_row, pt, Part};
use super::a320_cabfit as fit;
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
pub const SEAT_Z: [f32; 3] = [0.49, 0.99, 1.49];
/// Schowki nad głową.
pub const BIN_X: (f32, f32) = (5.86, 28.18);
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
pub(crate) fn cube(c: (f32, f32, f32), h: (f32, f32, f32)) -> Vec<Piece> {
    Piece::cuboid(p(c.0, c.1, c.2), Vec3::new(h.0, h.1, h.2))
}

/// Zaokrąglony prostokąt w płaszczyźnie (x, y).
pub(crate) fn rrect(cx: f32, cy: f32, w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    rrect_n(cx, cy, w, h, r, 4)
}

/// To samo z `n` odcinkami na narożnik (duże, oglądane z bliska łuki).
pub(crate) fn rrect_n(cx: f32, cy: f32, w: f32, h: f32, r: f32, n: usize) -> Vec<(f32, f32)> {
    let (hx, hy) = (w * 0.5 - r, h * 0.5 - r);
    let mut v = Vec::new();
    for (k, (sx, sy)) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].into_iter().enumerate() {
        for i in 0..=n {
            let a = (k as f32 + i as f32 / n as f32) * std::f32::consts::FRAC_PI_2;
            v.push((cx + sx * hx + r * a.cos(), cy + sy * hy + r * a.sin()));
        }
    }
    v
}

/// Płaski wielokąt (x, y) położony na wykładzinie lewej ściany, odsunięty o `off` do środka kabiny.
pub(crate) fn on_wall(o: &[(f32, f32)], off: f32) -> Piece {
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
pub(crate) fn block(x0: f32, x1: f32, zin: f32, top: f32) -> Piece {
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
    let wins: Vec<f32> = WINDOWS.into_iter().filter(|&x| fit::has_window(x)).collect();
    breaks.extend(wins.iter().flat_map(|x| [x - fit::WIN_HOLE.0, x + fit::WIN_HOLE.0]));
    breaks.sort_by(f32::total_cmp);
    let xs = crate::geom::refine(&breaks, 0.4);

    // --- podłoga, ściany, sufit
    mesh.add(&Piece::grid(&xs, &lin(-1.0, 1.0, 12), |x, u| p(x, FLOOR, u * inner(x, FLOOR)), None), CARPET, cabin);
    let mut ys = lin(FLOOR, CEIL, 16);
    ys.retain(|y| holes.iter().all(|h| (y - h.3).abs() > 0.05));
    ys.extend(holes.iter().map(|h| h.3));
    ys.extend([fit::WIN_Y - fit::WIN_HOLE.1, fit::WIN_Y + fit::WIN_HOLE.1]);
    ys.sort_by(f32::total_cmp);
    ys.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    let door = |x: f32, y: f32| holes.iter().any(|h| x > h.0 && x < h.1 && y < h.3) || ((y - fit::WIN_Y).abs() < fit::WIN_HOLE.1 && wins.iter().any(|w| (x - w).abs() < fit::WIN_HOLE.0));
    let wall = Piece::grid(&xs, &ys, |x, y| p(x, y, inner(x, y)), Some(&door));
    both(mesh, &wall, LINING, cabin);
    // ściana kokpitu z drzwiami i tylna przegroda
    for x in [X0, X1] {
        let w = Piece::grid(&lin(-1.0, 1.0, 10), &lin(FLOOR, CEIL, 10), |u, y| p(x, y, u * inner(x, y)), None);
        mesh.add(&w, LINING, cabin);
    }
    fit::add(mesh);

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

    /// Szkielet, przewody i osprzęt kadłuba nie wystają do kabiny przez wykładzinę, sufit ani schowki.
    #[test]
    fn nothing_pokes_into_the_cabin() {
        use super::super::a320::{node, Plane, DX, DY};
        let m = Plane::build().mesh;
        let own = [Part::Cabin.id(), Part::Doors.id()];
        let mut seen = std::collections::BTreeMap::new();
        for t in m.idx.chunks(3) {
            let v = &m.verts[t[0] as usize];
            if node::of(v.part) != 0 || own.contains(&(v.part & 0xff)) {
                continue;
            }
            let v3 = [0, 1, 2].map(|k| Vec3::from(m.verts[t[k] as usize].pos) - Vec3::new(DX, DY, 0.0));
            for c in [v3[0], v3[1], v3[2], (v3[0] + v3[1] + v3[2]) / 3.0] {
                // szczeliny nawiewu nad schowkami celowo widać z kabiny
                if c.y > 5.62 && c.z.abs() > 0.87 {
                    continue;
                }
                // między kuchniami i toaletami wolny ma być korytarz
                let hall = c.z.abs() < 0.39 && (fit::COCKPIT_DOOR..30.2).contains(&c.x);
                if (hall || (5.0..28.2).contains(&c.x)) && c.y > FLOOR + 0.17 && c.y < super::super::a320_cabfit::ceiling(c.x) - 0.01 && c.z.abs() < inner(c.x, c.y) - 0.004 {
                    let e = seen.entry((v.part & 0xff, v.col)).or_insert((0, c, c));
                    e.0 += 1;
                    e.1 = e.1.min(c);
                    e.2 = e.2.max(c);
                }
            }
        }
        let bad: String = seen.iter().map(|((p, col), (n, a, b))| format!("część {p} kolor {col:02x?}: {n} punktów, {a:.2} – {b:.2}\n")).collect();
        assert!(bad.is_empty(), "w kabinie:\n{bad}");
    }

    #[test]
    fn containers_appear_one_by_one() {
        let (f0, a0) = cargo_limits(0.0);
        let (f1, a1) = cargo_limits(1.0);
        assert!(f0 < pt(FWD_CANS[0], 0.0, 0.0).x && a0 > pt(27.95, 0.0, 0.0).x);
        assert!(f1 > pt(FWD_CANS[2] + CAN_L, 0.0, 0.0).x && a1 < pt(AFT_CANS[0], 0.0, 0.0).x);
    }
}
