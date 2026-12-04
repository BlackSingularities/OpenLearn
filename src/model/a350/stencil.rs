//! Napisy i znaki obsługowe na poszyciu (drzwi pasażerskie, drzwi ładowni, luki): prosty krój kreskowy
//! wersalików i cyfr, strzałki, przerywane obwódki, trójkąt ostrzegawczy i znak wyjścia. Wszystko to nakładki
//! z pola odległości (`fus::decal`) rozpięte na powierzchni przez funkcję `at(u, v, odsunięcie)`, gdzie
//! (u, v) to metry na płaszczyźnie napisu: u w prawo dla patrzącego, v w górę.

use super::fus::{decal, seg_dist};
use crate::geom::{refine, Mat, MeshBuilder};
use glam::{Vec2, Vec3};

pub const RED: Mat = Mat::new(0xc8202a, 0.4);
pub const BLACK: Mat = Mat::new(0x1d2026, 0.35);
/// Linia styku (szczelina wokół luku).
pub const SEAM_MARK: Mat = Mat::new(0x59616a, 0.2);
pub const GREY: Mat = Mat::new(0x8d949c, 0.4);
pub const GREEN: Mat = Mat::new(0x1e9e4a, 0.4);
pub const WHITE: Mat = Mat::new(0xf4f6f8, 0.4);
pub const YELLOW: Mat = Mat::new(0xf2c21b, 0.4);

fn l(pts: &[[f32; 2]]) -> Vec<Vec2> {
    pts.iter().map(|p| Vec2::new(p[0], p[1])).collect()
}

/// Łuk elipsy (stopnie) jako łamana.
fn arc(c: [f32; 2], r: [f32; 2], a0: f32, a1: f32) -> Vec<Vec2> {
    let n = (((a1 - a0).abs() / 15.0).ceil() as usize).max(2);
    (0..=n)
        .map(|i| {
            let a = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians();
            Vec2::new(c[0] + r[0] * a.cos(), c[1] + r[1] * a.sin())
        })
        .collect()
}

fn join(parts: &[Vec<Vec2>]) -> Vec<Vec2> {
    parts.concat()
}

