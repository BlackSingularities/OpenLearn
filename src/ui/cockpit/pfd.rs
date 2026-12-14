//! PFD – główny wyświetlacz lotu A350: pasek trybów (FMA), sztuczny horyzont z drabinką pochylenia i skalą
//! przechylenia, taśma prędkości z Machem i pasami prędkości granicznych, taśma wysokości z okienkiem,
//! wariometr, taśma kursu, wysokość radiowa i ostrzeżenia o uskoku wiatru.

use eframe::egui::{Align2, Color32, Rect};

use super::{clip_convex, clip_segment, col, wrap360, Scr};

pub const W: f32 = 360.0;
pub const H: f32 = 330.0;

/// Ostrzeżenie na PFD (uskok wiatru: przewidywany przed samolotem albo wykryty w nim).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PfdAlert {
    WsAheadAmber,
    WsAheadRed,
    Windshear,
}

#[derive(Clone, Debug)]
pub struct Pfd {
    /// Pochylenie i przechylenie (°; nos w górę, w prawo – dodatnie).
    pub pitch: f32,
    pub bank: f32,
    /// Prędkość przyrządowa i wybrana (kt).
    pub ias: f32,
    pub ias_target: Option<f32>,
    /// Prędkość wybrana ręcznie na FCU (niebieski trójkąt) zamiast prowadzonej przez komputer (purpurowy).
    pub spd_selected: bool,
    /// Kurs wybrany na FCU (niebieski trójkąt na pasku kursu) – w trybie HDG.
    pub hdg_sel: Option<f32>,
    pub mach: Option<f32>,
    /// Prędkości charakterystyczne: Vα max, Vα prot, VLS, VMAX (kt).
    pub v_alpha_max: Option<f32>,
    pub v_alpha_prot: Option<f32>,
    pub vls: Option<f32>,
    pub vmax: Option<f32>,
    /// Zmiana prędkości w ciągu 10 s (kt) – żółta strzałka trendu.
    pub trend: f32,
    /// Belki dyrektora lotu (odchylenie poziome i pionowe, °).
    pub fd: Option<(f32, f32)>,
    pub track: Option<f32>,
    pub alt: f32,
    pub alt_sel: Option<f32>,
    /// Prędkość pionowa (ft/min).
    pub vs: f32,
    pub heading: f32,
    /// Ciśnienie odniesienia: None – STD, Some – QNH (hPa).
    pub qnh: Option<f32>,
    /// Pasek trybów: pięć kolumn (wiersze rozdzielone `\n`).
    pub fma: [&'static str; 5],
    pub slip: f32,
    /// Wysokość radiowa (ft).
    pub ra: Option<f32>,
    pub alert: Option<PfdAlert>,
    /// Czas (s) – do migania ostrzeżeń.
    pub time: f32,
}

impl Default for Pfd {
    fn default() -> Self {
        Self {
            pitch: 2.5,
            bank: 0.0,
            ias: 280.0,
            ias_target: None,
            spd_selected: false,
            hdg_sel: None,
            mach: None,
            v_alpha_max: None,
            v_alpha_prot: None,
            vls: None,
            vmax: None,
            trend: 0.0,
            fd: Some((0.0, 0.0)),
            track: None,
            alt: 35000.0,
            alt_sel: None,
            vs: 0.0,
            heading: 0.0,
            qnh: None,
            fma: ["SPEED", "ALT CRZ", "NAV", "", "AP1\n1FD2\nA/THR"],
            slip: 0.0,
            ra: None,
            alert: None,
            time: 0.0,
        }
    }
}

impl Pfd {
    pub fn draw(&self, p: &eframe::egui::Painter, r: Rect) {
        let s = Scr::new(p, r, W, H);
        let c = (178.0f32, 160.0f32);
        let k = 3.6; // px na stopień pochylenia
        self.fma(&s);

        // ---- horyzont: koło o środku w symbolu samolotu, przycięte z boków
        let (aw, ar) = (76.0f32, 94.0f32);
        let side_h = (ar * ar - aw * aw).sqrt();
        let mut att: Vec<(f32, f32)> = Vec::new();
        let a_top = (aw / ar).asin();
        for i in 0..=16 {
            let a = -a_top + 2.0 * a_top * i as f32 / 16.0;
            att.push((c.0 + ar * a.sin(), c.1 - ar * a.cos()));
        }
        for i in 0..=16 {
            let a = a_top - 2.0 * a_top * i as f32 / 16.0;
            att.push((c.0 + ar * a.sin(), c.1 + ar * a.cos()));
        }
        let _ = side_h;
        let (sb, cb) = (-self.bank.to_radians()).sin_cos();
        // punkt w układzie horyzontu (obrót o −przechylenie wokół środka, przesunięcie o pochylenie)
        let tf = |x: f32, y: f32| -> (f32, f32) {
            let (dx, dy) = (x - c.0, y - c.1 + self.pitch * k);
            (c.0 + dx * cb - dy * sb, c.1 + dx * sb + dy * cb)
        };
        let sky = [tf(c.0 - 400.0, c.1 - 700.0), tf(c.0 + 400.0, c.1 - 700.0), tf(c.0 + 400.0, c.1), tf(c.0 - 400.0, c.1)];
        let gnd = [tf(c.0 - 400.0, c.1), tf(c.0 + 400.0, c.1), tf(c.0 + 400.0, c.1 + 700.0), tf(c.0 - 400.0, c.1 + 700.0)];
        let sky_c = clip_convex(&sky, &att);
        if sky_c.len() >= 3 {
            s.fill(&sky_c, col::SKY);
        }
        let gnd_c = clip_convex(&gnd, &att);
        if gnd_c.len() >= 3 {
            s.fill(&gnd_c, col::GROUND);
        }
        let seg = |x1: f32, y1: f32, x2: f32, y2: f32, w: f32, cl: Color32| {
            if let Some((a, b)) = clip_segment(tf(x1, y1), tf(x2, y2), &att) {
                s.line(a.0, a.1, b.0, b.1, w, cl);
            }
        };
        seg(c.0 - 300.0, c.1, c.0 + 300.0, c.1, 1.6, col::WHITE);
        for pt in [-30.0f32, -25.0, -20.0, -15.0, -10.0, -7.5, -5.0, -2.5, 2.5, 5.0, 7.5, 10.0, 15.0, 20.0, 25.0, 30.0] {
            let y = c.1 - pt * k;
            let major = pt % 10.0 == 0.0;
            let half = if major { 22.0 } else if pt % 5.0 == 0.0 { 12.0 } else { 6.0 };
            seg(c.0 - half, y, c.0 + half, y, 1.3, col::WHITE);
            if major {
                for (x, al) in [(c.0 - half - 4.0, Align2::RIGHT_CENTER), (c.0 + half + 4.0, Align2::LEFT_CENTER)] {
                    let q = tf(x, y);
                    // napisy tylko wewnątrz pola horyzontu
                    if clip_segment(q, q, &att).is_some() {
                        s.text(q.0, q.1, (pt.abs() as i32).to_string(), 10.0, col::WHITE, al);
                    }
                }
            }
        }
        // skala przechylenia (stała) i wskaźnik (obraca się z horyzontem)
        for a in [-45.0f32, -30.0, -20.0, -10.0, 0.0, 10.0, 20.0, 30.0, 45.0] {
            let r1 = ar + 3.0;
            let r2 = if a % 30.0 == 0.0 || a.abs() == 45.0 { ar + 11.0 } else { ar + 7.0 };
            let t = a.to_radians();
            s.line(c.0 + r1 * t.sin(), c.1 - r1 * t.cos(), c.0 + r2 * t.sin(), c.1 - r2 * t.cos(), 1.4, col::WHITE);
        }
        s.fill(&[(c.0, c.1 - ar - 2.0), (c.0 + 7.0, c.1 - ar - 12.0), (c.0 - 7.0, c.1 - ar - 12.0)], col::YELLOW);
        let rot = |x: f32, y: f32| -> (f32, f32) {
            let (dx, dy) = (x - c.0, y - c.1);
            (c.0 + dx * cb - dy * sb, c.1 + dx * sb + dy * cb)
        };
        let tri = [rot(c.0, c.1 - ar + 2.0), rot(c.0 + 6.0, c.1 - ar + 11.0), rot(c.0 - 6.0, c.1 - ar + 11.0)];
        s.poly(&tri, 1.5, col::WHITE, true);
        let sl = self.slip.clamp(-1.2, 1.2) * 14.0;
        let big = self.slip.abs() > 0.6;
        let box_ = [rot(c.0 - 6.0 + sl, c.1 - ar + 13.0), rot(c.0 + 6.0 + sl, c.1 - ar + 13.0), rot(c.0 + 6.0 + sl, c.1 - ar + 17.0), rot(c.0 - 6.0 + sl, c.1 - ar + 17.0)];
        if big {
            s.fill(&box_, col::AMBER);
        } else {
            s.poly(&box_, 1.3, col::WHITE, true);
        }
        // dyrektor lotu
        if let Some((fx, fy)) = self.fd {
            s.line(c.0 - 50.0, c.1 - fy * k, c.0 + 50.0, c.1 - fy * k, 2.4, col::GREEN);
            s.line(c.0 + fx * 3.0, c.1 - 50.0, c.0 + fx * 3.0, c.1 + 50.0, 2.4, col::GREEN);
        }
        // symbol samolotu
        for sgn in [-1.0f32, 1.0] {
            let x0 = c.0 + sgn * 62.0;
            let x1 = c.0 + sgn * 22.0;
            s.rect(x0.min(x1), c.1 - 3.0, 40.0, 6.0, col::YELLOW);
            let xb = c.0 + sgn * 22.0 - if sgn > 0.0 { 0.0 } else { 7.0 };
            s.rect(xb, c.1 - 3.0, 7.0, 12.0, col::YELLOW);
        }
        s.rect(c.0 - 4.0, c.1 - 4.0, 8.0, 8.0, col::BG);
        s.frame(c.0 - 4.0, c.1 - 4.0, 8.0, 8.0, 2.0, col::YELLOW);
        // wysokość radiowa
        if let Some(ra) = self.ra.filter(|ra| *ra < 2500.0) {
            let v = if ra < 50.0 { ra.max(0.0).round() } else { (ra / 10.0).round() * 10.0 };
            s.text_halo(c.0, c.1 + ar - 18.0, format!("{v:.0}"), 15.0, if ra < 100.0 { col::AMBER } else { col::GREEN }, Align2::CENTER_CENTER);
        }
        // ostrzeżenia uskoku wiatru (A350: w środku PFD, pod symbolem samolotu)
        if let Some(a) = self.alert {
            let blink = (self.time * 2.0).fract() < 0.7;
            let (t, cl) = match a {
                PfdAlert::WsAheadAmber => ("W/S AHEAD", col::AMBER),
                PfdAlert::WsAheadRed => ("W/S AHEAD", col::RED),
                PfdAlert::Windshear => ("WINDSHEAR", col::RED),
            };
            if blink || a == PfdAlert::WsAheadAmber {
                s.text_halo(c.0, c.1 + 40.0, t, 16.0, cl, Align2::CENTER_CENTER);
            }
        }

        self.speed_tape(&s, c.1);
        self.alt_tape(&s, c.1);
        self.vsi(&s, c.1);
        self.hdg_tape(&s);
    }

