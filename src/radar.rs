//! Radar pogodowy: komórki opadów (burze, deszcz, mikroburst), to, co z nich „widzi” radar (odbiciowość w dBZ,
//! wiązka o szerokości ok. 3,5°, odbicia od ziemi, turbulencje), oraz symulacja zakładek modułu radaru
//! (przemiatanie anteny, omijanie burzy, podejście przez uskok wiatru).
//!
//! Układ świata: mile morskie (NM), X – w prawo od początkowego kursu, Y – do przodu; wysokość w stopach.

/// Komórka opadów: środek (NM), promień rdzenia (NM), szczytowa odbiciowość (dBZ), wierzchołek (ft).
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub peak: f32,
    pub top: f32,
    pub turb: bool,
    pub hail: bool,
    pub ws: bool,
    pub seed: f32,
}

const fn cell(x: f32, y: f32, r: f32, peak: f32, top: f32, turb: bool, hail: bool, seed: f32) -> Cell {
    Cell { x, y, r, peak, top, turb, hail, ws: false, seed }
}

/// Poziom zamarzania (ft).
pub const FZL: f32 = 16000.0;
/// Połowa szerokości wiązki (°): antena ok. 76 cm, pasmo X (9,3 GHz).
pub const BEAM_HALF: f32 = 1.75;
pub const FT_NM: f32 = 6076.0;
/// Okno wysokości trybu AUTO (ft).
pub const PATH_BAND: f32 = 4000.0;

fn hash(i: i32, j: i32) -> f32 {
    let mut h = (i as u32).wrapping_mul(374761393).wrapping_add((j as u32).wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    (h ^ (h >> 16)) as f32 / 4294967295.0
}

fn vnoise(x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - i as f32, y - j as f32);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (a, b, c, d) = (hash(i, j), hash(i + 1, j), hash(i, j + 1), hash(i + 1, j + 1));
    a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy
}

/// Szum fraktalny −1…1 (poszarpane brzegi chmur).
pub fn fbm(x: f32, y: f32) -> f32 {
    (vnoise(x, y) * 0.55 + vnoise(x * 2.13 + 5.2, y * 2.13 + 3.1) * 0.3 + vnoise(x * 4.37 + 11.7, y * 4.37 + 7.3) * 0.15) * 2.0 - 1.0
}

/// Odbiciowość komórki w punkcie (dBZ; −99 – brak echa) i „odległość” od środka (d² w promieniach).
pub fn cell_dbz(c: &Cell, x: f32, y: f32, h: f32) -> (f32, f32) {
    let n = fbm(x * 0.42 + c.seed, y * 0.42 - c.seed);
    let d2 = ((x - c.x).powi(2) + (y - c.y).powi(2)) / (c.r * c.r) * (1.0 + 0.45 * n);
    if d2 > 4.5 || h > c.top + 800.0 {
        return (-99.0, d2);
    }
    let mut v = c.peak - 22.0 * d2 + 5.0 * n;
    if h > c.top {
        v -= (h - c.top) / 40.0;
    }
    if h > FZL {
        let k = ((h - FZL) / (c.top - FZL).max(2000.0)).min(1.0);
        v -= if c.hail { 2.0 + 6.0 * k.powf(1.6) } else { 4.0 + 11.0 * k.powf(1.6) };
    }
    (v, d2)
}

/// Najsilniejsze echo wszystkich komórek: dBZ, indeks komórki, d².
pub fn field_dbz(cells: &[Cell], x: f32, y: f32, h: f32) -> (f32, i32, f32) {
    let mut best = (-99.0, -1, 9.0);
    for (i, c) in cells.iter().enumerate() {
        let (v, d2) = cell_dbz(c, x, y, h);
        if v > best.0 {
            best = (v, i as i32, d2);
        }
    }
    best
}

