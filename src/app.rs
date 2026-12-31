//! Stan programu: gdzie jesteśmy (strona główna, model, podzespół, scenariusz), scena 3D i jej animacja.

use eframe::egui;
use glam::Vec3;

use crate::camera::{Camera, Shot};
use crate::lesson::{Anim, SceneState, Topic};
use crate::model::a320::{node, Part, Plane, PlaneState};
use crate::model::Picker;
use crate::render::{Frame, Renderer};
use crate::ui;

/// Miejsce w lekcji.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Loc {
    pub topic: usize,
    /// Podzespół; `None` – cały model (albo scenariusz).
    pub module: Option<usize>,
    /// Scenariusz: kategoria i pozycja na jej liście.
    #[serde(default)]
    pub scene: Option<(usize, usize)>,
}

impl Loc {
    pub fn whole(topic: usize) -> Self {
        Self { topic, module: None, scene: None }
    }
    pub fn module(topic: usize, m: usize) -> Self {
        Self { topic, module: Some(m), scene: None }
    }
    pub fn scene(topic: usize, at: (usize, usize)) -> Self {
        Self { topic, module: None, scene: Some(at) }
    }
    fn valid(&self, topics: &[Topic]) -> bool {
        topics.get(self.topic).is_some_and(|t| self.module.is_none_or(|m| m < t.modules.len()) && self.scene.is_none_or(|s| self.module.is_none() && t.scenario(s).is_some()))
    }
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
    /// Laboratorium zakładki od nowa (scenariusz APU).
    Lab,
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
    /// Wariant pokazany w module „Warianty” (0 – zestaw domyślny, siatka modelu `plane`).
    pub variant: usize,
    pub var: Option<crate::model::a320_variant::Built>,
}

impl Scene3d {
    pub fn lamps(&self) -> &[(glam::Vec3, [u8; 3], u32)] {
        self.var.as_ref().map_or(&self.plane.lamps, |v| &v.lamps)
    }
    pub fn lights(&self) -> &[crate::model::a320::Light] {
        self.var.as_ref().map_or(&self.plane.lights, |v| &v.lights)
    }

    /// Podmienia siatkę na wariant `want` (tylko gdy się zmienił).
    fn set_variant(&mut self, rs: &eframe::egui_wgpu::RenderState, want: usize) {
        use crate::model::a320_variant::{build, SPECS};
        let want = want.min(SPECS.len() - 1);
        if want == self.variant {
            return;
        }
        let Some(r) = self.renderer.as_mut() else { return };
        self.variant = want;
        if want == 0 {
            r.set_mesh(rs, 0, &self.plane.mesh.verts, &self.plane.mesh.idx);
            self.picker = Picker::new(&self.plane.mesh);
            self.var = None;
        } else {
            let b = build(&self.plane, &SPECS[want]);
            r.set_mesh(rs, 0, &b.mesh.verts, &b.mesh.idx);
            self.picker = Picker::new(&b.mesh);
            self.var = Some(b);
        }
    }
}

pub struct App {
    pub topics: Vec<Topic>,
    pub screen: Screen,
    pub loc: Loc,
    pub scene: Scene3d,
    /// Stan ustawiony kontrolkami (cel), stan widoczny (dochodzi do celu płynnie).
    pub target: SceneState,
    pub live: SceneState,
    pub night: f32,
    pub running: Option<Running>,
    pub caption: Option<&'static str>,
    pub hover: Option<Part>,
    pub palette: Option<ui::palette::Palette>,
    pub time: f64,
    pub help: bool,
    /// Ustawienia widoku z górnego paska (wspólne dla całej aplikacji, zapamiętywane): cząsteczki,
    /// obracanie widoku.
    pub particles_on: bool,
    pub rotate_on: bool,
    pub update: crate::updater::Shared,
    /// Zakończony scenariusz, który można powtórzyć przyciskiem w górnym pasku.
    pub replay: Option<Replay>,
    /// Kliknięty podpis podzespołu – kamera stoi blisko tej części.
    pub element: Option<usize>,
    /// Rozwinięta kategoria scenariuszy i lista podzespołów w panelu po prawej.
    pub open_cat: Option<usize>,
    pub open_parts: bool,
    /// Po zmianie miejsca panel przewija się do wybranej pozycji (licznik klatek).
    pub reveal: u8,
    /// Laboratorium zakładki (mała symulacja: położenie samolotu, stery, opływ).
    pub tl: crate::tl::Sim,
}

