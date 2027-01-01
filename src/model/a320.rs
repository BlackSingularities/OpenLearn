//! Airbus A320ceo (CFM56-5B, wingtip fence) – model budowany z równań. Jeden zestaw domyślny we wszystkich
//! modułach; pozostałe warianty rodziny (A318, A319, A321, V2500, neo) pokaże osobny moduł wariantów.
//!
//! Wymiary pochodzą z pomiarów własnych modeli SketchUp autora (przekroje płaszczyznami, narzędzie
//! `tools/skp/skp.py`) i z danych lotniskowych Airbusa: długość 37,57 m, rozpiętość 34,10 m, wysokość 11,76 m,
//! rozstaw kół 7,59 m, baza kół 12,64 m. Z modeli brane są tylko liczby – siatka powstaje tutaj z tabel.
//!
//! Etap 2 przejścia z A350: płatowiec (kadłub z owiewką skrzydła, skrzydło z ruchomymi powierzchniami,
//! usterzenie). Silniki rysuje `cfm56`, pozostałe zespoły – osobne moduły `a320_*`.
//!
//! Układ: x – od nosa do ogona, y – w górę, z – w lewo (lewe skrzydło +z), metry. Tabele są w układzie
//! pomiarów (nos w x = 0, oś kadłuba na wysokości 3,955 m) i przesuwane o `DX`, `DY`.

use std::f32::consts::{PI, TAU};

use glam::{Mat4, Vec3};

use crate::geom::{lerp_table, lin, refine, Mat, MeshBuilder, Piece, F_SKIN};

/// Przesunięcie z układu pomiarów do układu programu.
pub(crate) const DX: f32 = -18.0;
pub(crate) const DY: f32 = -3.955;

/// Płyta postojowa (koła na ziemi, amortyzatory ugięte pod ciężarem).
pub const GROUND: f32 = 0.20 + DY;
pub const NOSE_X: f32 = DX;
pub const TAIL_X: f32 = 37.30 + DX;

pub(crate) fn pt(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x + DX, y + DY, z)
}

/* ------------------------------------------------------------------ części */

/// Podzespół samolotu: podświetlanie, klikanie i moduł lekcji, który otwiera.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Fuselage = 1,
    Wing,
    Engine,
    Tail,
    Gear,
    Apu,
    Cockpit,
    Radar,
    Lights,
    Doors,
    Cabin,
    Hold,
    Recorders,
}

impl Part {
    pub const ALL: [Part; 13] = [Part::Fuselage, Part::Wing, Part::Engine, Part::Tail, Part::Gear, Part::Apu, Part::Cockpit, Part::Radar, Part::Lights, Part::Doors, Part::Cabin, Part::Hold, Part::Recorders];

    pub fn from_id(id: u32) -> Option<Part> {
        Self::ALL.into_iter().find(|p| *p as u32 == id)
    }
    pub const fn id(self) -> u32 {
        self as u32
    }
    pub fn name(self) -> &'static str {
        match self {
            Part::Fuselage => "kadłub",
            Part::Wing => "skrzydło",
            Part::Engine => "silnik",
            Part::Tail => "usterzenie",
            Part::Gear => "podwozie",
            Part::Apu => "APU",
            Part::Cockpit => "kokpit",
            Part::Radar => "radar pogodowy",
            Part::Lights => "światła",
            Part::Doors => "drzwi",
            Part::Cabin => "kabina",
            Part::Hold => "ładownie",
            Part::Recorders => "rejestratory",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Part::Fuselage => "fuselage",
            Part::Wing => "wing",
            Part::Engine => "engine",
            Part::Tail => "tail",
            Part::Gear => "gear",
            Part::Apu => "apu",
            Part::Cockpit => "cockpit",
            Part::Radar => "radar",
            Part::Lights => "lights",
            Part::Doors => "doors",
            Part::Cabin => "cabin",
            Part::Hold => "hold",
            Part::Recorders => "recorders",
        }
    }
}

/* ------------------------------------------------------------------ węzły */

/// Węzły (osobne macierze w shaderze). 0 – część nieruchoma. Pary: lewa strona, prawa = lewa + 1.
pub mod node {
    pub const STATIC: u32 = 0;
    pub const SLAT: u32 = 1;
    pub const FLAP_IN: u32 = 3;
    pub const FLAP_OUT: u32 = 5;
    pub const AILERON: u32 = 7;
    pub const ELEVATOR: u32 = 9;
    pub const RUDDER: u32 = 11;
    /// Statecznik poziomy (przestawiany trymerem) – obie połówki razem.
    pub const THS: u32 = 12;
    /// Spojlery 1–5: lewe 20–24, prawe 25–29.
    pub const SPOILER: u32 = 20;
    /// Końcówki skrzydeł: wingtip fence (A320ceo, domyślnie) i sharklet (tylko w module wariantów).
    pub const FENCE: u32 = 120;
    pub const SHARKLET: u32 = 122;
    /// Owiewki prowadnic klap: wewnętrzna, środkowa, zewnętrzna (po dwa węzły: lewy, prawy).
    pub const TRACK: u32 = 124;
    /// Owiewka radaru (podnoszona na zawiasie u góry) i antena radaru (przemiata na boki); 132–134 – podpórki i głowica w `a320_radar`.
    pub const RADOME: u32 = 130;
    pub const ANTENNA: u32 = 131;
    /// Ostatni węzeł pierwszej setki: położenie całego samolotu (macierz świata).
    pub const WORLD: u32 = 255;
    /// Węzły od 256 w górę: numer ma dziewiąty bit, zapisywany w bicie 28 numeru części (zob. `bits`).
    pub const COUNT: usize = 512;

    /// Bity numeru części niosące węzeł `n` (0–511): młodsze osiem w bitach 16–23, dziewiąty w bicie 28.
    pub const fn bits(n: u32) -> u32 {
        ((n & 255) << 16) | ((n >> 8) << 28)
    }
    /// Węzeł zapisany w numerze części.
    pub const fn of(part: u32) -> usize {
        (((part >> 16) & 255) | (((part >> 28) & 1) << 8)) as usize
    }
}

/* ------------------------------------------------------------------ stan */

/// Stan samolotu (wszystko, czym poruszają zakładki i suwaki).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaneState {
    /// Klapy i sloty: 0 – schowane, 1 – FULL.
    pub flaps: f32,
    /// Spojlery: 0 – schowane, 1 – pełne wychylenie.
    pub spoilers: f32,
    /// Stery (−1…1): przechylenie, pochylenie, odchylenie.
    pub roll: f32,
    pub pitch: f32,
    pub yaw: f32,
    /// Przestawienie statecznika poziomego (rad).
    pub trim: f32,
    /// Podwozie: 0 – wypuszczone, 1 – schowane.
    pub gear_up: f32,
    /// Ciąg silników 0…1.
    pub thrust: f32,
    pub nav: bool,
    pub beacon: bool,
    pub strobe: bool,
    pub landing: bool,
    pub taxi: bool,
    /// Drzwi pasażerskie: 0 – zamknięte, 1 – otwarte.
    pub door: f32,
    /// 0 – na ziemi, 1 – w powietrzu.
    pub air: f32,
    /// Położenie całego samolotu w locie (rad): przechylenie, pochylenie, odchylenie – wokół `pivot`.
    pub bank: f32,
    pub att_pitch: f32,
    pub att_yaw: f32,
    pub pivot: Vec3,
    /// Silniki pracują: 0 – wyłączone, 1 – pracują (rozkręcanie i zatrzymanie trwa chwilę).
    pub run: f32,
    /// Odwracacz ciągu: 0 – schowany, 1 – otwarty.
    pub reverser: f32,
    /// Osłony wentylatora obu silników: 0 – zamknięte, 1 – otwarte.
    pub cowl: f32,
    /// Rdzeń silnika w przekroju: 0 – rozcięty, 1 – cały kadłub z osprzętem (zdjęta tylko gondola i osłona rdzenia).
    pub dress: f32,
    /// Kąty obrotu wirników N1 i N2 (rad) – liczone w czasie z prędkości, nie ustawiane w zakładkach.
    pub n1_turn: f32,
    pub n2_turn: f32,
    /// Skręt kół przednich (−1…1, ±75°).
    pub steer: f32,
    /// Luki ładowni: 0 – zamknięte, 1 – otwarte.
    pub cargo: f32,
    /// APU: 0 – wyłączone, 1 – pracuje.
    pub apu: f32,
    pub turnoff: bool,
    pub logo: bool,
    /// Reflektory krawędzi natarcia (oglądanie oblodzenia).
    pub wing_light: bool,
    /// Ładownie: 0 – puste, 1 – załadowane (kontenery pojawiają się po jednym).
    pub load: f32,
    /// Owiewka radaru: 0 – zamknięta, 1 – podniesiona (antena wtedy przemiata na pokaz).
    pub radome: f32,
    /// Sam szkielet kadłuba: wyposażenie kabiny i ładowni zdjęte.
    pub bare: bool,
    /// Lewe skrzydło: 0 – zamknięte, 1 – zdjęte górne poszycie; paliwo widoczne w zbiorniku.
    pub wing_open: f32,
    /// Zdjęte owiewki prowadnic klap lewego skrzydła (0–1).
    pub flap_open: f32,
    pub wing_fuel: bool,
    /// Drzwi komory APU: 0 – zamknięte, 1 – otwarte.
    pub apu_doors: f32,
    /// Drzwi wnęk podwozia otwarte ręcznie do przeglądu (0–1).
    pub gear_doors: f32,
    /// Otwarte schowki nad głową i drzwi tylnej toalety (0–1).
    pub cabin_open: f32,
    /// Okno pokazowe (`a320_window::SHOW`): rozłożenie na części i opuszczenie rolety (0–1).
    pub win_open: f32,
    pub shade: f32,
    /// Wysunięcie reflektorów lądowania spod skrzydeł (0–1); goni `landing`.
    pub landing_ext: f32,
    /// Lampa robocza w komorze APU (zakładki z przekrojem).
    pub apu_lamp: bool,
    /// Zdjęte osłony siłowników sterów (lewa lotka, lewy statecznik poziomy, lewa strona pionowego).
    pub ctrl_open: bool,
    /// Holownik: 0 – nie ma go, 1 – podpięty do koła przedniego, 1–2 – odjeżdża.
    pub tug: f32,
    /// Uniesienie całego samolotu (m) – laboratorium siły nośnej.
    pub lift: f32,
    /// Położenie i stery ustawia symulacja zakładki – bez dodatkowego wygładzania.
    pub snap: bool,
    /// Ugięcie amortyzatorów względem postoju (m; dodatnie – mocniej ugięte): goleń główna i przednia.
    pub stroke: f32,
    pub stroke_nose: f32,
    /// Widoczne światła pozycyjne: czerwone, zielone, białe (obserwator widzi tylko swój sektor).
    pub nav_vis: [bool; 3],
    /// Drzwi, zjeżdżalnie i wyjścia awaryjne w laboratoriach drzwi.
    pub dr: super::a320_doors::Doors,
    /// Laboratoria APU: obrót wirnika (rad), otwarcie klapy wlotu i zaworu upustowego (0–1).
    pub apu_lab: Option<[f32; 3]>,
    /// Zawór wylotowy kabiny (otwarcie 0–1) i maski tlenowe (0 – schowane, 1 – wypadły).
    pub ofv: f32,
    pub masks: f32,
    /// Antena radaru w laboratorium: kąt przemiatania i pochylenie (°); None – ruch na pokaz przy podniesionej owiewce.
    pub radar: Option<[f32; 2]>,
    /// Rejestrator na stole przy ogonie (laboratoria rejestratorów, `rc::pose`); None – stół ukryty.
    pub rec: Option<[f32; 6]>,
    /// Laboratoria elektryki (`a320_elec::pose`): wózek GPU, wtyczka, wysunięcie RAT, obrót śmigła RAT.
    pub elec: Option<[f32; 4]>,
    /// Laboratoria kokpitu: położenia pokręteł, dźwigienek i dźwigni ciągu (None – zwykłe).
    pub ck: Option<super::a320_cockpit::Knobs>,
    /// Laboratorium załadunku: kontenery, podnośniki i wózki (None – sprzętu nie ma).
    pub loading: Option<super::a320_hold::Loading>,
}

