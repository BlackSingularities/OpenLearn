//! Laboratorium skrzydła (jak w dawnej wersji webowej): wzór na siłę nośną, siły w zakręcie, wiry brzegowe i opór
//! indukowany, plaster skrzydła z opływem profilu i klapy w przekroju. Same obliczenia – położenie samolotu
//! ustawia `tl::Sim`, a rysunki `ui::wl_ui`. Liczby dla A320ceo; wartości aerodynamiczne są przybliżone.

use crate::tl::{Params, G0};
use crate::ui::particles::{Drift, Mote, Rng};

/// Airbus A320ceo: powierzchnia skrzydeł (m²), maksymalna masa startowa (kg), rozpiętość (m).
pub const S: f32 = 122.6;
pub const MTOW: f32 = 78000.0;
pub const SPAN: f32 = 34.1;
/// Typowa masa w locie (kg) – zakręt i wiry.
pub const M_FLIGHT: f32 = 64000.0;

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
    let vs1 = (2.0 * M_FLIGHT * G0 / (1.225 * S * 1.5)).sqrt();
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
    /// Końcówka lewego skrzydła (szczyt wingtip fence albo koniec płata) i CL.
    pub tip: glam::Vec3,
    pub cl: f32,
}

impl Vortex {
    /// Odległość osi lewego wiru od osi samolotu w miejscu x (zwija się od końcówki do b₀/2).
    pub fn zc(&self, x: f32) -> f32 {
        self.tip.z + (self.b0 / 2.0 - self.tip.z) * (1.0 - (-(x - self.tip.x) / 60.0).exp())
    }
    /// Wysokość osi wiru w miejscu x (wiry opadają; na rysunku opadanie ×6).
    pub fn yc(&self, x: f32) -> f32 {
        self.tip.y - (x - self.tip.x) * self.sink * 6.0 / self.v - 0.04 * (x - self.tip.x) * self.cl
    }
    /// Samolot lecący w śladzie (nie w skali odległości): tuż przy lewym wirze, kołysany przez niego.
    pub fn follower(&self, t: f32) -> glam::Mat4 {
        let x = 45.0;
        let p = glam::Vec3::new(x, self.yc(x) + 2.0, self.zc(x) - 3.0);
        let k = 0.6 + 0.4 * (self.cl / 1.2).min(1.3);
        let bank = k * (0.42 * (t * 0.9).sin() + 0.18 * (t * 2.3 + 1.0).sin());
        glam::Mat4::from_translation(p) * glam::Mat4::from_rotation_x(bank) * glam::Mat4::from_rotation_z(0.04 * (t * 1.3).sin()) * glam::Mat4::from_scale(glam::Vec3::splat(0.6))
    }
}

pub fn vortex(pr: &Params) -> Vortex {
    let cl = pr.cl;
    let w = M_FLIGHT * G0;
    let approach = cl >= 0.9;
    let rho = isa_rho(if approach { 500.0 } else { 11000.0 });
    let v = (2.0 * w / (rho * S * cl)).sqrt();
    let ar = SPAN * SPAN / S;
    // wingtip fence zmniejsza opór indukowany tylko trochę (ok. 1%); sharklety A320neo – ok. 4%
    let e = if pr.fence { 0.81 } else { 0.8 };
    let cdi = cl * cl / (std::f32::consts::PI * e * ar);
    let eps = cl / (std::f32::consts::PI * e * ar);
    let b0 = std::f32::consts::FRAC_PI_4 * SPAN;
    let gamma = w / (rho * v * b0);
    let sink = gamma / (std::f32::consts::TAU * b0);
    let tip = crate::model::a320::wing_pt(crate::model::a320::WING_TIP, 0.6, true) + if pr.fence { glam::Vec3::Y * 0.4 } else { glam::Vec3::ZERO };
    Vortex { approach, v, ar, e, cdi, eps, cd0: if approach { 0.03 } else { 0.016 }, b0, gamma, sink, tip, cl }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> Params {
        let s = crate::lesson::SceneState { plane: Default::default(), night: false, par: crate::lesson::par_defaults() };
        Params::of(&s)
    }

    #[test]
    fn cruise_lift_close_to_weight() {
        let mut p = params();
        p.v_kmh = 830.0;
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
        assert!(v.sink > 0.8 && v.sink < 3.0, "opadanie {}", v.sink);
    }
}

/* ======================= plaster skrzydła i opływ profilu ======================= */

