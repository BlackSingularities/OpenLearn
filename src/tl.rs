//! Laboratorium usterzenia (jak w dawnej wersji): odchylenie niekorzystne przy lotkach, równowaga momentów,
//! podmuch i stateczność dynamiczna z komputerem sterowania i bez, fugoida, wznios i statecznik pionowy, masa
//! i wyważenie. Każda zakładka ma własną małą symulację, która co klatkę ustawia położenie samolotu w locie
//! i wychylenia sterów; nakładka (ui::tl_ui) rysuje siły, wykresy i ekrany kokpitu.

use crate::lesson::{SceneState, EP};
use crate::model::a350::{self, PAX_DOORS};
use crate::model::cabin::layout::{self, Class};
use crate::model::cabin;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TlMode {
    Adverse,
    Balance,
    Gust,
    Phugoid,
    Lateral,
    Mass,
    /// Skrzydło: wzór na siłę nośną, spojlery, wiry brzegowe, siły w zakręcie.
    Lift,
    Spoiler,
    Vortex,
    Turn,
    /// Plaster skrzydła: budowa profilu, opływ, rozkład ciśnienia, przeciągnięcie, klapy i sloty.
    Profile,
    Flow,
    Pressure,
    Stall,
    Flaps,
    /// Skrzydło: lotki i przechylanie (sidestick zadaje prędkość przechylania).
    Roll,
    /// Podwozie: amortyzator, hamulce i autobrake, sterowanie na ziemi.
    Shock,
    Brakes,
    Steer,
    /// Światła: pozycyjne z kokpitu innego samolotu, beacon i strobo, reflektory lądowania, kołowanie,
    /// reflektor skrzydła, światła logo.
    LNav,
    LAnti,
    LLand,
    LTaxi,
    LWing,
    LLogo,
    /// APU: rozruch, przepływ, prąd i powietrze dla samolotu, wyłączanie i zabezpieczenia.
    ApStart,
    ApFlow,
    ApLoads,
    ApStop,
}

impl TlMode {
    /// Zakładka APU – tryb symulacji.
    pub fn ap(self) -> Option<crate::ap::ApMode> {
        use crate::ap::ApMode;
        match self {
            TlMode::ApStart => Some(ApMode::Start),
            TlMode::ApFlow => Some(ApMode::Flow),
            TlMode::ApLoads => Some(ApMode::Loads),
            TlMode::ApStop => Some(ApMode::Stop),
            _ => None,
        }
    }
    /// Zakładka na cienkim plastrze lewego skrzydła.
    pub fn slice(self) -> bool {
        matches!(self, TlMode::Profile | TlMode::Flow | TlMode::Pressure | TlMode::Stall | TlMode::Flaps)
    }
}

pub const G0: f32 = 9.81;
/// Środek aerodynamiczny skrzydła i punkt neutralny samolotu (ułamek SCA).
pub const X_AC: f32 = 0.25;
pub const X_NP: f32 = 0.48;
/// Moment pochylający profilu (na nos) w jednostkach ciężar × SCA.
const CM0: f32 = -0.06;
/// Dopuszczalny zakres środka ciężkości w locie (ułamek SCA).
pub const FWD_LIM: f32 = 0.15;
pub const AFT_LIM: f32 = 0.38;

/// Sposoby sterowania przy wychyleniu lotek: nazwa, udział odchylenia niekorzystnego, ster kierunku, opis.
pub struct YawMode {
    pub name: &'static str,
    pub adverse: f32,
    pub rudder: bool,
    pub note: &'static str,
}
pub const YAW_MODES: [YawMode; 3] = [
    YawMode { name: "same lotki", adverse: 1.0, rudder: false, note: "Opuszczona lotka zwiększa siłę nośną, ale też opór. Unoszące się skrzydło „hamuje”, więc nos ucieka w przeciwną stronę niż zakręt." },
    YawMode { name: "lotki różnicowe / spojlery", adverse: 0.35, rudder: false, note: "Lotka idąca w górę wychyla się bardziej, a w A350 pomagają jej spojlery na opadającym skrzydle – dokładają oporu po tej stronie. Uciekanie nosa w złą stronę maleje, ale nie znika." },
    YawMode { name: "lotki + ster kierunku", adverse: 0.0, rudder: true, note: "Ster kierunku wychyla się w stronę zakrętu i równoważy moment odchylający – lot jest skoordynowany, kulka w środku. W A350 robią to same komputery sterowania – pilot nie musi naciskać pedału." },
];
pub const YAW_MODE_OPTS: &[(&str, f32)] = &[("same lotki", 0.0), ("lotki różnicowe / spojlery", 1.0), ("lotki + ster kierunku", 2.0)];

/// Układy skrzydła: nazwa, dodatek do wzniosu efektywnego (°).
pub const LAYOUTS: [(&str, f32); 3] = [("dolnopłat", -3.0), ("średniopłat", 0.0), ("górnopłat", 3.0)];
pub const LAYOUT_OPTS: &[(&str, f32)] = &[("dolnopłat", 0.0), ("średniopłat", 1.0), ("górnopłat", 2.0)];
pub const EXP_OPTS: &[(&str, f32)] = &[("przechylenie – wznios", 0.0), ("odchylenie – statecznik", 1.0)];

/// Średnia cięciwa aerodynamiczna skrzydła: (x krawędzi natarcia, długość).
pub fn mac() -> (f32, f32) {
    a350::wing_mac()
}
pub fn mac_x(f: f32) -> f32 {
    let (le, c) = mac();
    le + f * c
}
pub fn pct_of(x: f32) -> f32 {
    let (le, c) = mac();
    (x - le) / c * 100.0
}

