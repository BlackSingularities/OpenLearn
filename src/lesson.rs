//! Lekcje: model (temat) ma podzespoły (widok z klikalnymi podpisami części) i osobne rozdziały
//! ze scenariuszami. Treść to zwykłe dane w Ruście; tekst używa lekkiego zapisu: akapity rozdziela
//! pusty wiersz, `**pogrubienie**`, `[[podzespół]]` – przycisk przejścia do podzespołu.

use glam::Vec3;

use crate::model::a320::{Part, PlaneState};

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
    /// Silniki pracują (0/1) i odwracacz ciągu (0–1).
    Engines,
    Reverser,
    /// Otwarte osłony wentylatora (0–1).
    Cowls,
    Steer,
    Cargo,
    Apu,
    Turnoff,
    Logo,
    WingLight,
    Load,
    /// Zdjęte górne poszycie lewego skrzydła i paliwo w jego zbiorniku.
    WingOpen,
    /// Zdjęte owiewki prowadnic klap (lewe skrzydło).
    FlapOpen,
    WingFuel,
    /// Otwarte drzwi komory APU.
    ApuDoors,
    /// Drzwi wnęk podwozia otwarte do przeglądu.
    GearDoors,
    /// Otwarte schowki nad głową i drzwi tylnej toalety.
    CabinOpen,
    /// Okno pokazowe: rozłożenie na części i roleta.
    WinOpen,
    Shade,
    /// Zdjęte osłony siłowników sterów.
    CtrlOpen,
    E(EP),
}

/// Parametry zakładek poza stanem samolotu (suwaki, przełączniki i listy modułów). Kolejne moduły A320
/// dopisują tu swoje.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum EP {
    /// Scenariusz zakładki uruchomiony (rusza sam po wejściu; po końcu – „Jeszcze raz”).
    Run,
    /// Strona dolnego ekranu ECAM (SD): 0 – koła, 1 – hydraulika, 2 – prąd, 3 – paliwo, 4 – powietrze.
    SdPage,
    /// Wariant samolotu w module „Warianty” (numer w `a320_variant::SPECS`, 0 – zestaw domyślny).
    Variant,
    /// Pogoda na ekranie nawigacyjnym (radar): 0 – brak, 1 – burze przed samolotem, 2 – obejście burzy.
    Wx,
    /// Pochylenie anteny radaru (stopnie, w dół ujemne).
    Tilt,
    /// Lotnisko pod samolotem (cykl lotu): włączone, położenie (u, v w układzie pasa, m), kurs (rad), wysokość (m).
    Apt,
    AptU,
    AptV,
    AptH,
    AptAlt,
    /// Laboratorium skrzydła: prędkość (km/h), wysokość (m), CL, masa (% maks.), przechylenie (°), zastosowanie
    /// spoilerów, wingtip fence, samolot w śladzie wirów, ujęcie wirów, kąt natarcia (°), linie czasu, pole
    /// ciśnienia, opisy, widok 3D wycinka, konfiguracja klap, profil NACA do porównania, sidestick w bok.
    Vel,
    WHeight,
    WCl,
    WMass,
    WBank,
    WUse,
    Fence,
    WFollow,
    WCam,
    WAlpha,
    WView,
    WPress,
    WLabels,
    WDim,
    WCfg,
    WProfile,
    WStick,
    /// Laboratorium usterzenia: wychylenie lotek, sposób sterowania, środek ciężkości (% SCA), fly-by-wire,
    /// doskonałość, doświadczenie (wznios / statecznik), wznios (°), położenie skrzydła, wielkość statecznika,
    /// pasażerowie z przodu i z tyłu, ładunek w lukach (kg), paliwo (kg).
    Ail,
    YawMode,
    Cg,
    Fbw,
    Ld,
    Exp,
    Dih,
    Layout,
    Fin,
    PaxF,
    PaxR,
    CargoF,
    CargoR,
    MFuel,
    /// Laboratorium podwozia: lądowanie (animacja), obciążenie goleni (%), autobrake, skręt koła przedniego (°),
    /// nawierzchnia, przewidywany tor. Świateł: samolot przed obserwatorem, w powietrzu, lód, śnieg.
    GLand,
    GLoad,
    GAb,
    GTiller,
    GLvl,
    GHint,
    LView,
    LAir,
    LIce,
    LSnow,
    /// APU: pobór prądu w samolocie (kVA), usterka przy wyłączaniu (0 – zwykłe wyłączenie, 1–4 – `ap::FAULT_OPTS`).
    ApLoad,
    ApFault,
    /// Radar: zasięg ND (NM), tryb WX+T (turbulencje), ostrzeganie o uskoku wiatru (PWS).
    WRange,
    Wxt,
    PwsOn,
}

