//! Konstrukcja kadłuba A320 i to, co kryje się za poszyciem: wręgi i podłużnice, belki podłogi z szynami
//! foteli, ramy drzwi, skrzynia centropłatu z belką kilową, grodzie ciśnieniowe (płaska z przodu, kopuła
//! z tyłu), regały awioniki pod kokpitem, radar pogodowy pod owiewką i rejestratory lotu w ogonie.
//!
//! Wymiary: rozstaw wręg 0,538 m (jak okna), gródź tylna i podłoga – z pomiarów własnego modelu autora;
//! położenie dźwigarów centropłatu z obrysu skrzydła (15% i 60% cięciwy nasady); radar, rejestratory
//! i regały – z ogólnodostępnych opisów Airbusa i producentów (wielkości przybliżone). Układ pomiarów
//! (jak tabele w `a320.rs`). Wszystko leży w środku kadłuba – z zewnątrz tego nie widać; zakładka
//! „Konstrukcja” zdejmuje wyposażenie kabiny (`PlaneState::bare`), a przekrój zdejmuje prawą połowę.

use std::f32::consts::{PI, TAU};

use glam::{Mat4, Vec3};

use super::a320::{fus_row, fus_shell, hinge, node, pt, wing_le, wing_te, Part, PlaneState, RADOME_X};
use super::a320_cabin::{inner, FLOOR, HOLDS, HOLD_FLOOR, X0};
use super::a320_skin::{CARGO, DOOR_AFT, DOOR_FWD, EXIT_X};
use crate::geom::{lin, Mat, MeshBuilder, Piece};

/// Wręgi: siatka co 0,538 m, przesunięta tak, żeby żadna nie leżała na cięciu odcinków wariantów.
const FRAME: f32 = 0.538;
const FRAME0: f32 = 6.98;
/// Ostatnia wręga szczelnej części i gródź tylna (obręcz i szczyt kopuły).
const AFT_X: f32 = 31.35;
const DOME: f32 = 0.6;
/// Skrzynia centropłatu (dźwigar przedni i tylny), wnęka podwozia głównego.
fn box_x() -> (f32, f32) {
    let (le, te) = (wing_le(1.9), wing_te(1.9));
    (le + 0.15 * (te - le), le + 0.60 * (te - le))
}
const BAY_END: f32 = 19.80;
const BOX_Y: (f32, f32) = (2.42, 3.28);

/// Radar: oś obrotu anteny (x, y), promień płyty, odległość płyty od osi.
pub const RADAR_PIVOT: (f32, f32) = (1.04, 3.36);
const DISH_R: f32 = 0.33;
const DISH_ARM: f32 = 0.17;
/// Rejestratory: półka w stożku ogonowym (x środka, wysokość półki), środki z obu skrzynek.
pub const REC_X: f32 = 32.45;
const REC_Y: f32 = 3.98;
pub const REC_Z: [f32; 2] = [0.50, 0.22];

const FRAME_MAT: Mat = Mat::new(0x6f9f8c, 0.35);
const STRINGER: Mat = Mat::new(0xc9ad5c, 0.4);
const BEAM: Mat = Mat::new(0x8b7fb6, 0.35);
const RAIL: Mat = Mat::metal(0xa9adb3, 0.6);
const SURROUND: Mat = Mat::new(0xd6883a, 0.35);
const BULKHEAD: Mat = Mat::new(0xc07f92, 0.35);
const SPAR: Mat = Mat::new(0x5b9a62, 0.35);
const RACK: Mat = Mat::new(0x3a3f46, 0.3);
const LRU: Mat = Mat::new(0x7a8088, 0.35);
const LRU_FACE: Mat = Mat::new(0x2b2f35, 0.3);
const DISH: Mat = Mat::metal(0x9aa1a9, 0.55);
const DRIVE: Mat = Mat::new(0x2d3136, 0.4);
const ORANGE: Mat = Mat::new(0xff8c1a, 0.45);
const STRIPE: Mat = Mat::new(0xf2f2ee, 0.6);
const BEACON: Mat = Mat::metal(0x7d848c, 0.5);

