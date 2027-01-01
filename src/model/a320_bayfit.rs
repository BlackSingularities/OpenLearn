//! Wyposażenie wnęk podwozia A320, rysowane od zera według zdjęć prawdziwych wnęk (praca o prowadzeniu rur we wnęce
//! A320, MDPI Aerospace 2022, 9, 140): stalowe rury w wiązkach z kolorowymi opaskami, zbiornik płynu ściągnięty
//! pasami, wisząca rama z akumulatorem, filtrem i zaworami, klapa rewizyjna w grodzi, czarne wiązki przewodów.
//!
//! Lewa wnęka ma zbiornik układu zielonego, prawa – zespół PTU, który podaje ciśnienie między układem żółtym
//! i zielonym. Wszystko stoi poza drogą chowanych kół i goleni (test w `a320_gear`).
//! Wymiary w układzie pomiarów `a320.rs`.

use std::f32::consts::TAU;

use glam::{Vec2, Vec3};

use super::a320::{pt, Part, DX, DY};
use super::a320_apu::sweep;
use super::a320_gearbay::{MAIN_X, NOSE_X, ROOF};
use crate::geom::{lin, Mat, MeshBuilder, Piece};

const PIPE: Mat = Mat::metal(0xb4b5b0, 0.62);
const PIPE_D: Mat = Mat::metal(0x8f8d86, 0.55);
const TANK: Mat = Mat::metal(0xb9bab6, 0.5);
const BRONZE: Mat = Mat::metal(0x8d7438, 0.5);
const FRAME: Mat = Mat::new(0xc3c8ca, 0.4);
const PANEL: Mat = Mat::new(0xd9cfae, 0.38);
const VALVE: Mat = Mat::metal(0xa7abb0, 0.5);
const CAN: Mat = Mat::new(0x6c7278, 0.4);
const DARK: Mat = Mat::new(0x22252a, 0.35);
const STRAP: Mat = Mat::new(0x2b2d30, 0.3);
const TEAL: Mat = Mat::new(0x2f9c98, 0.4);
const BLUE: Mat = Mat::new(0x3f7fc4, 0.45);
const YELLOW: Mat = Mat::new(0xe2c22f, 0.45);
const GREEN: Mat = Mat::new(0x3f9a50, 0.45);
const WHITE: Mat = Mat::new(0xe9e9e2, 0.4);
const VIOLET: Mat = Mat::new(0x6d56a8, 0.4);
const RED: Mat = Mat::new(0xc0281f, 0.45);
const BOLT: Mat = Mat::metal(0x84888c, 0.6);

/// Zaokrągla załamania łamanej łukiem o promieniu `r`.
fn bend(p: &[Vec3], r: f32) -> Vec<Vec3> {
    let mut out = vec![p[0]];
    for w in p.windows(3) {
        let (a, b, c) = (w[0], w[1], w[2]);
        let k = r.min(0.45 * (a - b).length()).min(0.45 * (c - b).length());
        let (s, e) = (b + (a - b).normalize_or_zero() * k, b + (c - b).normalize_or_zero() * k);
        out.extend(lin(0.0, 1.0, 6).into_iter().map(|t| s.lerp(b, t).lerp(b.lerp(e, t), t)));
    }
    out.push(p[p.len() - 1]);
    out
}

/// Odległość punktu od ściany wnęki, z której wychodzi kierunek `out`.
fn depth(p: Vec3, out: Vec3) -> f32 {
    let main = p.x - DX > 10.0;
    if out.x > 0.5 {
        p.x - DX - if main { MAIN_X.0 } else { NOSE_X.0 - 0.02 }
    } else if out.x < -0.5 {
        if main { MAIN_X.1 + DX - p.x } else { NOSE_X.3 + 0.02 + DX - p.x }
    } else if out.y < -0.5 {
        ROOF + DY - p.y
    } else if main {
        p.z - 0.13
    } else {
        0.512 - p.z
    }
}

/// Oba końce łamanej wprowadza w ścianę, żeby rura nie urywała się w powietrzu.
fn into_wall(p: &[Vec3], a: Vec3, b: Vec3) -> Vec<Vec3> {
    let (s, e) = (p[0], p[p.len() - 1]);
    let mut v = vec![s - a * depth(s, a)];
    v.extend_from_slice(p);
    v.push(e - b * depth(e, b));
    v
}

/// Rysuje w układzie pomiarów, po lewej (`s` = 1) albo prawej stronie (`s` = −1).
struct Kit<'a> {
    m: &'a mut MeshBuilder,
    s: f32,
}

