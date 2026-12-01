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