/// Stacja plastra (m od osi kadłuba) i jego granice – za silnikiem, na zewnętrznej klapie.
pub const SLICE_R: f32 = 9.0;
pub const SLAB: (f32, f32) = (8.86, 9.14);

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
    use crate::model::a320::wing_pt;
    let s = |i: usize| (1.0 - (i as f32 / 60.0 * std::f32::consts::PI).cos()) / 2.0;
    let up: Vec<glam::Vec3> = (0..=60).map(|i| wing_pt(SLICE_R, s(i), true)).collect();
    let lo: Vec<glam::Vec3> = (0..=60).map(|i| wing_pt(SLICE_R, s(i), false)).collect();
    let le = (up[0] + lo[0]) / 2.0;
    let te = (up[60] + lo[60]) / 2.0;
    Section { c: te.x - le.x, pivot: (le + te) / 2.0, up, lo, le, te }
}

/// Profile NACA czterocyfrowe do porównania z profilem A320: nazwa, wygięcie m, jego miejsce p, grubość t
/// (ułamki cięciwy), opis.
pub struct Naca {
    pub name: &'static str,
    pub m: f32,
    pub p: f32,
    pub t: f32,
    pub note: &'static str,
}

pub const NACA: [Naca; 4] = [
    Naca { name: "NACA 0012 (symetryczny)", m: 0.0, p: 0.4, t: 0.12, note: "Symetryczny – górna i dolna powierzchnia są lustrzanym odbiciem. Przy α = 0 nie daje siły nośnej. Taki profil ma usterzenie i samoloty akrobacyjne (lecą tak samo „na plecach”)." },
    Naca { name: "NACA 2412 (lekko wygięty)", m: 0.02, p: 0.4, t: 0.12, note: "Wygięcie 2% cięciwy w 40% jej długości, grubość 12%. Daje siłę nośną nawet przy α = 0. Klasyczny profil małych samolotów, m.in. Cessny 172." },
    Naca { name: "NACA 4412 (mocno wygięty)", m: 0.04, p: 0.4, t: 0.12, note: "Większe wygięcie to więcej siły nośnej przy małych kątach, ale też większy opór i moment pochylający nosem w dół. Dobry dla wolnych samolotów." },
    Naca { name: "NACA 6409 (cienki, bardzo wygięty)", m: 0.06, p: 0.4, t: 0.09, note: "Cienki i mocno wygięty – jak skrzydło szybowca modelarskiego czy ptaka. Dużo siły nośnej przy małej prędkości, ale przy prędkości odrzutowca dawałby ogromny opór." },
];