/// Punkt działania siły na usterzeniu poziomym (lewa połowa, 25% cięciwy).
pub fn htp_ac() -> glam::Vec3 {
    a350::htp_pt(3.2, 0.25)
}
pub fn vtp_ac() -> glam::Vec3 {
    a350::vtp_pt(4.0, 0.3)
}

/// Równowaga momentów: siła nośna skrzydła i usterzenia (ułamki ciężaru) i zapas stateczności.
pub struct Balance {
    pub lw: f32,
    pub lt: f32,
    pub sm: f32,
}
pub fn balance(xcg: f32) -> Balance {
    let arm = (htp_ac().x - mac_x(X_AC)) / mac().1;
    let xt = X_AC + arm;
    let lw = (xt - xcg - CM0) / (xt - X_AC);
    Balance { lw, lt: 1.0 - lw, sm: X_NP - xcg }
}

/// Położenie samolotu i stery wyliczone przez symulację (stopnie; stery −1…1 jak w modelu).
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub bank: f32,
    pub pitch: f32,
    pub yaw: f32,
    pub lift: f32,
    pub roll_s: f32,
    pub pitch_s: f32,
    pub yaw_s: f32,
    /// Spojlery i klapy (0–1 jak w modelu) i samolot na ziemi.
    pub spoil: f32,
    pub flaps: f32,
    pub ground: bool,
    /// Podwozie: ugięcie amortyzatorów (m), skręt koła przedniego (rad), przesunięcie po płycie (x, z),
    /// oś obrotu samolotu (domyślnie środek ciężkości).
    pub stroke: f32,
    pub stroke_nose: f32,
    pub steer: f32,
    pub slide: (f32, f32),
    /// Prędkość toczenia kół po ziemi (m/s, do przodu +): główne lewe, prawe, przednie.
    pub roll: [f32; 3],
    pub pivot: Option<glam::Vec3>,
    pub thrust: Option<f32>,
    /// Światła: pozycyjne, beacon, strobo, lądowania, kołowania; widoczność pozycyjnych (sektory).
    pub lights: Option<[bool; 5]>,
    /// Pozostałe światła: logo, reflektory skrzydła i silnika, startowe, zjazdu z pasa.
    pub extra: Option<[bool; 4]>,
    pub nav_vis: Option<[bool; 3]>,
    /// APU: kąt wirnika, otwarcie klapy wlotu i zaworu upustowego.
    pub apu: Option<[f32; 3]>,
}

/// Stan wszystkich małych symulacji (zerowany przy zmianie zakładki).
#[derive(Clone, Debug, Default)]
pub struct Sim {
    pub mode: Option<TlMode>,
    pub t: f32,
    pub pose: Pose,
    // odchylenie niekorzystne
    pub yaw_cur: f32,
    // podmuch: pochylenie, przechylenie, odchylenie i ich prędkości, wychylenia sterów (rad)
    pub a: f32,
    pub q: f32,
    pub b: f32,
    pub p: f32,
    pub y: f32,
    pub r: f32,
    pub de: f32,
    pub da: f32,
    pub dr: f32,
    pub next_gust: f32,
    pub last_gust: f32,
    pub lost: f32,
    pub seed: u32,
    gp: f32,
    gr: f32,
    tq: f32,
    tp: f32,
    tr: f32,
    pub hist: Vec<f32>,
    acc: f32,
    // fugoida: wysokość (m) i prędkość pionowa (m/s) względem wysokości wyważenia
    pub h: f32,
    pub hd: f32,
    pub kick_at: f32,
    // wznios i statecznik
    pub exp: i32,
    pub phi: f32,
    pub psi: f32,
    pub next: f32,
    pub hold: f32,
    side: f32,
    /// Zakręt: kurs (°); wzór na siłę nośną: uniesienie samolotu (m).
    pub hdg: f32,
    lift_s: f32,
    /// Ujęcie kamery zależne od ustawień zakładki (np. doświadczenie, ujęcie wirów).
    pub view_key: i32,
    /// Opływ plastra skrzydła: cząstki i linie czasu.
    pub flow: crate::wl::Flow,
    /// Podwozie: dobieg z hamowaniem, kąt zawracania (rad), postój po zawróceniu, klucz ustawień.
    pub roll: crate::gl::Roll,
    /// APU.
    pub apu: crate::ap::ApuSim,
    pub th: f32,
    pub wait: f32,
    key: i32,
}

/// Parametry zakładki z suwaków.
pub struct Params {
    pub ail: f32,
    pub yaw_mode: usize,
    pub cg: f32,
    pub fbw: bool,
    pub v_kmh: f32,
    pub ld: f32,
    pub exp: i32,
    pub dih: f32,
    pub layout: usize,
    pub fin: f32,
    pub h: f32,
    pub cl: f32,
    pub mass: f32,
    pub bank: f32,
    pub use_: usize,
    pub winglets: bool,
    pub cam: usize,
    pub alpha: f32,
    pub time_lines: bool,
    pub pressure: bool,
    pub labels: bool,
    /// Widok 3D większego wycinka skrzydła, konfiguracja klap, samolot w śladzie wirów, sidestick w bok.
    pub dim: bool,
    pub cfg: usize,
    pub follower: bool,
    pub stick: f32,
    /// Profil NACA do porównania (0 – bez porównania, 1–4 – `wl::NACA`).
    pub profile: usize,
    pub load: f32,
    pub land: bool,
    pub ab: usize,
    pub tiller: f32,
    pub lvl: usize,
    pub hint: bool,
    pub lview: usize,
    pub lair: bool,
    pub ice: bool,
    pub snow: bool,
    pub run: bool,
    pub ap_load: f32,
    pub ap_fault: usize,
}

