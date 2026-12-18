//! Scena samego silnika: konfiguracja z parametrów zakładki, przebudowa siatki, obroty wałów,
//! cząstki powietrza (strumień gorący i zimny), porcja powietrza śledzona przez silnik, scenariusze.

use glam::Mat4;

use crate::lesson::{EMode, SceneState, EP};
use crate::model::engine::{self, EPart, Engine, EngineCfg, EnginePose, Frame, Layout, Reverser, CORE_IN, CORE_OUT};
use crate::model::Picker;
use crate::sim::{self, Cycle, Gauges};

use crate::ui::particles::{Span, Swarm};

/// Cząstki powietrza (wspólny rój): rodzą się daleko przed wlotem (j. tablicowe, 100 ≈ 0,9 m) i lecą daleko za dyszę.
const FLOW_START: f32 = -700.0;
/// Przyspieszenie ruchu cząstek względem prędkości strumienia w m/s (j. tablicowe na sekundę ≈ 1 cm/s).
pub const FLOW_K: f32 = 3.0;
/// Rodzaj cząstki roju: strumień gorący (przez rdzeń) i zimny (obejściem).
pub const HOT: u8 = 1;

fn sm(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Obroty wałów Trenta XWB przy 100 % (obroty na sekundę): NP (wentylator), PP, WP.
const LP_RPS: f32 = 45.0;
const IP_RPS: f32 = 133.0;
const HP_RPS: f32 = 208.0;

pub struct EngScene {
    pub engine: Engine,
    pub picker: Picker,
    pub nodes: Vec<Mat4>,
    pub pose: EnginePose,
    /// Siatkę trzeba wysłać na kartę.
    pub dirty: bool,
    /// Wybrana i wskazana część (numer zespołu albo elementu osprzętu).
    pub selected: Option<u32>,
    pub hover: Option<u32>,
    /// Czas scenariusza (s) i czy trwa.
    pub run_t: f32,
    run_prev: bool,
    /// Cząstki powietrza – wspólny rój (położenie `s` = x przekroju silnika, `kind` – [`HOT`] albo zimny).
    pub particles: Swarm,
    /// Śledzona porcja powietrza: położenie x i ślad.
    pub parcel: f32,
    pub trail: Vec<f32>,
    /// Bieżący punkt pracy i wskaźniki.
    pub cycle: Cycle,
    pub gauges: Option<Gauges>,
    /// Obroty względne wałów (0–1,05) użyte do animacji.
    pub n1: f32,
    pub n2: f32,
    /// Jasność płomieni (komora spalania, w silniku wojskowym – dopalacz): 0 – zgaszone, 1 – pełna moc.
    pub flame: f32,
    /// Prędkości kątowe (rad/s) wentylatora, wału NP, PP i WP – do rozmycia ruchu.
    pub omega: [f32; 4],
    mode: Option<EMode>,
    /// Rozkład drugiego stopnia: zespół i postęp 0–1.
    spread_part: u32,
    spread_t: f32,
    /// Wybrany scenariusz (zmiana – start od nowa).
    last_choice: (f32, f32),
}

impl Default for EngScene {
    fn default() -> Self {
        Self::new()
    }
}

/// Wartości list (indeks opcji → tekstowa nazwa dla symulacji).
pub fn layout_of(v: f32) -> (Layout, &'static str) {
    match v.round() as i32 {
        0 => (Layout::Jet1, "jet1"),
        2 => (Layout::Tf3, "tf3"),
        3 => (Layout::Gtf, "gtf"),
        _ => (Layout::Tf2, "tf2"),
    }
}

pub fn scenario_of(v: f32) -> &'static str {
    ["normal", "hot", "hung", "wet"][(v.round() as usize).min(3)]
}

pub fn failure_of(v: f32) -> &'static str {
    ["surge", "bird", "fbo", "flameout", "fire", "oil", "ash", "turbine"][(v.round() as usize).min(7)]
}