/// Kolor echa na ND: magenta, czerwony, żółty, zielony (od 50, 40, 30, 20 dBZ).
pub const LEVELS: [(f32, [u8; 3], &str, &str); 4] = [
    (50.0, [255, 79, 216], "magenta", "ponad 50 mm/h – ulewa z gradem"),
    (40.0, [255, 42, 31], "czerwony", "12–50 mm/h – bardzo silny opad"),
    (30.0, [243, 226, 58], "żółty", "4–12 mm/h – silny opad"),
    (20.0, [25, 195, 58], "zielony", "1–4 mm/h – umiarkowany opad"),
];

pub fn level_of(dbz: f32) -> Option<[u8; 3]> {
    LEVELS.iter().find(|l| dbz >= l.0).map(|l| l.1)
}

/// Samolot w świecie: X, Y (NM), kurs względem trasy (°, w prawo +), wysokość (ft).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ac {
    pub x: f32,
    pub y: f32,
    pub hdg: f32,
    pub alt: f32,
}

/// Punkt w odległości `r` (NM) pod kątem `az` (°, w prawo +) od samolotu.
pub fn world_at(ac: &Ac, r: f32, az: f32) -> (f32, f32) {
    let a = (ac.hdg + az).to_radians();
    (ac.x + r * a.sin(), ac.y + r * a.cos())
}

/// Wysokość środka wiązki (ft) w odległości `r` przy pochyleniu `tilt` – z krzywizną Ziemi.
pub fn beam_center(alt: f32, r: f32, tilt: f32) -> f32 {
    alt + r * FT_NM * tilt.to_radians().tan() - 0.66 * r * r
}

pub fn beam_half(r: f32) -> f32 {
    r * FT_NM * BEAM_HALF.to_radians().tan()
}

/// Ustawienia radaru.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opts {
    /// AUTO – radar z pamięcią 3D: echo w oknie ±4000 ft wokół drogi samolotu, bez odbić od ziemi.
    pub auto: bool,
    pub tilt: f32,
    /// Tłumienie odbić od ziemi (tryb ręczny).
    pub gcs: bool,
    /// WX+T: turbulencje do 40 NM.
    pub turb: bool,
}

/// Próbka radaru: dBZ, echo pod drogą (kreskowane), turbulencja, odbicie od ziemi, wysokość echa.
#[derive(Clone, Copy, Debug, Default)]
pub struct Echo {
    pub v: f32,
    pub below: bool,
    pub turb: bool,
    pub ground: bool,
    pub h: f32,
}

pub fn sample(cells: &[Cell], o: &Opts, ac: &Ac, r: f32, az: f32) -> Echo {
    let (x, y) = world_at(ac, r, az);
    let mut out = Echo { v: -99.0, ..Default::default() };
    let mut ci = -1;
    let mut d2 = 9.0;
    if o.auto {
        for k in -2..=2 {
            let h = ac.alt + k as f32 * PATH_BAND / 2.0;
            if h < 0.0 {
                continue;
            }
            let (v, i, d) = field_dbz(cells, x, y, h);
            if v > out.v {
                out.v = v;
                out.h = h;
                ci = i;
                d2 = d;
            }
        }
        if out.v < 20.0 {
            for f in [0.2f32, 0.45, 0.7] {
                let h = (ac.alt - PATH_BAND) * f;
                if h < 500.0 {
                    continue;
                }
                let (v, i, d) = field_dbz(cells, x, y, h);
                if v >= 20.0 && v > out.v {
                    out = Echo { v, below: true, h, ..out };
                    ci = i;
                    d2 = d;
                }
            }
        }
    } else {
        let hc = beam_center(ac.alt, r, o.tilt);
        let hw = beam_half(r);
        for k in -2..=2 {
            let h = hc + k as f32 * hw / 2.0;
            if h < 0.0 {
                continue;
            }
            let (v, i, d) = field_dbz(cells, x, y, h);
            if v > out.v {
                out.v = v;
                out.h = h;
                ci = i;
                d2 = d;
            }
        }
        let low = hc - hw;
        if low < 0.0 {
            let f = (-low / (2.0 * hw)).min(1.0);
            let g = 26.0 + 20.0 * fbm(x * 0.9 + 40.0, y * 0.9 - 17.0) - (1.0 - f) * 14.0 - if o.gcs { 30.0 } else { 0.0 };
            if g > out.v {
                out = Echo { v: g, ground: true, h: 0.0, ..out };
            }
        }
    }
    if o.turb && r <= 40.0 && ci >= 0 && cells[ci as usize].turb && out.v >= 20.0 && !out.ground && d2 < 0.75 {
        out.turb = true;
    }
    out
}