impl Params {
    pub fn of(s: &SceneState) -> Self {
        Self {
            ail: s.e(EP::Ail),
            yaw_mode: (s.e(EP::YawMode).round() as usize).min(2),
            cg: s.e(EP::Cg),
            fbw: s.on(EP::Fbw),
            v_kmh: s.e(EP::Vel).max(100.0),
            ld: s.e(EP::Ld).max(1.0),
            exp: s.e(EP::Exp).round() as i32,
            dih: s.e(EP::Dih),
            layout: (s.e(EP::Layout).round() as usize).min(2),
            fin: s.e(EP::Fin),
            h: s.e(EP::WHeight),
            cl: s.e(EP::WCl).max(0.05),
            mass: s.e(EP::WMass),
            bank: s.e(EP::WBank),
            use_: (s.e(EP::WUse).round() as usize).min(2),
            winglets: s.on(EP::Winglets),
            cam: (s.e(EP::WCam).round() as usize).min(3),
            alpha: s.e(EP::WAlpha),
            time_lines: s.on(EP::WView),
            pressure: s.on(EP::WPress),
            labels: s.on(EP::WLabels),
            dim: s.on(EP::WDim),
            cfg: (s.e(EP::WCfg).round() as usize).min(3),
            follower: s.on(EP::WFollow),
            stick: s.e(EP::WStick).clamp(-1.0, 1.0),
            profile: (s.e(EP::WProfile).round() as usize).min(crate::wl::NACA.len()),
            load: s.e(EP::GLoad) / 100.0,
            land: s.on(EP::GLand),
            ab: (s.e(EP::GAb).round() as usize).min(3),
            tiller: s.e(EP::GTiller),
            lvl: (s.e(EP::GLvl).round() as usize).min(2),
            hint: s.on(EP::GHint),
            lview: (s.e(EP::LView).round() as usize).min(4),
            lair: s.on(EP::LAir),
            ice: s.on(EP::LIce),
            snow: s.on(EP::LSnow),
            run: s.on(EP::Run),
            ap_load: s.e(EP::ApLoad),
            ap_fault: (s.e(EP::ApFault).round() as usize).min(4),
        }
    }
    /// Wznios efektywny: geometryczny + efekt położenia skrzydła.
    pub fn g_eff(&self) -> f32 {
        self.dih + LAYOUTS[self.layout].1
    }
    /// Stateczność kierunkowa: statecznik minus kadłub.
    pub fn n_beta(&self) -> f32 {
        self.fin - 0.35
    }
}

/// Fugoida (wzory Lanchestera): okres i tłumienie.
pub fn phugoid(v_kmh: f32, ld: f32) -> (f32, f32, f32) {
    let v = v_kmh / 3.6;
    let om = std::f32::consts::SQRT_2 * G0 / v;
    let zeta = 1.0 / (std::f32::consts::SQRT_2 * ld);
    (om, std::f32::consts::TAU / om, zeta)
}
pub const PH_A: f32 = 60.0;
pub const PH_KV: f32 = 0.09;
pub const PH_VIS_T: f32 = 16.0;
pub const PH_HIST: usize = 260;

/// Podmuch: sztywność aerodynamiczna na 1 SCA zapasu stateczności (1/s²).
pub const GUST_K: f32 = 150.0;

impl Sim {
    fn rnd(&mut self) -> f32 {
        self.seed = ((self.seed as u64 * 16807) % 2147483647) as u32;
        self.seed as f32 / 2147483647.0
    }

