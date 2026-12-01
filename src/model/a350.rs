//! Airbus A350-1000 budowany z równań: kadłub z przekrojów superelipsy, skrzydło z profilu nadkrytycznego
//! na stacjach rozpiętości, usterzenie, gondole z tablic obrysu, podwozie i światła. Powierzchnie ruchome
//! (sloty, klapy, spojlery, lotki, stery, wentylatory, podwozie) są osobnymi węzłami z zawiasami –
//! ich położenie liczy `Plane::pose` z bieżącego stanu samolotu.
//!
//! Układ: x – od nosa do ogona (nos ok. −36,9 m), y – w górę, z – w lewo (lewe skrzydło +z), metry.

use glam::{Mat4, Quat, Vec3};

use crate::geom::{ear_clip, lerp_table, lin, refine, smooth, Mat, MeshBuilder, Piece};

pub const GROUND: f32 = -6.13;
/// Wstawki kadłuba wersji -1000 względem -900 (przed i za skrzydłem).
const PF: f32 = 3.5;
const PA: f32 = 3.49;
/// Oś kadłuba leży 0,67 m poniżej osi układu (prześwity wg dokumentacji lotniskowej Airbusa).
pub const FUS_DY: f32 = -0.67;
pub const NOSE_X: f32 = -33.4 - PF;
pub const TAIL_X: f32 = 33.4 + PA;
const RADOME_X: f32 = -35.5;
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
    pub const AIL: [u32; 2] = [1, 2];
    pub const FLAP_IN: [u32; 2] = [3, 4];
    pub const FLAP_OUT: [u32; 2] = [5, 6];
    pub const SLAT: [u32; 2] = [7, 8];
    pub const SPOIL_IN: [u32; 2] = [9, 10];
    pub const SPOIL_OUT: [u32; 2] = [11, 12];
    pub const ELEV: [u32; 2] = [13, 14];
    pub const RUDDER: u32 = 15;
    pub const FAN: [u32; 2] = [16, 17];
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
    pub const COUNT: usize = 30;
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
}

impl Default for PlaneState {
    fn default() -> Self {
        Self { flaps: 0.0, spoilers: 0.0, roll: 0.0, pitch: 0.0, yaw: 0.0, gear_up: 0.0, thrust: 0.0, nav: false, beacon: false, strobe: false, landing: false, taxi: false, air: 0.0, bank: 0.0, att_pitch: 0.0, att_yaw: 0.0, door: 0.0, truck: 0.0, hose: false }
    }
}

