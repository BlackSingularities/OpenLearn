//! Silnik CFM56-5B (A320ceo) – budowany z równań, w układzie własnym: początek na osi w płaszczyźnie wlotu,
//! x – wzdłuż osi do tyłu, promień w metrach. Na samolot trafia przesunięty do miejsca zawieszenia
//! (lewy silnik) i odbity lustrzanie (prawy).
//!
//! Dane: wentylator 1,735 m (68,3 cala), 36 łopat z półką w połowie długości, sprężarka niskiego ciśnienia
//! (booster) 4 stopnie, wysokiego ciśnienia 9 stopni, pierścieniowa komora spalania, turbina wysokiego
//! ciśnienia 1 stopień, niskiego 4 stopnie; dwa wały: N1 (wentylator, booster, turbina niskiego ciśnienia,
//! 100% = 5000 obr./min) i N2 (sprężarka i turbina wysokiego ciśnienia, 100% = 14 460 obr./min). Stosunek
//! obejścia ok. 6:1. Odwracacz ciągu z czterema obrotowymi drzwiami. Obrys gondoli – pomiar własnego
//! modelu SketchUp autora i zdjęcia; wnętrze – przekroje z ogólnodostępnych opisów silnika.

use std::f32::consts::{PI, TAU};

use glam::{Mat4, Vec3};

use super::a320::{hinge, node, Part, PlaneState};
use crate::geom::{lin, Finish, Mat, MeshBuilder, Piece, F_FLAME, F_SKIN};

/// Węzły: wirnik N1 (lewy, prawy = +1), wirnik N2, drzwi odwracacza (lewy silnik 44–47, prawy 48–51).
pub const N1: u32 = 40;
pub const N2: u32 = 42;
pub const REV: u32 = 44;
pub const DOORS: usize = 4;
/// Przekrój: środek wycinanego odcinka (od wlotu) i jego połowa długości.
pub const CUT_X: f32 = 2.15;
pub const CUT_HALF: f32 = 2.25;
pub const N1_RPM: f32 = 5000.0;
pub const N2_RPM: f32 = 14460.0;
/// Długość silnika z gondolą: od wlotu do końca stożka wylotowego.
pub const LENGTH: f32 = 4.31;

/* ------------------------------------------------------------------ obrysy (x, promień) */

const OUTER: [(f32, f32); 13] = [(0.0, 0.90), (0.04, 0.965), (0.12, 1.03), (0.3, 1.09), (0.6, 1.13), (1.0, 1.15), (1.6, 1.14), (1.95, 1.12), (2.2, 1.10), (2.45, 1.075), (2.75, 1.035), (2.9, 1.0), (3.05, 0.95)];
const INLET: [(f32, f32); 6] = [(0.0, 0.90), (0.015, 0.875), (0.05, 0.857), (0.15, 0.845), (0.45, 0.855), (0.85, 0.868)];
/// Zewnętrzna ściana kanału obejścia (wnętrze gondoli za wentylatorem).
const DUCT: [(f32, f32); 6] = [(0.85, 0.868), (1.3, 0.875), (1.95, 0.89), (2.45, 0.90), (2.75, 0.905), (3.05, 0.90)];
/// Osłona rdzenia (wewnętrzna ściana kanału obejścia) i dysza rdzenia.
const CORE_COWL: [(f32, f32); 8] = [(1.08, 0.50), (1.12, 0.53), (1.3, 0.565), (1.8, 0.61), (2.3, 0.635), (2.8, 0.62), (3.3, 0.555), (3.75, 0.46)];
/// Kadłub rdzenia: zewnętrzna granica kanału rdzenia (sprężarki, komora, turbiny).
const CASE: [(f32, f32); 11] = [(1.08, 0.50), (1.30, 0.49), (1.42, 0.41), (2.05, 0.38), (2.12, 0.45), (2.40, 0.45), (2.47, 0.43), (2.6, 0.47), (3.0, 0.565), (3.3, 0.53), (3.75, 0.44)];
/// Bęben: wewnętrzna granica kanału rdzenia.
const DRUM: [(f32, f32); 11] = [(0.82, 0.30), (1.0, 0.32), (1.30, 0.34), (1.42, 0.27), (2.05, 0.31), (2.12, 0.30), (2.40, 0.30), (2.47, 0.32), (2.6, 0.31), (3.0, 0.33), (3.3, 0.33)];
const PLUG: [(f32, f32); 5] = [(3.3, 0.33), (3.75, 0.32), (4.05, 0.21), (4.28, 0.05), (4.31, 0.0)];
const SPINNER: [(f32, f32); 6] = [(0.42, 0.0), (0.47, 0.07), (0.56, 0.15), (0.68, 0.23), (0.80, 0.29), (0.86, 0.30)];

