//! Reżyser kokpitu: wszystko, co załoga robi w kokpicie, dzieje się w kokpicie 3D.
//!
//! Każdy moduł opisuje tylko, jak kokpit wygląda w danej chwili (`base`): które przyciski świecą, gdzie stoją
//! przełączniki, pokrętła, dźwignia podwozia i ENG MASTER (a ekrany – `ui::ckview`). Reżyser porównuje to
//! z poprzednią klatką: gdy coś się zmienia, zatrzymuje zegar sceny, przelatuje kamerą do kokpitu przed ten
//! element, naciska go (przycisk wchodzi w głąb i zapala się, osłona się odchyla, przełącznik przeskakuje),
//! puszcza zegar, chwilę pokazuje reakcję ekranów i wraca z kamerą na zewnątrz, gdzie toczy się dalsza
//! narracja. Moduł może też poprosić o samo spojrzenie w kokpit (`look`) – np. na ekran ECAM.

use std::collections::VecDeque;

use glam::Vec3;

use crate::app::App;
use crate::camera::Shot;
use crate::model::ck_ctl::{self, Ctl, CtlSt, N};
use crate::model::cockpit::{ck, DUS, FLAP_LEVER, SPD_LEVER, STICK, THR};

/// Miejsce w kokpicie, na które patrzy kamera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    Ctl(Ctl),
    Thr,
    Flap,
    Spd,
    Stick,
    Pfd,
    Nd,
    Ecam,
    /// Cały kokpit zza foteli.
    Overview,
}

/// Oczy kapitana (układ kokpitu).
const EYE: Vec3 = Vec3::new(-0.53, 1.12, 0.05);

fn clamp_in(p: Vec3) -> Vec3 {
    Vec3::new(p.x.clamp(-0.8, 0.8), p.y.clamp(0.75, 1.5), p.z.clamp(-0.45, 0.75))
}

/// Ujęcie miejsca w układzie samolotu (przed przeliczeniem przez położenie samolotu) i „góra” obrazu.
pub fn local_shot(s: Spot) -> Option<(Shot, Vec3)> {
    let up = match s {
        Spot::Ctl(c) => {
            let v = ck_ctl::frame(c)?.v;
            ck(v.x, v.y, v.z) - ck(0.0, 0.0, 0.0)
        }
        _ => Vec3::Y,
    };
    shot_of(s).map(|q| (q, up))
}

fn shot_of(s: Spot) -> Option<Shot> {
    let toward = |t: Vec3, from: Vec3, d: f32| -> Shot {
        let eye = clamp_in(t + (from - t).normalize_or_zero() * d);
        Shot { eye: ck(eye.x, eye.y, eye.z), target: ck(t.x, t.y, t.z) }
    };
    let du = |i: usize, u: f32| {
        let d = &DUS[i];
        Vec3::from_array(d.c) + Vec3::from_array(d.x) * u
    };
    Some(match s {
        Spot::Ctl(c) => {
            let f = ck_ctl::frame(c)?;
            let t = f.c + f.n * 0.01;
            // spojrzenie z fotela kapitana, przesunięte ku normalnej lica (panel górny – z dołu, pulpit – z góry)
            let from = t + ((EYE - t).normalize_or_zero() * 0.45 + f.n * 0.55).normalize_or_zero();
            let d = if f.c.y > 1.3 { 0.42 } else if f.c.y < 0.6 { 0.5 } else { 0.55 };
            toward(t, from, d)
        }
        Spot::Thr => toward(Vec3::from_array(THR[0]) + Vec3::new(0.03, 0.17, 0.0), EYE + Vec3::new(0.25, 0.0, 0.1), 0.55),
        Spot::Flap => toward(Vec3::from_array(FLAP_LEVER) + Vec3::new(0.0, 0.06, 0.0), EYE + Vec3::new(0.35, 0.0, 0.1), 0.5),
        Spot::Spd => toward(Vec3::from_array(SPD_LEVER) + Vec3::new(0.0, 0.06, 0.0), EYE + Vec3::new(0.3, 0.0, 0.1), 0.5),
        Spot::Stick => toward(Vec3::from_array(STICK[0]) + Vec3::new(0.0, 0.12, 0.0), EYE + Vec3::new(0.2, 0.05, 0.15), 0.5),
        Spot::Pfd => toward(du(1, -0.094), EYE, 0.5),
        Spot::Nd => toward(du(1, 0.094), EYE + Vec3::new(0.1, 0.0, 0.0), 0.52),
        Spot::Ecam => toward(du(2, -0.094), EYE + Vec3::new(0.25, 0.0, 0.0), 0.55),
        Spot::Overview => Shot { eye: ck(0.05, 1.3, 0.6), target: ck(0.0, 0.95, -0.7) },
    })
}

/// Ujęcie przed szybą kabiny (układ samolotu): przystanek w drodze do kokpitu i z kokpitu.
pub fn window_shot() -> (Shot, Vec3) {
    (Shot { eye: ck(0.0, 1.45, -3.2), target: ck(0.0, 1.0, -0.3) }, Vec3::Y)
}