/// Promień środka strumienia gorącego i zimnego w miejscu x.
/// Kanał obejścia: osłona rdzenia (wewnątrz) i gondola (na zewnątrz, w skali wentylatora).
const COWL: &[(f32, f32)] = &[(196.0, 82.0), (270.0, 102.0), (430.0, 103.0), (600.0, 95.0)];
const NAC: &[(f32, f32)] = &[(196.0, 166.0), (230.0, 161.0), (320.0, 153.0), (420.0, 143.0), (520.0, 135.0), (600.0, 129.0)];

pub fn stream_r(cfg: &EngineCfg, hot: bool, x: f32) -> f32 {
    use crate::geom::lerp_table;
    if hot {
        if x < 196.0 {
            50.0 + (x - 60.0).max(0.0) * 0.06
        } else if x < 760.0 {
            (lerp_table(CORE_IN, x) + lerp_table(CORE_OUT, x)) / 2.0
        } else {
            42.0 - (x - 760.0) * 0.04
        }
    } else {
        let fr = cfg.fan_r() / 166.0;
        if x < 196.0 {
            (110.0 + (x - 60.0).max(0.0) * 0.1) * fr.max(0.6)
        } else if x < 600.0 {
            (lerp_table(COWL, x) + lerp_table(NAC, x) * fr) / 2.0
        } else {
            (112.0 * fr.max(0.7)) - (x - 600.0) * 0.08
        }
    }
}

impl EngScene {
    pub fn new() -> Self {
        let engine = Engine::build(Self::plane_cfg());
        let picker = Picker::new(&engine.mesh);
        let particles = Swarm::new(2600, Span { start: FLOW_START, end: 2600.0, fade_in: 220.0, fade_out: 800.0 }, |i| if i % 4 == 0 { HOT } else { 0 });
        Self { engine, picker, nodes: vec![Mat4::IDENTITY; engine::en::COUNT], pose: EnginePose::default(), dirty: true, selected: None, hover: None, run_t: 0.0, run_prev: false, particles, parcel: 60.0, trail: Vec::new(), cycle: sim::cycle(0.6, 0.0, 0.0, 9.3), gauges: None, n1: 0.5, n2: 0.7, flame: 0.8, omega: [0.0; 4], mode: None, last_choice: (0.0, 0.0), spread_part: 0, spread_t: 0.0 }
    }

    /// Konfiguracja silnika wynikająca z zakładki i parametrów.
    pub fn cfg_for(mode: EMode, s: &SceneState) -> EngineCfg {
        // silnik wisi na pylonie prawdziwego skrzydła samolotu – bez własnego wycinka skrzydła
        let mut c = Self::plane_cfg();
        match mode {
            EMode::Compressor => {
                c.hpc_stages = s.e(EP::Stages).round().clamp(1.0, 14.0) as u32;
                if s.on(EP::CExplode) {
                    c.spread_part = EPart::Hpc.id();
                    c.spread = 1.0;
                }
            }
            EMode::Combustor if s.on(EP::CExplode) => {
                c.spread_part = EPart::Comb.id();
                c.spread = 1.0;
            }
            EMode::Shafts => {
                c.layout = layout_of(s.e(EP::Cfg)).0;
                c.spool_colors = true;
            }
            EMode::Bypass => {
                c.bpr = Some(s.e(EP::Bpr));
                c.wing = false;
            }
            EMode::Reverser => {
                c.pylon = false;
                c.reverser = match s.e(EP::RType).round() as i32 {
                    1 => Reverser::Door,
                    2 => Reverser::Bucket,
                    _ => Reverser::Cascade,
                };
            }
            EMode::Afterburner => {
                c.layout = Layout::Military;
                c.wing = false;
            }
            _ => {}
        }
        c
    }

    /// Silnik samolotu: Trent XWB-97 na pylonie skrzydła A350-1000.
    pub fn plane_cfg() -> EngineCfg {
        EngineCfg { fan_d: 3.0, wing: false, pylon: true, ..Default::default() }
    }

