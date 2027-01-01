//! Okna pasażerskie A320, rysowane od zera według zdjęć: otwór w poszyciu z kutą ramą i nitami, gumowa uszczelka
//! z dwiema akrylowymi szybami, pierścień mocujący, osłona przeciwkurzowa, ramka w wykładzinie, szyba ochronna i roleta.
//! Szyby są przezroczyste: z kabiny widać świat, a z zewnątrz wnętrze kabiny.
//!
//! Jedno okno prawej burty (`SHOW`) daje się rozłożyć na części (`PlaneState::win_open`) i ma ruchomą roletę
//! (`PlaneState::shade`). Grubości szyb i uszczelek są przybliżone. Wymiary w układzie pomiarów `a320.rs`.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Mat4, Vec3};

use super::a320::{node, pt, Part, PlaneState};
use super::a320_cabfit::has_window;
use super::a320_cabin::inner;
use super::a320_skin::{at_height, EXIT_X, WINDOWS, WINDOW_H, WINDOW_W, WINDOW_Y};
use crate::geom::{lin, smooth, Finish, Mat, MeshBuilder, Piece};

/// Węzły okna pokazowego: roleta, ramka wykładziny, szyba ochronna, środkowa szyba, uszczelka, szyba zewnętrzna.
pub const N_SHADE: u32 = 320;
pub const N_TRIM: u32 = 321;
pub const N_SCRATCH: u32 = 322;
pub const N_MIDDLE: u32 = 323;
pub const N_SEAL: u32 = 324;
pub const N_OUTER: u32 = 325;
/// Ciemne otwory po zdjętych klapach wyjść (cztery; widoczne dopiero przy otwartej klapie).
pub const N_HATCH_HOLE: u32 = 326;

/// Okno, które można rozłożyć (numer w `WINDOWS`, prawa burta).
pub const SHOW: usize = 6;
/// Wysuw części do kabiny przy rozłożeniu (m), w kolejności węzłów od `N_SHADE`.
const OUT: [f32; 6] = [0.50, 0.50, 0.385, 0.27, 0.17, 0.075];

/// Otwór w poszyciu (szerokość, wysokość) – prostokąt; narożniki zakrywa pierścień z farby.
pub const CUT: (f32, f32) = (0.246, 0.346);

const GLASS: Mat = Mat::glass(0x54646f).finish(Finish::CabinGlass);
const PAINT: Mat = super::a320::PAINT;
const RING: Mat = Mat::new(0xb2b6ba, 0.5);
/// Szkło części pokazowych: wyraźniejsze odbicia, żeby było widać szybę, a nie tylko jej brzeg.
const CLEAR: Mat = Mat::glass(0xcfe6ec).finish(Finish::OpticalGlass);
const RUBBER: Mat = Mat::new(0x202328, 0.25);
const PRIMER: Mat = Mat::new(0x8a9a4e, 0.25);
const RIVET: Mat = Mat::new(0x9fae63, 0.35);
const FOIL: Mat = Mat::metal(0xc9cdd0, 0.6);
const RIM: Mat = Mat::new(0xa8dbe0, 0.7);
const STEEL: Mat = Mat::metal(0xb4b8bc, 0.6);
const FRAME: Mat = Mat::new(0xe2dfd7, 0.15);
const WELL: Mat = Mat::new(0xebe8e0, 0.15);
const GASKET: Mat = Mat::new(0x6d7278, 0.2);
const SHADE: Mat = Mat::new(0xf0efe9, 0.3);
const GRIP: Mat = Mat::new(0xb9bcbd, 0.35);
const DARK: Mat = Mat::new(0x24272c, 0.3);

/// Obrys okna wokół środka: (szerokość, wysokość, promień). Zawsze tyle samo punktów, także dla ostrych narożników,
/// i podzielone boki, żeby pas szedł po krzywiźnie burty.
pub(crate) fn outline(w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    let (hx, hy) = (w * 0.5 - r, h * 0.5 - r);
    let corner = |k: usize, i: usize| {
        let (sx, sy) = [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][k % 4];
        let a = (k as f32 + i as f32 / 9.0) * FRAC_PI_2;
        (sx * hx + r * a.cos(), sy * hy + r * a.sin())
    };
    let mut v = Vec::new();
    for k in 0..4 {
        v.extend((0..=9).map(|i| corner(k, i)));
        let (a, b) = (corner(k, 9), corner(k + 1, 0));
        v.extend((1..6).map(|i| { let t = i as f32 / 6.0; (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t) }));
    }
    v
}