impl EP {
    pub const N: usize = EP::PwsOn as usize + 1;
}

/// Wartości domyślne parametrów.
pub fn par_defaults() -> [f32; EP::N] {
    let mut p = [0.0f32; EP::N];
    for (k, v) in [(EP::Vel, 830.0), (EP::WHeight, 11000.0), (EP::WCl, 0.5), (EP::WMass, 75.0), (EP::WBank, 30.0), (EP::Fence, 1.0), (EP::WAlpha, 5.0), (EP::WPress, 1.0), (EP::WLabels, 1.0), (EP::WFollow, 1.0), (EP::Ail, 0.6), (EP::Cg, 25.0), (EP::Fbw, 1.0), (EP::Ld, 18.0), (EP::Dih, 5.1), (EP::Fin, 1.0), (EP::PaxF, 60.0), (EP::PaxR, 90.0), (EP::CargoF, 1500.0), (EP::CargoR, 2000.0), (EP::MFuel, 10000.0), (EP::GLand, 1.0), (EP::GLoad, 100.0), (EP::GAb, 1.0), (EP::GTiller, 70.0), (EP::GHint, 1.0), (EP::LAir, 1.0), (EP::LIce, 1.0), (EP::LSnow, 1.0), (EP::ApLoad, 40.0), (EP::WRange, 80.0), (EP::Wxt, 1.0), (EP::PwsOn, 1.0)] {
        p[k as usize] = v;
    }
    p
}

/// Stan sceny zakładki: samolot, pora dnia, parametry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneState {
    pub plane: PlaneState,
    pub night: bool,
    pub par: [f32; EP::N],
}

