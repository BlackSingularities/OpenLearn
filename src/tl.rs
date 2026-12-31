//! Laboratoria zakładek (jak w dawnej wersji webowej): każda zakładka ma własną małą symulację, która co klatkę
//! ustawia położenie samolotu i wychylenia sterów; nakładka (`ui::lab`) rysuje siły, strugi i ramkę z obliczeniami.
//! Skrzydło: wzór na siłę nośną, spoilery, wiry brzegowe, siły w zakręcie, lotki i przechylanie oraz plaster
//! skrzydła (budowa profilu, opływ, rozkład ciśnienia, przeciągnięcie, klapy i sloty w przekroju). Usterzenie:
//! odchylenie niekorzystne, równowaga momentów, podmuch, fugoida, wznios i statecznik pionowy, masa i wyważenie.
//! Podwozie: amortyzator, hamulce i autobrake, zawracanie. Światła: pozycyjne, beacon i stroboskopy, lądowanie
//! nocą, zjazd z pasa, reflektor skrzydła, logo.

use crate::lesson::{SceneState, EP};
use crate::model::a320;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TlMode {
    /// Usterzenie: odchylenie niekorzystne, równowaga momentów, podmuch, fugoida, wznios i statecznik, masa.
    Adverse,
    Balance,
    Gust,
    Phugoid,
    Lateral,
    Mass,
    /// Skrzydło: wzór na siłę nośną, spoilery, wiry brzegowe, siły w zakręcie.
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
    /// Światła: pozycyjne, beacon i stroboskopy, lądowanie nocą, zjazd z pasa, reflektor skrzydła, logo.
    LNav,
    LAnti,
    LLand,
    LTaxi,
    LWing,
    LLogo,
    /// APU: rozruch, przepływ, prąd i powietrze dla samolotu, wyłączanie i zabezpieczenia.
    Apu(crate::ap::ApMode),
    /// Kadłub: ciśnienie i klimatyzacja, dekompresja (przebiegi etapami).
    Fus(crate::fu::FusMode),
    /// Drzwi (przebiegi etapami): otwieranie, uzbrajanie, zjeżdżalnia, wyjście nad skrzydłem, ewakuacja, ciśnienie.
    Door(crate::dr::DoorMode),
    /// Radar pogodowy: przemiatanie anteny w locie, podejście przez uskok wiatru.
    Wx(crate::wx::WxMode),
    /// Rejestratory lotu (przebiegi etapami): budowa, próby wytrzymałości, poszukiwania.
    Rec(crate::rc::RecMode),
    /// Elektryka (przebiegi etapami): zasilanie z płyty, APU, generatory silników, szyny, RAT.
    Elec(crate::el::ElMode),
    /// Kokpit (przebiegi etapami): ND, ECAM – rozruch i pożar silnika, FCU.
    Ck(crate::ck::CkMode),
}

