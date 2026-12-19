//! Radar pogodowy A320 – laboratoria: komórki opadów (burze, deszcz, mikroburst), to, co z nich „widzi” radar
//! (odbiciowość w dBZ, wiązka o szerokości ok. 3,5°, odbicia od ziemi, turbulencje z rozrzutu prędkości kropel),
//! przemiatanie anteny i podejście przez uskok wiatru z ostrzeganiem PWS. Model pogody przeniesiony z wersji A350
//! (bez trybu AUTO z pamięcią 3D – to dodatek nowszych radarów; tu antena pochylana ręcznie).
//!
//! Układ świata: mile morskie (NM), X – w prawo od początkowego kursu, Y – do przodu; wysokość w stopach.
//! Wszystko jest funkcją czasu zakładki – obraz zależy tylko od `t`, więc zrzuty i „Jeszcze raz” są powtarzalne.

/// Zakładka laboratorium radaru.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WxMode {
    /// Lot przelotowy, antena przemiata, w scenie miniatura burz, wiązka i ślad echa.
    Scan,
    /// Podejście do lądowania przez mikroburst: ostrzeżenie W/S AHEAD albo alarm WINDSHEAR.
    Pws,
}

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
    pub seed: f32,
}

const fn cell(x: f32, y: f32, r: f32, peak: f32, top: f32, turb: bool, hail: bool, seed: f32) -> Cell {
    Cell { x, y, r, peak, top, turb, hail, seed }
}

/// Poziom zamarzania (ft).
pub const FZL: f32 = 16000.0;
/// Połowa szerokości wiązki (°): antena ok. 76 cm, pasmo X (ok. 9,3 GHz).
pub const BEAM_HALF: f32 = 1.75;
pub const FT_NM: f32 = 6076.0;
/// Przemiatanie: ±80° z prędkością ok. 45°/s.
pub const SWEEP: f32 = 80.0;
const SWEEP_RATE: f32 = 45.0;
/// Turbulencję radar mierzy tylko do 40 NM (dalej echo za słabe na pomiar prędkości kropel).
pub const TURB_NM: f32 = 40.0;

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
    // powyżej poziomu zamarzania woda zamienia się w lód – echo słabnie (grad słabnie mniej)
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

/// Kolory echa na ND: magenta, czerwony, żółty, zielony (od 50, 40, 30, 20 dBZ).
pub const LEVELS: [(f32, [u8; 3], &str, &str); 4] = [
    (50.0, [255, 79, 216], "fioletowy", "ulewa, zwykle z gradem"),
    (40.0, [255, 42, 31], "czerwony", "bardzo silny opad"),
    (30.0, [243, 226, 58], "żółty", "silny opad"),
    (20.0, [25, 195, 58], "zielony", "umiarkowany opad"),
];
/// Kolor turbulencji (WX+T) i odbić od ziemi.
pub const TURB: [u8; 3] = [255, 79, 216];
pub const GROUND: [u8; 3] = [194, 120, 60];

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

/// Połowa grubości wiązki (ft) w odległości `r`.
pub fn beam_half(r: f32) -> f32 {
    r * FT_NM * BEAM_HALF.to_radians().tan()
}

/// Ustawienia radaru: pochylenie anteny, tłumienie odbić od ziemi, WX+T.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opts {
    pub tilt: f32,
    pub gcs: bool,
    pub turb: bool,
}

/// Próbka radaru: dBZ, turbulencja, odbicie od ziemi, wysokość echa.
#[derive(Clone, Copy, Debug, Default)]
pub struct Echo {
    pub v: f32,
    pub turb: bool,
    pub ground: bool,
    pub h: f32,
}

impl Echo {
    /// Kolor na ekranie (None – brak echa).
    pub fn color(&self) -> Option<[u8; 3]> {
        let c = level_of(self.v)?;
        Some(if self.turb { TURB } else if self.ground { GROUND } else { c })
    }
}

