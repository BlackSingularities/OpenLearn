//! Airbus A350-1000 budowany z równań: kadłub z przekrojów superelipsy, skrzydło z profilu nadkrytycznego
//! na stacjach rozpiętości, usterzenie, gondole z tablic obrysu, podwozie i światła. Powierzchnie ruchome
//! (sloty, klapy, spojlery, lotki, stery, wentylatory, podwozie) są osobnymi węzłami z zawiasami –
//! ich położenie liczy `Plane::pose` z bieżącego stanu samolotu.
//!
//! Układ: x – od nosa do ogona (nos ok. −36,9 m), y – w górę, z – w lewo (lewe skrzydło +z), metry.

use glam::{Mat4, Quat, Vec2, Vec3};

use crate::geom::{ear_clip, lin, refine, smooth, Mat, MeshBuilder, Piece, F_SKIN};

pub(crate) mod aircon;
mod fus;
pub(crate) mod stencil;
mod tail;
mod truck;
mod wing;
/// Punkt pod podnośnik pod lewym skrzydłem (r, s).
pub const WING_JACK: (f32, f32) = wing::JACK;

pub const GROUND: f32 = -6.13;
/// Wstawki kadłuba wersji -1000 względem -900 (przed i za skrzydłem): kadłub 72,25 m, nos 4,63 m przed
/// goleniami przednimi (dokumentacja lotniskowa Airbusa).
pub const PF: f32 = 2.55;
pub const PA: f32 = 2.9;
/// Przesunięcie elementów przy nosie (+ do tyłu) i przy ogonie względem pierwszej wersji modelu, w której
/// wstawki miały 3,5 i 3,49 m – położenia rysowane od tamtej geometrii dodają je do swoich współrzędnych.
pub const FWD: f32 = 3.5 - PF;
pub const AFT: f32 = PA - 3.49;
/// Oś kadłuba leży 0,67 m poniżej osi układu (prześwity wg dokumentacji lotniskowej Airbusa).
pub const FUS_DY: f32 = -0.67;
pub const NOSE_X: f32 = -33.4 - PF;
pub const TAIL_X: f32 = 33.4 + PA;
const RADOME_X: f32 = -35.5 + FWD;
const FUS_N: f32 = 2.2;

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
}

impl Part {
    pub const ALL: [Part; 10] = [Part::Fuselage, Part::Wing, Part::Engine, Part::Tail, Part::Gear, Part::Apu, Part::Cockpit, Part::Radar, Part::Lights, Part::Doors];

    pub fn from_id(id: u32) -> Option<Part> {
        Self::ALL.into_iter().find(|p| *p as u32 == id)
    }
    pub fn id(self) -> u32 {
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
            Part::Radar => "owiewka radaru",
            Part::Lights => "światła",
            Part::Doors => "drzwi",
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
        }
    }
    pub fn from_key(k: &str) -> Option<Part> {
        Self::ALL.into_iter().find(|p| p.key() == k)
    }
}

/* ------------------------------------------------------------------ węzły */

/// Węzły (osobne macierze w shaderze). 0 – część nieruchoma.
pub mod node {
    pub const STATIC: u32 = 0;
    /// Lotki wewnętrzne (opadają razem z klapami) i zewnętrzne.
    pub const AIL: [u32; 2] = [1, 2];
    pub const AIL_OUT: [u32; 2] = [128, 129];
    pub const FLAP_IN: [u32; 2] = [3, 4];
    pub const FLAP_OUT: [u32; 2] = [5, 6];
    pub const SLAT: [u32; 2] = [7, 8];
    /// Spojlery 1–7 (od kadłuba): 1–2 nad klapą wewnętrzną, 3–7 nad zewnętrzną; lewe i prawe skrzydło.
    pub const SPOIL: [[u32; 7]; 2] = [[9, 11, 118, 119, 120, 121, 122], [10, 12, 123, 124, 125, 126, 127]];
    pub const ELEV: [u32; 2] = [13, 14];
    pub const RUDDER: u32 = 15;
    /// Wózek zasilania z płyty (GPU) i turbina awaryjna RAT (dawniej wentylatory uproszczonych silników).
    pub const GPU: u32 = 16;
    pub const RAT: u32 = 17;
    pub const MAIN_GEAR: [u32; 2] = [18, 19];
    pub const NOSE_GEAR: u32 = 20;
    pub const NAV: [u32; 3] = [21, 22, 23];
    pub const BEACON: u32 = 24;
    pub const STROBE: u32 = 25;
    pub const LANDING: u32 = 26;
    pub const TAXI: u32 = 27;
    /// Drzwi 1 lewe (ruchome).
    pub const DOOR: u32 = 28;
    /// Cysterna paliwowa (zakładka tankowania).
    pub const TRUCK: u32 = 29;
    /// Owiewka radaru (podnoszona na zawiasie u góry) i antena radaru (przemiatanie i pochylenie).
    pub const RADOME: u32 = 30;
    pub const ANTENNA: u32 = 31;
    /// Czarne skrzynki na stole przy ogonie: stół, korpus rejestratora, pokrywa, warstwy modułu pamięci
    /// (pancerz, izolacja, parafina, płytka), nadajnik podwodny i moduł pamięci na stanowisku prób.
    pub const TABLE: u32 = 32;
    pub const REC_BODY: u32 = 33;
    pub const REC_LID: u32 = 34;
    pub const REC_SHELL: u32 = 35;
    pub const REC_INS: u32 = 36;
    pub const REC_WAX: u32 = 37;
    pub const REC_BOARD: u32 = 38;
    pub const REC_ULB: u32 = 39;
    pub const REC_TEST: u32 = 40;
    /// Kokpit: sidesticki, dźwignie ciągu, klap i hamulców aerodynamicznych.
    pub const CK_STICK: [u32; 2] = [41, 42];
    pub const CK_THR: [u32; 2] = [43, 44];
    pub const CK_FLAP: u32 = 45;
    pub const CK_SPD: u32 = 46;
    /// Maski tlenowe nad fotelami (dekompresja).
    pub const MASKS: u32 = 47;
    /// Tłoczyska amortyzatorów z wózkami i kołami (główne lewe, prawe, przednie – ze skrętem).
    pub const MAIN_LOW: [u32; 2] = [48, 49];
    pub const NOSE_LOW: u32 = 50;
    /// APU: wirnik, klapa wlotu, przepustnica zaworu upustowego.
    pub const APU_ROT: u32 = 51;
    pub const APU_FLAP: u32 = 52;
    pub const APU_VALVE: u32 = 53;
    /// Drzwi pasażerskie (1L–4L, 1R–4R) – 1L to dawny węzeł DOOR – i zjeżdżalnie awaryjne przy nich.
    pub const PAX_DOOR: [u32; 8] = [28, 54, 55, 56, 57, 58, 59, 60];
    pub const SLIDE: [u32; 8] = [61, 62, 63, 64, 65, 66, 67, 68];
    /// Wąż cysterny i przewód uziemiający (widoczne po podłączeniu).
    pub const HOSE: u32 = 69;
    /// Podwozie (model/gear.rs): ramiona zastrzałów i nożyc, cylinder i tłoczysko siłownika chowania, wózki,
    /// tylne osie skrętne, drzwi wnęk głównych i przednich oraz ciemne wnęki (w czasie ruchu i przy wypuszczonej
    /// goleni przedniej).
    pub const STAY_UP: [u32; 2] = [70, 71];
    pub const STAY_LO: [u32; 2] = [72, 73];
    pub const TORQUE_UP: [u32; 2] = [74, 75];
    pub const TORQUE_LO: [u32; 2] = [76, 77];
    pub const RET_BODY: [u32; 2] = [78, 79];
    pub const RET_ROD: [u32; 2] = [80, 81];
    pub const BOGIE: [u32; 2] = [82, 83];
    pub const REAR_AXLE: [u32; 2] = [84, 85];
    pub const MAIN_DOOR: [u32; 2] = [86, 87];
    pub const NOSE_DOOR: [u32; 4] = [88, 89, 90, 91];
    pub const BAY: u32 = 92;
    pub const BAY_NOSE: u32 = 93;
    /// Nosek opuszczany przy kadłubie (osobno od slotów: opada bez szczeliny).
    pub const DROOP: [u32; 2] = [94, 95];
    /// Zdejmowany panel górnego poszycia lewego skrzydła (pod nim keson).
    pub const WING_PANEL: u32 = 96;
    /// Przestawiany statecznik poziomy (trym) – stery wysokości obracają się razem z nim.
    pub const HTP: u32 = 97;
    /// Oś obrotu i śruba trymera statecznika, siłowniki sterów (widoczne przy otwartym usterzeniu).
    pub const TAIL_MECH: u32 = 98;
    pub const RUDDER_ACT: u32 = 99;
    pub const ELEV_ACT: u32 = 100;
    /// Świecące legendy przycisków panelu górnego – osiem grup zapalanych w scenariuszu uruchamiania kokpitu.
    pub const CK_LIGHT: [u32; 8] = [101, 102, 103, 104, 105, 106, 107, 108];
    /// Dźwignie przełączników NAV · BEACON i SEAT BELTS w położeniu OFF – widoczne, dopóki ich grupa (5, 6) nie jest zapalona.
    pub const CK_UNLIT: [u32; 2] = [109, 110];
    /// Koła toczące się po ziemi: wózek lewy (osie przednia, środkowa, tylna), wózek prawy, para kół przednich.
    pub const WHEEL: [u32; 7] = [111, 112, 113, 114, 115, 116, 117];
    /// Elementy sterujące kokpitu używane w scenach (model/ck_ctl.rs): po dwa węzły – bryła i świecąca legenda.
    pub const CK_CTL0: u32 = 130;
    /// Podwozie główne według rysunków Airbusa: tylny zastrzał boczny (górne i dolne ramię), goleń lewa i prawa.
    pub const STAY2_UP: [u32; 2] = [256, 257];
    pub const STAY2_LO: [u32; 2] = [258, 259];
    /// Zastrzały blokujące obu zastrzałów bocznych: [goleń][przedni – ramię od goleni, ramię do zastrzału; tylny – tak samo].
    pub const LOCK: [[u32; 4]; 2] = [[260, 261, 262, 263], [264, 265, 266, 267]];
    /// Podwozie przednie: górny i dolny drążek zastrzału, ramiona zastrzału blokującego, siłownik chowania (cylinder, tłoczysko).
    pub const N_DRAG: [u32; 2] = [268, 269];
    pub const N_LOCK: [u32; 2] = [270, 271];
    pub const N_RET: [u32; 2] = [272, 273];
    /// Siłowniki przednich drzwi wnęki przedniej: [lewe, prawe][cylinder, tłoczysko].
    pub const N_DOOR_ACT: [[u32; 2]; 2] = [[274, 275], [276, 277]];
    /// Siłowniki drzwi wnęk podwozia głównego na belce kilowej: [lewe, prawe][cylinder, tłoczysko].
    pub const MAIN_DOOR_ACT: [[u32; 2]; 2] = [[286, 287], [288, 289]];
    /// Zabezpieczenia naziemne podwozia (bolce z flagami, kołnierze na siłownikach drzwi) – tylko na postoju.
    pub const GEAR_PINS: u32 = 278;
    /// Światła zewnętrzne z dokumentacji Airbusa: logo, reflektory skrzydła i silnika, startowe, zjazdu z pasa
    /// (na goleni przedniej), kamer kołowania, oświetlenie ładowni i wnęk podwozia.
    pub const LOGO: u32 = 279;
    pub const SCAN: u32 = 280;
    pub const TAKEOFF: u32 = 281;
    pub const TURNOFF: u32 = 282;
    pub const TAXI_CAM: u32 = 283;
    pub const CARGO_FL: u32 = 284;
    pub const WELL: u32 = 285;
    /// Poszycie w miejscu drzwi ładowni – znika, gdy drzwi są otwarte (zostaje otwór, przez który jadą kontenery).
    pub const CARGO_SKIN: u32 = 290;
    /// Wyposażenie kadłuba w przekroju (wykładzina, fotele, kuchnie, kontenery, instalacje) – znika w zakładce
    /// o konstrukcji, zostaje sam szkielet.
    pub const FURNISH: u32 = 291;
    /// Urządzenia klimatyzacji (pakiety, mieszalnik, filtry, zawory) – widoczne tylko w zakładce o ciśnieniu.
    pub const AIRCON: u32 = 292;
    /// Maski tlenowe spadające spod paneli przy burtach i ze schowków strefy odpoczynku (MASKS – ze schowków
    /// środkowych); klapki i otwory pojemników (stoją na miejscu); przewody i linki rozwijane od pojemnika w dół
    /// – osobno dla każdej wysokości pojemnika: [schowek środkowy, panel przy burcie, strefa odpoczynku].
    pub const MASKS_PSU: u32 = 293;
    pub const MASKS_REST: u32 = 294;
    pub const MASK_LIDS: u32 = 295;
    pub const MASK_HOSE: [u32; 3] = [296, 297, 298];
    /// Płonący kontener w zakładce o pożarze: w przekroju, z bagażem w środku (widoczny tylko tam) i zwykły
    /// kontener na tym samym miejscu (znika tam).
    pub const FIRE_CAN: u32 = 299;
    pub const CAN_FULL: u32 = 300;
    /// Ostatni węzeł: położenie całego samolotu (macierz świata) – shader wygina skrzydło w układzie samolotu.
    pub const WORLD: u32 = 255;
    /// Węzły od 256 w górę: numer ma dziewiąty bit, zapisywany w bicie 28 numeru części (zob. `bits`).
    pub const COUNT: usize = 512;
    const _: () = assert!(CK_CTL0 as usize + 2 * crate::model::ck_ctl::N <= WORLD as usize);

    /// Bity numeru części niosące węzeł `n` (0–511): młodsze osiem w bitach 16–23, dziewiąty w bicie 28.
    pub const fn bits(n: u32) -> u32 {
        ((n & 255) << 16) | ((n >> 8) << 28)
    }
    /// Węzeł zapisany w numerze części.
    pub const fn of(part: u32) -> usize {
        (((part >> 16) & 255) | (((part >> 28) & 1) << 8)) as usize
    }
}

/// Stan samolotu (wszystko, czym poruszają zakładki i suwaki).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaneState {
    /// Klapy i sloty: 0 – schowane, 1 – do lądowania.
    pub flaps: f32,
    /// Spojlery: 0 – schowane, 1 – pełne wychylenie.
    pub spoilers: f32,
    /// Lotki: −1…1 (dodatnie – przechylenie w prawo: lewa lotka w dół).
    pub roll: f32,
    /// Ster wysokości: −1…1 (dodatnie – nos w górę: krawędź spływu steru do góry).
    pub pitch: f32,
    /// Ster kierunku: −1…1 (dodatnie – nos w lewo).
    pub yaw: f32,
    /// Podwozie: 0 – wypuszczone, 1 – schowane.
    pub gear_up: f32,
    /// Ciąg silników 0–1 (prędkość wentylatora).
    pub thrust: f32,
    pub nav: bool,
    pub beacon: bool,
    pub strobe: bool,
    pub landing: bool,
    pub taxi: bool,
    /// Światła logo, reflektory skrzydła i silnika, startowe, zjazdu z pasa, oświetlenie ładowni, wnęk podwozia.
    pub logo: bool,
    pub scan: bool,
    pub takeoff: bool,
    pub turnoff: bool,
    pub cargo_fl: bool,
    pub well: bool,
    /// Lot: 0 – na ziemi, 1 – w powietrzu (bez płyty lotniska, samolot obraca się zgodnie ze sterami).
    pub air: f32,
    /// Położenie samolotu w locie (rad): przechylenie (w prawo +), pochylenie (nos w górę +), odchylenie (nos w lewo +).
    pub bank: f32,
    pub att_pitch: f32,
    pub att_yaw: f32,
    /// Drzwi 1L: 0 – zamknięte, 1 – otwarte (oparte o kadłub).
    pub door: f32,
    /// Cysterna: 0 – nie ma jej, 0–1 – podjazd, 1 – pod skrzydłem.
    pub truck: f32,
    /// Platforma i wąż cysterny podłączone.
    pub hose: bool,
    /// Owiewka radaru: 0 – zamknięta, 1 – podniesiona.
    pub radome: f32,
    /// Antena radaru: kąt przemiatania (°, w prawo +) i pochylenie (°, w górę +).
    pub ant_az: f32,
    pub ant_tilt: f32,
    /// Wózek GPU: 0 – nie ma go, 0–1 – podjazd, 1 – stoi i kabel w gnieździe.
    pub gpu: f32,
    /// RAT: wysunięcie 0–1 i kąt śmigła (rad).
    pub rat: f32,
    pub rat_spin: f32,
    /// Czarne skrzynki na stole: [stół i rejestrator, pokrywa, rozłożenie warstw, nadajnik, obrót, stanowisko prób].
    pub rec: [f32; 6],
    /// Ruchome części kokpitu.
    pub ck: crate::model::cockpit::CkPose,
    /// Maski tlenowe: 0 – schowane, 1 – wypadły.
    pub masks: f32,
    /// Przesunięcie samolotu w pionie (m) – np. fugoida.
    pub lift: f32,
    /// Położenie w locie ustawiane wprost (symulacje usterzenia), bez bezwładności.
    pub snap: bool,
    /// Oś obrotu samolotu w locie (środek ciężkości albo środek cięciwy plastra skrzydła).
    pub pivot: Vec3,
    /// Ugięcie amortyzatorów względem postoju (m; dodatnie – tłoczysko wsuwa się głębiej), skręt koła
    /// przedniego (rad, w lewo +) i przesunięcie samolotu po płycie (x, z).
    pub stroke: f32,
    pub stroke_nose: f32,
    pub steer: f32,
    pub slide: (f32, f32),
    /// Prędkość toczenia po ziemi (m/s, do przodu +): koła główne lewe, prawe, przednie – i kąty obrotu kół (rad),
    /// które z niej narastają (liczone poza `approach`, bo cykl lotu nadpisuje stan co klatkę).
    pub ground_v: [f32; 3],
    pub wheel: [f32; 3],
    /// Ugięcie skrzydła: o ile metrów koniec skrzydła jest wyżej niż na postoju (liczone poza `approach`).
    pub flex: f32,
    /// Widoczność świateł pozycyjnych (lewe, prawe, tylne) z miejsca obserwatora – sektory świecenia.
    pub nav_vis: [bool; 3],
    /// APU: kąt wirnika (rad), otwarcie klapy wlotu i zaworu upustowego (0–1).
    pub apu: [f32; 3],
    /// Otwarcie drzwi (1L–4L, 1R–4R) i napełnienie zjeżdżalni (0–1).
    pub doors: [f32; 8],
    pub slides: [f32; 8],
    /// Zdjęty panel górnego poszycia lewego skrzydła – widać keson.
    pub wing_open: bool,
    /// Usterzenie „otwarte”: poszycie ogona prześwietlone, widać siłowniki, oś obrotu i śrubę trymera.
    pub tail_open: bool,
    /// Sam szkielet kadłuba: wyposażenie w przekroju schowane (zakładka o konstrukcji).
    pub bare: bool,
    /// Urządzenia klimatyzacji widoczne (zakładka o ciśnieniu i klimatyzacji).
    pub aircon: bool,
    /// Zakładka o pożarze w ładowni: kontener w przekroju zamiast zwykłego.
    pub fire: bool,
    /// Kąt przestawienia statecznika poziomego (rad, dodatnie – krawędź natarcia w dół, czyli trym „nos w górę”).
    pub trim: f32,
}

