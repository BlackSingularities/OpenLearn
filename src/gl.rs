//! Laboratorium podwozia (jak w dawnej wersji): amortyzator olejowo-gazowy przy postoju i przy przyziemieniu,
//! hamowanie z autobrake (dobieg, nagrzewanie tarcz węglowych) i sterowanie kołem przednim na ziemi
//! (promienie zakrętu, zawracanie na końcu pasa – czy samolot się zmieści). Same obliczenia; położenie samolotu
//! ustawia `tl::Sim`, rysunki `ui::gl_ui`.

use glam::Vec3;

/* ======================= amortyzator ======================= */

/// Gaz w amortyzatorze: wykładnik politropy, długość słupa gazu (m), ciśnienie wstępne (bar), największy skok (m).
const GAS_N: f32 = 1.3;
const GAS_COL: f32 = 0.6;
const GAS_P0: f32 = 22.0;
const GAS_MAX: f32 = 0.55;
/// Skok amortyzatora głównego na postoju (m).
pub const STROKE_STATIC: f32 = 0.46;

fn static_ratio() -> f32 {
    (1.0 / (1.0 - STROKE_STATIC / GAS_COL)).powf(GAS_N)
}

/// Skok (m) i ciśnienie gazu (bar) przy obciążeniu `l` (1 – ciężar samolotu na postoju).
pub fn shock(l: f32) -> (f32, f32) {
    let r = l.max(0.0) * static_ratio();
    let s = if r <= 1.0 { 0.0 } else { (GAS_COL * (1.0 - r.powf(-1.0 / GAS_N))).min(GAS_MAX) };
    (s, GAS_P0 * (1.0 / (1.0 - s / GAS_COL)).powf(GAS_N))
}

/// Obciążenie goleni w chwili `u` (s) po przyziemieniu: szybki skok, tłumione wahania, postój.
pub fn land_load(u: f32) -> f32 {
    1.0 - (-2.0 * u).exp() * ((5.5 * u).cos() - 0.7 * (5.5 * u).sin())
}

/// Przyziemienie w pętli: (wysokość kół nad pasem w m, obciążenie, pochylenie w °, prędkość m/s).
pub fn landing(t: f32) -> (f32, f32, f32, f32) {
    const T_TD: f32 = 2.2;
    if t < T_TD {
        let k = 1.0 - t / T_TD;
        (1.6 * k * k + 0.25 * k, 0.0, 4.5, V_TD)
    } else {
        let u = t - T_TD;
        let pitch = 4.5 * (1.0 - ((u - 1.2) / 2.0).clamp(0.0, 1.0));
        (0.0, land_load(u), pitch, (V_TD - 2.2 * u).max(20.0))
    }
}
pub const LAND_CYCLE: f32 = 8.0;

/* ======================= hamulce ======================= */

/// Prędkość przyziemienia (m/s, ok. 134 kt) i masa do lądowania (kg).
pub const V_TD: f32 = 69.0;
pub const MASS: f32 = 220000.0;
/// Ustawienia autobrake i opóźnienie (m/s²).
pub const AUTOBRAKE: [(&str, f32); 4] = [("LO", 1.7), ("2", 2.2), ("3", 3.0), ("HI", 3.8)];
pub const AB_OPTS: &[(&str, f32)] = &[("LO", 0.0), ("2", 1.0), ("3", 2.0), ("HI", 3.0)];
/// Opóźnienie w pierwszej sekundzie po przyziemieniu (koła się rozkręcają, wysuwają się spojlery).
pub const A_TOUCH: f32 = 0.6;
/// Ciepło właściwe pakietu tarcz jednego koła (J/K).
pub const BRAKE_HC: f32 = 110.0 * 1100.0;

/// Przewidywany dobieg: droga (m) i czas (s).
pub fn rollout(a: f32) -> (f32, f32) {
    let v1 = V_TD - A_TOUCH;
    (V_TD - A_TOUCH / 2.0 + v1 * v1 / (2.0 * a), 1.0 + v1 / a)
}

/// Stan dobiegu.
#[derive(Clone, Copy, Debug, Default)]
pub struct Roll {
    pub t: f32,
    pub v: f32,
    pub dist: f32,
    pub a: f32,
    /// Temperatura tarcz (°C).
    pub temp: f32,
    pub stop: f32,
}

impl Roll {
    pub fn reset(&mut self) {
        *self = Roll { v: V_TD, temp: 120.0, ..Default::default() };
    }
    /// Krok dobiegu przy opóźnieniu autobrake `ab`; po zatrzymaniu – postój i od nowa.
    pub fn step(&mut self, ab: f32, dt: f32) {
        if self.v <= 0.0 {
            self.stop += dt;
            if self.stop > 4.0 {
                self.reset();
            }
            return;
        }
        self.t += dt;
        // pierwsza sekunda – rozkręcanie kół, potem hamowanie narasta w ok. 1,5 s
        self.a = if self.t < 1.0 { A_TOUCH } else { A_TOUCH + (ab - A_TOUCH) * ((self.t - 1.0) / 1.5).clamp(0.0, 1.0) };
        let brake_a = (self.a - 0.9).max(0.0); // część opóźnienia dają odwracacze i opór, resztę hamulce
        self.temp += MASS * brake_a * self.v * dt * 0.85 / (12.0 * BRAKE_HC);
        self.dist += self.v * dt;
        self.v = (self.v - self.a * dt).max(0.0);
    }
}

/* ======================= sterowanie ======================= */