/// Punkt lewej burty przy oknie `c`: od poszycia o `off` wzdłuż normalnej (ujemne – do środka).
fn skin(c: (f32, f32), q: (f32, f32), off: f32) -> Vec3 {
    let (p, n) = at_height(c.0 + q.0, c.1 + q.1);
    p + n * off
}
/// Punkt przy wykładzinie kabiny: `d` – w stronę kabiny.
fn wall(x: f32, q: (f32, f32), d: f32) -> Vec3 {
    let y = WINDOW_Y + q.1;
    pt(x + q.0, y, inner(x + q.0, y) - d)
}

/// Pasy między kolejnymi obrysami (szerokość, wysokość, promień, głębokość).
fn rings(list: &[(f32, f32, f32, f32)], f: impl Fn((f32, f32), f32) -> Vec3) -> Piece {
    Piece::loft(&list.iter().map(|&(w, h, r, d)| outline(w, h, r).into_iter().map(|q| f(q, d)).collect()).collect::<Vec<_>>(), false)
}
/// Pełna płytka o obrysie okna.
fn sheet(w: f32, h: f32, r: f32, d: f32, f: impl Fn((f32, f32), f32) -> Vec3) -> Piece {
    let o = outline(w, h, r);
    Piece::loft(&(0..=5).map(|k| o.iter().map(|q| f((q.0 * k as f32 / 5.0, q.1 * k as f32 / 5.0), d)).collect()).collect::<Vec<_>>(), false)
}

/// Okno w poszyciu albo w klapie czy drzwiach: pierścień z farby do prostokątnego otworu (gdy `cut`), metalowa ramka,
/// uszczelka i szyba zewnętrzna. `lift` – odsunięcie od poszycia.
pub(crate) fn outside(c: (f32, f32), size: (f32, f32, f32), lift: f32, cut: bool) -> Vec<(Piece, Mat)> {
    let (w, h, r) = size;
    let f = |q: (f32, f32), d: f32| skin(c, q, d + lift);
    let mut v = Vec::new();
    if cut {
        v.push((rings(&[(CUT.0 + 0.006, CUT.1 + 0.006, 0.0005, -0.0006), (w + 0.018, h + 0.018, r + 0.009, 0.0004)], f), PAINT));
    }
    v.push((rings(&[(w + 0.019, h + 0.019, r + 0.009, 0.0022), (w + 0.013, h + 0.013, r + 0.006, 0.0022)], f), RUBBER));
    v.push((rings(&[(w + 0.013, h + 0.013, r + 0.006, 0.0028), (w - 0.012, h - 0.012, r - 0.006, 0.0020)], f), RING));
    v.push((rings(&[(w - 0.012, h - 0.012, r - 0.006, 0.0020), (w - 0.020, h - 0.020, r - 0.010, -0.003), (w - 0.022, h - 0.022, r - 0.011, -0.012)], f), RUBBER));
    v.push((sheet(w - 0.018, h - 0.018, r - 0.009, -0.004, f), GLASS));
    v
}

/// Wymiary okna (szerokość, wysokość, promień narożników).
pub(crate) const SIZE: (f32, f32, f32) = (WINDOW_W, WINDOW_H, 0.104);