impl Default for PlaneState {
    fn default() -> Self {
        Self { flaps: 0.0, spoilers: 0.0, roll: 0.0, pitch: 0.0, yaw: 0.0, gear_up: 0.0, thrust: 0.0, nav: false, beacon: false, strobe: false, landing: false, taxi: false, logo: false, scan: false, takeoff: false, turnoff: false, cargo_fl: false, well: false, air: 0.0, bank: 0.0, att_pitch: 0.0, att_yaw: 0.0, door: 0.0, truck: 0.0, hose: false, radome: 0.0, ant_az: 0.0, ant_tilt: 0.0, gpu: 0.0, rat: 0.0, rat_spin: 0.0, rec: [0.0; 6], ck: crate::model::cockpit::CkPose::default(), masks: 0.0, lift: 0.0, snap: false, pivot: Vec3::new(0.0, -1.0, 0.0), stroke: 0.0, stroke_nose: 0.0, steer: 0.0, slide: (0.0, 0.0), ground_v: [0.0; 3], wheel: [0.0; 3], flex: 0.0, nav_vis: [true; 3], apu: [0.0; 3], doors: [0.0; 8], slides: [0.0; 8], wing_open: false, tail_open: false, bare: false, aircon: false, fire: false, trim: 0.0 }
    }
}

impl PlaneState {
    /// Toczenie kół: prędkość kątowa `omega` (rad/s) dochodzi do prędkości toczenia bez poślizgu (v / r),
    /// a kąty kół narastają. Przy przyziemieniu koło rozkręca się w ułamku sekundy; w powietrzu kręci się
    /// siłą rozpędu, a po schowaniu podwozia hamulce zatrzymują je szybciej.
    pub fn roll_wheels(&mut self, omega: &mut [f32; 3], dt: f32) {
        let r = [crate::model::gear::R_MAIN, crate::model::gear::R_MAIN, crate::model::gear::R_NOSE];
        let contact = self.air < 0.5 || self.ground_v.iter().any(|v| *v != 0.0);
        let k = if contact { 14.0 } else if self.gear_up > 0.05 { 4.0 } else { 0.8 };
        for i in 0..3 {
            omega[i] += (self.ground_v[i] / r[i] - omega[i]) * (k * dt).min(1.0);
            self.wheel[i] = (self.wheel[i] + omega[i] * dt).rem_euclid(std::f32::consts::TAU);
        }
    }

    /// Ugięcie skrzydła: na postoju skrzydło dźwiga tylko siebie, paliwo i silnik; na rozbiegu siła nośna
    /// rośnie z kwadratem prędkości i koniec skrzydła unosi się, w locie jest ok. 2 m wyżej niż na ziemi.
    pub fn bend_wing(&mut self, flex: &mut f32, dt: f32) {
        let v = self.ground_v[0].max(self.ground_v[1]).max(0.0);
        let want = if self.air > 0.5 { FLEX_AIR } else { FLEX_AIR * (v / 75.0).powi(2).min(1.0) };
        *flex += (want - *flex) * (1.5 * dt).min(1.0);
        self.flex = *flex;
    }

    /// Płynne dojście do stanu docelowego (ruch siłowników trwa sekundy, nie klatkę).
    pub fn approach(&mut self, to: &PlaneState, dt: f32) {
        let go = |a: &mut f32, b: f32, rate: f32| {
            let d = b - *a;
            *a += d.clamp(-rate * dt, rate * dt);
        };
        go(&mut self.flaps, to.flaps, 0.25);
        go(&mut self.spoilers, to.spoilers, 1.2);
        go(&mut self.roll, to.roll, 1.6);
        go(&mut self.pitch, to.pitch, 1.6);
        go(&mut self.yaw, to.yaw, 1.6);
        go(&mut self.gear_up, to.gear_up, 0.11);
        go(&mut self.thrust, to.thrust, 0.18);
        go(&mut self.door, to.door, 0.14);
        self.truck = to.truck;
        self.hose = to.hose;
        self.radome = to.radome;
        self.ant_az = to.ant_az;
        self.ant_tilt = to.ant_tilt;
        self.gpu = to.gpu;
        self.rat = to.rat;
        self.rat_spin = to.rat_spin;
        self.rec = to.rec;
        self.ck = to.ck;
        self.masks = to.masks;
        self.snap = to.snap;
        self.pivot = to.pivot;
        self.stroke = to.stroke;
        self.stroke_nose = to.stroke_nose;
        self.steer += (to.steer - self.steer) * (4.0 * dt).min(1.0);
        self.slide = to.slide;
        self.ground_v = to.ground_v;
        self.nav_vis = to.nav_vis;
        self.apu = to.apu;
        self.doors = to.doors;
        self.slides = to.slides;
        self.wing_open = to.wing_open;
        self.tail_open = to.tail_open;
        self.bare = to.bare;
        self.aircon = to.aircon;
        self.fire = to.fire;
        self.trim += (to.trim - self.trim) * (3.0 * dt).min(1.0);
        self.lift += (to.lift - self.lift) * (6.0 * dt).min(1.0);
        self.nav = to.nav;
        self.beacon = to.beacon;
        self.strobe = to.strobe;
        self.landing = to.landing;
        self.taxi = to.taxi;
        self.logo = to.logo;
        self.scan = to.scan;
        self.takeoff = to.takeoff;
        self.turnoff = to.turnoff;
        self.cargo_fl = to.cargo_fl;
        self.well = to.well;
        // przejście ziemia ↔ lot: podwozie od razu w położeniu właściwym dla nowej fazy
        if (to.air > 0.5) != (self.air > 0.5) {
            self.gear_up = to.gear_up;
        }
        self.air = to.air;
        // samolot reaguje na stery z bezwładnością: najpierw wychylenie steru, potem obrót całości
        let follow = |a: &mut f32, b: f32, k: f32| *a += (b - *a) * (k * dt).min(1.0);
        follow(&mut self.bank, to.bank, 1.2);
        follow(&mut self.att_pitch, to.att_pitch, 1.2);
        follow(&mut self.att_yaw, to.att_yaw, 1.2);
        if to.snap {
            self.bank = to.bank;
            self.att_pitch = to.att_pitch;
            self.att_yaw = to.att_yaw;
            self.lift = to.lift;
        }
    }
}

/// Zawias: oś przez punkt `o` w kierunku `axis`; `down` – znak kąta, przy którym krawędź spływu idzie w dół.
#[derive(Clone, Copy, Debug)]
struct Hinge {
    o: Vec3,
    axis: Vec3,
    down: f32,
}

impl Hinge {
    /// Oś między punktami a–b; znak „w dół” wyznaczony liczbowo z punktu `te` (krawędź spływu).
    fn new(a: Vec3, b: Vec3, te: Vec3, up: Vec3) -> Self {
        let axis = (b - a).normalize();
        let r = Quat::from_axis_angle(axis, 0.1);
        let moved = r * (te - a) + a;
        let down = if (moved - te).dot(up) < 0.0 { 1.0 } else { -1.0 };
        Self { o: a, axis, down }
    }
    fn rot(&self, deflect: f32) -> Mat4 {
        Mat4::from_translation(self.o) * Mat4::from_quat(Quat::from_axis_angle(self.axis, deflect * self.down)) * Mat4::from_translation(-self.o)
    }
}

/// Ugięcie końca skrzydła w locie poziomym względem postoju (m).
pub const FLEX_AIR: f32 = 2.0;

/// Wygięcie skrzydła o `d` (m na końcu): przekrój skrzydła w odległości `z` od osi (lewe +, prawe −) unosi się
/// i obraca wokół osi x zgodnie z nachyleniem linii ugięcia (parabola od burty po koniec skrzydła); winglet
/// obraca się jak sztywny koniec. Tę samą przemianę robi shader dla wierzchołków skrzydła (scene.wgsl, `flex`).
pub fn flex_mat(z: f32, d: f32) -> Mat4 {
    let az = z.abs();
    if az <= W_SIDE || d == 0.0 {
        return Mat4::IDENTITY;
    }
    let sg = if z >= 0.0 { 1.0 } else { -1.0 };
    let zc = az.min(W_TIP);
    let l = W_TIP - W_SIDE;
    let s = (zc - W_SIDE) / l;
    let a = -sg * (2.0 * d * s / l).atan();
    let yref = W_Y0 + W_DIH_TAN * (zc - W_SIDE);
    Mat4::from_translation(Vec3::new(0.0, yref + d * s * s, sg * zc)) * Mat4::from_rotation_x(a) * Mat4::from_translation(Vec3::new(0.0, -yref, -sg * zc))
}

/// Gotowy model: siatka i dane do animacji węzłów.
pub struct Plane {
    pub mesh: MeshBuilder,
    ail: [Hinge; 2],
    ail_out: [Hinge; 2],
    spoil: [[Hinge; 7]; 2],
    flap_in: [Hinge; 2],
    flap_out: [Hinge; 2],
    slat: [Hinge; 2],
    droop: [Hinge; 2],
    elev: [Hinge; 2],
    rudder: Hinge,
    /// Oś lewego silnika (prawy – odbicie).
    pub engine: Vec3,
    /// Położenia świateł (do poświaty rysowanej nad obrazem): punkt, kolor, węzeł.
    pub lamps: Vec<(Vec3, [u8; 3], u32)>,
    /// Źródła światła oświetlające scenę (reflektory i lampy punktowe), w układzie swojego węzła.
    pub lights: Vec<Light>,
}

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

impl Light {
    fn spot(pos: Vec3, dir: Vec3, cone: f32, power: f32, range: f32, node: u32) -> Self {
        Self { pos, dir: dir.normalize(), rgb: [1.0, 0.95, 0.84], power, cone, range, node }
    }
    fn point(pos: Vec3, rgb: [f32; 3], power: f32, range: f32, node: u32) -> Self {
        Self { pos, dir: Vec3::Y, rgb, power, cone: 0.0, range, node }
    }
}

/// Źródła światła sceny według rysunku świateł zewnętrznych A350 (lewe i prawe po obu stronach).
fn scene_lights() -> Vec<Light> {
    use crate::model::gear;
    let mut v = Vec::new();
    let mz = Vec3::new(1.0, 1.0, -1.0);
    let tip_l = Surf::Wing.pt(W_TIP + 0.1, 0.03, true) + Vec3::new(-0.15, 0.0, 0.05);
    let tip_t = wing_pt(W_TIP + 0.1, 0.9, true) + Vec3::new(0.1, 0.0, 0.05);
    let tail = Vec3::new(TAIL_X - 0.1, fus_sec(TAIL_X).0 + 0.55, 0.0);
    // pozycyjne: słaba kolorowa poświata na końcach skrzydeł i ogonie
    v.push(Light::point(tip_l + Vec3::new(-0.2, 0.0, 0.0), [1.0, 0.12, 0.1], 1.5, 10.0, node::NAV[0]));
    v.push(Light::point(tip_l * mz + Vec3::new(-0.2, 0.0, 0.0), [0.15, 1.0, 0.35], 1.5, 10.0, node::NAV[1]));
    v.push(Light::point(tail + Vec3::new(0.25, 0.0, 0.0), [1.0, 1.0, 1.0], 1.2, 8.0, node::NAV[2]));
    // beacony i strobo: błyski oświetlają poszycie dookoła
    for (c, n) in beacons() {
        v.push(Light::point(c + n * 0.25, [1.0, 0.1, 0.05], 8.0, 30.0, node::BEACON));
    }
    for c in [tip_l + Vec3::new(0.35, 0.0, 0.0), tip_t] {
        v.push(Light::point(c + Vec3::new(0.0, 0.0, 0.25), [0.95, 0.97, 1.0], 30.0, 60.0, node::STROBE));
        v.push(Light::point(c * mz - Vec3::new(0.0, 0.0, 0.25), [0.95, 0.97, 1.0], 30.0, 60.0, node::STROBE));
    }
    v.push(Light::point(tail + Vec3::new(0.35, -0.25, 0.0), [0.95, 0.97, 1.0], 30.0, 60.0, node::STROBE));
    for side in [1.0f32, -1.0] {
        let m = Vec3::new(1.0, 1.0, side);
        // lądowania: wąska, daleka wiązka do przodu i lekko w dół
        let l = Surf::Wing.pt(4.2, 0.02, false) * m + Vec3::new(-0.3, -0.05, 0.0);
        v.push(Light::spot(l, Vec3::new(-1.0, -0.1, -0.06 * side), 9.0, 1300.0, 450.0, node::LANDING));
        // reflektor skrzydła na krawędź natarcia, reflektor silnika na wlot
        let [(ws, wn), (es, en)] = scan_lamps();
        let aim_w = wing_pt(12.0, 0.0, true) + Vec3::new(0.0, 0.3, 0.0);
        let aim_e = engine_mount(true).transform_point3(Vec3::new((64.0 - 480.0) * 0.009, 0.0, 0.0)) + Vec3::new(0.0, 0.9, 0.0);
        v.push(Light::spot((ws + wn * 0.05) * m, (aim_w - ws) * m, 9.0, 120.0, 60.0, node::SCAN));
        v.push(Light::spot((es + en * 0.05) * m, (aim_e - es) * m, 7.0, 70.0, 40.0, node::SCAN));
        // logo: z góry statecznika poziomego w górę, na statecznik pionowy
        let (lc, _) = logo_lamp();
        let aim = vtp_pt(4.5, 0.45);
        v.push(Light::spot((lc + Vec3::Y * 0.08) * m, (aim - lc) * m, 32.0, 40.0, 20.0, node::LOGO));
        // kamery kołowania: na podwozie przednie i główne
        let [(cn, nn), (cm, nm)] = cam_lamps();
        let (cn, cm) = (cn + nn * 0.2, cm + nm * 0.2);
        v.push(Light::spot(cn * m, (Vec3::new(gear::NX, GROUND + 0.4, 0.0) - cn) * m, 32.0, 10.0, 15.0, node::TAXI_CAM));
        v.push(Light::spot(cm * m, (Vec3::new(gear::MX, GROUND + 0.6, gear::MZ) - cm) * m, 35.0, 14.0, 15.0, node::TAXI_CAM));
    }
    // reflektory na goleni przedniej (w układzie goleni wypuszczonej)
    v.push(Light::spot(gear::TAXI_LAMP - Vec3::X * 0.05, Vec3::new(-1.0, -0.07, 0.0), 26.0, 260.0, 160.0, node::TAXI));
    for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
        v.push(Light::spot(gear::TAKEOFF_LAMP[k] - Vec3::X * 0.05, Vec3::new(-1.0, -0.035, 0.0), 10.0, 700.0, 400.0, node::TAKEOFF));
        v.push(Light::spot(gear::TURNOFF_LAMP[k] + Vec3::new(-0.05, 0.0, 0.05 * s), Vec3::new(-0.65, -0.08, 0.75 * s), 24.0, 220.0, 120.0, node::TURNOFF));
    }
    // ładownie: lampa pod sufitem i reflektor nad drzwiami na płytę
    for (k, (c, n)) in cargo_lamps().into_iter().enumerate() {
        if k % 2 == 0 {
            v.push(Light::point(c + n * 0.15, [1.0, 0.93, 0.8], 2.0, 7.0, node::CARGO_FL));
        } else {
            v.push(Light::spot(c + n * 0.05, n, 38.0, 14.0, 14.0, node::CARGO_FL));
        }
    }
    // wnęki podwozia
    for (c, n) in well_lamps() {
        v.push(Light::point(c + n * 0.12, [1.0, 0.93, 0.8], 1.5, 5.0, node::WELL));
        if c.z.abs() > 1.0 {
            v.push(Light::point((c + n * 0.12) * mz, [1.0, 0.93, 0.8], 1.5, 5.0, node::WELL));
        }
    }
    v
}

/* ------------------------------------------------------------------ kadłub */

fn sec900(x: f32) -> (f32, f32, f32) {
    if x < -24.5 {
        let u = ((x + 33.4) / 8.9).max(0.0);
        let tip = -1.4;
        // grzbiet nosa: przy samym czubku zaokrąglony (jak pierwiastek), dalej pierwotny obrys – bez szpica
        let ft = |u: f32| (1.0 - (1.0 - u).powf(2.9)).max(0.0).powf(1.05);
        const U0: f32 = 0.07;
        let f = if u < U0 {
            let k = U0 * (ft(U0 + 1e-3) - ft(U0 - 1e-3)) / 2e-3 / ft(U0);
            let s = u / U0;
            ft(U0) * s.sqrt() * (1.0 - (k - 0.5) * (1.0 - s))
        } else {
            ft(u)
        };
        let top = tip + (3.05 - tip) * f;
        let bot = tip - (3.05 + tip) * (1.0 - (1.0 - u).powf(2.95)).max(0.0).powf(0.53);
        let w = 2.98 * (1.0 - (1.0 - u).powf(1.25)).max(0.0).powf(0.53);
        return ((top + bot) / 2.0, (top - bot) / 2.0, w);
    }
    if x <= 6.0 {
        return (0.0, 3.05, 2.98);
    }
    let v = ((x - 6.0) / 27.4).min(1.0);
    let bot = -3.05 + 4.0 * v.powf(1.3);
    let top = 3.05 - 1.55 * v.powf(2.2);
    ((top + bot) / 2.0, (top - bot) / 2.0, 2.98 * (1.0 - 0.86 * v.powf(1.5)))
}

/// Podziałka okien kabiny: jedno okno między każdą parą wręgów (wręgi co 25″ = 0,635 m).
pub const WIN_PITCH: f32 = 0.635;
/// Pierwszy wręg kabiny (od niego liczone są wręgi i okna).
pub const FRAME0_X: f32 = -29.8;

