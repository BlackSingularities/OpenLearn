//! Laboratorium podwozia A320 (jak w dawnej wersji): amortyzator olejowo-gazowy przy postoju i przy
//! przyziemieniu, hamowanie z autobrake (dobieg, nagrzewanie tarcz węglowych) i sterowanie kołem przednim na
//! ziemi (promienie zakrętu, zawracanie – czy samolot się zmieści). Same obliczenia; położenie samolotu ustawia
//! `tl::Sim`, rysunki `ui::gear_ui`.

use glam::Vec3;

use crate::model::a320;

/* ======================= amortyzator ======================= */

/// Gaz w amortyzatorze: wykładnik politropy, długość słupa gazu (m), ciśnienie wstępne (bar), największy skok (m).
const GAS_N: f32 = 1.3;
const GAS_COL: f32 = 0.5;
const GAS_P0: f32 = 18.0;
pub const GAS_MAX: f32 = 0.47;
/// Skok amortyzatora głównego na postoju (m).
pub const STROKE_STATIC: f32 = 0.33;
/// Ugięcie goleni przedniej względem głównej (krótsza goleń, mniejszy skok).
pub const NOSE_K: f32 = 0.55;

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

/// Chwila przyziemienia w pętli lądowania (s).
pub const T_TD: f32 = 2.2;
/// Przyziemienie w pętli: (wysokość kół nad pasem w m, obciążenie, pochylenie w °, prędkość m/s).
pub fn landing(t: f32) -> (f32, f32, f32, f32) {
    if t < T_TD {
        let k = 1.0 - t / T_TD;
        (1.4 * k * k + 0.2 * k, 0.0, 5.0, V_TD)
    } else {
        let u = t - T_TD;
        let pitch = 5.0 * (1.0 - ((u - 1.2) / 2.0).clamp(0.0, 1.0));
        (0.0, land_load(u), pitch, (V_TD - 2.2 * u).max(20.0))
    }
}
pub const LAND_CYCLE: f32 = 8.0;
/// Droga przebyta w pętli lądowania (m) – całka prędkości.
pub fn landing_dist(t: f32) -> f32 {
    if t < T_TD {
        V_TD * t
    } else {
        let u = t - T_TD;
        let ue = u.min((V_TD - 20.0) / 2.2);
        V_TD * T_TD + V_TD * ue - 1.1 * ue * ue + 20.0 * (u - ue)
    }
}

/* ======================= hamulce ======================= */

/// Prędkość przyziemienia (m/s, ok. 130 kt) i masa do lądowania (kg).
pub const V_TD: f32 = 67.0;
pub const MASS: f32 = 62000.0;
/// Ustawienia hamowania i opóźnienie (m/s²): bez hamulców kół zostają odwracacze ciągu i opór.
pub const AUTOBRAKE: [(&str, f32); 3] = [("bez hamulców", 0.9), ("LO", 1.7), ("MED", 3.0)];
pub const AB_OPTS: &[(&str, f32)] = &[("bez hamulców kół", 0.0), ("LO", 1.0), ("MED", 2.0)];
/// Opóźnienie w pierwszej sekundzie po przyziemieniu (koła się rozkręcają, wysuwają się spoilery).
pub const A_TOUCH: f32 = 0.6;
/// Opóźnienie od odwracaczy ciągu i oporu – resztę dają hamulce kół.
pub const A_REV: f32 = 0.9;
/// Hamowane koła (cztery główne) i ciepło właściwe pakietu tarcz jednego koła (J/K).
pub const BRAKED: f32 = 4.0;
pub const BRAKE_HC: f32 = 90.0 * 1100.0;
/// Temperatura tarcz przed lądowaniem (°C) i próg ostrzeżenia HOT na ekranie kół.
pub const T0: f32 = 100.0;
pub const T_HOT: f32 = 300.0;
/// Miejsce przyziemienia na pasie (m od progu).
pub const U_TD: f32 = 400.0;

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
        *self = Roll { v: V_TD, temp: T0, ..Default::default() };
    }
    /// Krok dobiegu przy opóźnieniu `ab`; po zatrzymaniu – postój i od nowa.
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
        // poniżej ok. 70 kt odwracacze przechodzą na bieg jałowy – hamulce przejmują więcej
        let brake_a = (self.a - A_REV * (self.v / V_TD).clamp(0.3, 1.0)).max(0.0);
        self.temp += MASS * brake_a * self.v * dt * 0.85 / (BRAKED * BRAKE_HC);
        self.dist += self.v * dt;
        self.v = (self.v - self.a * dt).max(0.0);
    }
}

/* ======================= sterowanie ======================= */