impl PlaneState {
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
        self.nav = to.nav;
        self.beacon = to.beacon;
        self.strobe = to.strobe;
        self.landing = to.landing;
        self.taxi = to.taxi;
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

/// Gotowy model: siatka i dane do animacji węzłów.
pub struct Plane {
    pub mesh: MeshBuilder,
    ail: [Hinge; 2],
    flap_in: [Hinge; 2],
    flap_out: [Hinge; 2],
    slat: [Hinge; 2],
    spoil_in: [Hinge; 2],
    spoil_out: [Hinge; 2],
    elev: [Hinge; 2],
    rudder: Hinge,
    /// Oś lewego silnika (prawy – odbicie).
    pub engine: Vec3,
    main_pivot: [Vec3; 2],
    nose_pivot: Vec3,
    /// Położenia świateł (do poświaty rysowanej nad obrazem): punkt, kolor, węzeł.
    pub lamps: Vec<(Vec3, [u8; 3], u32)>,
}

/* ------------------------------------------------------------------ kadłub */

fn sec900(x: f32) -> (f32, f32, f32) {
    if x < -24.5 {
        let u = ((x + 33.4) / 8.9).max(0.0);
        let tip = -1.4;
        let top = tip + (3.05 - tip) * (1.0 - (1.0 - u).powf(2.9)).max(0.0).powf(1.05);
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

/// Przekrój kadłuba w x: środek yc, półwysokość h, półszerokość w.
pub fn fus_sec(x: f32) -> (f32, f32, f32) {
    let s = sec900(if x < -24.5 - PF { x + PF } else if x > 6.0 + PA { x - PA } else { 0.0 });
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

/// Kąt θ, pod którym lewa burta w x ma wysokość y.
fn fus_theta(x: f32, y: f32) -> f32 {
    let (mut a, mut b) = (0.0f32, std::f32::consts::PI);
    for _ in 0..30 {
        let m = (a + b) / 2.0;
        if fus_pt(x, m, 0.0).y > y { a = m } else { b = m }
    }
    (a + b) / 2.0
}

/// Kąt θ (górna połowa), pod którym burta w x jest odsunięta od osi o z.
fn fus_theta_z(x: f32, z: f32) -> f32 {
    let (mut a, mut b) = (0.0f32, std::f32::consts::FRAC_PI_2);
    for _ in 0..30 {
        let m = (a + b) / 2.0;
        if fus_pt(x, m, 0.0).z < z { a = m } else { b = m }
    }
    (a + b) / 2.0
}

/// Punkt na lewej burcie o wysokości y (do okien i drzwi), odsunięty o `out`.
fn side_pt(x: f32, y: f32, out: f32) -> Vec3 {
    fus_pt(x, fus_theta(x, y), out)
}

/// Promień przeliczający kąt θ na metry łuku w rejonie kokpitu.
const CK_R: f32 = 2.6;

/// Obrys czarnej „maski” szyb kokpitu (lewa połowa): [odległość od czubka nosa, odsunięcie od osi], m.
const CK_MASK: &[[f32; 2]] = &[[1.529, 0.0], [1.551, 0.118], [1.611, 0.344], [1.709, 0.498], [1.875, 0.715], [2.172, 0.987], [2.273, 1.118], [2.696, 1.493], [2.846, 1.578], [3.002, 1.649], [3.426, 1.783], [3.54, 1.809], [3.655, 1.821], [3.712, 1.809], [3.739, 1.782], [3.721, 1.741], [3.692, 1.61], [3.594, 1.521], [3.373, 1.354], [3.25, 1.226], [3.01, 1.041], [2.851, 0.886], [2.518, 0.43], [2.391, 0.077], [2.378, 0.0]];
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

/// Drzwi pasażerskie: środki (x), półszerokość, dół i góra (y).
pub const PAX_DOORS: [f32; 4] = [-26.9 - PF, -16.4, 7.4, 18.6 + PA];
const DOOR_HW: f32 = 0.535;
const DOOR_YB: f32 = -1.03;
const DOOR_YT: f32 = 0.95;
const WIN_Y: f32 = 0.05;

/// Owiewka centropłata (brzuch między skrzydłami).
fn fair_sec(x: f32) -> (f32, f32, f32) {
    let b = smooth(-14.5, -8.5, x) * (1.0 - smooth(3.5, 9.5, x));
    (-2.05 - 0.75 * b, 0.95 + 0.6 * b, 1.6 + 1.75 * b)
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
const W_DIH_TAN: f32 = 0.0963;
pub const W_TIP: f32 = 30.4;
pub const W_ENG: f32 = 10.6;
const W_WL: f32 = 4.24;
const W_WL_R: f32 = 1.5;
const W_WL_A: f32 = 1.361;
pub const W_REND: f32 = W_TIP + W_WL;
const HTP_TIP: f32 = 9.45;
const VTP_TIP: f32 = 10.92;

fn w_le(z: f32) -> f32 {
    -9.6 + 0.675 * (z - W_SIDE)
}
fn w_te(z: f32) -> f32 {
    let ext = 0.8 * (1.0 - ((z - W_SIDE) / (W_TIP - W_SIDE)).clamp(0.0, 1.0));
    (if z <= W_ENG { 4.0 + (z - W_SIDE) / (W_ENG - W_SIDE) } else { 5.0 + 0.3275 * (z - W_ENG) }) + ext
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
                let u = q / W_WL;
                let c0 = w_te(W_TIP) - w_le(W_TIP);
                Station { x: w_le(W_TIP) + 1.75 * u.powf(1.35), y, z, c: c0 - 1.6 * u.powf(0.9), t: 0.09, n: Vec3::new(0.0, a.cos(), -a.sin()), inc: (-1.8f32).to_radians() }
            }
            Surf::Htp => {
                let u = ((r - 1.0) / 8.45).max(0.0);
                Station { x: 24.4 + PA + 0.7 * (r - 1.0), y: 0.85 + 0.105 * (r - 1.0), z: r, c: 6.6 - 4.3 * u, t: 0.1 - 0.012 * u, n: Vec3::new(0.0, 0.995, -0.104), inc: 0.0 }
            }
            Surf::Vtp => {
                let u = ((r - 1.6) / 9.32).max(0.0);
                Station { x: 16.3 + PA + 1.43 * (r - 1.6), y: r, z: 0.0, c: 11.6 - 8.2 * u, t: 0.11 - 0.02 * u, n: Vec3::Z, inc: 0.0 }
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
const NAC_OUT: [(f32, f32); 11] = [(64.0, 176.0), (78.0, 183.0), (100.0, 189.0), (150.0, 193.0), (220.0, 194.0), (300.0, 190.0), (380.0, 181.0), (450.0, 168.0), (520.0, 152.0), (570.0, 140.0), (600.0, 131.0)];
const NAC_IN: [(f32, f32); 10] = [(64.0, 150.0), (82.0, 151.0), (110.0, 157.0), (140.0, 166.0), (175.0, 168.0), (230.0, 161.0), (320.0, 153.0), (420.0, 143.0), (520.0, 135.0), (600.0, 129.0)];
const COWL: [(f32, f32); 10] = [(196.0, 80.0), (210.0, 88.0), (270.0, 102.0), (430.0, 103.0), (545.0, 99.0), (600.0, 95.0), (650.0, 90.0), (700.0, 82.0), (740.0, 72.0), (765.0, 64.0)];
const PLUG: [(f32, f32); 8] = [(690.0, 40.0), (740.0, 44.0), (765.0, 46.0), (800.0, 44.0), (840.0, 37.0), (880.0, 26.0), (915.0, 12.0), (945.0, 0.0)];
/// Jednostki tablic → jednostki modelu silnika (setne części i przesunięcie osi).
fn ax(x: f32) -> f32 {
    x / 100.0 - 4.4
}

/// Oś lewego silnika w samolocie (pylon sięga do spodu skrzydła 2,4 j. nad osią).
pub fn engine_origin() -> Vec3 {
    let low = Surf::Wing.pt(W_ENG, 0.35, false).y;
    Vec3::new(w_le(W_ENG) - 0.6 * ENG_K, low - 2.4 * ENG_K, W_ENG)
}

/* ------------------------------------------------------------------ materiały */

const PAINT: Mat = Mat::new(0xeef1f4, 0.62);
const BELLY: Mat = Mat::new(0xd6dadf, 0.45);
const WING: Mat = Mat::new(0xd3d8de, 0.45);
const WING_MOV: Mat = Mat::new(0xc3c9d0, 0.4);
const RADOME: Mat = Mat::new(0xdfe3e7, 0.5);
const MASK: Mat = Mat::new(0x14171b, 0.55);
const GLASS: Mat = Mat::glass(0x0d1a26);
const WINDOW: Mat = Mat::new(0x1d2a39, 0.92);
const SEAM: Mat = Mat::new(0x8e969f, 0.2);
const DARK: Mat = Mat::metal(0x3d434b, 0.45);
const STEEL: Mat = Mat::metal(0xa4adb7, 0.7);
const CHROME: Mat = Mat::metal(0xe6ebf0, 0.86);
const TYRE: Mat = Mat::new(0x1b1e22, 0.12);
const TITAN: Mat = Mat::metal(0x7f8790, 0.6);
const CORE: Mat = Mat::metal(0x9aa1a9, 0.5);
const NOZZLE: Mat = Mat::metal(0x5e646b, 0.4);
const DUCT: Mat = Mat::new(0x4b525a, 0.3);
const COMBUSTOR: Mat = Mat::metal(0xb5653d, 0.45);
const TURBINE: Mat = Mat::metal(0xc2a24e, 0.55);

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
        m.add(&Piece::grid(&refine(&[NOSE_X, RADOME_X], 0.08), &th_coarse, surf, None), RADOME, p(Part::Radar));

        let mask = ck_poly(CK_MASK);
        let panes: Vec<Vec<[f32; 2]>> = CK_PANES.iter().map(|pp| ck_poly(pp)).collect();
        let nose_x = refine(&[RADOME_X, NOSE_X + 3.9, -30.5], 0.035);
        m.add(&Piece::grid(&nose_x, &th_dense, surf, None), PAINT, p(Part::Fuselage));
        // czarna maska wokół szyb: gładka nakładka na poszyciu (obie burty)
        for side in [1.0f32, -1.0] {
            m.add(&surface_patch(&mask, |x, a| fus_pt(x, side * a / CK_R, 0.002)), MASK, p(Part::Cockpit));
        }
        // szyby kokpitu: wielokąt rozpięty na poszyciu (podzielony, żeby szedł za krzywizną)
        for pane in &panes {
            for side in [1.0f32, -1.0] {
                let g = surface_patch(pane, |x, a| fus_pt(x, side * a / CK_R, 0.009));
                m.add(&g, GLASS, p(Part::Cockpit));
            }
        }

        let body_x = refine(&[-30.5, -15.0, 6.0 + PA, 33.6], 0.45);
        m.add(&Piece::grid(&body_x, &th_coarse, surf, None), PAINT, p(Part::Fuselage));
        let cone_x = refine(&[33.6, TAIL_X], 0.2);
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
                (0..48).map(|k| {
                    let a = k as f32 / 48.0 * tau;
                    Vec3::new(x, yc + h * se(a.cos(), 2.6), w * se(a.sin(), 2.6))
                }).collect()
            })
            .collect();
        m.add(&Piece::loft(&rows, true), BELLY, p(Part::Fuselage));

        // okna kabiny (obie burty) – poza drzwiami
        let mut x = -28.9;
        while x < 21.6 {
            if PAX_DOORS.iter().all(|d| (x - d).abs() > 1.0) {
                for side in [1.0f32, -1.0] {
                    m.add(&window(x, WIN_Y, 0.16, 0.235, side), WINDOW, p(Part::Fuselage));
                }
            }
            x += 0.533;
        }
        // drzwi pasażerskie: wypełnienie (klikalne), obrys i okienko
        for (i, &dx) in PAX_DOORS.iter().enumerate() {
            for side in [1.0f32, -1.0] {
                // drzwi 1L otwierają się: osobny węzeł, a pod nimi ciemny otwór w kadłubie
                let nd = if i == 0 && side > 0.0 { node::DOOR << 16 } else { 0 };
                if nd != 0 {
                    m.add(&side_rect(dx, DOOR_YB, DOOR_YT, DOOR_HW, 0.2, 0.0, side, 0.004), Mat::new(0x0c0e12, 0.1), p(Part::Doors));
                    // grubość skrzydła drzwi: druga warstwa od środka
                    m.add(&side_rect(dx, DOOR_YB + 0.02, DOOR_YT - 0.02, DOOR_HW - 0.02, 0.18, 0.0, side, -0.09), Mat::new(0xd9d4c8, 0.3), p(Part::Doors) | nd);
                }
                m.add(&side_rect(dx, DOOR_YB, DOOR_YT, DOOR_HW, 0.2, 0.0, side, 0.007), PAINT, p(Part::Doors) | nd);
                m.add(&side_outline(dx, DOOR_YB, DOOR_YT, DOOR_HW, 0.2, 0.028, side), SEAM, p(Part::Doors) | nd);
                m.add(&window(dx, 0.35, 0.12, 0.17, side), WINDOW, p(Part::Doors) | nd);
            }
        }
        // drzwi ładowni (prawa burta)
        for dx in [-19.6f32, 10.6] {
            m.add(&side_outline(dx, -3.06, -1.36, 1.35, 0.12, 0.025, -1.0), SEAM, p(Part::Fuselage));
        }

        // ---- skrzydła z mechanizacją (lewe + odbicie)
        let slat_span = (11.9, 29.8);
        let droop = (3.4, 9.3);
        let flap_in = (3.4, 10.25);
        let flap_out = (11.0, 21.6);
        let ail = (21.8, 29.6);
        let breaks = [1.2, 3.4, 9.3, 10.25, 11.0, 11.9, 21.6, 21.8, 29.6, 29.8, W_TIP];
        let inside = |r: f32, (a, b): (f32, f32)| r > a && r < b;
        let add_wing = |m: &mut MeshBuilder, piece: Piece, mat: Mat, nd: [u32; 2]| {
            m.add(&piece, mat, p(Part::Wing) | (nd[0] << 16));
            m.add(&piece.mirrored_z(), mat, p(Part::Wing) | (nd[1] << 16));
        };
        for w in breaks.windows(2) {
            let (r0, r1) = (w[0], w[1]);
            let rm = (r0 + r1) / 2.0;
            let le_mov = inside(rm, slat_span) || inside(rm, droop);
            let s_le = if inside(rm, slat_span) { 0.12 } else if inside(rm, droop) { 0.1 } else { 0.0 };
            let (main_end, rear): (f32, Option<([u32; 2], [u32; 2])>) = if inside(rm, flap_in) {
                (0.64, Some((node::SPOIL_IN, node::FLAP_IN)))
            } else if inside(rm, flap_out) {
                (0.64, Some((node::SPOIL_OUT, node::FLAP_OUT)))
            } else if inside(rm, ail) {
                (0.75, None)
            } else {
                (1.0, None)
            };
            if le_mov {
                add_wing(&mut m, surf_piece(Surf::Wing, r0, r1, 0.0, s_le, 0.6), WING_MOV, node::SLAT);
            }
            add_wing(&mut m, surf_piece(Surf::Wing, r0, r1, s_le, main_end, 0.6), WING, [0, 0]);
            match rear {
                Some((sp, fl)) => {
                    add_wing(&mut m, surf_piece(Surf::Wing, r0 + 0.02, r1 - 0.02, 0.64, 0.775, 0.6), WING_MOV, sp);
                    add_wing(&mut m, surf_piece(Surf::Wing, r0 + 0.03, r1 - 0.03, 0.775, 1.0, 0.6), WING_MOV, fl);
                }
                None if main_end < 1.0 => add_wing(&mut m, surf_piece(Surf::Wing, r0 + 0.02, r1 - 0.02, 0.75, 1.0, 0.6), WING_MOV, node::AIL),
                None => {}
            }
        }
        // winglet
        add_wing(&mut m, surf_piece(Surf::Wing, W_TIP, W_REND, 0.0, 1.0, 0.15), WING, [0, 0]);
        // owiewki prowadnic klap pod skrzydłem
        for r in [6.7f32, 13.5, 17.1, 20.5] {
            let a = Surf::Wing.pt(r, 0.62, false);
            let b = Surf::Wing.pt(r, 1.08, false);
            let len = b.x - a.x;
            let rows: Vec<Vec<Vec3>> = lin(0.0, 1.0, 14)
                .iter()
                .map(|&u| {
                    let c = a + (b - a) * u;
                    let rad = 0.32 * (u * pi).sin().powf(0.6) * (1.0 - 0.4 * u) + 0.01;
                    (0..16).map(|k| {
                        let t = k as f32 / 16.0 * tau;
                        c + Vec3::new(0.0, -rad * 1.4 * t.cos().max(-0.2), rad * 0.7 * t.sin()) - Vec3::Y * 0.05
                    }).collect()
                })
                .collect();
            let _ = len;
            let g = Piece::loft(&rows, true);
            m.add_sym(&g, WING, p(Part::Wing));
        }

        // ---- usterzenie poziome i pionowe
        let elev = (2.1f32, 9.0f32);
        for (r0, r1, mov) in [(0.6, elev.0, false), (elev.0, elev.1, true), (elev.1, HTP_TIP, false)] {
            let main_end = if mov { 0.72 } else { 1.0 };
            let g = surf_piece(Surf::Htp, r0, r1, 0.0, main_end, 0.5);
            m.add(&g, PAINT, p(Part::Tail));
            m.add(&g.mirrored_z(), PAINT, p(Part::Tail));
            if mov {
                let e = surf_piece(Surf::Htp, r0 + 0.03, r1, 0.72, 1.0, 0.5);
                m.add(&e, WING_MOV, p(Part::Tail) | (node::ELEV[0] << 16));
                m.add(&e.mirrored_z(), WING_MOV, p(Part::Tail) | (node::ELEV[1] << 16));
            }
        }
        let rud = (2.9f32, 10.55f32);
        for (r0, r1, mov) in [(0.8, rud.0, false), (rud.0, rud.1, true), (rud.1, VTP_TIP, false)] {
            let main_end = if mov { 0.7 } else { 1.0 };
            m.add(&surf_piece(Surf::Vtp, r0, r1, 0.0, main_end, 0.5), PAINT, p(Part::Tail));
            if mov {
                m.add(&surf_piece(Surf::Vtp, r0 + 0.03, r1 - 0.03, 0.7, 1.0, 0.5), WING_MOV, p(Part::Tail) | (node::RUDDER << 16));
            }
        }

        // ---- silniki
        let eo = engine_origin();
        for (side, fan_node) in [(1.0f32, node::FAN[0]), (-1.0, node::FAN[1])] {
            let o = Vec3::new(eo.x, eo.y, eo.z * side);
            let tr = |q: Vec3| o + q * ENG_K;
            // gondola: kanał wewnętrzny → krawędź wlotu → poszycie zewnętrzne (jeden ciągły obrys)
            let mut prof_pts: Vec<(f32, f32, bool)> = NAC_IN.iter().rev().map(|&(x, r)| (x, r, true)).collect();
            for k in 1..12 {
                let a = std::f32::consts::FRAC_PI_2 + k as f32 / 12.0 * pi; // od dołu łuku przez przód do góry
                let a = a - pi; // −π/2 … +π/2 przez przód (x mniejsze)
                prof_pts.push((64.0 - 13.0 * a.cos(), 163.0 + 13.0 * a.sin(), false));
            }
            prof_pts.extend(NAC_OUT.iter().map(|&(x, r)| (x, r, false)));
            let seg = 64;
            let rows: Vec<Vec<Vec3>> = prof_pts
                .iter()
                .map(|&(x, r, _)| (0..seg).map(|k| {
                    let a = k as f32 / seg as f32 * tau;
                    tr(Vec3::new(ax(x), r / 100.0 * a.cos(), r / 100.0 * a.sin()))
                }).collect())
                .collect();
            let mut nac = Piece::loft(&rows, false);
            nac.cols = Some(prof_pts.iter().flat_map(|&(_, _, inner)| std::iter::repeat_n(if inner { DUCT } else { PAINT }, seg)).collect());
            m.add(&nac, PAINT, p(Part::Engine) | crate::geom::F_SKIN);
            // osłona rdzenia i stożek wylotowy
            let rev = |tab: &[(f32, f32)]| -> Piece {
                let pr: Vec<(f32, f32)> = tab.iter().map(|&(x, r)| (ax(x), r / 100.0)).collect();
                Piece::revolve(&pr, 48, Vec3::ZERO).transformed(tr)
            };
            m.add(&rev(&COWL), CORE, p(Part::Engine) | crate::geom::F_SKIN);
            // wnętrze rdzenia (widać je w przekroju): ścianka kanału, sprężarka, komora spalania, turbiny, wał
            let rot = p(Part::Engine) | (fan_node << 16);
            let inner: Vec<(f32, f32)> = COWL.iter().map(|&(x, r)| (x, r - 6.0)).collect();
            m.add(&rev(&inner), DUCT, p(Part::Engine) | crate::geom::F_SKIN);
            m.add(&Piece::tube(tr(Vec3::new(ax(120.0), 0.0, 0.0)), tr(Vec3::new(ax(880.0), 0.0, 0.0)), 0.1 * ENG_K, 16), STEEL, rot);
            // sprężarka: wieńce wirników (tytan) i kierownic (stal), coraz mniejsze ku tyłowi
            for i in 0..14 {
                let x = 215.0 + i as f32 * 17.0;
                let k = i as f32 / 13.0;
                let (hub, tip) = (50.0 - 8.0 * k, 92.0 - 38.0 * k);
                let (mat, part) = if i % 2 == 0 { (TITAN, rot) } else { (STEEL, p(Part::Engine)) };
                m.add(&rev(&[(x, hub), (x - 2.0, tip), (x + 6.0, tip), (x + 8.0, hub)]), mat, part);
            }
            // bęben wirnika sprężarki
            m.add(&rev(&[(205.0, 0.0), (210.0, 50.0), (450.0, 42.0), (455.0, 0.0)]), DARK, rot);
            // komora spalania: pierścień z czerwonawej stopu niklu
            m.add(&rev(&[(455.0, 46.0), (462.0, 40.0), (520.0, 42.0), (528.0, 52.0), (520.0, 66.0), (462.0, 68.0)]), COMBUSTOR, p(Part::Engine));
            // turbiny: wysokiego, pośredniego i niskiego ciśnienia (coraz większe)
            for i in 0..9 {
                let x = 535.0 + i as f32 * 20.0;
                let k = i as f32 / 8.0;
                let (hub, tip) = (44.0 + 6.0 * k, 64.0 + 20.0 * k);
                let (mat, part) = if i % 2 == 0 { (TURBINE, rot) } else { (NOZZLE, p(Part::Engine)) };
                m.add(&rev(&[(x, hub), (x - 2.0, tip), (x + 7.0, tip), (x + 9.0, hub)]), mat, part);
            }
            m.add(&rev(&[(530.0, 0.0), (535.0, 44.0), (705.0, 50.0), (710.0, 0.0)]), DARK, rot);
            m.add(&rev(&PLUG), NOZZLE, p(Part::Engine));
            // wentylator: kołpak, tarcza i 22 skręcone łopaty
            let fan_part = p(Part::Engine) | (fan_node << 16);
            m.add(&rev(&[(92.0, 0.0), (105.0, 16.0), (122.0, 30.0), (142.0, 40.0), (162.0, 44.0), (175.0, 46.0)]), STEEL, fan_part);
            m.add(&rev(&[(168.0, 46.0), (172.0, 150.0), (176.0, 150.0), (180.0, 46.0)]), DARK, fan_part);
            for b in 0..22 {
                let a0 = b as f32 / 22.0 * tau;
                let rs = lin(0.44, 1.63, 8);
                let rows: Vec<Vec<Vec3>> = rs
                    .iter()
                    .map(|&r| {
                        let twist = 0.95 - 0.55 * (r - 0.44) / 1.2;
                        let half = 0.14 / r.max(0.5);
                        let (xa, xb) = (ax(152.0), ax(170.0));
                        let p0 = Vec3::new(xa, r * (a0 - half * twist).cos(), r * (a0 - half * twist).sin());
                        let p1 = Vec3::new(xb, r * (a0 + half * twist).cos(), r * (a0 + half * twist).sin());
                        vec![tr(p0), tr(p1)]
                    })
                    .collect();
                // cienka łopata: dwie ściany jednej wstęgi (oświetlenie obustronne w shaderze)
                let mut pos = Vec::new();
                let mut idx = Vec::new();
                for (i, row) in rows.iter().enumerate() {
                    pos.extend_from_slice(row);
                    if i + 1 < rows.len() {
                        let v = (i * 2) as u32;
                        idx.extend_from_slice(&[v, v + 1, v + 2, v + 1, v + 3, v + 2]);
                    }
                }
                m.add(&Piece { pos, idx, cols: None }, TITAN, fan_part);
            }
            // pylon: od grzbietu gondoli do spodu skrzydła
            let xs = refine(&[150.0, 700.0, 790.0], 30.0);
            let rows: Vec<Vec<Vec3>> = xs
                .iter()
                .map(|&x| {
                    let bot = if x <= 600.0 { lerp_table(&NAC_OUT, x) / 100.0 - 0.08 } else { lerp_table(&COWL, x.min(765.0)) / 100.0 + 0.3 };
                    let top = 2.75;
                    let wf = smooth(150.0, 260.0, x) * (1.0 - 0.6 * smooth(700.0, 790.0, x));
                    let hw = 0.04 + 0.16 * wf;
                    let yc = (top + bot) / 2.0;
                    let hh = (top - bot) / 2.0;
                    (0..20).map(|k| {
                        let a = k as f32 / 20.0 * tau;
                        tr(Vec3::new(ax(x), yc + hh * se(a.cos(), 6.0), hw * se(a.sin(), 6.0)))
                    }).collect()
                })
                .collect();
            m.add(&Piece::loft(&rows, true), PAINT, p(Part::Engine));
        }

        // ---- podwozie (wypuszczone; chowanie – obrót węzłów)
        let main_pivot = [Vec3::new(1.3, -2.0, 5.0), Vec3::new(1.3, -2.0, -5.0)];
        for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
            let gp = p(Part::Gear) | (node::MAIN_GEAR[i] << 16);
            let zc = 4.75 * side;
            let axle_y = GROUND + 0.69;
            let top = Vec3::new(1.3, -2.0, 5.0 * side);
            let knee = Vec3::new(1.3, -4.4, zc);
            m.add(&Piece::tube(top, knee, 0.2, 16), STEEL, gp);
            m.add(&Piece::tube(knee + Vec3::Y * 0.2, Vec3::new(1.3, axle_y + 0.12, zc), 0.13, 16), CHROME, gp);
            // zastrzał boczny
            m.add(&Piece::tube(Vec3::new(1.3, -2.1, 3.0 * side), Vec3::new(1.3, -3.6, 4.85 * side), 0.07, 10), STEEL, gp);
            // wózek 3 × 2 koła
            m.add(&Piece::tube(Vec3::new(1.3 - 1.25, axle_y, zc), Vec3::new(1.3 + 1.25, axle_y, zc), 0.12, 12), STEEL, gp);
            for dx in [-1.0f32, 0.0, 1.0] {
                let c = Vec3::new(1.3 + dx, axle_y, zc);
                m.add(&Piece::tube(c - Vec3::Z * 0.75, c + Vec3::Z * 0.75, 0.08, 10), STEEL, gp);
                for dz in [-0.6f32, 0.6] {
                    wheel(&mut m, c + Vec3::Z * dz, 0.69, 0.5, gp);
                }
            }
        }
        let nose_pivot = Vec3::new(-31.6, -3.4, 0.0);
        {
            let gp = p(Part::Gear) | (node::NOSE_GEAR << 16);
            let axle = Vec3::new(-31.4, GROUND + 0.53, 0.0);
            m.add(&Piece::tube(nose_pivot, axle + Vec3::Y * 0.9, 0.13, 14), STEEL, gp);
            m.add(&Piece::tube(axle + Vec3::Y * 0.95, axle + Vec3::Y * 0.1, 0.09, 12), CHROME, gp);
            m.add(&Piece::tube(axle - Vec3::Z * 0.45, axle + Vec3::Z * 0.45, 0.06, 10), STEEL, gp);
            for dz in [-0.32f32, 0.32] {
                wheel(&mut m, axle + Vec3::Z * dz, 0.53, 0.36, gp);
            }
        }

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
        lamp(&mut m, Vec3::new(-2.0, fus_sec(-2.0).0 + 3.1, 0.0), 0.16, 0xff2a1a, node::BEACON);
        lamp(&mut m, Vec3::new(0.5, fair_sec(0.5).0 - fair_sec(0.5).1 - 0.06, 0.0), 0.16, 0xff2a1a, node::BEACON);
        lamp(&mut m, tip_l + Vec3::new(0.35, 0.0, 0.0), 0.1, 0xe8f0ff, node::STROBE);
        lamp(&mut m, (tip_l + Vec3::new(0.35, 0.0, 0.0)) * Vec3::new(1.0, 1.0, -1.0), 0.1, 0xe8f0ff, node::STROBE);
        lamp(&mut m, tail + Vec3::new(0.05, -0.25, 0.0), 0.1, 0xe8f0ff, node::STROBE);
        for side in [1.0f32, -1.0] {
            lamp(&mut m, Surf::Wing.pt(4.2, 0.02, false) * Vec3::new(1.0, 1.0, side) + Vec3::new(-0.05, -0.05, 0.0), 0.13, 0xfff4dc, node::LANDING);
        }
        lamp(&mut m, Vec3::new(-31.35, GROUND + 1.7, 0.0), 0.1, 0xfff4dc, node::TAXI);

        // ---- cysterna paliwowa pod prawym skrzydłem (widoczna tylko przy tankowaniu)
        {
            let tp = node::TRUCK << 16;
            let zc = -17.0;
            let g = GROUND;
            let body = Mat::new(0xd9dde2, 0.4);
            let cab = Mat::new(0xc0392b, 0.5);
            m.add_all(&Piece::cuboid(Vec3::new(-6.2, g + 1.55, zc), Vec3::new(1.2, 1.15, 1.25)), cab, tp);
            m.add_all(&Piece::cuboid(Vec3::new(-6.9, g + 2.0, zc), Vec3::new(0.5, 0.45, 1.15)), Mat::glass(0x1d2a39), tp);
            m.add(&Piece::cylinder(Vec3::new(-0.6, g + 2.0, zc), Vec3::X, 1.3, 9.0, 32), body, tp);
            m.add_all(&Piece::cuboid(Vec3::new(-0.6, g + 0.75, zc), Vec3::new(5.4, 0.25, 1.0)), DARK, tp);
            for x in [-6.2f32, -1.5, 0.5, 2.8] {
                for s2 in [-1.0f32, 1.0] {
                    m.add(&Piece::cylinder(Vec3::new(x, g + 0.5, zc + s2 * 1.05), Vec3::Z, 0.5, 0.35, 20), TYRE, tp);
                }
            }
            // podnoszona platforma i wąż do złącza pod skrzydłem
            m.add_all(&Piece::cuboid(Vec3::new(-2.0, g + 3.55, zc + 1.0), Vec3::new(1.0, 0.08, 0.8)), Mat::new(0xf1c40f, 0.4), tp);
            let coupler = Surf::Wing.pt(14.5, 0.25, false) * Vec3::new(1.0, 1.0, -1.0);
            m.add(&Piece::tube(Vec3::new(-2.0, g + 3.65, zc + 1.4), coupler + Vec3::new(0.0, -0.05, 0.0), 0.07, 10), Mat::new(0x1b1e22, 0.2), tp);
            // przewód uziemiający
            m.add(&Piece::tube(Vec3::new(-3.6, g + 1.0, zc + 1.3), Vec3::new(-3.0, g + 0.02, zc + 4.5), 0.02, 6), Mat::new(0x2ecc71, 0.3), tp);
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
            ail: two(&|mr| hinge(w, ail.0, ail.1, 0.75, mr)),
            flap_in: two(&|mr| hinge(w, flap_in.0, flap_in.1, 0.8, mr)),
            flap_out: two(&|mr| hinge(w, flap_out.0, flap_out.1, 0.8, mr)),
            slat: two(&|mr| hinge(w, slat_span.0, slat_span.1, 0.16, mr)),
            spoil_in: two(&|mr| hinge_up(w, flap_in.0, flap_in.1, 0.64, mr)),
            spoil_out: two(&|mr| hinge_up(w, flap_out.0, flap_out.1, 0.64, mr)),
            elev: two(&|mr| hinge(Surf::Htp, elev.0, elev.1, 0.72, mr)),
            rudder,
            engine: eo,
            main_pivot,
            nose_pivot,
            lamps,
        }
    }

    /// Macierze węzłów dla stanu samolotu (`time` – sekundy, do obrotu wentylatora i mrugania świateł).
    pub fn pose(&self, st: &PlaneState, time: f32, fan_angle: f32) -> [Mat4; node::COUNT] {
        let mut out = [Mat4::IDENTITY; node::COUNT];
        let d = |deg: f32| deg.to_radians();
        // cały samolot w locie obraca się wokół środka ciężkości
        let cg = Vec3::new(0.0, -1.0, 0.0);
        let world = Mat4::from_translation(cg) * Mat4::from_rotation_y(st.att_yaw) * Mat4::from_rotation_z(-st.att_pitch) * Mat4::from_rotation_x(-st.bank) * Mat4::from_translation(-cg);
        // sloty: wysunięcie do przodu i w dół; klapy Fowlera: odjazd do tyłu i obrót w dół
        for i in 0..2 {
            let mz = if i == 0 { 1.0 } else { -1.0 };
            let f = st.flaps;
            out[node::SLAT[i] as usize] = Mat4::from_translation(Vec3::new(-0.55, -0.2, 0.0) * f.min(1.0) * 1.0) * self.slat[i].rot(d(-14.0) * f.min(1.0));
            let slide = Vec3::new(0.9, -0.25, 0.0) * f;
            out[node::FLAP_IN[i] as usize] = Mat4::from_translation(slide) * self.flap_in[i].rot(d(32.0) * f);
            out[node::FLAP_OUT[i] as usize] = Mat4::from_translation(slide * 0.8) * self.flap_out[i].rot(d(30.0) * f);
            // przechylenie w prawo: lewa lotka w dół, prawa w górę; spojlery prawego skrzydła pomagają
            let ail = if i == 0 { st.roll } else { -st.roll };
            out[node::AIL[i] as usize] = self.ail[i].rot(d(25.0) * ail);
            let roll_spoiler = if i == 1 { st.roll.max(0.0) } else { (-st.roll).max(0.0) } * 0.5;
            let sp = (st.spoilers + roll_spoiler).min(1.0);
            out[node::SPOIL_IN[i] as usize] = self.spoil_in[i].rot(d(-50.0) * sp);
            out[node::SPOIL_OUT[i] as usize] = self.spoil_out[i].rot(d(-50.0) * sp);
            out[node::ELEV[i] as usize] = self.elev[i].rot(d(-25.0) * st.pitch);
            // wentylator kręci się wokół osi silnika
            let o = Vec3::new(self.engine.x, self.engine.y, self.engine.z * mz);
            out[node::FAN[i] as usize] = Mat4::from_translation(o) * Mat4::from_rotation_x(fan_angle) * Mat4::from_translation(-o);
            // podwozie główne chowa się do środka, ku osi samolotu
            let pv = self.main_pivot[i];
            let a = d(88.0) * smooth(0.0, 1.0, st.gear_up) * mz;
            out[node::MAIN_GEAR[i] as usize] = Mat4::from_translation(pv) * Mat4::from_rotation_x(a) * Mat4::from_translation(-pv);
        }
        out[node::RUDDER as usize] = self.rudder.rot(d(30.0) * st.yaw);
        out[node::DOOR as usize] = door_pose(st.door);
        out[node::TRUCK as usize] = if st.truck <= 0.0 { Mat4::from_scale(Vec3::ZERO) } else { Mat4::from_translation(Vec3::new(-70.0 * (1.0 - smooth(0.0, 1.0, st.truck)), 0.0, 0.0)) };
        let nose = d(-100.0) * smooth(0.0, 1.0, st.gear_up);
        out[node::NOSE_GEAR as usize] = Mat4::from_translation(self.nose_pivot) * Mat4::from_rotation_z(nose) * Mat4::from_translation(-self.nose_pivot);
        // światła: wyłączone = zerowa skala (znikają), błyski stroboskopów i obrotowego beaconu
        let off = Mat4::from_scale(Vec3::ZERO);
        let blink = |on: bool, period: f32, width: f32, phase: f32| on && ((time + phase) % period) < width;
        let lit = [
            (node::NAV[0], st.nav),
            (node::NAV[1], st.nav),
            (node::NAV[2], st.nav),
            (node::BEACON, blink(st.beacon, 1.0, 0.18, 0.0)),
            (node::STROBE, blink(st.strobe, 1.2, 0.06, 0.3) || blink(st.strobe, 1.2, 0.06, 0.15)),
            (node::LANDING, st.landing),
            (node::TAXI, st.taxi),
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

/// Ruch drzwi 1L: najpierw lekko do środka i w górę (drzwi „korek” wychodzą z zaczepów), potem na
/// zewnątrz, a na końcu obrót do przodu, aż skrzydło drzwi oprze się o kadłub.
fn door_pose(t: f32) -> Mat4 {
    let x0 = PAX_DOORS[0];
    let z0 = fus_sec(x0).2;
    let lift = smooth(0.0, 0.18, t);
    let out = smooth(0.15, 0.4, t);
    let swing = smooth(0.38, 1.0, t);
    let shift = Vec3::new(0.0, 0.05 * lift, -0.04 * lift * (1.0 - out) + 0.32 * out);
    let hinge = Vec3::new(x0 - DOOR_HW - 0.12, 0.0, z0 + 0.22);
    Mat4::from_translation(hinge) * Mat4::from_rotation_y((-168f32).to_radians() * swing) * Mat4::from_translation(-hinge) * Mat4::from_translation(shift)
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
    let flat = round_rect(cx, yb, yt, hw, r);
    surface_patch(&flat, |x, y| side_pt(x, y, out) * Vec3::new(1.0, 1.0, side))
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

/// Koło: opona, felga i tarcza hamulca.
fn wheel(m: &mut MeshBuilder, c: Vec3, r: f32, w: f32, part: u32) {
    let prof: Vec<(f32, f32)> = (0..=16)
        .map(|k| {
            let a = k as f32 / 16.0 * std::f32::consts::PI;
            (-(w / 2.0) * a.cos(), r * 0.62 + (r * 0.38) * a.sin().powf(0.45))
        })
        .collect();
    // profil wzdłuż osi z: obrót bryły z osi x na oś z
    let tyre = Piece::revolve(&prof, 40, Vec3::ZERO).transformed(|p| c + Vec3::new(p.y, p.z, p.x));
    m.add(&tyre, TYRE, part);
    for s in [-1.0f32, 1.0] {
        let hub = Piece::revolve(&[(0.0, 0.0), (0.0, r * 0.62), (0.02 * s, r * 0.6), (0.05 * s, r * 0.25), (0.06 * s, 0.0)], 28, Vec3::ZERO)
            .transformed(|p| c + Vec3::new(p.y, p.z, p.x + s * w * 0.42));
        m.add(&hub, Mat::metal(0xb9bfc7, 0.6), part);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_sits_under_wing() {
        let e = engine_origin();
        assert!((e.x - -4.997).abs() < 0.02 && (e.y - -3.382).abs() < 0.02, "{e:?}");
    }

    #[test]
    fn door_swings_forward_along_fuselage() {
        let c = Vec3::new(PAX_DOORS[0] + DOOR_HW, 0.0, fus_sec(PAX_DOORS[0]).2);
        let o = door_pose(1.0).transform_point3(c);
        // tylna krawędź drzwi po otwarciu: przed otworem i odsunięta od burty
        assert!(o.x < PAX_DOORS[0] - DOOR_HW && o.z > c.z, "{c:?} → {o:?}");
        assert!(door_pose(0.0).transform_point3(c).distance(c) < 1e-4);
    }

    #[test]
    fn builds_and_poses() {
        let p = Plane::build();
        assert!(p.mesh.verts.len() > 50_000);
        assert!(p.mesh.idx.iter().all(|&i| (i as usize) < p.mesh.verts.len()));
        let st = PlaneState { flaps: 1.0, gear_up: 1.0, roll: 0.5, ..Default::default() };
        let m = p.pose(&st, 0.0, 0.0);
        // lewa klapa po wysunięciu: krawędź spływu niżej i dalej do tyłu
        let te = Surf::Wing.pt(15.0, 1.0, true);
        let moved = m[node::FLAP_OUT[0] as usize].transform_point3(te);
        assert!(moved.y < te.y - 0.3 && moved.x > te.x, "{te:?} → {moved:?}");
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
        let wheel = Vec3::new(1.3, GROUND + 0.2, 4.75);
        let w = m[node::MAIN_GEAR[0] as usize].transform_point3(wheel);
        assert!(w.y > -4.5 && w.z.abs() < 4.0, "{w:?}");
        let n = m[node::NOSE_GEAR as usize].transform_point3(Vec3::new(-31.4, GROUND + 0.2, 0.0));
        assert!(n.y > -4.5, "{n:?}");
    }
}