/// Echo w odległości `r` (NM) pod kątem `az`: wiązka próbkowana na pięciu wysokościach w swojej grubości,
/// plus odbicie od ziemi, gdy dolna krawędź wiązki schodzi pod teren.
pub fn sample(cells: &[Cell], o: &Opts, ac: &Ac, r: f32, az: f32) -> Echo {
    let (x, y) = world_at(ac, r, az);
    let mut out = Echo { v: -99.0, ..Default::default() };
    let mut ci = -1;
    let mut d2 = 9.0;
    let hc = beam_center(ac.alt, r, o.tilt);
    let hw = beam_half(r);
    for k in -2..=2 {
        let h = hc + k as f32 * hw / 2.0;
        if h < 0.0 {
            continue;
        }
        let (v, i, d) = field_dbz(cells, x, y, h);
        if v > out.v {
            out = Echo { v, h, ..out };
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
    if o.turb && r <= TURB_NM && ci >= 0 && cells[ci as usize].turb && out.v >= 20.0 && !out.ground && d2 < 0.75 {
        out.turb = true;
    }
    out
}

/// Linia burz przed samolotem na wysokości przelotowej (zakładki przemiatania i turbulencji).
pub fn line_cells() -> Vec<Cell> {
    vec![
        cell(-12.0, 28.0, 7.0, 56.0, 40000.0, true, true, 1.1),
        cell(8.0, 38.0, 5.5, 49.0, 38000.0, true, false, 4.4),
        cell(19.0, 20.0, 4.0, 40.0, 26000.0, false, false, 7.7),
        cell(-2.0, 58.0, 8.0, 50.0, 39000.0, true, false, 2.5),
        cell(-27.0, 47.0, 5.0, 38.0, 23000.0, false, false, 9.9),
        cell(24.0, 55.0, 6.0, 43.0, 36000.0, false, false, 6.2),
        cell(-6.0, 12.0, 3.0, 31.0, 15000.0, false, false, 8.8),
    ]
}

/// Mikroburst nad ścieżką podejścia (rdzeń z silnym opadem) i deszcz wokół.
pub fn pws_cells() -> Vec<Cell> {
    vec![cell(0.0, MB_Y, 0.75, 49.0, 20000.0, false, false, 6.6), cell(0.5, MB_Y + 0.5, 1.7, 31.0, 18000.0, false, false, 2.9)]
}

/// Wysokość przelotowa w zakładkach przelotu (ft).
pub const CRZ: f32 = 35000.0;

/// Kąt przemiatania anteny (°, w prawo +) w chwili `t`: fala trójkątna ±80°.
pub fn sweep(t: f32) -> f32 {
    let half = 2.0 * SWEEP / SWEEP_RATE;
    let u = (t / half).rem_euclid(2.0);
    let k = if u < 1.0 { u } else { 2.0 - u };
    -SWEEP + 2.0 * SWEEP * k
}

/* ------------------------------------------------------------------ uskok wiatru */

/// Odległość mikroburstu od początku podejścia (NM) i skala czasu (podejście ok. 8 razy szybciej niż naprawdę).
pub const MB_Y: f32 = 4.2;
const V_APP: f32 = 140.0;
pub const K_PWS: f32 = 7.0;
const START_ALT: f32 = 1800.0;
/// PWS ostrzega poniżej 1500 ft; alarm i odejście – w ostatnich 1,5 NM, ostrzeżenie – 3 NM przed uskokiem.
const PWS_BELOW: f32 = 1500.0;
const DT: f32 = 0.02;

/// Stan podejścia w chwili `t`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Approach {
    pub ac: Ac,
    pub vs: f32,
    pub gs: f32,
    pub pitch: f32,
    /// Wiatr wzdłuż drogi (kt, + w nos).
    pub head: f32,
    /// PWS: 0 – nic, 1 – ostrzeżenie (bursztynowe), 2 – alarm (czerwone); alarm z czujników samolotu w uskoku.
    pub ws: u8,
    pub react: bool,
    pub ga: bool,
    /// Najniższa wysokość podejścia (ft).
    pub min_alt: f32,
    pub done: bool,
}

/// Wiatr w mikroburście wzdłuż drogi (kt, + w nos) i prąd w dół (0–1) w odległości `dist` (NM) przed rdzeniem.
pub fn burst(dist: f32) -> (f32, f32) {
    let sink = (1.0 - dist.abs() / 0.9).max(0.0);
    // przed rdzeniem wiatr w nos, za nim w ogon – najsilniejszy ok. 1 NM od środka
    let head = 30.0 * (dist / 1.0) * (-(dist * dist) / 1.4).exp() * 1.6;
    (head, sink)
}

/// Podejście po ścieżce 3° przez mikroburst, od początku do chwili `t` (krok stały – wynik powtarzalny).
pub fn approach(t: f32, pws_on: bool) -> Approach {
    let mut a = Approach { ac: Ac { x: 0.0, y: 0.0, hdg: 0.0, alt: START_ALT }, vs: -700.0, gs: V_APP, pitch: 2.5, head: 0.0, ws: 0, react: false, ga: false, min_alt: START_ALT, done: false };
    let v = V_APP / 3600.0;
    let mut time = 0.0;
    while time < t {
        let ds = DT * K_PWS;
        let dist = MB_Y - a.ac.y;
        let (head, sink) = burst(dist);
        a.head = head;
        if !a.ga {
            // ścieżka 3°: ok. 318 ft na milę; w prądzie w dół samolot dodatkowo opada i traci prędkość
            a.ac.alt = (a.ac.alt - (318.0 * v + sink * 25.0) * ds).max(150.0);
            a.vs = -(318.0 * v * 60.0 + sink * 1500.0);
            a.pitch = 2.5 - sink * 2.0;
            a.gs = V_APP - sink * 25.0;
            a.ws = 0;
            if pws_on && a.ac.alt < PWS_BELOW && dist > 0.0 {
                a.ws = if dist < 1.5 { 2 } else if dist < 3.0 { 1 } else { 0 };
            }
            if a.ws == 2 {
                a.ga = true;
            }
            if !pws_on && sink > 0.35 {
                a.react = true;
                a.ga = true;
            }
        } else {
            // odejście: pełny ciąg (TOGA), nos w górę ok. 15°; w prądzie w dół wznoszenie słabnie
            a.pitch += (15.0 - a.pitch) * (DT * 1.5).min(1.0);
            let climb = 2500.0 - sink * 2200.0;
            a.ac.alt += climb / 60.0 * ds;
            a.vs = climb;
            a.gs = V_APP - sink * 20.0;
        }
        a.ac.y += v * ds;
        a.min_alt = a.min_alt.min(a.ac.alt);
        time += DT;
        if a.ac.y > MB_Y + 2.2 {
            a.done = true;
            break;
        }
    }
    a
}

/// Opis fazy podejścia.
pub fn phase(a: &Approach, pws_on: bool) -> &'static str {
    if a.react {
        "WINDSHEAR – samolot już w uskoku, odejście z małej wysokości"
    } else if a.ga {
        "W/S AHEAD – odejście na drugi krąg (TOGA)"
    } else if a.ws == 1 {
        "W/S AHEAD – uskok wiatru przed samolotem"
    } else if pws_on {
        "podejście po ścieżce 3°"
    } else {
        "podejście po ścieżce 3° – PWS wyłączony"
    }
}

