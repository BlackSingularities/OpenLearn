//! Laboratorium skrzydła (jak w dawnej wersji): wzór na siłę nośną, siły w zakręcie, wiry brzegowe i opór
//! indukowany. Same obliczenia – położenie samolotu ustawia `tl::Sim`, a rysunki `ui::wl_ui`.

use crate::tl::{Params, G0};

/// Airbus A350-1000: powierzchnia skrzydeł (m²), masa startowa (kg), rozpiętość (m).
pub const S: f32 = 464.3;
pub const MTOW: f32 = 319000.0;
pub const SPAN: f32 = 64.75;

/// Gęstość powietrza w atmosferze wzorcowej ISA (troposfera).
pub fn isa_rho(h: f32) -> f32 {
    1.225 * (1.0 - 2.25577e-5 * h).max(0.05).powf(4.25588)
}
/// Ciśnienie (Pa) na wysokości `h` (m).
pub fn isa_p(h: f32) -> f32 {
    101325.0 * (1.0 - 2.25577e-5 * h).max(0.05).powf(5.25588)
}
/// Temperatura (°C) na wysokości `h` (m).
pub fn isa_t(h: f32) -> f32 {
    (15.0 - 0.0065 * h).max(-56.5)
}

pub struct LiftState {
    pub v: f32,
    pub h: f32,
    pub cl: f32,
    pub m: f32,
    pub rho: f32,
    pub q: f32,
    pub l: f32,
    pub w: f32,
    pub ratio: f32,
    pub v_req: f32,
}

pub fn lift_state(pr: &Params) -> LiftState {
    let v = pr.v_kmh / 3.6;
    let h = pr.h;
    let cl = pr.cl;
    let m = MTOW * pr.mass / 100.0;
    let rho = isa_rho(h);
    let q = 0.5 * rho * v * v;
    let l = q * S * cl;
    let w = m * G0;
    LiftState { v, h, cl, m, rho, q, l, w, ratio: l / w, v_req: (2.0 * w / (rho * S * cl)).sqrt() }
}

pub struct Turn {
    pub phi: f32,
    pub v: f32,
    /// Współczynnik obciążenia, promień (m), prędkość kątowa (°/s), czas pełnego okręgu (s).
    pub n: f32,
    pub r: f32,
    pub omega: f32,
    pub t360: f32,
    /// Prędkość przeciągnięcia w locie prostym i w zakręcie (m/s).
    pub vs1: f32,
    pub vs_t: f32,
}

pub fn turn(pr: &Params) -> Turn {
    let phi = pr.bank.to_radians();
    let v = pr.v_kmh / 3.6;
    let n = 1.0 / phi.cos();
    let r = v * v / (G0 * phi.max(0.001).tan());
    let omega = if phi < 0.01 { 0.0 } else { (v / r).to_degrees() };
    let vs1 = (2.0 * 220000.0 * G0 / (1.225 * S * 1.5)).sqrt();
    Turn { phi, v, n, r, omega, t360: std::f32::consts::TAU * r / v, vs1, vs_t: vs1 * n.sqrt() }
}

pub struct Vortex {
    pub approach: bool,
    pub v: f32,
    pub ar: f32,
    pub e: f32,
    pub cdi: f32,
    pub eps: f32,
    pub cd0: f32,
    pub b0: f32,
    pub gamma: f32,
    pub sink: f32,
}

pub fn vortex(pr: &Params) -> Vortex {
    let cl = pr.cl;
    let w = 220000.0 * G0;
    let approach = cl >= 0.9;
    let rho = isa_rho(if approach { 500.0 } else { 11000.0 });
    let v = (2.0 * w / (rho * S * cl)).sqrt();
    let ar = SPAN * SPAN / S;
    let e = if pr.winglets { 0.86 } else { 0.8 };
    let cdi = cl * cl / (std::f32::consts::PI * e * ar);
    let eps = cl / (std::f32::consts::PI * e * ar);
    let b0 = std::f32::consts::FRAC_PI_4 * SPAN;
    let gamma = w / (rho * v * b0);
    let sink = gamma / (std::f32::consts::TAU * b0);
    Vortex { approach, v, ar, e, cdi, eps, cd0: if approach { 0.03 } else { 0.016 }, b0, gamma, sink }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> Params {
        let s = crate::lesson::SceneState { plane: Default::default(), night: false, eng: crate::lesson::eng_defaults() };
        Params::of(&s)
    }

    #[test]
    fn cruise_lift_close_to_weight() {
        let mut p = params();
        p.v_kmh = 905.0;
        let s = lift_state(&p);
        assert!((s.ratio - 1.0).abs() < 0.15, "L/Q {}", s.ratio);
    }

    #[test]
    fn turn_load_factor() {
        let mut p = params();
        p.bank = 60.0;
        assert!((turn(&p).n - 2.0).abs() < 0.01);
    }

    #[test]
    fn vortex_sink_reasonable() {
        let mut p = params();
        p.cl = 1.2;
        let v = vortex(&p);
        assert!(v.sink > 1.0 && v.sink < 4.0, "opadanie {}", v.sink);
    }
}

