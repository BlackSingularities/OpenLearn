//! Lekcje: model (temat) → moduły (podzespoły) → zakładki. Treść to zwykłe dane w Ruście; tekst
//! zakładki używa lekkiego zapisu: akapity rozdziela pusty wiersz, `**pogrubienie**`, `[[moduł]]` –
//! przycisk przejścia do modułu.

use glam::Vec3;

use crate::model::a350::{Part, PlaneState};

/// Wielkość sterowana suwakiem albo przełącznikiem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Flaps,
    Spoilers,
    Roll,
    Pitch,
    Yaw,
    GearUp,
    Thrust,
    Nav,
    Beacon,
    Strobe,
    Landing,
    Taxi,
    Night,
    Door,
    /// Przestawienie statecznika poziomego: −1…1 (±5°).
    Trim,
    E(EP),
}

/// Parametry sceny silnika (suwaki, przełączniki i listy zakładek modułu silnika).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum EP {
    Throttle,
    Explode,
    Cut,
    Labels,
    V0,
    Alt,
    View,
    Stream,
    Follow,
    Trail,
    Pace,
    Q,
    Regime,
    X,
    Stations,
    Stages,
    Pis,
    N2,
    Vsv,
    CExplode,
    Fuel,
    Air,
    Cfg,
    Bearings,
    Bpr,
    RType,
    Deploy,
    Ab,
    Nozzle,
    Scenario,
    Speed,
    Run,
    Failure,
    EngRun,
    /// Radar pogodowy: pochylenie anteny (°), zasięg ND (NM), pogoda, AUTO, poziom lotu, tłumienie odbić
    /// od ziemi, WX+T, PWS, strona obejścia burzy, owiewka otwarta.
    Tilt,
    Range,
    Storm,
    Auto,
    Fl,
    Gcs,
    Wxt,
    PwsOn,
    Side,
    Open,
    /// Kokpit: wybrany scenariusz albo ekran.
    CkScn,
    /// Usterzenie: lotki, sposób sterowania odchyleniem, środek ciężkości (% SCA), fly-by-wire, prędkość (km/h),
    /// doskonałość, doświadczenie (przechylenie/odchylenie), wznios (°), układ skrzydła, wielkość statecznika,
    /// pasażerowie z przodu (pierwsza klasa i biznes) i z tyłu (premium i ekonomiczna), ładunek w lukach (kg), paliwo (kg).
    Ail,
    YawMode,
    Cg,
    Fbw,
    Vel,
    Ld,
    Exp,
    Dih,
    Layout,
    Fin,
    PaxF,
    PaxR,
    CargoF,
    CargoR,
    Load,
    /// Skrzydło: wysokość (m), współczynnik siły nośnej, masa (% MTOW), przechylenie (°), zastosowanie spojlerów,
    /// winglety, ujęcie kamery.
    WHeight,
    WCl,
    WMass,
    WBank,
    WUse,
    Winglets,
    WCam,
    /// Plaster skrzydła: kąt natarcia (°), linie czasu zamiast smug, pole ciśnienia, opisy.
    WAlpha,
    WView,
    WPress,
    WLabels,
    /// Skrzydło: widok 3D większego wycinka zamiast plastra, konfiguracja klap, samolot w śladzie wirów,
    /// sidestick w bok (−1…1).
    WDim,
    WCfg,
    WFollow,
    WStick,
    /// Skrzydło: ruch mechanizacji w zakładce „Skrzydło od środka”, profil NACA do porównania z profilem A350.
    WAnim,
    WProfile,
    /// Podwozie: obciążenie goleni (%), lądowanie (animacja), autobrake, skręt koła przedniego (°), pas,
    /// przewidywany tor.
    GLoad,
    GLand,
    GAb,
    GTiller,
    GLvl,
    GHint,
    /// Światła: miejsce obserwatora (sektory), samolot w powietrzu, lód na skrzydle, śnieg.
    LView,
    LAir,
    LIce,
    LSnow,
    /// APU: pobór prądu w samolocie (kVA), scenariusz wyłączenia (zwykłe, pożar, nadobroty, olej, EGT).
    ApLoad,
    ApFault,
    /// Cykl „Od lądowania do lądowania”: bieżący etap (0–14).
    CyStage,
}

impl EP {
    pub const N: usize = EP::CyStage as usize + 1;
}

