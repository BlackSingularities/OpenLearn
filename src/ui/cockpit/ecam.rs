//! ECAM A350: u góry EWD (tryb ciągu, wskaźniki THR/N1 i EGT, komunikaty, pasek alarmu z procedurą),
//! pod nim strona systemu SD (ENG, WHEEL, F/CTL, FUEL, CRUISE, APU, DOOR, ELEC, BLEED, COND, CAB PRESS), na dole stały pasek
//! (TAT/SAT/ISA, czas lotu i zegar, masa, środek ciężkości, paliwo). Jasne kolory na czarnym tle.

use eframe::egui::{Align2, Color32, Painter, Rect};

use super::{col, Scr};

pub const W: f32 = 360.0;
pub const H: f32 = 480.0;
const SEP: f32 = 168.0;
const FOOT: f32 = 420.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Eng,
    Wheel,
    Fctl,
    Cruise,
    Fuel,
    Apu,
    Door,
    Elec,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct EngData {
    pub ff: f32,
    pub n2: f32,
    pub n3: f32,
    pub oil_q: f32,
    pub oil_t: f32,
    pub oil_p: f32,
    pub vib: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GearInd {
    Down,
    Transit,
    Up,
}

#[derive(Clone, Debug)]
pub struct Wheel {
    pub brake_t: [f32; 12],
    pub tyre: [f32; 12],
    pub steer: bool,
    pub park_brk: bool,
    pub gear: GearInd,
    /// Otwarcie drzwi wnęk podwozia głównego i przednich skrzydeł wnęki przedniej (0 – zamknięte, 1 – otwarte).
    pub doors: f32,
    pub accu: (f32, f32),
}

#[derive(Clone, Debug)]
pub struct Fctl {
    /// Wychylenia spojlerów (°) od kadłuba, lotek, steru wysokości i kierunku (°), trymer.
    pub sp_l: [f32; 7],
    pub sp_r: [f32; 7],
    pub ail_l: f32,
    pub ail_r: f32,
    pub elev: f32,
    pub rudder: f32,
    pub pitch_trim: f32,
    /// Sloty i klapy 0–1 oraz nazwa położenia (np. „CONF 3”).
    pub slat: f32,
    pub flap: f32,
    pub conf: Option<&'static str>,
}

#[derive(Clone, Debug)]
pub struct Fuel {
    pub l: f32,
    pub c: f32,
    pub r: f32,
    pub fu: (f32, f32),
    pub block: Option<f32>,
    pub pumps: bool,
    pub temps: (f32, f32),
    pub all_ff: f32,
}

#[derive(Clone, Debug)]
pub struct Cruise {
    pub ff: (f32, f32),
    pub fu: (f32, f32),
    pub delta_p: f32,
    pub cab_alt: f32,
    pub cab_vs: f32,
    pub ldg_elev: f32,
    pub temps: [f32; 3],
}

#[derive(Clone, Debug)]
pub struct Apu {
    pub n: f32,
    pub egt: f32,
    pub egt_limit: f32,
    pub avail: bool,
    pub flap_open: bool,
    pub gen_on: bool,
    pub gen_load: f32,
    pub gen_v: f32,
    pub gen_hz: f32,
    pub bleed_open: bool,
    pub bleed_psi: f32,
    pub fuel_used: Option<f32>,
    pub low_oil: bool,
    pub fault: Option<&'static str>,
}

#[derive(Clone, Debug)]
pub struct Door {
    /// Drzwi 1L…4L, potem 1R…4R: otwarte i uzbrojone; ładownie [przednia, tylna, bagaż luzem].
    pub open: [bool; 8],
    pub armed: [bool; 8],
    pub cargo: [bool; 3],
}

#[derive(Clone, Debug)]
pub struct Elec {
    pub gen: [bool; 4],
    pub gen_fault: [bool; 4],
    pub apu: bool,
    pub ext: bool,
    pub rat: bool,
    pub bat: bool,
    pub ac1: bool,
    pub ac2: bool,
    pub ac_ess: bool,
    pub dc1: bool,
    pub dc2: bool,
    pub dc_ess: bool,
    pub shed: bool,
}

/// Alarm ECAM z procedurą (polecenia na niebiesko).
#[derive(Clone, Debug)]
pub struct Warning {
    pub title: String,
    pub color: Color32,
    pub lines: Vec<String>,
    pub master: bool,
}

#[derive(Clone, Debug)]
pub enum SdPage {
    Eng([EngData; 2]),
    Wheel(Wheel),
    Fctl(Fctl),
    Cruise(Cruise),
    Fuel(Fuel),
    Apu(Apu),
    Door(Door),
    Elec(Elec),
    Bleed(Bleed),
    Cond(Cond),
    Press(CabPress),
}

/// Strona BLEED: powietrze z silników do pakietów klimatyzacji.
#[derive(Clone, Debug)]
pub struct Bleed {
    /// Za chłodnicą w pylonie: ciśnienie (psi) i temperatura (°C), dla silnika 1 i 2.
    pub psi: [f32; 2],
    pub temp: [f32; 2],
    /// Zawory upustu: ze środka sprężarki (IP) i z jej końca (HP).
    pub ip: [bool; 2],
    pub hp: [bool; 2],
    /// Zawory przepływu pakietów, przepływ (% normalnego) i temperatura na wylocie pakietu (°C).
    pub pack: [bool; 2],
    pub flow: [f32; 2],
    pub pack_out: [f32; 2],
    pub xbleed: bool,
    pub apu: bool,
    /// Otwarcie wlotu powietrza chłodzącego (RAM) 0–1.
    pub ram: f32,
}

/// Strona COND: temperatury stref (kabina, kanał), zawory gorącego powietrza (trim) i wentylatory.
#[derive(Clone, Debug)]
pub struct Cond {
    /// (nazwa, temperatura w strefie, temperatura w kanale nawiewu, otwarcie zaworu trim 0–1)
    pub zones: Vec<(&'static str, f32, f32, f32)>,
    pub hot_air: [bool; 2],
    pub fans: bool,
    pub mixer: f32,
}

/// Strona CAB PRESS: różnica ciśnień, prędkość zmiany wysokości kabiny, wysokość kabiny, zawór wylotowy.
#[derive(Clone, Debug)]
pub struct CabPress {
    pub dp: f32,
    pub cab_vs: f32,
    pub cab_alt: f32,
    pub ldg_elev: f32,
    /// Otwarcie zaworu wylotowego 0–1.
    pub outflow: f32,
    pub safety_open: bool,
    pub packs: [bool; 2],
}

#[derive(Clone, Debug)]
pub struct Ecam {
    pub thr_mode: Option<(&'static str, f32)>,
    pub n1: (f32, f32),
    /// Ciąg (% maksymalnego) – bez podania liczony z N1.
    pub thr: Option<(f32, f32)>,
    pub rev: (f32, f32),
    pub egt: (f32, f32),
    pub egt_limit: f32,
    pub memo: Vec<(String, Color32)>,
    pub warning: Option<Warning>,
    pub page: Option<SdPage>,
    pub tat: f32,
    pub sat: f32,
    pub isa: f32,
    pub flt: String,
    pub gw: Option<f32>,
    pub gwcg: Option<f32>,
    pub fob: Option<f32>,
    pub time: f32,
}

impl Default for Ecam {
    fn default() -> Self {
        Self { thr_mode: Some(("CLB", 98.0)), n1: (0.0, 0.0), thr: None, rev: (0.0, 0.0), egt: (0.0, 0.0), egt_limit: 1000.0, memo: Vec::new(), warning: None, page: None, tat: -36.0, sat: -66.0, isa: -3.0, flt: "00:00".into(), gw: None, gwcg: None, fob: None, time: 0.0 }
    }
}

/// Ciąg w % maksymalnego z N1 (bieg jałowy: N1 ≈ 20%, THR ≈ 2,6%).
pub fn thr_from_n1(n1: f32) -> f32 {
    if n1 <= 0.0 {
        0.0
    } else if n1 < 20.0 {
        2.6 * n1 / 20.0
    } else {
        (2.6 + 97.4 * ((n1 - 20.0) / 80.0).powf(1.6)).min(100.0)
    }
}

/// Napis jak w SVG: `y` – linia bazowa, `a` – zakotwiczenie (−1 początek, 0 środek, 1 koniec).
fn t(s: &Scr, x: f32, y: f32, txt: impl ToString, size: f32, c: Color32, a: i8) {
    let al = match a {
        -1 => Align2::LEFT_CENTER,
        0 => Align2::CENTER_CENTER,
        _ => Align2::RIGHT_CENTER,
    };
    s.text(x, y - size * 0.36, txt, size, c, al);
}

/// Punkt łuku: kąt w stopniach (0 – w prawo, rośnie zgodnie z ruchem wskazówek zegara).
fn apt(cx: f32, cy: f32, r: f32, deg: f32) -> (f32, f32) {
    let a = deg.to_radians();
    (cx + r * a.cos(), cy + r * a.sin())
}

fn arcp(s: &Scr, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, w: f32, c: Color32) {
    let n = (((a1 - a0).abs() / 4.0).ceil() as usize).max(2);
    let pts: Vec<(f32, f32)> = (0..=n).map(|i| apt(cx, cy, r, a0 + (a1 - a0) * i as f32 / n as f32)).collect();
    s.poly(&pts, w, c, false);
}

fn f0(v: f32) -> String {
    format!("{:.0}", v.round())
}
fn f1(v: f32) -> String {
    format!("{v:.1}")
}

impl Ecam {
    pub fn height(&self) -> f32 {
        H + self.warning.as_ref().map(|w| 26.0 + w.lines.len() as f32 * 13.0).unwrap_or(0.0)
    }

    pub fn draw(&self, p: &Painter, r: Rect) {
        let hh = self.height();
        let s = Scr::new(p, r, W, hh);
        if let Some((m, v)) = self.thr_mode {
            t(&s, 180.0, 20.0, format!("{m} {v:.1}%"), 15.0, col::CYAN, 0);
        }
        t(&s, 28.0, 60.0, "EGT", 11.0, col::WHITE, -1);
        t(&s, 28.0, 73.0, "°C", 10.0, col::CYAN, -1);
        t(&s, 332.0, 60.0, "EGT", 11.0, col::WHITE, 1);
        t(&s, 332.0, 73.0, "°C", 10.0, col::CYAN, 1);
        egt_dial(&s, 44.0, 108.0, self.egt.0, self.egt_limit);
        egt_dial(&s, 316.0, 108.0, self.egt.1, self.egt_limit);
        let thr = self.thr.unwrap_or((thr_from_n1(self.n1.0), thr_from_n1(self.n1.1)));
        thr_dial(&s, 128.0, 72.0, thr.0, self.n1.0, self.rev.0);
        thr_dial(&s, 232.0, 72.0, thr.1, self.n1.1, self.rev.1);
        t(&s, 180.0, 92.0, "THR", 11.0, col::WHITE, 0);
        t(&s, 180.0, 104.0, "%", 10.0, col::CYAN, 0);
        t(&s, 118.0, 130.0, f1(self.n1.0), 14.0, col::GREEN, 1);
        t(&s, 180.0, 130.0, "– N1 –", 11.0, col::WHITE, 0);
        t(&s, 180.0, 142.0, "%", 10.0, col::CYAN, 0);
        t(&s, 242.0, 130.0, f1(self.n1.1), 14.0, col::GREEN, -1);
        for (i, (m, c)) in self.memo.iter().take(2).enumerate() {
            t(&s, 14.0, 154.0 + i as f32 * 12.0, m, 10.0, *c, -1);
        }
        let mut band = 0.0;
        if let Some(w) = &self.warning {
            band = 26.0 + w.lines.len() as f32 * 13.0;
            s.line(8.0, SEP, W - 8.0, SEP, 1.4, col::WHITE);
            t(&s, 14.0, SEP + 18.0, &w.title, 13.0, w.color, -1);
            if w.master && (self.time * 1.1).fract() < 0.65 {
                s.rect(W - 104.0, SEP + 5.0, 94.0, 18.0, col::RED);
                t(&s, W - 57.0, SEP + 18.0, "MASTER WARN", 11.0, Color32::WHITE, 0);
            }
            for (i, l) in w.lines.iter().enumerate() {
                t(&s, 22.0, SEP + 34.0 + i as f32 * 13.0, l, 11.0, col::CYAN, -1);
            }
        }
        // strona SD i dolny pasek – przesunięte o pasek alarmu
        let sd = Scr { p: s.p.clone(), o: s.pt(0.0, band), k: s.k };
        sd.line(8.0, SEP, W - 8.0, SEP, 1.4, col::WHITE);
        match &self.page {
            Some(SdPage::Eng(e)) => page_eng(&sd, e),
            Some(SdPage::Wheel(w)) => page_wheel(&sd, w),
            Some(SdPage::Fctl(f)) => page_fctl(&sd, f),
            Some(SdPage::Cruise(c)) => page_cruise(&sd, c),
            Some(SdPage::Fuel(f)) => page_fuel(&sd, f),
            Some(SdPage::Apu(a)) => page_apu(&sd, a),
            Some(SdPage::Door(d)) => page_door(&sd, d),
            Some(SdPage::Elec(e)) => page_elec(&sd, e),
            Some(SdPage::Bleed(b)) => page_bleed(&sd, b),
            Some(SdPage::Cond(c)) => page_cond(&sd, c),
            Some(SdPage::Press(p)) => page_press(&sd, p),
            None => {}
        }
        self.footer(&sd);
    }

    fn footer(&self, s: &Scr) {
        for x in [(6.0, 112.0), (122.0, 116.0), (242.0, 112.0)] {
            s.frame(x.0, FOOT, x.1, 54.0, 1.0, col::WHITE);
        }
        for (i, (l, v)) in [("TAT", self.tat), ("SAT", self.sat), ("ISA", self.isa)].iter().enumerate() {
            let y = FOOT + 16.0 + i as f32 * 15.0;
            t(s, 14.0, y, l, 10.0, col::WHITE, -1);
            t(s, 84.0, y, if *v > 0.0 { format!("+{}", f0(*v)) } else { f0(*v) }, 11.0, col::GREEN, 1);
            t(s, 90.0, y, "°C", 9.0, col::CYAN, -1);
        }
        t(s, 150.0, FOOT + 18.0, "FLT", 10.0, col::WHITE, -1);
        t(s, 212.0, FOOT + 18.0, &self.flt, 11.0, col::GREEN, 1);
        let now = chrono_now();
        t(s, 180.0, FOOT + 42.0, now, 15.0, col::GREEN, 0);
        for (i, (l, v, u)) in [("GW", self.gw, "KG"), ("GWCG", self.gwcg, "%"), ("FOB", self.fob, "KG")].iter().enumerate() {
            let y = FOOT + 16.0 + i as f32 * 15.0;
            t(s, 248.0, y, l, 10.0, col::WHITE, -1);
            let txt = match v {
                None => "--".to_string(),
                Some(v) if *l == "GWCG" => f1(*v),
                Some(v) => f0(*v),
            };
            t(s, 326.0, y, txt, 11.0, col::GREEN, 1);
            t(s, 330.0, y, u, 9.0, col::CYAN, -1);
        }
    }
}

/// Bieżący czas (GG:MM:SS, czas UTC jak w samolocie).
fn chrono_now() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let d = secs % 86400;
    format!("{:02}:{:02}:{:02}", d / 3600, (d / 60) % 60, d % 60)
}

fn thr_dial(s: &Scr, cx: f32, cy: f32, thr: f32, n1: f32, rev: f32) {
    let r = 38.0;
    let (a0, a1) = (150.0f32, 360.0f32);
    let ang = |v: f32| a0 + (a1 - a0) * v.clamp(0.0, 110.0) / 110.0;
    arcp(s, cx, cy, r, a0, ang(100.0), 2.0, col::WHITE);
    arcp(s, cx, cy, r, ang(100.0), a1, 3.0, col::RED);
    for v in [0.0f32, 50.0, 100.0] {
        let (a, b) = apt(cx, cy, r, ang(v));
        let (c, d) = apt(cx, cy, r - 7.0, ang(v));
        let (lx, ly) = apt(cx, cy, r - 15.0, ang(v));
        s.line(a, b, c, d, 1.6, col::WHITE);
        t(s, lx, ly + 4.0, (v / 10.0) as i32, 10.0, col::WHITE, 0);
    }
    let (nx, ny) = apt(cx, cy, r - 4.0, ang(n1));
    s.line(cx, cy, nx, ny, 2.4, col::GREEN);
    let (x0, y0) = apt(cx, cy, r - 3.0, ang(thr));
    let (x1, y1) = apt(cx, cy, r + 6.0, ang(thr));
    s.line(x0, y0, x1, y1, 2.4, col::CYAN);
    if rev > 0.01 {
        let c = if rev >= 0.99 { col::GREEN } else { col::AMBER };
        s.rect(cx - 19.0, cy - 27.0, 38.0, 16.0, col::BG);
        s.frame(cx - 19.0, cy - 27.0, 38.0, 16.0, 1.2, c);
        t(s, cx, cy - 14.5, "REV", 12.0, c, 0);
    }
    s.frame(cx + 2.0, cy + 4.0, 40.0, 17.0, 1.0, col::WHITE);
    t(s, cx + 39.0, cy + 17.0, f1(thr), 13.0, col::GREEN, 1);
}

fn egt_dial(s: &Scr, cx: f32, cy: f32, v: f32, limit: f32) {
    let r = 24.0;
    let (a0, a1) = (180.0f32, 330.0f32);
    let max = limit * 1.12;
    let ang = |x: f32| a0 + (a1 - a0) * x.clamp(0.0, max) / max;
    arcp(s, cx, cy, r, a0, ang(limit), 1.8, col::WHITE);
    arcp(s, cx, cy, r, ang(limit), a1, 3.0, col::RED);
    let hot = v > limit;
    let (nx, ny) = apt(cx, cy, r - 3.0, ang(v));
    s.line(cx, cy, nx, ny, 2.2, if hot { col::RED } else { col::GREEN });
    s.frame(cx - 18.0, cy + 6.0, 36.0, 17.0, 1.0, col::WHITE);
    t(s, cx, cy + 19.0, f0(v), 13.0, if hot { col::RED } else { col::GREEN }, 0);
}

fn page_eng(s: &Scr, e: &[EngData; 2]) {
    let [l, r] = e;
    let row = |y: f32, label: &str, unit: &str, a: String, b: String, wa: bool, wb: bool| {
        t(s, 92.0, y, a, 14.0, if wa { col::AMBER } else { col::GREEN }, 1);
        s.line(110.0, y - 4.0, 128.0, y - 4.0, 1.0, col::WHITE);
        t(s, 180.0, y - 2.0, label, 11.0, col::WHITE, 0);
        if !unit.is_empty() {
            t(s, 180.0, y + 10.0, unit, 9.0, col::CYAN, 0);
        }
        s.line(232.0, y - 4.0, 250.0, y - 4.0, 1.0, col::WHITE);
        t(s, 300.0, y, b, 14.0, if wb { col::AMBER } else { col::GREEN }, 1);
    };
    row(SEP + 34.0, "FF", "KG/H", f0(l.ff), f0(r.ff), false, false);
    row(SEP + 62.0, "N2", "%", f1(l.n2), f1(r.n2), false, false);
    row(SEP + 86.0, "N3", "%", f1(l.n3), f1(r.n3), false, false);
    row(SEP + 118.0, "OIL", "QT", f1(l.oil_q), f1(r.oil_q), l.oil_q < 4.0, r.oil_q < 4.0);
    row(SEP + 142.0, "°C", "", f0(l.oil_t), f0(r.oil_t), l.oil_t > 155.0, r.oil_t > 155.0);
    row(SEP + 166.0, "PSI", "", f0(l.oil_p), f0(r.oil_p), l.oil_p < 13.0, r.oil_p < 13.0);
    t(s, 180.0, SEP + 192.0, "VIB", 11.0, col::WHITE, 0);
    for (i, k) in ["N1", "N2", "N3"].iter().enumerate() {
        let y = SEP + 208.0 + i as f32 * 14.0;
        t(s, 92.0, y, f1(l.vib[i]), 12.0, if l.vib[i] > 4.0 { col::AMBER } else { col::GREEN }, 1);
        t(s, 180.0, y, k, 10.0, col::WHITE, 0);
        t(s, 300.0, y, f1(r.vib[i]), 12.0, if r.vib[i] > 4.0 { col::AMBER } else { col::GREEN }, 1);
    }
}

fn page_wheel(s: &Scr, w: &Wheel) {
    let y0 = SEP;
    let (g, wh, c) = (col::GREEN, col::WHITE, col::CYAN);
    let gear_c = if w.gear == GearInd::Transit { col::RED } else { g };
    // drzwi wnęki nad goleniją: zamknięte – zielona kreska między znacznikami, otwarte – bursztynowe skrzydła
    // opuszczone w dół (kąt zależy od otwarcia)
    let door_c = if w.doors > 0.02 { col::AMBER } else { g };
    let gear_sym = |cx: f32, cy: f32| {
        s.line(cx - 12.0, cy - 12.0, cx - 12.0, cy - 4.0, 1.4, wh);
        s.line(cx + 12.0, cy - 12.0, cx + 12.0, cy - 4.0, 1.4, wh);
        if w.doors <= 0.02 {
            s.line(cx - 18.0, cy - 8.0, cx + 18.0, cy - 8.0, 1.4, wh);
            s.line(cx - 11.0, cy - 8.0, cx + 11.0, cy - 8.0, 2.2, door_c);
        } else {
            let a = w.doors.min(1.0) * 1.2;
            s.line(cx - 18.0, cy - 8.0, cx - 12.0, cy - 8.0, 1.4, wh);
            s.line(cx + 12.0, cy - 8.0, cx + 18.0, cy - 8.0, 1.4, wh);
            s.line(cx - 12.0, cy - 8.0, cx - 12.0 + 11.0 * a.cos(), cy - 8.0 + 11.0 * a.sin(), 2.2, door_c);
            s.line(cx + 12.0, cy - 8.0, cx + 12.0 - 11.0 * a.cos(), cy - 8.0 + 11.0 * a.sin(), 2.2, door_c);
        }
        if w.gear != GearInd::Up {
            let tri = [(cx - 11.0, cy - 2.0), (cx + 11.0, cy - 2.0), (cx, cy + 12.0)];
            if w.gear == GearInd::Down {
                s.fill(&tri, gear_c);
            }
            s.poly(&tri, 1.4, gear_c, true);
        }
    };
    s.frame(8.0, y0 + 6.0, 56.0, 18.0, 1.2, c);
    t(s, 36.0, y0 + 19.0, "WHEEL", 12.0, wh, 0);
    gear_sym(120.0, y0 + 30.0);
    t(s, 120.0, y0 + 58.0, "N/W STEER", 9.0, if w.steer { g } else { col::AMBER }, 0);
    gear_sym(56.0, y0 + 74.0);
    gear_sym(184.0, y0 + 74.0);
    let ax = [y0 + 104.0, y0 + 142.0, y0 + 180.0];
    for (cx, first, side) in [(56.0f32, 0usize, -1.0f32), (184.0, 6, 1.0)] {
        s.line(cx, ax[0] - 8.0, cx, ax[2] + 8.0, 2.0, g);
        for (row, &y) in ax.iter().enumerate() {
            s.line(cx - 22.0, y, cx + 22.0, y, 1.6, g);
            for d in [-1.0f32, 1.0] {
                let outer = d == side;
                let i = first + row * 2 + if outer { 0 } else { 1 };
                let x = cx + d * 22.0;
                let temp = w.brake_t[i];
                s.rect(x - 6.0, y - 9.0, 12.0, 18.0, col::BG);
                s.frame(x - 6.0, y - 9.0, 12.0, 18.0, 1.4, g);
                t(s, x, y + 3.5, i + 1, 8.0, wh, 0);
                let tx = x + d * 12.0;
                let a = if d < 0.0 { 1 } else { -1 };
                t(s, tx, y - 1.0, f0(temp), 11.0, if temp > 300.0 { col::AMBER } else { g }, a);
                t(s, tx, y + 11.0, f0(w.tyre[i]), 9.0, g, a);
            }
        }
    }
    t(s, 120.0, ax[0] + 3.0, "°C", 9.0, c, 0);
    t(s, 120.0, ax[2] + 3.0, "PSI", 9.0, c, 0);
    t(s, 120.0, y0 + 214.0, if w.park_brk { "PARK BRK ON" } else { "A-SKID" }, 10.0, if w.park_brk { g } else { wh }, 0);
    s.line(240.0, y0 + 8.0, 240.0, y0 + 244.0, 1.0, wh);
    t(s, 248.0, y0 + 20.0, "BRK CTL", 9.0, wh, -1);
    t(s, 248.0, y0 + 36.0, "STEER CTL", 9.0, wh, -1);
    for k in 0..2 {
        let x = 318.0 + k as f32 * 16.0;
        for yy in [y0 + 11.0, y0 + 27.0] {
            s.frame(x, yy, 12.0, 12.0, 1.0, g);
            t(s, x + 6.0, yy + 9.5, k + 1, 9.0, g, 0);
        }
    }
    let brk_mode = |y: f32, label: &str| {
        t(s, 300.0, y, label, 9.0, wh, 0);
        s.frame(246.0, y + 4.0, 34.0, 13.0, 1.2, g);
        t(s, 263.0, y + 14.0, "NORM", 9.0, g, 0);
        t(s, 300.0, y + 14.0, "ALTN", 9.0, wh, 0);
        t(s, 336.0, y + 14.0, "EMER", 9.0, wh, 0);
    };
    let accu = |cy: f32, v: f32, label: &str| {
        let (cx, r) = (300.0f32, 22.0f32);
        let ang = |x: f32| 200.0 + 140.0 * x.clamp(0.0, 5.0) / 5.0;
        arcp(s, cx, cy, r, 200.0, 340.0, 1.4, wh);
        arcp(s, cx, cy, r, ang(3.0), 340.0, 3.0, g);
        arcp(s, cx, cy, r, 200.0, ang(1.0), 3.0, col::AMBER);
        let (nx, ny) = apt(cx, cy, r - 3.0, ang(v));
        s.line(cx, cy, nx, ny, 2.2, g);
        t(s, cx - r - 6.0, cy + 4.0, "0", 9.0, wh, 1);
        t(s, cx + r + 6.0, cy + 4.0, "5", 9.0, wh, -1);
        t(s, cx, cy + 14.0, label, 9.0, wh, 0);
        t(s, cx, cy - r - 3.0, format!("{v:.1}"), 9.0, g, 0);
    };
    brk_mode(y0 + 56.0, "Y BRK MODE");
    accu(y0 + 108.0, w.accu.0, "Y ACCU");
    accu(y0 + 162.0, w.accu.1, "G ACCU");
    brk_mode(y0 + 196.0, "G BRK MODE");
}

fn page_fctl(s: &Scr, f: &Fctl) {
    let (g, wh) = (col::GREEN, col::WHITE);
    let cx = 180.0f32;
    let vscale = |x: f32, yc: f32, h: f32, val: f32, max: f32, side: f32, hyd: &str| {
        let y = yc + (val / max).clamp(-1.0, 1.0) * h / 2.0;
        let tx = x + side * 4.0;
        s.line(x, yc - h / 2.0, x, yc + h / 2.0, 1.2, wh);
        for k in [-1.0f32, -0.5, 0.0, 0.5, 1.0] {
            s.line(x, yc + k * h / 2.0, x - side * if k == 0.0 { 7.0 } else { 4.0 }, yc + k * h / 2.0, if k == 0.0 { 1.4 } else { 1.0 }, wh);
        }
        s.fill(&[(tx, y), (tx + side * 9.0, y - 5.0), (tx + side * 9.0, y + 5.0)], g);
        t(s, x - side * 3.0, yc + h / 2.0 + 12.0, hyd, 8.0, g, 0);
    };
    let (root_y, tip_y) = (SEP + 92.0, SEP + 76.0);
    let wing_y = |x: f32| {
        let d = (x - cx).abs();
        if d < 24.0 { root_y } else { root_y - (d - 24.0) / (cx - 24.0 - 30.0) * (root_y - tip_y) }
    };
    let sp_x = [34.0f32, 46.0, 70.0, 82.0, 94.0, 106.0, 118.0];
    let spoiler = |x: f32, deg: f32, n: usize| {
        let yw = wing_y(x);
        let len = (deg.max(0.0) / 45.0).min(1.0) * 22.0;
        if len < 1.5 {
            s.line(x - 4.0, yw - 3.0, x + 4.0, yw - 3.0, 2.0, g);
        } else {
            s.line(x, yw - 3.0, x, yw - 3.0 - len, 2.0, g);
            s.poly(&[(x - 4.0, yw - 3.0 - len + 5.0), (x, yw - 3.0 - len), (x + 4.0, yw - 3.0 - len + 5.0)], 1.6, g, false);
        }
        t(s, x, yw + 11.0, n, 8.0, wh, 0);
    };
    t(s, 14.0, SEP + 22.0, "F/CTL", 13.0, wh, -1);
    s.line(14.0, SEP + 26.0, 56.0, SEP + 26.0, 1.0, wh);
    if f.sp_l.iter().all(|v| *v > 2.0) && f.sp_r.iter().all(|v| *v > 2.0) {
        t(s, cx, SEP + 22.0, "SPD BRK", 11.0, g, 0);
    }
    if let Some(conf) = f.conf {
        t(s, 250.0, SEP + 22.0, "S", 10.0, col::CYAN, -1);
        s.frame(260.0, SEP + 14.0, 30.0, 9.0, 1.0, wh);
        s.rect(260.0, SEP + 14.0, 30.0 * f.slat, 9.0, g);
        s.frame(294.0, SEP + 14.0, 30.0, 9.0, 1.0, wh);
        s.rect(294.0, SEP + 14.0, 30.0 * f.flap, 9.0, g);
        t(s, 332.0, SEP + 22.0, "F", 10.0, col::CYAN, -1);
        t(s, 292.0, SEP + 36.0, conf, 11.0, g, 0);
    }
    // obrys skrzydeł od tyłu (wznios) z kadłubem
    let mut outline = vec![(30.0, tip_y), (cx - 24.0, root_y)];
    for i in 1..8 {
        let u = i as f32 / 8.0;
        let x = cx - 24.0 + 48.0 * u;
        let y = root_y + 10.0 * 4.0 * u * (1.0 - u) * 0.5 * 2.0 * 0.5;
        outline.push((x, y));
    }
    outline.extend([(cx + 24.0, root_y), (330.0, tip_y)]);
    s.poly(&outline, 1.4, wh, false);
    for (i, d) in f.sp_l.iter().enumerate() {
        spoiler(cx - 24.0 - sp_x[i] + 22.0, *d, i + 1);
    }
    for (i, d) in f.sp_r.iter().enumerate() {
        spoiler(cx + 24.0 + sp_x[i] - 22.0, *d, i + 1);
    }
    t(s, cx, root_y - 14.0, "SPLR", 9.0, wh, 0);
    t(s, 24.0, tip_y - 34.0, "L AIL", 9.0, wh, 0);
    t(s, 336.0, tip_y - 34.0, "R AIL", 9.0, wh, 0);
    vscale(18.0, tip_y + 10.0, 54.0, f.ail_l, 25.0, 1.0, "G");
    vscale(42.0, tip_y + 14.0, 46.0, f.ail_l, 25.0, 1.0, "Y");
    vscale(318.0, tip_y + 14.0, 46.0, f.ail_r, 25.0, -1.0, "G");
    vscale(342.0, tip_y + 10.0, 54.0, f.ail_r, 25.0, -1.0, "Y");
    let elev_y = SEP + 180.0;
    t(s, 76.0, elev_y - 40.0, "L ELEV", 9.0, wh, 0);
    t(s, 284.0, elev_y - 40.0, "R ELEV", 9.0, wh, 0);
    vscale(76.0, elev_y, 58.0, f.elev, 25.0, 1.0, "G Y");
    vscale(284.0, elev_y, 58.0, f.elev, 25.0, -1.0, "G Y");
    let (rud_cy, rud_r) = (SEP + 160.0, 34.0f32);
    t(s, cx, rud_cy - 9.0, "RUD", 9.0, wh, 0);
    arcp(s, cx, rud_cy, rud_r, 90.0 - 52.0, 90.0 + 52.0, 1.3, wh);
    for a in [-50.0f32, -25.0, 0.0, 25.0, 50.0] {
        let (x0, y0) = apt(cx, rud_cy, rud_r, 90.0 + a);
        let (x1, y1) = apt(cx, rud_cy, rud_r + if a == 0.0 { 7.0 } else { 4.0 }, 90.0 + a);
        s.line(x0, y0, x1, y1, if a == 0.0 { 1.4 } else { 1.0 }, wh);
    }
    let ra = (90.0 + (f.rudder / 30.0).clamp(-1.0, 1.0) * 50.0).to_radians();
    s.line(cx, rud_cy, cx + ra.cos() * (rud_r - 3.0), rud_cy + ra.sin() * (rud_r - 3.0), 2.4, g);
    s.disc(cx, rud_cy, 4.0, Color32::from_rgb(58, 64, 71));
    s.circle(cx, rud_cy, 4.0, 1.0, wh);
    t(s, cx, rud_cy + rud_r + 12.0, "G B Y", 8.0, g, 0);
    t(s, cx - 44.0, rud_cy - 4.0, "RUD TRIM", 8.0, wh, 1);
    t(s, cx - 44.0, rud_cy + 8.0, "L 0.0°", 10.0, col::CYAN, 1);
    t(s, cx + 44.0, rud_cy - 4.0, "PITCH TRIM", 8.0, wh, -1);
    t(s, cx + 44.0, rud_cy + 8.0, format!("{}° {}", f1(f.pitch_trim.abs()), if f.pitch_trim >= 0.0 { "UP" } else { "DN" }), 11.0, g, -1);
}

fn page_fuel(s: &Scr, f: &Fuel) {
    let y0 = SEP;
    let (g, wh, c) = (col::GREEN, col::WHITE, col::CYAN);
    let fob = f.l + f.c + f.r;
    let block = f.block.unwrap_or(fob + f.fu.0 + f.fu.1);
    let diff = fob + f.fu.0 + f.fu.1 - block;
    let line_c = if f.pumps { g } else { col::AMBER };
    let base = y0 + 206.0;
    let (tip_top, root_top, ctr_top) = (y0 + 154.0, y0 + 122.0, y0 + 116.0);
    let (xl, xr) = (128.0f32, 232.0f32);
    let eng_x = [96.0f32, 264.0];
    let eng_y = y0 + 76.0;
    let pump = |x: f32, y: f32, on: bool| {
        s.frame(x - 6.0, y - 6.0, 12.0, 12.0, 1.4, if on { g } else { wh });
        if on {
            s.line(x, y - 6.0, x, y + 6.0, 1.4, g);
        } else {
            s.line(x - 6.0, y, x + 6.0, y, 1.4, wh);
        }
    };
    let ctr_on = f.pumps && f.c > 50.0;
    s.frame(10.0, y0 + 8.0, 52.0, 20.0, 1.2, c);
    t(s, 36.0, y0 + 23.0, "FUEL", 14.0, wh, 0);
    t(s, 206.0, y0 + 21.0, "(FOB + FU) − BLOCK =", 10.0, wh, 0);
    t(s, 326.0, y0 + 21.0, f0(diff), 12.0, if diff.abs() > 1000.0 { col::AMBER } else { g }, 1);
    t(s, 330.0, y0 + 21.0, "KG", 10.0, if diff.abs() > 1000.0 { col::AMBER } else { g }, -1);
    for (k, x) in eng_x.iter().enumerate() {
        // silnik jak na A350: srebrna gondola widziana z góry (jasny środek, ciemniejsze brzegi, zaokrąglony wlot,
        // zwężenie ku dyszy, ciemny stożek wylotu), na niej zawór odcinający LP – kółko z pionową kreską (otwarty)
        let n = 16;
        for i in 0..n {
            let (u0, u1) = (i as f32 / n as f32 * 2.0 - 1.0, (i + 1) as f32 / n as f32 * 2.0 - 1.0);
            let um = (u0 + u1) / 2.0;
            let shade = (0.38 + 0.62 * (1.0 - um * um).max(0.0).powf(0.6)) * (1.0 + 0.18 * (-(um + 0.3).powi(2) * 9.0).exp());
            let v = (205.0 * shade).min(245.0) as u8;
            let top = |u: f32| eng_y - 22.0 + 4.0 * (1.0 - (1.0 - u * u).max(0.0).sqrt());
            s.fill(&[(x + u0 * 13.0, top(u0)), (x + u1 * 13.0, top(u1)), (x + u1 * 10.0, eng_y + 17.0), (x + u0 * 10.0, eng_y + 17.0)], Color32::from_rgb(v, v.saturating_add(3), v.saturating_add(8)));
        }
        // ciemny pas wlotu u góry i stożek wylotu
        s.line(x - 11.0, eng_y - 19.5, x + 11.0, eng_y - 19.5, 1.0, Color32::from_rgb(110, 116, 124));
        s.fill(&[(x - 3.2, eng_y + 1.0), (x + 3.2, eng_y + 1.0), (x + 1.4, eng_y + 17.0), (x - 1.4, eng_y + 17.0)], Color32::from_rgb(34, 38, 44));
        s.circle(*x, eng_y - 4.0, 7.5, 1.6, g);
        s.line(*x, eng_y - 11.5, *x, eng_y + 3.5, 1.6, g);
        t(s, x - 15.0, eng_y - 8.0, k + 1, 11.0, wh, 1);
        t(s, *x, y0 + 34.0, "FU", 10.0, wh, 0);
        t(s, *x, y0 + 47.0, f0(if k == 0 { f.fu.0 } else { f.fu.1 }), 13.0, g, 0);
    }
    t(s, 180.0, y0 + 40.0, "FU", 10.0, wh, 0);
    t(s, 180.0, y0 + 51.0, "TOTAL", 10.0, wh, 0);
    t(s, 180.0, y0 + 64.0, f0(f.fu.0 + f.fu.1), 13.0, g, 0);
    t(s, 180.0, y0 + 74.0, "KG", 8.0, c, 0);
    s.poly(&[(117.0, base - 52.0), (117.0, y0 + 108.0), (eng_x[0], y0 + 108.0), (eng_x[0], eng_y + 16.0)], 1.4, line_c, false);
    s.poly(&[(243.0, base - 52.0), (243.0, y0 + 108.0), (eng_x[1], y0 + 108.0), (eng_x[1], eng_y + 16.0)], 1.4, line_c, false);
    if ctr_on {
        s.poly(&[(xl + 30.0, base - 46.0), (xl + 30.0, y0 + 108.0), (117.0, y0 + 108.0)], 1.4, line_c, false);
        s.poly(&[(xr - 30.0, base - 46.0), (xr - 30.0, y0 + 108.0), (243.0, y0 + 108.0)], 1.4, line_c, false);
    }
    for x in [162.0f32, 198.0] {
        s.circle(x, y0 + 92.0, 8.0, 1.4, g);
        s.line(x, y0 + 84.0, x, y0 + 100.0, 1.6, g);
    }
    s.poly(&[(22.0, base), (22.0, tip_top), (xl, root_top), (xl + 6.0, ctr_top), (xr - 6.0, ctr_top), (xr, root_top), (338.0, tip_top), (338.0, base)], 1.4, wh, true);
    s.line(xl, root_top, xl, base, 1.2, wh);
    s.line(xr, root_top, xr, base, 1.2, wh);
    pump(110.0, base - 46.0, f.pumps);
    pump(124.0, base - 46.0, f.pumps);
    pump(xl + 30.0, base - 40.0, ctr_on);
    pump(xr - 30.0, base - 40.0, ctr_on);
    pump(236.0, base - 46.0, f.pumps);
    pump(250.0, base - 46.0, f.pumps);
    t(s, 76.0, base - 14.0, f0(f.l), 14.0, g, 0);
    t(s, 180.0, base - 14.0, f0(f.c), 14.0, g, 0);
    t(s, 284.0, base - 14.0, f0(f.r), 14.0, g, 0);
    t(s, 30.0, base - 18.0, f0(f.temps.0), 10.0, g, -1);
    t(s, 28.0, base - 6.0, "°C", 8.0, c, -1);
    t(s, 330.0, base - 18.0, f0(f.temps.1), 10.0, g, 1);
    t(s, 332.0, base - 6.0, "°C", 8.0, c, 1);
    t(s, 14.0, y0 + 228.0, "ALL ENG FF", 10.0, wh, -1);
    t(s, 14.0, y0 + 242.0, format!("{} ", f0(f.all_ff)), 12.0, g, -1);
    t(s, 56.0, y0 + 242.0, "KG/MIN", 8.0, c, -1);
}

fn page_cruise(s: &Scr, c: &Cruise) {
    let (g, wh) = (col::GREEN, col::WHITE);
    t(s, 14.0, SEP + 22.0, "CRUISE", 13.0, wh, -1);
    t(s, 14.0, SEP + 44.0, "FUEL", 11.0, wh, -1);
    for (y, l, u, v) in [(SEP + 66.0, "FF", "KG/H", c.ff), (SEP + 92.0, "FU", "KG", c.fu)] {
        t(s, 110.0, y, f0(v.0), 14.0, g, 1);
        t(s, 180.0, y - 2.0, l, 11.0, wh, 0);
        t(s, 180.0, y + 9.0, u, 8.0, col::CYAN, 0);
        t(s, 290.0, y, f0(v.1), 14.0, g, 1);
    }
    t(s, 14.0, SEP + 126.0, "CAB PRESS", 11.0, wh, -1);
    t(s, 210.0, SEP + 126.0, "LDG ELEVN", 10.0, wh, -1);
    t(s, 346.0, SEP + 126.0, format!("{} FT", f0(c.ldg_elev)), 12.0, g, 1);
    t(s, 14.0, SEP + 146.0, "DELTA P", 10.0, wh, -1);
    t(s, 150.0, SEP + 146.0, "AUTO CAB ALT", 10.0, wh, 0);
    t(s, 290.0, SEP + 146.0, "AUTO CAB V/S", 10.0, wh, 0);
    t(s, 14.0, SEP + 166.0, format!("{} PSI", f1(c.delta_p)), 13.0, g, -1);
    t(s, 150.0, SEP + 166.0, format!("{} FT", f0(c.cab_alt)), 13.0, g, 0);
    t(s, 290.0, SEP + 166.0, format!("{} FT/MIN", f0(c.cab_vs)), 13.0, g, 0);
    t(s, 14.0, SEP + 196.0, "COND", 11.0, wh, -1);
    s.poly(&[(62.0, SEP + 236.0), (60.0, SEP + 220.0), (76.0, SEP + 210.0), (326.0, SEP + 210.0), (326.0, SEP + 236.0)], 1.4, wh, true);
    s.line(140.0, SEP + 210.0, 140.0, SEP + 236.0, 1.0, wh);
    s.line(236.0, SEP + 210.0, 236.0, SEP + 236.0, 1.0, wh);
    for (i, tv) in c.temps.iter().enumerate() {
        t(s, [100.0, 188.0, 280.0][i], SEP + 229.0, f0(*tv), 12.0, g, 0);
    }
}

fn page_apu(s: &Scr, a: &Apu) {
    let y0 = SEP;
    let dial = |cx: f32, cy: f32, v: f32, max: f32, red: f32, label: &str, unit: &str, txt: String| {
        let r = 32.0;
        let ang = |x: f32| 160.0 + 220.0 * x.clamp(0.0, max) / max;
        arcp(s, cx, cy, r, 160.0, ang(red), 2.0, col::WHITE);
        arcp(s, cx, cy, r, ang(red), 380.0, 3.2, col::RED);
        let ticks: [f32; 3] = if label == "N" { [0.0, 50.0, 100.0] } else { [0.0, 500.0, 1000.0] };
        for tk in ticks {
            let (p1, q1) = apt(cx, cy, r, ang(tk));
            let (p2, q2) = apt(cx, cy, r - 6.0, ang(tk));
            let (lx, ly) = apt(cx, cy, r - 14.0, ang(tk));
            s.line(p1, q1, p2, q2, 1.4, col::WHITE);
            t(s, lx, ly + 3.0, if label == "N" { (tk / 10.0) as i32 } else { (tk / 100.0) as i32 }, 8.0, col::WHITE, 0);
        }
        let hot = v >= red;
        let (nx, ny) = apt(cx, cy, r - 4.0, ang(v));
        s.line(cx, cy, nx, ny, 2.4, if hot { col::RED } else { col::GREEN });
        t(s, cx - 52.0, cy - 18.0, label, 12.0, col::WHITE, -1);
        t(s, cx - 52.0, cy - 6.0, unit, 9.0, col::CYAN, -1);
        s.frame(cx + 4.0, cy + 6.0, 44.0, 17.0, 1.0, col::WHITE);
        t(s, cx + 45.0, cy + 19.0, txt, 13.0, if hot { col::RED } else { col::GREEN }, 1);
    };
    t(s, 180.0, y0 + 16.0, "APU", 13.0, col::WHITE, 0);
    let gc = if a.gen_on { col::WHITE } else { col::AMBER };
    s.frame(20.0, y0 + 24.0, 112.0, 62.0, 1.2, gc);
    t(s, 76.0, y0 + 38.0, "APU GEN", 11.0, gc, 0);
    let gv = if a.gen_on { col::GREEN } else { col::WHITE };
    for (i, (v, u)) in [(a.gen_load, "%"), (a.gen_v, "V"), (a.gen_hz, "HZ")].iter().enumerate() {
        let y = y0 + 54.0 + i as f32 * 13.0;
        t(s, 98.0, y, if a.gen_on { f0(*v) } else { "XX".into() }, 12.0, gv, 1);
        t(s, 104.0, y, u, 9.0, col::CYAN, -1);
    }
    t(s, 262.0, y0 + 38.0, "APU BLEED", 11.0, col::WHITE, 0);
    s.frame(232.0, y0 + 44.0, 60.0, 18.0, 1.0, col::WHITE);
    t(s, 276.0, y0 + 57.0, if a.n > 5.0 { f0(a.bleed_psi) } else { "XX".into() }, 12.0, col::GREEN, 1);
    t(s, 280.0, y0 + 57.0, "PSI", 9.0, col::CYAN, -1);
    s.line(262.0, y0 + 62.0, 262.0, y0 + 74.0, 1.6, col::GREEN);
    s.circle(262.0, y0 + 84.0, 10.0, 1.6, col::GREEN);
    if a.bleed_open {
        s.line(262.0, y0 + 74.0, 262.0, y0 + 94.0, 1.8, col::GREEN);
        s.line(262.0, y0 + 94.0, 262.0, y0 + 104.0, 1.6, col::GREEN);
    } else {
        s.line(252.0, y0 + 84.0, 272.0, y0 + 84.0, 1.8, col::GREEN);
    }
    if a.avail {
        t(s, 180.0, y0 + 66.0, "AVAIL", 14.0, col::GREEN, 0);
    }
    dial(96.0, y0 + 140.0, a.n, 120.0, 107.0, "N", "%", if a.n > 0.5 { f0(a.n) } else { "XX".into() });
    dial(96.0, y0 + 206.0, a.egt, 1200.0, a.egt_limit, "EGT", "°C", if a.n > 0.5 || a.egt > 40.0 { f0(a.egt) } else { "XX".into() });
    t(s, 206.0, y0 + 140.0, "FLAP", 10.0, col::WHITE, -1);
    t(s, 250.0, y0 + 140.0, if a.flap_open { "OPEN" } else { "CLOSED" }, 11.0, col::GREEN, -1);
    if let Some(fu) = a.fuel_used {
        t(s, 206.0, y0 + 160.0, "FUEL USED", 10.0, col::WHITE, -1);
        t(s, 326.0, y0 + 174.0, f0(fu), 12.0, col::GREEN, 1);
        t(s, 330.0, y0 + 174.0, "KG", 9.0, col::CYAN, -1);
    }
    if a.low_oil {
        t(s, 206.0, y0 + 196.0, "LOW OIL PR", 11.0, col::AMBER, -1);
    }
    if let Some(f) = a.fault {
        t(s, 206.0, y0 + 214.0, f, 11.0, col::AMBER, -1);
    }
}

fn page_door(s: &Scr, d: &Door) {
    let y0 = SEP;
    let cx = 180.0f32;
    let (top, bot, hw) = (y0 + 30.0, y0 + 238.0, 30.0f32);
    let ys = [y0 + 62.0, y0 + 104.0, y0 + 172.0, y0 + 218.0];
    t(s, cx, y0 + 16.0, "DOOR", 13.0, col::WHITE, 0);
    let mut outline = Vec::new();
    for i in 0..=8 {
        let u = i as f32 / 8.0;
        let a = std::f32::consts::PI * (1.0 - u);
        outline.push((cx + hw * a.cos(), top + 30.0 - 36.0 * a.sin()));
    }
    outline.extend([(cx + hw, bot - 20.0), (cx + 8.0, bot + 8.0), (cx - 8.0, bot + 8.0), (cx - hw, bot - 20.0)]);
    s.poly(&outline, 1.4, col::WHITE, true);
    s.line(cx - hw, y0 + 128.0, cx - hw - 40.0, y0 + 150.0, 1.0, col::WHITE.gamma_multiply(0.5));
    s.line(cx + hw, y0 + 128.0, cx + hw + 40.0, y0 + 150.0, 1.0, col::WHITE.gamma_multiply(0.5));
    for side in [1.0f32, -1.0] {
        for i in 0..4 {
            let k = if side > 0.0 { i } else { 4 + i };
            let (open, armed) = (d.open[k], d.armed[k]);
            let name = format!("{}{}", i + 1, if side > 0.0 { "L" } else { "R" });
            let x = if side > 0.0 { cx - hw - 12.0 } else { cx + hw + 2.0 };
            let c = if open { col::AMBER } else { col::GREEN };
            if open {
                s.rect(x, ys[i] - 9.0, 10.0, 18.0, col::AMBER);
            }
            s.frame(x, ys[i] - 9.0, 10.0, 18.0, 1.6, c);
            let a = if side > 0.0 { 1 } else { -1 };
            t(s, if side > 0.0 { x - 6.0 } else { x + 16.0 }, ys[i] + 4.0, &name, 10.0, if open { col::AMBER } else { col::WHITE }, a);
            let lx = if side > 0.0 { x - 30.0 } else { x + 40.0 };
            if open {
                t(s, lx, ys[i] + 4.0, if armed { "SLIDE" } else { "OPEN" }, 9.0, col::AMBER, a);
            } else if armed {
                t(s, lx, ys[i] + 4.0, "SLIDE", 9.0, col::GREEN, a);
            }
        }
    }
    for (y, open, label, h) in [(y0 + 84.0, d.cargo[0], "FWD CARGO", 20.0), (y0 + 194.0, d.cargo[1], "AFT CARGO", 20.0), (y0 + 232.0, d.cargo[2], "BULK", 10.0)] {
        if open {
            s.rect(cx + hw + 2.0, y - h / 2.0, 10.0, h, col::AMBER);
        }
        s.frame(cx + hw + 2.0, y - h / 2.0, 10.0, h, 1.6, if open { col::AMBER } else { col::GREEN });
        t(s, cx + hw + 16.0, y + 4.0, label, 9.0, if open { col::AMBER } else { col::WHITE }, -1);
    }
    let any = d.open.iter().any(|v| *v) || d.cargo.iter().any(|v| *v);
    t(s, 14.0, y0 + 244.0, if any { "DOORS OPEN" } else { "ALL DOORS CLOSED" }, 9.0, col::CYAN, -1);
}

fn page_elec(s: &Scr, e: &Elec) {
    let y0 = SEP;
    let bx = |x: f32, y: f32, w: f32, label: &str, on: bool, fault: bool, sub: Option<&str>| {
        let c = if fault { col::AMBER } else if on { col::GREEN } else { col::WHITE };
        s.frame(x, y, w, if sub.is_some() { 28.0 } else { 18.0 }, 1.3, c);
        t(s, x + w / 2.0, y + 13.0, label, 10.0, c, 0);
        if let Some(sub) = sub {
            t(s, x + w / 2.0, y + 24.0, if fault { "FAULT" } else if on { sub } else { "OFF" }, 8.0, if fault { col::AMBER } else { col::GREEN }, 0);
        }
    };
    let ln = |x1: f32, y1: f32, x2: f32, y2: f32, on: bool| {
        s.line(x1, y1, x2, y2, if on { 2.0 } else { 0.8 }, if on { col::GREEN } else { col::WHITE.gamma_multiply(0.5) });
    };
    let g = e.gen;
    let f = e.gen_fault;
    let (y1, y2, y3, y4) = (y0 + 26.0, y0 + 96.0, y0 + 150.0, y0 + 204.0);
    let on1 = (g[0] || g[1]) && e.ac1;
    let on2 = (g[2] || g[3]) && e.ac2;
    t(s, 180.0, y0 + 16.0, "ELEC", 13.0, col::WHITE, 0);
    bx(6.0, y1, 40.0, "GEN 1A", g[0] && !f[0], f[0], Some("115V"));
    bx(50.0, y1, 40.0, "GEN 1B", g[1] && !f[1], f[1], Some("115V"));
    bx(100.0, y1, 46.0, "APU GEN", e.apu, false, Some("115V"));
    bx(150.0, y1, 40.0, "EXT", e.ext, false, Some("AVAIL"));
    bx(194.0, y1, 44.0, "EMER", e.rat, false, Some("RAT"));
    bx(270.0, y1, 40.0, "GEN 2A", g[2] && !f[2], f[2], Some("115V"));
    bx(314.0, y1, 40.0, "GEN 2B", g[3] && !f[3], f[3], Some("115V"));
    ln(26.0, y1 + 28.0, 26.0, y2, g[0] && !f[0] && e.ac1);
    ln(70.0, y1 + 28.0, 70.0, y2, g[1] && !f[1] && e.ac1);
    ln(290.0, y1 + 28.0, 290.0, y2, g[2] && !f[2] && e.ac2);
    ln(334.0, y1 + 28.0, 334.0, y2, g[3] && !f[3] && e.ac2);
    ln(123.0, y1 + 28.0, 123.0, y2 - 14.0, e.apu);
    ln(170.0, y1 + 28.0, 170.0, y2 - 14.0, e.ext);
    let ground = e.apu || e.ext;
    ln(90.0, y2 - 14.0, 270.0, y2 - 14.0, ground && !on1 && !on2);
    ln(90.0, y2 - 14.0, 90.0, y2, ground && e.ac1 && !on1);
    ln(270.0, y2 - 14.0, 270.0, y2, ground && e.ac2 && !on2);
    bx(6.0, y2, 110.0, "AC 1", e.ac1, false, None);
    bx(244.0, y2, 110.0, "AC 2", e.ac2, false, None);
    ln(216.0, y1 + 28.0, 216.0, y3, e.rat);
    bx(130.0, y3, 100.0, "AC ESS", e.ac_ess, false, None);
    ln(116.0, y2 + 9.0, 130.0, y3 + 9.0, e.ac1 && e.ac_ess);
    bx(256.0, y3, 98.0, if e.bat { "BAT 28V" } else { "BAT OFF" }, e.bat, false, None);
    ln(256.0, y3 + 9.0, 230.0, y3 + 9.0, e.bat && !e.ac1 && !e.ac2);
    ln(61.0, y2 + 18.0, 61.0, y4, e.dc1);
    ln(299.0, y2 + 18.0, 299.0, y4, e.dc2);
    t(s, 70.0, (y2 + y4) / 2.0 + 4.0, "TRU 1", 8.0, col::WHITE, -1);
    t(s, 290.0, (y2 + y4) / 2.0 + 4.0, "TRU 2", 8.0, col::WHITE, 1);
    bx(6.0, y4, 110.0, "DC 1", e.dc1, false, None);
    bx(130.0, y4, 100.0, "DC ESS", e.dc_ess, false, None);
    bx(244.0, y4, 110.0, "DC 2", e.dc2, false, None);
    ln(180.0, y3 + 18.0, 180.0, y4, e.dc_ess);
    if e.shed {
        t(s, 180.0, y0 + 244.0, "GALLEY SHED", 10.0, col::AMBER, 0);
    }
}

/// Zawór na schemacie: kółko z kreską wzdłuż przepływu (otwarty) albo w poprzek (zamknięty).
fn valve(s: &Scr, x: f32, y: f32, open: bool, vertical: bool, c: Color32) {
    s.circle(x, y, 9.0, 1.6, c);
    if open == vertical {
        s.line(x, y - 9.0, x, y + 9.0, 1.8, c);
    } else {
        s.line(x - 9.0, y, x + 9.0, y, 1.8, c);
    }
}

fn page_bleed(s: &Scr, b: &Bleed) {
    let y0 = SEP;
    let (g, wh) = (col::GREEN, col::WHITE);
    t(s, 180.0, y0 + 16.0, "BLEED", 13.0, wh, 0);
    // wlot powietrza chłodzącego pakiety
    t(s, 180.0, y0 + 40.0, "RAM AIR", 9.0, wh, 0);
    t(s, 180.0, y0 + 54.0, format!("{}%", f0(b.ram * 100.0)), 11.0, g, 0);
    for (i, x) in [85.0f32, 275.0].into_iter().enumerate() {
        let c = if b.pack[i] { g } else { col::AMBER };
        s.frame(x - 45.0, y0 + 26.0, 90.0, 48.0, 1.2, wh);
        t(s, x, y0 + 39.0, format!("PACK {}", i + 1), 10.0, wh, 0);
        t(s, x + 6.0, y0 + 56.0, f0(b.pack_out[i]), 13.0, c, 1);
        t(s, x + 10.0, y0 + 56.0, "°C", 9.0, col::CYAN, -1);
        t(s, x + 6.0, y0 + 69.0, f0(b.flow[i]), 10.0, c, 1);
        t(s, x + 10.0, y0 + 69.0, "% FLOW", 8.0, col::CYAN, -1);
        s.line(x, y0 + 74.0, x, y0 + 83.0, 1.6, c);
        valve(s, x, y0 + 92.0, b.pack[i], true, c);
        s.line(x, y0 + 101.0, x, y0 + 128.0, 1.6, g);
        // za chłodnicą w pylonie
        s.frame(x - 32.0, y0 + 128.0, 64.0, 34.0, 1.0, wh);
        t(s, x + 8.0, y0 + 142.0, f0(b.psi[i]), 12.0, g, 1);
        t(s, x + 12.0, y0 + 142.0, "PSI", 8.0, col::CYAN, -1);
        t(s, x + 8.0, y0 + 157.0, f0(b.temp[i]), 12.0, g, 1);
        t(s, x + 12.0, y0 + 157.0, "°C", 8.0, col::CYAN, -1);
        s.line(x, y0 + 162.0, x, y0 + 172.0, 1.6, g);
        s.line(x - 20.0, y0 + 172.0, x + 20.0, y0 + 172.0, 1.6, g);
        for (k, (dx, open, l)) in [(-20.0f32, b.ip[i], "IP"), (20.0, b.hp[i], "HP")].into_iter().enumerate() {
            let _ = k;
            s.line(x + dx, y0 + 172.0, x + dx, y0 + 181.0, 1.6, if open { g } else { wh });
            valve(s, x + dx, y0 + 190.0, open, true, g);
            t(s, x + dx, y0 + 212.0, l, 9.0, wh, 0);
        }
        t(s, x, y0 + 236.0, (i + 1).to_string(), 14.0, wh, 0);
    }
    // zawór krzyżowy między stronami i upust z APU
    let xc = if b.xbleed { g } else { wh };
    s.line(85.0, y0 + 116.0, 171.0, y0 + 116.0, 1.2, xc);
    s.line(189.0, y0 + 116.0, 275.0, y0 + 116.0, 1.2, xc);
    valve(s, 180.0, y0 + 116.0, b.xbleed, false, g);
    t(s, 180.0, y0 + 103.0, "X BLEED", 8.0, wh, 0);
    s.line(180.0, y0 + 125.0, 180.0, y0 + 182.0, 1.2, if b.apu { g } else { wh });
    valve(s, 180.0, y0 + 191.0, b.apu, true, g);
    t(s, 180.0, y0 + 214.0, "APU", 10.0, wh, 0);
}

fn page_cond(s: &Scr, c: &Cond) {
    let y0 = SEP;
    let (g, wh) = (col::GREEN, col::WHITE);
    t(s, 14.0, y0 + 20.0, "COND", 13.0, wh, -1);
    t(s, 346.0, y0 + 20.0, "TEMP :", 10.0, wh, 1);
    t(s, 350.0, y0 + 20.0, "°C", 9.0, col::CYAN, -1);
    // obrys kadłuba z podziałem na strefy
    let (x0, x1, yt, yb) = (54.0f32, 336.0f32, y0 + 36.0, y0 + 116.0);
    s.poly(&[(x1, yt), (x0, yt), (x0 - 18.0, yt + 14.0), (x0 - 30.0, (yt + yb) / 2.0), (x0 - 18.0, yb - 14.0), (x0, yb), (x1, yb)], 1.4, wh, false);
    let n = c.zones.len().max(1);
    let w = (x1 - x0) / n as f32;
    let man = y0 + 150.0;
    for (k, (name, cab, duct, trim)) in c.zones.iter().enumerate() {
        let xl = x0 + w * k as f32;
        let xm = xl + w / 2.0;
        if k > 0 {
            s.line(xl, yt, xl, yb, 1.0, wh);
        }
        t(s, xm, yt + 14.0, name, 9.0, wh, 0);
        t(s, xm, yt + 40.0, f0(*cab), 15.0, g, 0);
        t(s, xm, yt + 64.0, f0(*duct), 11.0, g, 0);
        // zawór gorącego powietrza strefy (trim) – wskazówka pokazuje otwarcie
        s.line(xm, yb, xm, man - 12.0, 1.2, g);
        s.circle(xm, man - 4.0, 8.0, 1.4, g);
        let a = (180.0 + 180.0 * trim.clamp(0.0, 1.0)) as f32;
        let (nx, ny) = apt(xm, man - 4.0, 7.0, a);
        s.line(xm, man - 4.0, nx, ny, 1.6, g);
    }
    // przewód gorącego powietrza (trim) z dwoma zaworami odcinającymi
    s.line(x0 + w / 2.0, man + 4.0, x1 - w / 2.0, man + 4.0, 1.6, if c.hot_air.iter().any(|v| *v) { g } else { wh });
    for (i, x) in [120.0f32, 270.0].into_iter().enumerate() {
        s.line(x, man + 4.0, x, man + 20.0, 1.6, g);
        valve(s, x, man + 29.0, c.hot_air[i], true, g);
        t(s, x, man + 50.0, format!("HOT AIR {}", i + 1), 9.0, wh, 0);
    }
    t(s, 195.0, man + 30.0, "MIXER", 9.0, wh, 0);
    t(s, 195.0, man + 46.0, format!("{} °C", f0(c.mixer)), 11.0, g, 0);
    t(s, 14.0, man + 78.0, "CAB FANS", 9.0, wh, -1);
    t(s, 80.0, man + 78.0, if c.fans { "ON" } else { "OFF" }, 10.0, if c.fans { g } else { col::AMBER }, -1);
}

fn page_press(s: &Scr, p: &CabPress) {
    let y0 = SEP;
    let (g, wh) = (col::GREEN, col::WHITE);
    t(s, 14.0, y0 + 18.0, "CAB PRESS", 13.0, wh, -1);
    t(s, 186.0, y0 + 18.0, "LDG ELEV", 10.0, wh, -1);
    t(s, 250.0, y0 + 18.0, "AUTO", 9.0, g, -1);
    t(s, 346.0, y0 + 18.0, format!("{} FT", f0(p.ldg_elev)), 11.0, g, 1);
    // wskaźnik: łuk od 160° do 380°, czerwony zakres od `red`
    let dial = |cx: f32, cy: f32, v: f32, lo: f32, hi: f32, red: Option<f32>, label: &str, unit: &str, txt: String| {
        let r = 30.0;
        let ang = |x: f32| 160.0 + 220.0 * ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
        let end = red.map(ang).unwrap_or(380.0);
        arcp(s, cx, cy, r, 160.0, end, 2.0, wh);
        if red.is_some() {
            arcp(s, cx, cy, r, end, 380.0, 3.2, col::RED);
        }
        let hot = red.is_some_and(|rv| v >= rv);
        let (nx, ny) = apt(cx, cy, r - 3.0, ang(v));
        s.line(cx, cy, nx, ny, 2.4, if hot { col::RED } else { g });
        t(s, cx, cy - 40.0, label, 10.0, wh, 0);
        t(s, cx, cy + 24.0, txt, 13.0, if hot { col::RED } else { g }, 0);
        t(s, cx, cy + 37.0, unit, 8.0, col::CYAN, 0);
    };
    dial(62.0, y0 + 82.0, p.dp, -1.0, 10.0, Some(8.9), "ΔP", "PSI", f1(p.dp));
    dial(180.0, y0 + 82.0, p.cab_vs, -2000.0, 2000.0, None, "V/S", "FT/MIN", f0((p.cab_vs / 50.0).round() * 50.0));
    dial(298.0, y0 + 82.0, p.cab_alt, 0.0, 12000.0, Some(9550.0), "CAB ALT", "FT", f0((p.cab_alt / 50.0).round() * 50.0));
    // zawór wylotowy: łuk od zamkniętego do otwartego
    let (ox, oy) = (110.0, y0 + 196.0);
    arcp(s, ox, oy, 28.0, 180.0, 270.0, 1.6, wh);
    let a = 180.0 + 90.0 * p.outflow.clamp(0.0, 1.0);
    let (nx, ny) = apt(ox, oy, 28.0, a);
    s.line(ox, oy, nx, ny, 2.4, g);
    t(s, ox - 30.0, oy + 12.0, "CLOSED", 7.5, wh, -1);
    t(s, ox + 4.0, oy - 34.0, "OPEN", 7.5, wh, -1);
    t(s, ox + 10.0, oy + 12.0, "OUTFLOW", 9.0, wh, -1);
    t(s, ox + 10.0, oy - 6.0, format!("{}%", f0(p.outflow * 100.0)), 11.0, g, -1);
    // zawory bezpieczeństwa i pakiety
    t(s, 230.0, y0 + 176.0, "SAFETY", 10.0, wh, -1);
    t(s, 346.0, y0 + 176.0, if p.safety_open { "OPEN" } else { "CLOSED" }, 10.0, if p.safety_open { col::AMBER } else { g }, 1);
    for (i, x) in [230.0f32, 300.0].into_iter().enumerate() {
        t(s, x, y0 + 214.0, format!("PACK {}", i + 1), 10.0, if p.packs[i] { wh } else { col::AMBER }, -1);
        t(s, x, y0 + 230.0, if p.packs[i] { "ON" } else { "OFF" }, 10.0, if p.packs[i] { g } else { col::AMBER }, -1);
    }
}