    pub fn step(&mut self, mode: TlMode, pr: &Params, dt: f32) {
        if self.mode != Some(mode) {
            *self = Sim { mode: Some(mode), seed: 7, next_gust: 1.2, last_gust: -10.0, lost: -1.0, kick_at: -1e9, next: 1.5, hold: -1.0, side: 1.0, exp: pr.exp, hdg: 66.0, view_key: view_key(mode, pr), ..Default::default() };
        }
        self.view_key = view_key(mode, pr);
        let dt = dt.min(0.05);
        self.t += dt;
        match mode {
            TlMode::Adverse => {
                let a = pr.ail;
                let m = &YAW_MODES[pr.yaw_mode];
                let wob = (self.t * 1.3).sin() * 0.6;
                let yaw_t = a * 12.0 * m.adverse;
                self.yaw_cur += (yaw_t - self.yaw_cur) * (1.0 - (-dt * 1.2).exp());
                self.pose = Pose { bank: a * 30.0 + wob, pitch: 0.0, yaw: self.yaw_cur, lift: 0.0, roll_s: a * 0.7, pitch_s: 0.0, yaw_s: if m.rudder { -a * 0.6 } else { 0.0 }, ..Default::default() };
            }
            TlMode::Balance => {
                let b = balance(pr.cg / 100.0);
                let elev = (-b.lt * 2.2).clamp(-0.3, 0.3).to_degrees();
                self.pose = Pose { lift: 0.15 * (self.t * 1.2).sin(), pitch_s: elev / 25.0, ..Default::default() };
            }
            TlMode::Gust => self.gust(pr, dt),
            TlMode::Phugoid => self.phugoid(pr, dt),
            TlMode::Lateral => self.lateral(pr, dt),
            TlMode::Mass => {
                self.pose = Pose { ground: true, ..Default::default() };
            }
            TlMode::Lift => {
                let s = crate::wl::lift_state(pr);
                let want = ((s.ratio - 1.0) * 3.0).clamp(-1.0, 1.0) * 3.0;
                self.lift_s += (want - self.lift_s) * (dt * 1.5).min(1.0);
                self.pose = Pose { lift: self.lift_s, ..Default::default() };
            }
            TlMode::Turn => {
                let t = crate::wl::turn(pr);
                self.hdg = (self.hdg + dt * t.omega).rem_euclid(360.0);
                self.pose = Pose { bank: pr.bank, roll_s: 0.0, ..Default::default() };
            }
            TlMode::Vortex => {
                self.pose = Pose { flaps: if pr.cl >= 0.9 { 0.75 } else { 0.0 }, ..Default::default() };
            }
            TlMode::Profile | TlMode::Flow | TlMode::Pressure | TlMode::Stall => {
                let a = pr.alpha;
                let lines = mode == TlMode::Flow && pr.time_lines;
                self.flow.step(a.to_radians(), lines, pr.dim, dt);
                self.pose = Pose { pitch: a, pivot: Some(crate::wl::section().pivot), ..Default::default() };
            }
            TlMode::Flaps => {
                // klapy i sloty dojeżdżają płynnie do wybranej konfiguracji (prawdziwa mechanizacja skrzydła)
                let want = crate::wl::CONFIGS[pr.cfg].f;
                self.th += (want - self.th) * (dt * 1.6).min(1.0);
                self.pose = Pose { pitch: 3.0, flaps: self.th, pivot: Some(crate::wl::section().pivot), ..Default::default() };
            }
            TlMode::Roll => {
                // prawo sterowania normalne: sidestick zadaje prędkość przechylania (do 15°/s), puszczony – samolot
                // trzyma przechylenie do 33°, powyżej sam wraca do 33°; więcej niż 67° nie pozwoli
                let mut pc = 15.0 * pr.stick;
                if pr.stick.abs() < 0.05 && self.b.abs() > 33.0 {
                    pc = -self.b.signum() * ((self.b.abs() - 33.0) * 0.8).min(5.0);
                }
                if self.b.abs() >= 67.0 && pc * self.b > 0.0 {
                    pc = 0.0;
                }
                let p0 = self.p;
                self.p += (pc - self.p) * (dt / 0.45).min(1.0);
                self.b = (self.b + self.p * dt).clamp(-67.0, 67.0);
                // lotki: wychylenie podtrzymujące obrót (tłumienie) i chwilowo większe przy rozpędzaniu
                self.da = ((self.p / 15.0) * 0.55 + (pc - p0) / 15.0 * 0.6).clamp(-1.0, 1.0);
                let v = 250.0 / 1.944;
                let omega = if self.b.abs() > 0.5 { (G0 * self.b.to_radians().tan() / v).to_degrees() } else { 0.0 };
                self.hdg = (self.hdg + dt * omega).rem_euclid(360.0);
                self.pose = Pose { bank: self.b, roll_s: self.da, ..Default::default() };
            }
            TlMode::Shock => {
                use crate::gl;
                let (h, l, pitch, v) = if pr.land {
                    let (h, l, pitch, v) = gl::landing(self.t % gl::LAND_CYCLE);
                    (h, l, pitch, if h <= 0.0 { v } else { 0.0 })
                } else {
                    (0.0, pr.load, 0.0, 0.0)
                };
                if self.hist.len() > 300 {
                    self.hist.remove(0);
                }
                self.hist.push(l);
                let (s, _) = gl::shock(l);
                let rel = s - gl::STROKE_STATIC;
                let nose_on = pitch < 0.2;
                self.pose = Pose {
                    ground: true,
                    lift: h - rel,
                    pitch,
                    stroke: rel,
                    stroke_nose: if nose_on { rel * 0.6 } else { -gl::STROKE_STATIC * 0.6 },
                    // koła główne rozkręcają się w chwili przyziemienia, przednie – gdy opadnie nos
                    roll: [v, v, if nose_on { v } else { 0.0 }],
                    pivot: Some(glam::Vec3::new(gl::MLG_X, crate::model::a350::GROUND, 0.0)),
                    spoil: if pr.land && self.t % gl::LAND_CYCLE > 3.0 { 1.0 } else { 0.0 },
                    flaps: 1.0,
                    thrust: Some(0.15),
                    ..Default::default()
                };
            }
            TlMode::Brakes => {
                let key = pr.ab as i32;
                if self.roll.v == 0.0 && self.roll.t == 0.0 || key != self.key {
                    self.key = key;
                    self.roll.reset();
                }
                self.roll.step(crate::gl::AUTOBRAKE[pr.ab].1, dt);
                if self.hist.len() > 400 {
                    self.hist.remove(0);
                }
                self.hist.push(self.roll.v);
                let r = self.roll;
                self.pose = Pose { ground: true, roll: [r.v; 3], spoil: if r.t > 1.0 && r.v > 8.0 { 1.0 } else { 0.0 }, flaps: 1.0, thrust: Some(0.1), ..Default::default() };
            }
            TlMode::Steer => {
                use crate::gl;
                let key = (pr.tiller.round() as i32) * 10 + pr.lvl as i32;
                if key != self.key {
                    self.key = key;
                    self.th = 0.0;
                    self.wait = 0.0;
                }
                let sign = if pr.tiller >= 0.0 { 1.0 } else { -1.0 };
                let mut slide = (0.0, 0.0);
                let mut yaw = 0.0;
                let mut roll = [0.0; 3];
                if let Some(u) = gl::u_turn(pr.tiller) {
                    let limit = gl::first_off(&u, gl::LEVELS[pr.lvl].1 + gl::LEVELS[pr.lvl].2).map(|o| o.0).unwrap_or(std::f32::consts::PI);
                    if self.th < limit {
                        self.th = (self.th + dt * gl::TURN_V * gl::TURN_K / u.r.nose).min(limit);
                        // każde koło toczy się z prędkością proporcjonalną do odległości od środka zakrętu
                        let om = gl::TURN_V * gl::TURN_K / u.r.nose;
                        let main = |z: f32| om * (crate::model::gear::MX - gl::TURN_X).hypot(z - u.r.rc * sign);
                        roll = [main(crate::model::gear::MZ), main(-crate::model::gear::MZ), om * u.r.nose];
                    } else {
                        self.wait += dt;
                        if self.wait > 2.5 {
                            self.th = 0.0;
                            self.wait = 0.0;
                        }
                    }
                    // obrót wokół środka zakrętu: przesunięcie osi obrotu modelu (środek ciężkości)
                    yaw = self.th * sign;
                    let c = glam::Vec3::new(gl::TURN_X, 0.0, u.r.rc * sign);
                    let cg = glam::Vec3::new(0.0, 0.0, 0.0);
                    let p = c + glam::Quat::from_rotation_y(yaw) * (cg - c) - cg;
                    slide = (p.x, p.z);
                }
                self.pose = Pose { ground: true, yaw: yaw.to_degrees(), steer: pr.tiller.to_radians(), slide, roll, thrust: Some(0.2), ..Default::default() };
            }
            TlMode::ApStart | TlMode::ApFlow | TlMode::ApLoads | TlMode::ApStop => {
                use crate::ap::ApMode;
                let am = mode.ap().unwrap_or(ApMode::Flow);
                let key = am as i32 * 10 + pr.ap_fault as i32;
                if self.apu.key != key {
                    self.apu.preset(am != ApMode::Start, am == ApMode::Stop, key);
                }
                self.apu.step(am, pr.ap_fault, pr.ap_load, pr.run && am != ApMode::Flow, dt);
                let a = &self.apu;
                self.pose = Pose { ground: true, apu: Some([a.rot, a.flap, a.valve]), thrust: Some(if a.eng_start > 0.0 { 0.05 } else { 0.0 }), lights: Some([false, a.n > 5.0, false, false, false]), ..Default::default() };
            }
            TlMode::LNav => {
                let vis = match pr.lview {
                    0 => [true, false, false],
                    1 => [false, true, false],
                    2 => [true, true, false],
                    3 => [false, false, true],
                    _ => [true; 3],
                };
                self.pose = Pose { lights: Some([true, true, true, false, false]), nav_vis: Some(vis), thrust: Some(0.6), ..Default::default() };
            }
            TlMode::LAnti => {
                // STROBE w położeniu AUTO: błyska dopiero w powietrzu
                self.pose = Pose { ground: !pr.lair, lights: Some([true, true, pr.lair, false, false]), thrust: Some(if pr.lair { 0.6 } else { 0.25 }), ..Default::default() };
            }
            TlMode::LLand => {
                let s = crate::ll::approach(self.t % crate::ll::LAND_CYCLE);
                self.pose = Pose {
                    ground: s.h <= 0.0,
                    roll: [if s.h <= 0.0 { s.v } else { 0.0 }; 3],
                    lift: s.h.max(0.0),
                    pitch: s.pitch,
                    flaps: 1.0,
                    spoil: if s.h <= 0.0 && s.v > 12.0 { 1.0 } else { 0.0 },
                    lights: Some([true, true, true, s.landing, s.taxi]),
                    thrust: Some(if s.h > 0.0 { 0.35 } else { 0.15 }),
                    ..Default::default()
                };
            }
            TlMode::LTaxi => {
                let turnoff = crate::ui::ll_ui::turnoff_on(self.t);
                self.pose = Pose { ground: true, lights: Some([true, true, false, false, true]), extra: Some([true, false, false, turnoff]), thrust: Some(0.2), ..Default::default() };
            }
            TlMode::LWing => {
                let on = crate::ui::ll_ui::light_on(self.t);
                self.pose = Pose { lights: Some([true, true, true, false, false]), extra: Some([false, on, false, false]), thrust: Some(0.6), ..Default::default() };
            }
            TlMode::LLogo => {
                let on = crate::ui::ll_ui::light_on(self.t);
                self.pose = Pose { ground: true, lights: Some([true, true, false, false, false]), extra: Some([on, false, false, false]), thrust: Some(0.2), ..Default::default() };
            }
            TlMode::Spoiler => {
                self.pose = match pr.use_ {
                    0 => Pose { spoil: 0.6, ..Default::default() },
                    1 => Pose { spoil: 1.0, flaps: 1.0, ground: true, ..Default::default() },
                    _ => Pose { bank: 18.0, roll_s: 0.7, ..Default::default() },
                };
            }
        }
    }