impl Default for PlaneState {
    fn default() -> Self {
        Self {
            flaps: 0.0,
            spoilers: 0.0,
            roll: 0.0,
            pitch: 0.0,
            yaw: 0.0,
            trim: 0.0,
            gear_up: 0.0,
            thrust: 0.0,
            nav: true,
            beacon: false,
            strobe: false,
            landing: false,
            taxi: false,
            door: 0.0,
            air: 0.0,
            bank: 0.0,
            att_pitch: 0.0,
            att_yaw: 0.0,
            pivot: Vec3::ZERO,
            run: 0.0,
            reverser: 0.0,
            cowl: 0.0,
            dress: 0.0,
            n1_turn: 0.0,
            n2_turn: 0.0,
            steer: 0.0,
            cargo: 0.0,
            apu: 0.0,
            turnoff: false,
            logo: false,
            wing_light: false,
            load: 1.0,
            radome: 0.0,
            bare: false,
            wing_open: 0.0,
            flap_open: 0.0,
            wing_fuel: false,
            apu_doors: 0.0,
            gear_doors: 0.0,
            cabin_open: 0.0,
            win_open: 0.0,
            shade: 0.3,
            landing_ext: 0.0,
            apu_lamp: false,
            ctrl_open: false,
            tug: 0.0,
            lift: 0.0,
            snap: false,
            stroke: 0.0,
            stroke_nose: 0.0,
            nav_vis: [true; 3],
            dr: Default::default(),
            apu_lab: None,
            ofv: 1.0,
            masks: 0.0,
            radar: None,
            rec: None,
            elec: None,
            ck: None,
            loading: None,
        }
    }
}

impl PlaneState {
    /// Obroty wału N1 (wentylator) i N2 (rdzeń) jako ułamek obrotów maksymalnych.
    pub fn n1(&self) -> f32 {
        self.run * (0.21 + 0.79 * self.thrust.clamp(0.0, 1.0))
    }
    pub fn n2(&self) -> f32 {
        self.run * (0.60 + 0.38 * self.thrust.clamp(0.0, 1.0))
    }
    /// Prędkości kątowe wirników (rad/s).
    pub fn omega(&self) -> (f32, f32) {
        let k = TAU / 60.0;
        (self.n1() * super::cfm56::N1_RPM * k, self.n2() * super::cfm56::N2_RPM * k)
    }
    /// Obrót wirników o czas `dt`.
    pub fn spin(&mut self, dt: f32) {
        let (a, b) = self.omega();
        self.n1_turn = (self.n1_turn + a * dt).rem_euclid(TAU);
        self.n2_turn = (self.n2_turn + b * dt).rem_euclid(TAU);
    }

    /// Płynne dojście do stanu `to` (wielkości ciągłe gonią cel, przełączniki od razu).
    pub fn approach(&mut self, to: &PlaneState, dt: f32) {
        let k = (dt * 3.0).min(1.0);
        let go = |a: &mut f32, b: f32| *a += (b - *a) * k;
        go(&mut self.flaps, to.flaps);
        go(&mut self.spoilers, to.spoilers);
        go(&mut self.roll, to.roll);
        go(&mut self.pitch, to.pitch);
        go(&mut self.yaw, to.yaw);
        go(&mut self.trim, to.trim);
        // pełny cykl z drzwiami trwa ok. 6 s (naprawdę 8–10 s)
        self.gear_up += (to.gear_up - self.gear_up).clamp(-dt / 6.0, dt / 6.0);
        self.gear_doors += (to.gear_doors - self.gear_doors).clamp(-dt * 0.6, dt * 0.6);
        // reflektor lądowania wysuwa się z wnęki ok. 1,5 s
        self.landing_ext += ((to.landing as u8 as f32) - self.landing_ext).clamp(-dt * 0.7, dt * 0.7);
        self.cabin_open += (to.cabin_open - self.cabin_open).clamp(-dt * 0.9, dt * 0.9);
        self.win_open += (to.win_open - self.win_open).clamp(-dt * 0.6, dt * 0.6);
        self.shade += (to.shade - self.shade).clamp(-dt * 1.2, dt * 1.2);
        go(&mut self.thrust, to.thrust);
        go(&mut self.air, to.air);
        go(&mut self.bank, to.bank);
        go(&mut self.att_pitch, to.att_pitch);
        go(&mut self.att_yaw, to.att_yaw);
        go(&mut self.reverser, to.reverser);
        self.dress = to.dress;
        self.cowl += (to.cowl - self.cowl).clamp(-dt * 0.6, dt * 0.6);
        go(&mut self.steer, to.steer);
        // drzwi i luki ruszają się wolniej (napęd ręczny albo elektryczny)
        self.door += (to.door - self.door) * (dt * 1.4).min(1.0);
        self.cargo += (to.cargo - self.cargo) * (dt * 1.0).min(1.0);
        self.dr = to.dr;
        self.apu_lab = to.apu_lab;
        self.ofv = to.ofv;
        self.masks = to.masks;
        self.radar = to.radar;
        self.rec = to.rec;
        self.elec = to.elec;
        self.ck = to.ck;
        self.loading = to.loading;
        if to.loading.is_some() {
            self.cargo = to.cargo;
            self.load = to.load;
        }
        self.apu += (to.apu - self.apu) * (dt * 0.5).min(1.0);
        self.turnoff = to.turnoff;
        self.logo = to.logo;
        self.wing_light = to.wing_light;
        self.load += (to.load - self.load) * (dt * 0.6).min(1.0);
        self.radome += (to.radome - self.radome) * (dt * 0.8).min(1.0);
        self.bare = to.bare;
        self.wing_open += (to.wing_open - self.wing_open).clamp(-dt * 0.8, dt * 0.8);
        self.flap_open += (to.flap_open - self.flap_open).clamp(-dt * 0.8, dt * 0.8);
        self.wing_fuel = to.wing_fuel;
        self.apu_lamp = to.apu_lamp;
        self.ctrl_open = to.ctrl_open;
        self.apu_doors += (to.apu_doors - self.apu_doors).clamp(-dt * 0.7, dt * 0.7);
        // holownik pojawia się i znika od razu, odjeżdża płynnie
        self.tug = if to.tug < 0.5 || self.tug < 0.5 { to.tug } else { self.tug + (to.tug - self.tug) * (dt * 1.5).min(1.0) };
        // silnik rozkręca się i zwalnia wolniej niż ruszają się stery
        self.run += (to.run - self.run) * (dt * 0.8).min(1.0);
        self.pivot = to.pivot;
        self.lift += (to.lift - self.lift) * k;
        self.snap = to.snap;
        self.stroke += (to.stroke - self.stroke) * k;
        self.stroke_nose += (to.stroke_nose - self.stroke_nose) * k;
        self.nav_vis = to.nav_vis;
        if to.snap {
            self.bank = to.bank;
            self.att_pitch = to.att_pitch;
            self.att_yaw = to.att_yaw;
            self.lift = to.lift;
            self.roll = to.roll;
            self.pitch = to.pitch;
            self.yaw = to.yaw;
            self.stroke = to.stroke;
            self.stroke_nose = to.stroke_nose;
            self.steer = to.steer;
        }
        self.nav = to.nav;
        self.beacon = to.beacon;
        self.strobe = to.strobe;
        self.landing = to.landing;
        self.taxi = to.taxi;
    }
}

/// Macierze mechanizacji lewego skrzydła dla położenia klap `f` (0–1): sloty, klapa wewnętrzna i zewnętrzna.
fn mech(f: f32) -> (Mat4, Mat4, Mat4) {
    let deg = |d: f32| d.to_radians();
    // sloty: wysuwają się do przodu i w dół (do 27°) po łuku wokół osi za krawędzią natarcia
    let slat_axis = |z: f32| wing_chord(z, 0.18) - Vec3::Y * 0.12 * (wing_te(z) - wing_le(z));
    let m = hinge(slat_axis(SLATS[0].0), slat_axis(SLATS[1].1), deg(super::a320_flaps::slat_deg(f)));
    // klapy jadą na wózkach po szynach – ruch liczy mechanizm prowadnicy
    let (fi, fo) = super::a320_flaps::mats(f);
    (m, fi, fo)
}

/// Sloty i klapa zewnętrzna (w układzie samolotu) dla położenia klap `f` – przekroje w laboratorium skrzydła.
pub(crate) fn mech_mats(f: f32) -> (Mat4, Mat4) {
    let (s, _, fo) = mech(f);
    (s, fo)
}

/// Zakresy rozpiętości slotów i klap (lewe skrzydło, m od osi).
pub(crate) fn slat_at(z: f32) -> bool {
    SLATS.iter().any(|r| inside(*r, z))
}
pub(crate) fn flap_at(z: f32) -> bool {
    inside(FLAP_IN, z) || inside(FLAP_OUT, z)
}

/* ------------------------------------------------------------------ kadłub */

