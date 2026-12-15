//! Stan programu: gdzie jesteśmy (strona główna, model, moduł, zakładka), scena 3D i jej animacja.

use eframe::egui;
use glam::Vec3;

use crate::camera::{Camera, Shot};
use crate::lesson::{Anim, SceneState, Topic};
use crate::model::a350::{node, Part, Plane, PlaneState};
use crate::model::Picker;
use crate::render::{Frame, Renderer};
use crate::ui;

/// Miejsce w lekcji.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Loc {
    pub topic: usize,
    /// `None` – spacer dookoła całego modelu.
    pub module: Option<usize>,
    pub tab: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Home,
    Lesson,
}

/// Scenariusz do powtórzenia.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Replay {
    Anim(Anim),
    Run,
}

/// Odcinek przelotu kamery czekający na koniec poprzedniego.
#[derive(Clone, Copy, Debug)]
enum Leg {
    Local(Shot, Vec3),
    Ext(Shot, bool),
}

/// Uruchomiony scenariusz zakładki.
pub struct Running {
    pub anim: Anim,
    pub start: f64,
    pub looping: bool,
}

pub struct Scene3d {
    pub renderer: Option<Renderer>,
    pub plane: Plane,
    pub picker: Picker,
    pub cam: Camera,
    pub nodes: Vec<glam::Mat4>,
    pub aspect: f32,
    pub rect: egui::Rect,
}

/// Gniazdo siatki małego odrzutowca (0 – samolot, 1 – silnik, 2–3 – lotnisko).
const JET_MESH: usize = 4;

pub struct App {
    pub topics: Vec<Topic>,
    pub screen: Screen,
    pub loc: Loc,
    pub scene: Scene3d,
    /// Stan ustawiony kontrolkami (cel), stan widoczny (dochodzi do celu płynnie).
    pub target: SceneState,
    pub live: SceneState,
    /// Stan samolotu, do którego scena właśnie dochodzi (zakładka, scenariusz) – z niego reżyser kokpitu
    /// bierze czynności załogi; płynne przejście między zakładkami nie jest czynnością.
    pub goal_plane: PlaneState,
    pub night: f32,
    pub running: Option<Running>,
    pub caption: Option<&'static str>,
    pub hover: Option<Part>,
    pub palette: Option<ui::palette::Palette>,
    pub time: f64,
    pub fan_angle: f32,
    /// Prędkość kątowa wentylatora samolotu (rad/s).
    pub fan_omega: f32,
    /// Prędkość kątowa kół (rad/s): główne lewe, prawe, przednie.
    pub wheel_omega: [f32; 3],
    /// Bieżące ugięcie końca skrzydła (m).
    pub wing_flex: f32,
    pub help: bool,
    /// Ustawienia widoku z górnego paska (wspólne dla całej aplikacji, zapamiętywane): cząsteczki,
    /// obracanie widoku.
    pub particles_on: bool,
    pub rotate_on: bool,
    pub update: crate::updater::Shared,
    /// Scena samego silnika (zakładki modułu silnika).
    pub eng: crate::engine_scene::EngScene,
    /// Czas scenariusza tankowania (s).
    pub refuel_t: f32,
    /// Zakończony scenariusz, który można powtórzyć przyciskiem w górnym pasku.
    pub replay: Option<Replay>,
    /// Kliknięty element modułu (strona główna modułu).
    pub element: Option<usize>,
    /// Radar pogodowy: symulacja (antena, pogoda, lot) i obraz radaru na ND.
    pub radar: crate::radar::Sim,
    /// Symulacje laboratorium usterzenia.
    pub tl: crate::tl::Sim,
    pub wx: crate::ui::cockpit::nd::WxLayer,
    /// Elektryka: czas przebiegu zakładki (s) i ostatni pokazany etap (do przelotu kamery).
    pub story_t: f32,
    story_stage: i32,
    /// Kokpit: czas scenariusza zakładki (s) i wybrany scenariusz.
    pub ck_t: f32,
    ck_scn: i32,
    /// Cykl „Od lądowania do lądowania”: czas na osi całego cyklu, etap i zdarzenie, pokazany stan.
    pub cy_t: f32,
    cy_stage: i32,
    cy_ev: (usize, usize),
    pub cy: Option<crate::cy::St>,
    world_ready: bool,
    /// Mały odrzutowiec (samolot w śladzie wirów) wysłany na kartę.
    jet_ready: bool,
    /// Reżyser kokpitu: czynności załogi pokazywane w kokpicie 3D.
    pub dir: crate::ckdir::Director,
    /// Drugi ekran: pulpit kokpitu w okienku nad sceną.
    pub inset: crate::ui::inset::Inset,
    /// Ujęcie zewnętrzne, do którego kamera wraca z kokpitu (ostatnie ujęcie modułu).
    ext_shot: Option<(Shot, bool)>,
    /// Drugi odcinek przelotu do kokpitu albo z kokpitu (pierwszy prowadzi przed szybę kabiny, żeby kamera nie
    /// przechodziła przez poszycie).
    cam_next: Option<Leg>,
    /// Ekrany kokpitu wyliczone przez moduły w tej klatce (PFD, ND, ECAM).
    pub sink: ui::ckview::SinkCell,
}

const STORE_KEY: &str = "miejsce";
const VIEW_KEY: &str = "widok";

