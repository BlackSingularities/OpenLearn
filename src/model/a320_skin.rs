//! Poszycie A320: okna kabiny i kokpitu, drzwi pasażerskie, wyjścia nad skrzydłem i luki ładowni.
//! Każdy element to łata dopasowana do kształtu kadłuba (pierścienie obrysu zwężane do środka – łata leży
//! na zakrzywionym poszyciu, nie przecina go cięciwą).
//!
//! Położenia: okna i wyjścia nad skrzydłem – pomiar własnego modelu autora (rozstaw okien 0,535 m);
//! wymiary drzwi i luków – dokumentacja lotniskowa Airbusa (drzwi pasażerskie 0,81 × 1,85 m, wyjścia
//! awaryjne typu III 0,51 × 0,91 m, luki ładowni 1,82 × 1,24 m, luk ładowni tylnej części 0,95 × 0,77 m).

use std::f32::consts::{FRAC_PI_2, PI};

use glam::{Mat4, Vec3};

use super::a320::{fus_point, fus_row, hinge, node, pt, Part, PlaneState, PAINT};
use crate::geom::{Mat, MeshBuilder, Piece, F_ONESIDE};

/* ------------------------------------------------------------------ punkty poszycia */

/// Punkt poszycia lewej burty dla parametru obrysu `t` (0 – grzbiet, π – spód), układ programu.
fn surf(x: f32, t: f32) -> Vec3 {
    let (y, z) = fus_point(x, t);
    pt(x, y, z)
}

fn normal(x: f32, t: f32) -> Vec3 {
    let e = 0.01;
    let n = (surf(x, t + e) - surf(x, t - e)).cross(surf(x + e, t) - surf(x - e, t)).normalize_or(Vec3::Z);
    let (y, z) = fus_point(x, t);
    let out = Vec3::new(0.0, y - fus_row(x)[3], z);
    if n.dot(out) < 0.0 {
        -n
    } else {
        n
    }
}

/// Bisekcja parametru obrysu: `f` maleje od grzbietu do spodu.
fn solve_t(f: impl Fn(f32) -> f32, target: f32) -> f32 {
    let (mut lo, mut hi) = (0.0f32, PI);
    for _ in 0..28 {
        let m = 0.5 * (lo + hi);
        if f(m) > target {
            lo = m
        } else {
            hi = m
        }
    }
    0.5 * (lo + hi)
}

/// Punkt i normalna poszycia lewej burty na wysokości `y` (układ pomiarów) w miejscu `x`.
pub fn at_height(x: f32, y: f32) -> (Vec3, Vec3) {
    let t = solve_t(|t| fus_point(x, t).0, y);
    (surf(x, t), normal(x, t))
}

/// Punkt i normalna poszycia lewej burty pod kątem `deg` od pionu (mierzonym od osi przekroju).
pub fn at_angle(x: f32, deg: f32) -> (Vec3, Vec3) {
    let yw = fus_row(x)[3];
    let t = solve_t(
        |t| {
            let (y, z) = fus_point(x, t);
            -z.atan2(y - yw).to_degrees()
        },
        -deg,
    );
    (surf(x, t), normal(x, t))
}

/// Zaokrąglony prostokąt (środek, szerokość, wysokość, promień narożników) – obrys w płaszczyźnie (x, v).
pub(crate) fn rrect(cx: f32, cy: f32, w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    let r = r.min(w * 0.5).min(h * 0.5);
    let (hx, hy) = (w * 0.5 - r, h * 0.5 - r);
    let mut v = Vec::new();
    for (k, (sx, sy)) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].into_iter().enumerate() {
        let a0 = k as f32 * FRAC_PI_2;
        for i in 0..=5 {
            let a = a0 + i as f32 / 5.0 * FRAC_PI_2;
            v.push((cx + sx * hx + r * a.cos(), cy + sy * hy + r * a.sin()));
        }
    }
    densify(&v, 0.08)
}