/// Scenariusz pogody zakładki.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    Line,
    Cb,
    Rain,
    Squall,
    Avoid,
    Pws,
}

pub fn scenario_cells(s: Scenario) -> Vec<Cell> {
    match s {
        Scenario::Cb => vec![cell(-2.0, 30.0, 6.5, 58.0, 45000.0, true, true, 1.3), cell(5.0, 37.0, 3.0, 38.0, 30000.0, false, false, 7.1)],
        Scenario::Rain => vec![cell(0.0, 32.0, 15.0, 34.0, 18000.0, false, false, 2.2), cell(-12.0, 20.0, 8.0, 29.0, 15000.0, false, false, 9.4), cell(14.0, 44.0, 7.0, 31.0, 16000.0, false, false, 4.8)],
        Scenario::Squall => [-30.0f32, -18.0, -7.0, 4.0, 15.0, 27.0]
            .iter()
            .enumerate()
            .map(|(i, &x)| cell(x, 34.0 + (i % 2) as f32 * 4.0, 4.0 + (i % 3) as f32, 44.0 + ((i * 5) % 12) as f32, 36000.0 + ((i * 3000) % 9000) as f32, i % 2 == 0, i % 2 == 0, 3.0 + i as f32 * 1.7))
            .collect(),
        Scenario::Avoid => vec![cell(0.0, 45.0, 6.0, 56.0, 43000.0, true, true, 5.5), cell(9.0, 52.0, 4.0, 42.0, 34000.0, true, false, 8.2), cell(15.0, 66.0, 3.0, 37.0, 30000.0, false, false, 1.9)],
        Scenario::Pws => vec![Cell { ws: true, ..cell(0.0, 4.2, 0.75, 49.0, 20000.0, false, false, 6.6) }, cell(0.5, 4.7, 1.7, 31.0, 18000.0, false, false, 2.9)],
        Scenario::Line => vec![
            cell(-12.0, 28.0, 7.0, 56.0, 44000.0, true, true, 1.1),
            cell(8.0, 38.0, 5.5, 49.0, 41000.0, true, false, 4.4),
            cell(19.0, 20.0, 4.0, 40.0, 26000.0, false, false, 7.7),
            cell(-2.0, 58.0, 8.0, 50.0, 42000.0, true, false, 2.5),
            cell(-27.0, 47.0, 5.0, 38.0, 23000.0, false, false, 9.9),
            cell(24.0, 55.0, 6.0, 43.0, 38000.0, false, false, 6.2),
            cell(-6.0, 12.0, 3.0, 31.0, 15000.0, false, false, 8.8),
        ],
    }
}

/// Zakładka modułu radaru.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RMode {
    /// Strona główna: samolot na ziemi, owiewka otwarta.
    Home,
    Scan,
    Colors,
    Tilt,
    Turb,
    Pws,
    Avoid,
}

/// Skala miniatury pogody w scenie: metry na NM (poziomo) i na stopę (pionowo).
#[derive(Clone, Copy, Debug)]
pub struct Scale {
    pub k: f32,
    pub kv: f32,
}

/// Konfiguracja zakładki z parametrów (wartości kontrolek).
#[derive(Clone, Copy, Debug)]
pub struct Conf {
    pub scenario: Scenario,
    pub opts: Opts,
    pub range: f32,
    pub alt: f32,
    pub moving: bool,
    pub vd: bool,
    pub scale: Scale,
}