impl SceneState {
    pub fn e(&self, k: EP) -> f32 {
        self.par[k as usize]
    }
    pub fn on(&self, k: EP) -> bool {
        self.par[k as usize] > 0.5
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
            Field::Engines => p.run,
            Field::Reverser => p.reverser,
            Field::Cowls => p.cowl,
            Field::Steer => p.steer,
            Field::Cargo => p.cargo,
            Field::Apu => p.apu,
            Field::Turnoff => b(p.turnoff),
            Field::Logo => b(p.logo),
            Field::WingLight => b(p.wing_light),
            Field::Load => p.load,
            Field::WingOpen => p.wing_open,
            Field::FlapOpen => p.flap_open,
            Field::WingFuel => b(p.wing_fuel),
            Field::ApuDoors => p.apu_doors,
            Field::GearDoors => p.gear_doors,
            Field::CabinOpen => p.cabin_open,
            Field::WinOpen => p.win_open,
            Field::Shade => p.shade,
            Field::CtrlOpen => b(p.ctrl_open),
            Field::E(k) => s.par[k as usize],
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
            Field::Engines => p.run = v,
            Field::Reverser => p.reverser = v,
            Field::Cowls => p.cowl = v,
            Field::Steer => p.steer = v,
            Field::Cargo => p.cargo = v,
            Field::Apu => p.apu = v,
            Field::Turnoff => p.turnoff = on,
            Field::Logo => p.logo = on,
            Field::WingLight => p.wing_light = on,
            Field::Load => p.load = v,
            Field::WingOpen => p.wing_open = v,
            Field::FlapOpen => p.flap_open = v,
            Field::WingFuel => p.wing_fuel = on,
            Field::ApuDoors => p.apu_doors = v,
            Field::GearDoors => p.gear_doors = v,
            Field::CabinOpen => p.cabin_open = v,
            Field::WinOpen => p.win_open = v,
            Field::Shade => p.shade = v,
            Field::CtrlOpen => p.ctrl_open = on,
            Field::E(k) => s.par[k as usize] = v,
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
    /// Wszystkie stery po kolei.
    ControlsCycle,
    /// Rozruch silnika: rozrusznik, zapłon, bieg jałowy.
    EngineStart,
    /// Lądowanie z odwracaczem ciągu.
    Reverse,
    /// Chowanie i wypuszczanie podwozia.
    GearCycle,
    /// Skręt kół przednich przy kołowaniu.
    Steering,
    /// Otwieranie drzwi pasażerskich.
    DoorOpen,
    /// Otwieranie luków ładowni.
    CargoOpen,
    /// Światła przy kolejnych fazach lotu (noc).
    LightsSequence,
    /// Rozruch APU.
    ApuStart,
    /// Załadunek ładowni.
    Loading,
    /// Sidestick i pedały w kokpicie.
    Sidestick,
    /// Dźwignie ciągu od biegu jałowego do startu.
    ThrustLevers,
    /// Klapy i sloty po kolei: 1, 1+F, 2, 3, FULL i z powrotem.
    FlapsSequence,
    /// Spoilery po przyziemieniu.
    GroundSpoilers,
    /// Uruchamianie samolotu: akumulatory, APU, silniki (strony systemów).
    PowerUp,
    /// Cykl lotu: wypychanie i rozruch, kołowanie i start, przelot, podejście i lądowanie, wjazd na stanowisko.
    Pushback,
    Takeoff,
    Cruise,
    Landing,
    Arrival,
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
    /// Przekrój samolotu płaszczyzną symetrii (1 – zdjęta prawa połowa, −1 – lewa, 0 – brak).
    pub half: f32,
    /// Lewy silnik w przekroju (wycięta ćwiartka osłon od strony zewnętrznej).
    pub cutaway: bool,
    /// Laboratorium: mała symulacja zakładki (położenie samolotu, siły i ramka z obliczeniami).
    pub tl: Option<crate::tl::TlMode>,
    /// Strugi powietrza wokół skrzydła.
    pub flow: bool,
}

impl Tab {
    pub fn new(title: &'static str, view: View, text: &'static str) -> Self {
        Self { title, text, view, focus: None, scene: SceneState { plane: PlaneState::default(), night: false, par: par_defaults() }, controls: Vec::new(), auto: None, half: 0.0, cutaway: false, tl: None, flow: false }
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
    /// Ustawia parametr zakładki.
    pub fn e(mut self, k: EP, v: f32) -> Self {
        self.scene.par[k as usize] = v;
        self
    }
    /// Przekrój płaszczyzną symetrii: zdjęta prawa połowa.
    pub fn half(mut self) -> Self {
        self.half = 1.0;
        self
    }
    /// Przekrój płaszczyzną symetrii: zdjęta lewa połowa (widok z lewej do środka).
    pub fn half_left(mut self) -> Self {
        self.half = -1.0;
        self
    }
    /// Lewy silnik w przekroju.
    pub fn cutaway(mut self) -> Self {
        self.cutaway = true;
        self
    }
    pub fn inside(mut self) -> Self {
        self.view.inside = true;
        self
    }
    /// Laboratorium zakładki.
    pub fn tl(mut self, m: crate::tl::TlMode) -> Self {
        self.tl = Some(m);
        self
    }
    /// Strugi powietrza wokół skrzydła.
    pub fn flow(mut self) -> Self {
        self.flow = true;
        self
    }
}

/// Element podzespołu: klikalny podpis (nazwa, opis w dymku po kliknięciu, miejsce na modelu).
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
    /// Podpisy wszystkich części podzespołu; kliknięcie podpisu przybliża część.
    pub elements: Vec<Element>,
    /// Widok podzespołu (pierwszy) i scenariusze, które `Topic::arrange` przenosi na wspólną listę.
    pub tabs: Vec<Tab>,
}

/// Scenariusz na liście; `sub` – podpis grupy wewnątrz rozdziału (pusty – bez podpisu).
pub struct Scenario {
    pub sub: &'static str,
    pub tab: Tab,
}

/// Rozdział: kilka scenariuszy wyjaśniających działanie jednego obszaru, niezależnie od podzespołów.
pub struct Category {
    /// Nagłówek na liście, pod którym stoi rozdział.
    pub head: &'static str,
    /// Punkt rozdziału na samolocie (widok całości).
    pub at: Vec3,
    pub id: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub items: Vec<Scenario>,
}

/// Plan rozdziału: miejsce na liście i na samolocie oraz skąd wziąć scenariusze.
pub struct Shelf {
    pub head: &'static str,
    pub at: [f32; 3],
    pub id: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub places: &'static [Place],
}

pub struct Place {
    pub sub: &'static str,
    pub module: &'static str,
    pub titles: &'static [&'static str],
}

