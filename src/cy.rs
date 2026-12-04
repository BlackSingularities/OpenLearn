//! „Od lądowania do lądowania” – jeden ciągły cykl pracy samolotu (jak w dawnej wersji): wjazd na stanowisko,
//! obsługa naziemna, wypychanie, kołowanie, start, lot, lądowanie i zjazd z pasa, a potem od nowa.
//! Cała historia to jedna oś czasu z 15 odcinków; stan samolotu, pojazdów i ludzi jest funkcją czasu.
//!
//! Układy: lotnisko – u wzdłuż pasa od progu 27R, v w lewo od osi pasa (m), w modelu x = −u, z = v. Samolot stoi
//! zawsze w środku sceny (nos w −x), a porusza się lotnisko. Stanowisko opisane jest w układzie samolotu, który na
//! nim stoi.

use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::OnceLock;

use glam::{Mat4, Vec3};

use crate::model::a350::{self, GROUND as G, PAX_DOORS};
use crate::story::sm;

/// Koło przednie i podwozie główne (x, ±z).
pub const NOSE: f32 = -31.4;
pub const MLG: (f32, f32) = (1.3, crate::model::gear::MZ);
/// Zjazd z pasa, droga równoległa, łącznik do progu i linia oczekiwania przed pasem.
pub const EXIT_U: f32 = 1850.0;
pub const EXIT_R: f32 = 50.0;
pub const TWY_V: f32 = -180.0;
pub const A1_U: f32 = 40.0;
pub const HOLD_V: f32 = -90.0;
/// Stanowisko przy terminalu (środek układu samolotu) i fasada terminalu.
pub const GATE: (f32, f32) = (1560.0, -272.0);
pub const GATE_PSI: f32 = -FRAC_PI_2;
pub const TERM_V: f32 = -320.0;
/// Kontenery w ładowniach: przedniej i tylnej.
pub const N_CAN: [usize; 2] = [14, 12];
/// Drzwi ładowni na prawej burcie (środek x, połowa szerokości, dół, góra).
/// Według dokumentacji lotniskowej A350-1000: środki 11,68 m i 54,28 m od nosa, otwory 2,90 m i 2,85 m.
pub const CARGO_X: [f32; 2] = [crate::model::a350::NOSE_X + 11.68, crate::model::a350::NOSE_X + 54.28];
pub const CARGO_HW: f32 = 1.44;
pub const CARGO_Y: (f32, f32) = (-3.06, -1.36);

fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
/// Płynne przejście 0 → 1 między chwilami a i b.
fn ramp(t: f32, a: f32, b: f32) -> f32 {
    sm((t - a) / (b - a))
}
/// Wartość „włączona” między a i b (z wejściem i wyjściem w czasie e).
fn span(t: f32, a: f32, b: f32, e: f32) -> f32 {
    ramp(t, a, a + e) * (1.0 - ramp(t, b - e, b))
}
fn lerp(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

/* ------------------------------------------------------------------ trasy */

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub u: f32,
    pub v: f32,
    pub psi: f32,
    s: f32,
    k: f32,
}

/// Trasa: próbki co ok. 1 m (położenie, kurs, droga, krzywizna).
pub struct Route(Vec<Sample>);

impl Route {
    /// Z punktów i promieni łuków w narożnikach.
    fn new(pts: &[[f32; 2]], radii: &[f32]) -> Self {
        let mut s: Vec<Sample> = Vec::new();
        let push = |s: &mut Vec<Sample>, u: f32, v: f32, psi: f32, k: f32| {
            let d = s.last().map(|p| p.s + (u - p.u).hypot(v - p.v)).unwrap_or(0.0);
            s.push(Sample { u, v, psi, s: d, k });
        };
        let dir = |a: [f32; 2], b: [f32; 2]| {
            let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-6);
            [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
        };
        let mut cur = pts[0];
        for i in 1..pts.len() {
            let b = pts[i];
            let d0 = dir(pts[i - 1], b);
            let psi0 = d0[1].atan2(d0[0]);
            let mut end = b;
            let mut arc = None;
            if let Some(&c) = pts.get(i + 1) {
                let d1 = dir(b, c);
                let turn = (d0[0] * d1[1] - d0[1] * d1[0]).atan2(d0[0] * d1[0] + d0[1] * d1[1]);
                let r = radii[i - 1];
                let tl = r * (turn.abs() / 2.0).tan();
                end = [b[0] - d0[0] * tl, b[1] - d0[1] * tl];
                let n = if turn > 0.0 { [-d0[1], d0[0]] } else { [d0[1], -d0[0]] };
                let cc = [end[0] + n[0] * r, end[1] + n[1] * r];
                arc = Some((cc, r, (end[1] - cc[1]).atan2(end[0] - cc[0]), turn));
            }
            let n = (end[0] - cur[0]).hypot(end[1] - cur[1]).round().max(1.0) as usize;
            for j in usize::from(!s.is_empty())..=n {
                let k = j as f32 / n as f32;
                push(&mut s, lerp(cur[0], end[0], k), lerp(cur[1], end[1], k), psi0, 0.0);
            }
            cur = end;
            if let Some((cc, r, a0, da)) = arc {
                let n = (da.abs() * r).round().max(2.0) as usize;
                for j in 1..=n {
                    let k = j as f32 / n as f32;
                    let an = a0 + da * k;
                    push(&mut s, cc[0] + an.cos() * r, cc[1] + an.sin() * r, psi0 + da * k, da.signum() / r);
                }
                cur = [s[s.len() - 1].u, s[s.len() - 1].v];
            }
        }
        Self(s)
    }
    pub fn len(&self) -> f32 {
        self.0[self.0.len() - 1].s
    }
    fn at(&self, s: f32) -> Sample {
        let v = &self.0;
        let i = v.partition_point(|p| p.s <= s);
        if i == 0 {
            return v[0];
        }
        if i >= v.len() {
            return v[v.len() - 1];
        }
        let (a, b) = (v[i - 1], v[i]);
        let k = (s - a.s) / (b.s - a.s).max(1e-6);
        let d = (b.psi - a.psi).sin().atan2((b.psi - a.psi).cos());
        Sample { u: lerp(a.u, b.u, k), v: lerp(a.v, b.v, k), psi: a.psi + d * k, s, k: lerp(a.k, b.k, k) }
    }
    fn find(&self, f: impl Fn(&Sample) -> bool) -> f32 {
        self.0.iter().find(|q| f(q)).map(|q| q.s).unwrap_or(self.len())
    }
}

/// Przejazd po trasie: prędkość ograniczona na łukach, rozpędzanie i hamowanie z ograniczonym przyspieszeniem.
pub struct Drive {
    s0: f32,
    ds: f32,
    v: Vec<f32>,
    t: Vec<f32>,
}

struct Lim {
    vmax: f32,
    v0: f32,
    v1: f32,
    acc: f32,
    dec: f32,
    lat: f32,
}

impl Drive {
    fn new(r: &Route, s0: f32, s1: f32, o: Lim, vlim: impl Fn(f32) -> f32) -> Self {
        let n = (s1 - s0).ceil().max(2.0) as usize;
        let ds = (s1 - s0) / n as f32;
        let mut v: Vec<f32> = (0..=n)
            .map(|i| {
                let s = s0 + i as f32 * ds;
                let k = r.at(s).k.abs();
                let lim = if k > 1e-4 { (o.lat / k).sqrt().min(o.vmax) } else { o.vmax };
                lim.min(vlim(s))
            })
            .collect();
        v[0] = v[0].min(o.v0);
        v[n] = v[n].min(o.v1);
        for i in 1..=n {
            v[i] = v[i].min((v[i - 1] * v[i - 1] + 2.0 * o.acc * ds).sqrt());
        }
        for i in (0..n).rev() {
            v[i] = v[i].min((v[i + 1] * v[i + 1] + 2.0 * o.dec * ds).sqrt());
        }
        let mut t = vec![0.0f32];
        for i in 1..=n {
            t.push(t[i - 1] + ds / ((v[i - 1] + v[i]) / 2.0).max(0.25));
        }
        Self { s0, ds, v, t }
    }
    pub fn total(&self) -> f32 {
        self.t[self.t.len() - 1]
    }
    fn pos(&self, t: f32) -> (usize, f32) {
        let n = self.t.len() - 1;
        let i = self.t.partition_point(|x| *x <= t.max(0.0)).clamp(1, n) - 1;
        (i, clamp01((t - self.t[i]) / (self.t[i + 1] - self.t[i]).max(1e-6)))
    }
    fn s(&self, t: f32) -> f32 {
        let (i, k) = self.pos(t);
        // ruch jednostajnie zmienny w odcinku próbki (bez szarpania przy ruszaniu i hamowaniu)
        let (a, b) = (self.v[i], self.v[i + 1]);
        let f = if a + b > 0.5 { (2.0 * a * k + (b - a) * k * k) / (a + b) } else { k };
        self.s0 + (i as f32 + f) * self.ds
    }
    fn v(&self, t: f32) -> f32 {
        let (i, k) = self.pos(t);
        lerp(self.v[i], self.v[i + 1], k)
    }
}

const S_TD: f32 = 150.0;
const START2: f32 = 8.0;
const START1: f32 = START2 + 26.0;
const WAIT: f32 = 7.0;
/// Rozbieg: przyspieszenie ok. 2 m/s², VR 150 kt (77 m/s), oderwanie ok. 3 s po rotacji.
const TO_A: f32 = 2.0;
const T_THR: f32 = 3.0;
const T_VR: f32 = T_THR + 77.0 / TO_A;
const T_LOF: f32 = T_VR + 3.2;
const V_TO: f32 = 88.0;
const FLY_T: f32 = 56.0;
const APP_V: f32 = 72.0;
const ROLL_T0: f32 = 7.0;
const FOB0: f32 = 9800.0;
const FOB1: f32 = 64200.0;
pub const PAX: f32 = 352.0;