impl Naca {
    /// Górna i dolna powierzchnia oraz linia szkieletowa: punkty (x, y) w ułamkach cięciwy, od krawędzi natarcia.
    pub fn shape(&self, n: usize) -> (Vec<(f32, f32)>, Vec<(f32, f32)>, Vec<(f32, f32)>) {
        let (m, p, t) = (self.m, self.p, self.t);
        let (mut up, mut lo, mut cam) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..=n {
            let x = (1.0 - (i as f32 / n as f32 * std::f32::consts::PI).cos()) / 2.0;
            let yt = 5.0 * t * (0.2969 * x.sqrt() - 0.126 * x - 0.3516 * x * x + 0.2843 * x.powi(3) - 0.1036 * x.powi(4));
            let (yc, dy) = if m == 0.0 {
                (0.0, 0.0)
            } else if x < p {
                (m / (p * p) * (2.0 * p * x - x * x), 2.0 * m / (p * p) * (p - x))
            } else {
                (m / ((1.0 - p) * (1.0 - p)) * (1.0 - 2.0 * p + 2.0 * p * x - x * x), 2.0 * m / ((1.0 - p) * (1.0 - p)) * (p - x))
            };
            let th = dy.atan();
            up.push((x - yt * th.sin(), yc + yt * th.cos()));
            lo.push((x + yt * th.sin(), yc - yt * th.cos()));
            cam.push((x, yc));
        }
        (up, lo, cam)
    }
    /// Kąt zerowej siły nośnej (°) z teorii cienkiego profilu – ok. tyle stopni, ile procent wygięcia.
    pub fn alpha0(&self) -> f32 {
        -self.m * 100.0 * 1.05
    }
    /// Współczynnik siły nośnej przy kącie natarcia `a` (°): ok. 0,105 na stopień od kąta zerowej siły
    /// nośnej, z przeciągnięciem jak w krzywej A320 (cienki profil przeciąga się wcześniej).
    pub fn cl(&self, a: f32) -> f32 {
        let crit = if self.t < 0.1 { 12.0 } else { 15.0 };
        cl_gen(a, 0.105 * (-self.alpha0() - 2.0), crit)
    }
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
        Self::with(&foil())
    }
    /// Odwzorowanie dla innego profilu obliczeniowego (np. mocniej wygiętego przy wysuniętych klapach).
    pub fn with(af: &Airfoil) -> Self {
        let s = section();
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

/// Większy wycinek (widok 3D): skrzydło od tej stacji (m od osi) do ścianki plastra – z silnikiem.
pub const PIECE_Z0: f32 = 3.4;

/// Przekrój na stacji `z` względem plastra: przesunięcie środka cięciwy (skos, wznios) i skala cięciwy.
#[derive(Clone, Copy, Debug)]
pub struct Station {
    pub d: glam::Vec3,
    pub k: f32,
}

pub fn station(z: f32) -> Station {
    use crate::model::a320::wing_pt;
    let mid = |r: f32| (wing_pt(r, 0.0, true) + wing_pt(r, 0.0, false) + wing_pt(r, 1.0, true) + wing_pt(r, 1.0, false)) / 4.0;
    let ch = |r: f32| wing_pt(r, 1.0, true).x - wing_pt(r, 0.0, true).x;
    let z = z.clamp(2.0, crate::model::a320::WING_TIP);
    let d = mid(z) - mid(SLICE_R);
    Station { d: glam::Vec3::new(d.x, d.y, 0.0), k: ch(z) / ch(SLICE_R) }
}

impl Station {
    /// Punkt narysowany przy plastrze (układ samolotu) przeniesiony na tę stację, płaszczyzna `z`.
    pub fn map(&self, p: glam::Vec3, pivot: glam::Vec3, z: f32) -> glam::Vec3 {
        let q = pivot + self.d + (p - pivot) * self.k;
        glam::Vec3::new(q.x, q.y, z)
    }
}

/// Opływ: cząstki ze smugami albo linie czasu (punkty wypuszczone razem).
#[derive(Clone, Debug, Default)]
pub struct Flow {
    /// Cząstki opływu – wspólny rój cząstek swobodnych.
    pub ps: Drift,
    pub lines: Vec<Vec<Option<(f32, f32)>>>,
    pub last: f32,
    t: f32,
    key: (bool, bool),
}

impl Flow {
    /// Nowa cząstka: w dowolnym miejscu pola albo tuż przed nim, w płaszczyźnie przy plastrze skrzydła
    /// (w widoku 3D – na całej szerokości wycinka).
    fn spawn(r: &mut Rng, anywhere: bool, wide: bool) -> Mote {
        let x = if anywhere { FX0 + r.next() * (FX1 - FX0) } else { FX0 - r.next() * 0.4 };
        let y = (r.next() * 2.0 - 1.0) * FY;
        let (z0, z1) = if wide { (PIECE_Z0 - 1.2, SLAB.1 + 1.2) } else { (SLAB.0 - 0.9, SLAB.1 + 0.9) };
        let z = z0 + r.next() * (z1 - z0);
        Mote { x, y, z, trail: Vec::new() }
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
    /// Krok opływu. Zmiana kąta natarcia nie czyści roju: cząstki płyną dalej w nowym polu (te, które
    /// znalazły się w profilu, rodzą się na nowo przed nim), więc przy przesuwaniu suwaka obraz nie znika.
    pub fn step(&mut self, alpha: f32, time_lines: bool, wide: bool, dt: f32) {
        let af = foil();
        let g = af.gamma(alpha);
        let key = (time_lines, wide);
        if key != self.key {
            self.key = key;
            self.ps.clear();
            self.lines.clear();
            self.last = -10.0;
        }
        let dt = dt.min(0.05) * 1.3;
        self.t += dt;
        if !time_lines {
            let n = if wide { 560 } else { 300 };
            self.ps.step(n, 14, |r, any| Self::spawn(r, any, wide), |x, y| Self::adv(&af, alpha, g, x, y, dt), |m| m.x > FX1 + 0.6);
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

/// Linie prądu opływu profilu `af` przy kącie `alpha` (rad), zaczynające się przed profilem na wysokościach `ys`:
/// punkty w układzie profilu (co ok. 0,1 cięciwy) i prędkość w każdym z nich (1 – napływ).
pub fn stream_lines(af: &Airfoil, alpha: f32, g: f32, ys: &[f32]) -> Vec<(Vec<(f32, f32)>, Vec<f32>)> {
    ys.iter()
        .filter_map(|&y0| {
            let (mut x, mut y) = (-3.6f32, y0);
            let mut pts = Vec::new();
            let mut sv = Vec::new();
            for k in 0..600 {
                let Some((u, v)) = af.world_vel(x, y, alpha, g) else { break };
                let sp = u.hypot(v).max(1e-3);
                if k % 3 == 0 {
                    pts.push((x, y));
                    sv.push(sp.min(2.6));
                }
                x += u / sp * 0.035;
                y += v / sp * 0.035;
                if x > 4.8 {
                    break;
                }
            }
            (pts.len() > 4).then_some((pts, sv))
        })
        .collect()
}

/// Konfiguracja klap i slotów: nazwa, położenie klap w modelu (0–1: klapa 0–40°, slot razem z nią), przyrost CL,
/// krytyczny kąt natarcia (°), oznaczenie na ekranie (CONF), tryb ciągu i N1, opis.
pub struct FlapCfg {
    pub name: &'static str,
    pub f: f32,
    pub dcl: f32,
    pub a_crit: f32,
    pub conf: &'static str,
    pub thr: (&'static str, f32),
    pub note: &'static str,
}

pub const CONFIGS: [FlapCfg; 4] = [
    FlapCfg { name: "gładkie (przelot)", f: 0.0, dcl: 0.0, a_crit: 15.5, conf: "0", thr: ("CLB", 89.0), note: "Najmniejszy opór – konfiguracja przelotowa. Skrzydło jest małe i płaskie, dobre do szybkiego lotu." },
    FlapCfg { name: "start", f: 0.4, dcl: 0.5, a_crit: 17.5, conf: "1+F", thr: ("FLEX", 86.0), note: "Sloty i trochę wysunięte klapy: więcej siły nośnej przy niewielkim wzroście oporu – samolot szybciej się odrywa, a wciąż dobrze się wznosi." },
    FlapCfg { name: "podejście", f: 0.8, dcl: 0.95, a_crit: 16.0, conf: "3", thr: ("SPEED", 50.0), note: "Wolniejszy lot przy podejściu do lądowania – skrzydło większe i mocniej wygięte." },
    FlapCfg { name: "lądowanie", f: 1.0, dcl: 1.35, a_crit: 14.5, conf: "FULL", thr: ("SPEED", 45.0), note: "Największa siła nośna i duży opór – samolot leci wolno i stromo podchodzi do pasa, a opór pomaga wytracać prędkość." },
];
pub const CONFIG_OPTS: &[(&str, f32)] = &[("gładkie (przelot)", 0.0), ("start", 1.0), ("podejście", 2.0), ("lądowanie", 3.0)];

/// Maksymalna masa do lądowania A320ceo (kg).
pub const MLW: f32 = 66000.0;

/// CL(α) dla konfiguracji: przyrost `dcl` i krytyczny kąt `a_crit`.
pub fn cl_gen(a: f32, dcl: f32, a_crit: f32) -> f32 {
    let a1 = a_crit - 3.5;
    let lin = |x: f32| 0.105 * (x + 2.0) + dcl;
    if a <= a1 {
        return lin(a);
    }
    let top = lin(a1) + 0.11;
    if a <= a_crit {
        let k = (a - a1) / (a_crit - a1);
        return lin(a1) + 0.11 * (1.0 - (1.0 - k) * (1.0 - k));
    }
    (top * 0.5).max(top - 0.09 * (a - a_crit) - 0.004 * (a - a_crit).powi(2))
}

impl FlapCfg {
    pub fn cl(&self, a: f32) -> f32 {
        cl_gen(a, self.dcl, self.a_crit)
    }
    pub fn cl_max(&self) -> f32 {
        (0..200).map(|i| self.cl(-6.0 + i as f32 * 0.14)).fold(f32::MIN, f32::max)
    }
    /// Prędkość przeciągnięcia (m/s) przy maksymalnej masie do lądowania, przy ziemi.
    pub fn vs(&self) -> f32 {
        (2.0 * MLW * G0 / (1.225 * S * self.cl_max())).sqrt()
    }
    /// Profil do obliczeń opływu: im bardziej wysunięta mechanizacja, tym mocniej wygięty.
    pub fn foil(&self) -> Airfoil {
        Airfoil::new(0.1, 0.06 + 0.075 * self.dcl / 1.35)
    }
}

/// Krytyczny kąt natarcia skrzydła (°) i krzywe CL, CD.
pub const ALPHA_CRIT: f32 = 15.5;
pub fn cl_of(a: f32) -> f32 {
    cl_gen(a, 0.0, ALPHA_CRIT)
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
    fn flaps_lower_stall_speed() {
        let v: Vec<f32> = CONFIGS.iter().map(|c| c.vs() * 3.6).collect();
        assert!(v.windows(2).all(|w| w[1] < w[0]), "{v:?}");
        assert!(v[3] > 180.0 && v[3] < 230.0 && v[0] > 240.0, "{v:?}");
    }

    #[test]
    fn stations_follow_sweep() {
        let a = station(SLICE_R);
        assert!(a.d.length() < 1e-4 && (a.k - 1.0).abs() < 1e-4);
        let b = station(5.0);
        assert!(b.d.x < -1.0 && b.k > 1.15, "{:?} {}", b.d, b.k);
    }

    #[test]
    fn section_has_real_chord() {
        let s = section();
        assert!(s.c > 2.5 && s.c < 5.0, "cięciwa {}", s.c);
    }
}