pub struct Topic {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub accent: [u8; 3],
    /// Spacer dookoła modelu.
    pub tour: Vec<Tab>,
    pub modules: Vec<Module>,
    /// Rozdziały ze scenariuszami, niezależnie od podzespołów.
    pub scenarios: Vec<Category>,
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
    /// Widok podzespołu albo całego modelu.
    pub fn home(&self, module: Option<usize>) -> &Tab {
        match module {
            Some(i) => &self.modules[i].tabs[0],
            None => &self.tour[0],
        }
    }
    pub fn scenario(&self, (c, i): (usize, usize)) -> Option<&Scenario> {
        self.scenarios.get(c)?.items.get(i)
    }
    pub fn scenario_count(&self) -> usize {
        self.scenarios.iter().map(|c| c.items.len()).sum()
    }
    /// Wszystkie scenariusze po kolei (wyszukiwarka).
    pub fn scenario_order(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.scenarios.iter().enumerate().flat_map(|(c, k)| (0..k.items.len()).map(move |i| (c, i)))
    }

    /// Przenosi scenariusze z podzespołów na listę według planu; podzespołom zostaje sam widok z podpisami.
    pub fn arrange(mut self, plan: &[Shelf]) -> Self {
        for shelf in plan {
            let mut items = Vec::new();
            for pl in shelf.places {
                for title in pl.titles {
                    let tabs = self.modules.iter_mut().find(|m| m.id == pl.module).map(|m| &mut m.tabs);
                    match tabs.and_then(|t| t.iter().skip(1).position(|x| x.title == *title).map(|k| t.remove(k + 1))) {
                        Some(tab) => items.push(Scenario { sub: pl.sub, tab }),
                        None => debug_assert!(false, "brak scenariusza „{title}” w podzespole „{}”", pl.module),
                    }
                }
            }
            self.scenarios.push(Category { head: shelf.head, at: Vec3::from(shelf.at), id: shelf.id, title: shelf.title, icon: shelf.icon, items });
        }
        self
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
        let b = parse("To **Airbus** A320.\n\n[[skrzydlo]]");
        assert_eq!(b.len(), 2);
        let Block::Para(p) = &b[0] else { panic!() };
        assert_eq!(p[1], Span { text: "Airbus".into(), bold: true });
        assert_eq!(b[1], Block::Link("skrzydlo".into()));
    }
}