/// Przekroje kadłuba (układ pomiarów): x, góra, spód, półszerokość, wysokość największej szerokości,
/// wykładnik superelipsy górnej i dolnej połowy. Środek walcowy – stały między 6,75 a 25,5 m.
const FUS: [[f32; 7]; 42] = [
    // nos do 4,25 m: obrys z boku zdjęty z dwóch bocznych zdjęć A320 (zgodne co do kilku centymetrów),
    // szerokości i krągłość przekrojów – z modelu „Airbus A320-200” (Dlourine, CC BY 4.0)
    [0.000, 3.415, 3.415, 0.000, 3.415, 2.00, 2.00],
    [0.005, 3.483, 3.347, 0.068, 3.415, 2.00, 2.00],
    [0.02, 3.550, 3.280, 0.136, 3.415, 2.00, 2.00],
    [0.05, 3.628, 3.204, 0.215, 3.416, 2.00, 2.00],
    [0.10, 3.712, 3.115, 0.306, 3.418, 2.02, 2.03],
    [0.18, 3.806, 3.012, 0.407, 3.424, 2.03, 2.06],
    [0.30, 3.912, 2.892, 0.523, 3.434, 2.05, 2.10],
    [0.45, 4.024, 2.773, 0.632, 3.446, 2.07, 2.14],
    [0.65, 4.152, 2.650, 0.752, 3.463, 2.10, 2.17],
    [0.85, 4.265, 2.553, 0.862, 3.480, 2.10, 2.18],
    [1.05, 4.366, 2.477, 0.966, 3.496, 2.10, 2.16],
    [1.25, 4.460, 2.415, 1.062, 3.512, 2.10, 2.12],
    [1.42, 4.545, 2.370, 1.137, 3.528, 2.05, 2.09],
    [1.55, 4.665, 2.337, 1.193, 3.542, 1.95, 2.07],
    [1.75, 4.870, 2.290, 1.278, 3.566, 1.82, 2.05],
    [2.00, 5.105, 2.237, 1.378, 3.602, 1.74, 2.03],
    [2.25, 5.275, 2.190, 1.474, 3.642, 1.70, 2.03],
    [2.75, 5.503, 2.108, 1.627, 3.722, 1.68, 2.06],
    [3.25, 5.655, 2.043, 1.734, 3.780, 1.68, 2.10],
    [3.75, 5.768, 1.992, 1.800, 3.828, 1.70, 2.10],
    [4.25, 5.858, 1.954, 1.850, 3.862, 1.80, 2.10],
    [4.75, 5.927, 1.926, 1.890, 3.880, 1.90, 2.10],
    [5.25, 5.975, 1.912, 1.920, 3.905, 1.90, 2.10],
    [5.75, 6.010, 1.878, 1.946, 3.925, 2.00, 2.05],
    [6.25, 6.020, 1.870, 1.954, 3.945, 1.95, 2.05],
    [6.75, 6.030, 1.870, 1.962, 3.955, 2.00, 2.00],
    [25.5, 6.034, 1.883, 1.958, 3.960, 2.00, 2.05],
    [26.5, 6.035, 1.935, 1.947, 3.990, 2.00, 2.10],
    [27.5, 6.035, 2.033, 1.923, 4.050, 2.05, 2.10],
    [28.5, 6.020, 2.193, 1.876, 4.100, 2.15, 2.05],
    [29.5, 5.985, 2.394, 1.794, 4.150, 2.15, 2.00],
    [30.5, 5.946, 2.628, 1.657, 4.220, 2.20, 2.10],
    [31.5, 5.907, 2.881, 1.482, 4.290, 2.35, 2.20],
    [32.5, 5.868, 3.154, 1.274, 4.270, 2.80, 2.00],
    [33.5, 5.829, 3.440, 1.054, 4.300, 3.20, 1.95],
    [34.5, 5.791, 3.708, 0.915, 4.420, 3.00, 1.90],
    [35.5, 5.752, 4.042, 0.775, 4.750, 2.60, 2.40],
    [36.0, 5.725, 4.186, 0.702, 4.920, 2.45, 2.35],
    [36.5, 5.669, 4.331, 0.593, 5.030, 2.35, 2.40],
    [37.05, 5.581, 4.499, 0.470, 5.040, 2.30, 2.25],
    [37.20, 5.500, 4.600, 0.400, 5.050, 2.20, 2.20],
    [37.30, 5.420, 4.680, 0.340, 5.050, 2.20, 2.20],
];

/// Owiewka skrzydła pod kadłubem (belly fairing): półszerokość i spód w funkcji x (układ pomiarów).
const BELLY_W: [(f32, f32); 15] = [(10.55, 0.0), (10.6, 1.30), (11.2, 1.62), (11.8, 1.92), (12.4, 2.12), (13.0, 2.20), (14.0, 2.14), (15.0, 2.08), (16.0, 2.02), (17.2, 1.98), (18.4, 1.96), (19.4, 1.92), (20.4, 1.72), (21.8, 1.25), (21.85, 0.0)];
const BELLY_BOT: [(f32, f32); 8] = [(10.6, 2.60), (11.2, 2.28), (11.8, 1.97), (12.4, 1.80), (13.0, 1.747), (19.2, 1.747), (20.4, 1.95), (21.8, 2.55)];
const BELLY_Y: f32 = 3.25;
const BELLY_UP: f32 = 0.85;
const BELLY_N: f32 = 3.6;