/// Wersaliki, cyfry i kilka znaków (wysokość 1): kreski i szerokość.
fn glyph(ch: char) -> (Vec<Vec<Vec2>>, f32) {
    match ch {
        'A' => (vec![l(&[[0.0, 0.0], [0.3, 1.0], [0.6, 0.0]]), l(&[[0.11, 0.36], [0.49, 0.36]])], 0.6),
        'B' => (vec![join(&[l(&[[0.08, 0.0], [0.08, 1.0], [0.34, 1.0]]), arc([0.34, 0.76], [0.2, 0.24], 90.0, -90.0), l(&[[0.08, 0.52], [0.38, 0.52]]), arc([0.38, 0.26], [0.22, 0.26], 90.0, -90.0), l(&[[0.08, 0.0]])])], 0.64),
        'C' => (vec![arc([0.36, 0.5], [0.3, 0.5], 45.0, 315.0)], 0.64),
        'D' => (vec![join(&[l(&[[0.08, 0.0], [0.08, 1.0], [0.3, 1.0]]), arc([0.3, 0.5], [0.3, 0.5], 90.0, -90.0), l(&[[0.08, 0.0]])])], 0.66),
        'E' => (vec![l(&[[0.56, 1.0], [0.08, 1.0], [0.08, 0.0], [0.56, 0.0]]), l(&[[0.08, 0.52], [0.46, 0.52]])], 0.6),
        'F' => (vec![l(&[[0.56, 1.0], [0.08, 1.0], [0.08, 0.0]]), l(&[[0.08, 0.52], [0.44, 0.52]])], 0.58),
        'G' => (vec![join(&[arc([0.36, 0.5], [0.3, 0.5], 40.0, 360.0), l(&[[0.4, 0.5]])])], 0.68),
        'H' => (vec![l(&[[0.08, 0.0], [0.08, 1.0]]), l(&[[0.56, 0.0], [0.56, 1.0]]), l(&[[0.08, 0.52], [0.56, 0.52]])], 0.64),
        'I' => (vec![l(&[[0.1, 0.0], [0.1, 1.0]])], 0.2),
        'J' => (vec![join(&[l(&[[0.45, 1.0]]), arc([0.25, 0.25], [0.2, 0.25], 0.0, -180.0)])], 0.53),
        'K' => (vec![l(&[[0.08, 0.0], [0.08, 1.0]]), l(&[[0.56, 1.0], [0.08, 0.4]]), l(&[[0.24, 0.6], [0.58, 0.0]])], 0.6),
        'L' => (vec![l(&[[0.08, 1.0], [0.08, 0.0], [0.54, 0.0]])], 0.58),
        'M' => (vec![l(&[[0.08, 0.0], [0.08, 1.0], [0.38, 0.3], [0.68, 1.0], [0.68, 0.0]])], 0.76),
        'N' => (vec![l(&[[0.08, 0.0], [0.08, 1.0], [0.6, 0.0], [0.6, 1.0]])], 0.68),
        'O' | '0' => (vec![arc([0.34, 0.5], [0.3, 0.5], 0.0, 360.0)], 0.68),
        'P' => (vec![join(&[l(&[[0.08, 0.0], [0.08, 1.0], [0.34, 1.0]]), arc([0.34, 0.74], [0.24, 0.26], 90.0, -90.0), l(&[[0.08, 0.48]])])], 0.62),
        'Q' => (vec![arc([0.34, 0.5], [0.3, 0.5], 0.0, 360.0), l(&[[0.42, 0.22], [0.66, -0.04]])], 0.68),
        'R' => (vec![join(&[l(&[[0.08, 0.0], [0.08, 1.0], [0.34, 1.0]]), arc([0.34, 0.74], [0.24, 0.26], 90.0, -90.0), l(&[[0.08, 0.48]])]), l(&[[0.34, 0.48], [0.6, 0.0]])], 0.64),
        'S' => (vec![join(&[arc([0.3, 0.75], [0.22, 0.25], 30.0, 270.0), arc([0.3, 0.25], [0.24, 0.25], 90.0, -150.0)])], 0.6),
        'T' => (vec![l(&[[0.0, 1.0], [0.6, 1.0]]), l(&[[0.3, 1.0], [0.3, 0.0]])], 0.6),
        'U' => (vec![join(&[l(&[[0.08, 1.0], [0.08, 0.3]]), arc([0.33, 0.3], [0.25, 0.3], 180.0, 360.0), l(&[[0.58, 1.0]])])], 0.66),
        'V' => (vec![l(&[[0.0, 1.0], [0.3, 0.0], [0.6, 1.0]])], 0.6),
        'W' => (vec![l(&[[0.0, 1.0], [0.2, 0.0], [0.4, 0.7], [0.6, 0.0], [0.8, 1.0]])], 0.8),
        'X' => (vec![l(&[[0.0, 0.0], [0.56, 1.0]]), l(&[[0.0, 1.0], [0.56, 0.0]])], 0.56),
        'Y' => (vec![l(&[[0.0, 1.0], [0.3, 0.5], [0.6, 1.0]]), l(&[[0.3, 0.5], [0.3, 0.0]])], 0.6),
        'Z' => (vec![l(&[[0.04, 1.0], [0.56, 1.0], [0.04, 0.0], [0.56, 0.0]])], 0.6),
        '1' => (vec![l(&[[0.08, 0.8], [0.26, 1.0], [0.26, 0.0]])], 0.42),
        '2' => (vec![join(&[arc([0.3, 0.72], [0.25, 0.28], 160.0, -35.0), l(&[[0.04, 0.0], [0.56, 0.0]])])], 0.6),
        '3' => (vec![join(&[arc([0.3, 0.75], [0.24, 0.25], 150.0, -90.0), arc([0.3, 0.26], [0.26, 0.26], 90.0, -150.0)])], 0.6),
        '4' => (vec![l(&[[0.45, 0.0], [0.45, 1.0], [0.02, 0.3], [0.6, 0.3]])], 0.62),
        '5' => (vec![join(&[l(&[[0.54, 1.0], [0.12, 1.0], [0.1, 0.56]]), arc([0.3, 0.32], [0.26, 0.32], 130.0, -150.0)])], 0.6),
        '6' => (vec![arc([0.32, 0.3], [0.26, 0.3], 0.0, 360.0), l(&[[0.48, 1.0], [0.1, 0.4]])], 0.62),
        '7' => (vec![l(&[[0.04, 1.0], [0.56, 1.0], [0.22, 0.0]])], 0.6),
        '8' => (vec![arc([0.3, 0.76], [0.21, 0.24], 0.0, 360.0), arc([0.3, 0.27], [0.26, 0.27], 0.0, 360.0)], 0.6),
        '9' => (vec![arc([0.3, 0.7], [0.26, 0.3], 0.0, 360.0), l(&[[0.54, 0.62], [0.18, 0.0]])], 0.62),
        '.' => (vec![l(&[[0.1, 0.0], [0.1, 0.02]])], 0.24),
        ',' => (vec![l(&[[0.12, 0.04], [0.06, -0.12]])], 0.24),
        ':' => (vec![l(&[[0.1, 0.0], [0.1, 0.02]]), l(&[[0.1, 0.6], [0.1, 0.62]])], 0.24),
        '-' => (vec![l(&[[0.06, 0.45], [0.4, 0.45]])], 0.48),
        '/' => (vec![l(&[[0.0, 0.0], [0.4, 1.0]])], 0.42),
        _ => (vec![], 0.36),
    }
}