/// Wartości kontrolek zakładek radaru.
#[derive(Clone, Copy, Debug)]
pub struct Params {
    pub tilt: f32,
    pub range: f32,
    pub storm: i32,
    pub auto: bool,
    pub fl: f32,
    pub gcs: bool,
    pub wxt: bool,
    pub pws_on: bool,
    pub side_down: bool,
}

pub const MB_Y: f32 = 4.2;
const V_APP: f32 = 140.0;
pub const K_AVOID: f32 = 22.0;
pub const K_PWS: f32 = 7.0;

pub fn conf(mode: RMode, p: &Params) -> Conf {
    let base = Opts { auto: true, tilt: -1.5, gcs: true, turb: false };
    let sc = Scale { k: 4.0, kv: 0.0012 };
    let c = |scenario, opts, range, alt, moving, vd, scale| Conf { scenario, opts, range, alt, moving, vd, scale };
    match mode {
        RMode::Scan => c(Scenario::Line, Opts { auto: false, tilt: p.tilt, ..base }, p.range, 35000.0, false, false, sc),
        RMode::Colors => c([Scenario::Cb, Scenario::Squall, Scenario::Rain][p.storm.clamp(0, 2) as usize], base, 80.0, 35000.0, false, true, sc),
        RMode::Tilt => c(Scenario::Line, Opts { auto: p.auto, tilt: p.tilt, gcs: p.gcs, turb: false }, 80.0, p.fl * 100.0, false, true, sc),
        RMode::Turb => c(Scenario::Line, Opts { turb: p.wxt, ..base }, 80.0, 35000.0, false, false, sc),
        RMode::Pws => c(Scenario::Pws, Opts { turb: true, ..base }, 10.0, 1800.0, true, false, Scale { k: 26.0, kv: 0.026 }),
        RMode::Avoid => c(Scenario::Avoid, Opts { turb: true, ..base }, 80.0, 35000.0, true, true, sc),
        RMode::Home => c(Scenario::Line, base, 80.0, 35000.0, false, false, sc),
    }
}

/// Stan symulacji radaru (wspólny dla anteny w modelu, miniatury pogody, ekranów).
#[derive(Clone, Debug)]
pub struct Sim {
    pub ac: Ac,
    /// Kąt przemiatania anteny (°, w prawo +), kierunek i bieżące pochylenie anteny.
    pub az: f32,
    pub dir: f32,
    pub tilt_now: f32,
    /// Otwarcie owiewki 0–1.
    pub open: f32,
    pub t: f32,
    pub pitch: f32,
    pub bank: f32,
    pub gs: f32,
    pub vs: f32,
    pub phase: String,
    /// PWS: 0 – brak, 1 – ostrzeżenie, 2 – alarm; alarm reakcyjny; odejście na drugi krąg.
    pub ws: u8,
    pub ws_react: bool,
    pub ga: bool,
    pub hdg_t: f32,
    pub off: bool,
    key: (Option<RMode>, i32, bool, bool),
    pub cells: Vec<Cell>,
    pub scenario: Option<Scenario>,
    /// Ślad echa: miejsca, w które trafiła wiązka (X, Y NM, wysokość ft), kolor i czas.
    pub echoes: Vec<(f32, f32, f32, [u8; 3], f32)>,
}

impl Default for Sim {
    fn default() -> Self {
        Self {
            ac: Ac { x: 0.0, y: 0.0, hdg: 0.0, alt: 35000.0 },
            az: 0.0,
            dir: 1.0,
            tilt_now: -1.5,
            open: 0.0,
            t: 0.0,
            pitch: 2.5,
            bank: 0.0,
            gs: 480.0,
            vs: 0.0,
            phase: String::new(),
            ws: 0,
            ws_react: false,
            ga: false,
            hdg_t: 0.0,
            off: false,
            key: (None, 0, false, false),
            cells: Vec::new(),
            scenario: None,
            echoes: Vec::new(),
        }
    }
}