/// Środki okien kabiny (te same po obu burtach): w połowie między wręgami, od drzwi 1 do drzwi 4,
/// z przerwą przy każdych drzwiach (obramowanie drzwi zajmuje ok. 1,5 m w każdą stronę od ich środka).
pub fn window_xs() -> Vec<f32> {
    (0..120)
        .map(|k| FRAME0_X + WIN_PITCH * (k as f32 + 0.5))
        .filter(|&x| x > PAX_DOORS[0] && x < PAX_DOORS[3] && PAX_DOORS.iter().all(|d| (x - d).abs() > 1.5))
        .collect()
}

/// Początek zwężenia ogona: A350-1000 ma pełny przekrój jeszcze przy drzwiach ładowni tylnej (54 m od nosa),
/// a przy drzwiach 4 (59,5 m) spód dopiero zaczyna się unosić.
pub const TAPER_X: f32 = 17.5;

/// Przekrój kadłuba w x: środek yc, półwysokość h, półszerokość w.
pub fn fus_sec(x: f32) -> (f32, f32, f32) {
    let s = sec900(if x < -24.5 - PF { x + PF } else if x > TAPER_X { 6.0 + (x - TAPER_X) * 27.4 / (TAIL_X - TAPER_X) } else { 0.0 });
    (s.0 + FUS_DY, s.1, s.2)
}

fn se(c: f32, n: f32) -> f32 {
    c.signum() * c.abs().powf(2.0 / n)
}

/// Punkt poszycia: kąt θ od grzbietu (0) ku lewej burcie (+π/2); `out` – odsunięcie na zewnątrz.
pub fn fus_pt(x: f32, th: f32, out: f32) -> Vec3 {
    let (yc, h, w) = fus_sec(x);
    Vec3::new(x, yc + (h + out).max(0.01) * se(th.cos(), FUS_N), (w + out).max(0.01) * se(th.sin(), FUS_N))
}

/// Normalna poszycia kadłuba w punkcie `fus_pt(x, th, 0)` (na zewnątrz).
pub fn fus_n(x: f32, th: f32) -> Vec3 {
    let e = 0.01;
    let dt = fus_pt(x, th + e, 0.0) - fus_pt(x, th - e, 0.0);
    let dx = fus_pt(x + e, th, 0.0) - fus_pt(x - e, th, 0.0);
    let n = dx.cross(dt).normalize_or(Vec3::Y);
    if n.dot(fus_pt(x, th, 0.0) - Vec3::new(x, fus_sec(x).0, 0.0)) < 0.0 { -n } else { n }
}

/// Beacony (położenie, normalna): górny na grzbiecie między drzwiami 1 a 2, dolny pod owiewką centropłata.
pub fn beacons() -> [(Vec3, Vec3); 2] {
    let (yc, h, _) = fus_sec(-22.5);
    [(Vec3::new(-22.5, yc + h + 0.04, 0.0), Vec3::Y), (Vec3::new(-2.9, belly_y(-2.9, 0.0) - 0.04, 0.0), -Vec3::Y)]
}

/// Reflektory skrzydła (wyżej) i silnika (niżej) na lewej burcie przed skrzydłem.
pub fn scan_lamps() -> [(Vec3, Vec3); 2] {
    [1.33f32, 1.43].map(|th| (fus_pt(-18.0, th, 0.0), fus_n(-18.0, th)))
}

/// Światło logo na lewym stateczniku poziomym (górna strona przy kadłubie).
pub fn logo_lamp() -> (Vec3, Vec3) {
    (htp_pt(1.2, 0.35) + Vec3::Y * 0.04, Vec3::Y)
}

/// Lampy kamer kołowania (lewa strona): przy podwoziu przednim i na owiewce przed wnęką główną.
pub fn cam_lamps() -> [(Vec3, Vec3); 2] {
    let th = std::f32::consts::PI - 0.45;
    let (x, z) = (-2.4, 2.4);
    let e = 0.05;
    let n = Vec3::new(belly_y(x - e, z) - belly_y(x + e, z), 2.0 * e, belly_y(x, z - e) - belly_y(x, z + e)).normalize();
    [(fus_pt(-30.3, th, 0.0), fus_n(-30.3, th)), (Vec3::new(x, belly_y(x, z), z), -n)]
}

/// Kopułki we wnękach podwozia (lewa strona; pierwsza – wnęka przednia, na osi).
pub fn well_lamps() -> [(Vec3, Vec3); 2] {
    [(Vec3::new(-33.2, -1.72, 0.25), -Vec3::Y), (Vec3::new(crate::model::gear::MX + 1.6, -1.85, 2.4), -Vec3::Y)]
}

/// Oświetlenie ładowni przy drzwiach (prawa burta): lampa sufitowa i reflektor nad drzwiami.
pub fn cargo_lamps() -> Vec<(Vec3, Vec3)> {
    let mut v = Vec::new();
    for cx in crate::cy::CARGO_X {
        v.push((Vec3::new(cx, -1.28, -0.6), -Vec3::Y));
        let s = side_pt(cx, -1.3, -0.18) * Vec3::new(1.0, 1.0, -1.0);
        v.push((s, Vec3::new(0.0, -0.6, -0.8).normalize()));
    }
    v
}

/// Szklany klosz oprawy (zawsze widoczny, także gdy lampa nie świeci).
fn fixture(m: &mut MeshBuilder, c: Vec3, n: Vec3, r: f32) {
    m.add(&Piece::cylinder(c, n, r * 1.15, 0.02, 16), Mat::new(0x8d949c, 0.5), Part::Lights.id());
    m.add(&Piece::cylinder(c + n * 0.008, n, r, 0.008, 16), Mat::new(0xdfe6ee, 0.95), Part::Lights.id());
}

/// Kąt θ, pod którym lewa burta w x ma wysokość y.
pub(crate) fn fus_theta(x: f32, y: f32) -> f32 {
    let (mut a, mut b) = (0.0f32, std::f32::consts::PI);
    for _ in 0..30 {
        let m = (a + b) / 2.0;
        if fus_pt(x, m, 0.0).y > y { a = m } else { b = m }
    }
    (a + b) / 2.0
}

/// Kąt θ (górna połowa), pod którym burta w x jest odsunięta od osi o z.
pub(crate) fn fus_theta_z(x: f32, z: f32) -> f32 {
    let (mut a, mut b) = (0.0f32, std::f32::consts::FRAC_PI_2);
    for _ in 0..30 {
        let m = (a + b) / 2.0;
        if fus_pt(x, m, 0.0).z < z { a = m } else { b = m }
    }
    (a + b) / 2.0
}

/// Punkt na lewej burcie o wysokości y (do okien i drzwi), odsunięty o `out`.
pub fn side_pt(x: f32, y: f32, out: f32) -> Vec3 {
    fus_pt(x, fus_theta(x, y), out)
}

/// Promień przeliczający kąt θ na metry łuku w rejonie kokpitu.
const CK_R: f32 = 2.6;

/// Szyby kokpitu (lewa burta): przednia, boczna i tylna.
const CK_PANES: &[&[[f32; 2]]] = &[
    &[[1.606, 0.037], [1.679, 0.342], [1.773, 0.494], [1.937, 0.711], [2.257, 1.013], [2.963, 1.063], [2.79, 0.897], [2.454, 0.443], [2.314, 0.044]],
    &[[2.296, 1.065], [2.335, 1.119], [2.562, 1.318], [2.752, 1.493], [2.871, 1.563], [2.958, 1.604], [3.536, 1.528], [3.319, 1.366], [3.195, 1.239], [3.051, 1.124]],
    &[[3.19, 1.691], [3.425, 1.761], [3.524, 1.783], [3.605, 1.792], [3.648, 1.783], [3.667, 1.764], [3.625, 1.608], [3.593, 1.579], [3.055, 1.645]],
];

/// Obrys z (d, z) w płaszczyznę poszycia (x, θ·R).
fn ck_poly(pts: &[[f32; 2]]) -> Vec<[f32; 2]> {
    pts.iter().map(|&[d, z]| {
        let x = NOSE_X + d;
        [x, if z <= 0.002 { 0.0 } else { fus_theta_z(x, z.max(0.02)) * CK_R }]
    }).collect()
}

/// Zaokrąglenie narożników zamkniętego wielokąta (metoda Chaikina, cięcie przy narożniku: 12% boku).
fn chaikin(pts: &[[f32; 2]], iters: usize) -> Vec<[f32; 2]> {
    let mut p = pts.to_vec();
    for _ in 0..iters {
        let n = p.len();
        p = (0..n)
            .flat_map(|i| {
                let (a, b) = (p[i], p[(i + 1) % n]);
                [[a[0] * 0.88 + b[0] * 0.12, a[1] * 0.88 + b[1] * 0.12], [a[0] * 0.12 + b[0] * 0.88, a[1] * 0.12 + b[1] * 0.88]]
            })
            .collect();
    }
    p
}

/// Drzwi pasażerskie: środki (x), półszerokość, dół i góra (y). Według dokumentacji lotniskowej A350-1000:
/// 6,82 / 23,30 / 42,38 / 59,53 m od nosa.
pub const PAX_DOORS: [f32; 4] = [NOSE_X + 6.82, NOSE_X + 23.30, NOSE_X + 42.38, NOSE_X + 59.53];
pub(crate) const DOOR_HW: f32 = 0.535;
pub(crate) const DOOR_YB: f32 = -1.03;
pub(crate) const DOOR_YT: f32 = 0.95;
pub(crate) const WIN_Y: f32 = 0.05;

/// Owiewka centropłata (brzuch między skrzydłami).
pub(crate) fn fair_sec(x: f32) -> (f32, f32, f32) {
    let b = smooth(-14.5, -8.5, x) * (1.0 - smooth(3.5, 9.5, x));
    // najniższy punkt owiewki 1,96 m nad ziemią (BF2 w dokumentacji lotniskowej)
    (-2.05 - 0.6 * b, 0.95 + 0.57 * b, 1.6 + 1.75 * b)
}

/* ------------------------------------------------------------------ powierzchnie nośne */

#[derive(Clone, Copy)]
struct Station {
    x: f32,
    y: f32,
    z: f32,
    c: f32,
    t: f32,
    n: Vec3,
    inc: f32,
}

/// Profil nadkrytyczny (góra, dół) na jednostkę cięciwy; `camber` 0 – symetryczny.
fn prof(s: f32, t: f32, camber: f32) -> (f32, f32) {
    let q = s.clamp(0.0, 1.0);
    let yt = 5.0 * t * (0.2969 * q.sqrt() - 0.126 * q - 0.3516 * q * q + 0.2843 * q.powi(3) - 0.1036 * q.powi(4));
    if camber == 0.0 {
        return (yt, -yt);
    }
    let yc = camber * (t / 0.105) * (0.018 * (std::f32::consts::PI * q.powf(0.75)).sin() + 0.012 * (q - 0.6).max(0.0) * 5.0 * (1.0 - q));
    (yc + yt * 0.92, yc - yt * 1.08)
}

#[derive(Clone, Copy)]
enum Surf {
    Wing,
    Htp,
    Vtp,
}

const W_SIDE: f32 = 2.98;
const W_Y0: f32 = -1.55;
const W_DIH_TAN: f32 = 0.0922;
/// Koniec skrzydła przed wingletem (2,88 m od końca rozpiętości 64,75 m, wg rysunku Airbusa z góry).
pub const W_TIP: f32 = 29.5;
/// Oś silnika 10,50 m od osi samolotu.
pub const W_ENG: f32 = 10.5;
/// Winglet: jeden łagodny łuk ku górze (koniec ok. 75° nad poziomem) – 2,88 m w bok i 2,43 m w górę
/// (na postoju z pełnym obciążeniem koniec skrzydła 7,02 m, koniec wingletu 9,45 m nad ziemią).
const W_WL: f32 = 4.0;
const W_WL_R: f32 = 3.32;
const W_WL_A: f32 = 1.204;
pub const W_REND: f32 = W_TIP + W_WL;
const HTP_TIP: f32 = 9.385;
const VTP_TIP: f32 = 10.92;

/// Średnia cięciwa aerodynamiczna skrzydła (SCA): x krawędzi natarcia i długość.
pub fn wing_mac() -> (f32, f32) {
    let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
    let n = 400;
    for i in 0..n {
        let z = ((i as f32 + 0.5) / n as f32 * W_TIP).max(W_SIDE);
        let ch = w_te(z) - w_le(z);
        a += ch;
        b += ch * ch;
        c += ch * w_le(z);
    }
    (c / a, b / a)
}

/// Krawędź natarcia: cięciwa przy kadłubie 13,47 m od 25,9 m za nosem (rysunek Airbusa z góry).
fn w_le(z: f32) -> f32 {
    -9.95 + 0.72 * (z - W_SIDE)
}
/// Krawędź spływu: przy kadłubie prostopadła do osi, dalej dwa odcinki skośne (załamanie za silnikiem).
fn w_te(z: f32) -> f32 {
    crate::geom::lerp_table(&[(W_SIDE, 3.52), (7.6, 3.52), (17.44, 6.7), (W_TIP, 11.55)], z)
}
fn w_t(z: f32) -> f32 {
    if z <= W_ENG { 0.135 - 0.03 * ((z - W_SIDE) / (W_ENG - W_SIDE)) } else { 0.105 - 0.015 * ((z - W_ENG) / (W_TIP - W_ENG)) }
}

impl Surf {
    fn camber(self) -> f32 {
        if matches!(self, Surf::Wing) { 1.0 } else { 0.0 }
    }
    fn st(self, r: f32) -> Station {
        match self {
            Surf::Wing => {
                let dih = W_DIH_TAN.atan();
                if r <= W_TIP {
                    let z = r;
                    let inc = (2.2 - 4.0 * ((z - W_SIDE) / (W_TIP - W_SIDE)).max(0.0)).to_radians();
                    return Station { x: w_le(z), y: W_Y0 + W_DIH_TAN * (z - W_SIDE), z, c: w_te(z) - w_le(z), t: w_t(z), n: Vec3::new(0.0, dih.cos(), -dih.sin()), inc };
                }
                // winglet: łuk ku górze, dalej prosty odcinek
                let q = r - W_TIP;
                let y_tip = W_Y0 + W_DIH_TAN * (W_TIP - W_SIDE);
                let qa = q.min(W_WL_R * W_WL_A);
                let a = dih + qa / W_WL_R;
                let mut z = W_TIP + W_WL_R * (a.sin() - dih.sin());
                let mut y = y_tip + W_WL_R * (dih.cos() - a.cos());
                let rest = q - qa;
                z += rest * a.cos();
                y += rest * a.sin();
                // w rzucie z góry krawędź natarcia wygina się do tyłu: koniec spływu końcówki 50,58 m za nosem
                let u = q / W_WL;
                let c0 = w_te(W_TIP) - w_le(W_TIP);
                Station { x: w_le(W_TIP) + 4.69 * u.powf(1.6), y, z, c: c0 - (c0 - 0.8) * u.powf(0.9), t: 0.09, n: Vec3::new(0.0, a.cos(), -a.sin()), inc: (-1.8f32).to_radians() }
            }
            Surf::Htp => {
                // wg rysunku z góry: krawędź natarcia przedłużona do osi 9,62 m przed końcem spływu końcówki,
                // cięciwa końcówki 2,46 m; koniec spływu końcówki to najdalszy punkt samolotu (73,79 m od nosa)
                let u = ((r - 1.0) / (HTP_TIP - 1.0)).max(0.0);
                Station { x: TAIL_X - 8.08 + 0.763 * r, y: 0.85 + 0.105 * (r - 1.0), z: r, c: 7.27 - 4.81 * u, t: 0.1 - 0.012 * u, n: Vec3::new(0.0, 0.995, -0.104), inc: 0.0 }
            }
            Surf::Vtp => {
                // wg rysunku Airbusa: nasada 1,5 m nad osią, cięciwa nasady 7,79 m, końcówki 3,04 m, końcówka
                // 9,42 m wyżej i 9,09 m dalej; koniec spływu końcówki to najdalszy punkt samolotu (73,59 m od nosa)
                let u = ((r - 1.5) / 9.42).max(0.0);
                Station { x: TAIL_X - 10.79 + 0.965 * (r - 1.5), y: r, z: 0.0, c: 7.79 - 4.75 * u, t: 0.11 - 0.02 * u, n: Vec3::Z, inc: 0.0 }
            }
        }
    }
    /// Punkt powierzchni: s – ułamek cięciwy, `upper` – strona górna.
    fn pt(self, r: f32, s: f32, upper: bool) -> Vec3 {
        let st = self.st(r);
        let (u, l) = prof(s, st.t, self.camber());
        let off = (if upper { u } else { l }) * st.c - (s - 0.25) * st.c * st.inc.tan();
        Vec3::new(st.x + s * st.c, st.y + st.n.y * off, st.z + st.n.z * off)
    }
    /// Środek grubości profilu (zawiasy).
    fn mid(self, r: f32, s: f32) -> Vec3 {
        (self.pt(r, s, true) + self.pt(r, s, false)) / 2.0
    }
}

/// Owiewki prowadnic klap – stacje rozpiętości.
const W_CANOES: [f32; 4] = [7.86, 12.75, 17.02, 20.5];

/// Punkt spodu lewego skrzydła odsunięty wzdłuż normalnej skrzydła (dodatnie – w głąb skrzydła, ujemne – pod nie).
fn wing_lo(r: f32, s: f32, off: f32) -> Vec3 {
    Surf::Wing.pt(r, s, false) + Surf::Wing.st(r).n * off
}