    /// Czy silnik zakładki może wisieć na samolocie (to silnik A350, nierozłożony). Inne układy,
    /// średnice i rozkład pokazujemy osobno.
    pub fn on_plane(&self) -> bool {
        let c = &self.engine.cfg;
        c.pylon && c.layout == Layout::Tf3 && c.bpr.is_none() && (c.fan_d - 3.0).abs() < 0.01 && c.spread_part == 0 && self.pose.explode < 0.02
    }

    /// Poza zakładkami silnika: silnik samolotu kręci się z ciągiem samolotu (`fan_angle` – kąt wentylatora).
    /// `rev` – wysunięcie odwracaczy ciągu (0–1).
    pub fn idle_on_plane(&mut self, thrust: f32, rev: f32, fan_angle: f32, fan_omega: f32, dt: f32) {
        if self.mode.is_some() {
            self.mode = None;
            self.selected = None;
            self.gauges = None;
        }
        let cfg = Self::plane_cfg();
        if self.engine.cfg != cfg {
            self.engine = Engine::build(cfg);
            self.picker = Picker::new(&self.engine.mesh);
            self.dirty = true;
        }
        let tau = std::f32::consts::TAU;
        self.n1 = thrust;
        self.n2 = 0.55 + 0.45 * thrust;
        self.pose.a_fan = fan_angle;
        self.pose.a_n1 = fan_angle;
        let on = thrust.clamp(0.0, 1.0).sqrt();
        self.omega = [fan_omega, fan_omega, self.n2 * IP_RPS * tau * on, self.n2 * HP_RPS * tau * on];
        self.pose.a_ip = (self.pose.a_ip + self.omega[2] * dt) % tau;
        self.pose.a_n2 = (self.pose.a_n2 + self.omega[3] * dt) % tau;
        self.pose.explode += (0.0 - self.pose.explode) * (dt * 3.0).min(1.0);
        self.pose.sleeve = rev;
        self.pose.rev = 0.0;
        self.flame = 0.6 + 0.4 * thrust.clamp(0.0, 1.0);
        self.nodes = engine::pose(&self.engine, &self.pose);
    }

    /// Rozmycie ruchu wirników: węzły bez wirników (wirniki zwinięte do punktu) i `k` zestawów samych wirników
    /// w chwilach rozłożonych na czas naświetlania `shutter` (s). `None` – wirniki stoją.
    pub fn blur_nodes(&self, shutter: f32, k: usize) -> Option<(Vec<Mat4>, Vec<Vec<Mat4>>)> {
        if self.omega.iter().all(|w| w.abs() * shutter < 0.002) {
            return None;
        }
        let tau = std::f32::consts::TAU;
        let at = |s: f32| {
            let mut p = self.pose.clone();
            p.a_fan = (p.a_fan - self.omega[0] * s).rem_euclid(tau);
            p.a_n1 = (p.a_n1 - self.omega[1] * s).rem_euclid(tau);
            p.a_ip = (p.a_ip - self.omega[2] * s).rem_euclid(tau);
            p.a_n2 = (p.a_n2 - self.omega[3] * s).rem_euclid(tau);
            p
        };
        // węzły wirników: te, które zmieniają się przy obrocie wałów
        let mut q = self.pose.clone();
        q.a_fan += 1.0;
        q.a_n1 += 1.0;
        q.a_ip += 1.0;
        q.a_n2 += 1.0;
        let turned = engine::pose(&self.engine, &q);
        let rotor: Vec<bool> = self.nodes.iter().zip(&turned).map(|(a, b)| !a.abs_diff_eq(*b, 1e-4)).collect();
        let base = self.nodes.iter().zip(&rotor).map(|(m, &r)| if r { Mat4::ZERO } else { *m }).collect();
        let samples = (0..k)
            .map(|i| {
                let n = engine::pose(&self.engine, &at(shutter * (i as f32 + 0.5) / k as f32));
                n.iter().zip(&rotor).map(|(m, &r)| if r { *m } else { Mat4::ZERO }).collect()
            })
            .collect();
        Some((base, samples))
    }

