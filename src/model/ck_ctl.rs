//! Elementy sterujące kokpitu, którymi poruszają sceny: przyciski, osłony, uchwyty gaszenia, pokrętła,
//! przełączniki dźwigienkowe i dźwignie (podwozia, ENG MASTER). Każdy ma własny węzeł 3D (ruch: wciśnięcie,
//! obrót, przestawienie) i drugi węzeł na świecącą legendę, więc scena naprawdę naciska przycisk w kokpicie,
//! a lampka w nim się zapala.
//!
//! Elementy na licach paneli są w tabeli `panel_keys` pod nazwą (`tag`), dźwignie stawia `cockpit::build`.
//! W czasie budowy każdy element zapisuje swoje położenie (środek i osie w układzie kokpitu) – z tego
//! `pose` liczy macierze, a kamera – ujęcie z fotela pilota.

use std::sync::Mutex;

use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Ctl {
    Bat1,
    Bat2,
    Ext1,
    Ext2,
    ApuGen,
    Gen1a,
    Gen1b,
    Gen2a,
    Gen2b,
    ApuMaster,
    ApuStart,
    FireEng1,
    FireEng2,
    FireApu,
    AgentE1,
    Agent2E1,
    AgentApu,
    AgentE2,
    Agent2E2,
    RatMan,
    RcdrGnd,
    CvrTest,
    CvrErase,
    DfdrEvent,
    MaskMan,
    Evac,
    Pack1,
    Pack2,
    CabAlt,
    CabMode,
    Ditching,
    Strobe,
    Beacon,
    Nav,
    Wing,
    Ldg,
    Nose,
    Logo,
    SeatBelts,
    EmerExitLt,
    CargoFwd,
    CargoAft,
    CargoTest,
    EngMode,
    Ap1,
    Athr,
    Appr,
    FcuSpd,
    FcuHdg,
    FcuAlt,
    FcuVs,
    NdMode,
    NdRange,
    GearLever,
    EngMaster1,
    EngMaster2,
    Autobrake,
    ApuBleed,
    Eng1Bleed,
    Eng2Bleed,
    /// Pokrętła temperatury na panelu AIR: kokpit i kabina (COLD – HOT, środek ok. 24 °C).
    TempCkpt,
    TempCab,
}

pub const N: usize = Ctl::TempCab as usize + 1;

/// Nazwy z tabeli `panel_keys` (kolejność jak w `Ctl`); dźwignie spoza lic mają nazwy własne.
const TAGS: [&str; N] = [
    "BAT1", "BAT2", "EXT_1", "EXT_2", "APU_GEN", "GEN1A", "GEN1B", "GEN2A", "GEN2B", "APU_MASTER", "APU_START", "FIRE_ENG1", "FIRE_ENG2", "FIRE_APU", "AGENT_E1",
    "AGENT2_E1", "AGENT_APU", "AGENT_E2", "AGENT2_E2", "RAT_MAN", "RCDR_GND", "CVR_TEST", "CVR_ERASE", "DFDR_EVENT", "MASK_MAN", "EVAC", "PACK1", "PACK2", "CAB_ALT",
    "CAB_MODE", "DITCHING", "STROBE", "BEACON", "NAV", "WING", "LDG", "NOSE", "LOGO", "SEAT_BELTS", "EMER_EXIT_LT", "CARGO_FWD", "CARGO_AFT", "CARGO_TEST", "ENG_MODE",
    "AP1", "ATHR", "APPR", "FCU_SPD", "FCU_HDG", "FCU_ALT", "FCU_VS", "ND_MODE", "ND_RANGE", "GEAR_LEVER", "ENG_MASTER1", "ENG_MASTER2", "AUTOBRAKE", "APU_BLEED", "ENG1_BLEED", "ENG2_BLEED", "TEMP_CKPT",
    "TEMP_CAB",
];

impl Ctl {
    pub const ALL: [Ctl; N] = {
        let mut a = [Ctl::Bat1; N];
        let mut i = 0;
        while i < N {
            // SAFETY: Ctl to #[repr(u8)] z kolejnymi wartościami 0..N
            a[i] = unsafe { std::mem::transmute::<u8, Ctl>(i as u8) };
            i += 1;
        }
        a
    };
    pub fn from_tag(tag: &str) -> Option<Ctl> {
        if tag.is_empty() {
            return None;
        }
        TAGS.iter().position(|t| *t == tag).map(|i| Self::ALL[i])
    }
    /// Węzeł ruchomej bryły elementu i węzeł jego świecącej legendy.
    pub fn node(self) -> u32 {
        super::a350::node::CK_CTL0 + 2 * self as u32
    }
    pub fn lit_node(self) -> u32 {
        self.node() + 1
    }
    /// Spoczynkowe położenie: przełączniki dźwigienkowe w dół (OFF), pokrętła w środku, dźwignia podwozia w dole.
    pub fn rest(self) -> CtlSt {
        CtlSt::default()
    }
}

/// Stan elementu: legenda zapalona, położenie (przełącznik −1 OFF … 1 ON, pokrętło −1…1, dźwignia podwozia
/// 0 dół – 1 góra, ENG MASTER 0 OFF – 1 ON), wciśnięcie 0–1 i otwarcie osłony 0–1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CtlSt {
    pub on: bool,
    pub pos: f32,
    pub press: f32,
    pub open: f32,
}