impl TlMode {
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
pub const FWD_LIM: f32 = 0.17;
pub const AFT_LIM: f32 = 0.40;

/// Sposoby sterowania przy wychyleniu lotek: nazwa, udział odchylenia niekorzystnego, ster kierunku, opis.
pub struct YawMode {
    pub name: &'static str,
    pub adverse: f32,
    pub rudder: bool,
    pub note: &'static str,
}
pub const YAW_MODES: [YawMode; 3] = [
    YawMode { name: "same lotki", adverse: 1.0, rudder: false, note: "Opuszczona lotka zwiększa siłę nośną, ale też opór. Unoszące się skrzydło „hamuje”, więc nos ucieka w przeciwną stronę niż zakręt." },
    YawMode { name: "lotki różnicowe / spoilery", adverse: 0.35, rudder: false, note: "Lotka idąca w górę wychyla się bardziej, a w A320 pomagają jej spoilery 2–5 na opadającym skrzydle – dokładają oporu po tej stronie. Uciekanie nosa w złą stronę maleje, ale nie znika." },
    YawMode { name: "lotki + ster kierunku", adverse: 0.0, rudder: true, note: "Ster kierunku wychyla się w stronę zakrętu i równoważy moment odchylający – lot jest skoordynowany, kulka w środku. W A320 robią to same komputery sterowania (FAC) – pilot nie musi naciskać pedału." },
];
pub const YAW_MODE_OPTS: &[(&str, f32)] = &[("same lotki", 0.0), ("lotki różnicowe / spoilery", 1.0), ("lotki + ster kierunku", 2.0)];

/// Układy skrzydła: nazwa, dodatek do wzniosu efektywnego (°).
pub const LAYOUTS: [(&str, f32); 3] = [("dolnopłat", -3.0), ("średniopłat", 0.0), ("górnopłat", 3.0)];
pub const LAYOUT_OPTS: &[(&str, f32)] = &[("dolnopłat", 0.0), ("średniopłat", 1.0), ("górnopłat", 2.0)];
pub const EXP_OPTS: &[(&str, f32)] = &[("przechylenie – wznios", 0.0), ("odchylenie – statecznik", 1.0)];

/// Średnia cięciwa aerodynamiczna skrzydła: (x krawędzi natarcia, długość).
pub fn mac() -> (f32, f32) {
    // całe skrzydło razem z częścią w kadłubie (krawędzie przedłużone do osi samolotu)
    let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
    let n = 400;
    for i in 0..n {
        let z = (i as f32 + 0.5) / n as f32 * a320::WING_TIP;
        let (le, te) = (a320::wing_chord(z, 0.0).x, a320::wing_chord(z, 1.0).x);
        let ch = te - le;
        a += ch;
        b += ch * ch;
        c += ch * le;
    }
    (c / a, b / a)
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
    a320::htp_pt(2.5, 0.25, 0.0)
}
pub fn vtp_ac() -> glam::Vec3 {
    a320::fin_pt(8.5, 0.3, 0.0)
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
    /// Spoilery i klapy (0–1 jak w modelu) i samolot na ziemi.
    pub spoil: f32,
    pub flaps: f32,
    pub ground: bool,
    /// Oś obrotu samolotu (domyślnie środek ciężkości).
    pub pivot: Option<glam::Vec3>,
    pub thrust: Option<f32>,
    /// Podwozie: ugięcie amortyzatorów względem postoju (m, dodatnie – mocniej ugięte), skręt kół przednich (−1…1).
    pub stroke: f32,
    pub stroke_nose: f32,
    pub steer: f32,
    /// Światła: pozycyjne, beacon, stroboskopy, lądowania, kołowania; logo, reflektory skrzydła, zjazdu z pasa;
    /// widoczne sektory pozycyjnych (czerwone, zielone, białe).
    pub lights: Option<[bool; 5]>,
    pub extra: Option<[bool; 3]>,
    pub nav_vis: Option<[bool; 3]>,
    /// Lotnisko pod samolotem: położenie w układzie pasa (u, v w m), kurs (rad), wysokość nad ziemią (m).
    pub apt: Option<[f32; 4]>,
    /// Drzwi, zjeżdżalnie i wyjścia; praca silników (0 – wyłączone).
    pub doors: Option<crate::model::a320_doors::Doors>,
    pub run: Option<f32>,
    /// APU: obrót wirnika, klapa wlotu, zawór upustowy; obroty (0–1, AVAIL – 1).
    pub apu: Option<[f32; 3]>,
    pub apu_n: f32,
    /// Zawór wylotowy kabiny (0–1) i maski tlenowe (0–1).
    pub ofv: Option<f32>,
    pub masks: f32,
    /// Laboratorium załadunku: drzwi ładowni (0–1), kontenery i podnośniki.
    pub cargo_door: Option<f32>,
    pub loading: Option<crate::model::a320_hold::Loading>,
    /// Antena radaru: kąt przemiatania i pochylenie (°).
    pub radar: Option<[f32; 2]>,
    /// Stół z rejestratorem (`rc::pose`).
    pub rec: Option<[f32; 6]>,
    /// Wózek GPU, wtyczka i RAT (`el::pose`).
    pub elec: Option<[f32; 4]>,
    /// Pokrętła i dźwigienki kokpitu (`ck::state`).
    pub ck: Option<crate::model::a320_cockpit::Knobs>,
}

/// Stan małych symulacji (zerowany przy zmianie zakładki).
#[derive(Clone, Debug, Default)]
pub struct Sim {
    pub mode: Option<TlMode>,
    pub t: f32,
    pub pose: Pose,
    /// Przechylanie: przechylenie (°), prędkość przechylania (°/s), wychylenie lotek (−1…1).
    pub b: f32,
    pub p: f32,
    pub da: f32,
    /// Zakręt: kurs (°); wzór na siłę nośną: uniesienie samolotu (m); klapy dojeżdżające do konfiguracji.
    pub hdg: f32,
    lift_s: f32,
    pub th: f32,
    /// Ujęcie kamery zależne od ustawień zakładki (np. ujęcie wirów, widok 3D wycinka).
    pub view_key: i32,
    /// Radar: klucz ustawień podejścia (zmiana – przebieg od nowa).
    pub wx_key: i32,
    /// Opływ plastra skrzydła: cząstki i linie czasu.
    pub flow: crate::wl::Flow,
    // odchylenie niekorzystne
    pub yaw_cur: f32,
    // podmuch: pochylenie, odchylenie i ich prędkości (przechylenie i jego prędkość – b, p), wychylenia sterów (rad)
    pub a: f32,
    pub q: f32,
    pub y: f32,
    pub r: f32,
    pub de: f32,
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
    // podwozie: dobieg, klucz ustawień (zmiana – od nowa), postój po zawróceniu
    pub roll: crate::gl::Roll,
    pub key: i32,
    pub wait: f32,
    /// APU: symulacja silnika pomocniczego i scenariusz załogi.
    pub apu: crate::ap::ApuSim,
}

/// Parametry zakładki z suwaków.
pub struct Params {
    pub ail: f32,
    pub yaw_mode: usize,
    pub cg: f32,
    pub fbw: bool,
    pub ld: f32,
    pub exp: i32,
    pub dih: f32,
    pub layout: usize,
    pub fin: f32,
    pub v_kmh: f32,
    pub h: f32,
    pub cl: f32,
    pub mass: f32,
    pub bank: f32,
    pub use_: usize,
    pub fence: bool,
    pub follower: bool,
    pub cam: usize,
    pub alpha: f32,
    pub time_lines: bool,
    pub pressure: bool,
    pub labels: bool,
    /// Widok 3D większego wycinka skrzydła, konfiguracja klap, sidestick w bok.
    pub dim: bool,
    pub cfg: usize,
    pub stick: f32,
    /// Profil NACA do porównania (0 – bez porównania, 1–4 – `wl::NACA`).
    pub profile: usize,
    /// Podwozie: lądowanie (animacja), obciążenie goleni (ułamek ciężaru), autobrake, skręt koła przedniego (°),
    /// nawierzchnia, przewidywany tor.
    pub land: bool,
    pub load: f32,
    pub ab: usize,
    pub tiller: f32,
    pub lvl: usize,
    pub hint: bool,
    /// Światła: samolot przed obserwatorem, w powietrzu, lód na krawędzi natarcia, śnieg.
    pub lview: usize,
    pub lair: bool,
    pub ice: bool,
    pub snow: bool,
    /// APU: pobór prądu (kVA), usterka przy wyłączaniu.
    pub ap_load: f32,
    pub ap_fault: usize,
    /// Radar: pochylenie anteny (°), zasięg ND (NM), PWS włączony.
    pub tilt: f32,
    pub wrange: f32,
    pub pws_on: bool,
}

impl Params {
    pub fn of(s: &SceneState) -> Self {
        Self {
            ail: s.e(EP::Ail),
            yaw_mode: (s.e(EP::YawMode).round() as usize).min(2),
            cg: s.e(EP::Cg),
            fbw: s.on(EP::Fbw),
            ld: s.e(EP::Ld).max(1.0),
            exp: s.e(EP::Exp).round() as i32,
            dih: s.e(EP::Dih),
            layout: (s.e(EP::Layout).round() as usize).min(2),
            fin: s.e(EP::Fin),
            v_kmh: s.e(EP::Vel).max(100.0),
            h: s.e(EP::WHeight),
            cl: s.e(EP::WCl).max(0.05),
            mass: s.e(EP::WMass),
            bank: s.e(EP::WBank),
            use_: (s.e(EP::WUse).round() as usize).min(2),
            fence: s.on(EP::Fence),
            follower: s.on(EP::WFollow),
            cam: (s.e(EP::WCam).round() as usize).min(3),
            alpha: s.e(EP::WAlpha),
            time_lines: s.on(EP::WView),
            pressure: s.on(EP::WPress),
            labels: s.on(EP::WLabels),
            dim: s.on(EP::WDim),
            cfg: (s.e(EP::WCfg).round() as usize).min(3),
            stick: s.e(EP::WStick).clamp(-1.0, 1.0),
            profile: (s.e(EP::WProfile).round() as usize).min(crate::wl::NACA.len()),
            land: s.on(EP::GLand),
            load: s.e(EP::GLoad) / 100.0,
            ab: (s.e(EP::GAb).round() as usize).min(crate::gl::AUTOBRAKE.len() - 1),
            tiller: s.e(EP::GTiller),
            lvl: (s.e(EP::GLvl).round() as usize).min(crate::gl::LEVELS.len() - 1),
            hint: s.on(EP::GHint),
            lview: (s.e(EP::LView).round() as usize).min(4),
            lair: s.on(EP::LAir),
            ice: s.on(EP::LIce),
            snow: s.on(EP::LSnow),
            ap_load: s.e(EP::ApLoad).clamp(0.0, crate::ap::GEN_KVA),
            ap_fault: (s.e(EP::ApFault).round() as usize).min(4),
            tilt: s.e(EP::Tilt),
            wrange: s.e(EP::WRange).clamp(10.0, 160.0),
            pws_on: s.on(EP::PwsOn),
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
pub const PH_KV: f32 = 0.05;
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
        let dt = dt.min(0.05);
        self.t += dt;
        self.view_key = match mode {
            // drzwi: każdy etap ma własne ujęcie
            TlMode::Door(m) => crate::dr::stage_now(m, self.t),
            TlMode::Fus(m) => crate::fu::stage_now(m, self.t),
            TlMode::Rec(m) => crate::rc::stage_now(m, self.t),
            TlMode::Elec(m) => crate::el::stage_now(m, self.t),
            // kokpit: ujęcie zmienia się także w środku etapu (przycisk, potem ekran)
            TlMode::Ck(m) => crate::ck::shot(m, crate::ck::clock(m, self.t)).0,
            _ => view_key(mode, pr),
        };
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
            TlMode::Shock => self.shock(pr, dt),
            TlMode::Brakes => self.brakes(pr, dt),
            TlMode::Steer => self.steer(pr, dt),
            TlMode::LNav => {
                let vis = match pr.lview {
                    0 => [true, false, false],
                    1 => [false, true, false],
                    2 => [true, true, false],
                    3 => [false, false, true],
                    _ => [true; 3],
                };
                self.pose = Pose { lights: Some([true, true, true, false, false]), extra: Some([false; 3]), nav_vis: Some(vis), thrust: Some(0.6), ..Default::default() };
            }
            TlMode::LAnti => {
                // STROBE w położeniu AUTO: błyska dopiero w powietrzu
                self.pose = Pose { ground: !pr.lair, lights: Some([true, true, pr.lair, false, !pr.lair]), extra: Some([!pr.lair, false, false]), thrust: Some(if pr.lair { 0.6 } else { 0.2 }), ..Default::default() };
            }
            TlMode::Apu(am) => {
                use crate::ap::ApMode;
                // zmiana usterki – scenariusz od nowa
                let key = am as i32 * 10 + pr.ap_fault as i32;
                if self.apu.key != key {
                    self.apu.preset(am != ApMode::Start, am == ApMode::Stop, key);
                }
                self.apu.step(am, pr.ap_fault, pr.ap_load, am != ApMode::Flow, dt);
                let a = &self.apu;
                let eng = a.eng_start > 0.0;
                self.pose = Pose {
                    ground: true,
                    apu: Some([a.rot, a.flap, a.valve]),
                    apu_n: (a.n / 100.0).min(1.0),
                    run: Some(if eng { 1.0 } else { 0.0 }),
                    thrust: Some(0.0),
                    lights: Some([true, a.n > 5.0 || eng, false, false, false]),
                    ..Default::default()
                };
            }
            TlMode::Fus(m) => {
                use crate::fu::FusMode;
                let t = crate::fu::clock(m, self.t);
                self.pose = match m {
                    FusMode::Press => {
                        let p = crate::fu::press(t);
                        Pose { pitch: p.pitch, ofv: Some(p.valve), run: Some(1.0), thrust: Some(if p.vs < -100.0 { 0.15 } else { 0.7 }), lights: Some([true, true, !p.ground, false, false]), ..Default::default() }
                    }
                    FusMode::Decomp => {
                        let d = crate::fu::decomp(t);
                        Pose { pitch: d.pitch, bank: d.bank, spoil: d.spoilers, ofv: Some(0.0), masks: d.masks, run: Some(1.0), thrust: Some(if d.idle { 0.05 } else { 0.7 }), lights: Some([true, true, true, false, false]), ..Default::default() }
                    }
                    FusMode::Water => {
                        let w = crate::fu::water(t);
                        let air = !w.ground;
                        Pose { ground: w.ground, pitch: if air && w.alt < crate::fu::CRZ - 10.0 { 2.5 } else { 0.0 }, ofv: Some(if air { 0.2 } else { 1.0 }), run: Some(if air { 1.0 } else { 0.0 }), thrust: Some(if air { 0.6 } else { 0.0 }), lights: Some([true, air, air, false, false]), ..Default::default() }
                    }
                    FusMode::Cargo => {
                        let (door, l) = crate::fu::cargo(t);
                        Pose { ground: true, run: Some(0.0), thrust: Some(0.0), cargo_door: Some(door), loading: Some(l), lights: Some([true, false, false, false, false]), ..Default::default() }
                    }
                    FusMode::Fire => {
                        let f = crate::fu::fire(t);
                        let air = !f.ground;
                        Pose { ground: f.ground, pitch: 0.0, ofv: Some(if air { 0.2 } else { 1.0 }), run: Some(1.0), thrust: Some(if air { if f.alt < crate::fu::CRZ - 10.0 { 0.1 } else { 0.6 } } else { 0.05 }), lights: Some([true, true, air, false, false]), ..Default::default() }
                    }
                };
            }
            TlMode::Wx(m) => {
                use crate::wx::WxMode;
                // przełączenie PWS – podejście od nowa
                let key = 1 + pr.pws_on as i32;
                if m == WxMode::Pws && self.wx_key != key {
                    self.wx_key = key;
                    self.t = 0.0;
                }
                self.pose = match m {
                    WxMode::Scan => Pose { radar: Some([crate::wx::sweep(self.t), pr.tilt]), run: Some(1.0), thrust: Some(0.6), lights: Some([true, true, true, false, false]), ..Default::default() },
                    WxMode::Pws => {
                        let a = crate::wx::approach(self.t, pr.pws_on);
                        Pose {
                            pitch: a.pitch,
                            flaps: 1.0,
                            radar: Some([crate::wx::sweep(self.t), -1.0]),
                            run: Some(1.0),
                            thrust: Some(if a.ga { 1.0 } else { 0.35 }),
                            lights: Some([true, true, true, true, false]),
                            ..Default::default()
                        }
                    }
                };
            }
            TlMode::Rec(m) => {
                let s = crate::rc::state(m, crate::rc::clock(m, self.t));
                let air = crate::rc::flight(m);
                self.pose = Pose {
                    ground: !air,
                    rec: crate::rc::pose(m, &s),
                    run: Some(if air { 1.0 } else { 0.0 }),
                    thrust: Some(if air { 0.6 } else { 0.0 }),
                    lights: Some([true, air, air, false, false]),
                    ..Default::default()
                };
            }
            TlMode::Elec(m) => {
                let s = crate::el::state(m, crate::el::clock(m, self.t));
                let ok = s.gen1 || s.gen2;
                self.pose = Pose {
                    ground: !s.flight,
                    elec: Some(crate::el::pose(&s)),
                    run: Some(s.run),
                    thrust: Some(if s.flight && ok { 0.55 } else { 0.0 }),
                    apu: Some([s.apu_rot, (s.apu_n * 3.0).min(1.0), if s.apu_bleed { 1.0 } else { 0.0 }]),
                    apu_n: s.apu_n,
                    lights: Some([s.dc_bat, s.run > 0.1 || s.flight, s.flight, false, false]),
                    ..Default::default()
                };
            }
            TlMode::Ck(m) => {
                let s = crate::ck::state(m, crate::ck::clock(m, self.t));
                let air = crate::ck::flight(m);
                self.pose = Pose {
                    ground: !air,
                    bank: if air { s.bank } else { 0.0 },
                    pitch: if air { s.pitch } else { 0.0 },
                    ck: Some(s.knobs),
                    run: Some((s.n1[1].max(s.n1[0]) / 20.0).min(1.0)),
                    thrust: Some(if air { 0.6 } else { 0.0 }),
                    apu: None,
                    apu_n: if air { 0.0 } else { 1.0 },
                    lights: Some([true, true, air, false, false]),
                    ..Default::default()
                };
            }
            TlMode::Door(m) => {
                let t = crate::dr::clock(m, self.t);
                let sc = crate::dr::state(m, t);
                let air = crate::dr::flight(m);
                self.pose = Pose {
                    ground: !air,
                    doors: Some(sc.d),
                    run: Some(if air { 1.0 } else { 0.0 }),
                    thrust: Some(if air { 0.6 } else { 0.0 }),
                    lights: Some([true, air, air, false, false]),
                    extra: Some([air, false, false]),
                    ..Default::default()
                };
            }
            TlMode::LLand => self.night_landing(),
            TlMode::LTaxi => self.exit_taxi(dt),
            TlMode::LWing => {
                let on = crate::ll::light_on(self.t);
                self.pose = Pose { lights: Some([true, true, true, false, false]), extra: Some([false, on, false]), thrust: Some(0.6), ..Default::default() };
            }
            TlMode::LLogo => {
                let on = crate::ll::light_on(self.t);
                self.pose = Pose { ground: true, lights: Some([on, true, false, false, false]), extra: Some([on, false, false]), thrust: Some(0.2), ..Default::default() };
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
                self.pose = Pose { bank: pr.bank, ..Default::default() };
            }
            TlMode::Spoiler => {
                // hamulce w locie (25°), po przyziemieniu (50°), pomoc lotkom – przechylanie w prawo
                let (sp, roll, ground) = match pr.use_ {
                    0 => (0.5, 0.0, false),
                    1 => (1.0, 0.0, true),
                    _ => (0.0, 0.3, false),
                };
                self.pose = Pose { spoil: sp, roll_s: roll, ground, flaps: if ground { 1.0 } else { 0.0 }, thrust: Some(if pr.use_ == 2 { 0.6 } else { 0.2 }), ..Default::default() };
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

    /// Amortyzator: lądowanie w pętli albo obciążenie z suwaka. Samolot obraca się wokół styku kół głównych.
    fn shock(&mut self, pr: &Params, dt: f32) {
        use crate::gl;
        let tc = self.t % gl::LAND_CYCLE;
        let (h, l, pitch, _) = if pr.land { gl::landing(tc) } else { (0.0, pr.load, 0.0, 0.0) };
        self.push_hist(l, dt, 1.0 / 60.0, 300);
        let (s, _) = gl::shock(l);
        let rel = s - gl::STROKE_STATIC;
        let nose_on = pitch < 0.2;
        // lotnisko: przyziemienie ok. 350 m za progiem, samolot jedzie po pasie
        let u = if pr.land { gl::U_TD - gl::V_TD * gl::T_TD + gl::landing_dist(tc) } else { 1500.0 };
        self.pose = Pose {
            ground: true,
            lift: h - rel,
            pitch,
            stroke: rel,
            stroke_nose: if nose_on { rel * gl::NOSE_K } else { -gl::STROKE_STATIC * gl::NOSE_K },
            pivot: Some(glam::Vec3::new(gl::mlg_x(), a320::GROUND, 0.0)),
            spoil: if pr.land && tc > gl::T_TD + 0.8 { 1.0 } else { 0.0 },
            flaps: 1.0,
            thrust: Some(0.15),
            apt: Some([u, 0.0, 0.0, 0.0]),
            ..Default::default()
        };
    }

    /// Dobieg po pasie z hamowaniem; tarcze się nagrzewają, po zatrzymaniu – od nowa.
    fn brakes(&mut self, pr: &Params, dt: f32) {
        use crate::gl;
        let key = pr.ab as i32;
        if self.roll.v == 0.0 && self.roll.t == 0.0 || key != self.key {
            self.key = key;
            self.roll.reset();
            self.hist.clear();
        }
        self.roll.step(gl::AUTOBRAKE[pr.ab].1, dt);
        let v = self.roll.v;
        self.push_hist(v, dt, 0.25, 400);
        let r = self.roll;
        self.pose = Pose {
            ground: true,
            spoil: if r.t > 1.0 && r.v > 4.0 { 1.0 } else { 0.0 },
            flaps: 1.0,
            thrust: Some(0.1),
            apt: Some([gl::U_TD + r.dist, 0.0, 0.0, 0.0]),
            ..Default::default()
        };
    }

    /// Zawracanie: obrót wokół środka zakrętu aż do pełnego obrotu albo do zjechania koła z nawierzchni.
    fn steer(&mut self, pr: &Params, dt: f32) {
        use crate::gl;
        let key = (pr.tiller.round() as i32) * 10 + pr.lvl as i32;
        if key != self.key {
            self.key = key;
            self.th = 0.0;
            self.wait = 0.0;
        }
        let sign = if pr.tiller >= 0.0 { 1.0 } else { -1.0 };
        let mut yaw = 0.0;
        let mut pivot = None;
        if let Some(u) = gl::u_turn(pr.tiller) {
            let limit = gl::first_off(&u, gl::LEVELS[pr.lvl].1).map(|o| o.0).unwrap_or(std::f32::consts::PI);
            if self.th < limit {
                self.th = (self.th + dt * gl::TURN_V * gl::TURN_K / u.r.nose).min(limit);
            } else {
                self.wait += dt;
                if self.wait > 2.5 {
                    self.th = 0.0;
                    self.wait = 0.0;
                }
            }
            yaw = self.th * sign;
            pivot = Some(glam::Vec3::new(gl::turn_x(), a320::GROUND, u.r.rc * sign));
        }
        self.pose = Pose { ground: true, yaw: yaw.to_degrees(), pivot, steer: (pr.tiller / gl::STEER_MAX).clamp(-1.0, 1.0), thrust: Some(0.2), ..Default::default() };
    }

    /// Lądowanie nocą: podejście, przyziemienie i dobieg na prawdziwym pasie.
    fn night_landing(&mut self) {
        let s = crate::ll::approach(self.t % crate::ll::LAND_CYCLE);
        self.pose = Pose {
            ground: s.h <= 0.0,
            pitch: s.pitch,
            pivot: Some(glam::Vec3::new(crate::gl::mlg_x(), a320::GROUND, 0.0)),
            flaps: 1.0,
            spoil: if s.h <= 0.0 && s.v > 12.0 { 1.0 } else { 0.0 },
            lights: Some([true, true, true, s.landing, s.taxi]),
            extra: Some([true, false, !s.landing]),
            thrust: Some(if s.h > 0.0 { 0.35 } else { 0.15 }),
            // samolot zostaje w środku sceny, a pas opada i przesuwa się pod nim
            apt: Some([s.d - crate::ll::d_threshold(), 0.0, 0.0, s.h.max(0.0)]),
            ..Default::default()
        };
    }

    /// Zjazd z pasa szybkim zjazdem na drogę kołowania; reflektory zjazdu gasną po opuszczeniu pasa.
    fn exit_taxi(&mut self, dt: f32) {
        use crate::flight::{path_at, path_len, ROLLOUT};
        use crate::ll::{EXIT_D0, EXIT_HOLD, EXIT_OFF_V, EXIT_V};
        let len = path_len(&ROLLOUT) - 5.0;
        if self.th == 0.0 {
            self.th = EXIT_D0;
        }
        if self.th < len {
            self.th = (self.th + EXIT_V * dt).min(len);
        } else {
            self.wait += dt;
            if self.wait > EXIT_HOLD {
                self.wait = 0.0;
                self.th = EXIT_D0;
            }
        }
        let (uv, h, turn) = path_at(&ROLLOUT, self.th);
        let on_runway = uv[1] > EXIT_OFF_V;
        self.pose = Pose {
            ground: true,
            steer: turn * 0.5,
            lights: Some([true, true, on_runway, false, true]),
            extra: Some([true, false, on_runway]),
            thrust: Some(0.2),
            apt: Some([uv[0], uv[1], h, 0.0]),
            ..Default::default()
        };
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


/// Klucz ujęcia kamery: zmiana ustawienia, które wymaga innego ujęcia.
pub fn view_key(mode: TlMode, pr: &Params) -> i32 {
    match mode {
        TlMode::Lateral => pr.exp,
        TlMode::LNav => pr.lview as i32,
        TlMode::Vortex => pr.cam as i32,
        m if m.slice() => pr.dim as i32,
        _ => 0,
    }
}

/// Ujęcie (oko, cel) dla klucza ujęcia.
pub fn view_of(mode: TlMode, key: i32) -> Option<(glam::Vec3, glam::Vec3)> {
    use glam::Vec3 as V;
    match (mode, key) {
        // światła pozycyjne: obserwator po lewej, po prawej, z przodu, z tyłu albo widok z góry na sektory
        (TlMode::LNav, 0) => Some((V::new(-12.0, 2.5, 62.0), V::new(-1.0, 0.0, 0.0))),
        (TlMode::LNav, 1) => Some((V::new(-12.0, 2.5, -62.0), V::new(-1.0, 0.0, 0.0))),
        (TlMode::LNav, 2) => Some((V::new(-62.0, 2.5, 0.0), V::new(0.0, 0.0, 0.0))),
        (TlMode::LNav, 3) => Some((V::new(62.0, 3.5, 0.0), V::new(0.0, 0.0, 0.0))),
        (TlMode::LNav, _) => Some((V::new(-12.0, 36.0, 26.0), V::new(1.0, -2.0, 0.0))),
        (TlMode::Lateral, 1) => Some((V::new(-10.0, 66.0, 16.0), V::new(-10.0, 0.0, -4.0))),
        (TlMode::Lateral, _) => Some((V::new(50.0, 11.0, 7.0), V::new(0.0, 0.0, 4.0))),
        (TlMode::Vortex, 1) => Some((V::new(32.0, 4.0, 82.0), V::new(38.0, -3.0, 0.0))),
        (TlMode::Vortex, 2) => Some((V::new(38.0, 88.0, 6.0), V::new(38.0, 0.0, 0.0))),
        (TlMode::Vortex, 3) => Some((V::new(-2.0, 5.0, 28.0), V::new(5.0, 0.3, 15.5))),
        (TlMode::Vortex, _) => Some((V::new(62.0, 17.0, 46.0), V::new(18.0, -1.5, 0.0))),
        // plaster skrzydła: z boku od końca skrzydła albo (widok 3D) z góry na większy wycinek z silnikiem
        (m, k) if m.slice() => {
            let p = crate::wl::section().pivot;
            Some(match (m, k) {
                (_, 1) => (V::new(p.x - 4.0, p.y + 4.5, p.z + 9.0), V::new(p.x + 0.3, p.y - 0.3, p.z - 2.5)),
                (TlMode::Flaps, _) => (V::new(p.x + 0.4, p.y + 0.5, p.z + 6.2), V::new(p.x + 0.3, p.y - 0.25, p.z)),
                _ => (V::new(p.x + 0.4, p.y + 0.4, p.z + 5.6), V::new(p.x + 0.1, p.y + 0.1, p.z)),
            })
        }
        _ => None,
    }
}

/// Punkt wewnątrz wielokąta (x, y).
pub fn inside(poly: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut r = false;
    let n = poly.len();
    if n == 0 {
        return false;
    }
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

/* ======================= masa i wyważenie ======================= */

/// Masa operacyjna pustego samolotu z załogą i jej środek ciężkości (ułamek SCA), pasażer z bagażem.
pub const DOW: f32 = 42600.0;
pub const DOW_F: f32 = 0.28;
pub const PAX_KG: f32 = 95.0;
/// Największe masy A320ceo: bez paliwa i startowa.
pub const MZFW: f32 = 62500.0;
pub const MTOW: f32 = 78000.0;
/// Zbiorniki: jedno skrzydło (wewnętrzny i zewnętrzny razem) i centralny (kg).
pub const WING_MAX: f32 = 6250.0;
pub const CENTER_MAX: f32 = 6500.0;

/// Strefa kabiny: rzędy od – do (bez końca), największa liczba pasażerów.
pub struct Zone {
    pub rows: (usize, usize),
    pub max: usize,
}
pub const FRONT: Zone = Zone { rows: (0, 12), max: 72 };
pub const REAR: Zone = Zone { rows: (12, 30), max: 108 };

impl Zone {
    /// Początek i koniec strefy wzdłuż kadłuba (układ programu).
    pub fn span(&self) -> (f32, f32) {
        let x = |r: usize| a320::pt(crate::model::a320_cabin::ROWS[r.min(29)] - 0.8, 0.0, 0.0).x;
        (x(self.rows.0), x(self.rows.1 - 1) + 0.8)
    }
}

/// Ładownie: od – do (układ programu) i największy ładunek (kg).
pub fn fwd_hold() -> (f32, f32, f32) {
    let h = crate::model::a320_cabin::HOLDS[0];
    (a320::pt(h.0, 0.0, 0.0).x, a320::pt(h.1, 0.0, 0.0).x, 3400.0)
}
pub fn aft_hold() -> (f32, f32, f32) {
    let h = crate::model::a320_cabin::HOLDS[1];
    (a320::pt(h.0, 0.0, 0.0).x, a320::pt(h.1, 0.0, 0.0).x, 4500.0)
}

/// Obwiednia środka ciężkości (% SCA, masa w t) – przybliżona dla A320ceo.
pub const ENVELOPE: [(f32, f32); 6] = [(17.0, 40.0), (17.0, 55.0), (22.0, 78.0), (37.0, 78.0), (41.0, 66.0), (41.0, 40.0)];

/// Fotele strefy: środki siedzisk, sześć w rzędzie (układ programu).
pub fn seats(z: &Zone) -> Vec<glam::Vec3> {
    use crate::model::a320_cabin::{FLOOR, ROWS};
    let y = FLOOR + 0.9;
    let mut out = Vec::new();
    for &x in &ROWS[z.rows.0..z.rows.1] {
        for zz in [-1.49f32, -0.99, -0.49, 0.49, 0.99, 1.49] {
            out.push(a320::pt(x - 0.35, y, zz));
        }
    }
    out.truncate(z.max);
    out
}
/// Fotel `i` zajęty przy `n` pasażerach na `max` miejsc (rozłożeni równo po strefie).
pub fn taken(i: usize, n: usize, max: usize) -> bool {
    (i + 1) * n / max > i * n / max
}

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
/// Paliwo: najpierw zbiorniki w skrzydłach (od kadłuba ku końcom), nadmiar do centralnego.
pub fn fuel_split(fuel: f32) -> FuelSplit {
    let wing = fuel.min(2.0 * WING_MAX) / 2.0;
    let center = (fuel - 2.0 * WING_MAX).max(0.0);
    let fw = wing / WING_MAX;
    let n = 28;
    let (r0, r1) = (2.0f32, 15.6f32);
    let seg: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let r = r0 + (r1 - r0) * (i as f32 + 0.5) / n as f32;
            let le = a320::wing_pt(r, 0.15, true);
            let te = a320::wing_pt(r, 0.6, true);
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
    let center_x = (a320::wing_pt(0.5, 0.15, true).x + a320::wing_pt(0.5, 0.6, true).x) / 2.0;
    let moment = 2.0 * wing * wing_x + center * center_x;
    FuelSplit { wing, center, fw, fc: center / CENTER_MAX, wing_x, center_x, x: if fuel > 0.0 { moment / fuel } else { center_x }, moment }
}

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

/// Arkusz załadunkowy: masy, środki ciężkości bez paliwa i na starcie, trymer do startu.
pub fn loading(s: &SceneState) -> Loading {
    let pax_f = s.e(EP::PaxF).round().clamp(0.0, FRONT.max as f32) as usize;
    let pax_r = s.e(EP::PaxR).round().clamp(0.0, REAR.max as f32) as usize;
    let cargo_f = s.e(EP::CargoF);
    let cargo_r = s.e(EP::CargoR);
    let fuel = s.e(EP::MFuel);
    let pax_arm = |z: &Zone, n: usize| {
        let pts: Vec<f32> = seats(z).iter().enumerate().filter(|(i, _)| taken(*i, n, z.max)).map(|(_, p)| p.x).collect();
        let (x0, x1) = z.span();
        if pts.is_empty() { (x0 + x1) / 2.0 } else { pts.iter().sum::<f32>() / pts.len() as f32 }
    };
    let (fh, ah) = (fwd_hold(), aft_hold());
    let items = [
        (DOW, mac_x(DOW_F)),
        (pax_f as f32 * PAX_KG, pax_arm(&FRONT, pax_f)),
        (pax_r as f32 * PAX_KG, pax_arm(&REAR, pax_r)),
        (cargo_f, (fh.0 + fh.1) / 2.0),
        (cargo_r, (ah.0 + ah.1) / 2.0),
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
        assert!(c > 3.6 && c < 4.9, "SCA {c}");
        let cg = crate::ui::lab::CG.x;
        assert!(cg > le && cg < le + c, "SC {cg} poza SCA ({le}, {c})");
    }

    #[test]
    fn balance_tail_pushes_down() {
        let b = balance(0.25);
        assert!(b.lt < 0.0 && b.lw > 1.0, "{} {}", b.lw, b.lt);
        assert!(b.sm > 0.0);
    }

    #[test]
    fn default_loading_in_envelope() {
        let s = SceneState { plane: Default::default(), night: false, par: crate::lesson::par_defaults() };
        let l = loading(&s);
        assert!(l.ok_z && l.ok_t, "ZFW {:.1} t {:.1}% TOW {:.1} t {:.1}%", l.zfw / 1000.0, l.zfw_cg, l.tow / 1000.0, l.tow_cg);
    }

    #[test]
    fn phugoid_period() {
        let (_, t, _) = phugoid(500.0, 18.0);
        assert!((t - 63.0).abs() < 3.0, "T {t}");
    }
}