impl Kit<'_> {
    fn add(&mut self, p: &Piece, mat: Mat) {
        let part = Part::Gear.id();
        if self.s < 0.0 {
            self.m.add(&p.mirrored_z(), mat, part);
        } else {
            self.m.add(p, mat, part);
        }
    }
    fn tube(&mut self, a: Vec3, b: Vec3, r: f32, mat: Mat) {
        self.add(&Piece::tube(a, b, r, if r < 0.013 { 10 } else { 22 }), mat);
    }
    fn block(&mut self, c: Vec3, h: Vec3, mat: Mat) {
        for p in Piece::cuboid(c, h) {
            self.add(&p, mat);
        }
    }
    /// Rura z łukami, nakrętkami na końcach i kolorowymi opaskami instalacji co ok. 0,6 m.
    fn pipe(&mut self, p: &[Vec3], r: f32, mat: Mat, bands: bool) {
        let line = bend(p, 6.0 * r);
        self.add(&sweep(&line, r), mat);
        for (a, b) in [(line[0], line[1]), (line[line.len() - 1], line[line.len() - 2])] {
            let d = (b - a).normalize_or(Vec3::X);
            self.tube(a, a + d * 2.2 * r, r * 1.5, PIPE_D);
        }
        if !bands {
            return;
        }
        for w in p.windows(2) {
            let (l, d) = ((w[1] - w[0]).length(), (w[1] - w[0]).normalize_or(Vec3::X));
            let n = (l / 0.6).round() as usize;
            for i in 0..n {
                let c = w[0] + d * l * (i as f32 + 0.5) / n as f32;
                let e = r * 1.0 + 0.004;
                for (k, m) in [YELLOW, WHITE, BLUE].into_iter().enumerate() {
                    let q = c + d * e * 2.0 * (k as f32 - 1.0);
                    self.tube(q - d * e, q + d * e, r * 1.07, m);
                }
            }
        }
    }
    /// Wiązka `n` równoległych rur odsuniętych o `off` w płaszczyźnie ściany, z obejmami; `out` – od ściany.
    fn bundle(&mut self, p: &[Vec3], n: usize, pitch: f32, out: Vec3, r: f32) {
        let k = p.len();
        // przesunięcie wierzchołków po dwusiecznych, żeby rury biegły równolegle także w łukach
        let side = |i: usize| {
            let d = |a: usize, b: usize| (p[b] - p[a]).normalize_or(Vec3::X).cross(out).normalize_or(Vec3::Y);
            if i == 0 {
                d(0, 1)
            } else if i == k - 1 {
                d(k - 2, k - 1)
            } else {
                let (a, b) = (d(i - 1, i), d(i, i + 1));
                (a + b) / (1.0 + a.dot(b)).max(0.4)
            }
        };
        for j in 0..n {
            let q: Vec<Vec3> = (0..k).map(|i| p[i] + side(i) * pitch * j as f32).collect();
            let q = into_wall(&q, out, out);
            self.pipe(&q, r, if j % 4 == 3 { PIPE_D } else { PIPE }, j % 2 == 0);
        }
        for i in 0..k - 1 {
            let l = (p[i + 1] - p[i]).length();
            let m = (l / 0.38).round() as usize;
            for c in 0..m {
                let t = (c as f32 + 0.5) / m as f32 + 0.12;
                let a = (p[i] + side(i) * pitch * (n - 1) as f32 * 0.5).lerp(p[i + 1] + side(i + 1) * pitch * (n - 1) as f32 * 0.5, t.min(0.9));
                let d = (p[i + 1] - p[i]).normalize();
                let s = d.cross(out).normalize();
                let w = pitch * (n - 1) as f32 * 0.5 + r + 0.006;
                let mat = if (i + c) % 2 == 0 { VIOLET } else { WHITE };
                for e in [-1.0f32, 1.0] {
                    let o = a + out * e * (r + 0.0035);
                    let rows = [-w, w].map(|v| [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| o + s * v + d * 0.007 * x + out * 0.0025 * y).to_vec());
                    self.add(&Piece::loft(&rows, true), mat);
                }
                self.tube(a - out * (r + 0.045), a + out * (r + 0.010), 0.0045, BOLT);
            }
        }
    }
    /// Czarna wiązka elektryczna z białymi opaskami.
    fn loom(&mut self, p: &[Vec3], r: f32) {
        let line = bend(p, 0.09);
        self.add(&sweep(&line, r), DARK);
        for w in line.windows(2).step_by(3) {
            let d = (w[1] - w[0]).normalize_or(Vec3::X);
            let c = w[0].lerp(w[1], 0.5);
            self.tube(c - d * 0.006, c + d * 0.006, r * 1.12, WHITE);
        }
    }
    /// Walec z denkami: oś `a`–`b`, promień `r`, zaokrąglone końce.
    fn vessel(&mut self, a: Vec3, b: Vec3, r: f32, dome: f32, mat: Mat) {
        let (d, l) = ((b - a).normalize(), (b - a).length());
        let u = d.any_orthonormal_vector();
        let v = d.cross(u);
        let mut prof: Vec<(f32, f32)> = lin(0.0, 1.0, 7).into_iter().map(|t| (dome * (1.0 - (t * TAU / 4.0).cos()), r * (t * TAU / 4.0).sin())).collect();
        let back: Vec<(f32, f32)> = prof.iter().rev().map(|q| (l - q.0, q.1)).collect();
        prof.extend(back);
        self.add(&Piece::revolve(&prof, 32, Vec3::ZERO).transformed(|q| a + d * q.x + u * q.y + v * q.z), mat);
    }
    /// Blok zaworów: korpus, cewki, złączki i przewody.
    fn valves(&mut self, c: Vec3, h: Vec3, out: Vec3, n: usize) {
        self.block(c, h, VALVE);
        let along = if out.x.abs() > 0.5 { Vec3::Z } else { Vec3::X };
        let w = h.dot(along.abs());
        let t = h.dot(out.abs());
        for (i, k) in lin(-0.78, 0.78, n - 1).into_iter().enumerate() {
            let q = c + along * w * k + out * t;
            self.tube(q, q + out * 0.030, 0.017, PIPE_D);
            self.tube(q + out * 0.030, q + out * 0.062, 0.020, if i % 2 == 0 { CAN } else { DARK });
            let e = c + along * w * k + Vec3::Y * h.y;
            self.tube(e, e + Vec3::Y * 0.022, 0.014, [VIOLET, PIPE_D, BLUE][i % 3]);
            let e = c + along * w * (k * 0.9) - Vec3::Y * h.y;
            self.tube(e, e - Vec3::Y * 0.022, 0.014, PIPE_D);
        }
    }
    /// Skrzynka elektryczna z wtykami i opisem.
    fn ebox(&mut self, c: Vec3, h: Vec3, out: Vec3) {
        self.block(c, h, CAN);
        let along = if out.x.abs() > 0.5 { Vec3::Z } else { Vec3::X };
        let (w, t) = (h.dot(along.abs()), h.dot(out.abs()));
        self.block(c + out * (t + 0.001), Vec3::new(if out.x.abs() > 0.5 { 0.001 } else { w * 0.5 }, h.y * 0.28, if out.x.abs() > 0.5 { w * 0.5 } else { 0.001 }), WHITE);
        for k in [-0.6f32, 0.0, 0.6] {
            let q = c + along * w * k - Vec3::Y * h.y;
            self.tube(q, q - Vec3::Y * 0.030, 0.015, PIPE_D);
            self.loom(&[q - Vec3::Y * 0.03, q - Vec3::Y * 0.10, q - Vec3::Y * 0.13 - out * (t * 0.7), q - Vec3::Y * 0.20 - out * (t * 0.7), q - Vec3::Y * 0.20 - out * depth(q, out)], 0.008);
        }
    }
    /// Czerwona tabliczka ostrzegawcza z żółtym trójkątem na ścianie prostopadłej do x (`o` = ±1 – strona lica).
    fn placard(&mut self, x: f32, y: f32, z: f32, o: f32) {
        let q = |dy: f32, dz: f32, d: f32| pt(x + o * d, y + dy, z + dz);
        self.add(&Piece::grid(&[-0.028, 0.028], &[-0.062, 0.062], |a, b| q(a, b, 0.001), None), RED);
        for (a, w) in [(0.012f32, 0.042f32), (-0.004, 0.050), (-0.016, 0.036)] {
            self.add(&Piece::grid(&[a - 0.0032, a + 0.0032], &[-w, w], |a, b| q(a, b, 0.002), None), WHITE);
        }
        let tri = |k: f32, d: f32| Piece::grid(&[0.0, 1.0], &[-1.0, 1.0], |t, s| q(0.036 + 0.018 * (1.0 - k) + 0.058 * k * t, 0.036 * k * s * (1.0 - t * 0.98), d), None);
        self.add(&tri(1.0, 0.001), DARK);
        self.add(&tri(0.76, 0.002), YELLOW);
    }
}

