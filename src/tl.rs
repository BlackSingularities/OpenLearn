//! Laboratoria zakładek (jak w dawnej wersji webowej): każda zakładka ma własną małą symulację, która co klatkę
//! ustawia położenie samolotu i wychylenia sterów; nakładka (`ui::lab`) rysuje siły, strugi i ramkę z obliczeniami.
//! Na razie skrzydło: wzór na siłę nośną, spoilery, wiry brzegowe, siły w zakręcie, lotki i przechylanie oraz
//! plaster skrzydła (budowa profilu, opływ, rozkład ciśnienia, przeciągnięcie, klapy i sloty w przekroju).

use crate::lesson::{SceneState, EP};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TlMode {
    /// Skrzydło: wzór na siłę nośną, spoilery, wiry brzegowe, siły w zakręcie.
    Lift,
    Spoiler,
    Vortex,
    Turn,
    /// Plaster skrzydła: budowa profilu, opływ, rozkład ciśnienia, przeciągnięcie, klapy i sloty.
    Profile,
    Flow,
    Pressure,
    Stall,
    Flaps,
    /// Skrzydło: lotki i przechylanie (sidestick zadaje prędkość przechylania).
    Roll,
}

impl TlMode {
    /// Zakładka na cienkim plastrze lewego skrzydła.
    pub fn slice(self) -> bool {
        matches!(self, TlMode::Profile | TlMode::Flow | TlMode::Pressure | TlMode::Stall | TlMode::Flaps)
    }
}

pub const G0: f32 = 9.81;

/// Położenie samolotu i stery wyliczone przez symulację (stopnie; stery −1…1 jak w modelu).
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub bank: f32,
    pub pitch: f32,
    pub yaw: f32,
    pub lift: f32,
    pub roll_s: f32,
    pub pitch_s: f32,
    pub yaw_s: f32,
    /// Spoilery i klapy (0–1 jak w modelu) i samolot na ziemi.
    pub spoil: f32,
    pub flaps: f32,
    pub ground: bool,
    /// Oś obrotu samolotu (domyślnie środek ciężkości).
    pub pivot: Option<glam::Vec3>,
    pub thrust: Option<f32>,
}

/// Stan małych symulacji (zerowany przy zmianie zakładki).
#[derive(Clone, Debug, Default)]
pub struct Sim {
    pub mode: Option<TlMode>,
    pub t: f32,
    pub pose: Pose,
    /// Przechylanie: przechylenie (°), prędkość przechylania (°/s), wychylenie lotek (−1…1).
    pub b: f32,
    pub p: f32,
    pub da: f32,
    /// Zakręt: kurs (°); wzór na siłę nośną: uniesienie samolotu (m); klapy dojeżdżające do konfiguracji.
    pub hdg: f32,
    lift_s: f32,
    pub th: f32,
    /// Ujęcie kamery zależne od ustawień zakładki (np. ujęcie wirów, widok 3D wycinka).
    pub view_key: i32,
    /// Opływ plastra skrzydła: cząstki i linie czasu.
    pub flow: crate::wl::Flow,
}

/// Parametry zakładki z suwaków.
pub struct Params {
    pub v_kmh: f32,
    pub h: f32,
    pub cl: f32,
    pub mass: f32,
    pub bank: f32,
    pub use_: usize,
    pub fence: bool,
    pub follower: bool,
    pub cam: usize,
    pub alpha: f32,
    pub time_lines: bool,
    pub pressure: bool,
    pub labels: bool,
    /// Widok 3D większego wycinka skrzydła, konfiguracja klap, sidestick w bok.
    pub dim: bool,
    pub cfg: usize,
    pub stick: f32,
    /// Profil NACA do porównania (0 – bez porównania, 1–4 – `wl::NACA`).
    pub profile: usize,
}

impl Params {
    pub fn of(s: &SceneState) -> Self {
        Self {
            v_kmh: s.e(EP::Vel).max(100.0),
            h: s.e(EP::WHeight),
            cl: s.e(EP::WCl).max(0.05),
            mass: s.e(EP::WMass),
            bank: s.e(EP::WBank),
            use_: (s.e(EP::WUse).round() as usize).min(2),
            fence: s.on(EP::Fence),
            follower: s.on(EP::WFollow),
            cam: (s.e(EP::WCam).round() as usize).min(3),
            alpha: s.e(EP::WAlpha),
            time_lines: s.on(EP::WView),
            pressure: s.on(EP::WPress),
            labels: s.on(EP::WLabels),
            dim: s.on(EP::WDim),
            cfg: (s.e(EP::WCfg).round() as usize).min(3),
            stick: s.e(EP::WStick).clamp(-1.0, 1.0),
            profile: (s.e(EP::WProfile).round() as usize).min(crate::wl::NACA.len()),
        }
    }
}