pub fn add(mesh: &mut MeshBuilder) {
    let (fus, cab) = (Part::Fuselage.id(), Part::Cabin.id());
    for (k, x) in WINDOWS.into_iter().enumerate() {
        let c = (x, WINDOW_Y);
        let show = k == SHOW;
        // ta sama część po obu burtach; w oknie pokazowym prawa ma własny węzeł
        let mut put = |p: &Piece, m: Mat, part: u32, n: u32| {
            mesh.add(p, m, part);
            mesh.add(&p.mirrored_z(), m, part | if show { node::bits(n) } else { 0 });
        };
        let f = |q: (f32, f32), d: f32| skin(c, q, d);
        // okna w klapach wyjść nad skrzydłem rysuje klapa (`a320_skin`)
        let exit = EXIT_X.iter().any(|e| (e - x).abs() < 0.01);
        if !exit {
            let o = outside(c, SIZE, 0.0, true);
            for (i, (p, m)) in o.iter().enumerate() {
                // szyba zewnętrzna i uszczelka wyjeżdżają, ramka zostaje w kadłubie
                put(p, *m, fus, if i == 4 { N_OUTER } else { 0 });
            }
        }
        if show {
            // grubości szyb, uszczelka w kształcie litery U i pierścień z zakrętkami
            put(&rings(&[(0.222, 0.322, 0.095, -0.004), (0.222, 0.322, 0.095, -0.013)], f), RIM, fus, N_OUTER);
            put(&rings(&[(0.222, 0.322, 0.095, -0.013), (0.212, 0.312, 0.090, -0.013)], f), RIM, fus, N_OUTER);
            put(&rings(&[(0.206, 0.306, 0.087, -0.014), (0.240, 0.340, 0.104, -0.014), (0.240, 0.340, 0.104, -0.030), (0.206, 0.306, 0.087, -0.030), (0.206, 0.306, 0.087, -0.014)], f), RUBBER, fus, N_SEAL);
            put(&sheet(0.222, 0.322, 0.095, -0.022, f), CLEAR, fus, N_MIDDLE);
            put(&rings(&[(0.222, 0.322, 0.095, -0.022), (0.222, 0.322, 0.095, -0.027), (0.212, 0.312, 0.090, -0.027)], f), RIM, fus, N_MIDDLE);
            put(&rings(&[(0.212, 0.312, 0.090, -0.032), (0.246, 0.346, 0.106, -0.032), (0.246, 0.346, 0.106, -0.037), (0.212, 0.312, 0.090, -0.037), (0.212, 0.312, 0.090, -0.032)], f), STEEL, fus, N_MIDDLE);
            let o = outline(0.229, 0.329, 0.098);
            for i in 0..8 {
                let q = o[(i * o.len() / 8 + 4) % o.len()];
                put(&Piece::tube(f(q, -0.036), f(q, -0.046), 0.0065, 10), STEEL, fus, N_MIDDLE);
            }
            put(&rings(&[(0.285, 0.385, 0.120, -0.046), (0.330, 0.450, 0.110, -0.075), (0.420, 0.560, 0.080, -0.085)], f), FOIL, cab, 0);
        }
        // otworek w środkowej szybie (wyrównuje ciśnienie)
        let dot = |q: (f32, f32), d: f32| skin((x, WINDOW_Y - 0.125), q, d);
        put(&sheet(0.006, 0.006, 0.0029, -0.0275, dot), DARK, fus, N_MIDDLE);
        put(&sheet(0.006, 0.006, 0.0029, -0.0215, dot), DARK, fus, N_MIDDLE);
        // widoczny z kabiny bok uszczelki zasłania kutą ramę
        put(&rings(&[(0.234, 0.334, 0.101, -0.010), (0.232, 0.332, 0.100, -0.036), (0.252, 0.352, 0.106, -0.0405)], f), GASKET, fus, N_SEAL);
        if !has_window(x) {
            continue;
        }
        // ramka w wykładzinie: płaski kołnierz, studzienka ze stopniem i uszczelka szyby ochronnej
        let g = |q: (f32, f32), d: f32| wall(x, q, d);
        put(&rings(&[(0.366, 0.490, 0.090, 0.0012), (0.350, 0.474, 0.098, 0.0065), (0.312, 0.434, 0.098, 0.0085), (0.300, 0.420, 0.096, 0.0060)], g), FRAME, cab, N_TRIM);
        put(&rings(&[(0.300, 0.420, 0.096, 0.0060), (0.285, 0.403, 0.100, -0.006), (0.276, 0.392, 0.102, -0.016)], g), WELL, cab, N_TRIM);
        put(&rings(&[(0.276, 0.392, 0.102, -0.016), (0.268, 0.382, 0.102, -0.016)], g), GRIP, cab, N_TRIM);
        put(&rings(&[(0.268, 0.382, 0.102, -0.016), (0.256, 0.366, 0.104, -0.036)], g), WELL, cab, N_TRIM);
        put(&rings(&[(0.256, 0.366, 0.104, -0.0355), (0.244, 0.352, 0.100, -0.0375)], g), GASKET, cab, N_TRIM);
        // osłona przeciwkurzowa między ramką a kadłubem
        put(&Piece::loft(&[outline(0.262, 0.372, 0.106).into_iter().map(|q| g(q, -0.038)).collect(), outline(0.250, 0.352, 0.106).into_iter().map(|q| f(q, -0.030)).collect()], false), GASKET, cab, N_TRIM);
        put(&sheet(0.250, 0.358, 0.102, -0.040, g), GLASS, cab, N_SCRATCH);
        if show {
            put(&rings(&[(0.250, 0.358, 0.102, -0.040), (0.250, 0.358, 0.102, -0.043), (0.243, 0.351, 0.099, -0.043)], g), RIM, cab, N_SCRATCH);
        }
        // roleta: arkusz z dolną listwą i wgłębionym uchwytem; górna część chowa się za wykładziną
        let down = if show { 0.0 } else { [0.03f32, 0.03, 0.14, 0.03, 0.03, 0.20, 0.03, 0.09][(k * 3) % 8] };
        let top = 0.186f32;
        let mut shade = |p: &Piece, m: Mat, right: bool| {
            if right {
                mesh.add(&p.mirrored_z(), m, cab | if show { node::bits(N_SHADE) } else { 0 });
            } else {
                mesh.add(p, m, cab);
            }
        };
        for right in [false, true] {
            // arkusz rolety pokazowej jest pełnej długości, żeby dało się go zsunąć
            let (b, t) = if show && right { (top - 0.030, top + 0.34) } else { (top - down.max(0.03), top + 0.01) };
            let s = |dx: f32, y: f32, d: f32| g((dx, y), -0.030 + d);
            shade(&Piece::grid(&[-0.131, 0.0, 0.131], &lin(b, t, 7), |dx, y| s(dx, y, 0.0), None), SHADE, right);
            shade(&Piece::loft(&[-0.128f32, 0.128].map(|dx| vec![s(dx, b, -0.001), s(dx, b - 0.003, 0.003), s(dx, b + 0.002, 0.008), s(dx, b + 0.014, 0.007), s(dx, b + 0.017, 0.0)]), true), SHADE, right);
            shade(&Piece::loft(&[-0.038f32, 0.038].map(|dx| vec![s(dx, b + 0.003, 0.006), s(dx, b + 0.004, 0.016), s(dx, b + 0.009, 0.016), s(dx, b + 0.012, 0.006)]), true), GRIP, right);
        }
    }
}