fn p(x: f32, y: f32, z: f32) -> Vec3 {
    pt(x, y, z)
}

/// Punkt rury kadłuba w miejscu `x` pod kątem `t`, cofnięty o `d` do środka (po promieniu z osi).
fn shell_in(x: f32, t: f32, d: f32) -> Vec3 {
    let (y, z) = fus_shell(x, t);
    let yw = fus_row(x)[3];
    let (dy, dz) = (y - yw, z);
    let l = (dy * dy + dz * dz).sqrt().max(1e-4);
    p(x, y - d * dy / l, z - d * dz / l)
}

/// Prostopadłościan w układzie pomiarów: środek i połowy wymiarów.
fn cube(mesh: &mut MeshBuilder, c: (f32, f32, f32), h: (f32, f32, f32), m: Mat, part: u32) {
    mesh.add_all(&Piece::cuboid(p(c.0, c.1, c.2), Vec3::new(h.0, h.1, h.2)), m, part);
}

/// Odcinki [a, b] pocięte na granicach odcinków wariantów (każdy kawałek przesuwa się w całości).
fn spans(a: f32, b: f32) -> Vec<(f32, f32)> {
    let mut cuts: Vec<f32> = super::a320_variant::stations().into_iter().filter(|&s| s > a && s < b).collect();
    cuts.insert(0, a);
    cuts.push(b);
    cuts.windows(2).map(|w| (w[0], w[1])).collect()
}

/// Gęsta lista x od a do b z pierścieniami na granicach odcinków wariantów.
fn xs_between(a: f32, b: f32, step: f32) -> Vec<f32> {
    let mut v = Vec::new();
    for (s, e) in spans(a, b) {
        let n = ((e - s) / step).ceil().max(1.0) as usize;
        for k in 0..n {
            v.push(s + (e - s) * k as f32 / n as f32);
        }
    }
    v.push(b);
    v
}

/// Wnęka podwozia i skrzynia centropłatu: spód kadłuba bez wręg i podłużnic.
fn in_box_bay(x: f32, y: f32) -> bool {
    let (f, _) = box_x();
    x > f - 0.1 && x < BAY_END && y < 3.05
}

/// Otwory drzwi i wyjść nad skrzydłem (x od – do, y od – do): wręgi i podłużnice przez nie nie przechodzą –
/// siłę przejmuje rama otworu.
fn openings() -> Vec<(f32, f32, f32, f32)> {
    let mut v: Vec<(f32, f32, f32, f32)> = [DOOR_FWD, DOOR_AFT].iter().map(|d| (d.0, d.1, d.2, d.3)).collect();
    v.extend(EXIT_X.iter().map(|&x| (x, 4.45, 0.51, 0.91)));
    v.into_iter().map(|(x, y, w, h)| (x - w / 2.0 - 0.03, x + w / 2.0 + 0.03, y - h / 2.0 - 0.03, y + h / 2.0 + 0.03)).collect()
}
fn in_opening(x: f32, y: f32) -> bool {
    openings().iter().any(|o| x > o.0 && x < o.1 && y > o.2 && y < o.3)
}

pub fn frames_x() -> Vec<f32> {
    let mut v = Vec::new();
    let mut x = FRAME0;
    while x > 1.7 {
        v.push(x);
        x -= FRAME;
    }
    x = FRAME0 + FRAME;
    while x < AFT_X - 0.1 {
        v.push(x);
        x += FRAME;
    }
    v.sort_by(f32::total_cmp);
    v
}