/// Owiewka prowadnicy klapy na stacji `r`: część przednia (stała), tylna (od osi zawiasu, obraca się z klapą)
/// i pierścień łączenia między nimi. Jak w A350: smukła, z zaokrąglonym przodem wtopionym w spód skrzydła,
/// najgrubsza przy złączu (tuż przed klapą – mieści zawias z okuciem), dalej łagodnie zwęża się do
/// ostrego ogona, który wystaje za krawędź spływu mniej więcej o długość cięciwy klapy.
fn canoe(r: f32) -> (Piece, Piece, Piece) {
    let st = Surf::Wing.st(r);
    let x0 = st.x + 0.4 * st.c;
    let xs = st.x + 0.79 * st.c;
    let x1 = st.x + 1.2 * st.c;
    let top = |x: f32| -> Vec3 {
        let s = (x - st.x) / st.c;
        if s <= 1.0 {
            return wing_lo(r, s.max(0.0), 0.05);
        }
        let e = wing_lo(r, 1.0, -0.05);
        let d = (s - 1.0) * st.c * 0.1;
        Vec3::new(x, e.y - st.n.y * d, e.z - st.n.z * d)
    };
    // największa głębokość i szerokość (przy złączu) – na zewnętrznych stacjach owiewki są mniejsze
    // spody owiewek 3,76, 4,57 i 5,21 m nad ziemią (prowadnice 1–3 w dokumentacji lotniskowej)
    let (dm, wm) = (0.15 + 0.085 * st.c, 0.1 + 0.012 * st.c);
    let up = (xs - x0) / (x1 - x0);
    let size = |x: f32| -> (f32, f32) {
        let u = ((x - x0) / (x1 - x0)).clamp(0.0, 1.0);
        if u < up {
            // przód: z boku łagodnie (parabola), z dołu szybko się rozszerza – zaokrąglony nosek
            let t = u / up;
            (dm * (1.0 - (1.0 - t).powi(2)), wm * (1.0 - (1.0 - t).powf(2.5)).max(0.0).sqrt())
        } else {
            // tył: za złączem jeszcze pełny, potem coraz szybciej zwęża się do ostrego szpica
            let t = (u - up) / (1.0 - up);
            (dm * (1.0 - t.powf(1.35)), wm * (1.0 - t.powf(1.2)))
        }
    };
    // przekrój jak kil: boki prawie pionowe, dół zaokrąglony i węższy
    let sec = |x: f32, k: f32| -> Vec<Vec3> {
        let (d, w) = size(x);
        let (d, w) = (d.max(0.006) * k, w.max(0.006) * k);
        let t = top(x);
        let pi = std::f32::consts::PI;
        (0..=24)
            .map(|i| {
                let phi = -std::f32::consts::FRAC_PI_2 + pi * i as f32 / 24.0;
                let sn = phi.sin();
                let dz = w * sn.signum() * sn.abs().powf(0.55) * (0.62 + 0.38 * sn.abs());
                let dy = -d * phi.cos().max(0.0).powf(0.55);
                Vec3::new(x, t.y + st.n.y * dy, t.z + st.n.z * dy + dz)
            })
            .collect()
    };
    let rows = |a: f32, b: f32| -> Vec<Vec<Vec3>> { refine(&[a, b], 0.06).into_iter().map(|x| sec(x, 1.0)).collect() };
    let ring = Piece::loft(&[sec(xs - 0.03, 1.0), sec(xs - 0.025, 1.025), sec(xs + 0.005, 1.025), sec(xs + 0.01, 1.0)], false);
    (Piece::loft(&rows(x0, xs), true), Piece::loft(&rows(xs, x1 - 0.005), true), ring)
}

/// Przemiany slotu i klapy zewnętrznej lewego skrzydła przy położeniu klap `f` (te same co w `Plane::pose`) –
/// do przekrojów wysuniętej mechanizacji na nakładkach.
pub fn mech_mats(f: f32) -> (Mat4, Mat4) {
    let flap = Hinge::new(wing_lo(11.0, 0.79, -0.35), wing_lo(21.6, 0.79, -0.35), Surf::Wing.pt(16.3, 1.0, true), Vec3::Y);
    (wing::slat_hinge(false).rot(0.26 * f.min(1.0)), flap.rot(32f32.to_radians() * f))
}

/// Granice slotu na profilu (ułamki cięciwy: góra, dół) i początek klapy.
pub const SLAT_S: (f32, f32) = (wing::S_SLAT_U, wing::S_SLAT_L);
pub const FLAP_S: f32 = 0.775;

/// Punkt powierzchni lewego skrzydła: r – odległość od osi (m, za końcem – winglet), s – ułamek cięciwy.
pub fn wing_pt(r: f32, s: f32, upper: bool) -> Vec3 {
    Surf::Wing.pt(r, s, upper)
}

/// Punkt lewego statecznika poziomego (strona górna).
pub fn htp_pt(r: f32, s: f32) -> Vec3 {
    Surf::Htp.pt(r, s, true)
}

/// Punkt statecznika pionowego (lewa strona).
pub fn vtp_pt(r: f32, s: f32) -> Vec3 {
    Surf::Vtp.pt(r, s, true)
}

/// Środek grubości statecznika poziomego (lewy) i pionowego – siłowniki, zawiasy.
pub fn htp_mid(r: f32, s: f32) -> Vec3 {
    Surf::Htp.mid(r, s)
}
pub fn vtp_mid(r: f32, s: f32) -> Vec3 {
    Surf::Vtp.mid(r, s)
}

/// Oś obrotu statecznika poziomego i nakrętka śruby trymera.
pub fn ths_pivot() -> Vec3 {
    tail::ths_pivot()
}
pub fn ths_jack() -> Vec3 {
    tail::ths_jack()
}

/// Przegub anteny radaru (na grodzi pod owiewką), ramię i promień płyty anteny.
pub const RADAR_ARM: f32 = 0.3;
pub const RADAR_R: f32 = 0.38;
pub fn radar_pivot() -> Vec3 {
    Vec3::new(RADOME_X - 0.23, fus_sec(RADOME_X - 0.5).0, 0.0)
}

/// Zawias owiewki radaru (u góry przekroju na początku owiewki).
pub fn radome_hinge() -> Vec3 {
    let (yc, h, _) = fus_sec(RADOME_X);
    Vec3::new(RADOME_X, yc + h, 0.0)
}

/// Środek przedniej powierzchni płyty anteny dla danego przemiatania i pochylenia (°) – stąd wychodzi wiązka.
pub fn radar_face(az: f32, tilt: f32) -> Vec3 {
    let pv = radar_pivot();
    radar_rot(az, tilt).transform_point3(pv + Vec3::new(-RADAR_ARM - 0.02, 0.0, 0.0))
}

/// Ruch anteny: obrót wokół przegubu – przemiatanie (w prawo +) i pochylenie (w górę +).
pub fn radar_rot(az: f32, tilt: f32) -> Mat4 {
    let pv = radar_pivot();
    Mat4::from_translation(pv) * Mat4::from_rotation_y(-az.to_radians()) * Mat4::from_rotation_z(-tilt.to_radians()) * Mat4::from_translation(-pv)
}

/// Spód owiewki centropłata w miejscu (x, z).
pub fn belly_y(x: f32, z: f32) -> f32 {
    let (yc, h, w) = fair_sec(x);
    yc - h * (1.0 - (z.abs() / w).powf(FUS_N)).max(0.0).powf(1.0 / FUS_N)
}

/// Złącze tankowania pod prawym skrzydłem.
pub fn refuel_coupler() -> Vec3 {
    Surf::Wing.pt(14.5, 0.25, false) * Vec3::new(1.0, 1.0, -1.0)
}

/// Punkt w płaszczyźnie przekroju lewego skrzydła na stacji `r`: u – ułamek cięciwy od krawędzi natarcia,
/// v – odsunięcie prostopadle do cięciwy w cięciwach (do strug opływu).
pub fn wing_section_point(r: f32, u: f32, v: f32) -> Vec3 {
    let st = Surf::Wing.st(r);
    let off = v * st.c - (u - 0.25) * st.c * st.inc.tan();
    Vec3::new(st.x + u * st.c, st.y + st.n.y * off, st.z + st.n.z * off)
}

/// Górna i dolna powierzchnia profilu lewego skrzydła na stacji `r` (w cięciwach).
pub fn wing_profile(r: f32, s: f32) -> (f32, f32) {
    prof(s, Surf::Wing.st(r).t, 1.0)
}

/// Zamknięty wycinek powierzchni nośnej: rozpiętość r0–r1, cięciwa sa–sb (bryła z zaślepionymi bokami).
fn surf_piece(sf: Surf, r0: f32, r1: f32, sa: f32, sb: f32, r_step: f32) -> Piece {
    let n = (((sb - sa) * 44.0).ceil() as usize).max(4);
    // gęściej przy krawędzi natarcia (rozkład cosinusowy po całej cięciwie)
    let cs = |i: usize| {
        let a = (1.0 - (std::f32::consts::PI * (sa + (sb - sa) * i as f32 / n as f32)).cos()) / 2.0;
        a.clamp(0.0, 1.0)
    };
    let ss: Vec<f32> = (0..=n).map(|i| if sa == 0.0 && sb == 1.0 { cs(i) } else { sa + (sb - sa) * i as f32 / n as f32 }).collect();
    let rs = refine(&[r0, r1], r_step);
    let rows: Vec<Vec<Vec3>> = rs
        .iter()
        .map(|&r| {
            let mut ring: Vec<Vec3> = ss.iter().rev().map(|&s| sf.pt(r, s, true)).collect();
            ring.extend(ss.iter().skip(1).take(ss.len().saturating_sub(2)).map(|&s| sf.pt(r, s, false)));
            ring.push(sf.pt(r, sb, false));
            ring
        })
        .collect();
    Piece::loft(&rows, true)
}

/* ------------------------------------------------------------------ silnik */

/// Skala modelu silnika (jednostki tablic → m): wentylator 3,0 m.
pub const ENG_K: f32 = (3.0 / 1.98) * 0.595;

/// Położenie szczegółowego silnika (układ sceny silnika, `model::engine`) w samolocie: lewy (`left`)
/// albo prawy – lustrzane odbicie względem płaszczyzny symetrii.
pub fn engine_mount(left: bool) -> Mat4 {
    let eo = engine_origin();
    // środek układu silnika leży 40 j. tablicowych za środkiem starego układu gondoli (X_MID = 480 wobec 440)
    let t = Mat4::from_translation(Vec3::new(eo.x + 0.4 * ENG_K, eo.y, if left { eo.z } else { -eo.z }));
    if left { t } else { t * Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0)) }
}

/// Okucia usterzenia w stożku ogonowym: x dźwigarów statecznika pionowego przy nasadzie (przedni, środkowy,
/// tylny) oraz oś obrotu i nakrętka śruby trymera statecznika poziomego.
pub(crate) fn tail_fittings() -> ([f32; 3], Vec3, Vec3) {
    let st = Surf::Vtp.st(1.5);
    ([0.13f32, 0.37, 0.6].map(|s| st.x + s * st.c), tail::ths_pivot(), tail::ths_jack())
}

/// Oś lewego silnika w samolocie (pylon sięga do spodu skrzydła 2,4 j. nad osią).
pub fn engine_origin() -> Vec3 {
    let low = Surf::Wing.pt(W_ENG, 0.35, false).y;
    // wlot gondoli 25,78 m za nosem (rysunek Airbusa z góry)
    // spód gondoli ok. 0,76 m nad ziemią (N1 w dokumentacji lotniskowej)
    Vec3::new(w_le(W_ENG) - 2.5 * ENG_K, low - 2.7 * ENG_K, W_ENG)
}

/* ------------------------------------------------------------------ materiały */

const PAINT: Mat = Mat::new(0xeef1f4, 0.62);
const BELLY: Mat = Mat::new(0xd6dadf, 0.45);
const WING: Mat = Mat::new(0xd3d8de, 0.45);
const WING_MOV: Mat = Mat::new(0xc3c9d0, 0.4);
/// Owiewka radaru w kolorze kadłuba (malowana razem z nim).
const RADOME: Mat = PAINT;
const MASK: Mat = Mat::new(0x0a0b0d, 0.6);
/// Szyby kokpitu z zewnątrz: ciemnoszare z odbiciem nieba – jaśniejsze od czarnej ramki dookoła.
const CK_GLASS: Mat = Mat::glass(0x4a5d70);
const WINDOW: Mat = Mat::new(0x1d2a39, 0.92);
const SEAM: Mat = Mat::new(0x8e969f, 0.2);
const DARK: Mat = Mat::metal(0x3d434b, 0.45);
const STEEL: Mat = Mat::metal(0xa4adb7, 0.7);
const TYRE: Mat = Mat::new(0x1b1e22, 0.12);
const NOZZLE: Mat = Mat::metal(0x5e646b, 0.4);

/* ------------------------------------------------------------------ budowa */

impl Plane {
    pub fn build() -> Self {
        let mut m = MeshBuilder::default();
        let p = |part: Part| part.id();
        let tau = std::f32::consts::TAU;
        let pi = std::f32::consts::PI;

        // ---- kadłub: owiewka radaru, nos z szybami, część walcowa, stożek ogonowy (APU)
        let th_coarse = lin(-pi, pi, 96);
        let mut th_dense = Vec::new();
        for w in th_coarse.windows(2) {
            let mid = (w[0] + w[1]) / 2.0;
            let k = if mid.abs() < 1.0 { 6 } else { 1 };
            for i in 0..k {
                th_dense.push(w[0] + (w[1] - w[0]) * i as f32 / k as f32);
            }
        }
        th_dense.push(pi);
        let surf = |x: f32, th: f32| fus_pt(x, th, 0.0);
        m.add(&Piece::grid(&refine(&[NOSE_X, NOSE_X + 0.004, NOSE_X + 0.015, NOSE_X + 0.04, NOSE_X + 0.09, RADOME_X], 0.06), &th_dense, surf, None), RADOME, p(Part::Radar) | (node::RADOME << 16));
        // ---- radar pogodowy pod owiewką: gródź, antena na przegubie z napędem, dwa nadajniki-odbiorniki
        {
            let (yc, _, _) = fus_sec(RADOME_X);
            let gr = Mat::new(0x7b828c, 0.35);
            m.add(&Piece::grid(&lin(0.0, 1.0, 6), &th_coarse, |u, th| {
                let rim = fus_pt(RADOME_X + 0.005, th, -0.015);
                Vec3::new(RADOME_X + 0.005, yc + (rim.y - yc) * u, rim.z * u)
            }, None), gr, p(Part::Radar));
            let pv = radar_pivot();
            m.add_all(&Piece::cuboid(pv + Vec3::new(0.07, 0.0, 0.0), Vec3::new(0.07, 0.13, 0.11)), DARK, p(Part::Radar));
            m.add(&Piece::cylinder(pv + Vec3::new(0.0, 0.0, 0.0), Vec3::Y, 0.06, 0.2, 16), STEEL, p(Part::Radar));
            let ant = p(Part::Radar) | (node::ANTENNA << 16);
            let plate = pv + Vec3::new(-RADAR_ARM, 0.0, 0.0);
            m.add(&Piece::tube(pv, plate + Vec3::X * 0.03, 0.035, 10), STEEL, ant);
            m.add(&Piece::cylinder(plate, Vec3::X, RADAR_R, 0.035, 48), Mat::new(0xc9ced5, 0.55), ant);
            // szczeliny anteny szczelinowej: ciemne paski na płycie
            for k in -4i32..=4 {
                let y = k as f32 * 0.075;
                let half = (RADAR_R * RADAR_R - y * y).max(0.0).sqrt() * 0.82;
                m.add_all(&Piece::cuboid(plate + Vec3::new(-0.02, y, 0.0), Vec3::new(0.004, 0.012, half)), Mat::new(0x5b636c, 0.3), ant);
            }
            for side in [1.0f32, -1.0] {
                let c = Vec3::new(RADOME_X - 0.3, yc - 0.78, 0.26 * side);
                m.add_all(&Piece::cuboid(c, Vec3::new(0.2, 0.13, 0.11)), Mat::new(0x2b3036, 0.45), p(Part::Radar));
                m.add_all(&Piece::cuboid(c + Vec3::new(-0.205, 0.02, 0.0), Vec3::new(0.006, 0.07, 0.08)), Mat::new(0x8a939e, 0.5), p(Part::Radar));
            }
        }

        let panes: Vec<Vec<[f32; 2]>> = CK_PANES.iter().map(|pp| chaikin(&ck_poly(pp), 2)).collect();
        let nose_x = refine(&[RADOME_X, NOSE_X + 3.9, -30.5], 0.035);
        // poszycie nosa z otworami szyb (z kokpitu widać przez szyby na zewnątrz)
        // otwór w poszyciu nieco większy od szyby (krawędź otworu zakrywa od środka wykładzina, od zewnątrz – maska)
        let in_pane = |x: f32, th: f32| {
            let a = th.abs() * CK_R;
            // margines mniejszy niż odstęp szyby od brzegu maski – inaczej przez otwór prześwituje wnętrze
            let r = 0.02;
            [(0.0f32, 0.0f32), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r), (r, r), (-r, -r), (r, -r), (-r, r)].iter().any(|(dx, da)| panes.iter().any(|pn| in_poly([x + dx, a + da], pn)))
        };
        m.add(&Piece::grid(&nose_x, &th_dense, surf, Some(&in_pane)), PAINT, p(Part::Fuselage));
        // czarna maska wokół szyb: gładka nakładka na poszyciu (obie burty), widoczna tylko z zewnątrz
        // jak w A350: wąska czarna ramka (ok. 10 cm) dookoła każdej szyby, słupki między szybami – suma obrysów
        // szyb odsuniętych na zewnątrz, z zaokrąglonymi narożnikami
        {
            let polys: Vec<Vec<glam::Vec2>> = panes.iter().map(|pn| pn.iter().map(|q| glam::Vec2::new(q[0], q[1])).collect()).collect();
            let sd = |x: f32, a: f32| -> f32 {
                let q = glam::Vec2::new(x, a.abs());
                polys.iter().zip(&panes).map(|(pl, pn)| {
                    let n = pl.len();
                    let d = (0..n).map(|i| fus::seg_dist(q, pl[i], pl[(i + 1) % n])).fold(f32::MAX, f32::min);
                    if in_poly([q.x, q.y], pn) { -d } else { d }
                }).fold(f32::MAX, f32::min)
            };
            let xs = refine(&[NOSE_X + 1.35, NOSE_X + 3.95], 0.012);
            let a_max = panes.iter().flatten().map(|q| q[1]).fold(0.0f32, f32::max) + 0.2;
            let as_ = refine(&[-a_max, a_max], 0.012);
            let g = fus::decal(&xs, &as_, &|x, a| 0.095 - sd(x, a), &|x, a| fus_pt(x, a / CK_R, 0.008));
            m.add(&g, MASK, p(Part::Cockpit) | crate::geom::F_ONESIDE);
        }
        // ramy okien kokpitu od środka: pasy wzdłuż obrysu każdej szyby zakrywają brzegi otworów w poszyciu
        {
            let frame = Mat::new(0x2a2f36, 0.25);
            for pane in &panes {
                let n = pane.len();
                let area: f32 = (0..n).map(|i| { let (a, b) = (pane[i], pane[(i + 1) % n]); a[0] * b[1] - b[0] * a[1] }).sum();
                let sg = if area > 0.0 { 1.0 } else { -1.0 };
                // normalna na zewnątrz w wierzchołku (średnia sąsiednich krawędzi)
                let out: Vec<[f32; 2]> = (0..n).map(|i| {
                    let (a, b, c) = (pane[(i + n - 1) % n], pane[i], pane[(i + 1) % n]);
                    let e1 = [b[0] - a[0], b[1] - a[1]];
                    let e2 = [c[0] - b[0], c[1] - b[1]];
                    let n1 = [e1[1] * sg, -e1[0] * sg];
                    let n2 = [e2[1] * sg, -e2[0] * sg];
                    let l1 = (n1[0] * n1[0] + n1[1] * n1[1]).sqrt().max(1e-6);
                    let l2 = (n2[0] * n2[0] + n2[1] * n2[1]).sqrt().max(1e-6);
                    let v = [n1[0] / l1 + n2[0] / l2, n1[1] / l1 + n2[1] / l2];
                    let l = (v[0] * v[0] + v[1] * v[1]).sqrt().max(1e-6);
                    [v[0] / l, v[1] / l]
                }).collect();
                for side in [1.0f32, -1.0] {
                    let w = 0.06;
                    let ring = |k: f32, off: f32| -> Vec<Vec3> {
                        (0..=n).map(|i| {
                            let i = i % n;
                            let q = [pane[i][0] + out[i][0] * w * k, (pane[i][1] + out[i][1] * w * k).max(0.0)];
                            fus_pt(q[0], side * q[1] / CK_R, off)
                        }).collect()
                    };
                    let rows = vec![ring(-0.08, -0.02), ring(1.0, -0.02)];
                    let mut pos = Vec::new();
                    let mut idx = Vec::new();
                    for r in &rows {
                        pos.extend_from_slice(r);
                    }
                    let m1 = (n + 1) as u32;
                    for i in 0..n as u32 {
                        idx.extend_from_slice(&[i, i + m1, i + 1, i + 1, i + m1, i + m1 + 1]);
                    }
                    m.add(&Piece { pos, idx, cols: None }, frame, p(Part::Cockpit));
                }
            }
        }
        // wnętrze kokpitu i kadłuba
        crate::model::cockpit::build(&mut m);
        crate::model::cabin::build(&mut m);
        aircon::build(&mut m);
        crate::model::apu::build(&mut m);
        // szyby kokpitu: wielokąt rozpięty na poszyciu (podzielony, żeby szedł za krzywizną)
        for pane in &panes {
            for side in [1.0f32, -1.0] {
                let g = surface_patch(pane, |x, a| fus_pt(x, side * a / CK_R, 0.013));
                m.add(&g, CK_GLASS, p(Part::Cockpit));
            }
        }

