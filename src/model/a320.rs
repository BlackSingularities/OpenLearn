//! Airbus A320ceo (CFM56-5B, wingtip fence) – model budowany z równań. Jeden zestaw domyślny we wszystkich
//! modułach; pozostałe warianty rodziny (A318, A319, A321, V2500, neo) pokaże osobny moduł wariantów.
//!
//! Etap 1 przejścia z A350: tylko szkic kadłuba ze zgrubnych wymiarów (długość 37,57 m, przekrój 3,95 × 4,14 m),
//! żeby fundament programu miał co pokazać. Prawdziwa geometria – kadłub, skrzydło, usterzenie, gondole,
//! podwozie – powstaje w następnych etapach według dokumentacji lotniskowej Airbusa (Aircraft Characteristics).
//!
//! Układ: x – od nosa do ogona, y – w górę, z – w lewo (lewe skrzydło +z), metry.

use glam::{Mat4, Vec3};

use crate::geom::{Mat, MeshBuilder, Piece, F_SKIN};

/// Płyta postojowa (szkic: spód kadłuba ok. 1,7 m nad ziemią).
pub const GROUND: f32 = -3.8;
pub const NOSE_X: f32 = -18.0;
pub const TAIL_X: f32 = NOSE_X + 37.57;
/// Połowa szerokości i połowa wysokości przekroju walcowej części kadłuba.
const HALF_W: f32 = 3.95 / 2.0;
const HALF_H: f32 = 4.14 / 2.0;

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
}

/* ------------------------------------------------------------------ węzły */

/// Węzły (osobne macierze w shaderze). 0 – część nieruchoma.
pub mod node {
    pub const STATIC: u32 = 0;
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
        }
    }
}

impl PlaneState {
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
        go(&mut self.gear_up, to.gear_up);
        go(&mut self.thrust, to.thrust);
        go(&mut self.door, to.door);
        go(&mut self.air, to.air);
        go(&mut self.bank, to.bank);
        go(&mut self.att_pitch, to.att_pitch);
        go(&mut self.att_yaw, to.att_yaw);
        self.pivot = to.pivot;
        self.nav = to.nav;
        self.beacon = to.beacon;
        self.strobe = to.strobe;
        self.landing = to.landing;
        self.taxi = to.taxi;
    }
}

/* ------------------------------------------------------------------ model */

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

/// Gotowy model: siatka i dane do animacji węzłów.
pub struct Plane {
    pub mesh: MeshBuilder,
    /// Położenia świateł (do poświaty rysowanej nad obrazem): punkt, kolor, węzeł.
    pub lamps: Vec<(Vec3, [u8; 3], u32)>,
    /// Źródła światła oświetlające scenę, w układzie swojego węzła.
    pub lights: Vec<Light>,
}

/// Przekrój kadłuba w miejscu `x`: środek (wysokość osi) i półosie (szerokość, wysokość). Szkic etapu 1.
fn fus_sec(x: f32) -> (f32, f32, f32) {
    let nose = 6.0;
    let tail = 11.0;
    let u = x - NOSE_X;
    if u < nose {
        // nos: owal zaokrąglony jak elipsoida, oś lekko poniżej osi kadłuba
        let s = (u / nose).clamp(0.0, 1.0);
        let k = (1.0 - (1.0 - s).powi(2)).sqrt();
        (-0.35 * (1.0 - s), HALF_W * k, HALF_H * k)
    } else if x > TAIL_X - tail {
        // stożek ogonowy: spód unosi się, góra zostaje prawie prosta
        let s = ((x - (TAIL_X - tail)) / tail).clamp(0.0, 1.0);
        let k = 1.0 - 0.9 * s.powf(1.3);
        (1.2 * s.powf(1.4), HALF_W * k, HALF_H * k)
    } else {
        (0.0, HALF_W, HALF_H)
    }
}

impl Plane {
    pub fn build() -> Self {
        let mut mesh = MeshBuilder::default();
        let seg = 48;
        let n = 120;
        let rows: Vec<Vec<Vec3>> = (0..=n)
            .map(|i| {
                let x = NOSE_X + (TAIL_X - NOSE_X) * i as f32 / n as f32;
                let (cy, a, b) = fus_sec(x);
                (0..seg)
                    .map(|k| {
                        let t = k as f32 / seg as f32 * std::f32::consts::TAU;
                        Vec3::new(x, cy + b.max(1e-3) * t.cos(), a.max(1e-3) * t.sin())
                    })
                    .collect()
            })
            .collect();
        mesh.add(&Piece::loft(&rows, true), Mat::new(0xf2f3f5, 0.55), Part::Fuselage.id() | F_SKIN);
        Self { mesh, lamps: Vec::new(), lights: Vec::new() }
    }

    /// Położenie węzłów w bieżącym stanie (na razie tylko cały samolot).
    pub fn pose(&self, st: &PlaneState, _time: f32) -> [Mat4; node::COUNT] {
        let mut out = [Mat4::IDENTITY; node::COUNT];
        let cg = st.pivot;
        let world = Mat4::from_translation(cg) * Mat4::from_rotation_y(st.att_yaw) * Mat4::from_rotation_z(-st.att_pitch) * Mat4::from_rotation_x(-st.bank) * Mat4::from_translation(-cg);
        out[node::STATIC as usize] = world;
        out[node::WORLD as usize] = world;
        out
    }
}