    fn fma(&self, s: &Scr) {
        let first = |t: &str| t.split('\n').next().unwrap_or("").to_string();
        let wide = matches!(first(self.fma[1]).as_str(), "LAND" | "FLARE" | "ROLL OUT") && self.fma[2].is_empty();
        for x in [72.0f32, 144.0, 216.0, 288.0] {
            if x == 144.0 && wide {
                continue;
            }
            s.line(x, 3.0, x, 41.0, 1.2, col::WHITE);
        }
        for (i, t) in self.fma.iter().enumerate() {
            let x = if i == 1 && wide { 144.0 } else { 36.0 + i as f32 * 72.0 };
            let rows: Vec<&str> = t.split('\n').collect();
            let man = i == 0 && rows[0].starts_with("MAN ");
            let lines: Vec<String> = if man { vec![rows[0][..3].to_string(), rows[0][4..].to_string()] } else { rows.iter().map(|r| r.to_string()).collect() };
            if man {
                s.frame(x - 33.0, 4.0, 66.0, 23.0, 1.0, col::WHITE);
            }
            for (k, line) in lines.iter().enumerate() {
                let c = if i >= 3 || man { col::WHITE } else if k == 0 { col::GREEN } else { col::CYAN };
                s.text(x, 10.0 + k as f32 * 12.0, line, 10.5, c, Align2::CENTER_CENTER);
            }
        }
    }