    pub fn reset_run(&mut self) {
        self.run_t = 0.0;
        self.trail.clear();
    }

    /// Krok sceny: przebudowa przy zmianie konfiguracji, punkt pracy, obroty, cząstki.
    pub fn update(&mut self, mode: EMode, s: &SceneState, dt: f32) {
        if self.mode != Some(mode) {
            self.mode = Some(mode);
            self.selected = None;
            self.reset_run();
        }
        let mut cfg = Self::cfg_for(mode, s);
        // rozkład drugiego stopnia: po rozłożeniu silnika kliknięty zespół rozsuwa się dalej (skokowo, co ćwierć)
        let want = match (mode, self.selected.and_then(EPart::from_id)) {
            (EMode::View3d, Some(p)) if self.pose.explode > 0.6 && matches!(p, EPart::Lpc | EPart::Hpc | EPart::Comb | EPart::Hpt | EPart::Lpt) => Some(p),
            _ => None,
        };
        match want {
            Some(p) if p.id() == self.spread_part => self.spread_t = (self.spread_t + dt * 1.6).min(1.0),
            Some(p) => {
                self.spread_part = p.id();
                self.spread_t = 0.0;
            }
            None => self.spread_t = (self.spread_t - dt * 2.5).max(0.0),
        }
        if mode == EMode::View3d && self.spread_t > 0.0 {
            cfg.spread_part = self.spread_part;
            cfg.spread = (self.spread_t * 4.0).round() / 4.0;
        }
        if cfg != self.engine.cfg {
            self.engine = Engine::build(cfg);
            self.picker = Picker::new(&self.engine.mesh);
            self.dirty = true;
        }
        // scenariusze uruchamiane przyciskiem
        let choice = (s.e(EP::Scenario), s.e(EP::Failure));
        if choice != self.last_choice {
            self.last_choice = choice;
            self.reset_run();
        }
        let run = s.on(EP::Run);
        if run && !self.run_prev {
            self.reset_run();
        }
        self.run_prev = run;
        let speed = s.e(EP::Speed).max(0.1);
        if run {
            self.run_t += dt * speed;
        }
        // punkt pracy
        let (thr, v0, h) = match mode {
            EMode::Thrust => (s.e(EP::Throttle), s.e(EP::V0), s.e(EP::Alt)),
            EMode::Stations => match s.e(EP::Regime).round() as i32 {
                1 => (0.85, 250.0, 11000.0),
                2 => (0.0, 0.0, 0.0),
                _ => (1.0, 0.0, 0.0),
            },
            EMode::Bypass => (0.9, s.e(EP::V0), 10000.0),
            EMode::Reverser => (0.2 + 0.6 * s.e(EP::Deploy), 60.0, 0.0),
            EMode::Afterburner => (0.95, 0.0, 0.0),
            EMode::Combustor => (s.e(EP::Fuel), 0.0, 0.0),
            EMode::Accessories => (0.0, 0.0, 0.0),
            EMode::Compressor => ((s.e(EP::N2) - 0.62) / 0.4, 0.0, 0.0),
            _ => (s.e(EP::Throttle), 0.0, 0.0),
        };
        self.cycle = sim::cycle(thr.clamp(0.0, 1.0), v0, h, 9.3);
        self.gauges = match mode {
            EMode::Start => Some(sim::start(scenario_of(s.e(EP::Scenario)), if run { self.run_t } else { 0.0 })),
            EMode::Failures => Some(sim::failure(failure_of(s.e(EP::Failure)), if run { self.run_t } else { 0.0 })),
            _ => None,
        };
        let (n1, n2) = match (&self.gauges, mode) {
            (Some(g), _) => (g.n1 / 100.0, g.n2 / 100.0),
            (None, EMode::Accessories) => {
                if s.on(EP::EngRun) { (0.2, 0.64) } else { (0.0, 0.0) }
            }
            (None, EMode::Compressor) => (s.e(EP::N2) * 0.9, s.e(EP::N2)),
            _ => (self.cycle.n1, self.cycle.n2),
        };
        // obroty dochodzą płynnie (bezwładność wirników)
        self.n1 += (n1 - self.n1) * (dt * 1.5).min(1.0);
        self.n2 += (n2 - self.n2) * (dt * 1.5).min(1.0);
        let tau = std::f32::consts::TAU;
        let geared = self.engine.cfg.geared();
        // prawdziwe obroty Trenta XWB przy 100 %: wał NP ok. 2700/min, PP ok. 8000/min, WP ok. 12 500/min
        // (wentylator z przekładnią – ok. 3 razy wolniej od swojej turbiny)
        let w1 = self.n1 * LP_RPS * tau;
        self.omega = [if geared { w1 / 3.0 } else { w1 }, w1, self.n2 * IP_RPS * tau, self.n2 * HP_RPS * tau];
        self.pose.a_n1 = (self.pose.a_n1 + self.omega[1] * dt) % tau;
        self.pose.a_ip = (self.pose.a_ip + self.omega[2] * dt) % tau;
        self.pose.a_n2 = (self.pose.a_n2 + self.omega[3] * dt) % tau;
        self.pose.a_fan = if geared { (self.pose.a_fan + self.omega[0] * dt) % tau } else { self.pose.a_n1 };
        let explode = match mode {
            EMode::View3d => s.e(EP::Explode),
            _ => 0.0,
        };
        self.pose.explode += (explode - self.pose.explode) * (dt * 3.0).min(1.0);
        let deploy = if mode == EMode::Reverser { s.e(EP::Deploy) } else { 0.0 };
        self.pose.sleeve = if self.engine.cfg.reverser == Reverser::Cascade { deploy } else { 0.0 };
        self.pose.rev = if self.engine.cfg.reverser != Reverser::Cascade { deploy } else { 0.0 };
        self.pose.nozzle += (s.e(EP::Nozzle) - self.pose.nozzle) * (dt * 3.0).min(1.0);
        // płomień: w scenariuszach z temperatury spalin (zapłon, zgaśnięcie), poza nimi z obrotów;
        // w silniku wojskowym widać płomienie dopalacza – świecą po jego włączeniu
        let flame = if self.engine.cfg.layout == Layout::Military {
            if s.on(EP::Ab) { 1.0 } else { 0.0 }
        } else {
            match &self.gauges {
                Some(g) if g.flame => ((g.egt - 60.0) / 700.0).clamp(0.25, 1.0),
                Some(_) => 0.0,
                // komora spalania: przy bardzo ubogiej mieszance (poniżej ok. 5% paliwa) płomień gaśnie
                None if mode == EMode::Combustor => if s.e(EP::Fuel) < 0.05 { 0.0 } else { 0.35 + 0.65 * s.e(EP::Fuel) },
                None => ((self.n2 - 0.3) / 0.25).clamp(0.0, 1.0) * (0.55 + 0.45 * self.n2.min(1.0)),
            }
        };
        self.flame += (flame - self.flame) * (dt * 4.0).min(1.0);
        self.nodes = engine::pose(&self.engine, &self.pose);

        // cząstki: prędkość z punktu pracy (w komorze wolno, w dyszy szybko)
        let vis = 0.9 * s.e(EP::Pace).max(0.25);
        let cyc = self.cycle.clone();
        let flowing = self.n1 > 0.03 || self.n2 > 0.1;
        let route = self.route();
        let end = if self.engine.cfg.layout == Layout::Military { 1150.0 } else { 920.0 };
        let _ = cyc;
        self.particles.span.end = self.jet_end();
        self.particles.span.fade_out = if mode == EMode::Reverser { 155.0 } else { 800.0 };
        if flowing {
            let mut sw = std::mem::take(&mut self.particles);
            let k = FLOW_K * vis * (0.35 + 0.65 * self.n1.max(0.3));
            sw.step(dt, |d| self.flow_v(d.kind == HOT, d.s) * k, |d| route.end(d));
            self.particles = sw;
        }
        // śledzona porcja
        if s.on(EP::Follow) && mode == EMode::AirPath {
            let hot = s.e(EP::Stream).round() as i32 != 2;
            let v = if hot { cyc.at(self.parcel).2 } else { 200.0 };
            self.parcel += v * 0.35 * s.e(EP::Pace).max(0.25) * dt;
            if self.parcel > end {
                self.parcel = 40.0;
                self.trail.clear();
            }
            if s.on(EP::Trail) {
                self.trail.push(self.parcel);
                if self.trail.len() > 90 {
                    self.trail.remove(0);
                }
            } else {
                self.trail.clear();
            }
        }
    }