        // poszycie z otworem drzwi ładowni (prawa burta): siatka ma linie na krawędziach drzwi, a pole drzwi
        // jest osobną łatą, która znika przy otwartych drzwiach (zob. `node::CARGO_SKIN`)
        let hw = crate::cy::CARGO_HW;
        let [d0, d1] = crate::cy::CARGO_X;
        let body_x = refine(&[-30.5, d0 - hw, d0 + hw, -15.0, 6.0 + PA, d1 - hw, d1 + hw, 33.6 + AFT], 0.45);
        let (cy0, cy1) = crate::cy::CARGO_Y;
        let door_th = |x: f32| (-fus_theta(x, cy0), -fus_theta(x, cy1));
        let (t_lo, t_hi) = door_th(0.0);
        let ta = th_coarse.iter().copied().filter(|&t| t < t_lo - 0.01).fold(-pi, f32::max);
        let tb = th_coarse.iter().copied().filter(|&t| t > t_hi + 0.01).fold(pi, f32::min);
        let mut th_body: Vec<f32> = th_coarse.iter().copied().filter(|&t| !(t > ta && t < tb)).collect();
        th_body.extend(lin(ta, tb, 4).into_iter().skip(1).take(3).chain([t_lo, t_hi]));
        th_body.sort_by(|a, c| a.total_cmp(c));
        th_body.dedup_by(|a, c| (*a - *c).abs() < 1e-5);
        // w zwężeniu ogona krawędzie drzwi leżą pod innym kątem – siatka między sąsiednimi liniami dociągnięta
        let body_surf = |x: f32, th: f32| {
            if th <= ta || th >= tb {
                return fus_pt(x, th, 0.0);
            }
            let (lo, hi) = door_th(x);
            let a = if th < t_lo {
                ta + (th - ta) / (t_lo - ta) * (lo - ta)
            } else if th < t_hi {
                lo + (th - t_lo) / (t_hi - t_lo) * (hi - lo)
            } else {
                hi + (th - t_hi) / (tb - t_hi) * (tb - hi)
            };
            fus_pt(x, a, 0.0)
        };
        let in_door = |x: f32, th: f32| th > t_lo && th < t_hi && [d0, d1].iter().any(|d| (x - d).abs() < hw);
        // poszycie prześwietlane przy otwartym usterzeniu (tylko za grodzią, patrz `Frame::xray_x`)
        m.add(&Piece::grid(&body_x, &th_body, body_surf, Some(&in_door)), PAINT, p(Part::Fuselage) | F_SKIN);
        let not_door = |x: f32, th: f32| !in_door(x, th);
        m.add(&Piece::grid(&body_x, &th_body, body_surf, Some(&not_door)), PAINT, p(Part::Fuselage) | F_SKIN | node::bits(node::CARGO_SKIN));
        let cone_x = refine(&[33.6 + AFT, TAIL_X], 0.2);
        m.add(&Piece::grid(&cone_x, &th_coarse, surf, None), PAINT, p(Part::Apu));
        // wylot APU na końcu stożka
        let (yc, h, w) = fus_sec(TAIL_X);
        let ring: Vec<Vec3> = th_coarse.iter().map(|&t| Vec3::new(TAIL_X, yc + h * 0.9 * se(t.cos(), FUS_N), w * 0.9 * se(t.sin(), FUS_N))).collect();
        let back: Vec<Vec3> = ring.iter().map(|q| *q - Vec3::X * 0.35).collect();
        m.add(&Piece::loft(&[ring, back], true), NOZZLE, p(Part::Apu));

        // owiewka centropłata
        let fx = refine(&[-15.5, 10.5], 0.4);
        let rows: Vec<Vec<Vec3>> = fx
            .iter()
            .map(|&x| {
                let (yc, h, w) = fair_sec(x);
                // część owiewki we wnętrzu kadłuba przylega od zewnątrz do poszycia – w przekroju
                // samolotu nie widać od środka jej wnętrza (dotąd ciemna soczewka nad podłogą ładowni)
                let (fy, fh, fw) = fus_sec(x);
                let (fh, fw, k) = (fh + 0.02, fw + 0.02, FUS_N);
                (0..48).map(|j| {
                    let a = j as f32 / 48.0 * tau;
                    let (y, z) = (yc + h * se(a.cos(), 2.6), w * se(a.sin(), 2.6));
                    let r = (z.abs() / fw).min(1.0);
                    let skin = fy - fh * (1.0 - r.powf(k)).max(0.0).powf(1.0 / k);
                    Vec3::new(x, if r < 1.0 && y > skin { skin } else { y }, z)
                }).collect()
            })
            .collect();
        m.add(&Piece::loft(&rows, true), BELLY, p(Part::Fuselage));

        // drobne elementy poszycia kadłuba i malowanie (nazwa, znaki rejestracyjne, logo na stateczniku)
        fus::details(&mut m, p(Part::Fuselage));
        fus::livery(&mut m, p(Part::Fuselage), p(Part::Tail) | F_SKIN);
        // okna kabiny (obie burty) – poza drzwiami
        for x in window_xs() {
            for side in [1.0f32, -1.0] {
                m.add(&window(x, WIN_Y, 0.16, 0.235, side), WINDOW, p(Part::Fuselage));
            }
        }
        // drzwi pasażerskie: wypełnienie (klikalne), obrys i okienko
        for (i, &dx) in PAX_DOORS.iter().enumerate() {
            for side in [1.0f32, -1.0] {
                // każde drzwi otwierają się: osobny węzeł, a pod nimi ciemny otwór w kadłubie
                let k = if side > 0.0 { i } else { 4 + i };
                let nd = node::PAX_DOOR[k] << 16;
                slide(&mut m, dx, side, p(Part::Doors) | (node::SLIDE[k] << 16));
                {
                    m.add(&side_rect(dx, DOOR_YB, DOOR_YT, DOOR_HW, 0.2, 0.0, side, 0.004), Mat::new(0x0c0e12, 0.1), p(Part::Doors));
                    // grubość skrzydła drzwi: druga warstwa od środka
                    m.add(&side_rect(dx, DOOR_YB + 0.02, DOOR_YT - 0.02, DOOR_HW - 0.02, 0.18, 0.0, side, -0.09), Mat::new(0xd9d4c8, 0.3), p(Part::Doors) | nd);
                }
                m.add(&side_rect(dx, DOOR_YB, DOOR_YT, DOOR_HW, 0.2, 0.0, side, 0.007), PAINT, p(Part::Doors) | nd);
                m.add(&side_outline(dx, DOOR_YB, DOOR_YT, DOOR_HW, 0.2, 0.028, side), SEAM, p(Part::Doors) | nd);
                m.add(&window(dx, 0.35, 0.12, 0.17, side), WINDOW, p(Part::Doors) | nd);
                door_marks(&mut m, dx, side, p(Part::Doors) | nd);
            }
        }
        // drzwi ładowni (prawa burta) i małe drzwi ładowni luzem (lewa burta, 56,89 m od nosa)
        for dx in crate::cy::CARGO_X {
            m.add(&side_outline(dx, crate::cy::CARGO_Y.0, crate::cy::CARGO_Y.1, crate::cy::CARGO_HW, 0.12, 0.025, -1.0), SEAM, p(Part::Fuselage));
        }
        m.add(&side_outline(NOSE_X + 56.89, -2.75, -1.85, 0.48, 0.08, 0.025, 1.0), SEAM, p(Part::Fuselage));
        hatch_marks(&mut m, p(Part::Fuselage));

        let wing_from = m.verts.len();
        // ---- skrzydła z mechanizacją (lewe + odbicie)
        let slat_span = wing::SLAT_SPAN;
        let droop = wing::DROOP;
        let flap_in = (3.4, 10.25);
        let flap_out = (11.0, 21.6);
        let ail = (21.8, W_TIP - 0.8);
        let ail_mid = 25.25;
        let spoilers = spoiler_spans(flap_in, flap_out);
        let (_, _, hr0, hr1) = wing::HOLE;
        let breaks = [1.2, 3.4, hr0, 9.3, 10.25, 11.0, 11.9, hr1, 21.6, 21.8, ail_mid, W_TIP - 0.8, W_TIP - 0.6, W_TIP];
        let inside = |r: f32, (a, b): (f32, f32)| r > a && r < b;
        let add_wing = |m: &mut MeshBuilder, piece: Piece, mat: Mat, nd: [u32; 2]| {
            m.add(&piece, mat, p(Part::Wing) | (nd[0] << 16));
            m.add(&piece.mirrored_z(), mat, p(Part::Wing) | (nd[1] << 16));
        };
        // część stała: zaokrąglony nosek za slotem (albo pełny profil), koniec przed spojlerem albo lotką;
        // na lewym skrzydle otwór zdjętego panelu
        let segs: Vec<wing::Seg> = breaks
            .windows(2)
            .map(|w| {
                let rm = (w[0] + w[1]) / 2.0;
                let (su, sl) = if inside(rm, slat_span) { (wing::S_SLAT_U, wing::S_SLAT_L) } else if inside(rm, droop) { (wing::S_DROOP_U, wing::S_DROOP_L) } else { (0.0, 0.0) };
                let se = if inside(rm, flap_in) || inside(rm, flap_out) { 0.64 } else if inside(rm, ail) { 0.75 } else { 1.0 };
                wing::Seg { r0: w[0], r1: w[1], su, sl, se }
            })
            .collect();
        for (i, g) in segs.iter().enumerate() {
            let prof = |q: &wing::Seg| (q.su, q.sl, q.se);
            let cap0 = i == 0 || prof(&segs[i - 1]) != prof(g);
            let cap1 = i + 1 == segs.len() || prof(&segs[i + 1]) != prof(g);
            let (left, panel) = wing::body(*g, true, cap0, cap1);
            for pc in &left {
                m.add(pc, WING, p(Part::Wing));
            }
            if let Some(pn) = panel {
                m.add(&pn, WING, p(Part::Wing) | (node::WING_PANEL << 16));
                for pc in &wing::body(*g, false, cap0, cap1).0 {
                    m.add(&pc.mirrored_z(), WING, p(Part::Wing));
                }
            } else {
                for pc in &left {
                    m.add(&pc.mirrored_z(), WING, p(Part::Wing));
                }
            }
            let (r0, r1) = (g.r0, g.r1);
            let rm = (r0 + r1) / 2.0;
            if inside(rm, flap_in) || inside(rm, flap_out) {
                let fl = if inside(rm, flap_in) { node::FLAP_IN } else { node::FLAP_OUT };
                add_wing(&mut m, surf_piece(Surf::Wing, r0 + 0.03, r1 - 0.03, 0.775, 1.0, 0.6), WING_MOV, fl);
            } else if inside(rm, ail) {
                let nd = if rm < ail_mid { node::AIL } else { node::AIL_OUT };
                add_wing(&mut m, surf_piece(Surf::Wing, r0 + 0.02, r1 - 0.02, 0.75, 1.0, 0.6), WING_MOV, nd);
            }
        }
        // siedem spojlerów na skrzydło przed klapami, każdy na własnym zawiasie
        for (k, (a, b)) in spoilers.iter().enumerate() {
            add_wing(&mut m, surf_piece(Surf::Wing, a + 0.02, b - 0.02, 0.64, 0.775, 0.3), WING_MOV, [node::SPOIL[0][k], node::SPOIL[1][k]]);
        }
        // nosek opuszczany i sześć slotów na łukowych szynach
        add_wing(&mut m, wing::slat(droop.0, droop.1, true), WING_MOV, node::DROOP);
        for (i, (a, b)) in wing::slats().into_iter().enumerate() {
            add_wing(&mut m, wing::slat(a, b, false), WING_MOV, node::SLAT);
            for t in wing::slat_tracks(a, b) {
                add_wing(&mut m, t, STEEL, node::SLAT);
            }
            // odladzanie skrzydła ogrzewa zewnętrzne sloty – pod nimi wyloty gorącego powietrza
            if i >= 3 {
                for v in wing::slat_vents(a, b) {
                    add_wing(&mut m, v, Mat::new(0x23272c, 0.2), node::SLAT);
                }
            }
        }
        // wyładowniki statyczne na krawędziach spływu lotek
        for (a, b, nd) in [(ail.0, ail_mid, node::AIL), (ail_mid, ail.1, node::AIL_OUT)] {
            for w in wing::aileron_wicks(a, b) {
                add_wing(&mut m, w, Mat::new(0x2e3238, 0.3), nd);
            }
        }
        // keson lewego skrzydła pod zdjętym panelem, brzeg otworu i drobne elementy poszycia
        wing::wing_box(&mut m, p(Part::Wing));
        for e in wing::hole_edges() {
            m.add(&e, WING, p(Part::Wing));
        }
        wing::details(&mut m, p(Part::Wing), p(Part::Wing) | (node::WING_PANEL << 16));
        // winglet
        add_wing(&mut m, surf_piece(Surf::Wing, W_TIP, W_REND, 0.0, 1.0, 0.15), WING, [0, 0]);
        // owiewki prowadnic klap („kajaki”, jak w A350): smukłe, głębokie (mieszczą opuszczony zawias klapy),
        // z ogonem odchylonym w dół; część przednia stała, tylna z wspornikami obraca się razem z klapą
        for r in W_CANOES {
            let nd = if inside(r, flap_in) { node::FLAP_IN } else { node::FLAP_OUT };
            let (fwd, aft, ring) = canoe(r);
            m.add_sym(&fwd, WING, p(Part::Wing));
            m.add_sym(&ring, Mat::new(0x8d96a0, 0.35), p(Part::Wing));
            add_wing(&mut m, aft, WING, nd);
            // wsporniki: od zawiasu do spodu klapy, w całości wewnątrz tylnej części owiewki
            let h = wing_lo(r, 0.79, -0.35);
            let f1 = wing_lo(r, 0.81, 0.02);
            let f2 = wing_lo(r, 0.9, 0.015);
            for (q0, q1, rad) in [(h, f1, 0.05), (h, f2, 0.04), (f1, f2, 0.03)] {
                add_wing(&mut m, Piece::tube(q0, q1, rad, 8), STEEL, nd);
            }
            add_wing(&mut m, Piece::cylinder(h, Vec3::Z, 0.08, 0.16, 12), STEEL, nd);
        }

        // nasada skrzydła kończy się na poszyciu: część we wnętrzu kadłuba dociągnięta do poszycia od zewnątrz
        // (w przekroju kadłuba nie widać w środku profilu skrzydła; z zewnątrz złącze kryje owiewka)
        let wing_id = Part::Wing.id();
        for v in &mut m.verts[wing_from..] {
            let [x, y, z] = v.pos;
            if v.part & 255 != wing_id || z.abs() > 3.5 {
                continue;
            }
            let (yc, h, w) = fus_sec(x);
            let r = ((y - yc) / h).abs();
            if r < 1.0 {
                let ws = w * (1.0 - r.powf(FUS_N)).powf(1.0 / FUS_N) + 0.02;
                if z.abs() < ws {
                    v.pos[2] = ws * z.signum();
                }
            }
        }
        // ---- usterzenie poziome i pionowe
        let elev = tail::ELEV;
        let htp_p = p(Part::Tail) | (node::HTP << 16) | F_SKIN;
        for (r0, r1, mov) in [(0.6, elev.0, false), (elev.0, elev.1, true), (elev.1, HTP_TIP, false)] {
            let main_end = if mov { tail::HTP_END } else { 1.0 };
            let g = surf_piece(Surf::Htp, r0, r1, 0.0, main_end, 0.5);
            m.add(&g, PAINT, htp_p);
            m.add(&g.mirrored_z(), PAINT, htp_p);
            if mov {
                let e = surf_piece(Surf::Htp, r0 + 0.03, r1, tail::HTP_END, 1.0, 0.5);
                m.add(&e, WING_MOV, p(Part::Tail) | (node::ELEV[0] << 16));
                m.add(&e.mirrored_z(), WING_MOV, p(Part::Tail) | (node::ELEV[1] << 16));
            }
        }
        let rud = tail::RUDDER;
        for (r0, r1, mov) in [(0.8, rud.0, false), (rud.0, rud.1, true), (rud.1, VTP_TIP, false)] {
            let main_end = if mov { tail::VTP_END } else { 1.0 };
            m.add(&surf_piece(Surf::Vtp, r0, r1, 0.0, main_end, 0.5), PAINT, p(Part::Tail) | F_SKIN);
            if mov {
                m.add(&surf_piece(Surf::Vtp, r0 + 0.03, r1 - 0.03, tail::VTP_END, 1.0, 0.5), WING_MOV, p(Part::Tail) | (node::RUDDER << 16));
            }
        }
        let tn = |n: u32| p(Part::Tail) | (n << 16);
        tail::build(&mut m, &tail::Parts { fin: p(Part::Tail) | F_SKIN, htp: htp_p, elev: [tn(node::ELEV[0]), tn(node::ELEV[1])], rudder: tn(node::RUDDER), rudder_act: tn(node::RUDDER_ACT), elev_act: tn(node::ELEV_ACT), mech: tn(node::TAIL_MECH) });