pub(crate) fn densify(v: &[(f32, f32)], step: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for i in 0..v.len() {
        let (a, b) = (v[i], v[(i + 1) % v.len()]);
        let n = (((b.0 - a.0).hypot(b.1 - a.1)) / step).ceil().max(1.0) as usize;
        for k in 0..n {
            let t = k as f32 / n as f32;
            out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    out
}

/// Łata na poszyciu: obrys w przestrzeni (x, v), odwzorowanie `map` na punkt i normalną, odsunięcie `off`.
pub(crate) fn patch(outline: &[(f32, f32)], map: &dyn Fn(f32, f32) -> (Vec3, Vec3), off: f32) -> Piece {
    let n = outline.len() as f32;
    let c = outline.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0 / n, s.1 + p.1 / n));
    let rows: Vec<Vec<Vec3>> = (0..=6)
        .map(|k| {
            let s = k as f32 / 6.0;
            outline
                .iter()
                .map(|&(x, v)| {
                    let (p, nn) = map(c.0 + (x - c.0) * s, c.1 + (v - c.1) * s);
                    p + nn * off
                })
                .collect()
        })
        .collect();
    Piece::loft(&rows, false)
}

pub(crate) fn by_height(x: f32, y: f32) -> (Vec3, Vec3) {
    at_height(x, y)
}
fn by_angle(x: f32, d: f32) -> (Vec3, Vec3) {
    at_angle(x, d)
}

/// Obrys powiększony o `d` (szczelina wokół drzwi).
pub(crate) fn grow(c: (f32, f32, f32, f32, f32), d: f32) -> Vec<(f32, f32)> {
    rrect(c.0, c.1, c.2 + 2.0 * d, c.3 + 2.0 * d, c.4 + d)
}

/* ------------------------------------------------------------------ dane */

/// Środki okien kabiny (x, układ pomiarów) – lewa i prawa burta jednakowo, razem z oknami w wyjściach
/// nad skrzydłem (14,10 i 14,95).
pub const WINDOWS: [f32; 43] = [
    6.14, 6.68, 7.22, 7.76, 8.29, 8.83, 9.37, 9.90, 10.45, 10.99, 11.53, 12.07, 12.61, 13.16, 13.69, 14.10, 14.52, 14.95, 15.37, 16.01, 16.55, 17.09, 17.64, 18.17, 18.71,
    19.25, 19.80, 20.30, 20.85, 21.38, 21.93, 22.47, 23.01, 23.55, 24.08, 24.62, 25.17, 25.71, 26.25, 26.79, 27.33, 27.87, 28.40,
];
pub(crate) const WINDOW_Y: f32 = 4.57;
pub(crate) const WINDOW_W: f32 = 0.24;
pub(crate) const WINDOW_H: f32 = 0.34;

/// Drzwi i luki: (x, y środka, szerokość, wysokość, promień narożników) w układzie pomiarów.
/// Próg drzwi pasażerskich na poziomie podłogi kabiny (3,52 m; ok. 3,4 m nad płytą jak w danych lotniskowych).
pub const DOOR_FWD: (f32, f32, f32, f32, f32) = (5.15, 4.45, 0.81, 1.85, 0.2);
pub const DOOR_AFT: (f32, f32, f32, f32, f32) = (29.75, 4.45, 0.81, 1.85, 0.2);
/// Okienko drzwi: środek nad środkiem drzwi (m).
pub const WIN_DY: f32 = 0.20;
pub const EXITS: [(f32, f32, f32, f32, f32); 2] = [(14.10, 4.45, 0.51, 0.91, 0.12), (14.95, 4.45, 0.51, 0.91, 0.12)];
pub const CARGO: [(f32, f32, f32, f32, f32); 3] = [(8.85, 2.78, 1.82, 1.24, 0.12), (24.0, 2.80, 1.82, 1.24, 0.12), (27.15, 2.95, 0.95, 0.77, 0.1)];