/// Przesunięcie numerów części silnika (siatka silnika) względem części samolotu – w shaderze i podświetlaniu.
pub const ENG_BASE: u32 = 100;

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::theme::apply(&cc.egui_ctx);
        let topics = crate::topics::all();
        let plane = Plane::build();
        let picker = Picker::new(&plane.mesh);
        let renderer = cc.wgpu_render_state.as_ref().map(|rs| Renderer::new(rs, &plane.mesh.verts, &plane.mesh.idx));
        let saved: Option<Loc> = cc.storage.and_then(|s| eframe::get_value(s, STORE_KEY));
        let view: (bool, bool) = cc.storage.and_then(|s| eframe::get_value(s, VIEW_KEY)).unwrap_or((true, false));
        // OPENLEARN_VIEW=cząsteczki,obracanie (0/1) – ustawienia widoku do zrzutu
        let view = std::env::var("OPENLEARN_VIEW").ok().map(|v| v.split(',').map(|x| x.trim() == "1").collect::<Vec<_>>()).filter(|v| v.len() == 2).map(|v| (v[0], v[1])).unwrap_or(view);
        let loc = saved.filter(|l| l.topic < topics.len() && topics[l.topic].tabs(l.module).len() > l.tab && l.module.is_none_or(|m| m < topics[l.topic].modules.len())).unwrap_or(Loc { topic: 0, module: None, tab: 0 });
        let first = &topics[0].tour[0];
        let cam = Camera::new(Shot { eye: first.view.eye * 1.25, target: first.view.target });
        let update: crate::updater::Shared = std::sync::Arc::new(std::sync::Mutex::new(crate::updater::State::Idle));
        if std::env::var_os("OPENLEARN_SHOT").is_none() {
            crate::updater::check(update.clone());
        }
        let state = SceneState { plane: PlaneState::default(), night: false, eng: crate::lesson::eng_defaults() };
        Self {
            topics,
            screen: Screen::Home,
            loc,
            scene: Scene3d { renderer, plane, picker, cam, nodes: vec![glam::Mat4::IDENTITY; node::COUNT], aspect: 1.6, rect: egui::Rect::NOTHING },
            target: state,
            live: state,
            goal_plane: state.plane,
            night: 0.0,
            running: None,
            caption: None,
            hover: None,
            palette: None,
            time: 0.0,
            fan_angle: 0.0,
            fan_omega: 0.0,
            wheel_omega: [0.0; 3],
            wing_flex: 0.0,
            help: false,
            particles_on: view.0,
            rotate_on: view.1,
            update,
            eng: crate::engine_scene::EngScene::new(),
            refuel_t: 0.0,
            replay: None,
            element: None,
            radar: crate::radar::Sim::default(),
            tl: crate::tl::Sim::default(),
            wx: Default::default(),
            story_t: 0.0,
            story_stage: -2,
            ck_t: 0.0,
            ck_scn: -1,
            cy_t: 0.0,
            cy_stage: 0,
            cy_ev: (99, 0),
            cy: None,
            world_ready: false,
            jet_ready: false,
            dir: Default::default(),
            inset: Default::default(),
            ext_shot: None,
            cam_next: None,
            sink: Default::default(),
        }
    }

    pub fn topic(&self) -> &Topic {
        &self.topics[self.loc.topic]
    }

    pub fn tab(&self) -> &crate::lesson::Tab {
        &self.topic().tabs(self.loc.module)[self.loc.tab]
    }

    /// Tryb sceny silnika, gdy zakładka pokazuje sam silnik.
    pub fn engine_mode(&self) -> Option<crate::lesson::EMode> {
        if self.screen == Screen::Lesson { self.tab().engine } else { None }
    }

    /// Wartości kontrolek radaru pogodowego.
    pub fn radar_params(&self) -> crate::radar::Params {
        use crate::lesson::EP;
        let t = &self.target;
        crate::radar::Params {
            tilt: t.e(EP::Tilt),
            range: t.e(EP::Range),
            storm: t.e(EP::Storm).round() as i32,
            auto: t.on(EP::Auto),
            fl: t.e(EP::Fl),
            gcs: t.on(EP::Gcs),
            wxt: t.on(EP::Wxt),
            pws_on: t.on(EP::PwsOn),
            side_down: t.on(EP::Side),
        }
    }

    /// Czy widać samolot. Zawsze – poza zakładkami silnika, w których silnik trzeba pokazać osobno
    /// (inny układ albo średnica, rozkład na części).
    pub fn plane_visible(&self) -> bool {
        self.engine_mode().is_none() || self.eng.on_plane()
    }

    /// Lewy silnik: układ sceny silnika → świat (razem z położeniem samolotu w locie).
    /// Silnik na skrzydle w świecie: przesuwa się i pochyla razem z ugiętym skrzydłem.
    fn eng_on_wing(&self, left: bool) -> glam::Mat4 {
        let z = if left { crate::model::a350::W_ENG } else { -crate::model::a350::W_ENG };
        self.scene.nodes[node::STATIC as usize] * crate::model::a350::flex_mat(z, self.live.plane.flex) * crate::model::a350::engine_mount(left)
    }

    pub fn eng_mount(&self) -> glam::Mat4 {
        self.eng_on_wing(true)
    }

    /// Węzły silnika w świecie (lewy albo prawy, lustrzany).
    pub fn eng_nodes(&self, left: bool) -> Vec<glam::Mat4> {
        let m = self.eng_on_wing(left);
        self.eng.nodes.iter().map(|n| m * *n).collect()
    }

    /// Numer części do podświetlenia w shaderze (silnik leży w osobnej siatce – podświetla się jego gondola).
    pub fn gpu_part(p: Part) -> u32 {
        if p == Part::Engine { ENG_BASE + crate::model::engine::EPart::Bypass.id() } else { p.id() }
    }

    /// Strona główna modułu albo widok całości – tylko tu samolot jest klikalny (złota zasada).
    pub fn module_home(&self) -> bool {
        self.screen == Screen::Lesson && (self.loc.module.is_none() || self.loc.tab == 0)
    }

    /// Przejście do miejsca w lekcji: kamera przelatuje, stan sceny wraca do ustawień zakładki.
    pub fn go(&mut self, loc: Loc) {
        self.screen = Screen::Lesson;
        self.loc = loc;
        self.dir.reset();
        self.inset.reset();
        self.ext_shot = None;
        self.cam_next = None;
        let tab = self.tab();
        let (view, scene, auto) = (tab.view, tab.scene, tab.auto);
        // ujęcia zakładek silnika są zapisane względem silnika – silnik wisi na lewym skrzydle samolotu
        let (eye, target) = if tab.engine.is_some() {
            let m = crate::model::a350::engine_mount(true);
            (m.transform_point3(view.eye), m.transform_point3(view.target))
        } else {
            (view.eye, view.target)
        };
        self.scene.cam.fly_to(Shot { eye, target }, view.inside);
        self.scene.cam.min_hfov = if view.wide > 0.0 { view.wide } else { 56.0 }.to_radians();
        self.target = scene;
        self.running = auto.map(|a| Running { anim: a, start: self.time, looping: true });
        self.caption = None;
        self.replay = None;
        self.refuel_t = 0.0;
        self.story_t = 0.0;
        self.story_stage = -2;
        self.ck_t = 0.0;
        self.ck_scn = -1;
        self.cy_t = 0.0;
        self.cy_stage = 0;
        self.cy_ev = (99, 0);
        self.tl = crate::tl::Sim::default();
        self.element = None;
        // scenariusze ruszają same (bez przycisku „Rozpocznij”); po końcu – „Jeszcze raz” w górnym pasku
        let (play, run) = {
            let t = self.tab();
            let play = t.controls.iter().find_map(|c| if let crate::lesson::Ctl::Play { anim, .. } = c { Some(*anim) } else { None });
            let run = t.controls.iter().any(|c| matches!(c, crate::lesson::Ctl::Run { field: crate::lesson::Field::E(crate::lesson::EP::Run), .. }));
            (play, run)
        };
        if self.running.is_none() {
            if let Some(a) = play {
                self.running = Some(Running { anim: a, start: self.time, looping: false });
            }
        }
        if run {
            self.target.eng[crate::lesson::EP::Run as usize] = 1.0;
            self.eng.reset_run();
        }
    }

    /// Powtórzenie zakończonego scenariusza.
    pub fn do_replay(&mut self) {
        match self.replay.take() {
            Some(Replay::Anim(a)) => self.play(a),
            Some(Replay::Run) => {
                self.eng.reset_run();
                self.refuel_t = 0.0;
                self.story_t = 0.0;
                self.story_stage = -2;
                self.ck_t = 0.0;
                self.tl = crate::tl::Sim::default();
                self.target.eng[crate::lesson::EP::Run as usize] = 1.0;
            }
            None => {}
        }
    }

    pub fn open_topic(&mut self, topic: usize) {
        self.go(Loc { topic, module: None, tab: 0 });
    }

    pub fn open_module(&mut self, module: usize) {
        self.go(Loc { topic: self.loc.topic, module: Some(module), tab: 0 });
    }

    pub fn step(&mut self, d: i32) {
        let n = self.topic().tabs(self.loc.module).len() as i32;
        let t = (self.loc.tab as i32 + d).clamp(0, n - 1) as usize;
        if t != self.loc.tab {
            self.go(Loc { tab: t, ..self.loc });
        }
    }

    pub fn home(&mut self) {
        self.screen = Screen::Home;
        self.running = None;
        self.caption = None;
        self.target = SceneState { plane: PlaneState::default(), night: false, eng: crate::lesson::eng_defaults() };
    }

    /// Wstecz: zakładka → strona główna modułu → cały model → strona główna programu.
    pub fn back(&mut self) {
        if self.palette.is_some() {
            self.palette = None;
        } else if self.help {
            self.help = false;
        } else if self.screen == Screen::Home {
        } else if self.loc.module.is_some() && self.loc.tab > 0 {
            self.go(Loc { tab: 0, ..self.loc });
        } else if self.loc.module.is_some() {
            self.go(Loc { module: None, tab: 0, ..self.loc });
        } else {
            self.home();
        }
    }

    /// Przelot kamery na polecenie modułu. Gdy kamera jest w kokpicie (reżyser pokazuje czynność), ujęcie
    /// czeka – kamera poleci tam po wyjściu z kokpitu.
    pub fn fly(&mut self, s: Shot, inside: bool) {
        if self.dir.in_ck {
            self.ext_shot = Some((s, inside));
        } else {
            self.scene.cam.fly_to(s, inside);
        }
    }

    pub fn play(&mut self, anim: Anim) {
        self.running = Some(Running { anim, start: self.time, looping: false });
    }

    /// Animacja: scenariusz, dojście stanu do celu, obrót wentylatorów.
    fn tick(&mut self, dt: f32) {
        self.time += dt as f64;
        // reżyser pokazuje czynność w kokpicie – zegary scen stoją
        let hold = self.dir.hold;
        let full_dt = dt;
        let dt = if hold { 0.0 } else { dt };
        if hold {
            if let Some(r) = &mut self.running {
                r.start += full_dt as f64;
            }
        }
        let mut goal = self.target;
        if let Some(r) = &self.running {
            let mut t = (self.time - r.start) as f32;
            if r.looping {
                t %= r.anim.duration();
            }
            let beat = r.anim.at(t, &self.target);
            goal = beat.state;
            self.caption = beat.caption;
            if beat.done && !r.looping {
                // po scenariuszu zostaje stan końcowy zakładki; można go powtórzyć z górnego paska
                self.replay = Some(Replay::Anim(r.anim));
                self.running = None;
                self.caption = None;
            }
        }
        if self.screen == Screen::Home {
            goal = SceneState { plane: PlaneState { thrust: 0.0, ..Default::default() }, night: false, eng: crate::lesson::eng_defaults() };
        }
        // tankowanie: cysterna podjeżdża, podłącza wąż, paliwo płynie do zbiorników, potem do silnika
        // przebiegi etapami (elektryka, czarne skrzynki): czas, stan modelu i kamera przelatująca do etapów
        if let Some(story) = if self.screen == Screen::Lesson { self.tab().story } else { None } {
            let run = self.target.on(crate::lesson::EP::Run) && !story.is_home();
            if run {
                self.story_t = (self.story_t + dt).min(story.total() + 30.0);
            }
            let t = if run { self.story_t } else { -1.0 };
            let stage = crate::story::stage_at(story.stages(), t);
            match story {
                crate::story::Story::Elec(em) => {
                    let st = crate::elec::state(em, t);
                    goal.plane.gpu = st.gpu;
                    goal.plane.rat = st.rat_out;
                    goal.plane.rat_spin = st.rat_spin;
                    goal.plane.thrust = st.n1 / 100.0;
                }
                crate::story::Story::Fus(fm) => {
                    goal.plane.masks = if fm == crate::fus::FusMode::Decomp { crate::fus::decomp(t).masks } else { 0.0 };
                    // załadunek: lampy ładowni świecą przy otwartych drzwiach
                    goal.plane.cargo_fl = fm == crate::fus::FusMode::Cargo && crate::cy::cargo_door(crate::fus::cargo_t(t)) > 0.05;
                }
                crate::story::Story::Door(dm) => {
                    for k in 0..8 {
                        let ds = crate::dr::state(dm, t, k % 4, if k < 4 { 1.0 } else { -1.0 });
                        goal.plane.doors[k] = ds.u;
                        goal.plane.slides[k] = ds.k;
                    }
                    if crate::dr::flight(dm) {
                        goal.plane.air = 1.0;
                        goal.plane.gear_up = 1.0;
                    }
                }
                crate::story::Story::Rec(rm) => {
                    let st = crate::rec::state(rm, t);
                    goal.plane.rec = [st.bench, st.lid, st.explode, st.ulb, st.turn, if rm == crate::rec::RecMode::Tests { 1.0 } else { 0.0 }];
                    goal.plane.thrust = if crate::rec::flight(rm) { 0.6 } else { 0.0 };
                }
            }
            if run && stage != self.story_stage {
                self.story_stage = stage;
                let v = story.views();
                if let Some((eye, tgt)) = v.get((stage.max(0) as usize).min(v.len().saturating_sub(1))) {
                    let (eye, target) = (*eye, *tgt);
                    self.fly(Shot { eye, target }, false);
                }
            }
            if run && self.story_t > story.total() + 2.0 && self.replay.is_none() {
                self.replay = Some(Replay::Run);
            }
        }
        // kokpit: scenariusz zakładki (lot, ekrany, dźwignie i sidesticki w kokpicie)
        if let Some(m) = if self.screen == Screen::Lesson { self.tab().ck } else { None } {
            let scn = self.target.e(crate::lesson::EP::CkScn).round() as i32;
            if scn != self.ck_scn {
                self.ck_scn = scn;
                self.ck_t = 0.0;
                if self.replay == Some(Replay::Run) {
                    self.replay = None;
                }
            }
            let run = self.target.on(crate::lesson::EP::Run);
            let dur = crate::ck::duration(m, scn);
            if run {
                self.ck_t = (self.ck_t + dt).min(dur + 30.0);
            }
            let st = crate::ck::state(m, scn, if run { self.ck_t } else { -1.0 });
            goal.plane.ck = crate::model::cockpit::CkPose { stick: st.stick, thr: st.thr_lever, flap: st.flaps, spd: st.spoilers, ovh: st.overhead, ..Default::default() };
            goal.plane.air = if st.ground { 0.0 } else { 1.0 };
            goal.plane.gear_up = if st.gear_down { 0.0 } else { 1.0 };
            goal.plane.flaps = st.flaps;
            goal.plane.spoilers = st.spoilers;
            goal.plane.thrust = st.n1 / 100.0;
            if run && dur > 0.0 && self.ck_t > dur + 1.0 && self.replay.is_none() {
                self.replay = Some(Replay::Run);
            }
        }
        if self.screen == Screen::Lesson && self.tab().refuel {
            if self.target.on(crate::lesson::EP::Run) {
                self.refuel_t += dt;
            } else {
                self.refuel_t = 0.0;
            }
            let t = self.refuel_t;
            goal.plane.truck = if self.target.on(crate::lesson::EP::Run) { (t / 7.0).clamp(0.01, 1.0) } else { 0.0 };
            goal.plane.hose = t > 10.0;
            if t > 52.0 && self.replay.is_none() {
                self.replay = Some(Replay::Run);
            }
        }
        // w locie samolot obraca się zgodnie ze sterami
        if goal.plane.air > 0.5 {
            goal.plane.bank = goal.plane.roll * 30f32.to_radians();
            goal.plane.att_pitch = goal.plane.pitch * 8f32.to_radians();
            goal.plane.att_yaw = goal.plane.yaw * 10f32.to_radians();
        }
        // laboratorium usterzenia: położenie samolotu i stery z małej symulacji zakładki
        if let Some(m) = if self.screen == Screen::Lesson { self.tab().tl } else { None } {
            let pr = crate::tl::Params::of(&self.target);
            let (first, prev) = (self.tl.mode != Some(m), self.tl.view_key);
            self.tl.step(m, &pr, dt);
            // ujęcie zależne od ustawień (np. wznios od tyłu, statecznik z góry; ujęcia wirów)
            if !first && prev != self.tl.view_key {
                if let Some((eye, target)) = crate::tl::view_of(m, self.tl.view_key) {
                    self.fly(Shot { eye, target }, false);
                }
            }
            let ps = self.tl.pose;
            goal.plane.bank = ps.bank.to_radians();
            goal.plane.att_pitch = ps.pitch.to_radians();
            goal.plane.att_yaw = ps.yaw.to_radians();
            goal.plane.lift = ps.lift;
            goal.plane.roll = ps.roll_s;
            goal.plane.pitch = ps.pitch_s;
            goal.plane.yaw = ps.yaw_s;
            goal.plane.snap = true;
            goal.plane.pivot = ps.pivot.unwrap_or(glam::Vec3::new(0.0, -1.0, 0.0));
            goal.plane.stroke = ps.stroke;
            goal.plane.stroke_nose = ps.stroke_nose;
            goal.plane.steer = ps.steer;
            goal.plane.slide = ps.slide;
            goal.plane.ground_v = ps.roll;
            if let Some([nav, beacon, strobe, landing, taxi]) = ps.lights {
                goal.plane.nav = nav;
                goal.plane.beacon = beacon;
                goal.plane.strobe = strobe;
                goal.plane.landing = landing;
                goal.plane.taxi = taxi;
            }
            if let Some([logo, scan, takeoff, turnoff]) = ps.extra {
                goal.plane.logo = logo;
                goal.plane.scan = scan;
                goal.plane.takeoff = takeoff;
                goal.plane.turnoff = turnoff;
            }
            goal.plane.nav_vis = ps.nav_vis.unwrap_or([true; 3]);
            goal.plane.apu = ps.apu.unwrap_or([0.0; 3]);
            if let Some(am) = m.ap() {
                if self.tl.apu.done(am) && self.replay.is_none() {
                    self.replay = Some(Replay::Run);
                }
            }
            if let Some(th) = ps.thrust {
                goal.plane.thrust = th;
            }
            goal.plane.spoilers = ps.spoil;
            goal.plane.flaps = ps.flaps;
            goal.plane.air = if ps.ground { 0.0 } else { 1.0 };
            goal.plane.gear_up = if ps.ground || ps.flaps > 0.5 { 0.0 } else { 1.0 };
        }
        // radar pogodowy: antena, owiewka, a w zakładkach lotu – położenie samolotu z symulacji
        let rmode = if self.screen == Screen::Lesson { self.tab().radar } else { None };
        let rp = self.radar_params();
        self.radar.step(rmode, &rp, self.target.on(crate::lesson::EP::Open), dt);
        goal.plane.radome = self.radar.open;
        goal.plane.ant_az = self.radar.az;
        goal.plane.ant_tilt = self.radar.tilt_now;
        if let Some(m) = rmode.filter(|m| *m != crate::radar::RMode::Home) {
            let s = &self.radar;
            let bump = if matches!(m, crate::radar::RMode::Turb | crate::radar::RMode::Avoid) { 1.6 } else { 1.0 };
            let wob = ((s.t * 0.9).sin() * 0.7 + (s.t * 2.3 + 1.0).sin() * 0.35) * bump;
            let nod = ((s.t * 1.3 + 2.0).sin() * 0.25 + (s.t * 3.1).sin() * 0.1) * bump;
            goal.plane.bank = (s.bank + wob).to_radians();
            goal.plane.att_pitch = (s.pitch + nod).to_radians();
            goal.plane.att_yaw = 0.0;
        }
        self.cy = None;
        if let Some(m) = if self.screen == Screen::Lesson { self.tab().cy } else { None } {
            self.tick_cycle(m, &mut goal.plane, dt);
        }
        let wheel = self.live.plane.wheel;
        self.goal_plane = goal.plane;
        self.live.plane.approach(&goal.plane, full_dt);
        if self.cy.is_some() {
            // stan jest funkcją czasu cyklu – bez dodatkowej bezwładności (przeskok do etapu od razu)
            self.live.plane = goal.plane;
        }
        self.live.plane.wheel = wheel;
        // zrzuty do dokumentacji: OPENLEARN_GEAR=0…1 – podwozie zatrzymane w danej fazie chowania
        if let Some(g) = std::env::var_os("OPENLEARN_SHOT").and(std::env::var("OPENLEARN_GEAR").ok()).and_then(|v| v.parse::<f32>().ok()) {
            self.live.plane.gear_up = g.clamp(0.0, 1.0);
        }
        self.live.plane.roll_wheels(&mut self.wheel_omega, full_dt);
        self.live.plane.bend_wing(&mut self.wing_flex, full_dt);
        self.live.night = goal.night;
        let nt = if goal.night { 1.0 } else { 0.0 };
        self.night += (nt - self.night) * (full_dt * 2.5).min(1.0);
        // wentylator: prawdziwe obroty (Trent XWB przy pełnym ciągu ok. 2700/min = 45 obrotów na sekundę)
        let rps = self.live.plane.thrust * 45.0;
        self.fan_omega = rps * std::f32::consts::TAU;
        self.fan_angle = (self.fan_angle + rps * full_dt * std::f32::consts::TAU) % std::f32::consts::TAU;
        // kokpit: elementy w stanie od reżysera; poza modułem kokpitu dźwignie i sidestick zgadzają się z samolotem
        if self.screen == Screen::Lesson && self.tab().ck.is_none() {
            let p = &mut self.live.plane;
            p.ck.thr = p.thrust.clamp(0.0, 1.0) * 0.8;
            p.ck.flap = p.flaps;
            p.ck.spd = p.spoilers;
            p.ck.stick = (p.roll.clamp(-1.0, 1.0), -p.pitch.clamp(-1.0, 1.0));
        }
        let base = crate::ckdir::base(self);
        let flying = self.scene.cam.flying() || self.cam_next.is_some();
        self.dir.tick(base, flying, full_dt);
        crate::ui::inset::tick(self, full_dt);
        self.live.plane.ck.ctl = self.dir.shown();
        // Zrzut krótkiego błysku niezależnie od szybkości renderowania.
        let light_time = std::env::var_os("OPENLEARN_SHOT")
            .and_then(|_| std::env::var("OPENLEARN_LIGHT_TIME").ok()?.parse::<f32>().ok())
            .unwrap_or(self.time as f32);
        self.scene.nodes = self.scene.plane.pose(&self.live.plane, light_time, self.fan_angle).to_vec();
        let anchor = self.scene.nodes[node::STATIC as usize];
        let (win, win_up) = crate::ckdir::window_shot();
        // w module kokpitu kamera już jest w kabinie – bez przystanku przed szybą
        let in_ck_tab = self.screen == Screen::Lesson && self.tab().ck.is_some();
        match self.dir.fly.take() {
            Some(Some((local, up))) => {
                self.cam_next = None;
                if self.scene.cam.anchored() || in_ck_tab {
                    if self.ext_shot.is_none() && !self.scene.cam.anchored() {
                        self.ext_shot = Some(self.scene.cam.shot());
                    }
                    self.scene.cam.fly_to_local(local, up, anchor);
                } else {
                    if self.ext_shot.is_none() {
                        self.ext_shot = Some(self.scene.cam.shot());
                    }
                    self.scene.cam.fly_to_local(win, win_up, anchor);
                    self.cam_next = Some(Leg::Local(local, up));
                }
            }
            Some(None) => {
                self.cam_next = None;
                if let Some((s, inside)) = self.ext_shot.take() {
                    if self.scene.cam.anchored() && !in_ck_tab {
                        self.scene.cam.fly_to_local(win, win_up, anchor);
                        self.cam_next = Some(Leg::Ext(s, inside));
                    } else {
                        self.scene.cam.fly_to(s, inside);
                    }
                }
            }
            None => {}
        }
        if !self.scene.cam.flying() {
            match self.cam_next.take() {
                Some(Leg::Local(s, up)) => self.scene.cam.fly_to_local(s, up, anchor),
                Some(Leg::Ext(s, inside)) => self.scene.cam.fly_to(s, inside),
                None => {}
            }
        }
        if self.scene.cam.anchored() {
            self.scene.cam.track(self.scene.nodes[node::STATIC as usize]);
        }
        if let Some(mode) = self.engine_mode() {
            let target = self.target;
            self.eng.update(mode, &target, dt);
            match self.eng.gauges.as_ref().map(|g| g.done) {
                Some(true) if self.replay.is_none() => self.replay = Some(Replay::Run),
                // nowy scenariusz wystartował (np. zmiana na liście) – przycisk znika
                Some(false) if self.replay == Some(Replay::Run) => self.replay = None,
                _ => {}
            }
        } else {
            self.eng.idle_on_plane(self.live.plane.thrust, self.cy.map(|s| s.rev).unwrap_or(0.0), self.fan_angle, self.fan_omega, full_dt);
        }
        // obracanie widoku (ustawienie z górnego paska) – wokół sceny, nie z miejsca w kokpicie
        if self.rotate_on && !self.scene.cam.inside && !self.dir.in_ck {
            self.scene.cam.orbit(full_dt * 25.0, 0.0);
        }
        crate::ui::particles::set_enabled(self.particles_on);
        self.scene.cam.update(full_dt);
    }

    /// Cykl pracy samolotu: czas, wybór etapu, stan samolotu i kamera podjeżdżająca do zdarzeń.
    fn tick_cycle(&mut self, m: crate::lesson::CyMode, p: &mut PlaneState, dt: f32) {
        use crate::cy;
        use crate::lesson::{CyMode, EP};
        let (st, gv) = if m == CyMode::Home {
            (cy::St::showcase(), 0.0)
        } else {
            // etap wybrany na liście – przeskok na jego początek
            let want = self.target.e(EP::CyStage).round() as i32;
            if want != self.cy_stage {
                self.cy_t = cy::segs()[want.clamp(0, cy::N_SEG as i32 - 1) as usize].t0 + 0.001;
            } else {
                self.cy_t = (self.cy_t + dt) % cy::total();
            }
            let (i, t, k) = cy::at(self.cy_t);
            self.cy_stage = i as i32;
            self.target.eng[EP::CyStage as usize] = i as f32;
            let st = cy::state(i, t);
            if self.cy_ev != (i, k) {
                self.cy_ev = (i, k);
                // ujęcie z chwili za dwie sekundy: kamera dojeżdża tam, gdzie rzecz się właśnie dzieje
                let soon = cy::state(i, t + 1.5);
                let (eye, target) = cy::anchor_view(cy::segs()[i].events[k].1, if soon.high == st.high { &soon } else { &st });
                self.fly(Shot { eye, target }, false);
            }
            // prędkość po ziemi (do przodu +, przy wypychaniu ujemna) z położenia chwilę wcześniej i później
            let hh = 0.05;
            let (a, b) = if t > hh { (cy::state(i, t - hh), st) } else { (st, cy::state(i, t + hh)) };
            let gv = if st.h > 0.01 { 0.0 } else { ((b.u - a.u) * st.psi.cos() + (b.v - a.v) * st.psi.sin()) / hh };
            (st, gv)
        };
        *p = PlaneState {
            flaps: st.flaps,
            spoilers: st.spoiler,
            roll: st.surf[0],
            pitch: st.surf[1],
            yaw: st.surf[2],
            gear_up: st.gear_up,
            thrust: st.n1 / 100.0,
            nav: st.lights.nav,
            beacon: st.lights.beacon,
            strobe: st.lights.strobe,
            landing: st.lights.land,
            taxi: st.lights.taxi && st.gear_up < 0.5,
            // LOGO w AUTO: na ziemi i z wysuniętymi klapami; startowe – na pasie razem z lądowania i kołowania;
            // zjazdu z pasa – na ziemi w zakręcie bez reflektorów lądowania; ładownia – przy otwartych drzwiach;
            // wnęka przednia – na postoju (obchód przed lotem)
            logo: st.lights.nav && (!st.flight || st.flaps > 0.05),
            takeoff: !st.flight && st.lights.land && st.lights.taxi && st.n1 > 40.0,
            turnoff: !st.flight && st.lights.taxi && !st.lights.land && st.steer.abs() > 0.08,
            cargo_fl: st.cargo.is_some_and(|t| cy::cargo_door(t) > 0.05),
            well: !st.flight && st.lights.nav && !st.lights.beacon && st.gear_up < 0.5,
            air: if st.flight { 1.0 } else { 0.0 },
            att_pitch: st.pitch.to_radians(),
            snap: true,
            pivot: cy::PIVOT,
            // w powietrzu amortyzatory się rozprężają
            stroke: -st.h.min(0.4),
            stroke_nose: -(st.pitch * 0.1).clamp(0.0, 0.3).max(st.h.min(0.3)),
            steer: st.steer,
            ground_v: [gv; 3],
            doors: st.doors,
            gpu: st.gpu,
            truck: st.fuel,
            hose: st.hose,
            ..Default::default()
        };
        self.cy = Some(st);
    }

    /// Siatki lotniska i załadunku na karcie graficznej (raz, przy pierwszym użyciu).
    fn upload_world(&mut self, rs: &eframe::egui_wgpu::RenderState) {
        if self.world_ready {
            return;
        }
        if let Some(r) = self.scene.renderer.as_mut() {
            for (k, b) in crate::model::world::build().iter().enumerate() {
                r.set_mesh(rs, 2 + k, &b.verts, &b.idx);
            }
            self.world_ready = true;
        }
    }

    /// Rysuje scenę 3D w prostokącie `rect`.
    pub fn draw_scene(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, rect: egui::Rect) {
        let Some(rs) = frame.wgpu_render_state() else { return };
        let ppp = ui.ctx().pixels_per_point();
        let size = [(rect.width() * ppp).round() as u32, (rect.height() * ppp).round() as u32];
        if size[0] < 2 || size[1] < 2 {
            return;
        }
        self.scene.aspect = rect.width() / rect.height();
        self.scene.rect = rect;
        crate::ui::particles::set_camera(self.scene.cam.view_proj(self.scene.aspect), [rect.left(), rect.top(), rect.width(), rect.height()]);
        let emode = self.engine_mode();
        if self.eng.dirty {
            if let Some(r) = self.scene.renderer.as_mut() {
                r.set_mesh(rs, 1, &self.eng.engine.mesh.verts, &self.eng.engine.mesh.idx);
                self.eng.dirty = false;
            }
        }
        let lesson = self.screen == Screen::Lesson;
        let plane = self.plane_visible();
        let focus = if lesson { self.tab().focus.map(Self::gpu_part).unwrap_or(0) } else { 0 };
        // ujęcie w kokpicie: bez przekrojów modułu (przekrój połowy samolotu przeciąłby też kokpit)
        let in_ck = self.dir.in_ck;
        // zakładka o ciśnieniu, etap upustu: lewy silnik w przekroju – widać sprężarkę, z której bierze się powietrze
        let bleed = lesson && self.tab().story == Some(crate::story::Story::Fus(crate::fus::FusMode::Press)) && self.target.on(crate::lesson::EP::Run)
            && crate::story::stage_at(crate::fus::stages(crate::fus::FusMode::Press), self.story_t) == 0;
        let cutaway = lesson && (self.tab().cutaway || bleed) && !in_ck;
        let mut draws = Vec::new();
        if plane {
            draws.push(crate::render::Draw { mesh: 0, nodes: self.scene.nodes.clone(), mirror: false, part_base: 0, cut: false, flame: 0.0, blur: (0, 1), flex: self.live.plane.flex, whole: false });
        }
        // silniki: ten sam szczegółowy model na obu skrzydłach (lewy – z przekrojem, prawy – lustrzany)
        // kręcące się wirniki rozmyte jak w oku: kilka próbek w czasie naświetlania 1/120 s, każda na swoich pikselach
        const BLUR_K: usize = 8;
        let blur = self.eng.blur_nodes(1.0 / 120.0, BLUR_K);
        for left in [true, false] {
            if !left && !plane {
                continue;
            }
            let mount = self.eng_on_wing(left);
            let d = |nodes: &[glam::Mat4], blur: (u32, u32)| crate::render::Draw { mesh: 1, nodes: nodes.iter().map(|n| mount * *n).collect(), mirror: !left, part_base: ENG_BASE, cut: left, flame: self.eng.flame, blur, flex: 0.0, whole: false };
            match &blur {
                None => draws.push(d(&self.eng.nodes, (0, 1))),
                Some((base, samples)) => {
                    draws.push(d(base, (0, 1)));
                    for (i, s) in samples.iter().enumerate() {
                        draws.push(d(s, (i as u32, BLUR_K as u32)));
                    }
                }
            }
        }
        // moduł kadłuba, załadunek: drzwi ładowni, podnośniki, pociągi wózków i kontenery z modelu obsługi
        // naziemnej, ustawione przy samolocie (bez lotniska); załadowane kontenery zostają w ładowniach
        let fus_cargo = (lesson && !in_ck && self.tab().story == Some(crate::story::Story::Fus(crate::fus::FusMode::Cargo)))
            .then(|| crate::fus::cargo_t(if self.target.on(crate::lesson::EP::Run) { self.story_t } else { -1.0 }));
        if let Some(ct) = fus_cargo {
            self.upload_world(rs);
            let mut st = crate::cy::St::parked();
            st.cargo = Some(ct);
            if let Some(n) = crate::model::world::pose_cargo_keep(&st, true) {
                let anchor = self.scene.nodes[node::STATIC as usize];
                draws.push(crate::render::Draw { mesh: 3, nodes: n.into_iter().map(|m| anchor * m).collect(), mirror: false, part_base: 0, cut: false, flame: 0.0, blur: (0, 1), flex: 0.0, whole: true });
            }
        }
        // lotnisko, pojazdy i ludzie (siatki wysyłane na kartę przy pierwszym użyciu)
        if let Some(st) = self.cy {
            if !self.world_ready {
                if let Some(r) = self.scene.renderer.as_mut() {
                    for (k, b) in crate::model::world::build().iter().enumerate() {
                        r.set_mesh(rs, 2 + k, &b.verts, &b.idx);
                    }
                    self.world_ready = true;
                }
            }
            if st.airport() {
                let d = |mesh: usize, nodes: Vec<glam::Mat4>| crate::render::Draw { mesh, nodes, mirror: false, part_base: 0, cut: false, flame: 0.0, blur: (0, 1), flex: 0.0, whole: false };
                draws.push(d(2, crate::model::world::pose(&st, self.time as f32)));
                if let Some(n) = crate::model::world::pose_cargo(&st) {
                    draws.push(d(3, n));
                }
            }
        }
        // wiry brzegowe: mały samolot lecący w śladzie, kołysany przez wir
        if lesson && plane && self.tab().tl == Some(crate::tl::TlMode::Vortex) && self.target.on(crate::lesson::EP::WFollow) {
            if let Some(r) = self.scene.renderer.as_mut() {
                if !self.jet_ready {
                    let b = crate::model::minijet::build();
                    r.set_mesh(rs, JET_MESH, &b.verts, &b.idx);
                    self.jet_ready = true;
                }
                let v = crate::wl::vortex(&crate::tl::Params::of(&self.target));
                draws.push(crate::render::Draw { mesh: JET_MESH, nodes: vec![v.follower(self.time as f32)], mirror: false, part_base: 0, cut: false, flame: 0.0, blur: (0, 1), flex: 0.0, whole: false });
            }
        }
        let axis = self.eng_mount().transform_point3(Vec3::ZERO);
        let mut f = Frame {
            view_proj: self.scene.cam.view_proj(self.scene.aspect),
            eye: self.scene.cam.eye(),
            draws,
            time: self.time as f32,
            hover: self.hover.map(Self::gpu_part).unwrap_or(0),
            focus,
            night: self.night,
            ground: self.live.plane.air < 0.5,
            shadows: if self.live.plane.air > 0.5 { 0.0 } else if self.scene.cam.inside { 0.4 } else { 1.0 },
            cut: cutaway.then_some((axis, 20.0)),
            xray: false,
            xray_x: (self.live.plane.tail_open && emode.is_none() && !in_ck).then_some(22.5),
            fill: cutaway || self.scene.cam.inside,
            inside: self.scene.cam.inside,
            half: if lesson && emode.is_none() && !in_ck { self.tab().half } else { 0.0 },
            cargo: match if lesson { self.tab().story } else { None } {
                // kontenery w ładowniach rysuje model załadunku – własne kontenery samolotu schowane
                Some(crate::story::Story::Fus(crate::fus::FusMode::Cargo)) => (-100.0, 100.0),
                _ => (100.0, -100.0),
            },
            // plaster skrzydła; w widoku 3D – większy wycinek od silnika do tej samej ścianki
            slab: if lesson && emode.is_none() && !in_ck && self.tab().tl.is_some_and(crate::tl::TlMode::slice) {
                Some(if self.target.on(crate::lesson::EP::WDim) { (crate::wl::PIECE_Z0, crate::wl::SLAB.1) } else { crate::wl::SLAB })
            } else {
                None
            },
            screens: Vec::new(),
            glow: 0,
            studio: false,
            cut_lower: false,
            airport: None,
            lights: Vec::new(),
            // cząsteczki zebrane przez nakładki w poprzedniej klatce (nakładki rysują się po scenie)
            streaks: crate::ui::particles::ready(),
            ppp,
        };
        // reflektory i lampy samolotu oświetlają scenę (zgaszone mają węzeł o zerowej skali)
        if plane {
            let nodes = &self.scene.nodes;
            f.lights = self
                .scene
                .plane
                .lights
                .iter()
                .filter_map(|l| {
                    let m = nodes[l.node as usize];
                    (m.determinant().abs() > 1e-9).then(|| crate::render::SceneLight { pos: (m * crate::model::a350::flex_mat(l.pos.z, self.live.plane.flex)).transform_point3(l.pos), dir: m.transform_vector3(l.dir).normalize_or(l.dir), rgb: l.rgb, power: l.power, cone: l.cone, range: l.range })
                })
                .collect();
        }
        if let Some(st) = self.cy {
            f.ground = st.airport();
            f.shadows = if st.airport() { 1.0 } else { 0.0 };
            f.airport = st.airport().then_some([st.u, st.v, st.psi, st.h]);
        }
        if let Some(mode) = emode {
            use crate::lesson::EP;
            let t = &self.target;
            f.hover = self.eng.hover.map(|p| p + ENG_BASE).unwrap_or(0);
            f.focus = self.eng.selected.map(|p| p + ENG_BASE).unwrap_or(0);
            f.cut = (t.on(EP::Cut) || mode == crate::lesson::EMode::Accessories).then_some((axis, 20.0));
            f.fill = true;
            f.cut_lower = mode == crate::lesson::EMode::Accessories;
            // silnik pokazany osobno (inny układ, rozkład) – w studiu; na samolocie – na płycie lotniska
            if !plane {
                f.ground = false;
                f.studio = true;
                f.shadows = 0.55;
            }
            f.glow = match mode {
                crate::lesson::EMode::AirPath if t.on(EP::Follow) => crate::engine_scene::EngScene::zone(self.eng.parcel).0.id() + ENG_BASE,
                _ => 0,
            };
        }
        // ekrany kokpitu: obraz malowany do atlasu i nakładany na szybki ekranów w scenie
        let screens = if lesson { crate::ui::ck_ui::screens(self, ui.ctx()) } else { None };
        if let Some(r) = self.scene.renderer.as_mut() {
            if let Some((prims, quads)) = screens {
                r.paint_screens(rs, &prims);
                f.screens = quads;
            }
            let id = r.render(rs, size, &f);
            ui.painter().image(id, rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
        }
        // drugi ekran: sam samolot (kokpit) z kamery za fotelami, bez przekrojów, cząsteczek i reflektorów z cieniem
        if self.inset.vis > 0.01 && plane {
            let (vp, eye) = crate::ui::inset::view(self);
            let fi = Frame {
                view_proj: vp,
                eye,
                draws: f.draws.iter().filter(|d| d.mesh == 0).cloned().collect(),
                time: f.time,
                hover: 0,
                focus: 0,
                night: f.night,
                ground: f.ground,
                shadows: 0.0,
                cut: None,
                xray: false,
                xray_x: None,
                fill: true,
                inside: true,
                half: 0.0,
                cargo: f.cargo,
                slab: None,
                cut_lower: false,
                studio: false,
                airport: f.airport,
                screens: std::mem::take(&mut f.screens),
                glow: 0,
                lights: f.lights.iter().filter(|l| l.cone <= 0.0).copied().collect(),
                streaks: Default::default(),
                ppp,
            };
            let isz = crate::ui::inset::image_size(self, ppp);
            if let Some(r) = self.scene.renderer.as_mut() {
                self.inset.tex = Some(r.render_inset(rs, isz, &fi));
            }
        }
    }

    /// Punkt świata → punkt ekranu (None – za kamerą).
    pub fn project(&self, p: Vec3) -> Option<egui::Pos2> {
        let c = self.scene.cam.view_proj(self.scene.aspect) * p.extend(1.0);
        if c.w <= 0.01 {
            return None;
        }
        let n = c.truncate() / c.w;
        let r = self.scene.rect;
        Some(egui::pos2(r.left() + (n.x * 0.5 + 0.5) * r.width(), r.top() + (0.5 - n.y * 0.5) * r.height()))
    }

    /// Punkt w układzie sceny silnika (lewy silnik) → punkt ekranu.
    pub fn project_e(&self, p: Vec3) -> Option<egui::Pos2> {
        self.project(self.eng_mount().transform_point3(p))
    }

    fn ray_at(&self, pos: egui::Pos2) -> (Vec3, Vec3) {
        let r = self.scene.rect;
        let ndc = [((pos.x - r.left()) / r.width()) * 2.0 - 1.0, 1.0 - ((pos.y - r.top()) / r.height()) * 2.0];
        self.scene.cam.ray(self.scene.aspect, ndc)
    }

    /// Część lewego silnika pod kursorem (zakładki silnika) – gdy nic nie zasłania jej od strony kamery.
    pub fn pick_engine(&self, pos: egui::Pos2) -> Option<u32> {
        let (o, d) = self.ray_at(pos);
        let (part, t) = self.eng.picker.pick(o, d, &self.eng_nodes(true))?;
        if self.plane_visible() && self.scene.picker.pick(o, d, &self.scene.nodes).is_some_and(|(_, tp)| tp < t) {
            return None;
        }
        crate::model::engine::info(part).map(|_| part)
    }

    /// Część samolotu pod kursorem (silniki to osobne siatki – trafienie w nie to „silnik”).
    pub fn pick(&self, pos: egui::Pos2) -> Option<Part> {
        let (o, d) = self.ray_at(pos);
        let mut best = self.scene.picker.pick(o, d, &self.scene.nodes);
        for left in [true, false] {
            if let Some((_, t)) = self.eng.picker.pick(o, d, &self.eng_nodes(left)) {
                if best.is_none_or(|(_, b)| t < b) {
                    best = Some((Part::Engine.id(), t));
                }
            }
        }
        Part::from_id(best?.0)
    }
}

