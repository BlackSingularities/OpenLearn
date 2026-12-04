//! Kamera orbitująca wokół celu z płynnymi przelotami między ujęciami zakładek.

use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub eye: Vec3,
    pub target: Vec3,
}

/// Ujęcie we współrzędnych sferycznych wokół celu (przelot nie przechodzi przez model).
#[derive(Clone, Copy, Debug)]
struct Orbit {
    target: Vec3,
    yaw: f32,
    pitch: f32,
    dist: f32,
}

impl Orbit {
    fn from_shot(s: Shot) -> Self {
        let d = s.eye - s.target;
        let dist = d.length().max(0.05);
        Self { target: s.target, yaw: d.z.atan2(d.x), pitch: (d.y / dist).clamp(-1.0, 1.0).asin(), dist }
    }
    fn eye(&self) -> Vec3 {
        self.target + Vec3::new(self.pitch.cos() * self.yaw.cos(), self.pitch.sin(), self.pitch.cos() * self.yaw.sin()) * self.dist
    }
}

pub struct Camera {
    cur: Orbit,
    from: Orbit,
    to: Orbit,
    /// Postęp przelotu 0–1 (1 – na miejscu).
    t: f32,
    pub fov: f32,
    /// Kamera we wnętrzu (bliższa płaszczyzna, wolniejszy zoom).
    pub inside: bool,
    /// Najmniejszy poziomy kąt widzenia (radiany) – zwykle 56°, w szerokich ujęciach więcej.
    pub min_hfov: f32,
    /// Ujęcie przypięte do samolotu (kokpit): oko i cel w układzie samolotu – kamera jedzie razem z nim,
    /// a „góra” obrazu to góra kabiny.
    local: Option<Shot>,
    anchor: Mat4,
    /// „Góra” obrazu w ujęciu przypiętym (układ samolotu).
    local_up: Vec3,
    up_from: Vec3,
    up_to: Vec3,
}

/// Ujęcie przeliczone z układu samolotu do świata.
fn world_of(s: Shot, m: Mat4) -> Shot {
    Shot { eye: m.transform_point3(s.eye), target: m.transform_point3(s.target) }
}

impl Camera {
    pub fn new(s: Shot) -> Self {
        let o = Orbit::from_shot(s);
        Self { cur: o, from: o, to: o, t: 1.0, fov: 38f32.to_radians(), inside: false, min_hfov: 56f32.to_radians(), local: None, anchor: Mat4::IDENTITY, local_up: Vec3::Y, up_from: Vec3::Y, up_to: Vec3::Y }
    }

    /// Przelot do nowego ujęcia (czas zależy od odległości).
    pub fn fly_to(&mut self, s: Shot, inside: bool) {
        self.min_hfov = 56f32.to_radians();
        self.up_from = self.up();
        self.up_to = Vec3::Y;
        self.local = None;
        self.start_flight(s, inside);
    }

    /// Przelot do ujęcia w układzie samolotu (`anchor` – położenie samolotu); potem kamera jedzie z samolotem.
    pub fn fly_to_local(&mut self, s: Shot, up: Vec3, anchor: Mat4) {
        self.min_hfov = 56f32.to_radians();
        self.up_from = self.up();
        self.anchor = anchor;
        self.local_up = up;
        self.up_to = anchor.transform_vector3(up).normalize_or_zero();
        self.start_flight(world_of(s, anchor), true);
        self.local = Some(s);
    }

    /// Nowe położenie samolotu dla ujęcia przypiętego (co klatkę).
    pub fn track(&mut self, anchor: Mat4) {
        let Some(s) = self.local else { return };
        self.anchor = anchor;
        self.up_to = anchor.transform_vector3(self.local_up).normalize_or_zero();
        let mut to = Orbit::from_shot(world_of(s, anchor));
        let tau = std::f32::consts::TAU;
        let base = if self.t < 1.0 { self.from.yaw } else { self.cur.yaw };
        while to.yaw - base > std::f32::consts::PI {
            to.yaw -= tau;
        }
        while to.yaw - base < -std::f32::consts::PI {
            to.yaw += tau;
        }
        self.to = to;
        if self.t >= 1.0 {
            self.cur = to;
        }
    }

    /// Kamera przypięta do samolotu (ujęcie w kokpicie).
    pub fn anchored(&self) -> bool {
        self.local.is_some()
    }

    /// Kierunek „w górę” obrazu.
    fn up(&self) -> Vec3 {
        let k = { let x = self.t; x * x * x * (x * (x * 6.0 - 15.0) + 10.0) };
        self.up_from.lerp(self.up_to, k).normalize_or_zero()
    }

    fn start_flight(&mut self, s: Shot, inside: bool) {
        self.from = self.cur;
        let mut to = Orbit::from_shot(s);
        // najkrótsza droga dookoła
        let tau = std::f32::consts::TAU;
        while to.yaw - self.from.yaw > std::f32::consts::PI {
            to.yaw -= tau;
        }
        while to.yaw - self.from.yaw < -std::f32::consts::PI {
            to.yaw += tau;
        }
        self.to = to;
        self.t = 0.0;
        self.inside = inside;
    }