/// Kute ramy okien w szkielecie: kołnierz przynitowany do poszycia i stojąca krawędź, w której siedzi uszczelka.
pub fn frames(mesh: &mut MeshBuilder) {
    for x in WINDOWS {
        let f = |q: (f32, f32), d: f32| skin((x, WINDOW_Y), q, d);
        let part = Part::Fuselage.id();
        let list = [(0.244, 0.344, 0.106, -0.004), (0.244, 0.344, 0.106, -0.040), (0.256, 0.356, 0.110, -0.040), (0.262, 0.362, 0.112, -0.016), (0.350, 0.450, 0.140, -0.014), (0.352, 0.452, 0.141, -0.005)];
        mesh.add_sym(&rings(&list, f), PRIMER, part);
        // dwa rzędy nitów
        for (w, h, r, n) in [(0.286f32, 0.386f32, 0.120f32, 26usize), (0.326, 0.426, 0.132, 30)] {
            let o = outline(w, h, r);
            for i in 0..n {
                let t = i as f32 / n as f32 * o.len() as f32;
                let (a, b) = (o[t as usize % o.len()], o[(t as usize + 1) % o.len()]);
                let q = (a.0 + (b.0 - a.0) * t.fract(), a.1 + (b.1 - a.1) * t.fract());
                // płaski łebek: sześciokątny stożek
                let ring = |r: f32, d: f32| (0..6).map(|k| { let a = k as f32 / 6.0 * TAU; f((q.0 + r * a.cos(), q.1 + r * a.sin()), d) }).collect::<Vec<_>>();
                mesh.add_sym(&Piece::loft(&[ring(0.0048, -0.013), ring(0.0036, -0.0175), ring(0.0002, -0.0180)], false), RIVET, part);
            }
        }
    }
}