/// Okna kokpitu: wielokąty w przestrzeni (x, kąt od pionu w stopniach) – szyba przednia i dwa okna boczne
/// (narożniki z modelu „Airbus A320-200”, Dlourine, CC BY 4.0).
pub const COCKPIT: [[(f32, f32); 4]; 3] = [
    [(1.43, 2.8), (1.82, 2.8), (2.26, 30.4), (1.84, 44.6)],
    [(1.93, 47.7), (2.30, 33.4), (2.65, 41.8), (2.62, 65.7)],
    [(2.76, 42.6), (3.30, 52.7), (3.32, 71.2), (2.76, 67.5)],
];

/// Czy punkt (x, kąt od pionu w stopniach) leży w oknie kokpitu zmniejszonym do `k` (wokół środka okna).
pub fn in_cockpit_window(x: f32, deg: f32, k: f32) -> bool {
    COCKPIT.iter().any(|w| {
        let c = w.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0 / 4.0, s.1 + p.1 / 4.0));
        let q: Vec<(f32, f32)> = w.iter().map(|&(a, b)| (c.0 + (a - c.0) * k, c.1 + (b - c.1) * k)).collect();
        // wielokąt wypukły: punkt po tej samej stronie każdej krawędzi (x i kąt w porównywalnej skali)
        let s = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0) * (deg - a.1) / 100.0 - (b.1 - a.1) / 100.0 * (x - a.0);
        let v: Vec<f32> = (0..4).map(|i| s(q[i], q[(i + 1) % 4])).collect();
        v.iter().all(|&t| t > 0.0) || v.iter().all(|&t| t < 0.0)
    })
}

/// Węzły drzwi: pasażerskie L1, L2, R1, R2 (R – lustrzane), luki ładowni (prawa burta).
pub const N_DOOR: u32 = 70;
pub const N_CARGO: u32 = 74;

const GLASS: Mat = Mat::new(0x1b2128, 0.93);
pub(crate) const GAP: Mat = Mat::new(0x30343a, 0.3);
pub(crate) const HOLE: Mat = Mat::new(0x15171a, 0.1);

/* ------------------------------------------------------------------ budowa */