    fn gust(&mut self, pr: &Params, dt: f32) {
        let sm = X_NP - pr.cg / 100.0;
        let fbw = pr.fbw;
        const ME: f32 = 500.0;
        const MA: f32 = 300.0;
        const MR: f32 = 300.0;
        let sim = dt * 0.5;
        if self.lost < 0.0 {
            // czas symulacji płynie 2× wolniej
            let simt = self.t * 0.5;
            if simt > self.next_gust {
                let r1 = self.rnd() - 0.5;
                let r2 = self.rnd() - 0.5;
                self.gp = 50.0 * r1 + if r1 > 0.0 { 10.0 } else { -10.0 };
                self.gr = 14.0 * r2;
                self.last_gust = simt;
                self.next_gust = simt + 3.0;
            }
            let kf = (sim / 0.4).min(1.0);
            let n1 = self.rnd() * 2.0 - 1.0;
            let n2 = self.rnd() * 2.0 - 1.0;
            let n3 = self.rnd() * 2.0 - 1.0;
            self.tq += (n1 * 720.0 - self.tq) * kf;
            self.tp += (n2 * 270.0 - self.tp) * kf;
            self.tr += (n3 * 144.0 - self.tr) * kf;
            const GT: f32 = 0.6;
            let gt = simt - self.last_gust;
            let gk = if (0.0..GT).contains(&gt) { (std::f32::consts::PI * gt / GT).sin() * (std::f32::consts::PI / (2.0 * GT)) } else { 0.0 };
            for _ in 0..4 {
                let h = sim / 4.0;
                self.de = if fbw { (-(0.05 * self.a + 0.008 * self.q)).clamp(-0.3, 0.3) } else { 0.0 };
                self.da = if fbw { (-(0.03 * self.b + 0.01 * self.p)).clamp(-0.3, 0.3) } else { 0.0 };
                self.dr = if fbw { (-(0.004 * self.y + 0.02 * self.r)).clamp(-0.3, 0.3) } else { 0.0 };
                let qd = -GUST_K * sm * self.a - 2.5 * self.q + ME * self.de + 75.0 * gk + self.tq;
                let pd = -1.5 * self.p + MA * self.da + self.gp * gk + self.tp;
                let rd = -4.0 * self.y - 0.8 * self.r + MR * self.dr + self.gr * gk + self.tr;
                self.q += qd * h;
                self.a += self.q * h;
                self.p += pd * h;
                self.b += self.p * h;
                self.r += rd * h;
                self.y += self.r * h;
            }
            if !fbw {
                self.b *= 1.0 - sim * 0.8;
            }
            if self.a.abs() > 35.0 {
                self.lost = simt;
            }
        } else if self.t * 0.5 - self.lost > 1.2 {
            let simt = self.t * 0.5;
            self.a = 0.0;
            self.q = 0.0;
            self.b = 0.0;
            self.p = 0.0;
            self.y = 0.0;
            self.r = 0.0;
            self.lost = -1.0;
            self.next_gust = simt + 1.0;
        }
        self.push_hist(self.a, dt, 1.0 / 30.0, 270);
        self.pose = Pose {
            bank: self.b.clamp(-45.0, 45.0),
            pitch: self.a.clamp(-40.0, 40.0),
            yaw: self.y.clamp(-20.0, 20.0),
            lift: 0.0,
            roll_s: self.da.to_degrees() / 25.0,
            pitch_s: self.de.to_degrees() / 25.0,
            yaw_s: self.dr.to_degrees() / 30.0,
            ..Default::default()
        };
    }