    fn speed_tape(&self, s: &Scr, cy: f32) {
        let (x, y, w, h) = (22.0f32, 66.0f32, 50.0f32, 188.0f32);
        let k = 2.4;
        let mid = y + h / 2.0;
        let _ = cy;
        s.rect(x, y, w, h, col::TAPE);
        let t = s.clip(x, y, w, h);
        let ias = self.ias;
        let mut v = ((ias - 45.0) / 10.0).floor() * 10.0;
        while v <= ias + 45.0 {
            if v >= 30.0 {
                let yy = mid - (v - ias) * k;
                t.line(x + w - 8.0, yy, x + w, yy, 1.3, col::WHITE);
                if (v as i32) % 20 == 0 {
                    t.text(x + w - 11.0, yy, format!("{v:.0}"), 12.0, col::WHITE, Align2::RIGHT_CENTER);
                }
            }
            v += 10.0;
        }
        if let Some(tg) = self.ias_target {
            let yy = (mid - (tg - ias) * k).clamp(y, y + h);
            let tc = if self.spd_selected { col::CYAN } else { col::MAGENTA };
            s.poly(&[(x + w, yy), (x + w + 8.0, yy - 6.0), (x + w + 8.0, yy + 6.0)], 1.6, tc, true);
        }
        if let Some(va) = self.v_alpha_max {
            let yy = mid - (va - ias) * k;
            t.rect(x + w - 7.0, yy, 7.0, h * 3.0, col::RED);
            if let Some(vp) = self.v_alpha_prot {
                let yp = mid - (vp - ias) * k;
                let mut q = yp;
                while q < yy {
                    t.rect(x + w - 7.0, q, 7.0, 3.0_f32.min(yy - q), col::AMBER);
                    q += 6.0;
                }
                if let Some(vls) = self.vls {
                    let yl = mid - (vls - ias) * k;
                    t.rect(x + w - 4.0, yl, 4.0, (yp - yl).max(0.0), col::AMBER);
                }
            }
        }
        if let Some(vm) = self.vmax {
            let yy = mid - (vm - ias) * k;
            let mut q = yy - h * 3.0;
            while q < yy {
                t.rect(x + w - 7.0, q, 7.0, 4.0_f32.min(yy - q), col::RED);
                q += 8.0;
            }
        }
        let tr = self.trend.clamp(-40.0, 40.0);
        if tr.abs() > 1.0 {
            let ye = mid - tr * k;
            s.line(x + w + 3.0, mid, x + w + 3.0, ye, 1.8, col::YELLOW);
            let d = if tr > 0.0 { 6.0 } else { -6.0 };
            s.fill(&[(x + w + 3.0, ye), (x + w + 7.0, ye + d), (x + w - 1.0, ye + d)], col::YELLOW);
        }
        s.line(x - 8.0, mid, x + w + 10.0, mid, 2.4, col::YELLOW);
        if let Some(m) = self.mach {
            s.text(x + 6.0, y + h + 16.0, format!("{m:.3}").trim_start_matches('0').to_string(), 13.0, col::GREEN, Align2::LEFT_CENTER);
        }
    }