pub(crate) fn fus_row(x: f32) -> [f32; 6] {
    let i = FUS.iter().position(|r| r[0] >= x).unwrap_or(FUS.len() - 1).max(1);
    let (a, b) = (FUS[i - 1], FUS[i]);
    let k = ((x - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    if a[0] >= NOSE_END {
        return std::array::from_fn(|j| a[j + 1] + (b[j + 1] - a[j + 1]) * k);
    }
    // nos: gładka krzywa przez wszystkie przekroje (sześcienna, bez przestrzeleń), liczona w √x – przy samym
    // czubku obrys rośnie jak pierwiastek, więc w tej skali jest prawie prostą i czubek wychodzi okrągły
    let s = |r: usize| FUS[r][0].sqrt();
    let (s0, s1) = (s(i - 1), s(i));
    let (h, t) = (s1 - s0, ((x.max(0.0).sqrt() - s0) / (s1 - s0)).clamp(0.0, 1.0));
    std::array::from_fn(|j| {
        let v = |r: usize| FUS[r][j + 1];
        let sec = |r: usize| (v(r + 1) - v(r)) / (s(r + 1) - s(r));
        // nachylenie w przekroju r: średnia harmoniczna sąsiednich odcinków, zero w ekstremum
        let slope = |r: usize| {
            if r == 0 {
                return sec(0);
            }
            let (p, q) = (sec(r - 1), sec(r));
            if p * q <= 0.0 { 0.0 } else { 2.0 * p * q / (p + q) }
        };
        let (m0, m1) = (slope(i - 1) * h, slope(i) * h);
        let (t2, t3) = (t * t, t * t * t);
        v(i - 1) * (2.0 * t3 - 3.0 * t2 + 1.0) + m0 * (t3 - 2.0 * t2 + t) + v(i) * (3.0 * t2 - 2.0 * t3) + m1 * (t3 - t2)
    })
}

/// Koniec nosa: dalej przekroje kadłuba łączą się liniowo.
const NOSE_END: f32 = 6.75;

/// Potęga ze znakiem (kształt superelipsy).
fn sp(v: f32, e: f32) -> f32 {
    v.signum() * v.abs().powf(e)
}

/// Punkt obrysu samej rury kadłuba (bez owiewki skrzydła) – po nim biegną wręgi i podłużnice.
pub(crate) fn fus_shell(x: f32, t: f32) -> (f32, f32) {
    let [top, bot, hw, yw, nu, nl] = fus_row(x);
    let (s, c) = t.sin_cos();
    if c >= 0.0 {
        (yw + (top - yw) * sp(c, 2.0 / nu), hw * sp(s, 2.0 / nu))
    } else {
        (yw - (yw - bot) * sp(-c, 2.0 / nl), hw * sp(s, 2.0 / nl))
    }
}

/// Punkt obrysu kadłuba w miejscu `x` (układ pomiarów) dla kąta `t` (0 – góra, π/2 – lewy bok).
pub(crate) fn fus_point(x: f32, t: f32) -> (f32, f32) {
    let yw = fus_row(x)[3];
    let (y, z) = fus_shell(x, t);
    // owiewka: na promieniu ze środka przekroju wygrywa dalsza z powierzchni (rura albo owiewka),
    // przejście między nimi jest zaokrąglone (inaczej brzeg owiewki jest postrzępiony)
    let bw = lerp_table(&BELLY_W, x);
    let rs = (y - yw).hypot(z);
    if bw <= 0.05 || rs < 1e-4 {
        return (y, z);
    }
    let bb = lerp_table(&BELLY_BOT, x);
    let (uy, uz) = ((y - yw) / rs, z / rs);
    let g = |r: f32| {
        let (y, z) = (yw + uy * r, uz * r);
        let h = if y > BELLY_Y { BELLY_UP } else { BELLY_Y - bb };
        (z.abs() / bw).powf(BELLY_N) + ((y - BELLY_Y).abs() / h).powf(BELLY_N) - 1.0
    };
    if g(rs - BELLY_BLEND) > 0.0 {
        return (y, z);
    }
    let (mut lo, mut hi) = (rs - BELLY_BLEND, rs * 3.0);
    for _ in 0..24 {
        let m = 0.5 * (lo + hi);
        if g(m) < 0.0 {
            lo = m
        } else {
            hi = m
        }
    }
    let h = (0.5 + 0.5 * (hi - rs) / BELLY_BLEND).clamp(0.0, 1.0);
    let r = rs + (hi - rs) * h + BELLY_BLEND * h * (1.0 - h);
    (yw + uy * r, uz * r)
}

/// Szerokość zaokrąglenia między owiewką skrzydła a rurą kadłuba (m).
const BELLY_BLEND: f32 = 0.12;

/// Wyposażenie wnętrza dołożone od wierzchołka `from` mieści się pod poszyciem: punkty bliżej niż 10 cm od rury
/// kadłuba (albo poza nią), leżące wyżej niż `above`, są ściskane tak, że zostaje do niej co najmniej 3 cm, a kolejność warstw się nie zmienia.
fn tuck(mesh: &mut MeshBuilder, from: usize, above: f32) {
    const NEAR: f32 = 0.10;
    const ROOM: f32 = 0.07;
    for v in &mut mesh.verts[from..] {
        let x = v.pos[0] - DX;
        if node::of(v.part) != 0 || !(RADOME_X..36.5).contains(&x) || v.pos[1] - DY < above {
            continue;
        }
        let [top, bot, hw, yw, nu, nl] = fus_row(x);
        let (dy, z) = (v.pos[1] - DY - yw, v.pos[2]);
        let r = dy.hypot(z);
        let (h, n) = if dy >= 0.0 { (top - yw, nu) } else { (yw - bot, nl) };
        let edge = r * ((dy.abs() / h).powf(n) + (z.abs() / hw).powf(n)).powf(-1.0 / n);
        let over = r - (edge - NEAR);
        if r > 1e-3 && over > 0.0 {
            let k = (edge - NEAR + ROOM * over / (over + ROOM)) / r;
            v.pos[1] = yw + dy * k + DY;
            v.pos[2] = z * k;
        }
    }
}

fn fuselage(mesh: &mut MeshBuilder) {
    let mut xs: Vec<f32> = Vec::new();
    let mut x = 0.0f32;
    while x < 37.3 {
        xs.push(x);
        x += if x < 0.3 {
            // czubek: pierścienie równo co √x – okrągły i bez załamań
            (x.sqrt() + 0.022).powi(2) - x
        } else if x < 7.0 {
            0.05
        } else if (10.5..21.9).contains(&x) {
            0.08
        } else if (7.0..25.0).contains(&x) {
            0.5
        } else {
            0.25
        };
    }
    xs.push(37.3);
    // pierścienie na granicach odcinków wstawianych i wycinanych w module wariantów
    let forced = super::a320_variant::stations();
    let forced: Vec<f32> = forced.into_iter().chain([RADOME_X, super::a320_apu::DOOR_X.0, super::a320_apu::DOOR_X.1]).collect();
    xs.retain(|x| forced.iter().all(|f| (x - f).abs() > 0.1));
    xs.extend(forced);
    // otwory drzwi pasażerskich: pierścienie na krawędziach otworu
    let holes = super::a320_doors::skin_holes();
    let bays = super::a320_gearbay::skin_cuts();
    let edges: Vec<f32> = holes.iter().flat_map(|h| [h.0, h.1]).chain(bays.iter().flat_map(|c| [c.0, c.1])).collect();
    xs.retain(|x| edges.iter().all(|e| (x - e).abs() > if (6.0..25.0).contains(e) && holes.iter().all(|h| h.0 != *e && h.1 != *e) { 0.03 } else { 0.06 }));
    xs.extend(&edges);
    // okna pasażerów: otwory w poszyciu (ramki i szyby – `a320_window`)
    let win = super::a320_window::CUT;
    let wins = super::a320_skin::WINDOWS;
    let sides: Vec<f32> = wins.iter().flat_map(|x| [x - win.0 * 0.5, x + win.0 * 0.5]).collect();
    let fixed: Vec<f32> = super::a320_variant::stations().into_iter().chain(edges).collect();
    xs.retain(|x| fixed.contains(x) || sides.iter().all(|e| (x - e).abs() > 0.03));
    xs.extend(sides);
    xs.sort_by(f32::total_cmp);
    let seg = 144;
    let ring = |x: f32| -> Vec<Vec3> {
        (0..4 * seg)
            .map(|k| {
                let (y, z) = fus_point(x, k as f32 / (4 * seg) as f32 * TAU);
                pt(x, y, z)
            })
            .collect()
    };
    let part = Part::Fuselage.id() | F_SKIN;
    // nos przed i kadłub za odcinkiem kokpitu – zwykłe pierścienie
    let (a, b) = (NOSE_GLASS.0, NOSE_GLASS.1);
    let radome: Vec<Vec<Vec3>> = xs.iter().filter(|&&x| x <= RADOME_X).map(|&x| ring(x)).collect();
    let front: Vec<Vec<Vec3>> = xs.iter().filter(|&&x| x >= RADOME_X && x < a).copied().filter(|x| a - x > 0.02).chain([a]).map(|x| ring(x)).collect();
    // za kokpitem obwód ma dodatkowe punkty na górnej i dolnej krawędzi otworów drzwi (obie burty)
    let t_at = |x: f32, y: f32| {
        let (mut lo, mut hi) = (0.0f32, PI);
        for _ in 0..30 {
            let m = 0.5 * (lo + hi);
            if fus_point(x, m).0 > y {
                lo = m
            } else {
                hi = m
            }
        }
        0.5 * (lo + hi)
    };
    let cuts: Vec<(f32, f32, f32, f32)> = holes.iter().map(|h| (h.0, h.1, t_at(0.5 * (h.0 + h.1), h.3), t_at(0.5 * (h.0 + h.1), h.2))).collect();
    // wnęki podwozia (`a320_gearbay`): otwory zamykane drzwiami
    let mut cuts: Vec<_> = cuts.into_iter().chain(bays).collect();
    // krawędzie okien o prawie tym samym kącie dostają wspólną linię podziału
    let mut lines: Vec<f32> = Vec::new();
    let mut line = |t: f32| match lines.iter().find(|l| (*l - t).abs() < 0.003) {
        Some(&l) => l,
        None => {
            lines.push(t);
            t
        }
    };
    for x in wins {
        let y = super::a320_skin::WINDOW_Y;
        let (a, b) = (line(t_at(x, y + win.1 * 0.5)), line(t_at(x, y - win.1 * 0.5)));
        cuts.push((x - win.0 * 0.5, x + win.0 * 0.5, a, b));
    }
    let mut ts: Vec<f32> = (0..seg).map(|k| k as f32 / seg as f32 * TAU).collect();
    let extra: Vec<f32> = cuts.iter().flat_map(|c| [c.2, c.3, TAU - c.2, TAU - c.3]).collect();
    ts.retain(|t| extra.iter().all(|e| (t - e).abs() > 0.02));
    ts.extend(&extra);
    ts.sort_by(f32::total_cmp);
    ts.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    let ring_t = |x: f32| -> Vec<Vec3> {
        ts.iter()
            .map(|&t| {
                let (y, z) = fus_point(x, t);
                pt(x, y, z)
            })
            .collect()
    };
    let rx: Vec<f32> = [b].into_iter().chain(xs.iter().filter(|&&x| x > b).copied()).collect();
    let mut rest: Vec<Vec<Vec3>> = rx.iter().map(|&x| ring_t(x)).collect();
    // koniec stożka ogonowego zamknięty pierścieniem ściągniętym do środka (bez zaślepki od strony kokpitu)
    let last = rest.last().unwrap().clone();
    let c = last.iter().copied().sum::<Vec3>() / last.len() as f32;
    // zostaje otwór wylotu APU
    let c = Vec3::new(c.x, pt(0.0, fus_row(37.3)[3], 0.0).y, 0.0);
    rest.push(last.iter().map(|&q| c + (q - c).normalize_or_zero() * super::a320_apu::EXIT_R).collect());
    let n = ts.len();
    // drzwi komory APU: wycięte z poszycia i dołożone jako osobne, ruchome kawałki
    let (dx, dt) = (super::a320_apu::DOOR_X, super::a320_apu::DOOR_T);
    let in_apu_door = |x: f32, t: f32| x > dx.0 && x < dx.1 && t > dt && t < TAU - dt;
    let skip = |j: usize, i: usize| {
        if j + 1 >= rx.len() {
            return false;
        }
        let xc = 0.5 * (rx[j] + rx[j + 1]);
        let tc = 0.5 * (ts[i] + if i + 1 < n { ts[i + 1] } else { ts[0] + TAU });
        in_apu_door(xc, tc) || cuts.iter().any(|&(x0, x1, top, bot)| xc > x0 && xc < x1 && ((tc > top && tc < bot) || (tc > TAU - bot && tc < TAU - top)))
    };
    // pierwszy pierścień nosa jest punktem – bryła zamknięta z przodu bez zaślepki; owiewka radaru na zawiasie
    mesh.add(&Piece::loft(&radome, false), RADOME_PAINT, Part::Radar.id() | F_SKIN | node::bits(node::RADOME));
    mesh.add(&Piece::loft(&front, false), PAINT, part);
    mesh.add(&Piece::loft_skip(&rest, &skip), PAINT, part);
    let dxs: Vec<f32> = rx.iter().copied().filter(|&x| x > dx.0 - 1e-3 && x < dx.1 + 1e-3).collect();
    for (k, (a, b)) in [(dt, PI), (PI, TAU - dt)].into_iter().enumerate() {
        let dts: Vec<f32> = ts.iter().copied().filter(|&t| t > a - 1e-3 && t < b + 1e-3).collect();
        let pc = Piece::grid(&dxs, &dts, |x, t| { let (y, z) = fus_point(x, t); pt(x, y, z) }, None);
        mesh.add(&pc, PAINT, part | node::bits(super::a320_apu::N_DOOR + k as u32));
    }
    // odcinek kokpitu: gęsta siatka z otworami pod szybami (z kokpitu widać przez nie niebo)
    let n = 4 * seg;
    let ts: Vec<f32> = (0..=n).map(|k| k as f32 / n as f32 * TAU).collect();
    // gęsto w x tam, gdzie krawędzie szyb biegną skośnie (inaczej otwór ma schodki)
    let xg = refine(&[a, 1.40, 3.36, b], 0.006);
    let hole = |x: f32, t: f32| {
        let (y, z) = fus_point(x, t);
        let deg = z.abs().atan2(y - fus_row(x)[3]).to_degrees();
        super::a320_skin::in_cockpit_window(x, deg, 0.97) || super::a320_gearbay::in_nose_hole(x, t)
    };
    mesh.add(&Piece::grid(&xg, &ts, |x, t| { let (y, z) = fus_point(x, t); pt(x, y, z) }, Some(&hole)), PAINT, part);
    // podkładka pod złączem za kokpitem: siatki mają tam różny podział obwodu
    mesh.add(&Piece::grid(&[b - 0.03, b + 0.03], &ts, |x, t| { let (y, z) = fus_point(x, t); pt(x, y - (y - fus_row(x)[3]) * 0.002, z * 0.998) }, Some(&super::a320_gearbay::in_nose_hole)), PAINT, part);
}

/// Złącze owiewki radaru z kadłubem (gródź przednia), układ pomiarów.
pub(crate) const RADOME_X: f32 = 1.20;
/// Owiewka radaru – lakier o odrobinę innym odcieniu (inny materiał: kompozyt przepuszczający fale).
const RADOME_PAINT: Mat = Mat::new(0xe4e5e2, 0.4);

/// Odcinek kadłuba z oknami kokpitu (x od – do, układ pomiarów).
const NOSE_GLASS: (f32, f32) = (1.30, 3.40);

/* ------------------------------------------------------------------ skrzydło */

/// Profil skrzydła (pomiar na 7,5 i 10,5 m rozpiętości): grzbiet i spód względem cięciwy, w cięciwach.
const FOIL_UP: [(f32, f32); 20] = [
    (0.0, 0.0), (0.0025, 0.0072), (0.0125, 0.0150), (0.025, 0.0204), (0.05, 0.0275), (0.075, 0.0335), (0.1, 0.0375),
    (0.15, 0.0450), (0.2, 0.0500), (0.25, 0.0545), (0.3, 0.0570), (0.35, 0.0580), (0.4, 0.0590), (0.5, 0.0570),
    (0.6, 0.0535), (0.7, 0.0455), (0.8, 0.0340), (0.9, 0.0190), (0.95, 0.0095), (1.0, 0.0010),
];
const FOIL_LO: [(f32, f32); 20] = [
    (0.0, 0.0), (0.0025, -0.0072), (0.0125, -0.0138), (0.025, -0.0175), (0.05, -0.0232), (0.075, -0.0272), (0.1, -0.0305),
    (0.15, -0.0365), (0.2, -0.0415), (0.25, -0.0452), (0.3, -0.0485), (0.35, -0.0510), (0.4, -0.0518), (0.5, -0.0505),
    (0.6, -0.0425), (0.7, -0.0285), (0.8, -0.0115), (0.9, -0.0018), (0.95, -0.0006), (1.0, -0.0010),
];
const FOIL_TC: f32 = 0.1108;
/// Grubość względna wzdłuż rozpiętości (pomiar).
const WING_TC: [(f32, f32); 6] = [(1.9, 0.150), (2.6, 0.142), (3.6, 0.130), (5.0, 0.122), (6.5, 0.112), (17.0, 0.115)];
/// Wysokość krawędzi natarcia i spływu (cięciwa – razem wznios i skręcenie).
pub(crate) const WING_LE_Y: [(f32, f32); 10] = [(1.9, 3.060), (2.6, 3.117), (3.6, 3.201), (4.0, 3.233), (6.0, 3.392), (7.5, 3.498), (10.0, 3.669), (13.0, 3.875), (16.0, 4.057), (17.0, 4.139)];
pub(crate) const WING_TE_Y: [(f32, f32); 10] = [(1.9, 2.583), (2.6, 2.700), (3.6, 2.867), (4.0, 2.934), (6.0, 3.267), (7.5, 3.408), (10.0, 3.589), (13.0, 3.807), (16.0, 4.006), (17.0, 4.085)];
const WING_ROOT: f32 = 1.9;
pub(crate) const WING_TIP: f32 = 17.0;
/// Załamanie krawędzi spływu (do niego krawędź spływu jest prostopadła do kadłuba).
pub(crate) const WING_KINK: f32 = 6.335;

pub(crate) fn wing_le(z: f32) -> f32 {
    13.299 + (z - 3.0) * 0.5297
}
pub(crate) fn wing_te(z: f32) -> f32 {
    19.179 + (z - WING_KINK).max(0.0) * 0.2873
}

/// Punkt na cięciwie skrzydła (układ programu): `s` – ułamek cięciwy od krawędzi natarcia.
pub(crate) fn wing_chord(z: f32, s: f32) -> Vec3 {
    let (le, te) = (wing_le(z), wing_te(z));
    let (yl, yt) = (lerp_table(&WING_LE_Y, z), lerp_table(&WING_TE_Y, z));
    pt(le + (te - le) * s, yl + (yt - yl) * s, z)
}

/// Punkt powierzchni skrzydła: grzbiet (`upper`) albo spód.
pub(crate) fn wing_pt(z: f32, s: f32, upper: bool) -> Vec3 {
    let c = wing_te(z) - wing_le(z);
    let k = lerp_table(&WING_TC, z) / FOIL_TC;
    let t = if upper { lerp_table(&FOIL_UP, s) } else { lerp_table(&FOIL_LO, s) };
    wing_chord(z, s) + Vec3::Y * (t * k * c)
}

/// Podziały cięciwy zagęszczone przy krawędziach, przycięte do pasa [s0, s1].
fn chord_steps(s0: f32, s1: f32, n: usize) -> Vec<f32> {
    let mut v = vec![s0];
    v.extend((1..n).map(|i| 0.5 - 0.5 * (PI * i as f32 / n as f32).cos()).filter(|&s| s > s0 + 1e-3 && s < s1 - 1e-3));
    v.push(s1);
    v
}

fn span_steps(a: f32, b: f32, step: f32) -> Vec<f32> {
    let n = ((b - a) / step).ceil().max(1.0) as usize;
    (0..=n).map(|i| a + (b - a) * i as f32 / n as f32).collect()
}

/// Bryła powierzchni nośnej między przekrojami `span` i ułamkami cięciwy [s0, s1]: grzbiet, spód,
/// ścianki na cięciwie (gdy pas nie sięga krawędzi) i zaślepki na końcach – osobne kawałki dla ostrych krawędzi.
fn surf_box(span: &[f32], ss: &[f32], top: &dyn Fn(f32, f32) -> Vec3, bot: &dyn Fn(f32, f32) -> Vec3) -> Vec<Piece> {
    let (s0, s1) = (ss[0], ss[ss.len() - 1]);
    let mut out = vec![Piece::grid(span, ss, top, None), Piece::grid(span, ss, bot, None)];
    let v = [0.0, 1.0];
    for s in [s0, s1] {
        if s > 1e-3 && s < 0.999 {
            out.push(Piece::grid(span, &v, |q, v| bot(q, s).lerp(top(q, s), v), None));
        }
    }
    for q in [span[0], span[span.len() - 1]] {
        out.push(Piece::grid(ss, &v, |s, v| bot(q, s).lerp(top(q, s), v), None));
    }
    out
}

/// Sloty (krawędź natarcia), klapy, lotki i spojlery A320: zakresy rozpiętości (układ pomiarów).
pub(crate) const SLATS: [(f32, f32); 2] = [(2.6, 5.55), (6.0, 16.8)];
pub(crate) const FLAP_IN: (f32, f32) = (2.05, WING_KINK);
pub(crate) const FLAP_OUT: (f32, f32) = (WING_KINK, 12.7);
pub(crate) const AILERON: (f32, f32) = (12.7, 16.3);
pub(crate) const SPOILERS: [(f32, f32); 5] = [(2.9, 4.6), (6.5, 8.0), (8.0, 9.6), (9.6, 11.1), (11.1, 12.6)];
pub(crate) const SLAT_S: f32 = 0.13;
pub(crate) const AILERON_S: f32 = 0.78;
pub(crate) const SPOILER_S: f32 = 0.60;

/// Klapa zaczyna się głęboko pod spoilerem: nosek i tylna krawędź spoilera (ułamki cięciwy na zewnętrznym skrzydle;
/// spoiler – przy załamaniu i na końcu klapy).
/// Przy kadłubie obie linie są równoległe do krawędzi spływu – przed klapą musi się zmieścić goleń główna.
const FLAP_NOSE_S: f32 = 0.68;
const SHROUD_S: (f32, f32) = (0.798, 0.815);
const FLAP_NOSE_IN: f32 = 17.94;

/// Ułamek cięciwy dla miejsca x (układ pomiarów).
fn frac(z: f32, x: f32) -> f32 {
    (x - wing_le(z)) / (wing_te(z) - wing_le(z))
}
fn par(z: f32, s: f32) -> f32 {
    if z < WING_KINK { frac(z, wing_le(WING_KINK) + s * (wing_te(WING_KINK) - wing_le(WING_KINK))) } else { s }
}
pub(crate) fn flap_nose_s(z: f32) -> f32 {
    if z < WING_KINK { frac(z, FLAP_NOSE_IN) } else { FLAP_NOSE_S }
}
pub(crate) fn shroud_s(z: f32) -> f32 {
    let k = ((z - WING_KINK) / (FLAP_OUT.1 - WING_KINK)).clamp(0.0, 1.0);
    par(z, SHROUD_S.0 + (SHROUD_S.1 - SHROUD_S.0) * k)
}
/// Oś zawiasów spoilera.
pub(crate) fn spoiler_s(z: f32) -> f32 {
    par(z, SPOILER_S)
}
/// Nosek klapy i tylna krawędź spoilera: x w układzie samolotu.
pub(crate) fn flap_nose_x(z: f32) -> f32 {
    wing_chord(z, flap_nose_s(z)).x
}
#[cfg(test)]
pub(crate) fn flap_shroud_x(z: f32) -> f32 {
    wing_chord(z, shroud_s(z)).x
}
/// Grubość spoilera (i stałej blachy nad klapą): ku tyłowi zwęża się prawie do zera.
fn spoiler_th(z: f32, s: f32) -> f32 {
    let (a, b) = (spoiler_s(z), shroud_s(z));
    0.005 + 0.030 * ((b - s) / (b - a)).clamp(0.0, 1.0) * ((wing_te(z) - wing_le(z)) / 3.6).min(1.0)
}
#[cfg(test)]
pub(crate) fn spoiler_bottom(z: f32, x: f32) -> Vec3 {
    let s = frac(z, x - DX);
    wing_pt(z, s, true) - Vec3::Y * spoiler_th(z, s)
}
/// Powierzchnia klapy: `s` – ułamek cięciwy skrzydła od noska do 1, `v` = 1 – wierzch, −1 – spód. Wierzch przed
/// krawędzią spoilera schodzi pod niego, a nosek jest zaokrąglony.
pub(crate) fn flap_pt(z: f32, s: f32, v: f32) -> Vec3 {
    let (n, sh) = (flap_nose_s(z), shroud_s(z));
    let c = wing_te(z) - wing_le(z);
    let w = 0.17 / c;
    let body = |s: f32| {
        // przy nosku jeszcze niżej: po wychyleniu to on podchodzi pod krawędź spoilera
        let nose = 0.022 * (1.0 - crate::geom::smooth(0.0, 0.42, (s - n) * c));
        let under = (spoiler_th(z, s) + 0.022 + nose) * (1.0 - crate::geom::smooth(sh - 0.05 / c, sh + 0.05 / c, s));
        (wing_pt(z, s, false), wing_pt(z, s, true) - Vec3::Y * under)
    };
    let (lo, hi) = body(s);
    let mid = (lo + hi) * 0.5;
    let k = ((n + w - s) / w).clamp(0.0, 1.0);
    let round = (1.0 - k * k).max(0.0).sqrt();
    mid + (hi - lo) * 0.5 * v * round
}

fn inside(r: (f32, f32), z: f32) -> bool {
    z > r.0 && z < r.1
}

/// Kawałki lewego skrzydła z węzłami (prawe skrzydło to ich odbicie).
fn wing_pieces() -> Vec<(Vec<Piece>, Mat, u32)> {
    let mut bps = vec![WING_ROOT, WING_TIP, FLAP_IN.0, FLAP_IN.1, FLAP_OUT.1, AILERON.0, AILERON.1, super::a320_ctrl::BAY_AIL.0, super::a320_ctrl::BAY_AIL.1, super::a320_gearbay::LEG_Z.0, super::a320_gearbay::LEG_Z.1];
    for r in SLATS.iter().chain(SPOILERS.iter()) {
        bps.extend([r.0, r.1]);
    }
    // przerwy w dolnej blasze na prowadnice klap
    let gap = |t: (f32, f32, bool)| (t.0 - 0.15, t.0 + 0.20);
    for t in super::a320_flaps::TRACKS {
        bps.extend([gap(t).0, gap(t).1]);
    }
    bps.sort_by(f32::total_cmp);
    bps.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    let up = |z: f32, s: f32| wing_pt(z, s, true);
    let lo = |z: f32, s: f32| wing_pt(z, s, false);
    let sp_bot = |z: f32, s: f32| wing_pt(z, s, true) - Vec3::Y * spoiler_th(z, s);
    let n = 44;
    let mut out = Vec::new();
    for w in bps.windows(2) {
        let (za, zb) = (w[0], w[1]);
        let zm = 0.5 * (za + zb);
        let span = span_steps(za, zb, 0.5);
        let slat = SLATS.iter().any(|&r| inside(r, zm));
        let (s_back, dev) = if inside(AILERON, zm) {
            (AILERON_S, Some(node::AILERON))
        } else {
            (1.0, None)
        };
        if slat {
            out.push((super::a320_wing::slat(za, zb), SLAT_MAT, node::SLAT));
        }
        // keson między dźwigarami i nos za slotami rysuje `a320_wing` (lewe skrzydło da się otworzyć)
        let (box_f, box_r) = (super::a320_wing::SPAR_F, super::a320_wing::SPAR_R);
        if !slat {
            // na samym końcu skrzydła nos zastępuje przezroczysty klosz lamp (`a320_lights`)
            let from = if zm > SLATS[1].1 { super::a320_lights::TIP_CUT } else { 0.0 };
            out.push((surf_box(&span, &chord_steps(from, box_f, n), &up, &lo), WING_MAT, node::STATIC));
            // za ostatnim żebrem kesonu końcówka jest zwykłą, zamkniętą blachą
            if zm > SLATS[1].1 {
                out.push((surf_box(&span, &chord_steps(box_f, box_r, n), &up, &lo), WING_MAT, node::STATIC));
            }
        }
        if flap_at(zm) {
            let u = lin(0.0, 1.0, 12);
            // wierzch: stała blacha do zawiasów spoilera, dalej spoiler albo stała blacha nad noskiem klapy
            let front = |z: f32, u: f32| box_r + (spoiler_s(z) - box_r) * u;
            let rear = |z: f32, u: f32| spoiler_s(z) + (shroud_s(z) - spoiler_s(z)) * u;
            if zm < WING_KINK {
                out.push((vec![Piece::grid(&span, &u, |z, u| up(z, front(z, u)), None)], WING_MAT, node::STATIC));
            }
            let n = SPOILERS.iter().position(|&r| inside(r, zm)).map_or(node::STATIC, |k| node::SPOILER + k as u32);
            out.push((surf_box(&span, &u, &|z, u| up(z, rear(z, u)), &|z, u| sp_bot(z, rear(z, u))), WING_MAT, n));
            // spód kończy się przed klapą; nad golenią główną jest otwarty – zamyka go osłona na goleni (`a320_gearbay`)
            let from = if inside(super::a320_gearbay::LEG_Z, zm) { 0.74 } else { box_r };
            if !super::a320_flaps::TRACKS.iter().any(|&t| inside(gap(t), zm)) {
                let low = |z: f32, u: f32| from + (flap_nose_s(z) + 0.05 / (wing_te(z) - wing_le(z)) - from) * u;
                out.push((vec![Piece::grid(&span, &u, |z, u| lo(z, low(z, u)), None)], WING_MAT, node::STATIC));
                out.push((vec![Piece::grid(&span, &u, |z, u| lo(z, low(z, u)) + Vec3::Y * 0.01, None)], WELL_MAT, node::STATIC));
            }
            continue;
        }
        let ss = chord_steps(box_r, s_back, n);
        // nad golenią główną dolna blacha jest otwarta – zamyka ją osłona na goleni (`a320_gearbay`)
        let leg = inside(super::a320_gearbay::LEG_Z, zm);
        match SPOILERS.iter().position(|&r| inside(r, zm)).filter(|_| dev.is_some()) {
            Some(k) => {
                // wnęka pod spoilerem: dolna blacha i jej wewnętrzna strona, sama płyta na zawiasie
                if !leg {
                    out.push((vec![Piece::grid(&span, &ss, lo, None)], WING_MAT, node::STATIC));
                    out.push((vec![Piece::grid(&span, &ss, |z, s| lo(z, s) + Vec3::Y * 0.01, None)], WELL_MAT, node::STATIC));
                }
                out.push((surf_box(&span, &ss, &up, &sp_bot), WING_MAT, node::SPOILER + k as u32));
            }
            None if leg => out.push((vec![Piece::grid(&span, &ss, up, None)], WING_MAT, node::STATIC)),
            None if dev == Some(node::AILERON) => {
                // przed lotką: blachy do osi zawiasów, nad siłownikami zdejmowana osłona (`a320_ctrl`)
                let bay = inside(super::a320_ctrl::BAY_AIL, zm);
                out.push((super::a320_ctrl::shroud(&super::a320_ctrl::aileron, &span, box_r, s_back, bay), WING_MAT, node::STATIC));
            }
            None => out.push((surf_box(&span, &ss, &up, &lo), WING_MAT, node::STATIC)),
        }
        if dev == Some(node::AILERON) {
            if za == AILERON.0 {
                out.push((super::a320_ctrl::flap(&super::a320_ctrl::aileron, &span_steps(AILERON.0, AILERON.1, 0.25), s_back, &super::a320_ctrl::CUT_AIL), WING_MAT, node::AILERON));
            }
        } else if let Some(d) = dev {
            out.push((surf_box(&span, &chord_steps(s_back, 1.0, n), &up, &lo), WING_MAT, d));
        }
    }
    for (r, n) in [(FLAP_IN, node::FLAP_IN), (FLAP_OUT, node::FLAP_OUT)] {
        // podział gęstszy na zaokrąglonym nosku
        let u: Vec<f32> = (0..=46).map(|i| (i as f32 / 46.0).powi(2)).collect();
        let f = |z: f32, u: f32, v: f32| flap_pt(z, flap_nose_s(z) + (1.0 - flap_nose_s(z)) * u, v);
        let span = span_steps(r.0 + 0.012, r.1 - 0.012, 0.25);
        out.push((surf_box(&span, &u, &|z, u| f(z, u, 1.0), &|z, u| f(z, u, -1.0)), WING_MAT, n));
    }
    out.push((vec![wingtip_fence()], WING_MAT, node::FENCE));
    out
}

/// Wingtip fence A320ceo: płaski grot na końcu skrzydła, wystający nad i pod skrzydło.
fn wingtip_fence() -> Piece {
    let z = WING_TIP;
    let (le, te) = (wing_le(z), wing_te(z));
    let y0 = 0.5 * (lerp_table(&WING_LE_Y, z) + lerp_table(&WING_TE_Y, z));
    let outline = [(le + 0.14, y0 + 0.01), (te - 0.35, y0 + 0.80), (te + 0.10, y0 + 0.86), (te + 0.16, y0 + 0.70), (te + 0.12, y0 - 0.45), (te - 0.05, y0 - 0.52), (le + 0.25, y0 - 0.06)];
    let rows: Vec<Vec<Vec3>> = [z - 0.005, z + 0.055].iter().map(|&zz| outline.iter().map(|&(x, y)| pt(x, y, zz)).collect()).collect();
    Piece::loft(&rows, true)
}

/// Sharklet (A320neo, a od 2012 także nowe ceo): końcówka skrzydła wygięta łukiem w górę, 2,43 m wysokości,
/// wydłuża rozpiętość do 35,8 m. Lewa strona; profil skrzydła przechodzi w cieńszy, cięciwa maleje do 0,3 m.
pub(crate) fn sharklet() -> Vec<Piece> {
    let z0 = WING_TIP;
    let (le0, te0) = (wing_le(z0), wing_te(z0));
    let c0 = te0 - le0;
    let (r, end, h) = (0.5f32, 80f32.to_radians(), 2.43f32);
    let arc = r * end;
    let straight = (h - r * (1.0 - end.cos())) / end.sin();
    let total = arc + straight;
    // przesunięcie (z, y) od końca skrzydła i kąt pochylenia płetwy dla ułamka długości `u`
    let path = |u: f32| -> (f32, f32, f32) {
        let l = u * total;
        if l < arc {
            let a = l / r;
            (r * a.sin(), r * (1.0 - a.cos()), a)
        } else {
            let d = l - arc;
            (r * end.sin() + d * end.cos(), r * (1.0 - end.cos()) + d * end.sin(), end)
        }
    };
    let chord = move |u: f32| 0.30 + (c0 - 0.30) * (1.0 - u).powf(1.6);
    let surf = move |u: f32, s: f32, upper: bool| -> Vec3 {
        let (dz, dy, a) = path(u);
        let base = wing_chord(z0, s);
        let c = chord(u);
        let x = le0 + 1.40 * u.powf(0.9) + c * s;
        let n = Vec3::new(0.0, a.cos(), -a.sin());
        let tc = 0.115 + (0.08 - 0.115) * u;
        let t = if upper { lerp_table(&FOIL_UP, s) } else { lerp_table(&FOIL_LO, s) } * tc / FOIL_TC * c;
        Vec3::new(x + DX, base.y + dy, z0 + dz) + n * t
    };
    let us: Vec<f32> = (0..=28).map(|i| (i as f32 / 28.0).powf(1.15)).collect();
    let ss = chord_steps(0.0, 1.0, 24);
    let v = [0.0, 1.0];
    vec![
        Piece::grid(&us, &ss, |u, s| surf(u, s, true), None),
        Piece::grid(&us, &ss, |u, s| surf(u, s, false), None),
        Piece::grid(&ss, &v, |s, v| surf(1.0, s, false).lerp(surf(1.0, s, true), v), None),
    ]
}

/* ------------------------------------------------------------------ usterzenie */

/// Grubość symetrycznego profilu NACA 00xx (połowa, w cięciwach) dla grubości względnej `t`.
fn naca(s: f32, t: f32) -> f32 {
    5.0 * t * (0.2969 * s.max(0.0).sqrt() - 0.1260 * s - 0.3516 * s * s + 0.2843 * s.powi(3) - 0.1036 * s.powi(4))
}

const FIN_ROOT: f32 = 5.6;
const FIN_TOP: f32 = 11.944;
const FIN_LE: [(f32, f32); 5] = [(5.6, 28.40), (6.0, 29.11), (6.3, 29.95), (7.0, 31.09), (11.944, 35.20)];
const FIN_TC: [(f32, f32); 5] = [(5.6, 0.080), (6.0, 0.087), (7.0, 0.096), (11.0, 0.116), (11.944, 0.113)];
pub(crate) const RUDDER: (f32, f32) = (6.2, 11.7);
pub(crate) const RUDDER_S: f32 = 0.68;

fn fin_te(y: f32) -> f32 {
    35.703 + (y - 6.0) * 0.2444
}
pub(crate) fn fin_pt(y: f32, s: f32, side: f32) -> Vec3 {
    let le = lerp_table(&FIN_LE, y);
    let c = fin_te(y) - le;
    pt(le + s * c, y, side * naca(s, lerp_table(&FIN_TC, y)) * c)
}

const HTP_ROOT: f32 = 0.3;
/// Statecznik poziomy przy samym poszyciu stożka (dalej do środka nie wchodzi do komory APU).
const HTP_BAY: f32 = 0.74;
const HTP_TIP: f32 = 6.21;
pub(crate) const ELEVATOR: (f32, f32) = (0.75, 6.0);
pub(crate) const ELEVATOR_S: f32 = 0.70;
/// Oś przestawiania statecznika poziomego (układ pomiarów).
const THS_PIVOT: (f32, f32) = (35.3, 4.85);

pub(crate) fn htp_pt(z: f32, s: f32, side: f32) -> Vec3 {
    let le = 33.021 + (z - 2.0) * 0.6305;
    let c = 36.028 + (z - 2.0) * 0.2229 - le;
    let y = 4.90 + (z - 2.0) * 0.089;
    pt(le + s * c, y + side * naca(s, 0.10) * c, z)
}

fn tail_pieces(mesh: &mut MeshBuilder) {
    let n = 36;
    let part = Part::Tail.id();
    // statecznik pionowy i ster kierunku (symetryczne – boki to dwie strony profilu)
    let fl = |y: f32, s: f32| fin_pt(y, s, 1.0);
    let fr = |y: f32, s: f32| fin_pt(y, s, -1.0);
    for (ya, yb) in [(FIN_ROOT, RUDDER.0), (RUDDER.0, RUDDER.1), (RUDDER.1, FIN_TOP)] {
        let span = span_steps(ya, yb, 0.5);
        if ya == RUDDER.0 {
            use super::a320_ctrl::{fin, flap, shroud, BAY_FIN, BAY_S};
            mesh.add_all(&surf_box(&span, &chord_steps(0.0, BAY_S, n), &|y, s| fin(y, s, 1.0), &|y, s| fin(y, s, -1.0)), PAINT, part);
            for (a, b, open) in [(RUDDER.0, BAY_FIN.0, false), (BAY_FIN.0, BAY_FIN.1, true), (BAY_FIN.1, RUDDER.1, false)] {
                mesh.add_all(&shroud(&fin, &span_steps(a, b, 0.25), BAY_S, RUDDER_S, open), PAINT, part);
            }
            mesh.add_all(&flap(&fin, &span_steps(ya, yb, 0.25), RUDDER_S, &super::a320_ctrl::CUT_FIN), PAINT, part | node::bits(node::RUDDER));
        } else {
            mesh.add_all(&surf_box(&span, &chord_steps(0.0, 1.0, n), &fl, &fr), PAINT, part);
        }
    }
    // statecznik poziomy i stery wysokości
    let hu = |z: f32, s: f32| htp_pt(z, s, 1.0);
    let hd = |z: f32, s: f32| htp_pt(z, s, -1.0);
    for (za, zb) in [(HTP_ROOT, HTP_BAY), (HTP_BAY, ELEVATOR.0), (ELEVATOR.0, ELEVATOR.1), (ELEVATOR.1, HTP_TIP)] {
        let span = span_steps(za, zb, 0.5);
        if za == HTP_ROOT {
            // środek statecznika kończy się przed ścianą ogniową – za nią jest komora APU
            let end = pt(super::a320_apu::FW_X - 0.03, 0.0, 0.0).x;
            for mut p in surf_box(&span, &chord_steps(0.0, 1.0, n), &hu, &hd) {
                p.idx = p.idx.chunks(3).filter(|t| t.iter().all(|&i| p.pos[i as usize].x < end)).flatten().copied().collect();
                mesh.add(&p, PAINT, part | node::bits(node::THS));
                mesh.add(&p.mirrored_z(), PAINT, part | node::bits(node::THS));
            }
            continue;
        }
        let mut add = |ps: Vec<Piece>, l: u32, r: u32| {
            for p in &ps {
                mesh.add(p, PAINT, part | node::bits(l));
                mesh.add(&p.mirrored_z(), PAINT, part | node::bits(r));
            }
        };
        if za == ELEVATOR.0 {
            use super::a320_ctrl::{flap, htp, shroud, BAY_HTP, BAY_S};
            add(surf_box(&span, &chord_steps(0.0, BAY_S, n), &hu, &hd), node::THS, node::THS);
            for (a, b, open) in [(ELEVATOR.0, BAY_HTP.0, false), (BAY_HTP.0, BAY_HTP.1, true), (BAY_HTP.1, ELEVATOR.1, false)] {
                add(shroud(&htp, &span_steps(a, b, 0.25), BAY_S, ELEVATOR_S, open), node::THS, node::THS);
            }
            add(flap(&htp, &span_steps(za, zb, 0.25), ELEVATOR_S, &super::a320_ctrl::CUT_HTP), node::ELEVATOR, node::ELEVATOR + 1);
            // osłona wnęki prawego statecznika jest zawsze na miejscu (lewa – zdejmowana)
            let lid = Piece::grid(&span_steps(BAY_HTP.0, BAY_HTP.1, 0.25), &chord_steps(BAY_S, ELEVATOR_S, n), hu, None);
            mesh.add(&lid.mirrored_z(), PAINT, part | node::bits(node::THS));
        } else {
            add(surf_box(&span, &chord_steps(0.0, 1.0, n), &hu, &hd), node::THS, node::THS);
        }
    }
}

/* ------------------------------------------------------------------ gondole i podwozie */

/// Oś silnika (układ pomiarów): wlot gondoli, wysokość i odległość od osi samolotu.
const ENG_X: f32 = 11.45;
const ENG_Y: f32 = 1.92;
const ENG_Z: f32 = 5.77;

/// Środek wlotu lewego silnika (na osi) w układzie samolotu.
pub fn engine_inlet() -> Vec3 {
    pt(ENG_X, ENG_Y, ENG_Z)
}

/* ------------------------------------------------------------------ model */

pub(crate) const PAINT: Mat = Mat::new(0xf2f3f5, 0.55);
const WING_MAT: Mat = Mat::new(0xd9dce0, 0.45);
/// Górna i dolna blacha kesonu – szary lakier, ciemniejszy niż klapy.
pub(crate) const BOX_MAT: Mat = Mat::new(0xb9bfc6, 0.45);
const WELL_MAT: Mat = Mat::new(0x9fa783, 0.25);
const SLAT_MAT: Mat = Mat::metal(0xbfc3c8, 0.55);

/// Źródło światła sceny: reflektor (stożek o kącie `cone` w stopniach) albo lampa punktowa (`cone` = 0).
/// Świeci, gdy jego węzeł jest widoczny (zgaszone światła mają węzeł o zerowej skali).
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub pos: Vec3,
    pub dir: Vec3,
    pub rgb: [f32; 3],
    /// Natężenie: oświetlenie w odległości 1 m (w jednostkach słońca w południe).
    pub power: f32,
    pub cone: f32,
    pub range: f32,
    pub node: u32,
}

/// Lampa widoczna z zewnątrz (poświata rysowana nad obrazem), w układzie swojego węzła.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub pos: Vec3,
    pub rgb: [u8; 3],
    pub node: u32,
    /// Środek kierunków, z których lampę widać, i połowa ich kąta (°).
    pub dir: Vec3,
    pub half: f32,
    /// Wielkość poświaty (1 – światło pozycyjne).
    pub size: f32,
}