/// Kierunek do środka kabiny przy oknie pokazowym (prawa burta).
fn inward() -> Vec3 {
    let n = at_height(WINDOWS[SHOW], WINDOW_Y).1;
    Vec3::new(-n.x, -n.y, n.z)
}

pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    // najpierw rusza ramka, na końcu szyba zewnętrzna – w takiej kolejności rozbiera je mechanik
    for (i, d) in OUT.into_iter().enumerate() {
        let lag = 0.09 * i.saturating_sub(1) as f32;
        let t = smooth(lag, lag + 0.64, st.win_open.clamp(0.0, 1.0));
        out[N_SHADE as usize + i] = world * Mat4::from_translation(inward() * d * t);
    }
    let x = WINDOWS[SHOW];
    let slide = (wall(x, (0.0, -0.155), 0.0) - wall(x, (0.0, 0.155), 0.0)) * st.shade.clamp(0.0, 1.0);
    out[N_SHADE as usize] *= Mat4::from_translation(Vec3::new(slide.x, slide.y, -slide.z));
    for i in 0..4 {
        out[N_HATCH_HOLE as usize + i] = if st.dr.hatch[i] > 0.005 { world } else { Mat4::from_scale(Vec3::ZERO) };
    }
}

/// Podpisy okna z bliska (prawa burta): roleta, szyba ochronna, otworek, ramka.
pub fn marks(shade: f32) -> [Vec3; 4] {
    let x = WINDOWS[SHOW];
    let r = |v: Vec3| Vec3::new(v.x, v.y, -v.z);
    [r(wall(x, (-0.05, 0.165 - 0.31 * shade.clamp(0.0, 1.0)), -0.02)), r(wall(x, (-0.06, -0.10), -0.04)), r(skin((x, WINDOW_Y), (0.0, -0.125), -0.027)), r(wall(x, (-0.165, 0.0), 0.006))]
}

/// Podpisy rozłożonego okna: ramka, szyba ochronna, środkowa, uszczelka, zewnętrzna, rama kadłuba.
pub fn marks_open() -> [Vec3; 6] {
    let x = WINDOWS[SHOW];
    let c = |q: (f32, f32), i: usize, d: f32| {
        let v = skin((x, WINDOW_Y), q, d);
        Vec3::new(v.x, v.y, -v.z) + inward() * if i < 6 { OUT[i] } else { 0.0 }
    };
    [c((0.0, 0.225), 1, -0.10), c((0.0, 0.177), 2, -0.065), c((0.0, 0.159), 3, -0.024), c((0.0, 0.167), 4, -0.020), c((0.0, 0.159), 5, -0.008), c((-0.085, 0.150), 6, -0.040)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prostokątny otwór w poszyciu i w wykładzinie nie wystaje spod swoich ramek.
    #[test]
    fn rings_cover_the_cuts() {
        let inside = |(x, y): (f32, f32), (w, h, r): (f32, f32, f32)| {
            let (dx, dy) = ((x - (w * 0.5 - r)).max(0.0), (y - (h * 0.5 - r)).max(0.0));
            dx.hypot(dy) < r
        };
        let (w, h) = super::super::a320_cabfit::WIN_HOLE;
        assert!(inside((w, h), (0.366, 0.490, 0.090)), "narożnik wykładziny wystaje spod ramki");
        assert!(w * 2.0 > 0.290 && h * 2.0 > 0.408, "wykładzina wchodzi w studzienkę");
        assert!(CUT.0 > SIZE.0 && CUT.1 > SIZE.1);
    }

    /// Rozłożone części nie przechodzą przez siebie: każda następna jest bliżej kadłuba.
    #[test]
    fn parts_open_in_order() {
        assert!(OUT[1..].windows(2).all(|w| w[0] > w[1] + 0.08));
        assert_eq!(outline(0.2, 0.3, 0.1).len(), outline(0.4, 0.4, 0.0005).len());
    }
}