const STORE_KEY: &str = "miejsce";
const VIEW_KEY: &str = "widok";

fn rest_state() -> SceneState {
    SceneState { plane: PlaneState::default(), night: false, par: crate::lesson::par_defaults() }
}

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
        let loc = saved.filter(|l| l.valid(&topics)).unwrap_or(Loc::whole(0));
        let first = &topics[0].tour[0];
        let cam = Camera::new(Shot { eye: first.view.eye * 1.25, target: first.view.target });
        let update: crate::updater::Shared = std::sync::Arc::new(std::sync::Mutex::new(crate::updater::State::Idle));
        if std::env::var_os("OPENLEARN_SHOT").is_none() {
            crate::updater::check(update.clone());
        }
        let state = rest_state();
        Self {
            topics,
            screen: Screen::Home,
            loc,
            scene: Scene3d { renderer, plane, picker, cam, nodes: vec![glam::Mat4::IDENTITY; node::COUNT], aspect: 1.6, rect: egui::Rect::NOTHING, variant: 0, var: None },
            target: state,
            live: state,
            night: 0.0,
            running: None,
            caption: None,
            hover: None,
            palette: None,
            time: 0.0,
            help: false,
            particles_on: view.0,
            rotate_on: view.1,
            update,
            replay: None,
            element: None,
            open_cat: loc.scene.map(|s| s.0),
            open_parts: true,
            reveal: 0,
            tl: crate::tl::Sim::default(),
        }
    }

    pub fn topic(&self) -> &Topic {
        &self.topics[self.loc.topic]
    }

    pub fn tab(&self) -> &crate::lesson::Tab {
        let t = self.topic();
        match self.loc.scene.and_then(|s| t.scenario(s)) {
            Some(s) => &s.tab,
            None => t.home(self.loc.module),
        }
    }

    /// Podzespół albo widok całości – tylko tu są podpisy części i samolot jest klikalny (złota zasada).
    pub fn module_home(&self) -> bool {
        self.screen == Screen::Lesson && self.loc.scene.is_none()
    }

    /// Ujęcie z danych lekcji (z wnętrza – razem z samolotem).
    fn fly_view(&mut self, s: Shot, inside: bool) {
        // ujęcia z wnętrza (kokpit, kabina) jadą z samolotem – także gdy ten przechyla się w locie
        if inside {
            let world = self.scene.nodes[node::WORLD as usize];
            self.scene.cam.fly_to_local(s, glam::Vec3::Y, world);
        } else {
            self.scene.cam.fly_to(s, false);
        }
    }

    /// Kliknięcie podpisu podzespołu: zbliżenie na tę część z opisem; `None` – powrót do widoku podzespołu.
    pub fn zoom_element(&mut self, i: Option<usize>) {
        let Some(m) = self.loc.module else { return };
        let view = self.tab().view;
        let at = i.and_then(|i| self.topic().modules[m].elements.get(i)).map(|e| e.at);
        self.element = at.and(i);
        let home = Shot { eye: view.eye, target: view.target };
        // przekroje i wnętrza: część widać przez zdjętą ścianę, więc kierunek zostaje; z zewnątrz – ujęcie, w którym
        // nic części nie zasłania (np. gondola silnika podwozia)
        let open = view.inside || self.tab().half != 0.0 || self.tab().cutaway;
        let shot = at.map_or(home, |at| {
            let s = close_up(home, at, view.inside);
            if open { s } else { clear_shot(s, |o, d| self.scene.picker.pick(o, d, &self.scene.nodes).map(|h| h.1)) }
        });
        self.fly_view(shot, view.inside);
    }

    /// Przejście do miejsca w lekcji: kamera przelatuje, stan sceny wraca do ustawień zakładki.
    pub fn go(&mut self, loc: Loc) {
        self.screen = Screen::Lesson;
        self.loc = loc;
        let tab = self.tab();
        let (view, scene, auto) = (tab.view, tab.scene, tab.auto);
        self.fly_view(Shot { eye: view.eye, target: view.target }, view.inside);
        self.scene.cam.min_hfov = if view.wide > 0.0 { view.wide } else { 56.0 }.to_radians();
        self.target = scene;
        self.running = auto.map(|a| Running { anim: a, start: self.time, looping: true });
        self.caption = None;
        self.replay = None;
        self.element = None;
        if let Some((c, _)) = loc.scene {
            self.open_cat = Some(c);
        }
        self.reveal = 3;
        self.tl = crate::tl::Sim::default();
        // scenariusze ruszają same (bez przycisku „Rozpocznij”); po końcu – „Jeszcze raz” w górnym pasku
        let play = self.tab().controls.iter().find_map(|c| if let crate::lesson::Ctl::Play { anim, .. } = c { Some(*anim) } else { None });
        if self.running.is_none() {
            if let Some(a) = play {
                self.running = Some(Running { anim: a, start: self.time, looping: false });
            }
        }
    }

    /// Powtórzenie zakończonego scenariusza.
    pub fn do_replay(&mut self) {
        match self.replay.take() {
            Some(Replay::Anim(a)) => self.play(a),
            Some(Replay::Lab) => self.tl = crate::tl::Sim::default(),
            None => {}
        }
    }

    pub fn open_topic(&mut self, topic: usize) {
        self.go(Loc::whole(topic));
    }

    pub fn open_module(&mut self, module: usize) {
        self.go(Loc::module(self.loc.topic, module));
    }

    /// Miejsce obok bieżącego: scenariusze jeden po drugim przez wszystkie kategorie, podzespoły po kolei.
    pub fn beside(&self, d: i32) -> Option<Loc> {
        let (t, k) = (self.topic(), self.loc.topic);
        if let Some(s) = self.loc.scene {
            let all: Vec<_> = t.scenario_order().collect();
            let i = all.iter().position(|x| *x == s)? as i32 + d;
            return all.get(usize::try_from(i).ok()?).map(|x| Loc::scene(k, *x));
        }
        match self.loc.module.map_or(-1, |m| m as i32) + d {
            -1 if d < 0 => Some(Loc::whole(k)),
            i if i >= 0 && (i as usize) < t.modules.len() => Some(Loc::module(k, i as usize)),
            _ => None,
        }
    }

    pub fn step(&mut self, d: i32) {
        if let Some(l) = self.beside(d) {
            self.go(l);
        }
    }

    pub fn home(&mut self) {
        self.screen = Screen::Home;
        self.running = None;
        self.caption = None;
        self.target = rest_state();
    }

    /// Wstecz: zbliżenie części → podzespół albo scenariusz → cały model → strona główna programu.
    pub fn back(&mut self) {
        if self.palette.is_some() {
            self.palette = None;
        } else if self.help {
            self.help = false;
        } else if self.screen == Screen::Home {
        } else if self.element.is_some() {
            self.zoom_element(None);
        } else if self.loc.module.is_some() || self.loc.scene.is_some() {
            self.go(Loc::whole(self.loc.topic));
        } else {
            self.home();
        }
    }

    /// Przelot kamery na polecenie modułu.
    pub fn fly(&mut self, s: Shot, inside: bool) {
        self.scene.cam.fly_to(s, inside);
    }

    pub fn play(&mut self, anim: Anim) {
        self.running = Some(Running { anim, start: self.time, looping: false });
    }

    /// Animacja: scenariusz, dojście stanu do celu, kamera.
    fn tick(&mut self, dt: f32) {
        self.time += dt as f64;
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
            goal = rest_state();
        }
        // w locie samolot obraca się zgodnie ze sterami (w cyklu lotu położenie ustawia scenariusz)
        if goal.plane.air > 0.5 && goal.par[crate::lesson::EP::Apt as usize] < 0.5 {
            goal.plane.bank = goal.plane.roll * 30f32.to_radians();
            goal.plane.att_pitch = goal.plane.pitch * 8f32.to_radians();
            goal.plane.att_yaw = goal.plane.yaw * 10f32.to_radians();
        }
        // laboratorium: położenie samolotu i stery z małej symulacji zakładki
        if let Some(m) = if self.screen == Screen::Lesson { self.tab().tl } else { None } {
            let pr = crate::tl::Params::of(&self.target);
            let (first, prev) = (self.tl.mode != Some(m), self.tl.view_key);
            self.tl.step(m, &pr, dt);
            // ujęcie zależne od ustawień (ujęcia wirów, widok 3D wycinka skrzydła)
            let staged = match m {
                crate::tl::TlMode::Door(dm) => Some(crate::dr::view(dm, self.tl.view_key.max(0) as usize)),
                crate::tl::TlMode::Fus(fm) => Some(crate::fu::view(fm, self.tl.view_key.max(0) as usize)),
                crate::tl::TlMode::Rec(rm) => Some(crate::rc::view(rm, self.tl.view_key.max(0) as usize)),
                crate::tl::TlMode::Elec(em) => Some(crate::el::view(em, self.tl.view_key.max(0) as usize)),
                _ => None,
            };
            if let crate::tl::TlMode::Ck(cm) = m {
                // kokpit: kamera jedzie z samolotem (przechyla się razem z nim)
                if first || prev != self.tl.view_key {
                    let (_, eye, target) = crate::ck::shot(cm, crate::ck::clock(cm, self.tl.t));
                    let world = self.scene.nodes[node::WORLD as usize];
                    self.scene.cam.fly_to_local(Shot { eye, target }, glam::Vec3::Y, world);
                }
                if crate::ck::done(cm, self.tl.t) && self.replay.is_none() {
                    self.replay = Some(Replay::Lab);
                }
            } else if let Some((eye, target, inside)) = staged {
                // przebiegi etapami (drzwi, kadłub): ujęcie każdego etapu, także z wnętrza kabiny
                if first || prev != self.tl.view_key {
                    self.fly(Shot { eye, target }, inside);
                }
            } else if !first && prev != self.tl.view_key {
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
            goal.plane.pivot = ps.pivot.unwrap_or(crate::ui::lab::CG);
            if let Some(th) = ps.thrust {
                goal.plane.thrust = th;
            }
            goal.plane.run = ps.run.unwrap_or(1.0);
            if let Some(d) = ps.doors {
                goal.plane.dr = d;
            }
            goal.plane.apu_lab = ps.apu;
            if ps.apu.is_some() || ps.ck.is_some() {
                goal.plane.apu = ps.apu_n;
            }
            goal.plane.ofv = ps.ofv.unwrap_or(1.0);
            goal.plane.masks = ps.masks;
            goal.plane.radar = ps.radar;
            goal.plane.rec = ps.rec;
            goal.plane.elec = ps.elec;
            goal.plane.ck = ps.ck;
            goal.plane.loading = ps.loading;
            if let Some(d) = ps.cargo_door {
                goal.plane.cargo = d;
            }
            if ps.loading.is_some() {
                // kontenery laboratorium zamiast stałych (te pojawiają się po jednym w zakładkach postoju)
                goal.plane.load = 0.0;
            }
            if let crate::tl::TlMode::Fus(fm) = m {
                if crate::fu::done(fm, self.tl.t) && self.replay.is_none() {
                    self.replay = Some(Replay::Lab);
                }
            }
            if let crate::tl::TlMode::Rec(rm) = m {
                if crate::rc::done(rm, self.tl.t) && self.replay.is_none() {
                    self.replay = Some(Replay::Lab);
                }
            }
            if let crate::tl::TlMode::Elec(em) = m {
                if crate::el::done(em, self.tl.t) && self.replay.is_none() {
                    self.replay = Some(Replay::Lab);
                }
            }
            if m == crate::tl::TlMode::Wx(crate::wx::WxMode::Pws) && crate::wx::approach(self.tl.t, pr.pws_on).done && self.replay.is_none() {
                self.replay = Some(Replay::Lab);
            }
            if let crate::tl::TlMode::Apu(am) = m {
                if self.tl.apu.done(am) && self.replay.is_none() {
                    self.replay = Some(Replay::Lab);
                }
            }
            goal.plane.spoilers = ps.spoil;
            goal.plane.flaps = ps.flaps;
            goal.plane.air = if ps.ground { 0.0 } else { 1.0 };
            goal.plane.gear_up = if ps.ground || ps.flaps > 0.5 { 0.0 } else { 1.0 };
            goal.plane.stroke = ps.stroke;
            goal.plane.stroke_nose = ps.stroke_nose;
            goal.plane.steer = ps.steer;
            if let Some([nav, beacon, strobe, landing, taxi]) = ps.lights {
                (goal.plane.nav, goal.plane.beacon, goal.plane.strobe, goal.plane.landing, goal.plane.taxi) = (nav, beacon, strobe, landing, taxi);
            }
            if let Some([logo, wing, turnoff]) = ps.extra {
                (goal.plane.logo, goal.plane.wing_light, goal.plane.turnoff) = (logo, wing, turnoff);
            }
            goal.plane.nav_vis = ps.nav_vis.unwrap_or([true; 3]);
            if let Some([u, v, h, alt]) = ps.apt {
                use crate::lesson::EP;
                for (k, x) in [(EP::Apt, 1.0), (EP::AptU, u), (EP::AptV, v), (EP::AptH, h), (EP::AptAlt, alt)] {
                    goal.par[k as usize] = x;
                }
            }
        }
        self.live.plane.approach(&goal.plane, dt);
        self.live.plane.spin(dt);
        self.live.par = goal.par;
        self.live.night = goal.night;
        let nt = if goal.night { 1.0 } else { 0.0 };
        self.night += (nt - self.night) * (dt * 2.5).min(1.0);
        self.scene.nodes = self.scene.plane.pose(&self.live.plane, self.time as f32).to_vec();
        if let Some(v) = &self.scene.var {
            v.conjugate(&mut self.scene.nodes);
        }
        if self.scene.cam.anchored() {
            self.scene.cam.track(self.scene.nodes[node::WORLD as usize]);
        }
        // obracanie widoku (ustawienie z górnego paska)
        if self.rotate_on && !self.scene.cam.inside {
            self.scene.cam.orbit(dt * 25.0, 0.0);
        }
        // zrzuty ekranu (OPENLEARN_PARTICLES=1) – z cząstkami bez zmiany zapisanego ustawienia
        crate::ui::particles::set_enabled(self.particles_on || std::env::var_os("OPENLEARN_PARTICLES").is_some());
        self.scene.cam.update(dt);
    }

    /// Rysuje scenę 3D w prostokącie `rect`.
    pub fn draw_scene(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, rect: egui::Rect) {
        let Some(rs) = frame.wgpu_render_state() else { return };
        let want = if self.screen == Screen::Lesson { self.live.e(crate::lesson::EP::Variant).round().max(0.0) as usize } else { 0 };
        self.scene.set_variant(rs, want);
        let ppp = ui.ctx().pixels_per_point();
        let size = [(rect.width() * ppp).round() as u32, (rect.height() * ppp).round() as u32];
        if size[0] < 2 || size[1] < 2 {
            return;
        }
        self.scene.aspect = rect.width() / rect.height();
        self.scene.rect = rect;
        crate::ui::particles::set_camera(self.scene.cam.view_proj(self.scene.aspect), [rect.left(), rect.top(), rect.width(), rect.height()]);
        let lesson = self.screen == Screen::Lesson;
        // lotnisko pod samolotem (cykl lotu): położenie, kurs, wysokość
        let airport = {
            use crate::lesson::EP;
            let e = |k| self.live.e(k);
            (lesson && e(EP::Apt) > 0.5).then(|| [e(EP::AptU), e(EP::AptV), e(EP::AptH), e(EP::AptAlt)])
        };
        let focus = if lesson { self.tab().focus.map(Part::id).unwrap_or(0) } else { 0 };
        // lewy silnik w przekroju (zakładki modułu silnika)
        let cutaway = lesson && self.tab().cutaway && !self.scene.cam.inside;
        let st = self.live.plane;
        let flame = crate::geom::smooth(0.3, 0.6, st.run) * (0.35 + 0.65 * st.thrust.clamp(0.0, 1.0));
        let draw = |nodes: Vec<glam::Mat4>, blur: (u32, u32)| crate::render::Draw { mesh: 0, nodes, mirror: false, part_base: 0, cut: cutaway, flame, blur, flex: 0.0, whole: false };
        // kręcące się wirniki rozmyte jak w oku: kilka próbek w czasie naświetlania 1/120 s, każda na swoich pikselach
        const BLUR_K: u32 = 8;
        const SHUTTER: f32 = 1.0 / 120.0;
        let (w1, w2) = st.omega();
        let mut draws = Vec::new();
        if w1.max(w2) * SHUTTER < 0.01 {
            draws.push(draw(self.scene.nodes.clone(), (0, 1)));
        } else {
            let rotors = crate::model::cfm56::ROTORS;
            let mut base = self.scene.nodes.clone();
            for &n in &rotors {
                base[n as usize] = glam::Mat4::ZERO;
            }
            draws.push(draw(base, (0, 1)));
            for i in 0..BLUR_K {
                let mut s = st;
                let dt = SHUTTER * (i as f32 + 0.5) / BLUR_K as f32;
                s.n1_turn -= w1 * dt;
                s.n2_turn -= w2 * dt;
                let all = self.scene.plane.pose(&s, self.time as f32);
                let mut only = vec![glam::Mat4::ZERO; node::COUNT];
                for &n in &rotors {
                    only[n as usize] = all[n as usize];
                }
                draws.push(draw(only, (i, BLUR_K)));
            }
        }
        // wiry brzegowe: samolot lecący w śladzie (ten sam model, pomniejszony), kołysany przez wir
        if lesson && self.tab().tl == Some(crate::tl::TlMode::Vortex) && self.target.on(crate::lesson::EP::WFollow) {
            let v = crate::wl::vortex(&crate::tl::Params::of(&self.target));
            let to = v.follower(self.time as f32) * self.scene.nodes[node::WORLD as usize].inverse();
            let nodes = self.scene.nodes.iter().map(|m| if m.determinant().abs() > 1e-12 { to * *m } else { *m }).collect();
            draws.push(crate::render::Draw { mesh: 0, nodes, mirror: false, part_base: 0, cut: false, flame: 0.0, blur: (0, 1), flex: 0.0, whole: false });
        }
        let cut = cutaway.then(|| {
            let c = crate::model::a320::engine_inlet() + glam::Vec3::X * crate::model::cfm56::CUT_X;
            (self.scene.nodes[node::WORLD as usize].transform_point3(c), crate::model::cfm56::CUT_HALF)
        });
        let nodes = &self.scene.nodes;
        let lights = self
            .scene
            .lights()
            .iter()
            .filter_map(|l| {
                let m = nodes[l.node as usize];
                (m.determinant().abs() > 1e-9).then(|| crate::render::SceneLight { pos: m.transform_point3(l.pos), dir: m.transform_vector3(l.dir).normalize_or(l.dir), rgb: l.rgb, power: l.power, cone: l.cone, range: l.range })
            })
            .chain(crate::model::a320_radar::work_lamps(&self.live.plane, nodes[node::WORLD as usize]))
            .collect();
        let f = Frame {
            view_proj: self.scene.cam.view_proj(self.scene.aspect),
            eye: self.scene.cam.eye(),
            draws,
            time: self.time as f32,
            hover: self.hover.map(Part::id).unwrap_or(0),
            focus,
            night: self.night,
            ground: self.live.plane.air < 0.5 || airport.is_some_and(|a| a[3] < 3000.0),
            shadows: if self.live.plane.air > 0.5 { 0.0 } else if self.scene.cam.inside { 0.4 } else { 1.0 },
            cut,
            xray: false,
            xray_x: None,
            fill: self.scene.cam.inside || cutaway || (lesson && self.tab().half != 0.0),
            inside: self.scene.cam.inside,
            bare: lesson && self.live.plane.bare,
            half: if lesson { self.tab().half } else { 0.0 },
            cargo: crate::model::a320_cabin::cargo_limits(self.live.plane.load),
            // plaster skrzydła; w widoku 3D – większy wycinek od kadłuba z silnikiem do tej samej ścianki
            slab: if lesson && self.tab().tl.is_some_and(crate::tl::TlMode::slice) {
                Some(if self.target.on(crate::lesson::EP::WDim) { (crate::wl::PIECE_Z0, crate::wl::SLAB.1) } else { crate::wl::SLAB })
            } else {
                None
            },
            screens: Vec::new(),
            glow: 0,
            studio: false,
            cut_lower: false,
            airport,
            lights,
            // cząsteczki zebrane przez nakładki w poprzedniej klatce (nakładki rysują się po scenie)
            streaks: crate::ui::particles::ready(),
            ppp,
        };
        let mut f = f;
        // ekrany kokpitu: obraz malowany do atlasu i nakładany na szkła ekranów w scenie
        let screens = crate::ui::a320_du::screens(self, ui.ctx());
        if let Some(r) = self.scene.renderer.as_mut() {
            if let Some((prims, quads)) = screens {
                r.paint_screens(rs, &prims);
                // przekrój wzdłuż kadłuba zdejmuje połowę kokpitu – ekrany po tej stronie też
                f.screens = quads;
                if f.half != 0.0 {
                    let half = f.half;
                    f.screens.retain(|q| q.corners.iter().all(|c| c.z * half > -0.01));
                }
            }
            let id = r.render(rs, size, &f);
            ui.painter().image(id, rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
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

    fn ray_at(&self, pos: egui::Pos2) -> (Vec3, Vec3) {
        let r = self.scene.rect;
        let ndc = [((pos.x - r.left()) / r.width()) * 2.0 - 1.0, 1.0 - ((pos.y - r.top()) / r.height()) * 2.0];
        self.scene.cam.ray(self.scene.aspect, ndc)
    }

    /// Część samolotu pod kursorem.
    pub fn pick(&self, pos: egui::Pos2) -> Option<Part> {
        let (o, d) = self.ray_at(pos);
        Part::from_id(self.scene.picker.pick(o, d, &self.scene.nodes)?.0)
    }
}

/// Zbliżenie na część: ten sam kierunek patrzenia co w widoku podzespołu, trzy razy bliżej.
fn close_up(home: Shot, at: Vec3, inside: bool) -> Shot {
    let v = home.eye - at;
    let d = v.length().max(0.01);
    let near = if inside { 0.35 } else { 0.9 };
    Shot { eye: at + v / d * (d * 0.35).max(near).min(d), target: at }
}

/// Obraca ujęcie dookoła części, gdy `hit` (odległość do pierwszej przeszkody na promieniu) mówi, że coś ją
/// zasłania; wygrywa najmniejszy obrót z wolnym widokiem.
fn clear_shot(s: Shot, hit: impl Fn(Vec3, Vec3) -> Option<f32>) -> Shot {
    let v = s.eye - s.target;
    let d = v.length();
    // ile metrów przed częścią stoi przeszkoda (część sama ma grubość – do 0,6 m się nie liczy)
    let hidden = |eye: Vec3| hit(eye, (s.target - eye) / d).map_or(0.0, |h| (d - h - 0.6).max(0.0));
    let mut best = (hidden(s.eye), s.eye);
    if best.0 <= 0.0 {
        return s;
    }
    let el = (v.y / d).clamp(-1.0, 1.0).asin();
    for k in 1..=6 {
        for (sign, up) in [(1.0f32, 0.0f32), (-1.0, 0.0), (1.0, 0.3), (-1.0, 0.3)] {
            let turn = k as f32 * 0.45;
            let e = (el + up).min(1.3);
            let flat = glam::Quat::from_rotation_y(sign * turn) * Vec3::new(v.x, 0.0, v.z).normalize_or(Vec3::Z);
            let mut eye = s.target + (flat * e.cos() + Vec3::Y * e.sin()) * d;
            // nie pod płytą lotniska
            eye.y = eye.y.max(-3.2);
            let score = hidden(eye) + turn * 0.8 + up;
            if score < best.0 {
                best = (score, eye);
            }
        }
    }
    Shot { eye: best.1, ..s }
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
        let (id, n) = at.split_once(':').unwrap_or((at, "0"));
        let t = &self.topics[0];
        let scene = t.scenarios.iter().position(|c| c.id == id).map(|c| (c, n.parse().unwrap_or(0))).filter(|s| t.scenario(*s).is_some());
        self.go(Loc { topic: 0, module: t.module(id), scene });
    }

    /// Zrzuty do dokumentacji: `OPENLEARN_SHOT=plik.png` i opcjonalnie `OPENLEARN_AT=podzespół:0`
    /// albo `kategoria:n` – scenariusz (`-` – widok całości, `home` – strona główna). Program ustawia widok, czeka i kończy pracę.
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
        if frame == 2 {
            // okno zrzutu zawsze pełnej wielkości (system potrafi otworzyć je zminimalizowane)
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1480.0, 920.0)));
            let at = std::env::var("OPENLEARN_AT").unwrap_or_else(|_| "-:0".into());
            if at != "home" {
                self.preview_location(&at);
                // OPENLEARN_SET=nr=wartość,… – parametry zakładki do zrzutów
                if let Ok(set) = std::env::var("OPENLEARN_SET") {
                    for kv in set.split(',') {
                        if let Some((k, v)) = kv.split_once('=') {
                            if let (Ok(k), Ok(v)) = (k.parse::<usize>(), v.parse::<f32>()) {
                                if k < crate::lesson::EP::N {
                                    self.target.par[k] = v;
                                }
                            }
                        }
                    }
                }
                // OPENLEARN_EL=n – kliknięty podpis podzespołu (zbliżenie i dymek z opisem) do zrzutów
                if let Some(e) = std::env::var("OPENLEARN_EL").ok().and_then(|v| v.parse::<usize>().ok()) {
                    self.zoom_element(Some(e));
                }
                if let Some(s) = std::env::var("OPENLEARN_PLAY").ok().and_then(|v| v.parse::<f64>().ok()) {
                    if let Some(c) = self.tab().controls.iter().find_map(|c| if let crate::lesson::Ctl::Play { anim, .. } = c { Some(*anim) } else { None }) {
                        self.play(c);
                        if let Some(r) = self.running.as_mut() {
                            r.start -= s;
                        }
                    }
                }
            }
        }
        // OPENLEARN_TL=s – przesunięcie zegara laboratorium (np. etap przebiegu drzwi) do zrzutów
        if frame == 6 {
            if let Some(s) = std::env::var("OPENLEARN_TL").ok().and_then(|v| v.parse::<f32>().ok()) {
                self.tl.t += s;
            }
        }
        // OPENLEARN_NEXT=klatka:miejsce:n – przejście w inne miejsce lekcji w trakcie (jak kliknięcie)
        if let Some((f, at)) = std::env::var("OPENLEARN_NEXT").ok().and_then(|v| v.split_once(':').and_then(|(f, at)| Some((f.parse::<u64>().ok()?, at.to_string())))) {
            if frame == f {
                self.preview_location(&at);
            }
        }
        // OPENLEARN_CAM=ex,ey,ez,tx,ty,tz – ujęcie kamery do zrzutu
        let at_frame = std::env::var("OPENLEARN_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(240u64);
        if frame == at_frame.saturating_sub(30).max(120) {
            if let Some(shot) = Self::preview_camera() {
                let inside = self.scene.cam.inside;
                self.scene.cam.set(shot);
                self.scene.cam.inside = inside;
            }
        }
        if frame == at_frame {
            log::info!("kamera: oko {:?}, cel {:?}", self.scene.cam.eye(), self.scene.cam.target());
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_up_stays_on_the_line_of_sight() {
        let home = Shot { eye: Vec3::new(0.0, 0.0, 10.0), target: Vec3::ZERO };
        let s = close_up(home, Vec3::ZERO, false);
        assert!((s.eye - Vec3::new(0.0, 0.0, 3.5)).length() < 1e-4);
        // blisko: nie bliżej niż 0,9 m, ale nigdy dalej niż w widoku podzespołu
        assert!((close_up(Shot { eye: Vec3::Z * 2.0, ..home }, Vec3::ZERO, false).eye.z - 0.9).abs() < 1e-4);
        assert!((close_up(Shot { eye: Vec3::Z * 0.2, ..home }, Vec3::ZERO, true).eye.z - 0.2).abs() < 1e-4);
    }

    #[test]
    fn close_up_goes_around_an_obstacle() {
        // ściana x = 0 przed częścią w (−3, 0, 0): z prawej zasłania, z boku nie
        let wall = |o: Vec3, d: Vec3| (o.x > 0.0 && d.x < 0.0).then(|| -o.x / d.x);
        let s = clear_shot(Shot { eye: Vec3::new(5.0, 0.0, 0.0), target: Vec3::new(-3.0, 0.0, 0.0) }, wall);
        assert!(s.eye.x < 1.0, "{:?}", s.eye);
        // wolny widok zostaje bez zmian
        let free = Shot { eye: Vec3::new(-9.0, 0.0, 0.0), target: Vec3::new(-3.0, 0.0, 0.0) };
        assert_eq!(clear_shot(free, wall).eye, free.eye);
    }

    #[test]
    fn saved_places_are_checked() {
        let t = crate::topics::all();
        assert!(Loc::whole(0).valid(&t) && Loc::module(0, 3).valid(&t) && Loc::scene(0, (0, 0)).valid(&t));
        assert!(!Loc::whole(9).valid(&t) && !Loc::module(0, 99).valid(&t) && !Loc::scene(0, (0, 99)).valid(&t));
    }
}