pub fn add(m: &mut MeshBuilder) {
    for s in [1.0f32, -1.0] {
        let mut o = Kit { m: &mut *m, s };
        rear_wall(&mut o);
        front_wall(&mut o);
        keel(&mut o);
        corner(&mut o);
        uplock(&mut o);
        nose(&mut o);
    }
}

/// Ściana tylna wnęki głównej: gródź ciśnieniowa z klapą rewizyjną i wiązkami rur.
fn rear_wall(o: &mut Kit) {
    let x1 = MAIN_X.1;
    let w = |y: f32, z: f32, d: f32| pt(x1 - d, y, z);
    let out = -Vec3::X;
    // klapa rewizyjna: trapez z obrzeżem, śrubami i żebrami
    let line = [(0.74f32, 2.66f32), (1.24, 2.66), (1.24, 2.80), (1.08, 3.16), (0.90, 3.16), (0.74, 2.80)];
    let mid = Vec2::new(0.99, 2.87);
    let at = |i: usize, k: f32, d: f32| { let p = mid.lerp(Vec2::new(line[i % 6].0, line[i % 6].1), k); w(p.y, p.x, d) };
    let ring = |k: f32, d: f32| (0..6).map(|i| at(i, k, d)).collect::<Vec<_>>();
    o.add(&Piece::loft(&[ring(1.0, 0.03), ring(1.0, 0.062), ring(0.90, 0.062), ring(0.88, 0.052), ring(0.02, 0.052)], true), PANEL);
    for i in 0..6 {
        for t in lin(0.0, 1.0, 5).into_iter().take(5) {
            let q = at(i, 0.95, 0.062).lerp(at(i + 1, 0.95, 0.062), t);
            o.tube(q, q + out * 0.004, 0.0065, BOLT);
        }
        // żebra od środka do naroży
        let (a, b) = (at(i, 0.12, 0.056), at(i, 0.88, 0.056));
        o.tube(a, b, 0.008, PANEL);
    }
    if o.s > 0.0 {
        // lewa strona: w klapie są okienka na zawory, za nimi widać zielonkawe wnętrze
        for (y, z, r) in [(2.99f32, 0.99f32, 0.062f32), (2.79, 0.89, 0.052), (2.79, 1.09, 0.052)] {
            o.tube(w(y, z, 0.050), w(y, z, 0.066), r + 0.012, PANEL);
            o.tube(w(y, z, 0.060), w(y, z, 0.068), r, TEAL);
            o.tube(w(y, z - 0.01, 0.066), w(y, z - 0.01, 0.082), 0.018, VALVE);
        }
    }
    o.placard(x1 - 0.045, 2.53, 0.94, -1.0);
    o.block(w(2.565, 0.94, 0.035), Vec3::new(0.010, 0.075, 0.078), PANEL);
    // długie rury: ze środka pod klapą i skosem w górę, na zewnątrz (jak na zdjęciach)
    o.bundle(&[w(2.35, 0.50, 0.085), w(2.35, 1.02, 0.085), w(2.86, 1.40, 0.085), w(3.33, 1.50, 0.085)], 6, 0.030, out, 0.0085);
    for (k, r) in [(0.0f32, 0.021f32), (1.0, 0.017)] {
        let d = 0.055 * k;
        o.pipe(&[w(2.12 - d, 0.22, 0.0), w(2.12 - d, 0.22, 0.13), w(2.12 - d, 1.12 + 0.4 * d, 0.13), w(2.72, 1.60 + 0.4 * d, 0.13), w(3.30, 1.62 + 0.4 * d, 0.13), w(3.30, 1.62 + 0.4 * d, 0.0)], r, PIPE, true);
    }
    // górny rząd cienkich rur
    o.bundle(&[w(3.34, 0.58, 0.07), w(3.34, 1.46, 0.07)], 4, 0.026, out, 0.007);
    // pionowe odcinki przy belce kilowej
    o.bundle(&[w(1.98, 0.30, 0.075), w(2.62, 0.30, 0.075)], 3, 0.030, out, 0.0085);
    // dolny pas: rozdzielacze, wiązka i skrzynka
    o.valves(w(1.90, 0.86, 0.10), Vec3::new(0.055, 0.055, 0.15), out, 5);
    o.valves(w(1.90, 1.26, 0.09), Vec3::new(0.045, 0.045, 0.085), out, 3);
    for (i, z) in lin(0.76, 0.96, 3).into_iter().enumerate() {
        o.pipe(&[w(1.965, z, 0.10), w(2.03 + 0.012 * i as f32, z, 0.085), w(2.03 + 0.012 * i as f32, z + 0.10, 0.07), w(2.34, z + 0.10, 0.07), w(2.34, z + 0.10, 0.0)], 0.007, PIPE, false);
    }
    o.loom(&into_wall(&[w(3.30, 0.66, 0.10), w(3.05, 0.66, 0.10), w(2.55, 0.62, 0.11), w(2.46, 0.62, 0.13), w(2.24, 0.61, 0.17), w(2.02, 0.60, 0.17), w(1.95, 0.42, 0.09)], -Vec3::Y, out), 0.015);
    o.loom(&into_wall(&[w(3.28, 1.34, 0.115), w(3.10, 1.30, 0.115), w(2.98, 1.36, 0.17), w(2.55, 1.62, 0.17), w(2.36, 1.64, 0.09), w(2.15, 1.60, 0.09)], -Vec3::Y, out), 0.012);
    // zawór kulowy i siłowniczek (jasny walec) obok klapy
    o.tube(w(3.08, 1.24, 0.06), w(3.08, 1.24, 0.13), 0.034, WHITE);
    o.block(w(3.08, 1.30, 0.075), Vec3::new(0.02, 0.022, 0.05), VALVE);
}