/* ------------------------------------------------------------------ obraz na ND */

/// Obraz radaru w łuku ND (±50° od kursu): siatka biegunowa `nr` × `na`, kolor każdej komórki (albo None).
pub fn nd_grid(cells: &[Cell], o: &Opts, ac: &Ac, range: f32, nr: usize, na: usize) -> Vec<Option<[u8; 3]>> {
    let mut out = Vec::with_capacity(nr * na);
    for i in 0..nr {
        let r = range * (i as f32 + 0.5) / nr as f32;
        for j in 0..na {
            let az = -50.0 + (j as f32 + 0.5) * 100.0 / na as f32;
            out.push(sample(cells, o, ac, r, az).color());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storm_core_is_red_or_magenta() {
        let cells = line_cells();
        let (v, _, _) = field_dbz(&cells, -12.0, 28.0, 10000.0);
        assert!(v > 45.0, "{v}");
        // wiązka nieco w dół trafia w mokry dół burzy
        let ac = Ac { x: 0.0, y: 0.0, hdg: 0.0, alt: CRZ };
        let az = (-12.0f32).atan2(28.0).to_degrees();
        let r = (12.0f32 * 12.0 + 28.0 * 28.0).sqrt();
        let e = sample(&cells, &Opts { tilt: -2.5, gcs: true, turb: true }, &ac, r, az);
        assert!(e.v >= 40.0, "{e:?}");
        assert!(e.turb, "{e:?}");
        // za wysoko – burza blednie (wiązka w lodzie nad nią)
        let hi = sample(&cells, &Opts { tilt: 4.0, gcs: true, turb: false }, &ac, r, az);
        assert!(hi.v < e.v - 10.0, "{hi:?}");
    }

    #[test]
    fn low_tilt_paints_ground() {
        let cells = line_cells();
        let ac = Ac { x: 0.0, y: 0.0, hdg: 0.0, alt: CRZ };
        let o = Opts { tilt: -8.0, gcs: false, turb: false };
        let n = (0..40).filter(|k| sample(&cells, &o, &ac, 70.0, -40.0 + *k as f32 * 2.0).ground).count();
        assert!(n > 20, "{n}");
    }

    #[test]
    fn sweep_stays_in_limits() {
        for k in 0..2000 {
            let a = sweep(k as f32 * 0.013);
            assert!(a.abs() <= SWEEP + 1e-3);
        }
        assert!((sweep(0.0) + SWEEP).abs() < 1e-3);
    }

    #[test]
    fn pws_warns_early_and_reactive_goes_lower() {
        let on = approach(60.0, true);
        let off = approach(60.0, false);
        assert!(on.done && off.done);
        assert!(on.ga && !on.react);
        assert!(off.react);
        // z ostrzeżeniem radarowym odejście zaczyna się wyżej, a samolot schodzi mniej nisko
        assert!(on.min_alt > off.min_alt + 150.0, "{} {}", on.min_alt, off.min_alt);
    }
}