pub fn add(mesh: &mut MeshBuilder) {
    let part = Part::Fuselage.id();
    let doors = Part::Doors.id();
    let both = |mesh: &mut MeshBuilder, p: &Piece, m: Mat, part: u32| {
        mesh.add(p, m, part);
        mesh.add(&p.mirrored_z(), m, part);
    };
    // okna kabiny (bez okien zakrytych drzwiami) i okna kokpitu
    super::a320_window::add(mesh);
    for w in COCKPIT {
        let o = densify(&w, 0.05);
        // szyba i ramka widoczne tylko z zewnątrz – z kokpitu przez otwór w poszyciu widać niebo
        both(mesh, &patch(&o, &by_angle, 0.008), GLASS, Part::Cockpit.id() | F_ONESIDE);
        // ramka: ciemna obwódka wokół szyby
        let c = w.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0 / 4.0, s.1 + p.1 / 4.0));
        let big: Vec<(f32, f32)> = densify(&w.map(|(x, d)| (c.0 + (x - c.0) * 1.06, c.1 + (d - c.1) * 1.06)), 0.05);
        both(mesh, &patch(&big, &by_angle, 0.004), GAP, Part::Cockpit.id() | F_ONESIDE);
    }
    // płytka czujnika ciśnienia statycznego w czerwonej ramce („nie zasłaniać”), po obu stronach nosa
    for (w, h, r, off, m) in [(0.52, 0.50, 0.07, 0.003, Mat::new(0xc0272d, 0.4)), (0.505, 0.485, 0.063, 0.0045, PAINT), (0.235, 0.235, 0.02, 0.006, GAP), (0.225, 0.225, 0.016, 0.0075, Mat::metal(0xb9bcbf, 0.5))] {
        both(mesh, &patch(&rrect(2.25, 3.50, w, h, r), &by_height, off), m, part);
    }
    // wyjścia nad skrzydłem: szczelina i ciemny otwór (nad oknem poszycia), klapa z oknem na własnym węźle
    for (k, e) in EXITS.into_iter().enumerate() {
        // szczelina to sam pas wokół klapy – przez jej okno widać na wylot
        both(mesh, &leaf_around((e.0, e.1, e.2 + 0.03, e.3 + 0.03, e.4 + 0.015), (e.0, e.1), (e.2 - 0.036, e.3 - 0.036, e.4 - 0.018), 0.003), GAP, doors);
        let hole = patch(&rrect(e.0, e.1, e.2, e.3, e.4), &by_height, 0.008);
        for (i, q) in [(k, hole.clone()), (k + 2, hole.mirrored_z())] {
            mesh.add(&q, HOLE, doors | node::bits(super::a320_window::N_HATCH_HOLE + i as u32));
        }
        let mut leaf = vec![(leaf_around(e, (e.0, WINDOW_Y), super::a320_window::SIZE, 0.012), PAINT)];
        leaf.extend(super::a320_window::outside((e.0, WINDOW_Y), super::a320_window::SIZE, 0.012, false));
        for (p, m) in &leaf {
            let m = *m;
            mesh.add(p, m, doors | node::bits(super::a320_doors::N_HATCH + k as u32));
            mesh.add(&p.mirrored_z(), m, doors | node::bits(super::a320_doors::N_HATCH + 2 + k as u32));
        }
    }
    // drzwi pasażerskie: skrzydło drzwi na własnym węźle (z oknem); otwór w poszyciu, rama i wnętrze drzwi –
    // `a320_doors`
    for (k, d) in [DOOR_FWD, DOOR_AFT].into_iter().enumerate() {
        let c = (d.0, d.1 + WIN_DY);
        let mut leaf = vec![(leaf_around(d, c, DOOR_WIN, 0.012), PAINT)];
        leaf.extend(super::a320_window::outside(c, DOOR_WIN, 0.012, false));
        for (p, m) in &leaf {
            let m = *m;
            mesh.add(p, m, doors | node::bits(N_DOOR + k as u32));
            mesh.add(&p.mirrored_z(), m, doors | node::bits(N_DOOR + 2 + k as u32));
        }
    }
    // luki ładowni na prawej burcie
    for (k, c) in CARGO.into_iter().enumerate() {
        let hole = patch(&grow(c, 0.02), &by_height, 0.003).mirrored_z();
        mesh.add(&hole, HOLE, doors);
        let leaf = patch(&rrect(c.0, c.1, c.2, c.3, c.4), &by_height, 0.012).mirrored_z();
        mesh.add(&leaf, PAINT, doors | node::bits(N_CARGO + k as u32));
    }
}

/// Okienko drzwi: szerokość, wysokość, promień narożników.
pub(crate) const DOOR_WIN: (f32, f32, f32) = (WINDOW_W * 0.9, WINDOW_H * 0.75, 0.08);

/// Płat drzwi albo klapy `d` z otworem na okno o środku `c`, odsunięty o `off` od poszycia.
pub(crate) fn leaf_around(d: (f32, f32, f32, f32, f32), c: (f32, f32), win: (f32, f32, f32), off: f32) -> Piece {
    use super::a320_window::outline;
    let (a, b) = (outline(d.2, d.3, d.4), outline(win.0 + 0.016, win.1 + 0.016, win.2 + 0.008));
    let rows: Vec<Vec<Vec3>> = (0..=8)
        .map(|k| {
            let t = k as f32 / 8.0;
            a.iter()
                .zip(&b)
                .map(|(p, q)| {
                    let (s, n) = at_height((d.0 + p.0) * (1.0 - t) + (c.0 + q.0) * t, (d.1 + p.1) * (1.0 - t) + (c.1 + q.1) * t);
                    s + n * off
                })
                .collect()
        })
        .collect();
    Piece::loft(&rows, false)
}