/// Położenie kół: przednie (x) i środek wózków głównych (x, z), koło skrajne wózka (z), końcówka skrzydła.
pub const NOSE_X: f32 = -31.4;
pub const MLG_X: f32 = 1.3;
pub const MLG_Z: f32 = crate::model::gear::MZ;
pub const MAIN_OUT: f32 = MLG_Z + 0.6;
pub const TYRE_HALF: f32 = 0.25;
/// Wymagany zapas od krawędzi nawierzchni (m).
pub const EDGE_CLR: f32 = 4.5;
/// Środek zakrętu na przedłużeniu nieskrętnych osi wózków (tylna oś skręca).
pub const TURN_X: f32 = MLG_X - 0.75;
pub fn tip() -> Vec3 {
    crate::model::a350::wing_pt(crate::model::a350::W_REND - 0.1, 0.5, true)
}
/// Pasy: nazwa, szerokość pasa i poszerzenie (zatoczka do zawracania na końcu pasa, po stronie zakrętu) w m.
pub const LEVELS: [(&str, f32, f32); 3] = [("pas 60 m", 60.0, 0.0), ("pas 45 m z zatoczką", 45.0, 20.0), ("pas 45 m", 45.0, 0.0)];
/// Długość zatoczki wzdłuż pasa (m).
pub const PAD_LEN: f32 = 70.0;
pub const LVL_OPTS: &[(&str, f32)] = &[("pas 60 m", 0.0), ("pas 45 m z zatoczką", 1.0), ("pas 45 m", 2.0)];
/// Prędkość koła przedniego przy zawracaniu (m/s) i przyspieszenie animacji.
pub const TURN_V: f32 = 2.6;
pub const TURN_K: f32 = 3.0;

/// Promienie zakrętu przy skręcie koła przedniego δ (°): środek (od osi kadłuba), koło przednie, końcówka skrzydła.
pub struct Radii {
    pub rc: f32,
    pub nose: f32,
    pub tip: f32,
}
pub fn radii(delta: f32) -> Option<Radii> {
    let d = delta.abs().to_radians();
    if d < 0.02 {
        return None;
    }
    let wb = TURN_X - NOSE_X;
    let rc = wb / d.tan();
    let t = tip();
    Some(Radii { rc, nose: wb.hypot(rc), tip: (t.x - TURN_X).hypot(rc + t.z) })
}

/// Zawracanie: zasięg kół w poprzek pasa (od skrajnego punktu po stronie przeciwnej) i potrzebna szerokość.
pub struct UTurn {
    pub r: Radii,
    pub z_min: f32,
    pub z_max: f32,
    pub need: f32,
}
pub fn u_turn(delta: f32) -> Option<UTurn> {
    let r = radii(delta)?;
    let z_min = -MAIN_OUT - TYRE_HALF;
    let z_max = (r.rc + r.nose).max(2.0 * r.rc + MAIN_OUT) + TYRE_HALF;
    Some(UTurn { need: z_max - z_min + 2.0 * EDGE_CLR, z_min, z_max, r })
}

/// Punkt samolotu (x, z w układzie samolotu, strona zakrętu dodatnia) po obrocie o θ wokół środka zakrętu.
pub fn turned(rc: f32, th: f32, x: f32, z: f32) -> (f32, f32) {
    // środek zakrętu w (TURN_X, rc); obrót „w lewo” (nos ku +z)
    let (dx, dz) = (x - TURN_X, z - rc);
    let (c, s) = (th.cos(), th.sin());
    (TURN_X + dx * c + dz * s, rc - dx * s + dz * c)
}

/// Punkty sprawdzane na krawędzi nawierzchni: koło przednie i skrajne koła obu wózków.
pub fn check_pts() -> Vec<(f32, f32, &'static str)> {
    let mut v = vec![(NOSE_X, 0.0, "koło przednie")];
    for dx in [-1.0f32, 1.0] {
        v.push((MLG_X + dx, MAIN_OUT, "wózek po stronie zakrętu"));
        v.push((MLG_X + dx, -MAIN_OUT, "wózek po stronie zewnętrznej"));
    }
    v
}

/// Kąt θ (rad), przy którym pierwsze koło zjeżdża z nawierzchni o szerokości `w` (None – mieści się).
pub fn first_off(u: &UTurn, w: f32) -> Option<(f32, f32, f32)> {
    let z_edge_far = u.z_min - EDGE_CLR + w;
    let z_edge_near = u.z_min - EDGE_CLR;
    let n = 360;
    for i in 0..=n {
        let th = std::f32::consts::PI * i as f32 / n as f32;
        for (x, z, _) in check_pts() {
            let (px, pz) = turned(u.r.rc, th, x, z);
            if pz + TYRE_HALF > z_edge_far || pz - TYRE_HALF < z_edge_near {
                return Some((th, px, pz));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shock_static_and_hard_landing() {
        let (s1, p1) = shock(1.0);
        assert!((s1 - STROKE_STATIC).abs() < 0.01, "skok {s1}");
        let (s2, p2) = shock(1.5);
        assert!(s2 > s1 && p2 > p1);
        assert_eq!(shock(0.0).0, 0.0);
    }

    #[test]
    fn rollout_shorter_with_hi() {
        assert!(rollout(3.8).0 < rollout(1.7).0);
    }

    #[test]
    fn u_turn_full_lock_needs_about_60m() {
        let u = u_turn(70.0).unwrap();
        assert!(u.need > 50.0 && u.need < 75.0, "potrzeba {}", u.need);
        assert!(first_off(&u, 45.0).is_some());
    }
}