/// Gotowy model: siatka i dane do animacji węzłów.
pub struct Plane {
    pub mesh: MeshBuilder,
    pub lamps: Vec<Lamp>,
    /// Źródła światła oświetlające scenę, w układzie swojego węzła.
    pub lights: Vec<Light>,
}

/// Obrót o kąt `angle` wokół osi przechodzącej przez punkty `a` i `b`.
pub(crate) fn hinge(a: Vec3, b: Vec3, angle: f32) -> Mat4 {
    Mat4::from_translation(a) * Mat4::from_axis_angle((b - a).normalize(), angle) * Mat4::from_translation(-a)
}

impl Plane {
    pub fn build() -> Self {
        let mut mesh = MeshBuilder::default();
        fuselage(&mut mesh);
        let part = Part::Wing.id();
        for (ps, mat, n) in wing_pieces() {
            let r = if n == node::STATIC { n } else if (node::SPOILER..node::SPOILER + 5).contains(&n) { n + 5 } else { n + 1 };
            for p in &ps {
                mesh.add(p, mat, part | node::bits(n));
                mesh.add(&p.mirrored_z(), mat, part | node::bits(r));
            }
        }
        super::a320_wing::shell(&mut mesh, BOX_MAT);
        super::a320_wing::add(&mut mesh);
        super::a320_flaps::add(&mut mesh);
        tail_pieces(&mut mesh);
        super::a320_ctrl::add(&mut mesh);
        super::cfm56::add(&mut mesh, engine_inlet());
        super::a320_outer::add(&mut mesh);
        super::a320_gear::add(&mut mesh);
        super::a320_skin::add(&mut mesh);
        super::a320_doors::add(&mut mesh);
        super::a320_apu::add(&mut mesh);
        super::a320_apu::firewall(&mut mesh);
        let air = mesh.verts.len();
        super::a320_air::add(&mut mesh);
        // bez pakietów klimatyzacji: leżą pod rurą kadłuba, w owiewce skrzydła
        tuck(&mut mesh, air, 3.7);
        super::a320_hold::add(&mut mesh);
        super::a320_rec::add(&mut mesh);
        super::a320_elec::add(&mut mesh);
        let inner = mesh.verts.len();
        super::a320_cabin::add(&mut mesh);
        super::a320_cockpit::add(&mut mesh);
        tuck(&mut mesh, inner, 0.0);
        super::a320_structure::add(&mut mesh);
        super::a320_radar::build(&mut mesh);
        let (mut lamps, mut lights) = (Vec::new(), Vec::new());
        super::a320_lights::add(&mut mesh, &mut lamps, &mut lights);
        lights.extend(super::a320_apu::lamps());
        lights.extend(super::a320_gearbay::lamps());
        lights.extend(super::a320_ctrl::lamps());
        Self { mesh, lamps, lights }
    }