        // ---- silniki: szczegółowy model Trenta XWB (model/engine.rs) rysowany osobno w miejscu `engine_mount`

        // ---- podwozie (wypuszczone; chowanie, amortyzatory, skręt i drzwi wnęk – węzły w model/gear.rs)
        crate::model::gear::build(&mut m);

        // ---- światła zewnętrzne (świecące kule; poświatę dorysowuje renderer)
        let mut lamps = Vec::new();
        let tip_l = Surf::Wing.pt(W_TIP + 0.1, 0.03, true) + Vec3::new(-0.15, 0.0, 0.05);
        let tail = Vec3::new(TAIL_X - 0.1, fus_sec(TAIL_X).0 + 0.55, 0.0);
        let mut lamp = |m: &mut MeshBuilder, c: Vec3, r: f32, rgb: u32, nd: u32| {
            let mat = crate::geom::Mat::emit(rgb);
            m.add(&Piece::sphere(c, r, 8), mat, p(Part::Lights) | (nd << 16));
            lamps.push((c, [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8], nd));
        };
        lamp(&mut m, tip_l, 0.12, 0xff3030, node::NAV[0]);
        lamp(&mut m, tip_l * Vec3::new(1.0, 1.0, -1.0), 0.12, 0x30ff60, node::NAV[1]);
        lamp(&mut m, tail, 0.12, 0xffffff, node::NAV[2]);
        // beacony: górny na grzbiecie między drzwiami 1 a 2, dolny pod owiewką centropłata (rysunek Airbusa)
        for (c, n) in beacons() {
            fixture(&mut m, c, n, 0.13);
            lamp(&mut m, c, 0.13, 0xff2a1a, node::BEACON);
        }
        // strobo: na każdym końcu skrzydła z przodu (przy świetle pozycyjnym) i z tyłu, na ogonie jedno
        for c in [tip_l + Vec3::new(0.35, 0.0, 0.0), wing_pt(W_TIP + 0.1, 0.9, true) + Vec3::new(0.1, 0.0, 0.05)] {
            lamp(&mut m, c, 0.1, 0xe8f0ff, node::STROBE);
            lamp(&mut m, c * Vec3::new(1.0, 1.0, -1.0), 0.1, 0xe8f0ff, node::STROBE);
        }
        lamp(&mut m, tail + Vec3::new(0.05, -0.25, 0.0), 0.1, 0xe8f0ff, node::STROBE);
        for side in [1.0f32, -1.0] {
            lamp(&mut m, Surf::Wing.pt(4.2, 0.02, false) * Vec3::new(1.0, 1.0, side) + Vec3::new(-0.05, -0.05, 0.0), 0.13, 0xfff4dc, node::LANDING);
        }
        // oprawy płaskie w poszyciu: szklany klosz (zawsze) i świecąca szybka (tylko zapalona)
        let warm = 0xfff4dc;
        let mut wells = Vec::new();
        let mut flat = |m: &mut MeshBuilder, c: Vec3, n: Vec3, r: f32, nd: u32| {
            fixture(m, c, n, r);
            m.add(&Piece::cylinder(c + n * 0.012, n, r * 0.85, 0.004, 16), crate::geom::Mat::emit(warm), p(Part::Lights) | node::bits(nd));
            lamps.push((c + n * 0.03, [255, 244, 220], nd));
        };
        for side in [1.0f32, -1.0] {
            let mz = Vec3::new(1.0, 1.0, side);
            // reflektory skrzydła (wyżej) i silnika (niżej) na burcie przed skrzydłem
            for (c, n) in scan_lamps() {
                flat(&mut m, c * mz, n * mz, 0.07, node::SCAN);
            }
            // światła logo na górze statecznika poziomego przy kadłubie, świecą w górę na statecznik pionowy
            let (c, n) = logo_lamp();
            fixture(&mut m, c * mz, n * mz, 0.06);
            m.add_all(&Piece::cuboid(c * mz - n * 0.02, Vec3::new(0.12, 0.03, 0.05)), Mat::new(0xd3d8de, 0.45), p(Part::Lights));
            flat(&mut m, c * mz + n * 0.01, n * mz, 0.05, node::LOGO);
            // kamery kołowania: lampy na spodzie kadłuba przy podwoziu przednim i na owiewce przed wnękami głównymi
            for (c, n) in cam_lamps() {
                flat(&mut m, c * mz, n * mz, 0.05, node::TAXI_CAM);
            }
            // lampy (kopułki) we wnękach podwozia: przedniej jedna, w każdej głównej jedna
            for (c, n) in well_lamps() {
                if side < 0.0 && c.z.abs() < 1.0 {
                    continue;
                }
                fixture(&mut m, c * mz, n * mz, 0.07);
                m.add(&Piece::sphere(c * mz + n * 0.01, 0.055, 8), crate::geom::Mat::emit(warm), p(Part::Lights) | node::bits(node::WELL));
                wells.push((c * mz + n * 0.05, [255, 244, 220], node::WELL));
            }
        }
        // oświetlenie ładowni: lampa sufitowa i reflektor nad drzwiami (świeci na zewnątrz, w dół na płytę)
        for (c, n) in cargo_lamps() {
            flat(&mut m, c, n, 0.06, node::CARGO_FL);
        }
        lamps.extend(wells);
        // reflektory na goleni przedniej (szybki na węzłach – model/gear.rs): poświata
        for (c, nd) in [(crate::model::gear::TAXI_LAMP, node::TAXI), (crate::model::gear::TAKEOFF_LAMP[0], node::TAKEOFF), (crate::model::gear::TAKEOFF_LAMP[1], node::TAKEOFF), (crate::model::gear::TURNOFF_LAMP[0], node::TURNOFF), (crate::model::gear::TURNOFF_LAMP[1], node::TURNOFF)] {
            lamps.push((c, [255, 244, 220], nd));
        }

        // ---- wózek zasilania z płyty (GPU) przy nosie i turbina awaryjna RAT pod owiewką centropłata
        {
            let gp = node::GPU << 16;
            let c = crate::elec::gpu_pos();
            let body = Mat::new(0xe2e5e9, 0.45);
            let dark = Mat::new(0x2a2f35, 0.4);
            m.add_all(&Piece::cuboid(c + Vec3::new(0.0, 0.45, 0.0), Vec3::new(1.5, 0.12, 0.75)), dark, gp);
            m.add_all(&Piece::cuboid(c + Vec3::new(-0.2, 1.1, 0.0), Vec3::new(1.15, 0.55, 0.7)), body, gp);
            for k in 0..6 {
                let x = c.x - 1.1 + k as f32 * 0.3;
                m.add_all(&Piece::cuboid(Vec3::new(x, c.y + 1.15, c.z - 0.71), Vec3::new(0.06, 0.35, 0.01)), dark, gp);
            }
            m.add_all(&Piece::cuboid(c + Vec3::new(1.1, 1.0, 0.0), Vec3::new(0.25, 0.4, 0.55)), Mat::new(0xf1c40f, 0.45), gp);
            m.add(&Piece::tube(c + Vec3::new(1.5, 0.45, 0.0), c + Vec3::new(2.6, 0.35, 0.0), 0.04, 8), dark, gp);
            for (dx, dz) in [(-1.0f32, -0.75f32), (-1.0, 0.75), (1.0, -0.75), (1.0, 0.75)] {
                m.add(&Piece::cylinder(c + Vec3::new(dx, 0.3, dz), Vec3::Z, 0.3, 0.2, 18), TYRE, gp);
            }
            // bęben z kablem i kabel do gniazda pod nosem
            m.add(&Piece::cylinder(c + Vec3::new(1.1, 1.55, 0.0), Vec3::Z, 0.22, 0.5, 18), dark, gp);
            let sock = crate::elec::ext_socket();
            let a = c + Vec3::new(1.2, 1.4, 0.3);
            let mid = (a + sock) * 0.5 + Vec3::new(0.0, -1.2, 0.0);
            let pts: Vec<Vec3> = (0..=12).map(|k| {
                let u = k as f32 / 12.0;
                a * (1.0 - u) * (1.0 - u) + mid * 2.0 * u * (1.0 - u) + sock * u * u
            }).collect();
            for w in pts.windows(2) {
                m.add(&Piece::tube(w[0], w[1], 0.045, 8), Mat::new(0x111316, 0.2), gp);
            }
            // RAT (geometria w położeniu wysuniętym – ramię w dół, śmigło przodem)
            let rp = node::RAT << 16;
            let h = crate::elec::rat_hinge();
            let tip = h + Vec3::new(0.0, -crate::elec::RAT_L, 0.0);
            m.add(&Piece::tube(h, tip, 0.07, 12), STEEL, rp);
            m.add(&Piece::cylinder(tip + Vec3::new(0.05, 0.0, 0.0), Vec3::X, 0.13, 0.5, 18), Mat::new(0xd9dde2, 0.5), rp);
            m.add(&Piece::sphere(tip + Vec3::new(-0.24, 0.0, 0.0), 0.1, 10), Mat::new(0xd9dde2, 0.5), rp);
            for sgn in [1.0f32, -1.0] {
                m.add_all(&Piece::cuboid(tip + Vec3::new(-0.27, sgn * 0.36, 0.0), Vec3::new(0.015, 0.32, 0.05)), Mat::new(0x30353c, 0.4), rp);
            }
            // klapa schowka RAT w owiewce
            m.add_all(&Piece::cuboid(Vec3::new(crate::elec::RAT_X + 0.75, h.y - 0.04, crate::elec::RAT_Z), Vec3::new(0.8, 0.02, 0.2)), BELLY, p(Part::Fuselage));
        }

        // ---- czarne skrzynki: rejestratory w ogonie, nadajnik ELT z anteną, stół z rejestratorem przy ogonie
        {
            let orange = Mat::new(0xf26a1b, 0.55);
            let stripe = Mat::new(0xe8ecef, 0.8);
            for c in [crate::rec::FDR_P, crate::rec::CVR_P] {
                m.add_all(&Piece::cuboid(c, Vec3::new(0.25, 0.1, 0.16)), orange, p(Part::Fuselage));
                m.add(&Piece::cylinder(c + Vec3::new(-0.3, 0.0, 0.0), Vec3::X, 0.075, 0.12, 16), orange, p(Part::Fuselage));
                m.add(&Piece::cylinder(c + Vec3::new(-0.4, 0.0, 0.0), Vec3::X, 0.022, 0.1, 10), DARK, p(Part::Fuselage));
            }
            let ep = crate::rec::elt_p();
            m.add_all(&Piece::cuboid(ep, Vec3::new(0.16, 0.06, 0.08)), Mat::new(0xd4a017, 0.5), p(Part::Fuselage));
            let ant = crate::rec::elt_ant();
            m.add_all(&Piece::cuboid(ant + Vec3::new(0.0, 0.12, 0.0), Vec3::new(0.09, 0.12, 0.012)), Mat::new(0xeef1f4, 0.6), p(Part::Fuselage));
            // stół przy ogonie
            let tp = node::TABLE << 16;
            let tb = crate::rec::table();
            let top = crate::rec::top();
            let wood = Mat::new(0x8a6f4e, 0.35);
            m.add_all(&Piece::cuboid(Vec3::new(tb.x, top - 0.025, tb.z), Vec3::new(0.75, 0.025, 0.42)), wood, tp);
            for (dx, dz) in [(-0.68f32, -0.36f32), (-0.68, 0.36), (0.68, -0.36), (0.68, 0.36)] {
                m.add(&Piece::tube(Vec3::new(tb.x + dx, tb.y, tb.z + dz), Vec3::new(tb.x + dx, top - 0.05, tb.z + dz), 0.025, 8), STEEL, tp);
            }
            // rejestrator na stole: korpus z elektroniką, pokrywa, moduł pamięci z przodu (−x) i jego warstwy
            let b = crate::rec::bench();
            let bp = node::REC_BODY << 16;
            m.add_all(&Piece::cuboid(b + Vec3::new(0.05, 0.1, 0.0), Vec3::new(0.18, 0.1, 0.12)), orange, bp);
            m.add_all(&Piece::cuboid(b + Vec3::new(0.05, 0.1, 0.121), Vec3::new(0.15, 0.025, 0.002)), stripe, bp);
            for k in 0..3 {
                m.add_all(&Piece::cuboid(b + Vec3::new(0.0 + k as f32 * 0.07, 0.2, 0.0), Vec3::new(0.025, 0.004, 0.1)), Mat::new(0x1d6b3a, 0.4), bp);
            }
            m.add_all(&Piece::cuboid(b + Vec3::new(0.05, 0.004, 0.0), Vec3::new(0.24, 0.004, 0.16)), DARK, bp);
            m.add_all(&Piece::cuboid(b + Vec3::new(0.05, 0.207, 0.0), Vec3::new(0.185, 0.006, 0.125)), orange, p(Part::Fuselage) | (node::REC_LID << 16));
            let cx = b + Vec3::new(-0.2, 0.1, 0.0);
            m.add(&Piece::cylinder(cx, Vec3::X, 0.085, 0.16, 24), orange, p(Part::Fuselage) | (node::REC_SHELL << 16));
            m.add(&Piece::cylinder(cx, Vec3::X, 0.068, 0.13, 24), Mat::new(0xe5e7eb, 0.3), p(Part::Fuselage) | (node::REC_INS << 16));
            m.add(&Piece::cylinder(cx, Vec3::X, 0.05, 0.1, 20), Mat::new(0xf3e7b1, 0.4), p(Part::Fuselage) | (node::REC_WAX << 16));
            m.add_all(&Piece::cuboid(cx, Vec3::new(0.035, 0.004, 0.028)), Mat::new(0x1d6b3a, 0.5), p(Part::Fuselage) | (node::REC_BOARD << 16));
            m.add(&Piece::cylinder(cx + Vec3::new(-0.13, 0.0, 0.0), Vec3::X, 0.022, 0.1, 12), DARK, p(Part::Fuselage) | (node::REC_ULB << 16));
            // moduł pamięci na stanowisku prób
            let tq = crate::rec::test_p();
            m.add(&Piece::cylinder(tq + Vec3::new(0.0, 0.085, 0.0), Vec3::X, 0.085, 0.16, 24), orange, p(Part::Fuselage) | (node::REC_TEST << 16));
        }

        // ---- cysterna paliwowa pod prawym skrzydłem (widoczna tylko przy tankowaniu)
        {
            let tp = node::TRUCK << 16;
            let zc = -17.0;
            let g = GROUND;
            truck::build(&mut m, tp, g, zc);
            // wąż z platformy do złącza pod skrzydłem
            let coupler = Surf::Wing.pt(14.5, 0.25, false) * Vec3::new(1.0, 1.0, -1.0);
            m.add(&Piece::tube(Vec3::new(-2.0, g + 3.65, zc + 1.4), coupler + Vec3::new(0.0, -0.05, 0.0), 0.07, 10), Mat::new(0x1b1e22, 0.2), node::HOSE << 16);
            // przewód uziemiający
            m.add(&Piece::tube(Vec3::new(-0.4, g + 1.0, zc + 1.33), Vec3::new(0.2, g + 0.02, zc + 4.5), 0.02, 6), Mat::new(0x2ecc71, 0.3), node::HOSE << 16);
        }