/// Wartości domyślne parametrów silnika.
pub fn eng_defaults() -> [f32; EP::N] {
    let mut e = [0.0f32; EP::N];
    for (k, v) in [(EP::Throttle, 0.6), (EP::Cut, 1.0), (EP::Labels, 1.0), (EP::Pace, 1.0), (EP::Follow, 1.0), (EP::Trail, 1.0), (EP::X, 440.0), (EP::Stations, 1.0), (EP::Stages, 6.0), (EP::Pis, 1.32), (EP::N2, 0.95), (EP::Vsv, 1.0), (EP::Fuel, 0.7), (EP::Cfg, 2.0), (EP::Bearings, 1.0), (EP::Bpr, 9.3), (EP::Nozzle, 0.3), (EP::Speed, 1.5), (EP::EngRun, 1.0), (EP::V0, 0.0), (EP::Tilt, -1.5), (EP::Range, 80.0), (EP::Fl, 350.0), (EP::Wxt, 1.0), (EP::PwsOn, 1.0), (EP::Open, 1.0), (EP::Ail, 0.6), (EP::Cg, 25.0), (EP::Fbw, 1.0), (EP::Vel, 500.0), (EP::Ld, 18.0), (EP::Dih, 5.5), (EP::Fin, 1.0), (EP::PaxF, 50.0), (EP::PaxR, 160.0), (EP::CargoF, 12000.0), (EP::CargoR, 8000.0), (EP::Load, 80000.0), (EP::WHeight, 11000.0), (EP::WCl, 0.5), (EP::WMass, 75.0), (EP::WBank, 30.0), (EP::Winglets, 1.0), (EP::WAlpha, 5.0), (EP::WPress, 1.0), (EP::WLabels, 1.0), (EP::WFollow, 1.0), (EP::WAnim, 1.0), (EP::GLoad, 100.0), (EP::GLand, 1.0), (EP::GAb, 2.0), (EP::GTiller, 70.0), (EP::GHint, 1.0), (EP::LAir, 1.0), (EP::LIce, 1.0), (EP::LSnow, 1.0), (EP::ApLoad, 60.0)] {
        e[k as usize] = v;
    }
    e
}

/// Stan sceny zakładki: samolot, pora dnia, parametry silnika.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneState {
    pub plane: PlaneState,
    pub night: bool,
    pub eng: [f32; EP::N],
}

impl SceneState {
    pub fn e(&self, k: EP) -> f32 {
        self.eng[k as usize]
    }
    pub fn on(&self, k: EP) -> bool {
        self.eng[k as usize] > 0.5
    }
}

/// Największe przestawienie statecznika poziomego na suwaku (5°).
pub const TRIM_MAX: f32 = 5.0 * std::f32::consts::PI / 180.0;

impl Field {
    pub fn get(self, s: &SceneState) -> f32 {
        let b = |v: bool| if v { 1.0 } else { 0.0 };
        let p = &s.plane;
        match self {
            Field::Flaps => p.flaps,
            Field::Spoilers => p.spoilers,
            Field::Roll => p.roll,
            Field::Pitch => p.pitch,
            Field::Yaw => p.yaw,
            Field::GearUp => p.gear_up,
            Field::Thrust => p.thrust,
            Field::Nav => b(p.nav),
            Field::Beacon => b(p.beacon),
            Field::Strobe => b(p.strobe),
            Field::Landing => b(p.landing),
            Field::Taxi => b(p.taxi),
            Field::Night => b(s.night),
            Field::Door => p.door,
            Field::Trim => p.trim / TRIM_MAX,
            Field::E(k) => s.eng[k as usize],
        }
    }
    pub fn set(self, s: &mut SceneState, v: f32) {
        let p = &mut s.plane;
        let on = v > 0.5;
        match self {
            Field::Flaps => p.flaps = v,
            Field::Spoilers => p.spoilers = v,
            Field::Roll => p.roll = v,
            Field::Pitch => p.pitch = v,
            Field::Yaw => p.yaw = v,
            Field::GearUp => p.gear_up = v,
            Field::Thrust => p.thrust = v,
            Field::Nav => p.nav = on,
            Field::Beacon => p.beacon = on,
            Field::Strobe => p.strobe = on,
            Field::Landing => p.landing = on,
            Field::Taxi => p.taxi = on,
            Field::Night => s.night = on,
            Field::Door => p.door = v,
            Field::Trim => p.trim = v * TRIM_MAX,
            Field::E(k) => s.eng[k as usize] = v,
        }
    }
}