    /// Położenie węzłów w bieżącym stanie: cały samolot i ruchome powierzchnie sterowe.
    pub fn pose(&self, st: &PlaneState, _time: f32) -> [Mat4; node::COUNT] {
        let cg = st.pivot;
        let world = Mat4::from_translation(cg + Vec3::Y * st.lift) * Mat4::from_rotation_y(st.att_yaw) * Mat4::from_rotation_z(-st.att_pitch) * Mat4::from_rotation_x(-st.bank) * Mat4::from_translation(-cg);
        let mut out = [world; node::COUNT];
        let mirror = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
        // para węzłów: lewa strona z macierzą `l`, prawa – odbicie macierzy `r` liczonej dla lewej strony
        let pair = |out: &mut [Mat4; node::COUNT], n: u32, l: Mat4, r: Mat4| {
            out[n as usize] = world * l;
            out[n as usize + 1] = world * mirror * r * mirror;
        };
        let deg = |d: f32| d.to_radians();
        let (m, fi, fo) = mech(st.flaps);
        pair(&mut out, node::SLAT, m, m);
        pair(&mut out, node::FLAP_IN, fi, fi);
        pair(&mut out, node::FLAP_OUT, fo, fo);
        super::a320_flaps::pose(&mut out, world, st);
        // lotki: przechylenie w prawo – lewa w dół, prawa w górę
        let mid = |z: f32| super::a320_ctrl::aileron(z, AILERON_S, 0.0);
        let (a, b) = (mid(AILERON.0), mid(AILERON.1));
        pair(&mut out, node::AILERON, hinge(a, b, -deg(25.0) * st.roll), hinge(a, b, deg(25.0) * st.roll));
        // spojlery: hamulce aerodynamiczne (50°) i pomoc lotkom (spojlery 2–5 na skrzydle opuszczanym)
        for (k, &(za, zb)) in SPOILERS.iter().enumerate() {
            let (a, b) = (wing_pt(za, spoiler_s(za), true), wing_pt(zb, spoiler_s(zb), true));
            let assist = |side: f32| if k > 0 { (side * st.roll).max(0.0) * deg(35.0) } else { 0.0 };
            let base = st.spoilers.clamp(0.0, 1.0) * deg(50.0);
            let n = node::SPOILER + k as u32;
            out[n as usize] = world * hinge(a, b, (base + assist(-1.0)).min(deg(50.0)));
            out[n as usize + 5] = world * mirror * hinge(a, b, (base + assist(1.0)).min(deg(50.0))) * mirror;
        }
        super::a320_wing::pose(&mut out, world, st);
        // statecznik poziomy przestawiany trymerem, stery wysokości na nim
        let p = pt(THS_PIVOT.0, THS_PIVOT.1, 0.0);
        let ths = hinge(p, p + Vec3::Z, st.trim);
        out[node::THS as usize] = world * ths;
        let (a, b) = (htp_pt(ELEVATOR.0, ELEVATOR_S, 0.0), htp_pt(ELEVATOR.1, ELEVATOR_S, 0.0));
        let e = ths * hinge(a, b, deg(25.0) * st.pitch);
        pair(&mut out, node::ELEVATOR, e, e);
        // ster kierunku
        let (a, b) = (super::a320_ctrl::fin(RUDDER.0, RUDDER_S, 0.0), super::a320_ctrl::fin(RUDDER.1, RUDDER_S, 0.0));
        out[node::RUDDER as usize] = world * hinge(a, b, -deg(25.0) * st.yaw);
        super::a320_ctrl::pose(&mut out, world, st);
        super::cfm56::pose(&mut out, world, st, engine_inlet());
        super::a320_gear::pose(&mut out, world, st);
        super::a320_skin::pose(&mut out, world, st);
        super::a320_doors::pose(&mut out, world, st);
        let [rot, _, valve] = st.apu_lab.unwrap_or([0.0, 0.0, if st.apu > 0.5 { 1.0 } else { 0.0 }]);
        super::a320_apu::pose(&mut out, world, rot, valve, st.apu_doors);
        out[super::a320_apu::N_LAMP as usize] = if st.apu_lamp || st.apu_doors > 0.4 { world } else { Mat4::ZERO };
        super::a320_air::pose(&mut out, world, st);
        super::a320_cabfit::pose(&mut out, world, st);
        super::a320_window::pose(&mut out, world, st);
        super::a320_hold::pose(&mut out, world, st);
        super::a320_rec::pose(&mut out, world, st);
        super::a320_elec::pose(&mut out, world, st);
        super::a320_cockpit::pose(&mut out, world, st);
        super::a320_radar::pose(&mut out, world, st, _time);
        super::a320_lights::pose(&mut out, world, st, _time);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    fn bounds(p: &Plane) -> (Vec3, Vec3) {
        // bez holownika (stoi przed nosem tylko w cyklu lotu)
        // i bez sprzętu do załadunku (podnośniki i wózki stoją obok samolotu tylko w laboratorium)
        // i bez stołu z rejestratorem (laboratoria rejestratorów)
        let gse = super::super::a320_hold::N_CANS..super::super::a320_hold::N_ARM + 4;
        let bench = super::super::a320_rec::N_TABLE..=super::super::a320_rec::N_TEST;
        // i bez wózka GPU, kabla i wysuniętej RAT (laboratoria elektryki)
        let elec = super::super::a320_elec::N_GPU..=super::super::a320_elec::N_RAT_DOOR;
        p.mesh.verts.iter().filter(|v| node::of(v.part) as u32 != super::super::a320_gear::N_TUG && !gse.contains(&(node::of(v.part) as u32)) && !bench.contains(&(node::of(v.part) as u32)) && !elec.contains(&(node::of(v.part) as u32))).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), v| {
            let q = Vec3::from(v.pos);
            (lo.min(q), hi.max(q))
        })
    }

    /// Wyposażenie wnętrza i szkielet nie wystają przez poszycie (gotowy samolot, środki trójkątów).
    #[test]
    fn nothing_inside_pokes_through_the_skin() {
        let m = Plane::build().mesh;
        let inner = [Part::Fuselage.id(), Part::Cabin.id(), Part::Cockpit.id()];
        let mut seen = std::collections::BTreeMap::new();
        for t in m.idx.chunks(3) {
            let v = &m.verts[t[0] as usize];
            if node::of(v.part) != 0 || v.part & F_SKIN != 0 || !inner.contains(&(v.part & 0xff)) {
                continue;
            }
            let c = t.iter().map(|&i| Vec3::from(m.verts[i as usize].pos)).sum::<Vec3>() / 3.0;
            let (x, y, z) = (c.x - DX, c.y - DY, c.z);
            // bez owiewki pod skrzydłem (pakiety klimatyzacji leżą poza rurą) i przewodów przy silnikach
            if !(1.4..36.0).contains(&x) || z.abs() > 2.6 || ((10.5..21.9).contains(&x) && y < 3.7) {
                continue;
            }
            let [top, bot, hw, yw, nu, nl] = fus_row(x);
            let (h, n) = if y >= yw { (top - yw, nu) } else { (yw - bot, nl) };
            let r = (y - yw).hypot(z);
            let out = r - r * (((y - yw).abs() / h).powf(n) + (z.abs() / hw).powf(n)).powf(-1.0 / n);
            // łaty okien i drzwi leżą do 1,6 cm nad poszyciem; antena ELT i gniazdo zasilania z lotniska są na zewnątrz
            if out > 0.02 && (x - 28.6).abs() > 0.2 && y > 2.1 {
                let e = seen.entry((v.part & 0xff, v.col)).or_insert((0, 0.0f32, c));
                e.0 += 1;
                e.1 = e.1.max(out);
            }
        }
        let bad: String = seen.iter().map(|((p, col), (n, o, c))| format!("część {p} kolor {col:02x?}: {n} trójkątów, do {:.0} mm, np. x {:.2} y {:.2} z {:.2}\n", o * 1000.0, c.x - DX, c.y - DY, c.z)).collect();
        assert!(bad.is_empty(), "poza poszyciem:\n{bad}");
    }

    #[test]
    fn main_dimensions_match_airbus_data() {
        let p = Plane::build();
        let (lo, hi) = bounds(&p);
        // długość całkowita 37,57 m (z końcówką statecznika poziomego), rozpiętość 34,10 m, wysokość 11,76 m
        assert!(((hi.x - lo.x) - 37.57).abs() < 0.35, "długość {}", hi.x - lo.x);
        assert!(((hi.z - lo.z) - 34.10).abs() < 0.15, "rozpiętość {}", hi.z - lo.z);
        assert!(((hi.y - GROUND) - 11.76).abs() < 0.1, "wysokość {}", hi.y - GROUND);
        assert!((lo.y - GROUND).abs() < 0.01, "koła na ziemi {}", lo.y - GROUND);
    }

    #[test]
    fn fuselage_section_is_airbus_size() {
        // przekrój walcowej części: 3,95 m szerokości, 4,14 m wysokości
        let [top, bot, hw, ..] = fus_row(15.0);
        assert!((2.0 * hw - 3.95).abs() < 0.05);
        assert!((top - bot - 4.16).abs() < 0.05);
    }

    #[test]
    fn surfaces_rest_at_neutral() {
        let p = Plane::build();
        let st = PlaneState::default();
        let m = p.pose(&st, 0.0);
        for n in [node::SLAT, node::FLAP_IN, node::FLAP_OUT, node::AILERON, node::ELEVATOR, node::RUDDER, node::THS, node::SPOILER] {
            assert!(m[n as usize].abs_diff_eq(Mat4::IDENTITY, 1e-5), "węzeł {n}");
        }
        let full = PlaneState { flaps: 1.0, ..st };
        let m = p.pose(&full, 0.0);
        // klapa wysunięta jedzie do tyłu i w dół
        let te = wing_pt(9.0, 1.0, true);
        let moved = m[node::FLAP_OUT as usize].transform_point3(te);
        assert!(moved.x > te.x + 0.2 && moved.y < te.y - 0.5, "{te} → {moved}");
        // prawa klapa to lustrzane odbicie lewej
        let r = m[node::FLAP_OUT as usize + 1].transform_point3(te * Vec3::new(1.0, 1.0, -1.0));
        assert!((r - moved * Vec3::new(1.0, 1.0, -1.0)).length() < 1e-4);
    }

    #[test]
    fn belly_fairing_widens_lower_fuselage() {
        let (_, z_side) = fus_point(14.0, FRAC_PI_2 + 0.5);
        let (_, z_plain) = fus_point(9.0, FRAC_PI_2 + 0.5);
        assert!(z_side > z_plain + 0.1);
    }
}