/// Ściana przednia: wisząca rama z akumulatorem, filtrem i zaworami; rury i wał klap nad nią.
fn front_wall(o: &mut Kit) {
    let x0 = MAIN_X.0;
    let w = |y: f32, z: f32, d: f32| pt(x0 + d, y, z);
    let out = Vec3::X;
    let (za, zb, yl, yh) = (0.66f32, 1.56f32, 2.24f32, 2.86f32);
    // rama: dolna półka, dwa boki i górna szyna z otworami
    o.block(w(yl, 0.5 * (za + zb), 0.135), Vec3::new(0.125, 0.006, 0.5 * (zb - za)), FRAME);
    o.block(w(yl + 0.02, 0.5 * (za + zb), 0.257), Vec3::new(0.004, 0.026, 0.5 * (zb - za)), FRAME);
    for z in [za, zb] {
        // bok zwęża się ku górze
        let row = |dz: f32| vec![w(yl, z + dz, 0.02), w(yl, z + dz, 0.26), w(yl + 0.12, z + dz, 0.255), w(yh, z + dz, 0.13), w(yh, z + dz, 0.02)];
        o.add(&Piece::loft(&[row(-0.007), row(0.007)], true), FRAME);
        for y in [yl + 0.06, yl + 0.18, yl + 0.30, yl + 0.42] {
            o.tube(w(y, z - 0.010, 0.05), w(y, z + 0.010, 0.05), 0.006, BOLT);
        }
    }
    o.block(w(yh, 0.5 * (za + zb), 0.075), Vec3::new(0.055, 0.007, 0.5 * (zb - za) + 0.03), FRAME);
    for z in lin(za + 0.05, zb - 0.05, 10) {
        o.tube(w(yh - 0.008, z, 0.10), w(yh + 0.010, z, 0.10), 0.006, BOLT);
    }
    // akumulator: stalowy walec z brązowymi końcami i niebieskimi obejmami, na dole zawór
    let zc = za + 0.13;
    o.vessel(w(yl + 0.15, zc, 0.14), w(yh - 0.05, zc, 0.14), 0.062, 0.05, BRONZE);
    o.tube(w(yl + 0.235, zc, 0.14), w(yh - 0.125, zc, 0.14), 0.0635, PIPE);
    for y in [yl + 0.225, yh - 0.115] {
        o.tube(w(y - 0.010, zc, 0.14), w(y + 0.010, zc, 0.14), 0.067, BLUE);
        o.block(w(y, zc, 0.06), Vec3::new(0.05, 0.010, 0.022), FRAME);
    }
    o.tube(w(yl + 0.07, zc, 0.14), w(yl + 0.16, zc, 0.14), 0.020, PIPE_D);
    o.tube(w(yl + 0.10, zc, 0.14), w(yl + 0.125, zc, 0.14), 0.027, RED);
    o.pipe(&[w(yl + 0.075, zc, 0.14), w(yl + 0.045, zc + 0.03, 0.14), w(yl + 0.045, zc + 0.17, 0.14), w(yh - 0.10, zc + 0.21, 0.14), w(yh - 0.10, zc + 0.30, 0.13)], 0.012, PIPE, true);
    // zespół zaworów pośrodku na szarej płycie, pod nim filtr
    o.block(w(yl + 0.17, 1.13, 0.05), Vec3::new(0.02, 0.17, 0.085), FRAME);
    o.valves(w(yh - 0.19, 1.13, 0.125), Vec3::new(0.055, 0.060, 0.12), out, 4);
    o.vessel(w(yl + 0.10, 0.99, 0.15), w(yl + 0.36, 0.99, 0.15), 0.036, 0.02, PIPE);
    o.tube(w(yl + 0.33, 0.99, 0.15), w(yl + 0.39, 0.99, 0.15), 0.043, VALVE);
    for (z, m) in [(1.08f32, VIOLET), (1.18, BLUE)] {
        o.tube(w(yh - 0.10, z, 0.14), w(yh - 0.07, z, 0.14), 0.018, m);
    }
    // grube rury w kształcie litery U pod zaworami
    for (a, b, d, r) in [(1.07f32, 0.92f32, 0.19f32, 0.015f32), (1.17, 1.38, 0.17, 0.015), (1.21, 1.47, 0.21, 0.013)] {
        o.pipe(&[w(yh - 0.27, a, d), w(yl + 0.06, a, d), w(yl + 0.06, b, d), w(yh - 0.06, b, d)], r, PIPE, true);
    }
    // drugi, mniejszy zespół z boku ramy
    o.valves(w(yh - 0.22, 1.42, 0.10), Vec3::new(0.035, 0.040, 0.055), out, 3);
    // rury zasilające nad ramą (poniżej wału klap) i pod stropem
    o.bundle(&[w(2.905, 0.62, 0.17), w(2.905, 1.62, 0.17)], 2, 0.034, Vec3::X, 0.012);
    o.bundle(&[w(3.18, 0.62, 0.075), w(3.18, 1.62, 0.075)], 5, 0.028, out, 0.0085);
    // jasny kanał powietrza w narożu pod stropem
    let duct = [w(ROOF - 0.055, 0.20, 0.07), w(ROOF - 0.055, 1.66, 0.07)];
    o.tube(duct[0], duct[1], 0.042, WHITE);
    for t in [0.12f32, 0.42, 0.72, 0.95] {
        let c = duct[0].lerp(duct[1], t);
        o.tube(c - Vec3::Z * 0.012, c + Vec3::Z * 0.012, 0.046, PIPE_D);
    }
    // dolny pas: skrzynki elektryczne i przewody do hamulców
    o.ebox(w(2.08, 0.46, 0.085), Vec3::new(0.055, 0.085, 0.11), out);
    o.ebox(w(2.42, 0.42, 0.075), Vec3::new(0.045, 0.075, 0.085), out);
    o.bundle(&[w(1.99, 0.72, 0.075), w(1.99, 1.40, 0.075), w(2.18, 1.66, 0.075)], 4, 0.028, out, 0.0085);
    o.loom(&into_wall(&[w(3.30, 0.58, 0.12), w(2.98, 0.60, 0.21), w(2.80, 0.60, 0.10), w(2.20, 0.60, 0.09), w(2.10, 0.70, 0.11), w(2.10, 1.45, 0.11), w(2.30, 1.70, 0.10)], -Vec3::Y, out), 0.014);
}