    /// Gdzie kończy się silnik i zaczyna struga za nim (x przekroju).
    pub fn jet_x0(&self) -> f32 {
        if self.engine.cfg.layout == Layout::Military { 1150.0 } else { 900.0 }
    }

    /// Dokąd lecą cząstki za silnikiem (struga widoczna ok. 15 m za dyszą).
    pub fn jet_end(&self) -> f32 {
        self.jet_x0() + 1700.0
    }

    /// Prędkość strumienia (m/s) w miejscu x: przed wlotem powietrze przyspiesza od prędkości lotu do prędkości
    /// we wlocie, w silniku – z punktu pracy, za dyszą struga miesza się z otoczeniem i zwalnia.
    pub fn flow_v(&self, hot: bool, x: f32) -> f32 {
        let cyc = &self.cycle;
        let v0 = cyc.v0.max(35.0);
        let inside = |x: f32| if hot { cyc.at(x).2 } else if x < 200.0 { 170.0 } else { 170.0 + (cyc.v_bypass - 170.0) * ((x - 200.0) / 500.0).clamp(0.0, 1.0) };
        let x0 = self.jet_x0();
        if x < 60.0 {
            v0 + (inside(60.0) - v0) * sm((x - FLOW_START) / (60.0 - FLOW_START))
        } else if x <= x0 {
            inside(x)
        } else {
            let ve = inside(x0);
            ve + (v0 - ve) * 0.85 * sm((x - x0) / 1500.0)
        }
    }