impl Sim {
    pub fn step(&mut self, mode: TlMode, pr: &Params, dt: f32) {
        if self.mode != Some(mode) {
            *self = Sim { mode: Some(mode), hdg: 66.0, view_key: view_key(mode, pr), ..Default::default() };
        }
        self.view_key = view_key(mode, pr);
        let dt = dt.min(0.05);
        self.t += dt;
        match mode {
            TlMode::Lift => {
                let s = crate::wl::lift_state(pr);
                let want = ((s.ratio - 1.0) * 3.0).clamp(-1.0, 1.0) * 3.0;
                self.lift_s += (want - self.lift_s) * (dt * 1.5).min(1.0);
                self.pose = Pose { lift: self.lift_s, ..Default::default() };
            }
            TlMode::Turn => {
                let t = crate::wl::turn(pr);
                self.hdg = (self.hdg + dt * t.omega).rem_euclid(360.0);
                self.pose = Pose { bank: pr.bank, ..Default::default() };
            }
            TlMode::Spoiler => {
                // hamulce w locie (25°), po przyziemieniu (50°), pomoc lotkom – przechylanie w prawo
                let (sp, roll, ground) = match pr.use_ {
                    0 => (0.5, 0.0, false),
                    1 => (1.0, 0.0, true),
                    _ => (0.0, 0.3, false),
                };
                self.pose = Pose { spoil: sp, roll_s: roll, ground, flaps: if ground { 1.0 } else { 0.0 }, thrust: Some(if pr.use_ == 2 { 0.6 } else { 0.2 }), ..Default::default() };
            }
            TlMode::Vortex => {
                self.pose = Pose { flaps: if pr.cl >= 0.9 { 0.75 } else { 0.0 }, ..Default::default() };
            }
            TlMode::Profile | TlMode::Flow | TlMode::Pressure | TlMode::Stall => {
                let a = pr.alpha;
                let lines = mode == TlMode::Flow && pr.time_lines;
                self.flow.step(a.to_radians(), lines, pr.dim, dt);
                self.pose = Pose { pitch: a, pivot: Some(crate::wl::section().pivot), ..Default::default() };
            }
            TlMode::Flaps => {
                // klapy i sloty dojeżdżają płynnie do wybranej konfiguracji (prawdziwa mechanizacja skrzydła)
                let want = crate::wl::CONFIGS[pr.cfg].f;
                self.th += (want - self.th) * (dt * 1.6).min(1.0);
                self.pose = Pose { pitch: 3.0, flaps: self.th, pivot: Some(crate::wl::section().pivot), ..Default::default() };
            }
            TlMode::Roll => {
                // prawo sterowania normalne: sidestick zadaje prędkość przechylania (do 15°/s), puszczony – samolot
                // trzyma przechylenie do 33°, powyżej sam wraca do 33°; więcej niż 67° nie pozwoli
                let mut pc = 15.0 * pr.stick;
                if pr.stick.abs() < 0.05 && self.b.abs() > 33.0 {
                    pc = -self.b.signum() * ((self.b.abs() - 33.0) * 0.8).min(5.0);
                }
                if self.b.abs() >= 67.0 && pc * self.b > 0.0 {
                    pc = 0.0;
                }
                let p0 = self.p;
                self.p += (pc - self.p) * (dt / 0.45).min(1.0);
                self.b = (self.b + self.p * dt).clamp(-67.0, 67.0);
                // lotki: wychylenie podtrzymujące obrót (tłumienie) i chwilowo większe przy rozpędzaniu
                self.da = ((self.p / 15.0) * 0.55 + (pc - p0) / 15.0 * 0.6).clamp(-1.0, 1.0);
                let v = 250.0 / 1.944;
                let omega = if self.b.abs() > 0.5 { (G0 * self.b.to_radians().tan() / v).to_degrees() } else { 0.0 };
                self.hdg = (self.hdg + dt * omega).rem_euclid(360.0);
                self.pose = Pose { bank: self.b, roll_s: self.da, ..Default::default() };
            }
        }
    }
}

/// Klucz ujęcia kamery: zmiana ustawienia, które wymaga innego ujęcia.
pub fn view_key(mode: TlMode, pr: &Params) -> i32 {
    match mode {
        TlMode::Vortex => pr.cam as i32,
        m if m.slice() => pr.dim as i32,
        _ => 0,
    }
}

/// Ujęcie (oko, cel) dla klucza ujęcia.
pub fn view_of(mode: TlMode, key: i32) -> Option<(glam::Vec3, glam::Vec3)> {
    use glam::Vec3 as V;
    match (mode, key) {
        (TlMode::Vortex, 1) => Some((V::new(32.0, 4.0, 82.0), V::new(38.0, -3.0, 0.0))),
        (TlMode::Vortex, 2) => Some((V::new(38.0, 88.0, 6.0), V::new(38.0, 0.0, 0.0))),
        (TlMode::Vortex, 3) => Some((V::new(-2.0, 5.0, 28.0), V::new(5.0, 0.3, 15.5))),
        (TlMode::Vortex, _) => Some((V::new(62.0, 17.0, 46.0), V::new(18.0, -1.5, 0.0))),
        // plaster skrzydła: z boku od końca skrzydła albo (widok 3D) z góry na większy wycinek z silnikiem
        (m, k) if m.slice() => {
            let p = crate::wl::section().pivot;
            Some(match (m, k) {
                (_, 1) => (V::new(p.x - 4.0, p.y + 4.5, p.z + 9.0), V::new(p.x + 0.3, p.y - 0.3, p.z - 2.5)),
                (TlMode::Flaps, _) => (V::new(p.x + 0.4, p.y + 0.5, p.z + 6.2), V::new(p.x + 0.3, p.y - 0.25, p.z)),
                _ => (V::new(p.x + 0.4, p.y + 0.4, p.z + 5.6), V::new(p.x + 0.1, p.y + 0.1, p.z)),
            })
        }
        _ => None,
    }
}

/// Punkt wewnątrz wielokąta (x, y).
pub fn inside(poly: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut r = false;
    let n = poly.len();
    if n == 0 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            r = !r;
        }
        j = i;
    }
    r
}