/// Dodatkowe drzwi A321 (pary 2 i 3, przed i za skrzydłem) – tylko w module wariantów; `xs` w układzie pomiarów.
pub fn extra_doors(mesh: &mut MeshBuilder, xs: &[f32]) {
    let doors = Part::Doors.id();
    for &x in xs {
        let d = (x, DOOR_FWD.1, DOOR_FWD.2, DOOR_FWD.3, DOOR_FWD.4);
        let pieces = [(patch(&grow(d, 0.015), &by_height, 0.005), GAP), (patch(&rrect(d.0, d.1, d.2, d.3, d.4), &by_height, 0.016), PAINT), (patch(&rrect(d.0, d.1 + WIN_DY, WINDOW_W * 0.9, WINDOW_H * 0.75, 0.08), &by_height, 0.020), GLASS)];
        for (p, m) in pieces {
            mesh.add(&p, m, doors);
            mesh.add(&p.mirrored_z(), m, doors);
        }
    }
}

/// Wyjścia nad skrzydłem: środki (x, układ pomiarów).
pub const EXIT_X: [f32; 2] = [EXITS[0].0, EXITS[1].0];
pub const WINDOW_Y_PUB: f32 = WINDOW_Y;

/// Drzwi pasażerskie: unoszą się z ograniczników, wysuwają na zewnątrz, potem obracają do przodu wzdłuż kadłuba.
pub(crate) fn door_pose(d: (f32, f32, f32, f32, f32), open: f32) -> Mat4 {
    let (c, n) = at_height(d.0, d.1);
    let up = smooth01(open / 0.1);
    let push = smooth01((open - 0.1) / 0.1);
    let swing = smooth01((open - 0.2) / 0.8);
    let lift = Mat4::from_translation(n * 0.08 * push + Vec3::Y * 0.04 * up);
    let h = c + n * 0.42 - Vec3::X * (d.2 * 0.5 + 0.02);
    hinge(h, h + Vec3::Y, -swing * 175f32.to_radians()) * lift
}

fn smooth01(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    let mirror = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
    for (k, d) in [DOOR_FWD, DOOR_AFT].into_iter().enumerate() {
        // scenariusz „drzwi” otwiera oba lewe (wejście); laboratoria drzwi – każde osobno
        let m = door_pose(d, st.door.max(st.dr.u[k]));
        out[(N_DOOR + k as u32) as usize] = world * m;
        out[(N_DOOR + 2 + k as u32) as usize] = world * mirror * door_pose(d, st.dr.u[2 + k]) * mirror;
    }
    for (k, c) in CARGO.into_iter().enumerate() {
        // luk na zawiasie górnej krawędzi: dół wychyla się na zewnątrz i w górę
        let (top, _) = at_height(c.0, c.1 + c.3 * 0.5);
        let m = hinge(top, top + Vec3::X, -st.cargo.clamp(0.0, 1.0) * 120f32.to_radians());
        out[(N_CARGO + k as u32) as usize] = world * mirror * m * mirror;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skin_points_lie_on_fuselage() {
        let (p, n) = at_height(15.0, 4.57);
        assert!((p.y - (4.57 + super::super::a320::DY)).abs() < 1e-3);
        assert!(p.z > 1.8 && n.z > 0.9);
        let (q, m) = at_angle(10.0, 90.0);
        assert!(q.z > 1.9 && m.z > 0.95);
    }

    #[test]
    fn door_opens_forward_outside() {
        let open = door_pose(DOOR_FWD, 1.0);
        let (c, _) = at_height(DOOR_FWD.0, DOOR_FWD.1);
        let p = open.transform_point3(c);
        assert!(p.x < c.x - 0.5, "drzwi przed otworem: {c} → {p}");
        assert!(p.z > c.z + 0.2, "drzwi na zewnątrz kadłuba");
    }
}