/// Ściana przy belce kilowej: rury wzdłuż wnęki i rozdzielacz podwozia (zawory goleni i drzwi).
fn keel(o: &mut Kit) {
    let z0 = 0.13f32;
    let w = |x: f32, y: f32, d: f32| pt(x, y, z0 + d);
    o.bundle(&[w(17.12, 2.44, 0.042), w(18.30, 2.44, 0.042)], 4, -0.030, Vec3::Z, 0.0085);
    o.valves(w(17.50, 2.78, 0.075), Vec3::new(0.14, 0.075, 0.05), Vec3::Z, 5);
    for (i, x) in lin(17.40, 17.60, 3).into_iter().enumerate() {
        o.pipe(&[w(x, 2.70, 0.06), w(x, 2.60, 0.05), w(x + 0.05, 2.47 - 0.03 * i as f32, 0.045)], 0.008, PIPE, false);
        o.pipe(&[w(x, 2.86, 0.06), w(x, 3.02 + 0.03 * i as f32, 0.05), w(17.20, 3.02 + 0.03 * i as f32, 0.05), w(17.20, 3.02 + 0.03 * i as f32, 0.0)], 0.008, PIPE, false);
    }
    o.loom(&into_wall(&[w(17.20, 2.30, 0.05), w(17.80, 2.28, 0.05), w(18.28, 2.24, 0.05)], Vec3::Z, Vec3::Z), 0.013);
    // mechanizm awaryjnego wypuszczania: przekładnia i wałek z korby w kokpicie do zamka goleni
    o.block(w(18.16, 3.14, 0.045), Vec3::new(0.06, 0.05, 0.045), VALVE);
    o.tube(w(18.16, 3.14, 0.09), w(18.16, 3.14, 0.12), 0.034, PIPE_D);
    let shaft = [w(18.16, 3.18, 0.045), w(18.16, 3.383, 0.045), w(18.42, 3.383, 0.10), pt(18.42, 3.383, 1.66), pt(17.80, 3.383, 1.68)];
    for s in shaft.windows(2) {
        o.tube(s[0], s[1], 0.009, PIPE);
        o.add(&Piece::sphere(s[1], 0.017, 12), PIPE_D);
    }
}