    /// Czas od ostatniego podmuchu (s czasu symulacji).
    pub fn since_gust(&self) -> f32 {
        self.t * 0.5 - self.last_gust
    }

    fn push_hist(&mut self, v: f32, dt: f32, step: f32, max: usize) {
        self.acc += dt;
        while self.acc > step {
            self.acc -= step;
            self.hist.push(v);
            if self.hist.len() > max {
                self.hist.remove(0);
            }
        }
    }

    fn phugoid(&mut self, pr: &Params, dt: f32) {
        let (w, per, z) = phugoid(pr.v_kmh, pr.ld);
        let v = pr.v_kmh / 3.6;
        let sim_dt = dt * (per / PH_VIS_T);
        let st = self.t * per / PH_VIS_T;
        let amp = (self.h * self.h + (self.hd / w).powi(2)).sqrt();
        if amp < 0.25 * PH_A && st - self.kick_at > 1.2 * per {
            self.hd += PH_A * w * 0.9;
            self.kick_at = st;
        }
        for _ in 0..8 {
            let h = sim_dt / 8.0;
            let acc = -2.0 * z * w * self.hd - w * w * self.h;
            self.hd += acc * h;
            self.h += self.hd * h;
        }
        // historia wysokości: 1,6 okresu na całą długość toru
        self.acc += sim_dt;
        let step = 1.6 * per / PH_HIST as f32;
        while self.acc > step {
            self.acc -= step;
            self.hist.push(self.h);
            if self.hist.len() > PH_HIST {
                self.hist.remove(0);
            }
        }
        let gamma = (self.hd / v).atan().to_degrees();
        self.pose = Pose { lift: self.h * PH_KV, pitch: gamma, ..Default::default() };
    }

    /// Czas fugoidy (s symulacji) od ostatniego podmuchu, w okresach.
    pub fn since_kick(&self, pr: &Params) -> f32 {
        let (_, per, _) = phugoid(pr.v_kmh, pr.ld);
        (self.t * per / PH_VIS_T - self.kick_at) / per
    }

    fn lateral(&mut self, pr: &Params, dt: f32) {
        if self.exp != pr.exp {
            self.exp = pr.exp;
            self.phi = 0.0;
            self.p = 0.0;
            self.psi = 0.0;
            self.r = 0.0;
            self.hold = -1.0;
            self.next = self.t + 1.2;
            self.hist.clear();
        }
        let roll = pr.exp == 0;
        let g_eff = pr.g_eff();
        let nb = pr.n_beta();
        if self.hold < 0.0 {
            if self.t > self.next {
                if roll {
                    self.p += 40.0 * self.side;
                } else {
                    self.r += 30.0 * self.side;
                }
                self.side = -self.side;
                self.next = self.t + 8.0;
            }
            for _ in 0..6 {
                let h = dt / 6.0;
                if roll {
                    self.p += (-0.6 * g_eff * self.phi - 1.2 * self.p) * h;
                    self.phi += self.p * h;
                } else {
                    self.r += (-3.0 * nb * self.psi - 1.4 * self.r) * h;
                    self.psi += self.r * h;
                }
            }
            if self.phi.abs() > 45.0 || self.psi.abs() > 40.0 {
                self.hold = self.t;
            }
        } else if self.t - self.hold > 1.5 {
            self.phi = 0.0;
            self.p = 0.0;
            self.psi = 0.0;
            self.r = 0.0;
            self.hold = -1.0;
            self.next = self.t + 1.0;
        }
        let v = if roll { self.phi } else { self.psi };
        self.push_hist(v, dt, 1.0 / 20.0, 240);
        self.pose = Pose { bank: self.phi, yaw: self.psi, ..Default::default() };
    }
}