impl Sim {
    /// Krok symulacji; `open_wanted` – owiewka otwarta (strona główna na ziemi).
    pub fn step(&mut self, mode: Option<RMode>, p: &Params, open_wanted: bool, dt: f32) {
        let dt = dt.min(0.05);
        let target_open = if mode == Some(RMode::Home) && open_wanted { 1.0 } else { 0.0 };
        self.open += (target_open - self.open).signum() * (target_open - self.open).abs().min(dt * 0.6);
        let Some(mode) = mode else {
            // poza modułem radaru antena stoi na wprost
            self.az += (0.0 - self.az) * (dt * 2.0).min(1.0);
            return;
        };
        let cf = conf(mode, p);
        let key = (Some(mode), p.storm, p.side_down, p.pws_on);
        if key != self.key {
            let (open, az, dir) = (self.open, self.az, self.dir);
            *self = Sim { open, az, dir, key, ..Sim::default() };
            self.ac.alt = cf.alt;
        }
        if self.scenario != Some(cf.scenario) {
            self.scenario = Some(cf.scenario);
            self.cells = scenario_cells(cf.scenario);
        }
        if !matches!(mode, RMode::Pws | RMode::Avoid) {
            self.ac.alt = cf.alt;
        }
        // przemiatanie ±80°, ok. 45°/s (na ziemi wolniej – tylko pokaz ruchu)
        self.az += self.dir * if mode == RMode::Home { 22.0 } else { 45.0 } * dt;
        if self.az.abs() > 80.0 {
            self.az = self.az.signum() * 80.0;
            self.dir = -self.dir;
            if cf.opts.auto {
                self.tilt_now = if self.tilt_now > -1.5 { -3.2 } else { -0.4 };
            }
        }
        if !cf.opts.auto {
            self.tilt_now = cf.opts.tilt;
        }
        self.t += dt;
        if mode != RMode::Home {
            let o = Opts { tilt: self.tilt_now, ..cf.opts };
            for k in 1..=28 {
                let r = cf.range * k as f32 / 28.0;
                let e = sample(&self.cells, &o, &self.ac, r, self.az);
                if let Some(c) = level_of(e.v) {
                    let (x, y) = world_at(&self.ac, r, self.az);
                    let c = if e.turb { [255, 79, 216] } else if e.ground { [194, 120, 60] } else { c };
                    self.echoes.push((x, y, e.h, c, self.t));
                }
            }
            let t = self.t;
            self.echoes.retain(|e| t - e.4 < 1.4);
        } else {
            self.echoes.clear();
        }
        match mode {
            RMode::Avoid => self.step_avoid(dt, if p.side_down { 1.0 } else { -1.0 }),
            RMode::Pws => self.step_pws(dt, p.pws_on),
            _ => {}
        }
    }

    fn step_avoid(&mut self, dt: f32, side: f32) {
        let ds = dt * K_AVOID;
        let v = 480.0 / 3600.0;
        let (sy, sr) = (45.0f32, 6.0f32);
        let off = side * 26.0;
        let a = self.ac;
        if a.y < 12.0 {
            self.hdg_t = 0.0;
            self.phase = format!("lot po trasie – burza na radarze ok. {:.0} NM przed samolotem", sy - a.y - sr);
        } else if a.x.abs() < off.abs() - 0.5 && a.y < sy + sr + 8.0 {
            self.hdg_t = side * 45.0;
            self.phase = format!("zboczenie z trasy – kurs {}", if side < 0.0 { "w lewo, pod wiatr" } else { "w prawo, z wiatrem" });
        } else if a.y < sy + sr + 10.0 {
            self.hdg_t = 0.0;
            self.phase = format!("obok burzy – ok. {:.0} NM od jej brzegu", a.x.abs() - sr);
        } else if a.x.abs() > 0.6 {
            self.hdg_t = -a.x.signum() * 45.0;
            self.phase = "powrót na trasę".into();
        } else {
            self.hdg_t = 0.0;
            self.phase = "znów na trasie".into();
        }
        let err = self.hdg_t - self.ac.hdg;
        self.ac.hdg += err.signum() * err.abs().min(3.0 * ds);
        let bank_t = if err.abs() > 0.5 { err.signum() * 25.0 } else { 0.0 };
        self.bank += (bank_t - self.bank) * (dt * 2.5).min(1.0);
        let h = self.ac.hdg.to_radians();
        self.ac.x += h.sin() * v * ds;
        self.ac.y += h.cos() * v * ds;
        self.off = self.ac.x.abs() > 0.6;
        self.gs = 480.0;
        self.pitch = 2.5;
        if self.ac.y > 95.0 {
            self.ac = Ac { x: 0.0, y: 0.0, hdg: 0.0, ..self.ac };
        }
    }