    fn alt_tape(&self, s: &Scr, _cy: f32) {
        let (x, y, w, h) = (284.0f32, 66.0f32, 40.0f32, 188.0f32);
        let k = 0.12;
        let mid = y + h / 2.0;
        let alt = self.alt;
        if let Some(sel) = self.alt_sel {
            let t = if (sel / 100.0).round() >= 100.0 { format!("FL{:.0}", (sel / 100.0).round()) } else { format!("{sel:.0}") };
            s.text(x + w / 2.0, y - 10.0, t, 12.0, col::CYAN, Align2::CENTER_CENTER);
        }
        s.rect(x, y, w, h, col::TAPE);
        let t = s.clip(x, y, w, h);
        let mut a = ((alt - 800.0) / 100.0).floor() * 100.0;
        while a <= alt + 800.0 {
            let yy = mid - (a - alt) * k;
            t.line(x, yy, x + 6.0, yy, 1.3, col::WHITE);
            if (a as i32).rem_euclid(500) == 0 {
                t.text(x + 9.0, yy, format!("{:03}", (a / 100.0).round() as i32), 11.0, col::WHITE, Align2::LEFT_CENTER);
            }
            a += 100.0;
        }
        // okienko: setki stóp i bęben dwudziestek
        let wx = x - 6.0;
        s.fill(&[(wx, mid - 11.0), (wx + w + 14.0, mid - 11.0), (wx + w + 14.0, mid + 11.0), (wx, mid + 11.0)], col::BG);
        s.fill(&[(wx + w - 4.0, mid - 17.0), (wx + w + 14.0, mid - 17.0), (wx + w + 14.0, mid + 17.0), (wx + w - 4.0, mid + 17.0)], col::BG);
        s.poly(&[(wx, mid - 11.0), (wx + w - 4.0, mid - 11.0), (wx + w - 4.0, mid - 17.0), (wx + w + 14.0, mid - 17.0), (wx + w + 14.0, mid + 17.0), (wx + w - 4.0, mid + 17.0), (wx + w - 4.0, mid + 11.0), (wx, mid + 11.0)], 1.6, col::YELLOW, true);
        let a = alt.max(0.0);
        s.text(x + 26.0, mid, format!("{}", (a / 100.0).floor() as i32), 15.0, col::GREEN, Align2::RIGHT_CENTER);
        s.text(x + 47.0, mid, format!("{:02}", (((a % 100.0) / 20.0).round() * 20.0) as i32 % 100), 11.0, col::GREEN, Align2::RIGHT_CENTER);
        match self.qnh {
            None => {
                s.frame(x + 3.0, y + h + 8.0, 34.0, 16.0, 1.2, col::YELLOW);
                s.text(x + 20.0, y + h + 16.0, "STD", 11.0, col::CYAN, Align2::CENTER_CENTER);
            }
            Some(q) => {
                s.text(x + 4.0, y + h + 16.0, "QNH", 9.0, col::WHITE, Align2::LEFT_CENTER);
                s.text(x + 26.0, y + h + 16.0, format!("{q:.0}"), 11.0, col::CYAN, Align2::LEFT_CENTER);
            }
        }
    }