/// Drzwi odwracacza: środki (kąt od góry, ku stronie zewnętrznej), połowa szerokości, zakres osi i oś obrotu.
const DOOR_AT: [f32; DOORS] = [45.0, 135.0, 225.0, 315.0];
const DOOR_HALF: f32 = 35.0;
const DOOR_X: (f32, f32) = (1.95, 2.75);
const DOOR_PIVOT: (f32, f32) = (2.30, 0.98);

fn table(t: &[(f32, f32)], x: f32) -> f32 {
    crate::geom::lerp_table(t, x)
}

/// Kąt od góry (stopnie) w drzwiach odwracacza – numer drzwi.
fn door_of(deg: f32) -> Option<usize> {
    DOOR_AT.iter().position(|&c| {
        let d = (deg - c + 540.0).rem_euclid(360.0) - 180.0;
        d.abs() < DOOR_HALF
    })
}

/// Punkt powierzchni obrotowej: x, promień, kąt od góry (rad) – y w górę, z ku stronie zewnętrznej lewego silnika.
fn rp(x: f32, r: f32, a: f32) -> Vec3 {
    Vec3::new(x, r * a.cos(), r * a.sin())
}

/// Podziały osi zagęszczone tak, by trafiały w punkty tablicy i granice drzwi.
fn xs_of(t: &[(f32, f32)], step: f32) -> Vec<f32> {
    let mut v: Vec<f32> = t.iter().map(|p| p.0).collect();
    v.extend([DOOR_X.0, DOOR_X.1]);
    v.retain(|&x| x >= t[0].0 && x <= t[t.len() - 1].0);
    v.sort_by(f32::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    crate::geom::refine(&v, step)
}

/// Powierzchnia obrotowa z tablicy, z pominięciem okien drzwi odwracacza (`doors`).
fn shell(t: &[(f32, f32)], seg: usize, doors: bool) -> Piece {
    let xs = xs_of(t, 0.08);
    let vs = lin(0.0, 360.0, seg);
    let skip = |x: f32, deg: f32| x > DOOR_X.0 && x < DOOR_X.1 && door_of(deg).is_some();
    Piece::grid(&xs, &vs, |x, deg| rp(x, table(t, x), deg.to_radians()), if doors { Some(&skip) } else { None })
}

/// Pierścień zamykający między dwoma promieniami w miejscu `x`.
fn ring(x: f32, r0: f32, r1: f32, seg: usize) -> Piece {
    Piece::revolve(&[(x, r0), (x, r1)], seg, Vec3::ZERO)
}

/// Drzwi odwracacza `k`: płat poszycia gondoli z wewnętrzną ścianą kanału i bokami.
fn door(k: usize) -> Vec<Piece> {
    let c = DOOR_AT[k];
    let xs = xs_of(&OUTER, 0.08).into_iter().filter(|&x| x >= DOOR_X.0 - 1e-4 && x <= DOOR_X.1 + 1e-4).collect::<Vec<_>>();
    let vs = lin(c - DOOR_HALF, c + DOOR_HALF, 14);
    let out = |x: f32, d: f32| rp(x, table(&OUTER, x), d.to_radians());
    let inn = |x: f32, d: f32| rp(x, table(&DUCT, x), d.to_radians());
    let v = [0.0, 1.0];
    let (x0, x1) = (xs[0], xs[xs.len() - 1]);
    vec![
        Piece::grid(&xs, &vs, out, None),
        Piece::grid(&xs, &vs, inn, None),
        Piece::grid(&xs, &v, |x, t| inn(x, c - DOOR_HALF).lerp(out(x, c - DOOR_HALF), t), None),
        Piece::grid(&xs, &v, |x, t| inn(x, c + DOOR_HALF).lerp(out(x, c + DOOR_HALF), t), None),
        Piece::grid(&vs, &v, |d, t| inn(x0, d).lerp(out(x0, d), t), None),
        Piece::grid(&vs, &v, |d, t| inn(x1, d).lerp(out(x1, d), t), None),
    ]
}

/// Wieniec łopatek: `n` płaskich, skręconych łopatek w miejscu `x` od piasty `hub` do końca `tip`.
/// Kąt ustawienia (od osi) rośnie od `st.0` u nasady do `st.1` na końcu.
fn blades(x: f32, hub: f32, tip: f32, n: usize, chord: f32, st: (f32, f32), fine: bool) -> Piece {
    let rs = lin(hub, tip, if fine { 10 } else { 2 });
    let us = lin(-0.5, 0.5, if fine { 4 } else { 1 });
    let mut out = Piece { pos: Vec::new(), idx: Vec::new(), cols: None };
    for k in 0..n {
        let phi = k as f32 / n as f32 * TAU;
        let b = Piece::grid(&rs, &us, |r, u| {
            let f = (r - hub) / (tip - hub);
            let beta = (st.0 + (st.1 - st.0) * f).to_radians();
            // łopata wentylatora: szersza na końcu, lekko wygięta (cięciwa przesuwa się do tyłu)
            let c = if fine { chord * (0.8 + 0.35 * f) } else { chord };
            let (ax, tg) = (u * c * beta.cos(), u * c * beta.sin());
            let sweep = if fine { 0.03 * f * f } else { 0.0 };
            rp(x + ax + sweep, r, phi + tg / r)
        }, None);
        let base = out.pos.len() as u32;
        out.pos.extend(b.pos);
        out.idx.extend(b.idx.iter().map(|i| i + base));
    }
    out
}

/// Tarcza wirnika między wałem a bębnem.
fn disk(x: f32, r0: f32, r1: f32) -> Piece {
    Piece::revolve(&[(x - 0.01, r0), (x - 0.01, r1), (x + 0.01, r1), (x + 0.01, r0), (x - 0.01, r0)], 32, Vec3::ZERO)
}

/// Kto porusza kawałkiem.
#[derive(Clone, Copy)]
enum Mover {
    Fixed,
    N1,
    N2,
    Door(usize),
}

const NACELLE: Mat = Mat::new(0xf2f3f5, 0.55);
const LINER: Mat = Mat::new(0x8f9398, 0.3).finish(Finish::AcousticLiner);
const DUCT_MAT: Mat = Mat::new(0xb9bdc2, 0.35);
const COWL_MAT: Mat = Mat::new(0x8e9297, 0.4);
const CASE_MAT: Mat = Mat::metal(0x70757b, 0.45);
const DRUM_MAT: Mat = Mat::metal(0x7d8288, 0.5);
const FAN_MAT: Mat = Mat::metal(0xaab0b6, 0.8).finish(Finish::Brushed);
const SPINNER_MAT: Mat = Mat::metal(0x2c2f33, 0.7);
const COLD: Mat = Mat::metal(0xbcc0c4, 0.6);
const STATOR: Mat = Mat::metal(0x92979d, 0.45);
const HOT: Mat = Mat::metal(0x9b8574, 0.5);
const EXHAUST: Mat = Mat::metal(0x7d7a76, 0.4);
/// Wał N1 (niebieskawy) i N2 (miedziany) – łatwe do odróżnienia w przekroju.
const SHAFT_N1: Mat = Mat::metal(0x5b8fd6, 0.6);
const SHAFT_N2: Mat = Mat::metal(0xd98a4a, 0.6);
const FLAME: Mat = Mat { rgb: [255, 150, 60], gloss: 0.0, flags: F_FLAME };

/// Wszystkie kawałki silnika w jego układzie: kawałek, materiał, napęd, poszycie (znika w przekroju).
fn pieces() -> Vec<(Piece, Mat, Mover, bool)> {
    use Mover::*;
    let seg = 72;
    let mut v: Vec<(Piece, Mat, Mover, bool)> = vec![
        (shell(&OUTER, seg, true), NACELLE, Fixed, true),
        (shell(&INLET, seg, false), LINER, Fixed, true),
        (shell(&DUCT, seg, true), DUCT_MAT, Fixed, true),
        (ring(3.05, 0.90, 0.95, seg), NACELLE, Fixed, true),
        (shell(&CORE_COWL, seg, false), COWL_MAT, Fixed, true),
        (shell(&CASE, seg, false), CASE_MAT, Fixed, true),
        (ring(3.75, 0.44, 0.46, seg), EXHAUST, Fixed, false),
        (shell(&DRUM, seg, false), DRUM_MAT, Fixed, true),
        (Piece::revolve(&PLUG, 48, Vec3::ZERO), EXHAUST, Fixed, false),
        (Piece::revolve(&SPINNER, 48, Vec3::ZERO), SPINNER_MAT, N1, false),
        // wentylator: 36 łopat i półka (snubber) w ok. 55% długości łopaty
        (blades(0.90, 0.31, 0.862, 36, 0.20, (28.0, 62.0), true), FAN_MAT, N1, false),
        (Piece::revolve(&[(0.875, 0.596), (0.875, 0.604), (0.915, 0.604), (0.915, 0.596), (0.875, 0.596)], 72, Vec3::ZERO), FAN_MAT, N1, false),
        // kierownice za wentylatorem (prostują strumień w kanale obejścia)
        (blades(1.25, 0.56, 0.874, 44, 0.13, (8.0, 6.0), false), STATOR, Fixed, false),
    ];
    let hub = |x: f32| table(&DRUM, x);
    let tip = |x: f32| table(&CASE, x) - 0.006;
    let row = |v: &mut Vec<_>, x: f32, n: usize, chord: f32, st: (f32, f32), m: Mat, mv: Mover| {
        v.push((blades(x, hub(x), tip(x), n, chord, st, false), m, mv, false));
    };
    // sprężarka niskiego ciśnienia (booster) – 4 stopnie na wale N1, z kierownicami
    for i in 0..4 {
        let x = 1.13 + 0.06 * i as f32;
        row(&mut v, x, 60, 0.035, (45.0, 52.0), COLD, N1);
        row(&mut v, x + 0.03, 70, 0.025, (-15.0, -12.0), STATOR, Fixed);
    }
    // sprężarka wysokiego ciśnienia – 9 stopni na wale N2
    for i in 0..9 {
        let x = 1.47 + 0.063 * i as f32;
        row(&mut v, x, 50 + 3 * i, 0.03, (48.0, 55.0), COLD, N2);
        row(&mut v, x + 0.031, 60 + 3 * i, 0.022, (-18.0, -15.0), STATOR, Fixed);
    }
    // turbina wysokiego ciśnienia (1 stopień, przed nią kierownice) – N2
    row(&mut v, 2.415, 42, 0.035, (-40.0, -38.0), HOT, Fixed);
    row(&mut v, 2.45, 70, 0.035, (55.0, 58.0), HOT, N2);
    // turbina niskiego ciśnienia – 4 stopnie na wale N1
    for i in 0..4 {
        let x = 2.64 + 0.095 * i as f32;
        row(&mut v, x - 0.045, 72, 0.03, (-35.0, -30.0), HOT, Fixed);
        row(&mut v, x, 84, 0.04, (50.0, 56.0), HOT, N1);
    }
    // komora spalania: ścianki, wtryskiwacze paliwa i płomień
    v.push((Piece::revolve(&[(2.12, 0.33), (2.15, 0.32), (2.38, 0.32), (2.40, 0.33)], seg, Vec3::ZERO), HOT, Fixed, false));
    v.push((Piece::revolve(&[(2.12, 0.43), (2.15, 0.44), (2.38, 0.44), (2.40, 0.43)], seg, Vec3::ZERO), HOT, Fixed, true));
    let flame: Vec<(f32, f32)> = (0..=16).map(|i| {
        let a = i as f32 / 16.0 * PI;
        (2.27 - 0.11 * a.cos(), 0.375 + 0.035 * a.sin())
    }).chain((1..16).map(|i| {
        let a = PI + i as f32 / 16.0 * PI;
        (2.27 - 0.11 * a.cos(), 0.375 + 0.035 * a.sin())
    })).collect();
    v.push((Piece::revolve(&flame, seg, Vec3::ZERO), FLAME, Fixed, false));
    for k in 0..20 {
        let a = k as f32 / 20.0 * TAU;
        v.push((Piece::tube(rp(2.10, 0.448, a), rp(2.15, 0.38, a), 0.012, 8), STATOR, Fixed, false));
    }
    // wały: N1 (cienki, przez cały silnik) i N2 (gruby, krótszy – wokół N1), tarcze wirników
    v.push((Piece::tube(Vec3::new(0.86, 0.0, 0.0), Vec3::new(3.05, 0.0, 0.0), 0.055, 20), SHAFT_N1, N1, false));
    v.push((Piece::tube(Vec3::new(1.44, 0.0, 0.0), Vec3::new(2.48, 0.0, 0.0), 0.14, 28), SHAFT_N2, N2, false));
    for i in 0..4 {
        let x = 1.13 + 0.06 * i as f32;
        v.push((disk(x, 0.055, hub(x) - 0.004), SHAFT_N1, N1, false));
    }
    for i in 0..9 {
        let x = 1.47 + 0.063 * i as f32;
        v.push((disk(x, 0.14, hub(x) - 0.004), SHAFT_N2, N2, false));
    }
    v.push((disk(2.45, 0.14, hub(2.45) - 0.004), SHAFT_N2, N2, false));
    for i in 0..4 {
        let x = 2.64 + 0.095 * i as f32;
        v.push((disk(x, 0.055, hub(x) - 0.004), SHAFT_N1, N1, false));
    }
    // drzwi odwracacza ciągu
    for k in 0..DOORS {
        for p in door(k) {
            v.push((p, NACELLE, Door(k), true));
        }
    }
    v
}

/// Dokłada oba silniki do siatki samolotu: lewy z osią w punkcie `c` (wlot), prawy – jego odbicie.
pub fn add(mesh: &mut MeshBuilder, c: Vec3) {
    let part = Part::Engine.id();
    for (p, m, mv, skin) in pieces() {
        let (l, r) = match mv {
            Mover::Fixed => (node::STATIC, node::STATIC),
            Mover::N1 => (N1, N1 + 1),
            Mover::N2 => (N2, N2 + 1),
            Mover::Door(k) => (REV + k as u32, REV + (DOORS + k) as u32),
        };
        let flags = part | if skin { F_SKIN } else { 0 };
        let p = p.transformed(|q| q + c);
        mesh.add(&p, m, flags | node::bits(l));
        mesh.add(&p.mirrored_z(), m, flags | node::bits(r));
    }
}

/// Obroty wirników i drzwi odwracacza w bieżącym stanie (lewy silnik; prawy przez odbicie).
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState, c: Vec3) {
    let mirror = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
    let mut set = |n: u32, rn: u32, m: Mat4| {
        out[n as usize] = world * m;
        out[rn as usize] = world * mirror * m * mirror;
    };
    let spin = |a: f32| Mat4::from_translation(c) * Mat4::from_rotation_x(a) * Mat4::from_translation(-c);
    set(N1, N1 + 1, spin(st.n1_turn));
    set(N2, N2 + 1, spin(st.n2_turn));
    // drzwi: tył wchodzi do kanału obejścia (zamyka go), przód wychyla się na zewnątrz – strumień idzie do przodu
    for (k, &d) in DOOR_AT.iter().enumerate() {
        let a = d.to_radians();
        let p = c + rp(DOOR_PIVOT.0, DOOR_PIVOT.1, a);
        let t = Vec3::new(0.0, -a.sin(), a.cos());
        set(REV + k as u32, REV + (DOORS + k) as u32, hinge(p, p + t, -st.reverser.clamp(0.0, 1.0) * 45f32.to_radians()));
    }
}