/// Szerokość napisu (w wysokościach liter).
#[cfg(test)]
fn width(s: &str) -> f32 {
    let w: f32 = s.chars().map(|c| glyph(c).1 + 0.14).sum();
    (w - 0.14).max(0.0)
}

/// Pole kresek: dodatnie w odległości mniejszej niż `hw` od którejś łamanej.
fn strokes_field(strokes: &[Vec<Vec2>], hw: f32, p: Vec2) -> f32 {
    let mut d = f32::MAX;
    for s in strokes {
        for w in s.windows(2) {
            d = d.min(seg_dist(p, w[0], w[1]));
        }
    }
    hw - d
}

/// Płaszczyzna napisów rozpięta na poszyciu.
pub struct Canvas<'a> {
    pub m: &'a mut MeshBuilder,
    pub part: u32,
    /// Punkt powierzchni w (u, v) odsunięty o `lift` na zewnątrz.
    pub at: &'a dyn Fn(f32, f32, f32) -> Vec3,
    /// Odsunięcie nakładek od powierzchni (m).
    pub lift: f32,
}

impl Canvas<'_> {
    /// Kształt z pola `f` (> 0 w środku) w prostokącie (u0, v0)–(u1, v1), siatka co `res` m; `dz` – dodatkowe
    /// odsunięcie (warstwa nad warstwą).
    pub fn shape(&mut self, mat: Mat, b: [f32; 4], res: f32, dz: f32, f: &dyn Fn(f32, f32) -> f32) {
        let us = refine(&[b[0], b[2]], res);
        let vs = refine(&[b[1], b[3]], res);
        let at = self.at;
        let lift = self.lift + dz;
        self.m.add(&decal(&us, &vs, f, &|u, v| at(u, v, lift)), mat, self.part);
    }

    /// Jedna linia tekstu: lewy koniec linii pisma w (u, v), wysokość liter `h`.
    pub fn text(&mut self, mat: Mat, s: &str, u: f32, v: f32, h: f32) {
        let mut x = u;
        for ch in s.chars() {
            let (st, adv) = glyph(ch);
            if !st.is_empty() {
                let pts: Vec<Vec<Vec2>> = st.iter().map(|l| l.iter().map(|p| Vec2::new(x, v) + *p * h).collect()).collect();
                let hw = 0.075 * h;
                let b = [x - 0.15 * h, v - 0.2 * h, x + (adv + 0.15) * h, v + 1.15 * h];
                self.shape(mat, b, h / 9.0, 0.0, &|a, c| strokes_field(&pts, hw, Vec2::new(a, c)));
            }
            x += (adv + 0.14) * h;
        }
    }

    /// Kilka linii od góry: pierwsza linia pisma w `v_top`, odstęp 1,5 wysokości.
    pub fn lines(&mut self, mat: Mat, lines: &[&str], u: f32, v_top: f32, h: f32) {
        for (i, s) in lines.iter().enumerate() {
            self.text(mat, s, u, v_top - i as f32 * 1.5 * h, h);
        }
    }

    /// Strzałka z grotem od `a` do `b`, grubość `w`.
    pub fn arrow(&mut self, mat: Mat, a: Vec2, b: Vec2, w: f32) {
        let d = (b - a).normalize();
        let n = d.perp();
        let head = (2.6 * w).min((b - a).length() * 0.5);
        let base = b - d * head;
        let tri = [b, base + n * w * 1.1, base - n * w * 1.1];
        let f = move |u: f32, v: f32| {
            let p = Vec2::new(u, v);
            let shaft = w / 2.0 - seg_dist(p, a, base);
            shaft.max(in_tri(p, tri))
        };
        let lo = a.min(b) - Vec2::splat(w * 1.5);
        let hi = a.max(b) + Vec2::splat(w * 1.5);
        self.shape(mat, [lo.x, lo.y, hi.x, hi.y], w / 4.0, 0.0, &f);
    }

    /// Obwódka zaokrąglonego prostokąta (środek, półwymiary, promień narożnika), grubość `w`; `dash` – długość
    /// kreski (0 – ciągła).
    pub fn frame(&mut self, mat: Mat, c: Vec2, half: Vec2, r: f32, w: f32, dash: f32) {
        let f = move |u: f32, v: f32| {
            let p = Vec2::new(u, v) - c;
            let band = w / 2.0 - round_box(p, half, r).abs();
            if dash <= 0.0 {
                return band;
            }
            // położenie wzdłuż obwodu w przybliżeniu z kąta (wystarcza do rytmu kresek)
            let per = 4.0 * (half.x + half.y);
            let t = (p.y.atan2(p.x) / std::f32::consts::TAU + 0.5) * per;
            let ph = (t / dash).rem_euclid(2.0);
            band.min(if ph < 1.0 { 1.0 } else { -1.0 })
        };
        let e = half + Vec2::splat(w);
        self.shape(mat, [c.x - e.x, c.y - e.y, c.x + e.x, c.y + e.y], (w / 2.0).min(0.01), 0.0, &f);
    }

    /// Wypełniony zaokrąglony prostokąt.
    pub fn plate(&mut self, mat: Mat, c: Vec2, half: Vec2, r: f32, dz: f32) {
        let f = move |u: f32, v: f32| -round_box(Vec2::new(u, v) - c, half, r);
        self.shape(mat, [c.x - half.x, c.y - half.y, c.x + half.x, c.y + half.y], (half.x.min(half.y) / 8.0).min(0.01), dz, &f);
    }

    /// Koło (wypełnione) albo pierścień (`w` > 0).
    pub fn disc(&mut self, mat: Mat, c: Vec2, r: f32, w: f32, dz: f32) {
        let f = move |u: f32, v: f32| {
            let d = Vec2::new(u, v).distance(c) - r;
            if w > 0.0 { w / 2.0 - d.abs() } else { -d }
        };
        let e = r + w;
        self.shape(mat, [c.x - e, c.y - e, c.x + e, c.y + e], (r / 10.0).min(0.008), dz, &f);
    }

    /// Żółty trójkąt ostrzegawczy z wykrzyknikiem, środek podstawy w `c`, wysokość `s`.
    pub fn warning(&mut self, c: Vec2, s: f32) {
        let tri = [c + Vec2::new(0.0, s), c + Vec2::new(-0.58 * s, 0.0), c + Vec2::new(0.58 * s, 0.0)];
        let b = [c.x - 0.6 * s, c.y - 0.02 * s, c.x + 0.6 * s, c.y + 1.02 * s];
        self.shape(BLACK, b, s / 24.0, 0.0, &|u, v| in_tri(Vec2::new(u, v), tri));
        self.shape(YELLOW, b, s / 24.0, 0.001, &|u, v| in_tri(Vec2::new(u, v), tri) - 0.07 * s);
        let (a, e) = (c + Vec2::new(0.0, 0.68 * s), c + Vec2::new(0.0, 0.36 * s));
        self.shape(BLACK, b, s / 24.0, 0.002, &|u, v| {
            let p = Vec2::new(u, v);
            (0.045 * s - seg_dist(p, a, e)).max(0.05 * s - p.distance(c + Vec2::new(0.0, 0.2 * s)))
        });
    }

    /// Znak wyjścia ewakuacyjnego: zielona tabliczka, biała postać biegnąca w stronę drzwi (`dir` = ±1).
    pub fn exit_sign(&mut self, c: Vec2, h: f32, dir: f32) {
        self.plate(GREEN, c, Vec2::new(0.55 * h, 0.5 * h), 0.04 * h, 0.0);
        let k = |x: f32, y: f32| c + Vec2::new(x * dir, y) * h;
        // drzwi (prostokąt) po stronie biegu i postać: głowa, tułów, ręce, nogi
        let door = [k(0.22, -0.38), k(0.22, 0.36), k(0.46, 0.36), k(0.46, -0.38)];
        let body = vec![
            vec![k(-0.02, 0.2), k(-0.12, -0.08)],
            vec![k(-0.12, -0.08), k(0.02, -0.22), k(0.04, -0.38)],
            vec![k(-0.12, -0.08), k(-0.24, -0.2), k(-0.36, -0.2)],
            vec![k(-0.02, 0.16), k(0.1, 0.06), k(0.18, 0.12)],
            vec![k(-0.02, 0.16), k(-0.18, 0.1), k(-0.26, -0.02)],
        ];
        let head = k(0.03, 0.3);
        let b = [c.x - 0.55 * h, c.y - 0.5 * h, c.x + 0.55 * h, c.y + 0.5 * h];
        self.shape(WHITE, b, h / 40.0, 0.001, &|u, v| {
            let p = Vec2::new(u, v);
            let dr = 0.03 * h - door.windows(2).map(|w| seg_dist(p, w[0], w[1])).fold(f32::MAX, f32::min);
            strokes_field(&body, 0.045 * h, p).max(0.075 * h - p.distance(head)).max(dr)
        });
    }
}