    /// Wskaźnik prędkości pionowej jak w Airbusie: szara skala z kreskami co 500 ft/min do 2000 i przy 6000,
    /// wskazówka wychodząca z punktu daleko na prawo (widać tylko jej odcinek na skali), a przy niej liczba
    /// w setkach ft/min w czarnym okienku; bursztynowa przy ponad 6000 ft/min.
    fn vsi(&self, s: &Scr, cy: f32) {
        let vy = |v: f32| {
            let a = v.abs();
            let f = if a <= 1000.0 { a / 1000.0 * 0.42 } else if a <= 2000.0 { 0.42 + (a - 1000.0) / 1000.0 * 0.24 } else { 0.66 + ((a - 2000.0) / 4000.0).min(1.0) * 0.28 };
            cy - v.signum() * f * 86.0
        };
        let (xl, xr) = (330.0f32, 350.0f32);
        let bg = col::TAPE.gamma_multiply(0.85);
        s.fill(&[(xl, cy - 88.0), (xl + 12.0, cy - 88.0), (xr, cy - 58.0), (xr, cy + 58.0), (xl + 12.0, cy + 88.0), (xl, cy + 88.0)], bg);
        for v in [-6000.0f32, -2000.0, -1500.0, -1000.0, -500.0, 500.0, 1000.0, 1500.0, 2000.0, 6000.0] {
            let big = (v.abs() as i32) % 1000 == 0;
            s.line(xl + 2.0, vy(v), xl + if big { 9.0 } else { 6.0 }, vy(v), if big { 1.4 } else { 1.0 }, col::WHITE);
            if big {
                s.text(xl + 1.0, vy(v), format!("{}", (v.abs() / 1000.0) as i32), 7.5, col::WHITE, Align2::RIGHT_CENTER);
            }
        }
        // zero: żółta kreska
        s.line(xl + 1.0, cy, xl + 10.0, cy, 2.0, col::YELLOW);
        let c = if self.vs.abs() > 6000.0 { col::AMBER } else { col::GREEN };
        // wskazówka: prosta od punktu obrotu (daleko w prawo, na wysokości zera) do skali – tylko jej odcinek nad skalą
        let piv = (xr + 46.0, cy);
        let tip = (xl + 2.0, vy(self.vs));
        let at = |x: f32| (x, piv.1 + (tip.1 - piv.1) * (piv.0 - x) / (piv.0 - tip.0));
        let (a, b) = (at(xl + 2.0), at(xr - 1.0));
        s.line(a.0, a.1, b.0, b.1, 2.6, c);
        if self.vs.abs() >= 200.0 {
            let ty = tip.1 + if self.vs > 0.0 { -9.0 } else { 9.0 };
            let t = format!("{:02}", (self.vs.abs() / 100.0).round() as i32);
            s.rect(xl + 1.0, ty - 6.0, 18.0, 12.0, col::BG);
            s.text(xl + 10.0, ty, t, 10.0, c, Align2::CENTER_CENTER);
        }
    }