    /// Przekrój strumienia w miejscu x: promień wewnętrzny i zewnętrzny. Strumień gorący zajmuje środek (przed
    /// wlotem – od osi, w silniku – kanał rdzenia, za dyszą – całą strugę od osi), zimny – pierścień wokół niego
    /// (w silniku kanał obejścia). Przed wlotem strumień zasysany jest szerszy od wlotu (na postoju – dużo,
    /// w przelocie – mniej), za dyszą struga rozszerza się, mieszając z otoczeniem.
    pub fn flow_band(&self, hot: bool, x: f32) -> (f32, f32) {
        let cfg = &self.engine.cfg;
        if cfg.layout == Layout::Tf3 && cfg.bpr.is_none() {
            return engine::flow::band(hot, x, self.cycle.v0);
        }
        self.variant_band(hot, x)
    }

    pub(crate) fn route(&self) -> engine::flow::Route {
        engine::flow::Route { kind: self.engine.cfg.reverser, deploy: self.pose.sleeve.max(self.pose.rev) }
    }

    fn variant_band(&self, hot: bool, x: f32) -> (f32, f32) {
        use crate::geom::lerp_table;
        let cfg = &self.engine.cfg;
        let x0 = self.jet_x0();
        let xs = x.clamp(60.0, x0);
        let hot_band = |x: f32| {
            if x < 196.0 {
                (if x < 78.0 { 0.0 } else { stream_r(cfg, true, x) - 20.0 }.max(0.0), stream_r(cfg, true, x) + 20.0)
            } else if x < 760.0 {
                (lerp_table(CORE_IN, x), lerp_table(CORE_OUT, x))
            } else {
                (0.0, stream_r(cfg, true, x) + 20.0)
            }
        };
        let (ri, ro) = if hot {
            hot_band(xs)
        } else {
            let c = stream_r(cfg, false, xs);
            if (196.0..600.0).contains(&xs) {
                (lerp_table(COWL, xs), lerp_table(NAC, xs) * cfg.fan_r() / 166.0)
            } else {
                let h = if xs < 196.0 { 42.0 * (cfg.fan_r() / 166.0).max(0.6) } else { 17.0 };
                ((c - h).max(hot_band(xs).1), c + h)
            }
        };
        if x < 60.0 {
            let w = 1.9 - 1.05 * (self.cycle.v0 / 230.0).min(1.0);
            let k = 1.0 + (w - 1.0) * sm((60.0 - x) / (60.0 - FLOW_START));
            (ri * k, ro * k)
        } else if x <= x0 {
            (ri, ro)
        } else {
            let dx = x - x0;
            let g = 1.0 + dx / 700.0;
            if hot {
                (0.0, ro * g + dx * 0.03)
            } else {
                (ri * g + dx * 0.03, ro * g + dx * 0.05)
            }
        }
    }