/// Trasy i przejazdy całego cyklu (liczone raz).
pub struct Runs {
    r_in: Route,
    r_push: Route,
    r_taxi: Route,
    /// Dobieg i zjazd z pasa, kołowanie na stanowisko, wypychanie, kołowanie do linii oczekiwania, wjazd na pas.
    roll: Drive,
    run_in: Drive,
    push: Drive,
    hold: Drive,
    line: Drive,
    s_vac: f32,
    s_turn_in: f32,
    s_hold: f32,
    line_u: f32,
    in_t: f32,
    push_t: f32,
    disc: f32,
    hold_t: f32,
    line_t: f32,
    unload_t: f32,
    load_t: f32,
    app_u0: f32,
    t_flare: f32,
    t_td: f32,
}

impl Runs {
    fn build() -> Self {
        let r_in = Route::new(&[[300.0, 0.0], [EXIT_U, 0.0], [EXIT_U, TWY_V], [GATE.0, TWY_V], [GATE.0, GATE.1]], &[EXIT_R, 32.0, 34.0]);
        let r_push = Route::new(&[[GATE.0, GATE.1], [GATE.0, TWY_V], [GATE.0 + 60.0, TWY_V]], &[40.0]);
        let r_taxi = Route::new(&[[GATE.0 + 42.0, TWY_V], [A1_U, TWY_V], [A1_U, 0.0], [600.0, 0.0]], &[40.0, 36.0]);
        // cały samolot (ogon 37 m za środkiem) za linią oczekiwania
        let s_vac = r_in.find(|q| q.v < HOLD_V - 37.0);
        let s_turn_in = r_in.find(|q| q.v <= TWY_V + 0.5 && q.u < GATE.0 + 45.0);
        let s_push_end = r_push.find(|q| q.u > GATE.0 + 42.0);
        // nos zatrzymuje się 3 m przed linią oczekiwania
        let s_hold = r_taxi.find(|q| q.u < A1_U + 1.0 && q.v > HOLD_V - 40.0);
        let s_line = r_taxi.find(|q| q.v > -0.4 && q.u > A1_U + 50.0);
        let len = r_in.len();
        let roll = Drive::new(&r_in, S_TD, s_vac + 20.0, Lim { vmax: 70.0, v0: 69.0, v1: 9.0, acc: 0.3, dec: 1.7, lat: 1.6 }, |s| (69.0f32 * 69.0 - 2.0 * 1.75 * (s - S_TD)).max(0.0).sqrt().max(14.0));
        let run_in = Drive::new(&r_in, s_vac + 20.0, len, Lim { vmax: 9.0, v0: 9.0, v1: 0.0, acc: 0.5, dec: 0.5, lat: 0.9 }, |s| 0.5 + 0.05 * (len - s));
        let push = Drive::new(&r_push, 0.0, s_push_end, Lim { vmax: 1.6, v0: 0.0, v1: 0.0, acc: 0.15, dec: 0.2, lat: 0.25 }, |_| 99.0);
        let hold = Drive::new(&r_taxi, 0.0, s_hold, Lim { vmax: 10.0, v0: 0.0, v1: 0.0, acc: 0.5, dec: 0.6, lat: 0.8 }, |_| 99.0);
        let line = Drive::new(&r_taxi, s_hold, s_line, Lim { vmax: 6.0, v0: 0.0, v1: 0.0, acc: 0.4, dec: 0.5, lat: 0.8 }, |_| 99.0);
        let tan3 = 3f32.to_radians().tan();
        let app_u0 = 450.0 - 183.0 / tan3;
        let t_flare = (420.0 - 9.0 / tan3 - app_u0) / APP_V;
        let (in_t, push_t, hold_t) = (run_in.total(), push.total(), hold.total());
        Self {
            in_t,
            push_t,
            disc: push_t + 4.0,
            hold_t,
            line_t: hold_t + WAIT + line.total(),
            unload_t: cargo_end() + 6.0,
            load_t: cargo_end() + 4.0,
            line_u: r_taxi.at(s_line).u,
            app_u0,
            t_flare,
            // podejście trafia w punkt przyziemienia 450 m od progu
            t_td: t_flare + 6.0,
            r_in,
            r_push,
            r_taxi,
            roll,
            run_in,
            push,
            hold,
            line,
            s_vac,
            s_turn_in,
            s_hold,
        }
    }
}

pub fn runs() -> &'static Runs {
    static R: OnceLock<Runs> = OnceLock::new();
    R.get_or_init(Runs::build)
}

/* ------------------------------------------------------------------ stan */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Door,
    Fuel,
    Eng,
    Wheel,
    Cruise,
    Apu,
}

#[derive(Clone, Copy, Debug)]
pub struct Lights {
    pub nav: bool,
    pub beacon: bool,
    pub strobe: bool,
    pub land: bool,
    pub taxi: bool,
}

/// Stan całego cyklu w jednej chwili.
#[derive(Clone, Copy, Debug)]
pub struct St {
    /// Samolot na lotnisku: położenie, kurs (rad), wysokość (m), pochylenie (°).
    pub u: f32,
    pub v: f32,
    pub psi: f32,
    pub h: f32,
    pub pitch: f32,
    pub steer: f32,
    pub gear_up: f32,
    pub n1: f32,
    pub rev: f32,
    pub flaps: f32,
    pub spoiler: f32,
    /// Lotki, ster wysokości, ster kierunku (−1…1).
    pub surf: [f32; 3],
    pub lights: Lights,
    /// Drzwi 1L–4L, 1R–4R: otwarcie 0–1; czy zjeżdżalnie są uzbrojone.
    pub doors: [f32; 8],
    pub armed: bool,
    /// Rękawy 1L i 2L: 0 – przy terminalu, 1 – przy drzwiach.
    pub bridge: [f32; 2],
    pub chocks: f32,
    pub cones: f32,
    pub gpu: f32,
    /// Czas pracy przy ładowniach (None – nie ma podnośników) i czy to rozładunek.
    pub cargo: Option<f32>,
    pub unload: bool,
    pub catering: [f32; 2],
    pub lav: f32,
    pub water: f32,
    pub fuel: f32,
    pub hose: bool,
    pub fob: f32,
    /// Pilot na obchodzie: czas obchodu.
    pub walk: Option<f32>,
    pub tug: f32,
    pub towbar: bool,
    pub pax: f32,
    /// Ruch w drzwiach przy rękawach: 1 – wysiadają, −1 – wsiadają, 0 – nikt.
    pub flow: f32,
    pub apu: bool,
    /// Ludzie na płycie: w kamizelce pomarańczowej i żółtej (układ stanowiska albo samolotu).
    pub crew: [Option<[f32; 2]>; 2],
    /// Minuty od przylotu na stanowisko.
    pub clock: f32,
    pub page: Page,
    pub flight: bool,
    /// Wysoko – lotniska już nie widać.
    pub high: bool,
    pub ias: f32,
    pub vs: f32,
    pub alt: f32,
}

const L_STAND: Lights = Lights { nav: true, beacon: false, strobe: false, land: false, taxi: false };

impl St {
    /// Samolot stojący przy terminalu – baza odcinków obsługi.
    pub fn parked() -> Self {
        Self {
            u: GATE.0,
            v: GATE.1,
            psi: GATE_PSI,
            h: 0.0,
            pitch: 0.0,
            steer: 0.0,
            gear_up: 0.0,
            n1: 0.0,
            rev: 0.0,
            flaps: 0.0,
            spoiler: 0.0,
            surf: [0.0; 3],
            lights: L_STAND,
            doors: [0.0; 8],
            armed: false,
            bridge: [0.0; 2],
            chocks: 1.0,
            cones: 1.0,
            gpu: 1.0,
            cargo: None,
            unload: false,
            catering: [0.0; 2],
            lav: 0.0,
            water: 0.0,
            fuel: 0.0,
            hose: false,
            fob: FOB0,
            walk: None,
            tug: 0.0,
            towbar: false,
            pax: 0.0,
            flow: 0.0,
            apu: false,
            crew: [None; 2],
            clock: 0.0,
            page: Page::Door,
            flight: false,
            high: false,
            ias: 0.0,
            vs: 0.0,
            alt: 0.0,
        }
    }
    /// Samolot z dosuniętymi rękawami i otwartymi drzwiami 1L i 2L.
    fn turn() -> Self {
        let mut s = Self::parked();
        s.bridge = [1.0; 2];
        s.doors[0] = 1.0;
        s.doors[1] = 1.0;
        s
    }
    /// Pełna obsługa naraz – strona główna modułu z podpisami pojazdów.
    pub fn showcase() -> Self {
        let mut s = Self::turn();
        s.catering = [1.0; 2];
        s.doors[4] = 1.0;
        s.doors[7] = 1.0;
        s.lav = 1.0;
        s.water = 1.0;
        s.fuel = 1.0;
        s.hose = true;
        s.cargo = Some(CARGO_T0 + CARGO_CT * 2.5);
        s.tug = 1.0;
        s.towbar = true;
        s.walk = Some(walk_t(2));
        s.crew = [Some([NOSE - 3.0, 3.2]), Some([NOSE + 2.5, -3.4])];
        s
    }
    /// Ustawienie na trasie (do przodu albo tyłem – wypychanie); skręt koła z krzywizny toru.
    fn on_route(&mut self, r: &Route, s: f32, back: bool) {
        let q = r.at(s);
        self.u = q.u;
        self.v = q.v;
        self.psi = q.psi + if back { PI } else { 0.0 };
        self.steer = (32.0 * q.k).atan() * if back { -1.0 } else { 1.0 };
    }
    /// Czy widać lotnisko.
    pub fn airport(&self) -> bool {
        !self.high
    }
}