        // ---- zawiasy powierzchni ruchomych
        let w = Surf::Wing;
        let up = Vec3::Y;
        let hinge = |sf: Surf, r0: f32, r1: f32, s: f32, mirror: bool| {
            let mz = |v: Vec3| if mirror { v * Vec3::new(1.0, 1.0, -1.0) } else { v };
            Hinge::new(mz(sf.mid(r0, s)), mz(sf.mid(r1, s)), mz(sf.pt((r0 + r1) / 2.0, 1.0, true)), up)
        };
        let hinge_up = |sf: Surf, r0: f32, r1: f32, s: f32, mirror: bool| {
            let mz = |v: Vec3| if mirror { v * Vec3::new(1.0, 1.0, -1.0) } else { v };
            Hinge::new(mz(sf.pt(r0, s, true)), mz(sf.pt(r1, s, true)), mz(sf.pt((r0 + r1) / 2.0, 0.775, true)), up)
        };
        // klapa na nisko opuszczonym zawiasie (dropped hinge, jak w A350): oś schowana w owiewkach ok. 0,35 m pod
        // skrzydłem – sam obrót przesuwa klapę do tyłu i w dół, otwierając szczelinę, bez osobnej szyny
        let flap_hinge = |r0: f32, r1: f32, mirror: bool| {
            let mz = |v: Vec3| if mirror { v * Vec3::new(1.0, 1.0, -1.0) } else { v };
            Hinge::new(mz(wing_lo(r0, 0.79, -0.35)), mz(wing_lo(r1, 0.79, -0.35)), mz(w.pt((r0 + r1) / 2.0, 1.0, true)), up)
        };
        let two = |f: &dyn Fn(bool) -> Hinge| [f(false), f(true)];
        let rudder = {
            let a = Surf::Vtp.mid(rud.0, 0.7);
            let b = Surf::Vtp.mid(rud.1, 0.7);
            let te = Surf::Vtp.pt((rud.0 + rud.1) / 2.0, 1.0, true);
            // „w dół” dla steru kierunku = w lewo (+z): krawędź spływu w lewo skręca nos w prawo… znak ustala `pose`
            Hinge::new(a, b, te, Vec3::Z)
        };
        Plane {
            mesh: m,
            ail: two(&|mr| hinge(w, ail.0, ail_mid, 0.75, mr)),
            ail_out: two(&|mr| hinge(w, ail_mid, ail.1, 0.75, mr)),
            spoil: [std::array::from_fn(|k| hinge_up(w, spoilers[k].0, spoilers[k].1, 0.64, false)), std::array::from_fn(|k| hinge_up(w, spoilers[k].0, spoilers[k].1, 0.64, true))],
            flap_in: two(&|mr| flap_hinge(flap_in.0, flap_in.1, mr)),
            flap_out: two(&|mr| flap_hinge(flap_out.0, flap_out.1, mr)),
            slat: two(&|mr| wing::slat_hinge(mr)),
            droop: two(&|mr| wing::droop_hinge(mr)),
            elev: two(&|mr| hinge(Surf::Htp, elev.0, elev.1, 0.72, mr)),
            rudder,
            engine: engine_origin(),
            lamps,
            lights: scene_lights(),
        }
    }

    /// Macierze węzłów dla stanu samolotu (`time` – sekundy, do obrotu wentylatora i mrugania świateł).
    pub fn pose(&self, st: &PlaneState, time: f32, _fan_angle: f32) -> [Mat4; node::COUNT] {
        let mut out = [Mat4::IDENTITY; node::COUNT];
        let d = |deg: f32| deg.to_radians();
        // cały samolot w locie obraca się wokół środka ciężkości
        let cg = st.pivot;
        let world = Mat4::from_translation(cg + Vec3::new(st.slide.0, st.lift, st.slide.1)) * Mat4::from_rotation_y(st.att_yaw) * Mat4::from_rotation_z(-st.att_pitch) * Mat4::from_rotation_x(-st.bank) * Mat4::from_translation(-cg);
        // statecznik poziomy przestawiany wokół osi na tylnym dźwigarze (trym); stery wysokości jadą razem z nim
        let pv = tail::ths_pivot();
        let ths = Mat4::from_translation(pv) * Mat4::from_rotation_z(st.trim) * Mat4::from_translation(-pv);
        let open = |m: Mat4| if st.tail_open { m } else { Mat4::from_scale(Vec3::ZERO) };
        out[node::HTP as usize] = ths;
        out[node::ELEV_ACT as usize] = open(ths);
        out[node::RUDDER_ACT as usize] = open(Mat4::IDENTITY);
        out[node::TAIL_MECH as usize] = open(Mat4::IDENTITY);
        // sloty: obrót wokół osi daleko za nimi (jak po łukowych szynach) – do przodu i w dół; nosek przy kadłubie
        // opada bez szczeliny; klapy na opuszczonym zawiasie: do tyłu i w dół
        for i in 0..2 {
            let f = st.flaps;
            out[node::SLAT[i] as usize] = self.slat[i].rot(0.26 * f.min(1.0));
            out[node::DROOP[i] as usize] = self.droop[i].rot(0.26 * f.min(1.0));
            out[node::FLAP_IN[i] as usize] = self.flap_in[i].rot(d(32.0) * f);
            out[node::FLAP_OUT[i] as usize] = self.flap_out[i].rot(d(32.0) * f);
            // przechylenie w prawo: lewe lotki w dół, prawe w górę; wewnętrzne lotki opadają razem z klapami
            // (skrzydło niesie więcej przy małej prędkości); po przyziemieniu z wysuniętymi spojlerami
            // wszystkie lotki idą w górę i pomagają „zgasić” siłę nośną
            let ail = if i == 0 { st.roll } else { -st.roll };
            let dump = if st.air < 0.5 { st.spoilers } else { 0.0 };
            out[node::AIL[i] as usize] = self.ail[i].rot(d(25.0) * ail + d(8.0) * f.min(1.0) - d(20.0) * dump);
            out[node::AIL_OUT[i] as usize] = self.ail_out[i].rot(d(25.0) * ail - d(20.0) * dump);
            // spojlery: jako hamulce aerodynamiczne i po przyziemieniu – wszystkie siedem; przy przechylaniu
            // pomagają lotkom tylko zewnętrzne (3–7) na skrzydle, które ma opaść
            let roll_spoiler = if i == 1 { st.roll.max(0.0) } else { (-st.roll).max(0.0) } * 0.5;
            for k in 0..7 {
                let sp = (st.spoilers + if k >= 2 { roll_spoiler } else { 0.0 }).min(1.0);
                // przy wysuniętych klapach spojlery lekko opadają i domykają szczelinę nad klapą
                let droop = 0.1 * f.min(1.0) * (1.0 - sp);
                out[node::SPOIL[i][k] as usize] = self.spoil[i][k].rot(d(-50.0) * sp + droop);
            }
            out[node::ELEV[i] as usize] = ths * self.elev[i].rot(d(-25.0) * st.pitch);
        }
        out[node::RUDDER as usize] = self.rudder.rot(d(30.0) * st.yaw);
        for k in 0..8 {
            let side = if k < 4 { 1.0 } else { -1.0 };
            let u = if k == 0 { st.door.max(st.doors[0]) } else { st.doors[k] };
            out[node::PAX_DOOR[k] as usize] = door_pose(PAX_DOORS[k % 4], side, u);
            let sk = st.slides[k];
            out[node::SLIDE[k] as usize] = if sk <= 0.002 {
                Mat4::from_scale(Vec3::ZERO)
            } else {
                let o = slide_sill(PAX_DOORS[k % 4], side);
                // zjeżdżalnia rozwija się od progu: na początku mały pakiet, potem pełna długość
                let sc = Vec3::new(if sk < 0.12 { 0.35 + 5.0 * sk } else { 1.0 }, sk.max(0.04), sk.max(0.04));
                Mat4::from_translation(o) * Mat4::from_scale(sc) * Mat4::from_translation(-o)
            };
        }
        let hg = radome_hinge();
        out[node::RADOME as usize] = Mat4::from_translation(hg) * Mat4::from_rotation_z(-95f32.to_radians() * smooth(0.0, 1.0, st.radome)) * Mat4::from_translation(-hg);
        out[node::ANTENNA as usize] = radar_rot(st.ant_az, st.ant_tilt);
        out[node::GPU as usize] = if st.gpu <= 0.0 { Mat4::from_scale(Vec3::ZERO) } else { Mat4::from_translation(Vec3::new(-14.0 * (1.0 - smooth(0.0, 1.0, st.gpu)), 0.0, 0.0)) };
        // czarne skrzynki na stole
        let rc = st.rec;
        let hide = Mat4::from_scale(Vec3::ZERO);
        let show = |on: f32, m: Mat4| if on > 0.001 { m } else { hide };
        let b = crate::rec::bench();
        let turn = Mat4::from_translation(b) * Mat4::from_rotation_y(std::f32::consts::PI * rc[4]) * Mat4::from_translation(-b);
        let rise = Mat4::from_translation(Vec3::new(0.0, 0.25 * (1.0 - smooth(0.0, 1.0, rc[0])), 0.0));
        let build = rc[5] < 0.5;
        out[node::TABLE as usize] = show(rc[0], Mat4::IDENTITY);
        out[node::REC_BODY as usize] = show(rc[0] * f32::from(build), turn * rise);
        out[node::REC_LID as usize] = show(rc[0] * f32::from(build), turn * rise * Mat4::from_translation(Vec3::new(0.0, 0.28 * rc[1], 0.06 * rc[1])));
        let ex = |d: f32| show(rc[0] * f32::from(build), turn * rise * Mat4::from_translation(Vec3::new(-d * rc[2], 0.0, 0.0)));
        out[node::REC_SHELL as usize] = ex(0.0);
        out[node::REC_INS as usize] = ex(0.2);
        out[node::REC_WAX as usize] = ex(0.38);
        out[node::REC_BOARD as usize] = ex(0.55);
        out[node::REC_ULB as usize] = show(rc[0] * f32::from(build), turn * rise * Mat4::from_translation(Vec3::new(-0.06 * rc[3], 0.0, 0.0)));
        out[node::REC_TEST as usize] = show(rc[5], Mat4::IDENTITY);
        crate::model::cockpit::pose(&mut out, &st.ck);
        crate::model::apu::pose(&mut out, st.apu[0], st.apu[1], st.apu[2]);
        out[node::FURNISH as usize] = if st.bare { Mat4::from_scale(Vec3::ZERO) } else { Mat4::IDENTITY };
        out[node::AIRCON as usize] = if st.aircon { Mat4::IDENTITY } else { Mat4::from_scale(Vec3::ZERO) };
        out[node::FIRE_CAN as usize] = if st.fire && !st.bare { Mat4::IDENTITY } else { Mat4::from_scale(Vec3::ZERO) };
        out[node::CAN_FULL as usize] = if st.fire || st.bare { Mat4::from_scale(Vec3::ZERO) } else { Mat4::IDENTITY };
        out[node::WING_PANEL as usize] = if st.wing_open { Mat4::from_scale(Vec3::ZERO) } else { Mat4::IDENTITY };
        {
            // swobodny spadek (przyspiesza), szarpnięcie na końcu przewodu i kilka gasnących podskoków; każda
            // maska spada tylko spod swojego pojemnika, a przewód rozwija się od pojemnika w dół
            use crate::model::cabin::{MASK_BIN_Y, MASK_HANG, MASK_PSU_Y};
            let hide = Mat4::from_scale(Vec3::ZERO);
            let s = st.masks;
            let f = if s < 0.45 { (s / 0.45).powi(2) } else { let u = (s - 0.45) / 0.55; 1.0 + 0.07 * (u * 3.0 * std::f32::consts::TAU).sin() * (1.0 - u).powi(2) };
            let tops = [MASK_BIN_Y, MASK_PSU_Y, crate::model::cabin::MASK_REST_Y];
            for (k, n) in [node::MASKS, node::MASKS_PSU, node::MASKS_REST].into_iter().enumerate() {
                let drop = tops[k] - MASK_HANG;
                out[n as usize] = if s <= 0.0 { hide } else { Mat4::from_translation(Vec3::new(0.0, drop * (1.0 - f), 0.0)) };
                let y0 = crate::model::cabin::FLOOR + tops[k];
                out[node::MASK_HOSE[k] as usize] = if s <= 0.0 { hide } else {
                    Mat4::from_translation(Vec3::Y * y0) * Mat4::from_scale(Vec3::new(1.0, f.max(0.02), 1.0)) * Mat4::from_translation(-Vec3::Y * y0)
                };
            }
            out[node::MASK_LIDS as usize] = if s <= 0.0 { hide } else { Mat4::IDENTITY };
        }
        let rh = crate::elec::rat_hinge();
        out[node::RAT as usize] = Mat4::from_translation(rh) * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2 * (1.0 - st.rat)) * Mat4::from_translation(-rh);
        out[node::TRUCK as usize] = if st.truck <= 0.0 { Mat4::from_scale(Vec3::ZERO) } else { Mat4::from_translation(Vec3::new(70.0 * (1.0 - smooth(0.0, 1.0, st.truck)), 0.0, 0.0)) };
        out[node::HOSE as usize] = if st.hose && st.truck > 0.99 { Mat4::IDENTITY } else { Mat4::from_scale(Vec3::ZERO) };
        crate::model::gear::pose(&mut out, &crate::model::gear::GearPose { up: st.gear_up, stroke: st.stroke, stroke_nose: st.stroke_nose, air: st.air, steer: st.steer, wheel: st.wheel, pins: st.air < 0.01 && st.gear_up < 0.01 && st.thrust < 0.05 && st.ground_v.iter().all(|v| v.abs() < 1e-3) });
        // światła: wyłączone = zerowa skala (znikają), błyski stroboskopów i obrotowego beaconu
        let off = Mat4::from_scale(Vec3::ZERO);
        let blink = |on: bool, period: f32, width: f32, phase: f32| on && ((time + phase) % period) < width;
        let lit = [
            (node::NAV[0], st.nav && st.nav_vis[0]),
            (node::NAV[1], st.nav && st.nav_vis[1]),
            (node::NAV[2], st.nav && st.nav_vis[2]),
            (node::BEACON, blink(st.beacon, 1.0, 0.18, 0.0)),
            (node::STROBE, blink(st.strobe, 1.2, 0.06, 0.3) || blink(st.strobe, 1.2, 0.06, 0.15)),
            (node::LANDING, st.landing),
            (node::TAXI, st.taxi),
            (node::LOGO, st.logo),
            (node::SCAN, st.scan),
            (node::TAKEOFF, st.takeoff && st.gear_up < 0.5),
            (node::TURNOFF, st.turnoff && st.gear_up < 0.5),
            (node::TAXI_CAM, st.taxi),
            (node::CARGO_FL, st.cargo_fl),
            (node::WELL, st.well),
            (node::CARGO_SKIN, !st.cargo_fl),
        ];
        for (n, on) in lit {
            if !on {
                out[n as usize] = off;
            }
        }
        if world != Mat4::IDENTITY {
            for m in out.iter_mut() {
                *m = world * *m;
            }
        }
        out
    }
}

/// Płaszczyzna napisów na burcie wokół `x0` (u – w prawo dla patrzącego z zewnątrz, v – wysokość y).
fn side_canvas(x0: f32, side: f32) -> impl Fn(f32, f32, f32) -> Vec3 {
    move |u, v, lift| side_pt(x0 + u * side, v, lift) * Vec3::new(1.0, 1.0, side)
}

/// Oznaczenia drzwi pasażerskich (na skrzydle drzwi, otwierają się z nim): wnęka klamki z kierunkami OPEN
/// i CLOSE, zielona linia położenia klamki i znak wyjścia, instrukcja otwierania, czerwone ostrzeżenie przed
/// otwieraniem przy ciśnieniu w kabinie i miejsce do pchania przy zamykaniu.
fn door_marks(m: &mut MeshBuilder, dx: f32, side: f32, part: u32) {
    use stencil::*;
    let at = side_canvas(dx, side);
    let mut c = Canvas { m, part, at: &at, lift: 0.0115 };
    let v2 = |u: f32, v: f32| Vec2::new(u, v);
    // wnęka klamki
    c.frame(GREY, v2(0.1, 0.0), v2(0.22, 0.14), 0.06, 0.014, 0.0);
    c.shape(BLACK, [-0.1, -0.06, 0.3, 0.06], 0.006, 0.0, &|u, v| {
        // klamka: belka zwężająca się od osi obrotu
        let t = ((u + 0.04) / 0.3).clamp(0.0, 1.0);
        (0.018 - 0.008 * t) - stencil_seg(v2(u, v), v2(-0.04, 0.0), v2(0.26, 0.0))
    });
    c.disc(GREY, v2(-0.04, 0.0), 0.026, 0.0, 0.001);
    c.arrow(GREEN, v2(0.0, 0.11), v2(0.27, 0.11), 0.007);
    c.text(BLACK, "OPEN", 0.12, 0.04, 0.018);
    c.text(BLACK, "CLOSE", 0.1, -0.1, 0.018);
    c.exit_sign(v2(-0.32, 0.05), 0.07, -1.0);
    // instrukcja otwierania (jak w dokumentacji Airbusa) i ostrzeżenie
    c.lines(BLACK, &["TO OPEN:", "1 - MAKE SURE THAT RESIDUAL CABIN-PRESSURE", "    WARNING LIGHT DOES NOT FLASH", "2 - PUSH FLAP TO GRASP HANDLE", "3 - LIFT HANDLE FULLY UP TO HORIZONTAL", "    POSITION (GREEN LINE)", "4 - PULL THE DOOR OUT AND MOVE IT FORWARD"], -0.42, -0.13, 0.016);
    // okienko pod klamką: czerwona lampka resztkowego ciśnienia w kabinie i lampka uzbrojonej zjeżdżalni
    // (świeci, gdy drzwi otwiera się z zewnątrz przy uzbrojonej zjeżdżalni – rozbraja się ona wtedy sama)
    c.disc(GREY, v2(0.2, -0.26), 0.07, 0.0, 0.002);
    c.disc(BLACK, v2(0.2, -0.26), 0.058, 0.0, 0.003);
    c.disc(RED, v2(0.175, -0.25), 0.022, 0.0, 0.004);
    c.plate(RED, v2(0.228, -0.275), v2(0.016, 0.024), 0.004, 0.004);
    c.text(BLACK, "RESIDUAL PRESS", 0.12, -0.36, 0.012);
    // mechaniczne wskaźniki zablokowania drzwi: płytka z dwoma okienkami (zielone – zamknięte)
    c.plate(GREY, v2(0.42, 0.12), v2(0.045, 0.1), 0.02, 0.002);
    for v in [0.06f32, 0.18] {
        c.disc(GREEN, v2(0.42, v), 0.014, 0.0, 0.004);
    }
    c.text(BLACK, "LOCKED", 0.37, -0.02, 0.012);
    c.text(RED, "DANGER", -0.42, -0.42, 0.032);
    c.lines(RED, &["DO NOT OPEN DOOR", "IF RED WARNING LIGHT IS FLASHING", "CABIN PRESSURIZED"], -0.42, -0.48, 0.02);
    // pchać tutaj (zamykanie od zewnątrz)
    c.text(BLACK, "PUSH HERE", -0.4, -0.78, 0.028);
    c.arrow(BLACK, v2(-0.04, -0.765), v2(0.3, -0.765), 0.022);
}

/// Oznaczenia przy drzwiach ładowni (prawa burta: panel sterowania drzwiami za nimi), przy drzwiach ładowni
/// luzem (lewa burta: drzwi otwierane ręcznie, instrukcja obok) i luk przedziału awioniki w spodzie za
/// wnęką podwozia przedniego (czerwona przerywana obwódka, śruby, ostrzeżenie).
fn hatch_marks(m: &mut MeshBuilder, part: u32) {
    use stencil::*;
    let v2 = |u: f32, v: f32| Vec2::new(u, v);
    let hw = crate::cy::CARGO_HW;
    for cx in crate::cy::CARGO_X {
        let at = side_canvas(cx, -1.0);
        let mut c = Canvas { m: &mut *m, part, at: &at, lift: 0.006 };
        let u0 = -hw - 0.75;
        c.lines(BLACK, &["DOOR CONTROL", "ACCESS PANEL"], u0, -2.25, 0.035);
        c.frame(BLACK, v2(u0 + 0.3, -2.62), v2(0.3, 0.2), 0.03, 0.012, 0.0);
        c.shape(GREEN, [u0 - 0.02, -2.9, u0 + 0.62, -2.84], 0.01, 0.0, &|u, v| 0.007 - stencil_seg(v2(u, v), v2(u0, -2.87), v2(u0 + 0.6, -2.87)));
        c.text(BLACK, "GRIP", u0 + 0.22, -2.98, 0.03);
        c.arrow(RED, v2(u0 + 0.16, -2.965), v2(u0 + 0.02, -2.965), 0.014);
    }
    {
        let at = side_canvas(NOSE_X + 56.89, 1.0);
        let mut c = Canvas { m: &mut *m, part, at: &at, lift: 0.006 };
        c.lines(BLACK, &["TO OPEN", "1. LIFT ACCESS PANEL AT GRIP", "2. LIFT CATCH AND PULL HANDLE", "3. SUPPORT DOOR BY HAND", "4. INSTALL DOOR SUPPORT ROD"], 0.6, -1.86, 0.02);
        c.lines(BLACK, &["TO CLOSE", "1. REMOVE AND STOW DOOR SUPPORT ROD", "2. LIFT DOOR UNTIL FLUSH", "3. PUSH ACCESS PANEL", "4. CLOSE ACCESS PANEL", "5. CHECK: HOOK LATCHES - LOCKED", "   CHECK: VENT PANEL - CLOSED"], 0.6, -2.08, 0.02);
    }
    // luk awioniki (czytany spod samolotu jak ostrzeżenie na drzwiach wnęki przedniej): u – do tyłu (+x),
    // v – w lewo (+z)
    let hx = NOSE_X + 6.54;
    let at = move |u: f32, v: f32, lift: f32| {
        let x = hx + u;
        let t = std::f32::consts::PI - fus_theta_z(x, v.abs());
        fus_pt(x, if v < 0.0 { -t } else { t }, lift)
    };
    let mut c = Canvas { m, part, at: &at, lift: 0.006 };
    c.frame(SEAM_MARK, v2(0.0, 0.0), v2(0.35, 0.3), 0.06, 0.016, 0.0);
    c.frame(RED, v2(0.0, 0.0), v2(0.47, 0.42), 0.08, 0.014, 0.05);
    for k in 0..8 {
        let a = k as f32 / 8.0 * std::f32::consts::TAU;
        c.disc(BLACK, v2(0.31 * a.cos(), 0.26 * a.sin()), 0.012, 0.0, 0.0);
    }
    c.warning(v2(-0.62, 0.3), 0.1);
    c.lines(RED, &["DO NOT REMOVE HATCH WHILE AVIONICS IS HOT", "DISCONNECT MAIN FANS ON", "MAINTENANCE STAND, REPLACE BOLTS AFTER MAINTENANCE"], -0.48, -0.56, 0.018);
}