/* ======================= plaster skrzydła i opływ profilu ======================= */

/// Stacja plastra (m od osi kadłuba) i jego granice.
pub const SLICE_R: f32 = 13.6;
pub const SLAB: (f32, f32) = (13.45, 13.75);

/// Przekrój skrzydła na stacji plastra: górna i dolna powierzchnia (od krawędzi natarcia), cięciwa, środek.
pub struct Section {
    pub up: Vec<glam::Vec3>,
    pub lo: Vec<glam::Vec3>,
    pub le: glam::Vec3,
    pub te: glam::Vec3,
    pub c: f32,
    pub pivot: glam::Vec3,
}

pub fn section() -> Section {
    use crate::model::a350::wing_pt;
    let s = |i: usize| (1.0 - (i as f32 / 60.0 * std::f32::consts::PI).cos()) / 2.0;
    let up: Vec<glam::Vec3> = (0..=60).map(|i| wing_pt(SLICE_R, s(i), true)).collect();
    let lo: Vec<glam::Vec3> = (0..=60).map(|i| wing_pt(SLICE_R, s(i), false)).collect();
    let le = (up[0] + lo[0]) / 2.0;
    let te = (up[60] + lo[60]) / 2.0;
    Section { c: te.x - le.x, pivot: (le + te) / 2.0, up, lo, le, te }
}

/// Liczby zespolone (opływ profilu Żukowskiego).
#[derive(Clone, Copy, Debug)]
pub struct C {
    pub re: f32,
    pub im: f32,
}
const fn c(re: f32, im: f32) -> C {
    C { re, im }
}
impl std::ops::Add for C {
    type Output = C;
    fn add(self, b: C) -> C {
        c(self.re + b.re, self.im + b.im)
    }
}
impl std::ops::Sub for C {
    type Output = C;
    fn sub(self, b: C) -> C {
        c(self.re - b.re, self.im - b.im)
    }
}
impl std::ops::Mul for C {
    type Output = C;
    fn mul(self, b: C) -> C {
        c(self.re * b.re - self.im * b.im, self.re * b.im + self.im * b.re)
    }
}
impl std::ops::Div for C {
    type Output = C;
    fn div(self, b: C) -> C {
        let d = (b.re * b.re + b.im * b.im).max(1e-12);
        c((self.re * b.re + self.im * b.im) / d, (self.im * b.re - self.re * b.im) / d)
    }
}
impl C {
    fn abs(self) -> f32 {
        self.re.hypot(self.im)
    }
    fn expi(t: f32) -> C {
        c(t.cos(), t.sin())
    }
    fn sqrt(self) -> C {
        let r = self.abs();
        let re = ((r + self.re) / 2.0).max(0.0).sqrt();
        let im = if self.im < 0.0 { -1.0 } else { 1.0 } * ((r - self.re) / 2.0).max(0.0).sqrt();
        c(re, im)
    }
}

/// Profil Żukowskiego: walec o środku μ i promieniu a; odwzorowanie z = ζ + 1/ζ.
#[derive(Clone, Copy, Debug)]
pub struct Airfoil {
    pub mu: C,
    pub a: f32,
    pub beta: f32,
    pub x_le: f32,
    pub x_te: f32,
    pub chord: f32,
}

fn to_z(z: C) -> C {
    z + c(1.0, 0.0) / z
}