/* ------------------------------------------------------------------ odcinki */

pub const N_SEG: usize = 15;
pub const TITLES: [&str; N_SEG] = [
    "Wjazd na stanowisko",
    "Silniki, kliny i zasilanie",
    "Rękawy i wysiadanie",
    "Rozładunek ładowni",
    "Catering, woda i toalety",
    "Tankowanie",
    "Obchód samolotu",
    "Załadunek i wsiadanie",
    "Gotowość do odlotu",
    "Wypychanie i rozruch silników",
    "Kołowanie do pasa",
    "Start",
    "Wznoszenie, przelot i zniżanie",
    "Podejście i lądowanie",
    "Dobieg i zjazd z pasa",
];
/// Lista etapów do wyboru w panelu.
pub const SEG_OPTS: &[(&str, f32)] = &[
    ("1. Wjazd na stanowisko", 0.0),
    ("2. Silniki, kliny i zasilanie", 1.0),
    ("3. Rękawy i wysiadanie", 2.0),
    ("4. Rozładunek ładowni", 3.0),
    ("5. Catering, woda i toalety", 4.0),
    ("6. Tankowanie", 5.0),
    ("7. Obchód samolotu", 6.0),
    ("8. Załadunek i wsiadanie", 7.0),
    ("9. Gotowość do odlotu", 8.0),
    ("10. Wypychanie i rozruch silników", 9.0),
    ("11. Kołowanie do pasa", 10.0),
    ("12. Start", 11.0),
    ("13. Wznoszenie, przelot i zniżanie", 12.0),
    ("14. Podejście i lądowanie", 13.0),
    ("15. Dobieg i zjazd z pasa", 14.0),
];

fn dur(i: usize) -> f32 {
    let c = runs();
    match i {
        0 => c.in_t + 4.0,
        1 => 38.0,
        2 => 44.0,
        3 => c.unload_t,
        4 => 50.0,
        5 => 46.0,
        6 => walk_t(WALK.len() - 1) + 2.0,
        7 => c.load_t,
        8 => 44.0,
        9 => c.disc + 22.0,
        10 => c.line_t + 3.0,
        11 => T_LOF + 18.0,
        12 => FLY_T,
        13 => c.t_td + ROLL_T0,
        _ => c.roll.total() - ROLL_T0,
    }
}

/// Wysokość lotu w przyspieszeniu: wznoszenie, przelot, zniżanie (ft).
fn fly_alt(t: f32) -> f32 {
    if t < 14.0 {
        lerp(1500.0, 37000.0, sm(t / 14.0))
    } else if t < 34.0 {
        37000.0
    } else {
        lerp(37000.0, 2200.0, sm((t - 34.0) / 18.0))
    }
}

/// Droga i prędkość rozbiegu (potem lot ze stałą prędkością).
fn takeoff(t: f32) -> (f32, f32) {
    let a = (t - T_THR).max(0.0);
    let tm = V_TO / TO_A;
    if a < tm { (0.5 * TO_A * a * a, TO_A * a) } else { (0.5 * TO_A * tm * tm + V_TO * (a - tm), V_TO) }
}