/// Naroże przy grodzi i belce kilowej: zbiornik płynu układu zielonego (lewa) albo zespół PTU (prawa).
fn corner(o: &mut Kit) {
    let c = |x: f32, y: f32, z: f32| pt(18.475 + x, y, 0.335 + z);
    if o.s > 0.0 {
        o.vessel(c(0.0, 2.74, 0.0), c(0.0, 3.20, 0.0), 0.172, 0.10, TANK);
        for y in [2.885f32, 3.055] {
            o.tube(c(0.0, y - 0.011, 0.0), c(0.0, y + 0.011, 0.0), 0.1755, STRAP);
            o.tube(c(0.0, y + 0.016, 0.0), c(0.0, y + 0.021, 0.0), 0.1745, PIPE_D);
            o.block(c(0.19, y, 0.0), Vec3::new(0.03, 0.015, 0.025), FRAME);
        }
        // tabliczka, zielona naklejka układu, wskaźnik ilości i króciec na dole
        let plate = |a: f32, b: f32, y0: f32, y1: f32| Piece::grid(&lin(a, b, 6), &[y0, y1], |t, y| c(-0.1735 * t.cos(), y, 0.1735 * t.sin()), None);
        o.add(&plate(0.62, 0.92, 2.94, 3.00), DARK);
        o.add(&plate(1.05, 1.30, 2.94, 3.00), GREEN);
        let g = Vec3::new(-0.8, 0.0, 0.6);
        let q = c(0.0, 2.80, 0.0) + g * 0.15;
        o.tube(q, q + g * 0.045, 0.036, PIPE_D);
        o.tube(q + g * 0.045, q + g * 0.050, 0.030, WHITE);
        o.tube(c(0.0, 2.70, 0.0), c(0.0, 2.76, 0.0), 0.030, VALVE);
        o.pipe(&[c(0.0, 2.71, 0.0), c(0.0, 2.55, 0.0), c(-0.02, 2.50, 0.0), c(-0.02, 2.50, 0.18), c(0.10, 2.49, 0.24), c(0.225, 2.49, 0.26)], 0.021, PIPE, true);
        o.pipe(&[c(0.0, 3.19, 0.0), c(0.0, 3.27, 0.0), c(0.06, 3.29, 0.12), c(0.10, 3.29, 0.24), c(0.225, 3.29, 0.24)], 0.010, PIPE, false);
    } else {
        // PTU: silnik i pompa na wspólnym wale, po jednej z każdego układu
        o.block(c(0.12, 2.86, -0.03), Vec3::new(0.09, 0.012, 0.15), FRAME);
        let (a, b) = (c(0.03, 2.98, -0.17), c(0.03, 2.98, 0.17));
        for (t0, t1, r, m) in [(0.0f32, 0.36f32, 0.072f32, VALVE), (0.36, 0.42, 0.086, PIPE_D), (0.42, 0.58, 0.060, CAN), (0.58, 0.64, 0.086, PIPE_D), (0.64, 1.0, 0.072, VALVE)] {
            o.tube(a.lerp(b, t0), a.lerp(b, t1), r, m);
        }
        for (t, m) in [(0.18f32, GREEN), (0.82, YELLOW)] {
            let q = a.lerp(b, t);
            o.tube(q - Vec3::Z * 0.012, q + Vec3::Z * 0.012, 0.0745, m);
            o.pipe(&[q + Vec3::Y * 0.06, q + Vec3::Y * 0.16, q + Vec3::new(0.10, 0.20, 0.0), q + Vec3::new(0.195, 0.20, 0.0)], 0.014, PIPE, true);
            o.pipe(&[q - Vec3::Y * 0.06, q - Vec3::Y * 0.22, q + Vec3::new(0.10, -0.28, 0.05), q + Vec3::new(0.12, -0.50, 0.05), q + Vec3::new(0.195, -0.52, 0.05)], 0.012, PIPE, true);
        }
        o.valves(c(0.09, 2.62, 0.0), Vec3::new(0.05, 0.045, 0.10), -Vec3::X, 3);
    }
}