/// Klucz ujęcia kamery zakładki (zmiana – kamera przelatuje do nowego ujęcia).
pub fn view_key(mode: TlMode, pr: &Params) -> i32 {
    match mode {
        TlMode::Lateral => pr.exp,
        TlMode::Vortex => pr.cam as i32,
        m if m.slice() => pr.dim as i32,
        TlMode::LNav => pr.lview as i32,
        _ => 0,
    }
}

/// Ujęcie (oko, cel) dla klucza ujęcia.
pub fn view_of(mode: TlMode, key: i32) -> Option<(glam::Vec3, glam::Vec3)> {
    use glam::Vec3 as V;
    match (mode, key) {
        (TlMode::Lateral, 1) => Some((V::new(-18.0, 118.0, 30.0), V::new(-18.0, 0.0, -8.0))),
        (TlMode::Lateral, _) => Some((V::new(88.0, 20.0, 12.0), V::new(0.0, 0.0, 7.0))),
        (TlMode::Vortex, 1) => Some((V::new(60.0, 6.0, 150.0), V::new(70.0, -4.0, 0.0))),
        (TlMode::Vortex, 2) => Some((V::new(70.0, 160.0, 8.0), V::new(70.0, 0.0, 0.0))),
        (TlMode::Vortex, 3) => Some((V::new(-4.0, 9.0, 52.0), V::new(10.0, 0.0, 29.0))),
        (TlMode::Vortex, _) => Some((V::new(112.0, 30.0, 82.0), V::new(34.0, -2.0, 0.0))),
        // plaster skrzydła: z boku od końca skrzydła albo (widok 3D) z góry na większy wycinek z silnikiem
        (m, k) if m.slice() => {
            let p = crate::wl::section().pivot;
            Some(match (m, k) {
                (_, 1) => (V::new(p.x - 12.0, p.y + 13.0, p.z + 30.0), V::new(p.x + 1.0, p.y - 0.8, p.z - 2.5)),
                (TlMode::Flaps, _) => (V::new(p.x + 1.4, p.y + 1.4, p.z + 20.0), V::new(p.x + 1.2, p.y - 0.6, p.z)),
                _ => (V::new(p.x + 2.2, p.y + 1.2, p.z + 19.0), V::new(p.x + 1.5, p.y + 0.3, p.z)),
            })
        }
        // obserwator w kokpicie innego samolotu: z lewej burty, z prawej, z przodu, z tyłu; sektory – z góry
        (TlMode::LNav, 0) => Some((V::new(-30.0, 6.0, 170.0), V::new(-2.0, 0.0, 0.0))),
        (TlMode::LNav, 1) => Some((V::new(-30.0, 6.0, -170.0), V::new(-2.0, 0.0, 0.0))),
        (TlMode::LNav, 2) => Some((V::new(-170.0, 6.0, 0.0), V::new(0.0, 0.0, 0.0))),
        (TlMode::LNav, 3) => Some((V::new(170.0, 8.0, 0.0), V::new(0.0, 0.0, 0.0))),
        (TlMode::LNav, _) => Some((V::new(-30.0, 64.0, 50.0), V::new(2.0, -2.0, 0.0))),
        _ => None,
    }
}

/* ======================= masa i wyważenie ======================= */

pub const DOW: f32 = 158000.0;
pub const DOW_F: f32 = 0.30;
pub const PAX_KG: f32 = 95.0;
pub const MZFW: f32 = 223000.0;
pub const MTOW: f32 = 319000.0;
pub const WING_MAX: f32 = 41000.0;
pub const CENTER_MAX: f32 = 43000.0;

/// Strefa kabiny: x od–do, liczba miejsc i klasy (miejsca jak w układzie kabiny A350-1000, 238 foteli).
pub struct Zone {
    pub x0: f32,
    pub x1: f32,
    pub max: usize,
    pub classes: &'static [Class],
}
/// Przód: pierwsza klasa i biznes (6 + 52), tył: premium i ekonomiczna (40 + 140).
pub const FRONT: Zone = Zone { x0: PAX_DOORS[0] + 1.95, x1: PAX_DOORS[1] + 9.3, max: 58, classes: &[Class::First, Class::Business] };
pub const REAR: Zone = Zone { x0: PAX_DOORS[1] + 9.3, x1: PAX_DOORS[3] - 0.8, max: 180, classes: &[Class::Premium, Class::Economy] };
/// Luki bagażowe: x od–do, dopuszczalna masa.
pub const FWD_HOLD: (f32, f32, f32) = (cabin::FWD_HOLD_X.0, cabin::FWD_HOLD_X.1, 25000.0);
pub const AFT_HOLD: (f32, f32, f32) = (cabin::AFT_HOLD_X.0, cabin::AFT_HOLD_X.1, 20000.0);

/// Obwiednia środka ciężkości: [%SCA, masa w t].
pub const ENVELOPE: [(f32, f32); 6] = [(17.0, 150.0), (17.0, 230.0), (21.0, 319.0), (37.0, 319.0), (41.0, 250.0), (41.0, 150.0)];

pub fn inside(poly: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut r = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            r = !r;
        }
        j = i;
    }
    r
}

/// Miejsca w strefie: fotele z układu kabiny, rząd po rzędzie (rozstaw zwężony tam, gdzie zwęża się kadłub).
pub fn seats(z: &Zone) -> Vec<glam::Vec3> {
    let y = crate::model::cabin::FLOOR + 0.9;
    let mut out = Vec::new();
    for r in layout::rows().iter().filter(|r| z.classes.contains(&r.class)) {
        let k = crate::model::cabin::row_k(r.x);
        out.extend(r.zs.iter().map(|&zz| glam::Vec3::new(r.x, y, zz * k)));
    }
    out.truncate(z.max);
    out
}
/// Czy miejsce `i` jest zajęte, gdy w strefie siedzi `n` osób (rozsadzeni równomiernie).
pub fn taken(i: usize, n: usize, max: usize) -> bool {
    (i + 1) * n / max > i * n / max
}