/// Odległość ze znakiem od zaokrąglonego prostokąta (ujemna w środku).
fn round_box(p: Vec2, half: Vec2, r: f32) -> f32 {
    let q = p.abs() - half + Vec2::splat(r);
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r
}

/// Odległość ze znakiem do trójkąta (dodatnia w środku).
fn in_tri(p: Vec2, t: [Vec2; 3]) -> f32 {
    let mut inside = true;
    let mut d = f32::MAX;
    let s = (t[1] - t[0]).perp_dot(t[2] - t[0]).signum();
    for i in 0..3 {
        let (a, b) = (t[i], t[(i + 1) % 3]);
        if (b - a).perp_dot(p - a) * s < 0.0 {
            inside = false;
        }
        d = d.min(seg_dist(p, a, b));
    }
    if inside { d } else { -d }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stencil_char_has_a_glyph() {
        for ch in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.,:-/".chars() {
            assert!(!glyph(ch).0.is_empty(), "{ch}");
        }
        assert!((width("AB") - (0.6 + 0.14 + 0.64)).abs() < 1e-5);
    }

    #[test]
    fn shapes_have_inside_and_outside() {
        assert!(round_box(Vec2::ZERO, Vec2::new(1.0, 0.5), 0.1) < 0.0);
        assert!(round_box(Vec2::new(2.0, 0.0), Vec2::new(1.0, 0.5), 0.1) > 0.0);
        let t = [Vec2::new(0.0, 1.0), Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0)];
        assert!(in_tri(Vec2::new(0.0, 0.3), t) > 0.0 && in_tri(Vec2::new(0.0, 1.5), t) < 0.0);
    }
}