fn stencil_seg(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    fus::seg_dist(p, a, b)
}

/// Rozpiętości spojlerów 1–7: dwa nad klapą wewnętrzną, pięć nad zewnętrzną (równe części).
fn spoiler_spans(flap_in: (f32, f32), flap_out: (f32, f32)) -> [(f32, f32); 7] {
    let split = |(a, b): (f32, f32), n: usize, k: usize| (a + (b - a) * k as f32 / n as f32, a + (b - a) * (k + 1) as f32 / n as f32);
    std::array::from_fn(|k| if k < 2 { split(flap_in, 2, k) } else { split(flap_out, 5, k - 2) })
}

/// Ruch drzwi 1L: najpierw lekko do środka i w górę (drzwi „korek” wychodzą z zaczepów), potem na
/// zewnątrz, a na końcu obrót do przodu, aż skrzydło drzwi oprze się o kadłub.
fn door_pose(x0: f32, side: f32, t: f32) -> Mat4 {
    if side < 0.0 {
        // prawa burta: odbicie lustrzane ruchu lewych drzwi
        let m = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
        return m * door_pose(x0, 1.0, t) * m;
    }
    let z0 = fus_sec(x0).2;
    let lift = smooth(0.0, 0.18, t);
    let out = smooth(0.15, 0.4, t);
    let swing = smooth(0.38, 1.0, t);
    let shift = Vec3::new(0.0, 0.05 * lift, -0.04 * lift * (1.0 - out) + 0.32 * out);
    let hinge = Vec3::new(x0 - DOOR_HW - 0.12, 0.0, z0 + 0.22);
    Mat4::from_translation(hinge) * Mat4::from_rotation_y((-168f32).to_radians() * swing) * Mat4::from_translation(-hinge) * Mat4::from_translation(shift)
}

/// Próg drzwi na burcie (początek zjeżdżalni).
pub fn slide_sill(dx: f32, side: f32) -> Vec3 {
    let z = side_pt(dx, DOOR_YB, 0.0).z;
    Vec3::new(dx, DOOR_YB - 0.03, side * (z + 0.05))
}

/// Punkt rozwiniętej zjeżdżalni: u – od progu (0) do końca na płycie (1), w – w poprzek (m).
pub fn slide_point(dx: f32, side: f32, u: f32, w: f32) -> Vec3 {
    let o = slide_sill(dx, side);
    let end = Vec3::new(dx + 0.6, GROUND + 0.4, o.z + side * 7.6);
    let p = o.lerp(end, u);
    // lekko wklęsła rampa, na końcu płaski odcinek wyhamowania
    let sag = (u * std::f32::consts::PI).sin() * 0.45;
    Vec3::new(p.x + w, p.y - sag + if u > 0.85 { (u - 0.85) * 2.0 } else { 0.0 }, p.z)
}

/// Zjeżdżalnia awaryjna: dwa tory z napompowanymi burtami, od progu drzwi do płyty (rysowana rozwinięta;
/// napełnianie – skala węzła od progu).
fn slide(m: &mut MeshBuilder, dx: f32, side: f32, part: u32) {
    let at = |u: f32, w: f32| slide_point(dx, side, u, w);
    let us: Vec<f32> = (0..=16).map(|i| i as f32 / 16.0).collect();
    let ws = [-0.95f32, -0.05, 0.05, 0.95];
    let bed = Piece::grid(&us, &ws, |u, w| at(u, w), None);
    m.add(&bed, Mat::new(0xf3d26a, 0.35), part);
    for w in [-1.05f32, 1.05, 0.0] {
        let r = if w == 0.0 { 0.08 } else { 0.22 };
        for k in 0..us.len() - 1 {
            m.add(&Piece::tube(at(us[k], w) + Vec3::Y * r * 0.6, at(us[k + 1], w) + Vec3::Y * r * 0.6, r, 12), Mat::new(0xf0b429, 0.45), part);
        }
    }
    m.add(&Piece::tube(at(1.0, -1.05) + Vec3::Y * 0.13, at(1.0, 1.05) + Vec3::Y * 0.13, 0.22, 12), Mat::new(0xf0b429, 0.45), part);
    m.add(&Piece::tube(at(0.0, -1.05) + Vec3::Y * 0.6, at(0.0, 1.05) + Vec3::Y * 0.6, 0.18, 12), Mat::new(0xf0b429, 0.45), part);
}

/// Okno kabiny (superelipsa) na burcie: środek (x, y), półosie, burta (+1 lewa, −1 prawa).
fn window(x: f32, y: f32, hx: f32, hy: f32, side: f32) -> Piece {
    let n = 28;
    let mut pos = vec![side_pt(x, y, 0.011) * Vec3::new(1.0, 1.0, side)];
    for k in 0..n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        let (c, s) = (a.cos(), a.sin());
        let e = 2.0 / 2.8;
        let px = x + hx * c.signum() * c.abs().powf(e);
        let py = y + hy * s.signum() * s.abs().powf(e);
        pos.push(side_pt(px, py, 0.011) * Vec3::new(1.0, 1.0, side));
    }
    let mut idx = Vec::new();
    for k in 0..n as u32 {
        idx.extend_from_slice(&[0, 1 + k, 1 + (k + 1) % n as u32]);
    }
    Piece { pos, idx, cols: None }
}

/// Obrys zaokrąglonego prostokąta w płaszczyźnie (x, y) burty, jako lista punktów.
fn round_rect(cx: f32, yb: f32, yt: f32, hw: f32, r: f32) -> Vec<[f32; 2]> {
    let mut pts = Vec::new();
    let corners = [(cx + hw - r, yt - r, 0.0f32), (cx - hw + r, yt - r, 90.0), (cx - hw + r, yb + r, 180.0), (cx + hw - r, yb + r, 270.0)];
    for (x, y, a0) in corners {
        for k in 0..=6 {
            let a = (a0 + k as f32 * 15.0).to_radians();
            pts.push([x + r * a.cos(), y + r * a.sin()]);
        }
    }
    pts
}

fn side_rect(cx: f32, yb: f32, yt: f32, hw: f32, r: f32, _w: f32, side: f32, out: f32) -> Piece {
    // siatka na prostokącie, punkty w narożnikach dociągnięte do zaokrąglenia
    let us: Vec<f32> = (0..=16).map(|i| cx - hw + 2.0 * hw * i as f32 / 16.0).collect();
    let vs: Vec<f32> = (0..=28).map(|j| yb + (yt - yb) * j as f32 / 28.0).collect();
    let g = Piece::grid(&us, &vs, |x, y| {
        let (ccx, ccy) = ((x - cx).abs().min(hw - r), ((y - (yb + yt) / 2.0).abs()).min((yt - yb) / 2.0 - r));
        let (dx, dy) = ((x - cx).abs() - ccx, (y - (yb + yt) / 2.0).abs() - ccy);
        let d = (dx * dx + dy * dy).sqrt();
        let (px, py) = if d > r && dx > 0.0 && dy > 0.0 { (ccx + dx * r / d, ccy + dy * r / d) } else { ((x - cx).abs(), (y - (yb + yt) / 2.0).abs()) };
        let (x2, y2) = (cx + px * (x - cx).signum(), (yb + yt) / 2.0 + py * (y - (yb + yt) / 2.0).signum());
        side_pt(x2, y2, out) * Vec3::new(1.0, 1.0, side)
    }, None);
    if side < 0.0 {
        // odbicie odwraca kolejność wierzchołków – ściana ma patrzeć na zewnątrz
        let mut g = g;
        for t in g.idx.chunks_mut(3) {
            t.swap(1, 2);
        }
        return g;
    }
    g
}

fn side_outline(cx: f32, yb: f32, yt: f32, hw: f32, r: f32, w: f32, side: f32) -> Piece {
    let a = round_rect(cx, yb - w / 2.0, yt + w / 2.0, hw + w / 2.0, r + w / 2.0);
    let b = round_rect(cx, yb + w / 2.0, yt - w / 2.0, hw - w / 2.0, r - w / 2.0);
    let mut pos = Vec::new();
    let mut idx = Vec::new();
    let n = a.len() as u32;
    for (pa, pb) in a.iter().zip(&b) {
        pos.push(side_pt(pa[0], pa[1], 0.009) * Vec3::new(1.0, 1.0, side));
        pos.push(side_pt(pb[0], pb[1], 0.009) * Vec3::new(1.0, 1.0, side));
    }
    for i in 0..n {
        let (o0, i0, o1, i1) = (2 * i, 2 * i + 1, 2 * ((i + 1) % n), 2 * ((i + 1) % n) + 1);
        idx.extend_from_slice(&[o0, i0, o1, o1, i0, i1]);
    }
    Piece { pos, idx, cols: None }
}

/// Wielokąt w płaszczyźnie parametrów powierzchni (u, v) → trójkąty dzielone 3× i rzutowane funkcją `f`.
/// Punkt wewnątrz wielokąta (płaskiego).
fn in_poly(pt: [f32; 2], poly: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > pt[1]) != (b[1] > pt[1]) && pt[0] < (b[0] - a[0]) * (pt[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn surface_patch(flat: &[[f32; 2]], f: impl Fn(f32, f32) -> Vec3) -> Piece {
    let tri = ear_clip(flat);
    let mut tris: Vec<[[f32; 2]; 3]> = tri.chunks(3).map(|t| [flat[t[0] as usize], flat[t[1] as usize], flat[t[2] as usize]]).collect();
    // dzielenie aż do boków ok. 6 cm – trójkąty idą za krzywizną poszycia
    let long = |t: &[[f32; 2]; 3]| (0..3).map(|i| { let (a, b) = (t[i], t[(i + 1) % 3]); ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt() }).fold(0.0f32, f32::max);
    for _ in 0..6 {
        if tris.iter().all(|t| long(t) < 0.06) {
            break;
        }
        let mut next = Vec::with_capacity(tris.len() * 4);
        for [a, b, c] in tris {
            let m = |p: [f32; 2], q: [f32; 2]| [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
            let (ab, bc, ca) = (m(a, b), m(b, c), m(c, a));
            next.extend_from_slice(&[[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]);
        }
        tris = next;
    }
    let mut pos = Vec::with_capacity(tris.len() * 3);
    for t in &tris {
        for q in t {
            pos.push(f(q[0], q[1]));
        }
    }
    let idx = (0..pos.len() as u32).collect();
    Piece { pos, idx, cols: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trim_tilts_whole_htp_with_elevators() {
        let p = Plane::build();
        let st = PlaneState { trim: 0.05, ..Default::default() };
        let pose = p.pose(&st, 0.0, 0.0);
        let le = Surf::Htp.pt(4.0, 0.0, true);
        let te = Surf::Htp.pt(4.0, 1.0, true);
        // krawędź natarcia w dół, ster wysokości (za osią) w górę – razem ze statecznikiem
        assert!(pose[node::HTP as usize].transform_point3(le).y < le.y - 0.05);
        assert!(pose[node::ELEV[0] as usize].transform_point3(te).y > te.y);
        // mechanizm schowany, dopóki usterzenie nie jest otwarte
        assert_eq!(pose[node::TAIL_MECH as usize].transform_point3(le), Vec3::ZERO);
    }

    #[test]
    fn engine_sits_under_wing() {
        let e = engine_origin();
        assert!((e.x - -6.789).abs() < 0.02 && (e.y - -3.651).abs() < 0.02 && e.z == 10.5, "{e:?}");
        // wlot gondoli (przód obrysu, 64 j. tablicowe) 25,78 m za nosem
        let lip = engine_mount(true).transform_point3(Vec3::new((64.0 - 480.0) * 0.009, 0.0, 0.0));
        assert!((lip.x - NOSE_X - 25.78).abs() < 0.03, "{lip:?}");
    }

    #[test]
    fn door_swings_forward_along_fuselage() {
        let c = Vec3::new(PAX_DOORS[0] + DOOR_HW, 0.0, fus_sec(PAX_DOORS[0]).2);
        let o = door_pose(PAX_DOORS[0], 1.0, 1.0).transform_point3(c);
        // tylna krawędź drzwi po otwarciu: przed otworem i odsunięta od burty
        assert!(o.x < PAX_DOORS[0] - DOOR_HW && o.z > c.z, "{c:?} → {o:?}");
        assert!(door_pose(PAX_DOORS[0], 1.0, 0.0).transform_point3(c).distance(c) < 1e-4);
    }

    #[test]
    fn wing_bends_up_symmetrically() {
        let d = 2.0;
        let root = Vec3::new(0.0, -1.5, 2.5);
        assert_eq!(flex_mat(root.z, d).transform_point3(root), root);
        let tip = Surf::Wing.pt(W_TIP, 0.5, true);
        let up = flex_mat(tip.z, d).transform_point3(tip);
        assert!((up.y - tip.y - d).abs() < 0.05, "{tip:?} → {up:?}");
        let tr = tip * Vec3::new(1.0, 1.0, -1.0);
        let ur = flex_mat(tr.z, d).transform_point3(tr);
        assert!((ur * Vec3::new(1.0, 1.0, -1.0)).distance(up) < 1e-4);
        // winglet obraca się do środka razem z końcem skrzydła, nie odrywa się od niego
        let wl = Surf::Wing.pt(W_REND - 0.1, 0.5, true);
        let wm = flex_mat(wl.z, d).transform_point3(wl);
        assert!(wm.y > wl.y + d && wm.z < wl.z, "{wl:?} → {wm:?}");
    }

    #[test]
    fn spoilers_by_function() {
        let p = Plane::build();
        let sp = spoiler_spans((3.4, 10.25), (11.0, 21.6));
        let probe = |m: &[Mat4; node::COUNT], side: usize, k: usize| {
            let (a, b) = sp[k];
            let mut q = Surf::Wing.pt((a + b) / 2.0, 0.77, true);
            if side == 1 {
                q.z = -q.z;
            }
            m[node::SPOIL[side][k] as usize].transform_point3(q).y - q.y
        };
        // hamulce aerodynamiczne w locie: wszystkie siedem w górę na obu skrzydłach
        let m = p.pose(&PlaneState { spoilers: 1.0, air: 1.0, ..Default::default() }, 0.0, 0.0);
        for side in 0..2 {
            for k in 0..7 {
                assert!(probe(&m, side, k) > 0.05, "{side} {k}");
            }
        }
        // przechylenie w prawo: na prawym skrzydle tylko spojlery 3–7
        let m = p.pose(&PlaneState { roll: 1.0, air: 1.0, ..Default::default() }, 0.0, 0.0);
        for k in 0..7 {
            assert_eq!(probe(&m, 1, k) > 0.05, k >= 2, "{k}");
            assert!(probe(&m, 0, k) < 0.01);
        }
    }

    #[test]
    fn builds_and_poses() {
        let p = Plane::build();
        assert!(p.mesh.verts.len() > 50_000);
        assert!(p.mesh.idx.iter().all(|&i| (i as usize) < p.mesh.verts.len()));
        let st = PlaneState { flaps: 1.0, gear_up: 1.0, roll: 0.5, ..Default::default() };
        let m = p.pose(&st, 0.0, 0.0);
        // lewa klapa po wysunięciu (obrót wokół zawiasu pod skrzydłem): krawędź spływu niżej,
        // a przód klapy odsuwa się do tyłu – otwiera się szczelina
        let te = Surf::Wing.pt(15.0, 1.0, true);
        let moved = m[node::FLAP_OUT[0] as usize].transform_point3(te);
        assert!(moved.y < te.y - 0.3, "{te:?} → {moved:?}");
        let le = Surf::Wing.pt(15.0, 0.82, true);
        let le_moved = m[node::FLAP_OUT[0] as usize].transform_point3(le);
        assert!(le_moved.x > le.x + 0.1, "{le:?} → {le_moved:?}");
        // slot po wysunięciu: do przodu i w dół; nosek przy kadłubie tylko opada
        let nose = Surf::Wing.pt(20.0, 0.0, true);
        let sn = m[node::SLAT[0] as usize].transform_point3(nose);
        assert!(sn.x < nose.x - 0.1 && sn.y < nose.y - 0.1, "{nose:?} → {sn:?}");
        let dn = Surf::Wing.pt(6.0, 0.0, true);
        let dm = m[node::DROOP[0] as usize].transform_point3(dn);
        assert!(dm.y < dn.y - 0.1, "{dn:?} → {dm:?}");
        // prawa klapa symetrycznie
        let ter = te * Vec3::new(1.0, 1.0, -1.0);
        let mr = m[node::FLAP_OUT[1] as usize].transform_point3(ter);
        assert!((mr.y - moved.y).abs() < 1e-3);
        // przechylenie w prawo: lewa lotka w dół, prawa w górę
        let a = Surf::Wing.pt(25.0, 1.0, true);
        assert!(m[node::AIL[0] as usize].transform_point3(a).y < a.y);
        let ar = a * Vec3::new(1.0, 1.0, -1.0);
        assert!(m[node::AIL[1] as usize].transform_point3(ar).y > ar.y);
        // schowane podwozie: koła wysoko nad ziemią i bliżej osi samolotu
        let wheel = Vec3::new(1.3, GROUND + 0.2, crate::model::gear::MZ);
        let w = m[node::MAIN_GEAR[0] as usize].transform_point3(wheel);
        assert!(w.y > -4.5 && w.z.abs() < 4.0, "{w:?}");
        let n = m[node::NOSE_GEAR as usize].transform_point3(Vec3::new(-31.4, GROUND + 0.2, 0.0));
        assert!(n.y > -4.5, "{n:?}");
    }
}
