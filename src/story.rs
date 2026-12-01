//! Przebiegi etapami (elektryka, czarne skrzynki): lista etapów z opisem, ujęcia kamery etapów i czas.

use glam::Vec3;

/// Etap przebiegu: tytuł, kolor, czas trwania (s), opis.
pub struct Stage {
    pub title: &'static str,
    pub color: [u8; 3],
    pub dur: f32,
    pub text: &'static str,
}

pub const fn st(title: &'static str, color: [u8; 3], dur: f32, text: &'static str) -> Stage {
    Stage { title, color, dur, text }
}

/// Przebieg zakładki.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Story {
    Elec(crate::elec::EMode),
    Rec(crate::rec::RecMode),
    Fus(crate::fus::FusMode),
    Door(crate::dr::DoorMode),
}

impl Story {
    pub fn stages(self) -> &'static [Stage] {
        match self {
            Story::Elec(m) => crate::elec::stages(m),
            Story::Rec(m) => crate::rec::stages(m),
            Story::Fus(m) => crate::fus::stages(m),
            Story::Door(m) => crate::dr::stages(m),
        }
    }
    pub fn views(self) -> Vec<(Vec3, Vec3)> {
        match self {
            Story::Elec(m) => crate::elec::views(m),
            Story::Rec(m) => crate::rec::views(m),
            Story::Fus(m) => crate::fus::views(m),
            Story::Door(m) => crate::dr::views(m),
        }
    }
    /// Strona główna modułu – bez przebiegu.
    pub fn is_home(self) -> bool {
        self.stages().is_empty()
    }
    pub fn total(self) -> f32 {
        self.stages().iter().map(|s| s.dur).sum()
    }
}

/// Początek etapu `i`.
pub fn start(stages: &[Stage], i: usize) -> f32 {
    stages.iter().take(i).map(|s| s.dur).sum()
}

/// Etap w chwili `t` (−1 – przed startem; liczba etapów – po końcu).
pub fn stage_at(stages: &[Stage], t: f32) -> i32 {
    if stages.is_empty() || t < 0.0 {
        return -1;
    }
    let mut a = 0.0;
    for (i, s) in stages.iter().enumerate() {
        if t < a + s.dur {
            return i as i32;
        }
        a += s.dur;
    }
    stages.len() as i32
}

/// Postęp wewnątrz etapu `i` (0–1).
pub fn in_stage(stages: &[Stage], t: f32, i: usize) -> f32 {
    if t < 0.0 || i >= stages.len() {
        return 0.0;
    }
    ((t - start(stages, i)) / stages[i].dur).clamp(0.0, 1.0)
}

pub fn sm(x: f32) -> f32 {
    let u = x.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}