    /// Promień toru cząstki w miejscu x (`off` – położenie w przekroju, −0,5–0,5): cząstki wypełniają
    /// przekrój strumienia równomiernie (po polu, nie po promieniu), więc strumień jest bryłą, nie warstwą.
    pub fn flow_r(&self, hot: bool, x: f32, off: f32) -> f32 {
        let (ri, ro) = self.flow_band(hot, x);
        let b = (off + 0.5).clamp(0.0, 1.0);
        (ri * ri + b * (ro * ro - ri * ri)).max(0.0).sqrt()
    }

    /// Temperatura strugi gorącej za dyszą (K): stygnie, mieszając się z otoczeniem.
    pub fn jet_t(&self, x: f32) -> f32 {
        let te = self.cycle.at(self.jet_x0()).1;
        te + (self.cycle.t_amb - te) * sm((x - self.jet_x0()) / 1300.0)
    }

    pub fn frame(&self) -> Frame {
        Frame { k: self.engine.cfg.k() }
    }

    /// Zespół, w którym jest miejsce x strumienia gorącego.
    pub fn zone(x: f32) -> (EPart, &'static str) {
        if x < 140.0 {
            (EPart::Inlet, "ssanie")
        } else if x < 196.0 {
            (EPart::Fan, "ssanie")
        } else if x < engine::SPAN_LPC.1 {
            (EPart::Lpc, "sprężanie")
        } else if x < 445.0 {
            (EPart::Hpc, "sprężanie")
        } else if x < 545.0 {
            (EPart::Comb, "spalanie")
        } else if x < 590.0 {
            (EPart::Hpt, "rozprężanie")
        } else if x < 690.0 {
            (EPart::Lpt, "rozprężanie")
        } else {
            (EPart::Nozzle, "rozprężanie")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebuilds_when_config_changes() {
        let mut e = EngScene::new();
        let mut s = SceneState { plane: Default::default(), night: false, eng: crate::lesson::eng_defaults() };
        e.update(EMode::Compressor, &s, 0.016);
        e.dirty = false;
        s.eng[EP::Stages as usize] = 9.0;
        e.update(EMode::Compressor, &s, 0.016);
        assert!(e.dirty);
        s.eng[EP::Run as usize] = 1.0;
        for _ in 0..100 {
            e.update(EMode::Start, &s, 0.1);
        }
        assert!(e.gauges.as_ref().unwrap().n2 > 10.0);
    }
}