impl Airfoil {
    /// t – „grubość”, f – „wygięcie”.
    pub fn new(t: f32, f: f32) -> Self {
        let mu = c(-t, f);
        let a = (1.0 + t).hypot(f);
        let beta = f.atan2(1.0 + t);
        let (mut x_le, mut x_te) = (f32::INFINITY, f32::NEG_INFINITY);
        for i in 0..360 {
            let z = to_z(mu + c(a, 0.0) * C::expi(i as f32 / 360.0 * std::f32::consts::TAU));
            x_le = x_le.min(z.re);
            x_te = x_te.max(z.re);
        }
        Self { mu, a, beta, x_le, x_te, chord: x_te - x_le }
    }
    fn to_zeta(&self, z: C) -> C {
        let s = (z * z - c(4.0, 0.0)).sqrt();
        let z1 = (z + s) * c(0.5, 0.0);
        let z2 = (z - s) * c(0.5, 0.0);
        if (z1 - self.mu).abs() >= (z2 - self.mu).abs() { z1 } else { z2 }
    }
    /// Cyrkulacja z warunku Kutty (U = 1).
    pub fn gamma(&self, alpha: f32) -> f32 {
        4.0 * std::f32::consts::PI * self.a * (alpha + self.beta).sin()
    }
    /// Prędkość w układzie profilu; None – punkt wewnątrz profilu.
    pub fn velocity(&self, z: C, alpha: f32, g: f32) -> Option<(f32, f32)> {
        let zeta = self.to_zeta(z);
        let d = zeta - self.mu;
        if d.abs() < self.a * 0.999 {
            return None;
        }
        let dw = C::expi(-alpha) - c(self.a * self.a, 0.0) * C::expi(alpha) / (d * d) + c(0.0, g / std::f32::consts::TAU) / d;
        let dz = c(1.0, 0.0) - c(1.0, 0.0) / (zeta * zeta);
        let dz = if dz.abs() < 0.02 { dz * c(0.02 / dz.abs().max(1e-6), 0.0) } else { dz };
        let w = dw / dz;
        Some((w.re, -w.im))
    }
    /// Prędkość w układzie „świata”: napływ poziomy, profil zadarty o α.
    pub fn world_vel(&self, x: f32, y: f32, alpha: f32, g: f32) -> Option<(f32, f32)> {
        let (ca, sa) = (alpha.cos(), alpha.sin());
        let p = c(x * ca - y * sa, x * sa + y * ca);
        self.velocity(p, alpha, g).map(|(u, v)| (u * ca + v * sa, -u * sa + v * ca))
    }
    /// Obrys profilu od krawędzi spływu po górze (x, y, kąt na walcu).
    pub fn outline(&self, n: usize) -> Vec<(f32, f32, f32)> {
        let th0 = (-self.mu.im).atan2(1.0 - self.mu.re);
        (0..=n)
            .map(|i| {
                let th = th0 + i as f32 / n as f32 * std::f32::consts::TAU;
                let z = to_z(self.mu + c(self.a, 0.0) * C::expi(th));
                (z.re, z.im, th)
            })
            .collect()
    }
    /// Współczynnik ciśnienia na powierzchni (x, y, Cp).
    pub fn surface_cp(&self, alpha: f32, n: usize) -> Vec<(f32, f32, f32)> {
        let g = self.gamma(alpha);
        self.outline(n)
            .into_iter()
            .map(|(x, y, th)| {
                let vt = (2.0 * (th - alpha).sin() + g / (std::f32::consts::TAU * self.a)).abs();
                let zeta = self.mu + c(self.a, 0.0) * C::expi(th);
                let dz = (c(1.0, 0.0) - c(1.0, 0.0) / (zeta * zeta)).abs();
                let v = vt / dz.max(0.05);
                (x, y, 1.0 - v * v)
            })
            .collect()
    }
    /// CL teorii przepływu potencjalnego.
    pub fn cl(&self, alpha: f32) -> f32 {
        2.0 * self.gamma(alpha) / self.chord
    }
}

/// Profil, na którym liczony jest opływ (zbliżony do przekroju skrzydła).
pub fn foil() -> Airfoil {
    Airfoil::new(0.1, 0.06)
}

/// Odwzorowanie z układu profilu na scenę samolotu (w płaszczyźnie plastra).
pub struct Map {
    pub p: glam::Vec3,
    pub k: f32,
    pub mid: f32,
}
impl Map {
    pub fn new() -> Self {
        let s = section();
        let af = foil();
        Self { p: s.pivot, k: s.c / af.chord, mid: (af.x_le + af.x_te) / 2.0 }
    }
    pub fn scene(&self, x: f32, y: f32, z: f32) -> glam::Vec3 {
        glam::Vec3::new(self.p.x + (x - self.mid) * self.k, self.p.y + y * self.k, z)
    }
}
impl Default for Map {
    fn default() -> Self {
        Self::new()
    }
}

/// Granice pola opływu w układzie profilu.
pub const FX0: f32 = -3.4;
pub const FX1: f32 = 4.6;
pub const FY: f32 = 1.9;

#[derive(Clone, Debug, Default)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub trail: Vec<(f32, f32)>,
}

/// Opływ: cząstki ze smugami albo linie czasu (punkty wypuszczone razem).
#[derive(Clone, Debug, Default)]
pub struct Flow {
    pub ps: Vec<Particle>,
    pub lines: Vec<Vec<Option<(f32, f32)>>>,
    pub last: f32,
    t: f32,
    seed: u32,
    key: (i32, bool),
}