/// Przednie koła (x) i środek kół głównych (x, z), koło zewnętrzne (z), połowa szerokości opony.
pub fn nose_x() -> f32 {
    a320::pt(5.20, 0.0, 0.0).x
}
pub fn mlg_x() -> f32 {
    a320::pt(17.84, 0.0, 0.0).x
}
pub const MLG_Z: f32 = 3.795;
pub const MAIN_OUT: f32 = MLG_Z + 0.465;
pub const TYRE_HALF: f32 = 0.2;
/// Wymagany zapas od krawędzi nawierzchni dla samolotów wielkości A320 (m).
pub const EDGE_CLR: f32 = 3.0;
/// Środek zakrętu na przedłużeniu osi kół głównych (koła główne się nie skręcają).
pub fn turn_x() -> f32 {
    mlg_x()
}
/// Koniec lewego skrzydła (tylny róg końcówki – najdalej od środka zakrętu).
pub fn tip() -> Vec3 {
    a320::wing_chord(a320::WING_TIP, 1.0)
}
/// Nawierzchnie: nazwa i szerokość (m).
pub const LEVELS: [(&str, f32); 3] = [("pas 45 m", 45.0), ("pas 30 m", 30.0), ("droga kołowania 23 m", 23.0)];
pub const LVL_OPTS: &[(&str, f32)] = &[("pas 45 m", 0.0), ("pas 30 m", 1.0), ("droga kołowania 23 m", 2.0)];
/// Prędkość koła przedniego przy zawracaniu (m/s) i przyspieszenie animacji.
pub const TURN_V: f32 = 2.6;
pub const TURN_K: f32 = 3.0;
/// Największy skręt koła przedniego kierownicą (tillerem).
pub const STEER_MAX: f32 = 75.0;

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
    let wb = turn_x() - nose_x();
    let rc = wb / d.tan();
    let t = tip();
    Some(Radii { rc, nose: wb.hypot(rc), tip: (t.x - turn_x()).hypot(rc + t.z) })
}

/// Zawracanie: zasięg kół w poprzek nawierzchni i potrzebna szerokość (z zapasem z obu stron).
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
    let (dx, dz) = (x - turn_x(), z - rc);
    let (c, s) = (th.cos(), th.sin());
    (turn_x() + dx * c + dz * s, rc - dx * s + dz * c)
}

/// Punkty sprawdzane na krawędzi nawierzchni: koła przednie i zewnętrzne koła obu goleni.
pub fn check_pts() -> Vec<(f32, f32)> {
    vec![(nose_x(), 0.0), (mlg_x(), MAIN_OUT), (mlg_x(), -MAIN_OUT)]
}

/// Kąt θ (rad), przy którym pierwsze koło zjeżdża z zapasu na nawierzchni o szerokości `w` (None – mieści się).
pub fn first_off(u: &UTurn, w: f32) -> Option<(f32, f32, f32)> {
    let z_edge_far = u.z_min - EDGE_CLR + w;
    let z_edge_near = u.z_min - EDGE_CLR;
    let n = 360;
    for i in 0..=n {
        let th = std::f32::consts::PI * i as f32 / n as f32;
        for (x, z) in check_pts() {
            let (px, pz) = turned(u.r.rc, th, x, z);
            if pz + TYRE_HALF > z_edge_far - EDGE_CLR || pz - TYRE_HALF < z_edge_near {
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
    fn rollout_shorter_with_med() {
        assert!(rollout(3.0).0 < rollout(1.7).0);
        assert!(rollout(0.9).0 < 3000.0 - U_TD, "dobieg bez hamulców mieści się na pasie");
    }

    #[test]
    fn geometry_matches_a320() {
        // rozstaw osi 12,6 m
        assert!(((mlg_x() - nose_x()) - 12.64).abs() < 0.05);
        // zawracanie przy pełnym skręcie: ok. 21 m nawierzchni bez zapasów, mieści się na pasie 30 m
        let u = u_turn(STEER_MAX).unwrap();
        let bare = u.need - 2.0 * EDGE_CLR;
        assert!(bare > 19.0 && bare < 24.0, "potrzeba {bare}");
        assert!(first_off(&u, 30.0).is_none());
        assert!(first_off(&u, 23.0).is_some());
        // końcówka skrzydła zatacza łuk o promieniu ok. 20 m
        assert!(u.r.tip > 17.0 && u.r.tip < 24.0, "końcówka {}", u.r.tip);
    }

    #[test]
    fn landing_distance_continuous() {
        let a = landing_dist(T_TD - 0.001);
        let b = landing_dist(T_TD + 0.001);
        assert!((a - b).abs() < 0.5);
    }
}