/// Rodzaj ruchu elementu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Przycisk (także okrągły reset i przycisk FCU): wciska się w głąb.
    Push,
    /// Czerwona osłona: odchyla się na zawiasie.
    Guard,
    /// Uchwyt gaszenia: wciska się, świeci FIRE.
    Fire,
    /// Przełącznik dźwigienkowy: dźwignia wychyla się w górę albo w dół lica.
    Toggle,
    /// Pokrętło: obraca się wokół osi, można je też wcisnąć.
    Knob,
    /// Dźwignia podwozia: przesuwa się w szczelinie w górę.
    Slide,
    /// Dźwignia ENG MASTER: przestawiana do przodu (ON) i do tyłu (OFF).
    Master,
}

/// Położenie elementu w układzie kokpitu: środek, osie lica (u – w prawo, v – w górę napisów, n – ku pilotowi),
/// wymiary (m), rodzaj i grupa legend panelu górnego (255 – bez grupy).
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub c: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    pub n: Vec3,
    pub w: f32,
    pub h: f32,
    pub kind: Kind,
    pub group: u8,
}

static FRAMES: Mutex<[Option<Frame>; N]> = Mutex::new([None; N]);

/// Zapis położenia elementu (wywołuje budowa kokpitu).
pub fn register(c: Ctl, f: Frame) {
    FRAMES.lock().unwrap()[c as usize] = Some(f);
}

pub fn frame(c: Ctl) -> Option<Frame> {
    FRAMES.lock().unwrap()[c as usize]
}

/// Okienka LCD na FCU (0 – SPD i HDG, 1 – ALT i V/S): narożniki w układzie samolotu (lewy górny, prawy górny,
/// prawy dolny, lewy dolny). Ich cyfry rysują ekrany kokpitu, więc zgadzają się z PFD.
static LCD: Mutex<[Option<[Vec3; 4]>; 2]> = Mutex::new([None; 2]);

pub fn register_lcd(i: usize, c: [Vec3; 4]) {
    if let Some(l) = LCD.lock().unwrap().get_mut(i) {
        *l = Some(c);
    }
}

pub fn lcd(i: usize) -> Option<[Vec3; 4]> {
    LCD.lock().unwrap().get(i).copied().flatten()
}

/// Rodzaj elementu z rodzaju klucza w `panel_keys`.
pub fn kind_of_key(k: u8) -> Kind {
    match k {
        2 => Kind::Toggle,
        3 => Kind::Fire,
        4 => Kind::Guard,
        1 | 5 | 8 | 11 => Kind::Knob,
        _ => Kind::Push,
    }
}

/// Obrót wokół osi `axis` przechodzącej przez `p` (układ samolotu).
fn rot_about(p: Vec3, axis: Vec3, a: f32) -> Mat4 {
    Mat4::from_translation(p) * Mat4::from_axis_angle(axis.normalize(), a) * Mat4::from_translation(-p)
}

/// Macierze ruchomych brył i legend elementów (`ovh` – zapalone grupy legend panelu górnego).
pub fn pose(out: &mut [Mat4], st: &[CtlSt; N], ovh: &[bool; 8]) {
    let frames = *FRAMES.lock().unwrap();
    let ck = super::cockpit::ck;
    let dir = |d: Vec3| ck(d.x, d.y, d.z) - ck(0.0, 0.0, 0.0);
    for c in Ctl::ALL {
        let (b, l) = (c.node() as usize, c.lit_node() as usize);
        if l >= out.len() {
            continue;
        }
        let Some(f) = frames[c as usize] else {
            out[b] = Mat4::IDENTITY;
            out[l] = Mat4::from_scale(Vec3::ZERO);
            continue;
        };
        let s = st[c as usize];
        let (p, u, v, n) = (ck(f.c.x, f.c.y, f.c.z), dir(f.u), dir(f.v), dir(f.n));
        let push = Mat4::from_translation(-n * s.press.clamp(0.0, 1.0) * (f.w.min(f.h) * 0.25).clamp(0.0015, 0.004));
        let m = match f.kind {
            Kind::Push | Kind::Fire => push,
            Kind::Guard => {
                // klapka na zawiasie przy górnej krawędzi: odchyla się ku pilotowi (środek klapki wychodzi w stronę n)
                let a = 1.75 * s.open.clamp(0.0, 1.0);
                let sgn = if Mat4::from_axis_angle(u.normalize(), 1.0).transform_vector3(-v).dot(n) > 0.0 { 1.0 } else { -1.0 };
                rot_about(p + v * f.h / 2.0, u, sgn * a)
            }
            // dźwignia zbudowana prosto (wzdłuż normalnej): ON – szczytem ku górze napisów
            Kind::Toggle => rot_about(p, u, -0.55 * s.pos.clamp(-1.0, 1.0)),
            // pokrętło: ±1 – ok. 75° w bok; większe wartości (do ±2,4 – pół obrotu) dla pokręteł z położeniem w dół
            Kind::Knob => push * rot_about(p, n, -1.3 * s.pos.clamp(-2.4, 2.4)),
            Kind::Slide => Mat4::from_translation(v * 0.055 * s.pos.clamp(0.0, 1.0)),
            Kind::Master => {
                // podniesiona i przestawiona: łuk nad zatrzaskiem
                let k = s.pos.clamp(0.0, 1.0);
                Mat4::from_translation(v * 0.024 * k + n * 0.006 * (k * std::f32::consts::PI).sin())
            }
        };
        out[b] = m;
        let lit = s.on || (f.group < 8 && ovh[f.group as usize]);
        out[l] = if lit { m } else { Mat4::from_scale(Vec3::ZERO) };
    }
}