/// Węzły wirników (do rozmycia ruchu): N1 i N2 obu silników.
pub const ROTORS: [u32; 4] = [N1, N1 + 1, N2, N2 + 1];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fan_fits_its_case() {
        // wentylator 68,3 cala, łopaty mieszczą się w obudowie, gondola ok. 2,3 m średnicy
        assert!((2.0f32 * 0.862 - 1.735).abs() < 0.02);
        assert!(table(&INLET, 0.85) > 0.862 && table(&DUCT, 0.9) > 0.862);
        assert!((2.0 * table(&OUTER, 1.0) - 2.30).abs() < 0.1);
    }

    #[test]
    fn rotor_rows_sit_in_the_core_channel() {
        for x in [1.13, 1.5, 2.0, 2.45, 2.9] {
            assert!(table(&DRUM, x) < table(&CASE, x) - 0.05, "kanał rdzenia w x = {x}");
            assert!(table(&CASE, x) < table(&CORE_COWL, x), "rdzeń pod osłoną w x = {x}");
        }
    }

    #[test]
    fn reverser_door_closes_the_bypass_duct() {
        let st = PlaneState { reverser: 1.0, ..Default::default() };
        let mut out = [Mat4::IDENTITY; node::COUNT];
        pose(&mut out, Mat4::IDENTITY, &st, Vec3::ZERO);
        // tylna krawędź górnych drzwi wchodzi do kanału, przednia wychodzi na zewnątrz
        let a = DOOR_AT[0].to_radians();
        let aft = out[REV as usize].transform_point3(rp(DOOR_X.1, table(&OUTER, DOOR_X.1), a));
        let fwd = out[REV as usize].transform_point3(rp(DOOR_X.0, table(&OUTER, DOOR_X.0), a));
        let r = |p: Vec3| (p.y * p.y + p.z * p.z).sqrt();
        assert!(r(aft) < table(&CORE_COWL, aft.x) + 0.2, "tył drzwi {}", r(aft));
        assert!(r(fwd) > table(&OUTER, DOOR_X.0) + 0.1);
    }
}