    /// Ujęcie od razu, bez przelotu.
    pub fn set(&mut self, s: Shot) {
        self.local = None;
        self.up_from = Vec3::Y;
        self.up_to = Vec3::Y;
        self.cur = Orbit::from_shot(s);
        self.to = self.cur;
        self.t = 1.0;
        self.inside = false;
    }

    /// Ujęcie docelowe (oko, cel) i czy kamera jest we wnętrzu.
    pub fn shot(&self) -> (Shot, bool) {
        (Shot { eye: self.to.eye(), target: self.to.target }, self.inside)
    }

    pub fn flying(&self) -> bool {
        self.t < 1.0
    }

    /// Krok animacji; zwraca `true`, gdy obraz się zmienił.
    pub fn update(&mut self, dt: f32) -> bool {
        if self.t >= 1.0 {
            return false;
        }
        let span = (self.from.target - self.to.target).length() + (self.from.dist - self.to.dist).abs();
        let dur = (0.9 + span / 90.0).min(2.2);
        self.t = (self.t + dt / dur).min(1.0);
        let k = { let x = self.t; x * x * x * (x * (x * 6.0 - 15.0) + 10.0) };
        let (a, b) = (self.from, self.to);
        // dystans po skali logarytmicznej, a w połowie przelotu lekkie odsunięcie – widać, dokąd lecimy
        let lift = (k * std::f32::consts::PI).sin() * ((a.target - b.target).length() * 0.25).min(30.0);
        self.cur = Orbit {
            target: a.target.lerp(b.target, k),
            yaw: a.yaw + (b.yaw - a.yaw) * k,
            pitch: a.pitch + (b.pitch - a.pitch) * k,
            dist: (a.dist.ln() + (b.dist.ln() - a.dist.ln()) * k).exp() + lift,
        };
        true
    }

    /// Ręczne sterowanie kamerą odpina ją od samolotu (zostaje w miejscu, z poziomym horyzontem).
    fn detach(&mut self) {
        if self.local.take().is_some() {
            self.up_from = Vec3::Y;
            self.up_to = Vec3::Y;
        }
    }

    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.detach();
        self.t = 1.0;
        let k = if self.inside { 0.0035 } else { 0.006 };
        self.cur.yaw += dx * k;
        self.cur.pitch = (self.cur.pitch + dy * k).clamp(-1.45, 1.45);
        self.clamp_ground();
    }

    pub fn zoom(&mut self, steps: f32) {
        self.detach();
        self.t = 1.0;
        let min = if self.inside { 0.15 } else { 1.5 };
        self.cur.dist = (self.cur.dist * (1.0 - steps * 0.12).clamp(0.5, 1.6)).clamp(min, 400.0);
        self.clamp_ground();
    }

    pub fn pan(&mut self, dx: f32, dy: f32, aspect_h: f32) {
        self.detach();
        self.t = 1.0;
        let eye = self.cur.eye();
        let fwd = (self.cur.target - eye).normalize();
        let right = fwd.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(fwd);
        let k = self.cur.dist * (self.fov / 2.0).tan() * 2.4 / aspect_h.max(1.0);
        self.cur.target += (-right * dx + up * dy) * k;
    }

    pub fn eye(&self) -> Vec3 {
        self.cur.eye()
    }

    /// Kamera nie schodzi pod płytę lotniska.
    fn clamp_ground(&mut self) {
        let floor = crate::model::a350::GROUND + 0.4;
        let min = ((floor - self.cur.target.y) / self.cur.dist).clamp(-1.0, 1.0).asin();
        self.cur.pitch = self.cur.pitch.max(min);
    }

    pub fn target(&self) -> Vec3 {
        self.cur.target
    }

    /// Macierz widok×rzut z odwróconą głębią (bliżej = 1).
    pub fn view_proj(&self, aspect: f32) -> Mat4 {
        let near = if self.inside { 0.03 } else { (self.cur.dist * 0.01).clamp(0.05, 1.0) };
        // wąski widok (panel boczny zabiera miejsce): poziomy kąt widzenia nie mniejszy niż `min_hfov` (zwykle 56°)
        let fov = self.fov.max(2.0 * ((self.min_hfov / 2.0).tan() / aspect.max(0.2)).atan());
        let proj = Mat4::perspective_infinite_reverse_rh(fov, aspect, near);
        let up = self.up();
        let up = if up.length_squared() < 0.5 { Vec3::Y } else { up };
        proj * Mat4::look_at_rh(self.cur.eye(), self.cur.target, up)
    }

    /// Promień z kamery przez punkt ekranu (współrzędne znormalizowane −1…1).
    pub fn ray(&self, aspect: f32, ndc: [f32; 2]) -> (Vec3, Vec3) {
        let inv = self.view_proj(aspect).inverse();
        let a = inv.project_point3(Vec3::new(ndc[0], ndc[1], 1.0));
        let b = inv.project_point3(Vec3::new(ndc[0], ndc[1], 0.01));
        (a, (b - a).normalize())
    }
}