/// Zamek położenia schowanego: korpus zwisa ze stropu, hak chwyta rolkę na goleni; obok wałek zwalniania awaryjnego.
fn uplock(o: &mut Kit) {
    let c = |x: f32, y: f32, z: f32| pt(17.72 + x, y, 1.68 + z);
    for s in [-1.0f32, 1.0] {
        let row = |dx: f32| [(0.05f32, ROOF), (-0.05, ROOF), (-0.045, 3.12), (-0.02, 3.00), (0.03, 3.00), (0.05, 3.10)].map(|(z, y)| c(0.036 * s + dx, y, z)).to_vec();
        o.add(&Piece::loft(&[row(-0.006), row(0.006)], true), FRAME);
    }
    o.block(c(0.0, ROOF - 0.008, 0.0), Vec3::new(0.09, 0.008, 0.075), FRAME);
    // hak z wycięciem na rolkę
    let hook: Vec<Vec2> = lin(-0.6, 3.9, 14).into_iter().map(|a| Vec2::new(a.cos(), a.sin()) * 0.052).collect();
    let inner: Vec<Vec2> = hook.iter().rev().map(|q| *q * 0.55).collect();
    let line: Vec<Vec2> = hook.into_iter().chain(inner).collect();
    let row = |x: f32| line.iter().map(|q| c(x, 3.01 - q.y, q.x)).collect::<Vec<_>>();
    let flat: Vec<[f32; 2]> = line.iter().map(|q| [q.x, q.y]).collect();
    for x in [-0.014f32, 0.014] {
        o.add(&Piece::polygon(&row(x), &flat), RED);
    }
    o.add(&Piece::loft(&[row(-0.014), row(0.014)], false), RED);
    for y in [3.075f32, 3.20] {
        o.tube(c(-0.05, y, 0.0), c(0.05, y, 0.0), 0.012, BOLT);
    }
    // siłowniczek otwierający, czujnik i przewody
    o.tube(c(-0.075, 3.13, -0.01), c(-0.075, 3.30, -0.01), 0.020, VALVE);
    o.tube(c(-0.075, 3.10, -0.01), c(-0.075, 3.14, -0.01), 0.009, PIPE);
    o.tube(c(0.065, 3.16, 0.0), c(0.065, 3.24, 0.0), 0.011, CAN);
    o.loom(&[c(0.065, 3.24, 0.0), c(0.075, 3.36, 0.0), c(0.70, 3.37, 0.0), c(0.90, 3.33, -0.02)], 0.007);
}