/// Stan w chwili `t` odcinka `i`.
pub fn state(i: usize, t: f32) -> St {
    let c = runs();
    let d = dur(i);
    let t = t.clamp(0.0, d);
    let mut s;
    match i {
        0 => {
            s = St::parked();
            let p = c.run_in.s(t);
            s.on_route(&c.r_in, p, false);
            let v = if t >= c.in_t { 0.0 } else { c.run_in.v(t) };
            s.n1 = 21.0 + if v < 1.5 { 0.0 } else { 1.5 };
            // przy skręcie w stronę stanowiska gaśnie światło kołowania – nie oślepia obsługi
            s.lights = Lights { beacon: true, taxi: p < c.s_turn_in + 30.0, ..L_STAND };
            s.chocks = 0.0;
            s.cones = 0.0;
            s.gpu = 0.0;
            s.page = Page::Wheel;
            s.ias = v * 1.944;
            s.armed = true;
            s.pax = PAX;
            s.clock = -4.0 + 4.0 * t / d;
            s.fob = FOB0;
            if t > c.in_t * 0.7 {
                s.crew[0] = Some([-42.5, -9.0]);
            }
        }
        1 => {
            s = St::parked();
            s.n1 = 21.0 * (1.0 - ramp(t, 3.0, 11.0));
            s.lights.beacon = t < 9.0;
            s.chocks = ramp(t, 12.0, 17.0);
            s.cones = ramp(t, 19.0, 23.0);
            s.gpu = ramp(t, 24.0, 31.0);
            s.armed = true;
            s.pax = PAX;
            s.clock = 3.0 * t / d;
            let (a, b) = (ramp(t, 9.0, 12.0), ramp(t, 13.0, 16.0));
            s.crew = [Some([lerp(-44.0, NOSE - 2.0, a), lerp(-12.0, -1.8, a)]), Some([lerp(-30.0, MLG.0 - 3.0, b), lerp(-26.0, -MLG.1 - 2.0, b)])];
        }
        2 => {
            s = St::parked();
            s.armed = t < 2.0;
            s.bridge = [ramp(t, 5.0, 13.0), ramp(t, 12.0, 20.0)];
            s.doors[0] = ramp(t, 22.0, 26.0);
            s.doors[1] = ramp(t, 23.0, 27.0);
            s.pax = PAX * (1.0 - ramp(t, 26.0, 40.0));
            s.flow = if t > 27.0 && t < 40.0 { 1.0 } else { 0.0 };
            s.clock = 3.0 + 19.0 * t / d;
            s.crew[0] = Some([NOSE - 2.0, -1.8]);
        }
        3 => {
            s = St::turn();
            s.cargo = Some((t - 1.0).max(0.0));
            s.unload = true;
            s.clock = 6.0 + 24.0 * t / d;
        }
        4 => {
            s = St::turn();
            s.catering = [span(t, 3.0, 48.0, 9.0), span(t, 5.0, 47.0, 9.0)];
            let o = span(t, 14.0, 38.0, 3.0);
            s.doors[4] = o;
            s.doors[7] = o;
            s.lav = span(t, 20.0, 40.0, 5.0);
            s.water = span(t, 26.0, 46.0, 5.0);
            s.clock = 22.0 + 23.0 * t / d;
            s.crew = [Some([24.6, -2.4]), Some([-23.6, -2.4])];
        }
        5 => {
            s = St::turn();
            s.fuel = span(t, 3.0, 46.0, 8.0);
            s.hose = t > 13.0 && t < 38.0;
            s.fob = lerp(FOB0, FOB1, ramp(t, 17.0, 37.0));
            s.page = Page::Fuel;
            s.clock = 25.0 + 25.0 * t / d;
            s.crew[1] = Some([-4.5, -14.8]);
        }
        6 => {
            s = St::turn();
            s.fob = FOB1;
            s.walk = Some(t);
            s.clock = 40.0 + 10.0 * t / d;
        }
        7 => {
            s = St::turn();
            s.fob = FOB1;
            s.cargo = Some(t);
            s.pax = PAX * ramp(t, 10.0, c.load_t - 8.0);
            s.flow = if t > 10.0 && t < c.load_t - 8.0 { -1.0 } else { 0.0 };
            s.clock = 45.0 + 35.0 * t / d;
        }
        8 => {
            s = St::turn();
            s.fob = FOB1;
            s.pax = PAX;
            s.apu = t > 1.0;
            s.gpu = 1.0 - ramp(t, 5.0, 11.0);
            let k = 1.0 - ramp(t, 10.0, 13.0);
            s.doors[0] = k;
            s.doors[1] = k;
            s.bridge = [1.0 - ramp(t, 13.0, 20.0), 1.0 - ramp(t, 12.0, 19.0)];
            s.armed = t > 22.0;
            s.tug = ramp(t, 23.0, 30.0);
            s.towbar = t > 29.5;
            s.chocks = 1.0 - ramp(t, 32.0, 34.0);
            s.cones = 1.0 - ramp(t, 33.0, 37.0);
            s.lights.beacon = t > 38.0;
            s.page = Page::Apu;
            s.clock = 80.0 + 8.0 * t / d;
            s.crew[0] = Some([NOSE - 4.0, -4.5]);
        }
        9 => {
            s = St::parked();
            s.fob = FOB1;
            s.pax = PAX;
            s.apu = true;
            s.chocks = 0.0;
            s.cones = 0.0;
            s.gpu = 0.0;
            s.armed = true;
            s.on_route(&c.r_push, c.push.s(t), true);
            s.n1 = 21.0 * ramp(t, START2 + 6.0, START2 + 20.0);
            s.tug = 1.0 - ramp(t, c.disc + 4.0, c.disc + 14.0);
            s.towbar = t < c.push_t + 2.0;
            s.lights.beacon = true;
            s.page = Page::Eng;
            s.clock = 88.0 + 8.0 * t / d;
            s.crew[0] = Some([NOSE - 4.0, -lerp(4.5, 24.0, ramp(t, c.disc + 2.0, c.disc + 14.0))]);
        }
        10 => {
            s = state(9, 1e9);
            s.crew = [None; 2];
            s.tug = 0.0;
            let t1 = c.hold_t + WAIT;
            let (p, v) = if t < c.hold_t { (c.hold.s(t), c.hold.v(t)) } else if t < t1 { (c.s_hold, 0.0) } else { (c.line.s(t - t1), c.line.v(t - t1)) };
            s.on_route(&c.r_taxi, p, false);
            s.apu = t < 8.0;
            s.n1 = 21.0 + if v > 0.2 && v < 4.0 { 3.0 } else { 0.0 };
            s.flaps = 0.3 * ramp(t, 6.0, 12.0);
            // sprawdzenie sterów: lotki w obie strony, ster wysokości, ster kierunku
            s.surf = [span(t, 16.0, 19.0, 1.0) - span(t, 19.0, 22.0, 1.0), span(t, 25.0, 28.0, 1.0) - span(t, 22.0, 25.0, 1.0), span(t, 28.0, 31.0, 1.0) - span(t, 31.0, 34.0, 1.0)];
            let lined = t > t1 - 1.0;
            s.lights = Lights { beacon: true, taxi: true, strobe: lined, land: lined, ..L_STAND };
            s.page = Page::Wheel;
            s.ias = v * 1.944;
            s.clock = 96.0 + 10.0 * t / d;
        }
        11 => {
            s = state(10, 1e9);
            let (dist, v) = takeoff(t);
            s.u = c.line_u + dist;
            s.v = 0.0;
            s.psi = 0.0;
            s.steer = 0.0;
            let ta = (t - T_LOF).max(0.0);
            // przy rotacji nos idzie w górę ok. 2,2° na sekundę, po oderwaniu do 15°
            s.pitch = ((t - T_VR).max(0.0) * 2.2).min(15.0);
            s.h = if ta < 10.9 { 0.48 * ta * ta } else { 0.48 * 10.9 * 10.9 + 10.46 * (ta - 10.9) };
            s.gear_up = ramp(t, T_LOF + 3.5, T_LOF + 12.0);
            s.n1 = 21.0 + 67.0 * ramp(t, 0.5, T_THR + 3.0);
            s.lights.taxi = t < T_LOF + 4.0;
            s.page = Page::Eng;
            s.flight = ta > 0.0;
            s.surf[1] = 0.6 * span(t, T_VR - 0.3, T_VR + 5.0, 1.0);
            s.ias = v * 1.944;
            s.vs = (0.96 * ta).min(10.46) * 196.85;
            s.alt = s.h * 3.281;
            s.clock = 106.0 + 2.0 * t / d;
        }
        12 => {
            s = state(11, 1e9);
            s.high = true;
            s.h = 600.0;
            s.gear_up = 1.0 - ramp(t, 46.0, 54.0);
            s.flaps = if t < 30.0 { 0.3 * (1.0 - ramp(t, 1.0, 6.0)) } else { ramp(t, 44.0, 54.0) };
            let p = |a: f32, b: f32, t0: f32| lerp(a, b, ramp(t, t0, t0 + 3.0));
            s.pitch = if t < 14.0 { p(15.0, 7.0, 0.0) } else if t < 34.0 { p(7.0, 2.4, 14.0) } else if t < 46.0 { p(2.4, 0.5, 34.0) } else { p(0.5, 2.5, 46.0) };
            s.n1 = if t < 14.0 { 84.0 } else if t < 34.0 { 82.0 } else if t < 46.0 { p(82.0, 30.0, 34.0) } else { p(30.0, 48.0, 46.0) };
            s.alt = fly_alt(t);
            s.vs = if t < 14.0 { 2200.0 } else if t < 34.0 { 0.0 } else { -1900.0 };
            s.ias = if t < 14.0 { lerp(180.0, 290.0, ramp(t, 0.0, 8.0)) } else if t < 34.0 { 270.0 } else if t < 44.0 { 290.0 } else { lerp(290.0, 140.0, ramp(t, 44.0, 54.0)) };
            let low = s.alt < 10000.0;
            s.lights = Lights { beacon: true, strobe: true, land: low, ..L_STAND };
            s.page = Page::Cruise;
            s.fob = lerp(FOB1, FOB0, ramp(t, 0.0, FLY_T));
            s.clock = 108.0 + 420.0 * t / FLY_T;
        }
        13 => {
            s = state(12, 1e9);
            s.high = false;
            s.flight = t < c.t_td;
            s.gear_up = 0.0;
            s.flaps = 1.0;
            let f = t - c.t_flare;
            let u_td = 450.0;
            let u_fl = c.app_u0 + APP_V * c.t_flare;
            s.u = if f < 0.0 {
                c.app_u0 + APP_V * t
            } else if t < c.t_td {
                // wyrównanie: prędkość spada, przyziemienie w punkcie 450 m
                let k = f / 6.0;
                let v0 = APP_V * 6.0;
                let v1 = 69.0 * 6.0;
                let dd = u_td - u_fl;
                u_fl + v0 * k + (3.0 * dd - 2.0 * v0 - v1) * k * k + (v0 + v1 - 2.0 * dd) * k * k * k
            } else {
                450.0 + c.roll.s(t - c.t_td) - S_TD
            };
            s.v = 0.0;
            s.psi = 0.0;
            s.h = if f < 0.0 { (420.0 - s.u).max(0.0) * 3f32.to_radians().tan() } else if t < c.t_td { flare(f / 6.0) } else { 0.0 };
            s.pitch = if f < 0.0 { 2.5 } else if t < c.t_td { lerp(2.5, 5.5, ramp(f, 0.0, 5.0)) } else { (5.5 - (t - c.t_td - 1.0).max(0.0) * 1.3).max(0.0) };
            let g = t - c.t_td;
            s.n1 = if g > 1.0 { 21.0 + 49.0 * ramp(g, 1.0, 3.0) } else { lerp(48.0, 21.0, ramp(f, 1.0, 5.0)) };
            s.rev = ramp(g, 0.6, 2.2);
            s.spoiler = ramp(g, 0.2, 1.2);
            s.lights = Lights { beacon: true, strobe: true, land: true, taxi: true, ..L_STAND };
            s.page = Page::Wheel;
            s.ias = if g > 0.0 { c.roll.v(g) } else if f > 0.0 { lerp(APP_V, 69.0, f / 6.0) } else { APP_V } * 1.944;
            s.vs = if f < 0.0 { -720.0 } else if g < 0.0 { -180.0 } else { 0.0 };
            s.alt = s.h * 3.281;
            s.clock = 528.0 + 3.0 * t / d;
        }
        _ => {
            s = state(13, 1e9);
            let tt = t + ROLL_T0;
            let end = c.roll.total() - ROLL_T0;
            let p = c.roll.s(tt);
            s.on_route(&c.r_in, p, false);
            s.h = 0.0;
            s.pitch = 0.0;
            s.flight = false;
            s.rev = 1.0 - ramp(t, 8.0, 11.0);
            s.n1 = lerp(70.0, 21.0, ramp(t, 8.0, 11.0));
            let vac = p > c.s_vac - 40.0;
            s.spoiler = 1.0 - ramp(t, end - 10.0, end - 7.0);
            s.flaps = 1.0 - ramp(t, end - 9.0, end - 2.0);
            s.lights = Lights { beacon: true, strobe: !vac, land: !vac, taxi: true, ..L_STAND };
            s.ias = c.roll.v(tt) * 1.944;
            s.vs = 0.0;
            s.alt = 0.0;
            s.clock = 531.0 + t / 30.0;
        }
    }
    s
}

/// Wysokość kół nad pasem w czasie wyrównania (9 m → 0): początkowe opadanie jak na ścieżce, na końcu łagodne.
fn flare(k: f32) -> f32 {
    let v0 = -APP_V * 3f32.to_radians().tan() * 6.0;
    let v1 = -0.5 * 6.0;
    (9.0 + v0 * k + (-27.0 - 2.0 * v0 - v1) * k * k + (v0 + v1 + 18.0) * k * k * k).max(0.0)
}

/* ------------------------------------------------------------------ zdarzenia i dymki */

/// Miejsce dymka (tam, gdzie dzieje się opisywana rzecz).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum An {
    Cockpit,
    Beacon,
    Nose,
    Lead,
    Board,
    Cones,
    Gpu,
    Mlg,
    Door1L,
    Door2L,
    CargoF,
    CargoA,
    Cat1R,
    Cat4R,
    Lav,
    Water,
    Fuel,
    Walker,
    Apu,
    Tug,
    EngL,
    EngR,
    Flaps,
    Wing,
    Plane,
    /// Zza samolotu – widać pas przed nim.
    Behind,
}

/// Próg drzwi pasażerskich `i` (0–3) na burcie `side`.
pub fn sill(i: usize, side: f32) -> Vec3 {
    a350::slide_sill(PAX_DOORS[i], side)
}