pub fn add(mesh: &mut MeshBuilder) {
    let fus = Part::Fuselage.id();
    let ts: Vec<f32> = lin(0.0, TAU, 97);
    // wręgi: ścianka i półka (przekrój jak litera T), szczelna część i stożek ogonowy rzadziej
    let tail: Vec<f32> = (0..6).map(|k| AFT_X + 0.65 + k as f32 * 0.7).collect();
    for x in frames_x().into_iter().chain(tail) {
        let skip = |t: f32, _: f32| {
            let (y, _) = fus_shell(x, t);
            in_box_bay(x, y) || in_opening(x, y)
        };
        let deep = if x > AFT_X { 0.08 } else { 0.10 };
        mesh.add(&Piece::grid(&ts, &[0.012, deep], |t, d| shell_in(x, t, d), Some(&skip)), FRAME_MAT, fus);
        mesh.add(&Piece::grid(&ts, &[-0.026, 0.026], |t, dx| shell_in(x + dx, t, deep), Some(&skip)), FRAME_MAT, fus);
    }
    // podłużnice: co 7,5° po obwodzie, bez pasa okien (tam każde okno ma ramę)
    let xs = xs_between(1.9, AFT_X, 0.3);
    for k in 0..48 {
        let t0 = (k as f32 + 0.5) / 48.0 * TAU;
        let (y0, _) = fus_shell(15.0, t0);
        if (4.22..4.95).contains(&y0) {
            continue;
        }
        let skip = |x: f32, _: f32| {
            let (y, _) = fus_shell(x, t0);
            in_box_bay(x, y) || (x < 3.5 && y > 3.9) || in_opening(x, y)
        };
        mesh.add(&Piece::grid(&xs, &[t0 - 0.014, t0 + 0.014], |x, t| shell_in(x, t, 0.014), Some(&skip)), STRINGER, fus);
        mesh.add(&Piece::grid(&xs, &[0.012, 0.045], |x, d| shell_in(x, t0, d), Some(&skip)), STRINGER, fus);
    }
    // ramy okien: pierścienie wokół każdego okna od środka
    for &x in super::a320_skin::WINDOWS.iter() {
        for side in [1.0f32, -1.0] {
            // każdy punkt ramy cofnięty od poszycia na swojej wysokości (burta pochyla się nad oknami)
            let ring: Vec<Vec3> = (0..=16)
                .map(|i| {
                    let a = i as f32 / 16.0 * TAU;
                    let (c, n) = super::a320_skin::at_height(x + 0.17 * a.cos(), 4.57 + 0.23 * a.sin());
                    let c = c - n * 0.06;
                    Vec3::new(c.x, c.y, c.z * side)
                })
                .collect();
            for w in ring.windows(2) {
                mesh.add(&Piece::tube(w[0], w[1], 0.018, 5), FRAME_MAT, fus);
            }
        }
    }
    // pasy nad i pod oknami
    for y in [4.18, 4.96] {
        for side in [1.0f32, -1.0] {
            let t = solve(15.0, y);
            // pas przerwany w otworach drzwi i wyjść
            let cuts: Vec<(f32, f32)> = openings().into_iter().filter(|o| y > o.2 && y < o.3).map(|o| (o.0, o.1)).collect();
            let mut pieces = Vec::new();
            for (a, b) in spans(3.8, 30.9) {
                let mut a = a;
                for &(c0, c1) in &cuts {
                    if c1 <= a || c0 >= b {
                        continue;
                    }
                    if c0 > a {
                        pieces.push((a, c0));
                    }
                    a = a.max(c1);
                }
                if a < b {
                    pieces.push((a, b));
                }
            }
            for (a, b) in pieces {
                let (q0, q1) = (shell_in(a, t, 0.05), shell_in(b, t, 0.05));
                mesh.add(&Piece::tube(q0 * Vec3::new(1.0, 1.0, side), q1 * Vec3::new(1.0, 1.0, side), 0.03, 6), FRAME_MAT, fus);
            }
        }
    }
    // ramy drzwi i wyjść: słupki po bokach, próg i nadproże (otwór osłabia kadłub – rama to wyrównuje)
    let mut openings: Vec<(f32, f32, f32, f32)> = vec![(DOOR_FWD.0, DOOR_FWD.1, DOOR_FWD.2, DOOR_FWD.3), (DOOR_AFT.0, DOOR_AFT.1, DOOR_AFT.2, DOOR_AFT.3)];
    openings.extend(EXIT_X.iter().map(|&x| (x, 4.45, 0.51, 0.91)));
    for (x, y, w, h) in openings {
        for s in [1.0f32, -1.0] {
            let at = |xx: f32, yy: f32| shell_in(xx, solve(xx, yy), 0.05) * Vec3::new(1.0, 1.0, s);
            let (x0, x1, y0, y1) = (x - w / 2.0 - 0.07, x + w / 2.0 + 0.07, y - h / 2.0 - 0.08, y + h / 2.0 + 0.08);
            for (a, b) in [((x0, y0), (x0, y1)), ((x1, y0), (x1, y1)), ((x0, y0), (x1, y0)), ((x0, y1), (x1, y1))] {
                let n = 6;
                for i in 0..n {
                    let f = |k: usize| {
                        let u = k as f32 / n as f32;
                        at(a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
                    };
                    // rama mieści się pod wykładziną kabiny (0,10 m od poszycia)
                    mesh.add(&Piece::tube(f(i), f(i + 1), 0.035, 6), SURROUND, fus);
                }
            }
        }
    }
    // luki ładowni (prawa burta)
    for c in CARGO {
        let at = |xx: f32, yy: f32| shell_in(xx, solve(xx, yy), 0.07) * Vec3::new(1.0, 1.0, -1.0);
        let (x0, x1, y0, y1) = (c.0 - c.2 / 2.0 - 0.07, c.0 + c.2 / 2.0 + 0.07, c.1 - c.3 / 2.0 - 0.07, c.1 + c.3 / 2.0 + 0.07);
        for (a, b) in [((x0, y0), (x0, y1)), ((x1, y0), (x1, y1)), ((x0, y0), (x1, y0)), ((x0, y1), (x1, y1))] {
            for i in 0..6 {
                let f = |k: usize| {
                    let u = k as f32 / 6.0;
                    at(a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
                };
                mesh.add(&Piece::tube(f(i), f(i + 1), 0.045, 6), SURROUND, fus);
            }
        }
    }
    // belki podłogi na każdej wrędze, słupki do burt, szyny foteli
    for x in frames_x().into_iter().filter(|&x| x > X0 && x < AFT_X - 0.3) {
        let y = FLOOR - 0.09;
        let w = inner(x, y) - 0.02;
        cube(mesh, (x, y, 0.0), (0.022, 0.075, w), BEAM, fus);
        cube(mesh, (x, y - 0.075, 0.0), (0.04, 0.01, w), BEAM, fus);
        for s in [1.0f32, -1.0] {
            let a = p(x, y - 0.06, s * (w - 0.35));
            let b = shell_in(x, solve(x, 2.75), 0.1) * Vec3::new(1.0, 1.0, s);
            if !in_box_bay(x, 2.75) {
                mesh.add(&Piece::tube(a, b, 0.022, 6), BEAM, fus);
            }
        }
    }
    for z in [0.62f32, 1.38] {
        for s in [1.0f32, -1.0] {
            for (a, b) in spans(X0 + 0.3, 29.0) {
                cube(mesh, ((a + b) / 2.0, FLOOR + 0.01, s * z), ((b - a) / 2.0, 0.018, 0.022), RAIL, fus);
            }
        }
    }
    // podłoga ładowni: poprzeczne belki
    for &(a, b) in HOLDS.iter() {
        for x in frames_x().into_iter().filter(|&x| x > a && x < b) {
            let w = inner(x, HOLD_FLOOR) - 0.05;
            cube(mesh, (x, HOLD_FLOOR - 0.05, 0.0), (0.02, 0.05, w), BEAM, fus);
        }
    }
    // skrzynia centropłatu: dźwigary, pokrycia, żebra; za nią strop wnęki podwozia i belka kilowa
    let (f, r) = box_x();
    let hw = 1.88;
    let (yb, yt) = BOX_Y;
    for x in [f, r] {
        cube(mesh, (x, (yb + yt) / 2.0, 0.0), (0.03, (yt - yb) / 2.0, hw), SPAR, fus);
    }
    for (y, k) in [(yt, 1.0f32), (yb, -1.0)] {
        cube(mesh, ((f + r) / 2.0, y - k * 0.015, 0.0), ((r - f) / 2.0, 0.015, hw), SPAR, fus);
    }
    for z in [-1.25f32, -0.62, 0.0, 0.62, 1.25] {
        cube(mesh, ((f + r) / 2.0, (yb + yt) / 2.0, z), ((r - f) / 2.0, (yt - yb) / 2.0 - 0.03, 0.012), SPAR, fus);
    }
    cube(mesh, ((r + BAY_END) / 2.0, 3.10, 0.0), ((BAY_END - r) / 2.0, 0.02, 1.7), SPAR, fus);
    cube(mesh, (BAY_END, 2.62, 0.0), (0.03, 0.5, 1.6), BULKHEAD, fus);
    let keel_y = fus_row(18.0)[1] + 0.22;
    cube(mesh, ((r + BAY_END) / 2.0, keel_y, 0.0), ((BAY_END - r) / 2.0 + 0.1, 0.12, 0.07), BULKHEAD, fus);
    // gródź przednia: płaska ściana z usztywnieniami
    let xb = RADOME_X + 0.01;
    let rs = lin(0.0, 1.0, 6);
    let row = fus_row(xb);
    let c = p(xb, row[3], 0.0);
    mesh.add(&Piece::grid(&rs, &ts, |u, t| c + (shell_in(xb, t, 0.0) - c) * u, None), BULKHEAD, fus);
    for z in [-0.5f32, 0.0, 0.5] {
        let top = row[0] - 0.08;
        let bot = row[1] + 0.08;
        cube(mesh, (xb + 0.04, (top + bot) / 2.0, z), (0.03, (top - bot) / 2.0 * (1.0 - z.abs() * 0.4), 0.025), BULKHEAD, fus);
    }
    // gródź tylna: kopuła wypukła do tyłu z promieniowymi żebrami
    let rim = |t: f32| shell_in(AFT_X, t, 0.02);
    let ca = p(AFT_X, fus_row(AFT_X)[3], 0.0);
    let dome = |rho: f32, t: f32| {
        let q = ca + (rim(t) - ca) * rho;
        q + Vec3::X * DOME * (1.0 - rho * rho)
    };
    mesh.add(&Piece::grid(&lin(0.0, 1.0, 10), &ts, |r, t| dome(r, t), None), BULKHEAD, fus);
    for k in 0..16 {
        let t = k as f32 / 16.0 * TAU;
        let pts: Vec<Vec3> = lin(0.08, 1.0, 9).into_iter().map(|r| dome(r, t) + Vec3::X * 0.04).collect();
        for w in pts.windows(2) {
            mesh.add(&Piece::tube(w[0], w[1], 0.022, 5), BULKHEAD, fus);
        }
    }
    let ring = |t: f32| shell_in(AFT_X, t, 0.07) + Vec3::X * 0.02;
    for w in ts.windows(2) {
        mesh.add(&Piece::tube(ring(w[0]), ring(w[1]), 0.05, 6), BULKHEAD, fus);
    }
    avionics(mesh);
    radar(mesh);
    recorders(mesh);
}

/// Parametr obrysu lewej burty na wysokości `y` (rura bez owiewki).
fn solve(x: f32, y: f32) -> f32 {
    let (mut lo, mut hi) = (0.0f32, PI);
    for _ in 0..28 {
        let m = 0.5 * (lo + hi);
        if fus_shell(x, m).0 > y {
            lo = m
        } else {
            hi = m
        }
    }
    0.5 * (lo + hi)
}

/// Przedział awioniki: regały z komputerami po bokach wnęki przedniego podwozia i za nią.
fn avionics(mesh: &mut MeshBuilder) {
    let part = Part::Fuselage.id();
    let shelves = [2.45f32, 2.78, 3.11];
    let unit = |mesh: &mut MeshBuilder, x: f32, y: f32, z: f32, w: f32| {
        cube(mesh, (x, y + 0.13, z), (0.2, 0.12, w), LRU, part);
        cube(mesh, (x - 0.205, y + 0.13, z), (0.006, 0.1, w * 0.85), LRU_FACE, part);
    };
    for s in [1.0f32, -1.0] {
        // regał wzdłuż burty
        let (x0, x1) = (3.4f32, 6.6f32);
        let z = s * 0.82;
        for &y in &shelves {
            cube(mesh, ((x0 + x1) / 2.0, y, z), ((x1 - x0) / 2.0, 0.012, 0.3), RACK, part);
            let mut x = x0 + 0.25;
            while x < x1 - 0.2 {
                unit(mesh, x, y, z, 0.07);
                unit(mesh, x, y, z + 0.16 * s, 0.07);
                x += 0.24;
            }
        }
        for x in [x0, (x0 + x1) / 2.0, x1] {
            cube(mesh, (x, 2.8, z), (0.015, 0.45, 0.3), RACK, part);
        }
    }
}

/// Radar pogodowy: płyta anteny na przegubie (przemiata na boki), napęd na grodzi, falowód.
fn radar(mesh: &mut MeshBuilder) {
    let part = Part::Radar.id();
    let ant = part | node::bits(node::ANTENNA);
    let (px, py) = RADAR_PIVOT;
    let dish_c = p(px - DISH_ARM, py, 0.0);
    mesh.add(&Piece::cylinder(dish_c, Vec3::X, DISH_R, 0.035, 40), DISH, ant);
    // szczeliny anteny: ciemne paski na przedniej stronie płyty
    for k in -4..=4 {
        let y = k as f32 * 0.07;
        let half = (DISH_R * DISH_R - y * y).max(0.0).sqrt() - 0.03;
        if half > 0.05 {
            cube(mesh, (px - DISH_ARM - 0.019, py + y, 0.0), (0.002, 0.008, half), DRIVE, ant);
        }
    }
    mesh.add(&Piece::tube(dish_c + Vec3::X * 0.02, p(px, py, 0.0), 0.03, 8), DRIVE, ant);
    mesh.add(&Piece::cylinder(p(px, py, 0.0), Vec3::Y, 0.06, 0.16, 12), DRIVE, ant);
    // napęd: jarzmo i skrzynka na grodzi
    cube(mesh, (px + 0.07, py, 0.0), (0.05, 0.13, 0.11), DRIVE, part);
    cube(mesh, (RADOME_X - 0.03, py - 0.05, 0.0), (0.04, 0.2, 0.16), DRIVE, part);
    mesh.add(&Piece::tube(p(RADOME_X - 0.03, py - 0.25, 0.08), p(RADOME_X - 0.03, py - 0.55, 0.08), 0.025, 8), BEACON, part);
}

/// Środek przedniej strony płyty anteny (układ programu, bez położenia samolotu) przy kącie przemiatania
/// i pochyleniu (°) – stąd wychodzi wiązka w nakładce radaru.
pub fn radar_face(az: f32, tilt: f32) -> Vec3 {
    let (px, py) = RADAR_PIVOT;
    let c = p(px, py, 0.0);
    let m = hinge(c, c + Vec3::Y, -az.to_radians()) * hinge(c, c + Vec3::Z, -tilt.to_radians());
    m.transform_point3(p(px - DISH_ARM - 0.02, py, 0.0))
}

/// Rejestratory: FDR i CVR – pomarańczowe skrzynki z odblaskowymi paskami i lokalizatorem podwodnym.
fn recorders(mesh: &mut MeshBuilder) {
    let part = Part::Recorders.id();
    let fus = Part::Fuselage.id();
    // półka na wspornikach
    cube(mesh, (REC_X, REC_Y - 0.015, 0.38), (0.3, 0.012, 0.3), RACK, fus);
    for z in [0.12f32, 0.64] {
        cube(mesh, (REC_X, REC_Y - 0.25, z), (0.02, 0.23, 0.02), RACK, fus);
    }
    for &z in REC_Z.iter() {
        let (l, h, w) = (0.25f32, 0.16f32, 0.13f32);
        let y = REC_Y + h / 2.0;
        // obudowa i moduł pamięci odporny na zderzenie (z przodu, wyżej)
        cube(mesh, (REC_X, y, z), (l / 2.0, h / 2.0, w / 2.0), ORANGE, part);
        cube(mesh, (REC_X - l / 2.0 + 0.06, y + 0.025, z), (0.06, h / 2.0 + 0.02, w / 2.0 + 0.01), ORANGE, part);
        for dx in [-0.05f32, 0.07] {
            cube(mesh, (REC_X + dx, y, z + w / 2.0 + 0.001), (0.012, h / 2.0 - 0.005, 0.002), STRIPE, part);
        }
        // lokalizator podwodny (walec na przodzie) i rączka
        mesh.add(&Piece::cylinder(p(REC_X - l / 2.0 - 0.07, y + 0.02, z), Vec3::X, 0.017, 0.1, 12), BEACON, part);
        mesh.add(&Piece::tube(p(REC_X - 0.06, y + h / 2.0 + 0.04, z), p(REC_X + 0.08, y + h / 2.0 + 0.04, z), 0.008, 6), BEACON, part);
    }
}

pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState, time: f32) {
    // owiewka na zawiasie u góry złącza – nos idzie w górę
    let top = p(RADOME_X, fus_row(RADOME_X)[0] - 0.02, 0.0);
    let open = st.radome.clamp(0.0, 1.0);
    out[node::RADOME as usize] = world * hinge(top, top + Vec3::Z, -95f32.to_radians() * open);
    // antena przemiata ±60° co 4 s (tylko na pokaz, przy podniesionej owiewce)
    let (px, py) = RADAR_PIVOT;
    let c = p(px, py, 0.0);
    out[node::ANTENNA as usize] = world * match st.radar {
        // laboratorium: kąt przemiatania (w prawo +, czyli ku −z) i pochylenie (w dół −)
        Some([az, tilt]) => hinge(c, c + Vec3::Y, -az.to_radians()) * hinge(c, c + Vec3::Z, -tilt.to_radians()),
        None => hinge(c, c + Vec3::Y, 60f32.to_radians() * (time * TAU / 4.0).sin() * open),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_avoid_variant_cuts() {
        let st = super::super::a320_variant::stations();
        for x in frames_x() {
            assert!(st.iter().all(|s| (x - s).abs() > 0.02), "wręga {x} na cięciu");
        }
    }

    #[test]
    fn radar_fits_in_radome() {
        // płyta anteny przy pełnym wychyleniu mieści się w obrysie nosa
        let (px, py) = RADAR_PIVOT;
        let edge_x = px - DISH_ARM - (60f32.to_radians().sin() * DISH_R).abs();
        let [top, bot, hw, ..] = fus_row(edge_x);
        assert!(py + DISH_R * 0.9 < top && py - DISH_R * 0.9 > bot, "{edge_x}");
        assert!(hw > DISH_R * 0.5);
    }
}