/// Podział paliwa: skrzydła po równo do pełna, reszta do centralnego; ramiona z wypełnionej części.
pub struct FuelSplit {
    pub wing: f32,
    pub center: f32,
    pub fw: f32,
    pub fc: f32,
    pub wing_x: f32,
    pub center_x: f32,
    pub x: f32,
    pub moment: f32,
}
pub fn fuel_split(fuel: f32) -> FuelSplit {
    let wing = fuel.min(2.0 * WING_MAX) / 2.0;
    let center = (fuel - 2.0 * WING_MAX).max(0.0);
    let fw = wing / WING_MAX;
    // zbiornik skrzydłowy wypełniany od kadłuba: odcinki o objętości ~ cięciwa² (skos przesuwa środek do tyłu)
    let n = 28;
    let (r0, r1) = (3.3f32, 25.5f32);
    let seg: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let r = r0 + (r1 - r0) * (i as f32 + 0.5) / n as f32;
            let le = a350::wing_pt(r, 0.15, true);
            let te = a350::wing_pt(r, 0.6, true);
            let c = te.x - le.x;
            (c * c * 0.12, (le.x + te.x) / 2.0)
        })
        .collect();
    let vol: f32 = seg.iter().map(|s| s.0).sum();
    let mut left = fw * vol;
    let (mut vs, mut mx) = (0.0, 0.0);
    for (v, x) in &seg {
        if left <= 0.0 {
            break;
        }
        let take = v.min(left);
        vs += take;
        mx += take * x;
        left -= take;
    }
    let wing_x = if vs > 0.0 { mx / vs } else { seg[0].1 };
    let c0 = a350::wing_pt(r0, 0.15, true).x;
    let c1 = a350::wing_pt(r0, 0.6, true).x;
    let center_x = (c0 + c1) / 2.0;
    let moment = 2.0 * wing * wing_x + center * center_x;
    FuelSplit { wing, center, fw, fc: center / CENTER_MAX, wing_x, center_x, x: if fuel > 0.0 { moment / fuel } else { center_x }, moment }
}

/// Wynik wyważenia.
pub struct Loading {
    pub zfw: f32,
    pub tow: f32,
    pub zfw_x: f32,
    pub tow_x: f32,
    pub zfw_cg: f32,
    pub tow_cg: f32,
    pub ok_z: bool,
    pub ok_t: bool,
    pub trim: f32,
    pub fs: FuelSplit,
    pub pax_f: usize,
    pub pax_r: usize,
    pub cargo_f: f32,
    pub cargo_r: f32,
    pub fuel: f32,
}

pub fn loading(s: &SceneState) -> Loading {
    let pax_f = s.e(EP::PaxF).round().clamp(0.0, FRONT.max as f32) as usize;
    let pax_r = s.e(EP::PaxR).round().clamp(0.0, REAR.max as f32) as usize;
    let cargo_f = s.e(EP::CargoF);
    let cargo_r = s.e(EP::CargoR);
    let fuel = s.e(EP::Load);
    let pax_arm = |z: &Zone, n: usize| {
        let pts: Vec<f32> = seats(z).iter().enumerate().filter(|(i, _)| taken(*i, n, z.max)).map(|(_, p)| p.x).collect();
        if pts.is_empty() { (z.x0 + z.x1) / 2.0 } else { pts.iter().sum::<f32>() / pts.len() as f32 }
    };
    let items = [
        (DOW, mac_x(DOW_F)),
        (pax_f as f32 * PAX_KG, pax_arm(&FRONT, pax_f)),
        (pax_r as f32 * PAX_KG, pax_arm(&REAR, pax_r)),
        (cargo_f, (FWD_HOLD.0 + FWD_HOLD.1) / 2.0),
        (cargo_r, (AFT_HOLD.0 + AFT_HOLD.1) / 2.0),
    ];
    let zfw: f32 = items.iter().map(|i| i.0).sum();
    let zmom: f32 = items.iter().map(|i| i.0 * i.1).sum();
    let fs = fuel_split(fuel);
    let tow = zfw + fuel;
    let zfw_x = zmom / zfw;
    let tow_x = (zmom + fs.moment) / tow;
    let zfw_cg = pct_of(zfw_x);
    let tow_cg = pct_of(tow_x);
    let ok_z = inside(&ENVELOPE, zfw_cg, zfw / 1000.0) && zfw <= MZFW;
    let ok_t = inside(&ENVELOPE, tow_cg, tow / 1000.0) && tow <= MTOW;
    let trim = 2.5 - (tow_cg.clamp(17.0, 41.0) - 17.0) / 24.0 * 5.0;
    Loading { zfw, tow, zfw_x, tow_x, zfw_cg, tow_cg, ok_z, ok_t, trim, fs, pax_f, pax_r, cargo_f, cargo_r, fuel }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_reasonable() {
        let (le, c) = mac();
        assert!(c > 8.0 && c < 12.5, "SCA {c}");
        assert!(le < 0.0 && le > -10.0, "LEMAC {le}");
    }

    #[test]
    fn balance_tail_pushes_down() {
        let b = balance(0.25);
        assert!(b.lt < 0.0 && b.lw > 1.0);
        assert!(b.sm > 0.0);
    }

    #[test]
    fn default_loading_in_envelope() {
        let s = SceneState { plane: Default::default(), night: false, eng: crate::lesson::eng_defaults() };
        let l = loading(&s);
        assert!(l.ok_z && l.ok_t, "ZFW {:.1}% TOW {:.1}%", l.zfw_cg, l.tow_cg);
    }

    #[test]
    fn phugoid_period() {
        let (_, t, _) = phugoid(500.0, 18.0);
        assert!((t - 63.0).abs() < 3.0, "T {t}");
    }
}