/// Punkt dymka, kierunek i odległość kamery (układ samolotu); trzecia wartość: punkt leży na stanowisku.
fn anchor(a: An, st: &St) -> (Vec3, bool, Vec3, f32) {
    let v = Vec3::new;
    let e = a350::engine_origin();
    let up = |i: usize, side: f32| sill(i, side) + v(0.0, 2.3, side * 0.3);
    match a {
        An::Cockpit => (v(-35.2 + a350::FWD, 2.2, 1.2), false, v(-1.0, 0.4, 0.55), 24.0),
        An::Beacon => (v(-6.0, 3.6, 0.0), false, v(0.35, 0.75, 0.6), 55.0),
        An::Nose => (v(NOSE - 1.5, G + 2.4, 0.0), false, v(-0.75, 0.25, 0.6), 17.0),
        An::Lead => (v(NOSE - 9.0, G + 0.8, 0.0), false, v(-0.2, 0.75, 0.65), 42.0),
        An::Board => (v(-47.6, G + 12.4, 0.0), true, v(1.0, 0.25, 0.45), 38.0),
        An::Cones => (v(e.x - 3.2, G + 1.4, -e.z), true, v(-0.45, 0.7, -0.6), 42.0),
        An::Gpu => (v(-33.5, G + 2.4, -4.6), true, v(-0.6, 0.45, -0.75), 16.0),
        An::Mlg => (v(MLG.0, G + 2.6, -MLG.1 - 1.0), false, v(0.35, 0.16, -1.0), 22.0),
        An::Door1L => (up(0, 1.0), true, v(0.3, 0.45, 1.0), 27.0),
        An::Door2L => (up(1, 1.0), true, v(0.45, 0.4, 1.0), 27.0),
        An::CargoF => (v(CARGO_X[0], -1.2, -4.2), true, v(0.25, 0.35, -1.0), 28.0),
        An::CargoA => (v(CARGO_X[1], -1.4, -4.2), true, v(0.35, 0.35, -1.0), 28.0),
        An::Cat1R => (up(0, -1.0), true, v(0.3, 0.25, -1.0), 28.0),
        An::Cat4R => (up(3, -1.0), true, v(0.45, 0.25, -1.0), 28.0),
        An::Lav => (v(LAV.x, G + 2.6, LAV.z), true, v(1.0, 0.25, -0.8), 19.0),
        An::Water => (v(WATER.x, G + 2.6, WATER.z), true, v(0.45, 0.25, 1.0), 18.0),
        An::Fuel => (a350::refuel_coupler() + v(0.0, 0.6, 0.0), true, v(-0.75, 0.22, -0.8), 22.0),
        An::Walker => {
            let p = walk_pos(st.walk.unwrap_or(0.0)).0;
            let l = (p[0] * 0.4).hypot(p[1]).max(1.0);
            (v(p[0], G + 2.4, p[1]), true, v(p[0] * 0.4 / l, 0.45, p[1] / l), 16.0)
        }
        An::Apu => (v(34.6, 1.4, 0.0), false, v(0.85, 0.35, 0.55), 24.0),
        An::Tug => (v(NOSE - 9.0, G + 3.0, 0.0), false, v(-0.8, 0.45, -0.55), 30.0),
        An::EngL => (e + v(-1.0, 2.0, 0.0), false, v(-0.75, 0.25, 0.75), 19.0),
        An::EngR => (v(e.x - 1.0, e.y + 2.0, -e.z), false, v(-0.75, 0.25, -0.75), 19.0),
        An::Flaps => (v(9.0, 0.4, 14.0), false, v(0.75, 0.55, 0.55), 24.0),
        An::Wing => (v(6.0, 0.6, 24.0), false, v(0.3, 0.65, 0.9), 40.0),
        An::Behind => (v(-4.0, 6.5, 0.0), false, v(1.0, 0.2, 0.16), 105.0),
        An::Plane => (v(-14.0, 5.0, 0.0), false, v(0.6, 0.3, 0.8), 95.0),
    }
}

/// Wozy serwisowe: toalety z tyłu z prawej, woda z tyłu z lewej (miejsce postoju) i złącza w spodzie kadłuba.
pub const LAV: Vec3 = Vec3::new(26.8, G, -4.6);
pub const WATER: Vec3 = Vec3::new(crate::model::cabin::WATER_X + 1.0, G, 4.6);
pub fn belly_port(x: f32) -> Vec3 {
    let (yc, h, w) = a350::fus_sec(x);
    Vec3::new(x, yc - h * (1.0 - (0.6 / w).powf(2.2)).powf(1.0 / 2.2), -0.6)
}

/// Lotnisko (x = −u, y od płyty, z = v) → układ samolotu.
pub fn airport_mat(st: &St) -> Mat4 {
    Mat4::from_rotation_y(-st.psi) * Mat4::from_translation(Vec3::new(st.u, -st.h, -st.v))
}

/// Układ stanowiska (samolot zaparkowany) → układ samolotu w bieżącym położeniu.
pub fn gate_mat(st: &St) -> Mat4 {
    airport_mat(st) * Mat4::from_translation(Vec3::new(-GATE.0, 0.0, GATE.1)) * Mat4::from_rotation_y(GATE_PSI)
}

/// Pochylenie wokół kół głównych (rotacja, wyrównanie) – układ samolotu przed pochyleniem → scena.
pub const PIVOT: Vec3 = Vec3::new(MLG.0, G, 0.0);

fn pitch_mat(st: &St) -> Mat4 {
    Mat4::from_translation(PIVOT) * Mat4::from_rotation_z(-st.pitch.to_radians()) * Mat4::from_translation(-PIVOT)
}

pub fn anchor_pos(a: An, st: &St) -> Vec3 {
    let (p, gate, ..) = anchor(a, st);
    if gate { gate_mat(st).transform_point3(p) } else { pitch_mat(st).transform_point3(p) }
}

/// Ujęcie na zdarzenie: oko i cel; przy stanowisku kamera zostaje przed fasadą terminalu i nad płytą.
pub fn anchor_view(a: An, st: &St) -> (Vec3, Vec3) {
    let t = anchor_pos(a, st);
    let (_, _, mut dir, d) = anchor(a, st);
    let mut d = d;
    // w powietrzu podwozie widać od spodu
    if a == An::Mlg && st.h > 0.0 {
        dir = Vec3::new(0.5, -0.3, -1.0);
        d = 40.0;
    }
    let parked = st.h == 0.0 && (st.u - GATE.0).hypot(st.v - GATE.1) < 80.0;
    // przy terminalu po lewej stronie nosa stoją rotundy rękawów – patrzymy z prawej
    if parked && a == An::Nose {
        dir = Vec3::new(-0.5, 0.3, -0.8);
    }
    let mut eye = t + dir.normalize() * d;
    eye.y = eye.y.max(G + 1.5 - st.h);
    if parked {
        eye.x = eye.x.max(-43.0);
    }
    (eye, t)
}

pub struct Seg {
    pub t0: f32,
    pub dur: f32,
    pub events: Vec<(f32, An, String)>,
}

/// Odcinki na wspólnej osi czasu.
pub fn segs() -> &'static [Seg] {
    static S: OnceLock<Vec<Seg>> = OnceLock::new();
    S.get_or_init(|| {
        let mut t0 = 0.0;
        (0..N_SEG)
            .map(|i| {
                let mut ev = events(i, runs());
                ev.sort_by(|a, b| a.0.total_cmp(&b.0));
                let s = Seg { t0, dur: dur(i), events: ev };
                t0 += s.dur;
                s
            })
            .collect()
    })
}

pub fn total() -> f32 {
    let s = segs();
    s[N_SEG - 1].t0 + s[N_SEG - 1].dur
}

/// Odcinek, czas w nim i numer zdarzenia w chwili `t` całego cyklu (cykl się zapętla).
pub fn at(t: f32) -> (usize, f32, usize) {
    let t = t.rem_euclid(total());
    let s = segs();
    let i = s.partition_point(|x| x.t0 <= t).max(1) - 1;
    let tt = (t - s[i].t0).min(s[i].dur);
    let k = s[i].events.partition_point(|e| e.0 <= tt).max(1) - 1;
    (i, tt, k)
}

/// Biel chmur przy przejściu między lotniskiem a lotem na wysokości (0–1).
pub fn cloud(i: usize, t: f32) -> f32 {
    let d = segs()[i].dur;
    match i {
        11 => ramp(t, d - 1.2, d),
        12 => (1.0 - ramp(t, 0.0, 1.4)).max(ramp(t, d - 1.2, d)),
        13 => 1.0 - ramp(t, 0.0, 1.4),
        _ => 0.0,
    }
}

/* ------------------------------------------------------------------ obchód */

/// Trasa obchodu (układ stanowiska): od nosa wzdłuż lewej burty, ogon, prawa burta i z powrotem.
const WALK: [(f32, f32, &str); 10] = [
    (NOSE - 7.0, 0.0, "nos: osłona radaru, czujniki ciśnienia (rurki Pitota) i czujniki kąta natarcia – czyste, nieuszkodzone"),
    (NOSE - 0.5, 2.2, "podwozie przednie: opony, ugięcie amortyzatora, brak wycieków płynu"),
    (-13.6, 11.1, "silnik 1: łopaty wentylatora bez wgnieceń (np. po ptakach), wlot czysty, brak wycieków oleju"),
    (4.0, 26.0, "lewe skrzydło: końcówka, światła, klapy i lotki – bez uszkodzeń"),
    (MLG.0 + 3.0, MLG.1 + 2.5, "podwozie główne: zużycie opon, hamulce (wskaźniki zużycia), brak wycieków"),
    (33.0, 4.0, "ogon: stery, APU, światła ogona"),
    (MLG.0 + 3.0, -MLG.1 - 2.5, "prawe podwozie główne"),
    (4.0, -26.0, "prawe skrzydło"),
    (-13.6, -11.1, "silnik 2"),
    (NOSE - 7.0, 0.0, "koniec obchodu – wszystko w porządku"),
];

/// Chwila dojścia do punktu `i` (4,5 m/s w czasie animacji, przy każdym punkcie 2,5 s postoju).
fn walk_t(i: usize) -> f32 {
    (1..=i).map(|k| (WALK[k].0 - WALK[k - 1].0).hypot(WALK[k].1 - WALK[k - 1].1) / 4.5 + 2.5).sum()
}