impl App {
    fn preview_camera() -> Option<Shot> {
        let input = std::env::var("OPENLEARN_CAM").ok()?;
        let values = input.split(',').map(|x| x.trim().parse::<f32>()).collect::<Result<Vec<_>, _>>().ok()?;
        let [x, y, z, tx, ty, tz] = values[..] else { return None };
        let shot = Shot { eye: Vec3::new(x, y, z), target: Vec3::new(tx, ty, tz) };
        (shot.eye.is_finite() && shot.target.is_finite() && shot.eye.distance(shot.target) > 0.001).then_some(shot)
    }

    fn preview_location(&mut self, at: &str) {
        let (m, t) = at.split_once(':').unwrap_or((at, "0"));
        let module = self.topic().module(m);
        let tab = t.parse().unwrap_or(0);
        self.go(Loc { topic: 0, module, tab });
    }

    /// Zrzuty do dokumentacji: `OPENLEARN_SHOT=plik.png` i opcjonalnie `OPENLEARN_AT=moduł:zakładka`
    /// (`-` – widok całości, `home` – strona główna). Program ustawia widok, czeka i kończy pracę.
    fn auto_shot(&mut self, ctx: &egui::Context) {
        let frame = ctx.cumulative_frame_nr();
        let Ok(path) = std::env::var("OPENLEARN_SHOT") else {
            // Samo OPENLEARN_CAM otwiera interaktywny podgląd bez blokowania kamery.
            if frame == 2 {
                if let Some(shot) = Self::preview_camera() {
                    if let Ok(at) = std::env::var("OPENLEARN_AT") {
                        self.preview_location(&at);
                    } else {
                        self.open_topic(0);
                    }
                    self.scene.cam.set(shot);
                }
            }
            return;
        };
        // OPENLEARN_CAM=ox,oy,oz,cx,cy,cz – stałe ujęcie (oko, cel w układzie samolotu) do zrzutów
        if frame > 2 {
            if let Some(shot) = Self::preview_camera() {
                self.scene.cam.set(shot);
            }
        }
        if frame == 2 {
            // okno zrzutu zawsze pełnej wielkości (system potrafi otworzyć je zminimalizowane)
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1480.0, 920.0)));
            let at = std::env::var("OPENLEARN_AT").unwrap_or_else(|_| "-:0".into());
            if at != "home" {
                self.preview_location(&at);
                // OPENLEARN_INSET – drugi ekran od razu powiększony (do zrzutów)
                if std::env::var_os("OPENLEARN_INSET").is_some() {
                    self.inset.show(crate::ckdir::Spot::Ecam, "Ekran z kokpitu powiększony na chwilę – tu podpis, co na nim widać.");
                }
                if std::env::var_os("OPENLEARN_RUN").is_some() {
                    self.target.eng[crate::lesson::EP::Run as usize] = 1.0;
                }
                // OPENLEARN_SET=nr=wartość,… – parametry silnika do zrzutów
                if let Ok(set) = std::env::var("OPENLEARN_SET") {
                    for kv in set.split(',') {
                        if let Some((k, v)) = kv.split_once('=') {
                            if let (Ok(k), Ok(v)) = (k.parse::<usize>(), v.parse::<f32>()) {
                                if k < crate::lesson::EP::N {
                                    self.target.eng[k] = v;
                                }
                            }
                        }
                    }
                }
                // OPENLEARN_EL=n – kliknięty podpis elementu modułu (dymek z opisem) do zrzutów
                if let Some(e) = std::env::var("OPENLEARN_EL").ok().and_then(|v| v.parse::<usize>().ok()) {
                    self.element = Some(e);
                }
                if let Some(s) = std::env::var("OPENLEARN_PLAY").ok().and_then(|v| v.parse::<f64>().ok()) {
                    if let Some(c) = self.tab().controls.iter().find_map(|c| if let crate::lesson::Ctl::Play { anim, .. } = c { Some(*anim) } else { None }) {
                        self.play(c);
                        if let Some(r) = self.running.as_mut() {
                            r.start -= s;
                        }
                    } else if self.tab().story.is_some() {
                        // scenariusz etapami: od razu w chwili `s`
                        self.story_t = s as f32;
                    }
                }
            }
        }
        // OPENLEARN_CY=etap:s – etap (od 0) i czas w nim w cyklu „Od lądowania do lądowania”
        if frame == 3 {
            if let Some(t) = std::env::var("OPENLEARN_CY").ok().and_then(|v| v.split_once(':').and_then(|(i, t)| Some(crate::cy::segs().get(i.parse::<usize>().ok()?)?.t0 + t.parse::<f32>().ok()?))) {
                self.cy_t = t;
                self.cy_stage = crate::cy::at(t).0 as i32;
                self.target.eng[crate::lesson::EP::CyStage as usize] = self.cy_stage as f32;
            }
        }
        // OPENLEARN_NEXT=klatka:zakładka – przejście do innej zakładki tego samego modułu w trakcie (jak kliknięcie)
        if let Some((f, t)) = std::env::var("OPENLEARN_NEXT").ok().and_then(|v| v.split_once(':').and_then(|(f, t)| Some((f.parse::<u64>().ok()?, t.parse::<usize>().ok()?)))) {
            if frame == f {
                self.go(Loc { tab: t, ..self.loc });
            }
        }
        // OPENLEARN_CAM=ex,ey,ez,tx,ty,tz – ujęcie kamery do zrzutu (ustawiane tuż przed zrzutem, żeby zmiana
        // etapu historii go nie nadpisała)
        let at_frame = std::env::var("OPENLEARN_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(240u64);
        if frame == at_frame.saturating_sub(30).max(120) {
            if let Some(shot) = Self::preview_camera() {
                let inside = self.scene.cam.inside;
                self.scene.cam.set(shot);
                self.scene.cam.inside = inside;
            }
        }
        if frame == at_frame {
            log::info!("kamera: oko {:?}, cel {:?}, silnik {:?}", self.scene.cam.eye(), self.scene.cam.target(), self.eng_mount().transform_point3(Vec3::ZERO));
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
        let shot = ctx.input(|i| i.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None }));
        if let Some(img) = shot {
            let [w, h] = img.size;
            let bytes: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
            if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                if let Err(e) = buf.save(&path) {
                    log::error!("zrzut: {e}");
                }
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

/// `OPENLEARN_FPS` – co 240 klatek w logu: średni czas pracy procesora nad klatką i średni odstęp klatek.
fn frame_stats(cpu: f32, dt: f32) {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    static N: AtomicU32 = AtomicU32::new(0);
    static CPU: AtomicU32 = AtomicU32::new(0);
    static DT: AtomicU32 = AtomicU32::new(0);
    if !*ON.get_or_init(|| std::env::var_os("OPENLEARN_FPS").is_some()) {
        return;
    }
    let add = |a: &AtomicU32, v: f32| a.store((f32::from_bits(a.load(Relaxed)) + v).to_bits(), Relaxed);
    add(&CPU, cpu);
    add(&DT, dt);
    let n = N.fetch_add(1, Relaxed) + 1;
    if n == 240 {
        let k = 1000.0 / n as f32;
        log::info!("klatka: procesor {:.2} ms, odstęp {:.2} ms", f32::from_bits(CPU.swap(0, Relaxed)) * k, f32::from_bits(DT.swap(0, Relaxed)) * k);
        N.store(0, Relaxed);
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let dt = ctx.input(|i| i.stable_dt).min(0.1);
        let t0 = std::time::Instant::now();
        // cząsteczki z poprzedniej klatki idą do renderera, nakładki tej klatki zbierają nowe
        crate::ui::particles::begin_frame();
        crate::ui::card::begin();
        self.tick(dt);
        ui::keys(self, ctx);
        match self.screen {
            Screen::Home => ui::home::show(self, ctx, frame),
            Screen::Lesson => ui::player::show(self, ctx, frame),
        }
        ui::palette::show(self, ctx);
        self.auto_shot(ctx);
        frame_stats(t0.elapsed().as_secs_f32(), ctx.input(|i| i.unstable_dt));
        // scena żyje: animacje, przeloty kamery, obracający się model na stronie głównej
        ctx.request_repaint();
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        // zrzuty do dokumentacji nie nadpisują miejsca w lekcji ani ustawień widoku użytkownika
        if std::env::var_os("OPENLEARN_SHOT").is_some() {
            return;
        }
        eframe::set_value(storage, STORE_KEY, &self.loc);
        eframe::set_value(storage, VIEW_KEY, &(self.particles_on, self.rotate_on));
    }
}