/// Wnęka przednia: rury i wiązki na bokach, rozdzielacz skręcania, akumulator, klapa do przedziału awioniki.
fn nose(o: &mut Kit) {
    let zw = 0.512f32;
    let (n0, n1) = (NOSE_X.0 - 0.02, NOSE_X.3 + 0.02);
    let w = |x: f32, y: f32, d: f32| pt(x, y, zw - d);
    let out = -Vec3::Z;
    // rury wzdłuż boku pod stropem, przy tylnej ścianie schodzą w dół
    o.bundle(&[w(n0 + 0.12, 3.115, 0.055), w(n1 - 0.10, 3.115, 0.055), w(n1 - 0.10, 2.42, 0.055)], 3, -0.026, out, 0.0075);
    o.loom(&into_wall(&[w(n0 + 0.10, 2.30, 0.05), w(n0 + 0.14, 3.035, 0.05), w(n1 - 0.24, 3.035, 0.05), w(n1 - 0.24, 2.36, 0.05)], out, out), 0.014);
    if o.s > 0.0 {
        // rozdzielacz skręcania i drzwi, za nim filtr i akumulator
        o.valves(w(4.86, 2.62, 0.075), Vec3::new(0.12, 0.060, 0.045), out, 4);
        for (i, x) in lin(4.77, 4.95, 3).into_iter().enumerate() {
            o.pipe(&[w(x, 2.68, 0.06), w(x, 2.80 + 0.02 * i as f32, 0.055), w(x + 0.06, 2.98, 0.055), w(x + 0.06, 2.98, 0.0)], 0.007, PIPE, false);
            o.pipe(&[w(x, 2.56, 0.06), w(x, 2.44, 0.055), w(x + 0.20, 2.36 - 0.025 * i as f32, 0.055), w(x + 0.20, 2.36 - 0.025 * i as f32, 0.0)], 0.007, PIPE, i == 1);
        }
        o.vessel(w(5.28, 2.46, 0.085), w(5.28, 2.86, 0.085), 0.048, 0.04, BRONZE);
        o.tube(w(5.28, 2.53, 0.085), w(5.28, 2.79, 0.085), 0.0492, PIPE);
        for y in [2.54f32, 2.78] {
            o.tube(w(5.28, y - 0.008, 0.085), w(5.28, y + 0.008, 0.085), 0.052, BLUE);
        }
        o.vessel(w(3.42, 2.44, 0.070), w(3.42, 2.70, 0.070), 0.032, 0.02, PIPE);
    } else {
        // skrzynki elektryczne: czujniki położenia goleni i światła
        o.ebox(w(4.84, 2.70, 0.070), Vec3::new(0.11, 0.080, 0.045), out);
        o.ebox(w(5.24, 2.66, 0.065), Vec3::new(0.075, 0.095, 0.040), out);
        o.ebox(w(3.46, 2.72, 0.060), Vec3::new(0.090, 0.060, 0.030), out);
    }
    if o.s > 0.0 {
        // tylna ściana: klapa z obrzeżem, śrubami, uchwytem i tabliczką
        let q = |y: f32, z: f32, d: f32| pt(n1 - d, y, z);
        o.block(q(2.76, 0.0, 0.040), Vec3::new(0.008, 0.21, 0.23), PANEL);
        o.block(q(2.76, 0.0, 0.050), Vec3::new(0.005, 0.165, 0.185), PANEL);
        for z in lin(-0.21, 0.21, 7) {
            for y in [2.76 - 0.19, 2.76 + 0.19] {
                o.tube(q(y, z, 0.046), q(y, z, 0.054), 0.0065, BOLT);
            }
        }
        for y in lin(2.63, 2.89, 4) {
            for z in [-0.21f32, 0.21] {
                o.tube(q(y, z, 0.046), q(y, z, 0.054), 0.0065, BOLT);
            }
        }
        o.pipe(&[q(2.70, -0.06, 0.055), q(2.70, -0.06, 0.085), q(2.70, 0.06, 0.085), q(2.70, 0.06, 0.055)], 0.007, BOLT, false);
        o.placard(n1 - 0.056, 2.80, 0.0, -1.0);
        // światło i przednia ściana ze skrzynką
        o.block(pt(n0 + 0.055, 2.72, 0.0), Vec3::new(0.018, 0.07, 0.10), CAN);
    }
}

/// Miejsca podpisów przy tylnej ścianie wnęki głównej (lewa strona).
pub fn marks_rear() -> [Vec3; 7] {
    let x = MAIN_X.1;
    [
        pt(18.475 - 0.16, 2.96, 0.40),
        pt(18.475 - 0.15, 2.80, 0.46),
        pt(x - 0.065, 3.02, 0.99),
        pt(x - 0.09, 2.60, 1.22),
        pt(x - 0.15, 1.90, 0.90),
        pt(x - 0.11, 2.86, 0.645),
        pt(18.16, 3.14, 0.25),
    ]
}

/// Miejsca podpisów przy przedniej ścianie wnęki głównej (lewa strona).
pub fn marks_front() -> [Vec3; 6] {
    let x = MAIN_X.0;
    [
        pt(x + 0.20, 2.56, 0.79),
        pt(x + 0.22, 2.67, 1.13),
        pt(x + 0.185, 2.45, 0.99),
        pt(x + 0.12, 2.42, 0.42),
        pt(x + 0.10, 3.00, 0.52),
        pt(x + 0.26, 2.25, 1.35),
    ]
}

/// Miejsca podpisów zespołu PTU we wnęce prawej.
pub fn marks_ptu() -> [Vec3; 4] {
    [pt(18.44, 2.98, -0.225), pt(18.44, 2.98, -0.445), pt(18.45, 2.95, -0.335), pt(18.51, 2.62, -0.335)]
}

/// Miejsca podpisów we wnęce przedniej.
pub fn marks_nose() -> [Vec3; 7] {
    let z = 0.512;
    let [a, b] = super::a320_gearbay::nose_jack_open();
    [
        pt(4.86, 2.62, z - 0.13),
        pt(5.28, 2.60, z - 0.13),
        pt(4.84, 2.70, 0.12 - z),
        pt(NOSE_X.3 - 0.04, 2.88, -0.17),
        super::a320_gear::drag_mark(),
        pt(4.62, 2.90, -0.10),
        a.lerp(b, 0.4),
    ]
}