/// Położenie pilota, kierunek i czy idzie.
pub fn walk_pos(t: f32) -> ([f32; 2], f32, bool) {
    for i in 0..WALK.len() - 1 {
        let (a, b) = (WALK[i], WALK[i + 1]);
        let t0 = walk_t(i) + 2.5;
        let t1 = walk_t(i + 1);
        let yaw = (-(b.1 - a.1)).atan2(b.0 - a.0);
        if t < t1 {
            let k = clamp01((t - t0) / (t1 - t0));
            return ([lerp(a.0, b.0, k), lerp(a.1, b.1, k)], yaw, t > t0);
        }
    }
    let l = WALK[WALK.len() - 1];
    ([l.0, l.1], 0.0, false)
}

/* ------------------------------------------------------------------ ładownie */

/// Czas załadunku: otwarcie drzwi, kontener co CARGO_CT, dodatkowy czas na zmianę pociągu wózków.
pub const CARGO_T0: f32 = 3.2;
pub const CARGO_CT: f32 = 2.8;
pub const TRAIN_N: usize = 4;
const TRAIN_GAP: f32 = 4.5;
/// Wysokości: podłoga ładowni (próg), pokład wózka; podnośnik: platforma i rząd wózków (z).
pub const SILL_Y: f32 = -3.01;
pub const DOLLY_Y: f32 = G + 0.62;
pub const LZ: f32 = -6.9;
const ZD: f32 = -9.5;
pub const DOLLY_P: f32 = 2.5;
pub const TUG_D: f32 = 2.85;

fn can_start(j: usize) -> f32 {
    CARGO_T0 + j as f32 * CARGO_CT + (j / TRAIN_N) as f32 * TRAIN_GAP
}
pub fn cargo_end() -> f32 {
    can_start(N_CAN[0] - 1).max(can_start(N_CAN[1] - 1)) + CARGO_CT + 0.6
}
/// Otwarcie drzwi ładowni 0–1.
pub fn cargo_door(t: f32) -> f32 {
    sm(t / 2.6) * (1.0 - sm((t - cargo_end()) / 2.6))
}
/// Wysokość mostu podnośnika: do progu dopiero przy otwartych drzwiach.
pub fn bridge_y(t: f32) -> f32 {
    let lo = SILL_Y - 1.5;
    lo + (SILL_Y - lo) * sm((t - 2.7) / 1.4) * (1.0 - sm((t - (cargo_end() - 1.5)) / 1.4))
}
/// Wysokość tylnej platformy (podnosi kontener i wraca na dół).
pub fn lift_y(h: usize, t: f32, unload: bool) -> f32 {
    for j in 0..N_CAN[h] {
        let u0 = (t - can_start(j)) / CARGO_CT;
        if !(0.0..1.0).contains(&u0) {
            continue;
        }
        let u = if unload { 1.0 - u0 } else { u0 };
        let k = if u < 0.2 { 0.0 } else if u < 0.45 { sm((u - 0.2) / 0.25) } else if u < 0.62 { 1.0 } else if u < 0.88 { 1.0 - sm((u - 0.62) / 0.26) } else { 0.0 };
        return lerp(DOLLY_Y, SILL_Y, k);
    }
    DOLLY_Y
}

/// Trasa pociągu wózków: dojazd z boku, łuk i prosta wzdłuż kadłuba (przednia ku nosowi, tylna ku ogonowi).
pub struct Train {
    pts: Vec<[f32; 2]>,
    len: Vec<f32>,
    sx: f32,
    pub yaw0: f32,
}

pub fn train(h: usize) -> &'static Train {
    static T: OnceLock<[Train; 2]> = OnceLock::new();
    &T.get_or_init(|| {
        [0usize, 1].map(|h| {
            let xd = CARGO_X[h];
            let dir = if h == 0 { -1.0f32 } else { 1.0 };
            let r = if h == 0 { 4.0f32 } else { 3.0 };
            let xc = xd - dir * (r + if h == 0 { 1.5 } else { 0.3 });
            let mut pts = Vec::new();
            let mut z = -78.0f32;
            while z < ZD - r {
                pts.push([xc, z]);
                z += 0.5;
            }
            let cx = xc + dir * r;
            for i in 0..=24 {
                let f = i as f32 / 24.0 * FRAC_PI_2;
                pts.push([cx - dir * r * f.cos(), ZD - r + r * f.sin()]);
            }
            let arc = pts.len() - 1;
            let mut x = cx + dir * 0.5;
            while x.abs() < 130.0 {
                pts.push([x, ZD]);
                x += dir * 0.5;
            }
            let mut len = vec![0.0f32];
            for i in 1..pts.len() {
                len.push(len[i - 1] + (pts[i][0] - pts[i - 1][0]).hypot(pts[i][1] - pts[i - 1][1]));
            }
            let sx = len[arc] + (xd - pts[arc][0]).abs();
            Train { pts, len, sx, yaw0: if dir < 0.0 { PI } else { 0.0 } }
        })
    })[h]
}

/// Punkt trasy pociągu: (x, z, obrót); None – poza trasą.
pub fn train_at(h: usize, s: f32) -> Option<(f32, f32, f32)> {
    let p = train(h);
    let n = p.len.len() - 1;
    if s < 0.0 || s > p.len[n] {
        return None;
    }
    let i = p.len.partition_point(|x| *x <= s).clamp(1, n) - 1;
    let (a, b) = (p.pts[i], p.pts[i + 1]);
    let k = (s - p.len[i]) / (p.len[i + 1] - p.len[i]).max(1e-6);
    Some((lerp(a[0], b[0], k), lerp(a[1], b[1], k), (-(b[1] - a[1])).atan2(b[0] - a[0])))
}

/// Położenie pierwszego wózka pociągu `m` na trasie; None – pociągu nie ma na płycie.
pub fn train_lead(h: usize, m: usize, t: f32) -> Option<f32> {
    let p = train(h);
    let n = TRAIN_N.min(N_CAN[h].saturating_sub(m * TRAIN_N));
    if n == 0 {
        return None;
    }
    let j0 = m * TRAIN_N;
    let t0 = can_start(j0);
    const ARR: f32 = 5.5;
    if m > 0 && t < t0 {
        return (t >= t0 - ARR).then(|| p.sx - 48.0 * (1.0 - sm((t - (t0 - ARR)) / ARR)));
    }
    let mut s = p.sx;
    for k in 1..n {
        s += DOLLY_P * sm((t - (can_start(j0 + k - 1) + 0.25 * CARGO_CT)) / (0.55 * CARGO_CT));
    }
    let e = clamp01((t - (can_start(j0 + n - 1) + 0.25 * CARGO_CT)) / 8.0);
    (e < 1.0).then_some(s + 110.0 * e * e)
}

/// Odległość środka kontenera od osi kadłuba (m): podstawa kontenera od −0,78 do 0,8 wokół środka.
const SLOT_Z: f32 = 0.83;

/// Miejsce kontenera w ładowni: kolejność od miejsc najdalszych od drzwi; (x, z).
fn slot(h: usize, j: usize) -> (f32, f32) {
    static S: OnceLock<[Vec<(f32, f32)>; 2]> = OnceLock::new();
    S.get_or_init(|| {
        [0usize, 1].map(|h| {
            let xs: &[f32] = if h == 0 { &crate::model::cabin::FWD_SLOTS } else { &crate::model::cabin::AFT_SLOTS };
            // środek kontenera dokładnie na stanowisku ładowni: x – połowa długości 1,53 m za początkiem
            // stanowiska, z – podstawa od 5 cm przy osi do burty (jak kontenery ładowni w modelu kabiny)
            let mut v: Vec<(f32, f32)> = xs.iter().flat_map(|x| [(x + 0.765, SLOT_Z), (x + 0.765, -SLOT_Z)]).collect();
            v.sort_by(|a, b| (b.0 - CARGO_X[h]).abs().total_cmp(&(a.0 - CARGO_X[h]).abs()).then(b.1.total_cmp(&a.1)));
            v
        })
    })[h][j]
}

/// Miejsce kontenera `j` ładowni `h` po załadunku (środek podstawy na podłodze ładowni).
pub fn stow_pos(h: usize, j: usize) -> Vec3 {
    let (x, z) = slot(h, j);
    Vec3::new(x, SILL_Y, z)
}

/// Czy kontener `j` ładowni `_h` stoi już na swoim miejscu w chwili `t` (obie ładownie w tym samym tempie).
pub fn stowed(_h: usize, j: usize, t: f32) -> bool {
    t >= can_start(j) + CARGO_CT
}

/// Strona skosu kontenera (1 – lewa burta, −1 – prawa).
pub fn can_side(h: usize, j: usize) -> f32 {
    slot(h, j).1.signum()
}

/// Kontener `j` ładowni `h`: położenie środka podstawy i obrót; None – schowany w ładowni albo odjechał.
pub fn can_pose(h: usize, j: usize, t: f32, unload: bool) -> Option<(Vec3, f32)> {
    let on_dolly = |q: usize| {
        let s = train_lead(h, q / TRAIN_N, t)?;
        let (x, z, yaw) = train_at(h, s - (q % TRAIN_N) as f32 * DOLLY_P)?;
        Some((Vec3::new(x, DOLLY_Y, z), yaw - train(h).yaw0))
    };
    let q = if unload { N_CAN[h] - 1 - j } else { j };
    let u0 = (t - can_start(q)) / CARGO_CT;
    let u = if unload { 1.0 - u0 } else { u0 };
    if u >= 1.0 {
        return None;
    }
    if u <= 0.0 {
        return on_dolly(q);
    }
    let x = CARGO_X[h];
    let (sx, sz) = slot(h, j);
    let l = |a: f32, b: f32, k: f32| lerp(a, b, clamp01(k));
    let p = if u < 0.2 {
        Vec3::new(x, DOLLY_Y, l(ZD, LZ, u / 0.2))
    } else if u < 0.45 {
        Vec3::new(x, lerp(DOLLY_Y, SILL_Y, sm((u - 0.2) / 0.25)), LZ)
    } else if u < 0.62 {
        Vec3::new(x, SILL_Y, l(LZ, -1.2, (u - 0.45) / 0.17))
    } else {
        let k = (u - 0.62) / 0.38;
        Vec3::new(l(x, sx, k), SILL_Y, l(-1.2, sz, k * 2.5))
    };
    Some((p, 0.0))
}