/// Kontrolka zakładki.
#[derive(Clone, Debug)]
pub enum Ctl {
    /// Suwak: pole, podpis, zakres, jednostka wyświetlana i mnożnik (np. 0–1 → 0–35°).
    Slider { field: Field, label: &'static str, min: f32, max: f32, unit: &'static str, scale: f32 },
    /// Lista położeń (np. klapy 0, 1, 2, 3, FULL).
    Steps { field: Field, label: &'static str, options: &'static [(&'static str, f32)] },
    Toggle { field: Field, label: &'static str },
    /// Lista rozwijana (wybory o długich nazwach).
    Choice { field: Field, label: &'static str, options: &'static [(&'static str, f32)] },
    /// Przycisk uruchamiający scenariusz.
    Play { label: &'static str, anim: Anim },
    /// Przycisk włączający parametr (np. „Rozpocznij” / „Zatrzymaj i wróć do początku”).
    Run { field: Field, label: &'static str, label_on: &'static str },
}

/// Scenariusze – zaplanowane w czasie zmiany stanu z opisami w dymku.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anim {
    /// Wszystkie stery po kolei (strona główna usterzenia).
    ControlsCycle,
    /// Klapy i sloty od schowanych do pełnych i z powrotem.
    FlapsCycle,
    /// Przyziemienie: spojlery w górę, ciąg wsteczny.
    Touchdown,
    /// Chowanie i wypuszczanie podwozia.
    GearCycle,
    /// Rozruch silników.
    EngineStart,
    /// Światła od postoju do startu.
    LightsSequence,
    /// Otwieranie i zamykanie drzwi.
    DoorCycle,
}

/// Tryb sceny silnika (każda zakładka modułu silnika ma własne symulacje i ramki).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EMode {
    View3d,
    Thrust,
    AirPath,
    Stations,
    Compressor,
    Combustor,
    Shafts,
    Bypass,
    Reverser,
    Afterburner,
    Start,
    Accessories,
    Failures,
}

/// Ujęcie kamery zakładki.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub eye: Vec3,
    pub target: Vec3,
    pub inside: bool,
    /// Najmniejszy poziomy kąt widzenia (stopnie) – szersze ujęcie, gdy trzeba zmieścić cały panel; 0 – zwykły.
    pub wide: f32,
}

impl Tab {
    /// Szersze ujęcie: poziomy kąt widzenia co najmniej `deg` stopni (np. cały panel ekranów).
    pub fn wide(mut self, deg: f32) -> Self {
        self.view.wide = deg;
        self
    }
}

pub const fn view(eye: [f32; 3], target: [f32; 3]) -> View {
    View { eye: Vec3::from_array(eye), target: Vec3::from_array(target), inside: false, wide: 0.0 }
}

pub struct Tab {
    pub title: &'static str,
    pub text: &'static str,
    pub view: View,
    /// Część wyróżniona poświatą.
    pub focus: Option<Part>,
    pub scene: SceneState,
    pub controls: Vec<Ctl>,
    /// Scenariusz włączany od razu po wejściu (pętla).
    pub auto: Option<Anim>,
    /// Miejsce numeru zakładki na modelu.
    pub spot: Option<Vec3>,
    /// Strugi powietrza opływające skrzydło.
    pub flow: bool,
    /// Przekrój lewego silnika.
    pub cutaway: bool,
    /// Scena samego silnika (zamiast samolotu).
    pub engine: Option<EMode>,
    /// Scenariusz tankowania na samolocie.
    pub refuel: bool,
    /// Zakładka modułu radaru pogodowego.
    pub radar: Option<crate::radar::RMode>,
    /// Przebieg etapami (elektryka, czarne skrzynki).
    pub story: Option<crate::story::Story>,
    /// Zakładka modułu kokpitu.
    pub ck: Option<crate::ck::CkMode>,
    /// Przekrój samolotu płaszczyzną symetrii (1 – zdjęta prawa połowa, −1 – lewa, 0 – brak).
    pub half: f32,
    /// Zakładka laboratorium usterzenia.
    pub tl: Option<crate::tl::TlMode>,
    /// Samolot na lotnisku (cykl „Od lądowania do lądowania”): pełna animacja albo postój z całą obsługą.
    pub cy: Option<CyMode>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CyMode {
    Home,
    Cycle,
}

impl Tab {
    pub fn new(title: &'static str, view: View, text: &'static str) -> Self {
        Self { title, text, view, focus: None, scene: SceneState { plane: PlaneState::default(), night: false, eng: eng_defaults() }, controls: Vec::new(), auto: None, spot: None, flow: false, cutaway: false, engine: None, refuel: false, radar: None, story: None, ck: None, half: 0.0, tl: None, cy: None }
    }
    pub fn focus(mut self, p: Part) -> Self {
        self.focus = Some(p);
        self
    }
    pub fn plane(mut self, f: impl FnOnce(&mut PlaneState)) -> Self {
        f(&mut self.scene.plane);
        self
    }
    pub fn night(mut self) -> Self {
        self.scene.night = true;
        self
    }
    pub fn ctl(mut self, c: Ctl) -> Self {
        self.controls.push(c);
        self
    }
    pub fn auto(mut self, a: Anim) -> Self {
        self.auto = Some(a);
        self
    }
    pub fn spot(mut self, p: [f32; 3]) -> Self {
        self.spot = Some(Vec3::from_array(p));
        self
    }
    pub fn engine(mut self, m: EMode) -> Self {
        self.engine = Some(m);
        self
    }
    pub fn radar(mut self, m: crate::radar::RMode) -> Self {
        self.radar = Some(m);
        self
    }
    pub fn elec(mut self, m: crate::elec::EMode) -> Self {
        self.story = Some(crate::story::Story::Elec(m));
        self
    }
    pub fn rec(mut self, m: crate::rec::RecMode) -> Self {
        self.story = Some(crate::story::Story::Rec(m));
        self
    }
    pub fn tl(mut self, m: crate::tl::TlMode) -> Self {
        self.tl = Some(m);
        self
    }
    pub fn cy(mut self, m: CyMode) -> Self {
        self.cy = Some(m);
        self
    }
    pub fn refuel(mut self) -> Self {
        self.refuel = true;
        self
    }
    /// Ustawia parametr silnika.
    pub fn e(mut self, k: EP, v: f32) -> Self {
        self.scene.eng[k as usize] = v;
        self
    }
    pub fn cutaway(mut self) -> Self {
        self.cutaway = true;
        self
    }
    pub fn flow(mut self) -> Self {
        self.flow = true;
        self
    }
    pub fn inside(mut self) -> Self {
        self.view.inside = true;
        self
    }
}

/// Element modułu: podpis na stronie głównej modułu (nazwa, opis po kliknięciu, miejsce na modelu).
#[derive(Clone, Copy, Debug)]
pub struct Element {
    pub name: &'static str,
    pub desc: &'static str,
    pub at: Vec3,
}

pub struct Module {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub icon: &'static str,
    pub part: Option<Part>,
    /// Elementy modułu – podpisy wszystkich części na stronie głównej modułu (zakładka „0”).
    pub elements: Vec<Element>,
    pub tabs: Vec<Tab>,
}

pub struct Topic {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub accent: [u8; 3],
    /// Spacer dookoła modelu.
    pub tour: Vec<Tab>,
    pub modules: Vec<Module>,
    /// Punkty podpisów części na widoku ogólnym.
    pub labels: Vec<(Part, Vec3)>,
}

impl Topic {
    pub fn module(&self, id: &str) -> Option<usize> {
        self.modules.iter().position(|m| m.id == id)
    }
    pub fn module_of(&self, part: Part) -> Option<usize> {
        self.modules.iter().position(|m| m.part == Some(part))
    }
    pub fn tabs(&self, module: Option<usize>) -> &[Tab] {
        match module {
            Some(i) => &self.modules[i].tabs,
            None => &self.tour,
        }
    }
    pub fn tab_count(&self) -> usize {
        self.tour.len() + self.modules.iter().map(|m| m.tabs.len()).sum::<usize>()
    }
}

/* ------------------------------------------------------------------ tekst */

#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub text: String,
    pub bold: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Para(Vec<Span>),
    /// Punkt wyliczenia (wiersz zaczynający się od „- ”).
    Bullet(Vec<Span>),
    Link(String),
}

/// Rozbiór tekstu zakładki na bloki.
pub fn parse(text: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let spans = |s: &str| -> Vec<Span> {
        s.split("**").enumerate().filter(|(_, x)| !x.is_empty()).map(|(i, x)| Span { text: x.to_string(), bold: i % 2 == 1 }).collect()
    };
    for para in text.split("\n\n") {
        let lines: Vec<&str> = para.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if !lines.is_empty() && lines.iter().all(|l| l.starts_with("- ")) {
            out.extend(lines.iter().map(|l| Block::Bullet(spans(&l[2..]))));
            continue;
        }
        let para = para.split_whitespace().collect::<Vec<_>>().join(" ");
        if para.is_empty() {
            continue;
        }
        if let Some(id) = para.strip_prefix("[[").and_then(|r| r.strip_suffix("]]")) {
            out.push(Block::Link(id.to_string()));
            continue;
        }
        out.push(Block::Para(spans(&para)));
    }
    out
}

/// Tekst bez znaczników (wyszukiwarka).
pub fn plain(text: &str) -> String {
    text.replace("**", "").replace("[[", "").replace("]]", "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markup() {
        let b = parse("To **Airbus** A350.\n\n[[skrzydlo]]");
        assert_eq!(b.len(), 2);
        let Block::Para(p) = &b[0] else { panic!() };
        assert_eq!(p[1], Span { text: "Airbus".into(), bold: true });
        assert_eq!(b[1], Block::Link("skrzydlo".into()));
    }
}