impl Flow {
    fn rnd(&mut self) -> f32 {
        self.seed = ((self.seed.max(1) as u64 * 16807) % 2147483647) as u32;
        self.seed as f32 / 2147483647.0
    }
    fn spawn(&mut self, anywhere: bool) -> Particle {
        let x = if anywhere { FX0 + self.rnd() * (FX1 - FX0) } else { FX0 - self.rnd() * 0.4 };
        let y = (self.rnd() * 2.0 - 1.0) * FY;
        let z = SLAB.0 - 0.9 + self.rnd() * (SLAB.1 - SLAB.0 + 1.8);
        Particle { x, y, z, trail: Vec::new() }
    }
    fn adv(af: &Airfoil, alpha: f32, g: f32, x: &mut f32, y: &mut f32, d: f32) -> bool {
        let Some((u1, v1)) = af.world_vel(*x, *y, alpha, g) else { return true };
        let Some((u2, v2)) = af.world_vel(*x + u1 * d * 0.5, *y + v1 * d * 0.5, alpha, g) else { return true };
        let sp = u2.hypot(v2);
        let cap = if sp > 3.5 { 3.5 / sp } else { 1.0 };
        *x += u2 * d * cap;
        *y += v2 * d * cap;
        false
    }
    pub fn step(&mut self, alpha: f32, time_lines: bool, dt: f32) {
        let af = foil();
        let g = af.gamma(alpha);
        let key = ((alpha * 1000.0) as i32, time_lines);
        if key != self.key {
            self.key = key;
            self.ps.clear();
            self.lines.clear();
            self.last = -10.0;
        }
        let dt = dt.min(0.05) * 1.3;
        self.t += dt;
        if !time_lines {
            while self.ps.len() < 300 {
                let p = self.spawn(true);
                self.ps.push(p);
            }
            for i in 0..self.ps.len() {
                let mut p = std::mem::take(&mut self.ps[i]);
                let dead = Self::adv(&af, alpha, g, &mut p.x, &mut p.y, dt);
                if dead || p.x > FX1 + 0.6 {
                    p = self.spawn(false);
                } else {
                    p.trail.push((p.x, p.y));
                    if p.trail.len() > 14 {
                        p.trail.remove(0);
                    }
                }
                self.ps[i] = p;
            }
        } else {
            if self.t - self.last > 1.7 {
                self.last = self.t;
                self.lines.push((0..60).map(|i| Some((FX0 + 0.2, FY * (1.0 - 2.0 * (i as f32 + 0.5) / 60.0) * 0.95))).collect());
                if self.lines.len() > 7 {
                    self.lines.remove(0);
                }
            }
            for l in &mut self.lines {
                for q in l.iter_mut() {
                    if let Some((mut x, mut y)) = *q {
                        let mut dead = false;
                        for _ in 0..3 {
                            if !dead {
                                dead = Self::adv(&af, alpha, g, &mut x, &mut y, dt / 3.0);
                            }
                        }
                        *q = if dead || x > FX1 + 0.4 { None } else { Some((x, y)) };
                    }
                }
            }
            self.lines.retain(|l| l.iter().any(|q| q.is_some()));
        }
    }
}

/// Krytyczny kąt natarcia skrzydła (°) i krzywe CL, CD.
pub const ALPHA_CRIT: f32 = 15.5;
pub fn cl_of(a: f32) -> f32 {
    let a1 = ALPHA_CRIT - 3.5;
    let lin = |x: f32| 0.105 * (x + 2.0);
    if a <= a1 {
        return lin(a);
    }
    let top = lin(a1) + 0.11;
    if a <= ALPHA_CRIT {
        let k = (a - a1) / (ALPHA_CRIT - a1);
        return lin(a1) + 0.11 * (1.0 - (1.0 - k) * (1.0 - k));
    }
    (top * 0.5).max(top - 0.09 * (a - ALPHA_CRIT) - 0.004 * (a - ALPHA_CRIT).powi(2))
}
pub fn cd_of(a: f32) -> f32 {
    0.007 + 0.00011 * a * a + if a > ALPHA_CRIT - 2.0 { 0.012 * (a - (ALPHA_CRIT - 2.0)).powf(1.4) } else { 0.0 }
}

#[cfg(test)]
mod foil_tests {
    use super::*;

    #[test]
    fn foil_lift_grows_with_alpha() {
        let af = foil();
        assert!(af.cl(0.1) > af.cl(0.0) && af.cl(0.0) > 0.0);
        // daleko od profilu prędkość ≈ napływ
        let (u, v) = af.world_vel(-30.0, 5.0, 0.1, af.gamma(0.1)).unwrap();
        assert!((u - 1.0).abs() < 0.05 && v.abs() < 0.05, "{u} {v}");
    }

    #[test]
    fn section_has_real_chord() {
        let s = section();
        assert!(s.c > 6.0 && s.c < 11.0, "cięciwa {}", s.c);
    }
}