/* ------------------------------------------------------------------ opisy zdarzeń */

/// Zdarzenia odcinków: chwila (s), punkt dymka, opis. Teksty jak w dawnej wersji.
fn events(id: usize, c: &Runs) -> Vec<(f32, An, String)> {
    let e = |t: f32, a: An, s: &str| (t, a, s.to_string());
    match id {
        0 => vec![
            e(0.0, An::Cockpit, "Samolot zjechał z pasa. Kontroler ruchu naziemnego podaje trasę: drogą kołowania równoległą do pasa do stanowiska przy terminalu."),
            e(6.0, An::Nose, "Kołowanie z prędkością ok. 30 km/h na jednym lub dwóch silnikach. Światła kołowania i zjazdowe świecą, stroboskopy są wyłączone."),
            e(c.in_t * 0.55, An::Lead, "Skręt w linię wjazdu. Żółta linia na płycie prowadzi przednie koło dokładnie na miejsce postoju. Na skręcie gasną światła zjazdowe, a zaraz potem światło kołowania – żeby nie oślepiać obsługi."),
            e(c.in_t * 0.75, An::Board, "Na ścianie terminalu świeci tablica dokowania: pokazuje odległość do zatrzymania i czy samolot jest na osi. Kapitan jedzie bardzo wolno."),
            e(c.in_t, An::Cockpit, "„STOP” na tablicy – kapitan zatrzymuje samolot i włącza hamulec postojowy."),
        ],
        1 => vec![
            e(0.0, An::Cockpit, "Hamulec postojowy włączony. Zanim silniki zgasną, prąd daje APU albo – częściej – zasilanie z rękawu lub agregatu."),
            e(3.0, An::Beacon, "ENG MASTER 1 i 2 na OFF: silniki zwalniają i stają. Gaśnie czerwona migająca lampa BEACON – znak dla obsługi, że można podejść do samolotu."),
            e(12.0, An::Nose, "Mechanik podkłada kliny pod koło przednie i koła główne. Dopiero wtedy wolno zwolnić hamulec postojowy (gorące hamulce szybciej stygną)."),
            e(19.0, An::Cones, "Pachołki ostrzegawcze przy końcówkach skrzydeł, silnikach i ogonie wyznaczają strefę, w którą pojazdy nie mogą wjechać."),
            e(24.0, An::Gpu, "Pod nos podjeżdża agregat prądotwórczy (GPU). Mechanik wkłada wtyczkę do gniazda w spodzie kadłuba, a pilot wciska EXT PWR."),
            e(33.0, An::Cockpit, "Samolot jest zabezpieczony i zasilany z ziemi. Załoga odpina pasy, a obsługa naziemna może zaczynać pracę."),
        ],
        2 => vec![
            e(0.0, An::Door1L, "„Cabin crew, disarm doors and cross-check”. Personel przestawia dźwignie wszystkich drzwi na DISARMED – zjeżdżalnie nie wystrzelą przy otwarciu – i sprawdza nawzajem."),
            e(5.0, An::Door1L, "Operator rękawa prowadzi go do drzwi 1L: rękaw wydłuża się, skręca i podnosi do wysokości progu (ok. 5 m nad płytą)."),
            e(13.0, An::Door2L, "Drugi rękaw jedzie do drzwi 2L. Na końcu każdego rękawa jest kabina z miechem, który przylega do kadłuba i chroni przed deszczem."),
            e(21.0, An::Door1L, "Obsługa puka w drzwi – znak, że rękaw jest na miejscu. Personel otwiera drzwi 1L i 2L."),
            e(26.0, An::Door2L, "Pasażerowie wysiadają dwoma rękawami naraz. Przy ok. 350 osobach trwa to kilkanaście minut."),
            e(40.0, An::Door1L, "Ostatni pasażer wyszedł. Personel sprawdza, czy nikt nie został w kabinie."),
        ],
        3 => vec![
            e(0.0, An::CargoF, "Bagaż i ładunek są w kontenerach (oznaczonych LD3). Pod drzwi przedniej i tylnej ładowni (po prawej burcie) podjeżdżają podnośniki."),
            e(4.0, An::CargoF, "Drzwi ładowni otwierają się do góry. Kontenery jadą po rolkach w podłodze ładowni do drzwi i dalej na most podnośnika."),
            e(12.0, An::CargoA, "Tylna platforma podnośnika zjeżdża z każdym kontenerem na wysokość wózka. Ciągnik odwozi pociągi wózków z bagażem do sortowni."),
            e(c.unload_t - 8.0, An::CargoA, "Ładownie są puste. Obsługa sprawdza, czy w środku nic nie zostało i czy nie ma uszkodzeń."),
        ],
        4 => vec![
            e(0.0, An::Door1L, "Przez rękawy wchodzi ekipa sprzątająca: czyści kabinę, zmienia zagłówki, sprawdza kieszenie foteli i schowki."),
            e(3.0, An::Cat1R, "Do drzwi 1R i 4R (prawa burta) podjeżdżają samochody cateringowe. Ich skrzynia unosi się na nożycach do progu drzwi."),
            e(14.0, An::Cat4R, "Personel otwiera drzwi od strony cateringu. Wózki z jedzeniem i napojami wymienia się całymi – zużyte zjeżdżają na dół, pełne wjeżdżają do kuchni."),
            e(24.0, An::Lav, "Pod tylną część kadłuba podjeżdża wóz do opróżniania toalet. Wąż podłącza się do zaworu w spodzie kadłuba, ścieki spływają do zbiornika wozu."),
            e(30.0, An::Water, "Wóz z wodą pitną napełnia zbiorniki wody (ok. 1100 l) przez zawór w spodzie tylnej części kadłuba. Wody tankuje się tyle, ile potrzeba na lot."),
            e(42.0, An::Cat1R, "Catering skończony – drzwi 1R i 4R zamknięte, skrzynie zjeżdżają, samochody odjeżdżają."),
        ],
        5 => vec![
            e(0.0, An::Cockpit, "Ilość paliwa na lot policzono z planu lotu: trasa, wiatr, lotnisko zapasowe i zapas. Do lotu trzeba dotankować ok. 54 t."),
            e(3.0, An::Fuel, "Pod prawe skrzydło podjeżdża dystrybutor paliwa. Paliwo płynie z podziemnej sieci rurociągów lotniska, a wóz tylko je pompuje i mierzy."),
            e(12.0, An::Fuel, "Platforma wozu unosi się pod skrzydło. Tankowiec łączy przewód uziemiający, a potem wąż ze złączem w spodzie skrzydła."),
            e(17.0, An::Fuel, "Tankowanie: ok. 2,5 t paliwa na minutę. Komputer paliwowy sam rozdziela paliwo do zbiorników – najpierw skrzydłowe, potem środkowy."),
            e(37.0, An::Cockpit, "Zatankowane. Pilot sprawdza w kokpicie ilość paliwa na ECAM i podpisuje kwit z ilością. Wąż odłączony, platforma w dół."),
        ],
        6 => WALK.iter().enumerate().map(|(i, w)| (walk_t(i), An::Walker, format!("Pierwszy oficer obchodzi samolot – {}.", w.2))).collect(),
        7 => vec![
            e(0.0, An::CargoF, "Kontenery z bagażem nowych pasażerów przyjeżdżają z sortowni. Kolejność i miejsce każdego kontenera wyznacza plan załadunku – od niego zależy wyważenie samolotu."),
            e(4.0, An::CargoA, "Kontenery wjeżdżają na podnośnik, potem do ładowni, gdzie jadą po rolkach na swoje miejsce i są blokowane zamkami w podłodze."),
            e(10.0, An::Door2L, "„Boarding”: pasażerowie wchodzą dwoma rękawami. Najpierw osoby potrzebujące pomocy i rodziny z dziećmi, potem klasa biznes, potem kolejne strefy."),
            e(c.load_t - 8.0, An::Door1L, "Ostatni kontener zablokowany, drzwi ładowni zamknięte. Personel liczy pasażerów i porównuje z listą – 352 osoby."),
        ],
        8 => vec![
            e(0.0, An::Apu, "Piloci uruchamiają APU – mały silnik w ogonie przejmie zasilanie i da sprężone powietrze do rozruchu silników."),
            e(5.0, An::Gpu, "Agregat zostaje odłączony i odjeżdża. Podnośniki i wózki odjechały wcześniej."),
            e(10.0, An::Door1L, "Drzwi pasażerskie zamknięte. Rękawy odjeżdżają do terminalu."),
            e(19.0, An::Door2L, "„Cabin crew, arm doors and cross-check” – drzwi uzbrojone: od tej chwili otwarcie drzwi wyrzuci zjeżdżalnię."),
            e(23.0, An::Tug, "Podjeżdża holownik. Mechanik łączy dyszel z kołem przednim i wkłada bolec wyłączający sterowanie koła (żeby pilot nie skręcał w trakcie pchania)."),
            e(32.0, An::Nose, "Kliny zabrane, pachołki zebrane. Pilot prosi o zgodę na wypchnięcie i uruchomienie silników."),
            e(38.0, An::Beacon, "Zgoda jest. Kapitan włącza czerwoną lampę BEACON – od teraz nikt nie podchodzi do samolotu bez połączenia z kokpitem."),
        ],
        9 => vec![
            e(0.0, An::Tug, "„Brakes released” – kapitan zwalnia hamulec postojowy. Holownik pcha samolot tyłem od terminalu, mechanik idzie obok i rozmawia z kokpitem przez słuchawki."),
            e(START2, An::EngR, "W czasie wypychania piloci uruchamiają silnik 2: powietrze z APU kręci nim, przy ok. 25% obrotów zapala się paliwo."),
            e(c.push_t * 0.45, An::Tug, "Holownik skręca, a samolot obraca się ogonem w bok – na koniec ma stać nosem wzdłuż drogi kołowania."),
            e(START1, An::EngL, "Silnik 2 pracuje na biegu jałowym. Teraz rozruch silnika 1."),
            e(c.push_t, An::Nose, "„Set parking brake” – samolot stoi. Mechanik odłącza dyszel i wyjmuje bolec – pokazuje go pilotom: koło przednie znów da się skręcać."),
            e(c.disc + 4.0, An::Tug, "Holownik odjeżdża. Mechanik odchodzi na bok i macha – samolot może kołować."),
        ],
        10 => vec![
            e(0.0, An::Nose, "Zgoda na kołowanie do pasa 27R. Światło kołowania włączone, samolot rusza – kapitan steruje kołem przednim małym kółkiem (tiller)."),
            e(6.0, An::Flaps, "W czasie kołowania pierwszy oficer ustawia klapy do startu (1+F) – sloty i klapy wysuwają się."),
            e(16.0, An::Wing, "Sprawdzenie sterów: sidestick do oporu w każdą stronę, pedały w lewo i w prawo – pilot patrzy na ekran, czy lotki, spojlery i stery chodzą swobodnie."),
            e(c.hold_t - 6.0, An::Nose, "Samolot zatrzymuje się przed punktem oczekiwania – czerwone światła i podwójna linia przed pasem. Bez zgody nie wolno jej przekroczyć."),
            e(c.hold_t + WAIT - 1.0, An::Behind, "„Line up and wait”, a zaraz potem zgoda na start. Stroboskopy i reflektory włączone – samolot wjeżdża na pas i ustawia się na osi."),
        ],
        11 => vec![
            e(0.0, An::EngL, "Samolot stoi na osi pasa 27R. Kapitan przesuwa dźwignie ciągu do położenia FLX – silniki rozpędzają się do mocy startowej."),
            e(T_THR + 8.0, An::Cockpit, "„Hundred knots” – 185 km/h. Piloci sprawdzają, czy oba wskaźniki prędkości pokazują to samo."),
            e(T_VR - 3.0, An::Cockpit, "„V1” – od tej chwili start trzeba dokończyć, nawet gdyby zepsuł się silnik."),
            e(T_VR, An::Nose, "„Rotate” – pilot ciągnie sidestick do siebie, nos się unosi do ok. 15°."),
            e(T_LOF, An::Mlg, "Samolot odrywa się od pasa przy ok. 300 km/h."),
            e(T_LOF + 3.0, An::Mlg, "„Positive climb, gear up” – podwozie chowa się w niecałe 10 s, drzwi wnęk zamykają się."),
        ],
        12 => vec![
            e(0.0, An::EngL, "Ok. 450 m nad lotniskiem dźwignie ciągu idą do CL, autociąg zmniejsza moc do wznoszenia. Samolot przyspiesza, klapy chowane są stopniowo do 0."),
            e(5.0, An::Plane, "Autopilot prowadzi samolot po trasie z planu lotu. Wznoszenie na wysokość przelotu trwa ok. 20–25 minut."),
            e(14.0, An::Plane, "Przelot na ok. 11 km (FL370) z prędkością ok. 0,85 Macha (ok. 900 km/h względem powietrza). Piloci pilnują paliwa, pogody i łączności."),
            e(34.0, An::EngL, "Ok. 200 km przed lotniskiem zaczyna się zniżanie: silniki prawie na biegu jałowym, samolot „szybuje” w dół."),
            e(46.0, An::Mlg, "Podejście: klapy wysuwane stopniowo, ok. 600 m nad ziemią podwozie w dół, potem klapy FULL i reflektory lądowania."),
        ],
        13 => vec![
            e(0.0, An::Behind, "Samolot na prostej do pasa 27R, ok. 180 m nad ziemią. Autopilot leci po wiązce ILS: kurs na oś pasa i ścieżka zniżania 3°. Podwozie wypuszczone, klapy FULL."),
            e(c.t_flare - 10.0, An::Behind, "Ok. 60 m – „Minimum”. Piloci widzą pas, decyzja: lądujemy."),
            e(c.t_flare, An::Nose, "Ok. 9 m nad pasem – wyrównanie (flare): nos lekko w górę, opadanie zwalnia. „Retard” – dźwignie ciągu na bieg jałowy."),
            e(c.t_td, An::Mlg, "Przyziemienie! Spojlery wysuwają się same, włącza się autobrake, a pilot wybiera ciąg wsteczny."),
        ],
        14 => vec![
            e(0.0, An::EngL, "Odwracacze ciągu i hamulce (autobrake) wytracają prędkość. Koło przednie już na pasie."),
            e(8.0, An::EngL, "„70 knots” – ok. 130 km/h: pilot zmniejsza ciąg wsteczny do biegu jałowego i chowa odwracacze."),
            e(16.0, An::Mlg, "Samolot zwalnia do prędkości zjazdu. Zjazd szybki (łagodny łuk) pozwala opuścić pas, zanim samolot się zatrzyma."),
            e(c.roll.total() - ROLL_T0 - 9.0, An::Flaps, "Samolot zjeżdża z pasa. Spojlery schowane, klapy chowane, stroboskopy i reflektory lądowania gasną, włączają się światła kołowania."),
            e(c.roll.total() - ROLL_T0 - 3.0, An::Plane, "Pas jest wolny – cykl się zamyka. Samolot kołuje na stanowisko, a wszystko zaczyna się od nowa."),
        ],
        _ => Vec::new(),
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_is_continuous() {
        // stan końcowy odcinka to stan początkowy następnego (poza lotem na wysokości, schowanym w chmurach)
        for i in 0..N_SEG {
            let j = (i + 1) % N_SEG;
            let (a, b) = (state(i, 1e9), state(j, 0.0));
            assert!((a.u - b.u).abs() < 1.5 || i == 11 || i == 12, "odcinek {i}: u {} → {}", a.u, b.u);
            assert!((a.v - b.v).abs() < 1.0, "odcinek {i}: v {} → {}", a.v, b.v);
            let d = a.psi - b.psi;
            assert!(d.sin().abs() < 0.03 && d.cos() > 0.0, "odcinek {i}: kurs {} → {}", a.psi, b.psi);
            assert!((a.doors[0] - b.doors[0]).abs() < 0.01 && (a.gear_up - b.gear_up).abs() < 0.01, "odcinek {i}: drzwi, podwozie");
            assert!((a.flaps - b.flaps).abs() < 0.02 && (a.n1 - b.n1).abs() < 6.0, "odcinek {i}: klapy {} → {}, N1 {} → {}", a.flaps, b.flaps, a.n1, b.n1);
            assert!((a.bridge[0] - b.bridge[0]).abs() < 0.01 && (a.gpu - b.gpu).abs() < 0.01 && (a.chocks - b.chocks).abs() < 0.01, "odcinek {i}: obsługa");
        }
    }

    #[test]
    fn plane_moves_smoothly() {
        for i in [0usize, 9, 10, 11, 13, 14] {
            let d = dur(i);
            let mut p = state(i, 0.0);
            let mut t = 0.0;
            while t < d {
                t += 0.05;
                let q = state(i, t);
                let v = (q.u - p.u).hypot(q.v - p.v) / 0.05;
                assert!(v < 95.0, "odcinek {i}, t {t}: {v} m/s");
                assert!((q.h - p.h).abs() < 1.0, "odcinek {i}, t {t}: wysokość");
                p = q;
            }
        }
    }

    #[test]
    fn holds_before_line_and_clears_runway() {
        let c = runs();
        let nose = c.r_taxi.at(c.s_hold).v + 36.9;
        assert!(nose < HOLD_V && nose > HOLD_V - 6.0, "nos {nose}");
        // po zjeździe z pasa ogon jest za linią oczekiwania
        assert!(state(14, 1e9).v + 36.9 < HOLD_V);
        assert!((state(0, 1e9).u - GATE.0).abs() < 0.1 && (state(0, 1e9).v - GATE.1).abs() < 0.1);
    }

    #[test]
    fn events_fit_segments() {
        for (i, s) in segs().iter().enumerate() {
            assert_eq!(s.events[0].0, 0.0);
            for e in &s.events {
                assert!(e.0 < s.dur && !e.2.contains('—'), "odcinek {i}: {}", e.2);
            }
        }
        let (i, t, k) = at(total() + 0.5);
        assert!(i == 0 && (t - 0.5).abs() < 0.01 && k == 0);
    }

    #[test]
    fn containers_go_in_and_out() {
        for h in 0..2 {
            for j in 0..N_CAN[h] {
                assert!(can_pose(h, j, 0.0, false).is_some() || j >= TRAIN_N);
                assert!(can_pose(h, j, cargo_end(), false).is_none());
                assert!(can_pose(h, j, 0.0, true).is_none());
            }
        }
    }
}