    fn step_pws(&mut self, dt: f32, pws_on: bool) {
        let ds = dt * K_PWS;
        let v = V_APP / 3600.0;
        let dist = MB_Y - self.ac.y;
        let sink = (1.0 - dist.abs() / 0.9).max(0.0);
        if !self.ga {
            self.ac.alt = (self.ac.alt - (318.0 * v + sink * 25.0) * ds).max(150.0);
            self.vs = -(318.0 * v * 60.0 + sink * 1500.0);
            self.pitch = 2.5 - sink * 2.0;
            self.gs = V_APP - sink * 25.0;
            self.ws = 0;
            if pws_on && self.ac.alt < 1500.0 && dist > 0.0 {
                self.ws = if dist < 1.5 { 2 } else if dist < 3.0 { 1 } else { 0 };
            }
            if self.ws == 2 {
                self.ga = true;
                self.phase = "W/S AHEAD – odejście na drugi krąg (TOGA)".into();
            } else if self.ws == 1 {
                self.phase = "W/S AHEAD (ostrzeżenie) – uskok wiatru przed samolotem".into();
            } else {
                self.phase = if pws_on { "podejście po ścieżce 3°".into() } else { "podejście po ścieżce 3° – PWS wyłączony".into() };
            }
            if !pws_on && sink > 0.35 {
                self.ws_react = true;
                self.ga = true;
                self.phase = "WINDSHEAR – samolot już w uskoku, odejście z małej wysokości".into();
            }
        } else {
            self.pitch += (15.0 - self.pitch) * (dt * 1.5).min(1.0);
            let climb = 2500.0 - sink * 2200.0;
            self.ac.alt += climb / 60.0 * ds;
            self.vs = climb;
            self.gs = V_APP - sink * 20.0;
        }
        self.ac.y += v * ds;
        self.bank = 0.0;
        if self.ac.y > MB_Y + 2.2 {
            self.ga = false;
            self.ws = 0;
            self.ws_react = false;
            self.ac = Ac { x: 0.0, y: 0.0, hdg: 0.0, alt: 1800.0 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storm_core_is_red_or_magenta() {
        let cells = scenario_cells(Scenario::Cb);
        let (v, _, _) = field_dbz(&cells, -2.0, 30.0, 10000.0);
        assert!(v > 45.0, "{v}");
        let ac = Ac { x: 0.0, y: 0.0, hdg: 0.0, alt: 35000.0 };
        let o = Opts { auto: true, tilt: -1.5, gcs: true, turb: true };
        let e = sample(&cells, &o, &ac, 30.0, -3.8);
        assert!(e.v >= 30.0, "{:?}", e);
    }

    #[test]
    fn pws_go_around_happens() {
        let mut s = Sim::default();
        let p = Params { tilt: -1.5, range: 80.0, storm: 0, auto: false, fl: 350.0, gcs: false, wxt: true, pws_on: true, side_down: false };
        let mut ga = false;
        for _ in 0..4000 {
            s.step(Some(RMode::Pws), &p, false, 0.02);
            ga |= s.ga;
        }
        assert!(ga);
    }
}