/// Jak kokpit wygląda w tej chwili według modułu.
pub struct Base {
    pub st: [CtlSt; N],
    /// Czy zmiany pokręteł FCU, ND i wysokości kabiny też są pokazywane w kokpicie (w innych zakładkach to
    /// suwaki ustawień – kręcą się bez przelotu kamery).
    pub knobs_trip: bool,
    /// Prośba o spojrzenie w kokpit (miejsce i opis); nowa wartość – przelot.
    pub look: Option<(Spot, &'static str)>,
    /// Opis czynności załogi od modułu (zastępuje opis z tabeli).
    pub say: Option<String>,
}

impl Default for Base {
    fn default() -> Self {
        Self { st: [CtlSt::default(); N], knobs_trip: false, look: None, say: None }
    }
}

/// Zdarzenie: element zmienia stan.
#[derive(Clone, Debug)]
struct Ev {
    ctl: Option<Ctl>,
    spot: Spot,
    from: CtlSt,
    to: CtlSt,
    say: String,
    /// Lampki, które zmieniają się same razem z tym elementem (np. START gaśnie po wyłączeniu APU MASTER SW).
    with: Vec<Ctl>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Idle,
    /// Kamera leci do elementu (zegar sceny stoi).
    FlyIn,
    /// Naciskanie (czas od początku).
    Press(f32),
    /// Element naciśnięty, zegar sceny idzie, ekrany reagują (czas od początku).
    Dwell(f32),
}

pub struct Director {
    prev: Option<[CtlSt; N]>,
    prev_look: Option<(Spot, &'static str)>,
    queue: VecDeque<Ev>,
    cur: Option<Ev>,
    phase: Phase,
    /// Elementy czekające na naciśnięcie – pokazują jeszcze stary stan.
    pending: [Option<CtlSt>; N],
    shown: [CtlSt; N],
    /// Zegar sceny zatrzymany (kamera w drodze, naciskanie).
    pub hold: bool,
    pub say: Option<String>,
    /// Kamera jest (albo leci) w kokpicie na polecenie reżysera.
    pub in_ck: bool,
    /// Prośba o pokazanie ekranów (PFD, ND, ECAM) w drugim ekranie: najpierw duży, potem w rogu.
    pub show: Option<(Spot, &'static str)>,
    /// Prośba do aplikacji: przelot do ujęcia w kokpicie albo powrót na zewnątrz.
    pub fly: Option<Option<(Shot, Vec3)>>,
    cam_spot: Option<Spot>,
    fly_t: f32,
    /// Stan pomocniczy: kierunek ruchu podwozia (dźwignia przestawiana na początku ruchu).
    gear: Option<(f32, f32)>,
    /// Czas od wejścia w zakładkę (s).
    age: f32,
}

impl Default for Director {
    fn default() -> Self {
        Self { prev: None, prev_look: None, queue: VecDeque::new(), cur: None, phase: Phase::Idle, pending: [None; N], shown: [CtlSt::default(); N], hold: false, say: None, in_ck: false, show: None, fly: None, cam_spot: None, fly_t: 0.0, gear: None, age: 0.0 }
    }
}

/// Czas ustalania się stanu po wejściu w zakładkę (s).
const SETTLE: f32 = 0.5;

/// Krótki opis czynności (dla laika) – gdy moduł nie podał własnego.
fn say_of(c: Ctl, to: &CtlSt) -> String {
    let on = to.on || to.pos > 0.5 || to.open > 0.5;
    let s = |a: &str, b: &str| if on { a.to_string() } else { b.to_string() };
    match c {
        Ctl::Bat1 | Ctl::Bat2 => s("Pilot włącza akumulatory (BAT 1 i BAT 2) – budzą się najważniejsze urządzenia.", "Pilot wyłącza akumulatory."),
        Ctl::Ext1 | Ctl::Ext2 => s("Pilot wciska EXT PWR – samolot bierze prąd z wózka na płycie.", "EXT PWR wyłączone – wózek można odłączyć."),
        Ctl::ApuGen => s("Generator APU przejmuje zasilanie sieci.", "Generator APU odłączony."),
        Ctl::Gen1a | Ctl::Gen1b | Ctl::Gen2a | Ctl::Gen2b => s("Generator silnika włączony do sieci.", "Pilot odłącza generator."),
        Ctl::ApuMaster => s("Pilot wciska APU MASTER SW – APU budzi się, otwiera się klapa wlotu powietrza.", "Pilot wyłącza APU MASTER SW – APU chłodzi się i gaśnie."),
        Ctl::ApuStart => s("Pilot wciska APU START – rozrusznik zaczyna kręcić APU.", "APU START zgaszony."),
        Ctl::ApuBleed => s("Pilot włącza APU BLEED – sprężone powietrze z APU płynie do samolotu.", "APU BLEED wyłączony."),
        Ctl::Eng1Bleed | Ctl::Eng2Bleed => s("Upust powietrza z silnika włączony.", "Upust powietrza z silnika wyłączony."),
        Ctl::Pack1 | Ctl::Pack2 => s("Pilot włącza pakiet klimatyzacji (PACK).", "Pakiet klimatyzacji wyłączony."),
        Ctl::TempCkpt => format!("Pilot obraca pokrętło COCKPIT na panelu AIR: w kokpicie ma być {} °C.", crate::fus::temp_of_knob(to.pos).round()),
        Ctl::TempCab => format!("Pilot obraca pokrętło CABIN: w kabinie ma być ok. {} °C – w każdej strefie automat ustawi to osobno.", crate::fus::temp_of_knob(to.pos).round()),
        Ctl::FireEng1 | Ctl::FireEng2 | Ctl::FireApu => s("Uchwyt gaszenia świeci FIRE – pilot go wciska: paliwo, powietrze i prąd zostają odcięte.", "Alarm pożarowy zgasł."),
        Ctl::AgentE1 | Ctl::Agent2E1 | Ctl::AgentApu | Ctl::AgentE2 | Ctl::Agent2E2 => "Pilot wciska AGENT – butla wyrzuca gaz gaśniczy.".into(),
        Ctl::RatMan => "Pilot podnosi osłonę i wciska RAT MAN ON – turbina awaryjna wysuwa się spod kadłuba.".into(),
        Ctl::RcdrGnd => s("RCDR GND CTL – rejestratory nagrywają już na ziemi.", "RCDR GND CTL wyłączony."),
        Ctl::CvrTest => "Pilot wciska CVR TEST – rejestrator rozmów sprawdza sam siebie.".into(),
        Ctl::CvrErase => "Po locie pilot przytrzymuje CVR ERASE – nagranie rozmów zostaje skasowane.".into(),
        Ctl::DfdrEvent => "Pilot wciska DFDR EVENT – w zapisie danych zostaje znacznik tej chwili.".into(),
        Ctl::MaskMan => "Pilot podnosi osłonę i wciska PAX MASKS MAN ON – maski wypadają nad wszystkimi fotelami.".into(),
        Ctl::Evac => "Kapitan podnosi osłonę i wciska EVAC COMMAND – w kabinie rozlega się alarm ewakuacji.".into(),
        Ctl::CabAlt | Ctl::CabMode => "Pilot ustawia ciśnienie w kabinie.".into(),
        Ctl::Ditching => "Pilot wciska DITCHING – zamykają się zawory poniżej linii wody.".into(),
        Ctl::Strobe => s("Pilot włącza światła strobo (STROBE).", "Światła strobo wyłączone."),
        Ctl::Beacon => s("Pilot włącza BEACON – czerwone błyski: silniki zaraz ruszą.", "BEACON wyłączony – silniki stoją."),
        Ctl::Nav => s("Pilot włącza światła pozycyjne (NAV).", "Światła pozycyjne wyłączone."),
        Ctl::Wing => s("Pilot włącza reflektory skrzydła (WING).", "Reflektory skrzydła wyłączone."),
        Ctl::Ldg => s("Pilot włącza reflektory lądowania (LDG).", "Reflektory lądowania wyłączone."),
        Ctl::Nose => s("Pilot włącza reflektor na przednim podwoziu (NOSE).", "Reflektor przedniego podwozia wyłączony."),
        // LOGO to pokrętło: ON – wskaźnik w górę (0), OFF – w dół
        Ctl::Logo if to.pos > -1.0 => "Pilot przekręca pokrętło LOGO na ON – światła oświetlają ogon.".into(),
        Ctl::Logo => "Pokrętło LOGO na OFF – światła logo zgaszone.".into(),
        Ctl::SeatBelts => s("Pilot włącza napis „zapiąć pasy” (SEAT BELTS).", "Napis „zapiąć pasy” zgaszony."),
        Ctl::EmerExitLt => "Światła ewakuacyjne w gotowości.".into(),
        Ctl::CargoFwd | Ctl::CargoAft => "Pilot podnosi osłonę i wciska DISCH – butla wyrzuca gaz gaśniczy do ładowni.".into(),
        Ctl::CargoTest => "Test czujników dymu w ładowniach.".into(),
        Ctl::EngMode => s("Pilot przekręca ENG START na IGN/START – rozruch silników.", "ENG START z powrotem na NORM."),
        Ctl::Ap1 => s("Pilot włącza autopilota (AP1).", "Autopilot wyłączony."),
        Ctl::Athr => s("Pilot włącza autociąg (A/THR).", "Autociąg wyłączony."),
        Ctl::Appr => "Pilot wciska APPR – autopilot złapie ścieżkę podejścia.".into(),
        Ctl::FcuSpd => "Pilot kręci pokrętłem prędkości na FCU.".into(),
        Ctl::FcuHdg => "Pilot kręci pokrętłem kursu na FCU – samolot sam skręci na nowy kurs.".into(),
        Ctl::FcuAlt => "Pilot ustawia nową wysokość na FCU i ciągnie pokrętło – samolot zaczyna zmieniać wysokość.".into(),
        Ctl::FcuVs => "Pilot ustawia prędkość pionową na FCU.".into(),
        Ctl::NdMode => "Pilot zmienia tryb ekranu nawigacyjnego (ND).".into(),
        Ctl::NdRange => "Pilot zmienia zasięg mapy na ekranie nawigacyjnym (ND).".into(),
        Ctl::GearLever => s("Pilot podnosi dźwignię podwozia – podwozie chowa się do wnęk.", "Pilot opuszcza dźwignię podwozia – podwozie wysuwa się z wnęk."),
        Ctl::EngMaster1 | Ctl::EngMaster2 => s("Pilot przestawia ENG MASTER na ON – do silnika płynie paliwo, zapłon zapala mieszankę.", "Pilot przestawia ENG MASTER na OFF – silnik gaśnie."),
        Ctl::Autobrake => "Pilot ustawia autobrake – poziom hamowania po przyziemieniu.".into(),
    }
}

/// Pokrętła ustawiane suwakami (w zwykłych zakładkach bez przelotu kamery).
fn is_knob(c: Ctl) -> bool {
    matches!(c, Ctl::FcuSpd | Ctl::FcuHdg | Ctl::FcuAlt | Ctl::FcuVs | Ctl::NdMode | Ctl::NdRange | Ctl::CabAlt)
}

/// Zmiana, której pilot nie robi – lampka gaśnie sama (dołącza do czynności, która ją wywołała).
fn passive(c: Ctl, a: &CtlSt, b: &CtlSt) -> bool {
    matches!(c, Ctl::ApuStart) && a.on && !b.on
}

fn changed(a: &CtlSt, b: &CtlSt) -> bool {
    a.on != b.on || (a.pos - b.pos).abs() > 0.2 || (a.open - b.open).abs() > 0.5 || ((a.press > 0.5) != (b.press > 0.5))
}

/// Czas naciskania elementu (s): osłona – najpierw odchylenie, potem przycisk.
fn press_dur(e: &Ev) -> f32 {
    if e.to.open > e.from.open + 0.5 {
        1.3
    } else if e.ctl.is_none() {
        0.2
    } else {
        0.8
    }
}

impl Director {
    /// Nowa zakładka: bez zdarzeń z różnicy stanów, kamera nie jest w kokpicie.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Reżyser właśnie coś pokazuje (kamera w kokpicie albo w drodze).
    pub fn busy(&self) -> bool {
        self.phase != Phase::Idle
    }

    /// Kierunek ruchu podwozia → położenie dźwigni (przestawiana na początku ruchu, jak robi pilot).
    pub fn gear_lever(&mut self, gear_up: f32) -> f32 {
        let (last, lever) = self.gear.unwrap_or((gear_up, if gear_up > 0.5 { 1.0 } else { 0.0 }));
        let lever = if gear_up > last + 1e-4 { 1.0 } else if gear_up < last - 1e-4 { 0.0 } else { lever };
        self.gear = Some((gear_up, lever));
        lever
    }

    /// Stan elementów do pokazania (z naciskaniem bieżącego).
    pub fn shown(&self) -> [CtlSt; N] {
        self.shown
    }

    /// Krok reżysera: `base` – stan kokpitu według modułu, `flying` – kamera jest w przelocie.
    pub fn tick(&mut self, base: Base, flying: bool, dt: f32) {
        self.fly = None;
        // pierwsza chwila zakładki: samolot dochodzi do jej stanu, moduły się wczytują – to stan wyjściowy,
        // nie czynności załogi
        self.age += dt;
        let prev = match self.prev {
            Some(p) if self.age > SETTLE => p,
            _ => {
                self.prev = Some(base.st);
                self.prev_look = base.look;
                self.shown = base.st;
                return;
            }
        };
        // nowe zdarzenia: zmiany elementów i prośby o spojrzenie
        for c in Ctl::ALL {
            let (a, b) = (prev[c as usize], base.st[c as usize]);
            if !changed(&a, &b) || (is_knob(c) && !base.knobs_trip) {
                continue;
            }
            log::debug!("czynność: {c:?} {a:?} → {b:?}");
            let from = self.pending[c as usize].unwrap_or(a);
            if passive(c, &a, &b) {
                // razem z ostatnią czynnością w kolejce (albo bieżącą, jeśli jeszcze nie naciśnięta); bez niej – od razu
                let host = match self.queue.back_mut() {
                    Some(e) => Some(e),
                    None if matches!(self.phase, Phase::FlyIn | Phase::Press(_)) => self.cur.as_mut(),
                    None => None,
                };
                if let Some(e) = host {
                    e.with.push(c);
                    self.pending[c as usize] = Some(from);
                }
                continue;
            }
            self.pending[c as usize] = Some(from);
            let say = base.say.clone().unwrap_or_else(|| say_of(c, &b));
            // ten sam element czeka już w kolejce – tylko nowy stan docelowy
            if let Some(e) = self.queue.iter_mut().find(|e| e.ctl == Some(c)) {
                e.to = b;
                continue;
            }
            self.queue.push_back(Ev { ctl: Some(c), spot: Spot::Ctl(c), from, to: b, say, with: Vec::new() });
        }
        if base.look != self.prev_look {
            // ekrany: bez przelotu kamery – pokazuje je drugi ekran (powiększony na chwilę)
            if let Some(l) = base.look.filter(|(s, _)| matches!(s, Spot::Pfd | Spot::Nd | Spot::Ecam)) {
                self.show = Some(l);
            }
            if let Some((spot, say)) = base.look.filter(|(s, _)| !matches!(s, Spot::Pfd | Spot::Nd | Spot::Ecam)) {
                self.queue.push_back(Ev { ctl: None, spot, from: CtlSt::default(), to: CtlSt::default(), say: say.to_string(), with: Vec::new() });
            }
        }
        self.prev = Some(base.st);
        self.prev_look = base.look;
        // przebieg: przelot → naciskanie → reakcja → powrót
        match self.phase {
            Phase::Idle | Phase::Dwell(_) => {
                if let Some(e) = self.queue.pop_front() {
                    self.say = Some(e.say.clone());
                    let near = self.in_ck && self.cam_spot.is_some_and(|s| spot_dist(s, e.spot) < 0.12);
                    let shot = local_shot(e.spot);
                    if (near && !flying) || shot.is_none() {
                        self.phase = Phase::Press(0.0);
                    } else {
                        self.fly = Some(shot);
                        self.cam_spot = Some(e.spot);
                        self.in_ck = true;
                        self.phase = Phase::FlyIn;
                        self.fly_t = 0.0;
                    }
                    self.cur = Some(e);
                } else if let Phase::Dwell(t) = self.phase {
                    let t = t + dt;
                    let long = self.cur.as_ref().is_some_and(|e| e.ctl.is_none());
                    if t > if long { 4.0 } else { 2.6 } {
                        // powrót na zewnątrz
                        self.phase = Phase::Idle;
                        self.cur = None;
                        self.say = None;
                        self.in_ck = false;
                        self.cam_spot = None;
                        self.fly = Some(None);
                    } else {
                        self.phase = Phase::Dwell(t);
                    }
                }
            }
            Phase::FlyIn => {
                self.fly_t += dt;
                if !flying && self.fly_t > 0.25 {
                    self.phase = Phase::Press(0.0);
                }
            }
            Phase::Press(t) => {
                let t = t + dt;
                let dur = self.cur.as_ref().map(press_dur).unwrap_or(0.5);
                if t >= dur {
                    if let Some(e) = self.cur.as_ref() {
                        for c in e.ctl.iter().chain(e.with.iter()) {
                            self.pending[*c as usize] = None;
                        }
                    }
                    self.phase = Phase::Dwell(0.0);
                } else {
                    self.phase = Phase::Press(t);
                }
            }
        }
        self.hold = matches!(self.phase, Phase::FlyIn | Phase::Press(_));
        // stan pokazywany: baza, elementy czekające w starym stanie, bieżący w trakcie naciskania
        let mut shown = base.st;
        for c in Ctl::ALL {
            if let Some(p) = self.pending[c as usize] {
                shown[c as usize] = p;
            }
        }
        if let (Phase::Press(t), Some(e)) = (self.phase, self.cur.as_ref()) {
            if let Some(c) = e.ctl {
                let dur = press_dur(e);
                let s = &mut shown[c as usize];
                let guard = e.to.open > e.from.open + 0.5;
                // osłona: najpierw odchylenie (0–0,5 s), potem przycisk
                let (t0, open) = if guard { (0.5, (t / 0.5).min(1.0)) } else { (0.0, e.to.open) };
                s.open = open.max(e.from.open);
                let k = ((t - t0) / (dur - t0)).clamp(0.0, 1.0);
                // wciśnięcie: w dół i z powrotem; stan zmienia się w połowie
                let bump = (k * std::f32::consts::PI).sin();
                s.press = s.press.max(bump);
                if k >= 0.5 {
                    s.on = e.to.on;
                }
                s.pos = e.from.pos + (e.to.pos - e.from.pos) * crate::story::sm(k / 0.8);
            }
        }
        self.shown = shown;
    }
}

/// Odległość między miejscami w kokpicie (m) – bliskie elementy bez nowego przelotu.
fn spot_dist(a: Spot, b: Spot) -> f32 {
    let pos = |s: Spot| -> Option<Vec3> {
        match s {
            Spot::Ctl(c) => ck_ctl::frame(c).map(|f| f.c),
            _ => shot_of(s).map(|q| q.target),
        }
    };
    match (a, b) {
        (Spot::Ctl(_), Spot::Ctl(_)) => match (pos(a), pos(b)) {
            (Some(p), Some(q)) => p.distance(q),
            _ => 9.0,
        },
        _ if a == b => 0.0,
        _ => 9.0,
    }
}

/* ------------------------------------------------------------------ stan kokpitu według modułów */

fn on(st: &mut [CtlSt; N], c: Ctl, v: bool) {
    st[c as usize].on = v;
}
fn pos(st: &mut [CtlSt; N], c: Ctl, v: f32) {
    st[c as usize].pos = v;
}
/// Przycisk pod osłoną: osłona otwarta i przycisk zapalony.
fn guarded(st: &mut [CtlSt; N], c: Ctl, v: bool) {
    st[c as usize].open = if v { 1.0 } else { 0.0 };
    st[c as usize].on = v;
}
/// Chwilowe wciśnięcie (przycisk testu, AGENT): w zdarzeniu pokazywane jako jedno naciśnięcie.
fn tap(st: &mut [CtlSt; N], c: Ctl, v: bool) {
    st[c as usize].press = if v { 1.0 } else { 0.0 };
}

/// Stan kokpitu w tej chwili: wspólny z samolotu (światła, podwozie, silniki) i właściwy dla zakładki.
pub fn base(app: &mut App) -> Base {
    let mut b = Base::default();
    if app.screen != crate::app::Screen::Lesson {
        return b;
    }
    // stan docelowy, nie widoczny: przy zmianie zakładki zmienia się od razu (w chwili ustalania, bez
    // przelotu do kokpitu), a samolot dochodzi do niego płynnie – inaczej np. ciąg schodzący do zera po
    // chwili wyglądałby jak wyłączenie silników
    let p = app.goal_plane;
    let goal_gear = p.gear_up;
    let st = &mut b.st;
    let tf = |v: bool| if v { 1.0 } else { -1.0 };
    // światła zewnętrzne i dźwignia podwozia z modelu – w każdej zakładce kokpit zgadza się z samolotem
    pos(st, Ctl::Strobe, tf(p.strobe));
    pos(st, Ctl::Beacon, tf(p.beacon));
    pos(st, Ctl::Nav, tf(p.nav));
    pos(st, Ctl::Ldg, tf(p.landing));
    pos(st, Ctl::Nose, if p.landing && p.taxi { 1.0 } else if p.taxi { 0.0 } else { -1.0 });
    pos(st, Ctl::Wing, -1.0);
    pos(st, Ctl::SeatBelts, tf(p.air > 0.5));
    pos(st, Ctl::EmerExitLt, 0.0);
    let lever = app.dir.gear_lever(goal_gear);
    pos(st, Ctl::GearLever, lever);
    let eng = p.thrust > 0.01 || p.air > 0.5;
    pos(st, Ctl::EngMaster1, if eng { 1.0 } else { 0.0 });
    pos(st, Ctl::EngMaster2, if eng { 1.0 } else { 0.0 });
    pos(st, Ctl::Autobrake, 0.0);
    pos(st, Ctl::NdRange, if p.air > 0.5 { 0.3 } else { -0.8 });
    if p.air > 0.5 {
        tap(st, Ctl::Ap1, true);
        tap(st, Ctl::Athr, true);
        for c in [Ctl::Pack1, Ctl::Pack2] {
            on(st, c, false);
        }
    }
    modules(app, &mut b);
    b
}

fn modules(app: &App, b: &mut Base) {
    use crate::lesson::EP;
    let tab = app.tab();
    let st = &mut b.st;
    let run = app.target.on(EP::Run);
    // ---- APU (laboratorium APU: przyciski wciska załoga w symulacji)
    if let Some(am) = tab.tl.and_then(|m| m.ap()) {
        let s = &app.tl.apu;
        on(st, Ctl::ApuMaster, s.master);
        on(st, Ctl::ApuStart, s.start_req || s.avail);
        on(st, Ctl::ApuBleed, s.bleed_sw);
        on(st, Ctl::Pack1, s.packs[0]);
        on(st, Ctl::Pack2, s.packs[1]);
        on(st, Ctl::FireApu, s.fire);
        tap(st, Ctl::FireApu, s.fire_pb);
        on(st, Ctl::AgentApu, s.agent == Some(crate::ap::Agent::Disch));
        pos(st, Ctl::EngMaster1, if s.eng_start > 0.0 { 1.0 } else { 0.0 });
        pos(st, Ctl::EngMaster2, 0.0);
        pos(st, Ctl::EngMode, if s.eng_start > 0.0 { 1.0 } else { 0.0 });
        if !s.crew.is_empty() {
            b.say = Some(s.crew.to_string());
        }
        if am == crate::ap::ApMode::Flow && s.sc_t > 4.0 {
            b.look = Some((Spot::Ecam, "Strona APU na ekranie ECAM: obroty N, temperatura spalin EGT, prąd z generatora i ciśnienie powietrza."));
        }
        return;
    }
    // ---- światła zewnętrzne
    if let Some(m) = tab.tl {
        use crate::tl::TlMode;
        match m {
            TlMode::LWing => pos(st, Ctl::Wing, if crate::ui::ll_ui::light_on(app.tl.t) { 1.0 } else { -1.0 }),
            // pokrętło LOGO: wskaźnik w górę – ON, w dół – OFF
            TlMode::LLogo => pos(st, Ctl::Logo, if crate::ui::ll_ui::light_on(app.tl.t) { 0.0 } else { -2.4 }),
            TlMode::Brakes => pos(st, Ctl::Autobrake, (app.target.e(EP::GAb) - 1.5) / 1.5),
            // skrzydło: nowa konfiguracja klap – strona F/CTL na ECAM; sidestick w bok – sztuczny horyzont na PFD
            TlMode::Flaps => {
                const SAY: [&str; 4] = [
                    "ECAM, strona F/CTL: klapy i sloty schowane – skrzydło gładkie, jak w przelocie.",
                    "ECAM: CONF 1+F – sloty i klapy lekko wysunięte do startu.",
                    "ECAM: CONF 3 – klapy i sloty mocniej wysunięte do podejścia.",
                    "ECAM: CONF FULL – pełne wysunięcie do lądowania.",
                ];
                let i = (app.target.e(EP::WCfg).round() as usize).min(3);
                b.look = Some((Spot::Ecam, SAY[i]));
            }
            TlMode::Roll if app.target.e(EP::WStick).abs() > 0.15 => {
                b.look = Some((Spot::Pfd, "PFD: sztuczny horyzont przechyla się razem z samolotem, a wskaźnik na łuku u góry pokazuje kąt przechylenia."));
            }
            _ => {}
        }
    }
    // ---- przebiegi etapami
    if let Some(story) = tab.story {
        let t = if run { app.story_t } else { -1.0 };
        let stage = crate::story::stage_at(story.stages(), t);
        let in_st = |i: i32| stage >= i;
        match story {
            crate::story::Story::Elec(em) => {
                use crate::elec::EMode;
                let s = crate::elec::state(em, t);
                on(st, Ctl::Bat1, s.bat);
                on(st, Ctl::Bat2, s.bat);
                on(st, Ctl::Ext1, s.ext);
                on(st, Ctl::ApuMaster, s.apu_on);
                on(st, Ctl::ApuStart, s.apu_on);
                on(st, Ctl::ApuGen, s.apu && em == EMode::Apu);
                let e = s.n1 > 1.0;
                pos(st, Ctl::EngMaster1, if e { 1.0 } else { 0.0 });
                pos(st, Ctl::EngMaster2, if e { 1.0 } else { 0.0 });
                pos(st, Ctl::EngMode, if em == EMode::Eng && stage == 0 { 1.0 } else { 0.0 });
                match em {
                    EMode::Gpu if stage == 4 => b.look = Some((Spot::Ecam, "Strona ELEC na ekranie ECAM: zielone linie pokazują, skąd płynie prąd – teraz z wózka na płycie.")),
                    EMode::Eng if stage == 1 => b.look = Some((Spot::Ecam, "Strona ELEC: cztery generatory silników zasilają szyny – zielone linie od silników.")),
                    EMode::Dist if stage == 3 => b.look = Some((Spot::Ecam, "ECAM pokazuje utratę generatora; sieć sama przełącza zasilanie na pozostałe.")),
                    EMode::Rat if stage == 4 => b.look = Some((Spot::Ecam, "Strona ELEC: szyny awaryjne zasila teraz RAT – turbina wiatrowa pod kadłubem.")),
                    _ => {}
                }
            }
            crate::story::Story::Fus(fm) => {
                use crate::fus::FusMode;
                match fm {
                    FusMode::Press => {
                        on(st, Ctl::Pack1, true);
                        on(st, Ctl::Pack2, true);
                        on(st, Ctl::Eng1Bleed, true);
                        on(st, Ctl::Eng2Bleed, true);
                        // etap stref: piloci zmieniają temperaturę w kokpicie i w kabinie, potem ECAM (COND) pokazuje,
                        // jak strefy dochodzą do nowych nastaw
                        let tp = crate::fus::temps(t);
                        pos(st, Ctl::TempCkpt, tp.knob_ckpt);
                        pos(st, Ctl::TempCab, tp.knob_cab);
                        if stage == 3 && tp.since > 3.0 {
                            b.look = Some((Spot::Ecam, "Strona COND na ECAM: temperatury w kokpicie i strefach kabiny (duże liczby) i powietrza w kanałach (małe) – kokpit się nagrzewa, kabina chłodzi."));
                        }
                        if stage == 5 {
                            b.look = Some((Spot::Ecam, "Strona CRUISE na ECAM: różnica ciśnień ΔP, wysokość w kabinie (CAB ALT) i temperatura w strefach."));
                        }
                    }
                    FusMode::Decomp => {
                        // najpierw widać kabinę (mgła, wypadające maski), dopiero potem ECAM i kokpit
                        let s1 = crate::story::start(story.stages(), 1);
                        let s2 = crate::story::start(story.stages(), 2);
                        let _ = s1;
                        if stage == 2 && t > s2 + 5.5 {
                            b.look = Some((Spot::Ecam, "ECAM: czerwony alarm CAB PR EXCESS CAB ALT – ciśnienie w kabinie gwałtownie spada."));
                        }
                        guarded(st, Ctl::MaskMan, in_st(3) || (stage == 2 && t > s2 + 4.0));
                        pos(st, Ctl::FcuAlt, if in_st(3) { 1.0 } else { 0.0 });
                        b.knobs_trip = true;
                        if stage == 3 {
                            b.say = Some("Piloci w maskach ustawiają na FCU wysokość 10 000 stóp (ok. 3 km) i zaczynają zniżanie awaryjne.".into());
                            b.look = Some((Spot::Pfd, "PFD: tryby THR IDLE i OP DES, na FCU 10 000 ft, prędkość rośnie do VMO/MMO, ok. 6800 ft/min w dół."));
                        }
                    }
                    FusMode::Fire => {
                        if stage == 2 {
                            b.look = Some((Spot::Ecam, "ECAM: czerwony alarm SMOKE FWD CARGO SMOKE – czujniki wykryły dym w przedniej ładowni."));
                        }
                        if stage == 6 {
                            b.look = Some((Spot::Nd, "ND: nowa trasa prosto do najbliższego odpowiedniego lotniska."));
                        }
                        guarded(st, Ctl::CargoFwd, in_st(4));
                    }
                    _ => {}
                }
            }
            crate::story::Story::Door(dm) => {
                use crate::dr::DoorMode;
                match dm {
                    DoorMode::Evac => guarded(st, Ctl::Evac, in_st(0) && t >= SETTLE + 0.5),
                    DoorMode::Arm if stage == 3 => b.look = Some((Spot::Ecam, "Strona DOOR na ECAM: piloci widzą, które drzwi są uzbrojone (SLIDE).")),
                    DoorMode::Open if stage == 3 => b.look = Some((Spot::Ecam, "Strona DOOR na ECAM: otwarte drzwi świecą na bursztynowo.")),
                    DoorMode::Press if stage == 0 => b.look = Some((Spot::Ecam, "Strona CRUISE: różnica ciśnień ΔP między kabiną a powietrzem za oknem.")),
                    _ => {}
                }
            }
            crate::story::Story::Rec(rm) => {
                use crate::rec::RecMode;
                on(st, Ctl::RcdrGnd, true);
                match rm {
                    RecMode::Voice => {
                        if stage == 0 {
                            b.look = Some((Spot::Overview, "W kokpicie są mikrofony – w suficie i w zestawach słuchawkowych pilotów."));
                        }
                        tap(st, Ctl::CvrErase, stage == 4);
                    }
                    RecMode::Data => tap(st, Ctl::DfdrEvent, stage == 1),
                    _ => {}
                }
            }
        }
        return;
    }
    // ---- silnik: rozruch i awarie
    if let (Some(mode), Some(g)) = (app.engine_mode(), app.eng.gauges.as_ref()) {
        use crate::lesson::EMode;
        match mode {
            EMode::Start => {
                pos(st, Ctl::EngMode, if g.starter || g.ign { 1.0 } else { 0.0 });
                pos(st, Ctl::EngMaster1, if g.fuel_on { 1.0 } else { 0.0 });
                pos(st, Ctl::EngMaster2, 0.0);
                on(st, Ctl::ApuMaster, true);
                on(st, Ctl::ApuStart, true);
                on(st, Ctl::ApuBleed, true);
                b.say = Some(g.caption.to_string()).filter(|s| !s.is_empty());
            }
            EMode::Failures => {
                on(st, Ctl::FireEng1, g.fire);
                b.say = Some(g.caption.to_string()).filter(|s| !s.is_empty());
                if g.ecam.is_some() {
                    b.look = Some((Spot::Ecam, "ECAM pokazuje alarm i listę czynności – piloci wykonują je po kolei."));
                }
            }
            _ => {}
        }
        return;
    }
    // ---- tankowanie
    if tab.refuel && app.refuel_t > 16.0 {
        b.look = Some((Spot::Ecam, "Strona FUEL na ECAM: piloci widzą, ile paliwa jest w każdym zbiorniku."));
    }
    // ---- radar pogodowy: obraz burz na ND
    if tab.radar.is_some_and(|m| m != crate::radar::RMode::Home) && app.radar.t > 2.5 {
        b.look = Some((Spot::Nd, "Obraz radaru na ekranie nawigacyjnym (ND): zielone – słaby deszcz, żółte – silniejszy, czerwone – burza."));
    }
    // ---- cykl od lądowania do lądowania
    if let Some(s) = app.cy {
        let tf = |v: bool| if v { 1.0 } else { -1.0 };
        on(st, Ctl::ApuMaster, s.apu);
        on(st, Ctl::ApuStart, s.apu);
        pos(st, Ctl::Strobe, tf(s.lights.strobe));
        pos(st, Ctl::Beacon, tf(s.lights.beacon));
        pos(st, Ctl::Nav, tf(s.lights.nav));
        pos(st, Ctl::Ldg, tf(s.lights.land));
        pos(st, Ctl::Nose, if s.lights.land && s.lights.taxi { 1.0 } else if s.lights.taxi { 0.0 } else { -1.0 });
        let e = s.n1 > 1.0;
        pos(st, Ctl::EngMaster1, if e { 1.0 } else { 0.0 });
        pos(st, Ctl::EngMaster2, if e { 1.0 } else { 0.0 });
        pos(st, Ctl::SeatBelts, tf(s.flight || s.ias > 0.3 || e));
        on(st, Ctl::Ext1, s.gpu > 0.9);
        return;
    }
    // ---- moduł kokpitu: scenariusze zakładek
    if let Some((_, _, s, t)) = crate::ui::ck_ui::ck_state(app) {
        b.knobs_trip = true;
        let o = s.overhead;
        on(st, Ctl::Bat1, o[0]);
        on(st, Ctl::Bat2, o[0]);
        on(st, Ctl::Ext1, o[1]);
        on(st, Ctl::Ext2, o[1]);
        on(st, Ctl::ApuMaster, o[2]);
        on(st, Ctl::ApuStart, o[2]);
        pos(st, Ctl::Nav, tf2(o[5]));
        pos(st, Ctl::Beacon, tf2(o[5]));
        pos(st, Ctl::SeatBelts, tf2(o[6]));
        pos(st, Ctl::Strobe, tf2(o[5] && !s.ground));
        tap(st, Ctl::Ap1, s.ap);
        tap(st, Ctl::Athr, s.athr);
        pos(st, Ctl::FcuHdg, ((s.hdg_sel - 84.0) / 60.0).clamp(-1.0, 1.0));
        pos(st, Ctl::FcuAlt, ((s.alt_sel - 35000.0) / 20000.0).clamp(-1.0, 1.0));
        pos(st, Ctl::NdRange, ((s.nd_range.max(10.0) / 10.0).log2() / 3.0 - 1.0).clamp(-1.0, 1.0));
        let e = s.n2 > 1.0;
        pos(st, Ctl::EngMaster1, if e { 1.0 } else { 0.0 });
        pos(st, Ctl::EngMaster2, if e { 1.0 } else { 0.0 });
        on(st, Ctl::FireEng1, s.warning.as_ref().is_some_and(|w| w.0.contains("FIRE")));
        if t >= 0.0 && !s.action.is_empty() {
            b.say = Some(s.action.to_string());
        }
    }
}

fn tf2(v: bool) -> f32 {
    if v {
        1.0
    } else {
        -1.0
    }
}