    fn hdg_tape(&self, s: &Scr) {
        let (x, y, w, h) = (112.0f32, 266.0f32, 136.0f32, 22.0f32);
        let k = 3.2;
        s.rect(x, y, w, h, col::TAPE);
        let t = s.clip(x, y, w, h);
        let hd = self.heading;
        let mut d = ((hd - 22.0) / 5.0).floor() * 5.0;
        while d <= hd + 22.0 {
            let xx = x + w / 2.0 + (d - hd) * k;
            let ten = (d as i32).rem_euclid(10) == 0;
            t.line(xx, y, xx, y + if ten { 7.0 } else { 4.0 }, 1.2, col::WHITE);
            if ten {
                t.text(xx, y + 14.0, format!("{:02}", wrap360(d) / 10), 10.0, col::WHITE, Align2::CENTER_CENTER);
            }
            d += 5.0;
        }
        s.line(x + w / 2.0, y - 6.0, x + w / 2.0, y + 10.0, 2.4, col::YELLOW);
        // kurs wybrany na FCU: niebieski trójkąt na pasku, a poza paskiem – liczba przy jego krawędzi
        if let Some(hs) = self.hdg_sel {
            let d = (hs - hd + 540.0).rem_euclid(360.0) - 180.0;
            if d.abs() < 21.0 {
                let xx = x + w / 2.0 + d * k;
                s.poly(&[(xx, y + 1.0), (xx - 5.0, y - 8.0), (xx + 5.0, y - 8.0)], 1.6, col::CYAN, true);
            } else {
                let (xx, al) = if d < 0.0 { (x + 2.0, Align2::LEFT_CENTER) } else { (x + w - 2.0, Align2::RIGHT_CENTER) };
                s.text_halo(xx, y - 8.0, format!("{:03}", wrap360(hs)), 10.0, col::CYAN, al);
            }
        }
        if let Some(tr) = self.track {
            if (tr - hd).abs() < 20.0 {
                let xx = x + w / 2.0 + (tr - hd) * k;
                s.poly(&[(xx, y + 2.0), (xx + 4.0, y + 7.0), (xx, y + 12.0), (xx - 4.0, y + 7.0)], 1.6, col::GREEN, true);
            }
        }
    }
}
