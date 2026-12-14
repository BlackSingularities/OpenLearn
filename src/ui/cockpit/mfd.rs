//! Pozostałe formaty ekranów A350 (jak w dawnej wersji): OIT z mapą lotniska, profil pionowy (VD), skrzynka
//! łączności z ATC, ograniczenia i MEMO, mapa trasy z pogodą (dolny ekran), plan lotu (F-PLN), strona
//! komputera (MFD) i przyrządy zapasowe (ISIS). Każdy format ma własny układ współrzędnych.

use eframe::egui::Color32;

use super::{col, Scr};
use crate::ck::CkState;

const F_BAR: Color32 = Color32::from_rgb(0x1d, 0x25, 0x30);
const OIT_BAR: Color32 = Color32::from_rgb(0x1c, 0x26, 0x33);
const BTN: Color32 = Color32::from_rgb(0x27, 0x30, 0x3b);
const BTN_ON: Color32 = Color32::from_rgb(0x3a, 0x4c, 0x66);
const BTN_TXT: Color32 = Color32::from_rgb(0xe6, 0xed, 0xf5);
const LABEL: Color32 = Color32::from_rgb(0xc3, 0xcc, 0xd6);

fn rgb(h: u32) -> Color32 {
    Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
}

/// Krzywa Béziera trzeciego stopnia (punkty bez pierwszego).
fn cubic(p0: (f32, f32), c1: (f32, f32), c2: (f32, f32), p3: (f32, f32), n: usize) -> Vec<(f32, f32)> {
    (1..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            let b = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            (b[0] * p0.0 + b[1] * c1.0 + b[2] * c2.0 + b[3] * p3.0, b[0] * p0.1 + b[1] * c1.1 + b[2] * c2.1 + b[3] * p3.1)
        })
        .collect()
}

/// Ścieżka z odcinków Béziera: punkt startowy i kolejne trójki (c1, c2, koniec).
fn path(start: (f32, f32), segs: &[[(f32, f32); 3]]) -> Vec<(f32, f32)> {
    let mut v = vec![start];
    for s in segs {
        let p0 = *v.last().unwrap();
        v.extend(cubic(p0, s[0], s[1], s[2], 12));
    }
    v
}

/// Pasek przycisków ACTIVE / POSITION / SEC (strony komputera).
fn fms_bar(s: &Scr) {
    s.rect(0.0, 0.0, 360.0, 30.0, F_BAR);
    for (i, k) in ["ACTIVE", "POSITION", "SEC"].iter().enumerate() {
        let x = 6.0 + i as f32 * 118.0;
        s.rrect(x, 5.0, 110.0, 20.0, 3.0, if i == 0 { BTN_ON } else { BTN }, None);
        s.tb(x + 55.0, 19.0, k, 11.0, BTN_TXT, 0);
    }
}

/// OIT: mapa lotniska (pasy, drogi kołowania, terminal) z bocznym paskiem aplikacji. 760 × 480.
pub fn oit(s: &Scr) {
    s.rect(0.0, 0.0, 760.0, 34.0, OIT_BAR);
    s.rrect(8.0, 6.0, 160.0, 22.0, 3.0, rgb(0x2f6f9f), None);
    s.tb(16.0, 22.0, "TERM CHART", 13.0, Color32::WHITE, -1);
    s.tb(186.0, 22.0, "AIRPORT INFO · 10-9", 12.0, rgb(0xc8d4e0), -1);
    s.rect(16.0, 46.0, 600.0, 400.0, rgb(0x0c1016));
    s.frame(16.0, 46.0, 600.0, 400.0, 1.0, rgb(0x5c6b7a));
    let m = s.clip(16.0, 46.0, 600.0, 400.0);
    // pasy startowe obrócone o −18° wokół (316, 246)
    let (sn, cs) = (-18.0f32).to_radians().sin_cos();
    let rot = |x: f32, y: f32| {
        let (dx, dy) = (x - 316.0, y - 246.0);
        (316.0 + dx * cs - dy * sn, 246.0 + dx * sn + dy * cs)
    };
    let quad = |x: f32, y: f32, w: f32, h: f32| [rot(x, y), rot(x + w, y), rot(x + w, y + h), rot(x, y + h)];
    m.fill(&quad(60.0, 180.0, 520.0, 22.0), rgb(0xd7dde3));
    m.fill(&quad(80.0, 290.0, 480.0, 18.0), rgb(0xd7dde3));
    for i in 0..12 {
        m.fill(&quad(90.0 + i as f32 * 40.0, 189.0, 20.0, 4.0), rgb(0x0c1016));
    }
    for (a, b) in [((120.0, 360.0), (520.0, 230.0)), ((200.0, 400.0), (240.0, 130.0)), ((420.0, 380.0), (470.0, 110.0)), ((100.0, 250.0), (560.0, 120.0))] {
        m.line(a.0, a.1, b.0, b.1, 4.0, rgb(0xe8d36a));
    }
    m.rect(400.0, 330.0, 180.0, 80.0, rgb(0x202833));
    m.frame(400.0, 330.0, 180.0, 80.0, 1.0, rgb(0x8a97a5));
    for i in 0..6 {
        let x = 410.0 + i as f32 * 28.0;
        m.line(x, 330.0, x, 352.0, 2.0, rgb(0x8a97a5));
    }
    m.tb(430.0, 396.0, "TERMINAL", 12.0, rgb(0xc8d4e0), -1);
    m.fill(&[(470.0, 348.0), (478.0, 366.0), (470.0, 362.0), (462.0, 366.0)], col::MAGENTA);
    for (i, k) in ["MENU", "ZOOM+", "ZOOM−", "NOTES", "PERF", "LOG"].iter().enumerate() {
        let y = 54.0 + i as f32 * 62.0;
        s.rrect(636.0, y, 110.0, 48.0, 4.0, OIT_BAR, Some(rgb(0x3a4a5c)));
        s.tb(691.0, y + 30.0, k, 13.0, rgb(0xdbe6f5), 0);
    }
    s.rect(0.0, 456.0, 760.0, 24.0, OIT_BAR);
    s.tb(16.0, 473.0, "OIS · FLT OPS · CHARTS · eLOGBOOK", 11.0, rgb(0x9fb3c8), -1);
}

/// VD – profil pionowy lotu pod ND: skala wysokości, ścieżka według prędkości pionowej, wysokość wybrana,
/// teren przy ziemi, punkt trasy i skala odległości. 520 × 230.
pub fn vd(s: &Scr, st: &CkState, target: &str) {
    let (w, h) = (520.0f32, 230.0f32);
    let (x0, x1, y0, y1) = (74.0f32, w - 14.0, 18.0f32, h - 34.0);
    let range = st.nd_range;
    let low = st.alt < 4000.0;
    let span = if low { 6000.0 } else { 12000.0 };
    let a0 = if low { 0.0 } else { (((st.alt - 8000.0) / 1000.0).round() * 1000.0).max(0.0) };
    let ay = |alt: f32| y1 - (alt - a0) / span * (y1 - y0);
    let dx = |nm: f32| x0 + nm / range * (x1 - x0);
    let gs = (if st.ground { st.ias } else { st.ias * 1.68 - 20.0 }).max(120.0);
    let sel = st.alt_sel;
    let white = col::WHITE;
    s.line(x0, y0, x0, y1, 2.0, white);
    for k in [0.0f32, 0.25, 0.5, 0.75, 1.0] {
        let alt = a0 + span * k;
        s.line(x0 - 8.0, ay(alt), x0, ay(alt), 2.0, white);
        let t = if alt >= 10000.0 { format!("FL{}", (alt / 100.0).round()) } else { format!("{}", alt.round()) };
        s.tb(x0 - 12.0, ay(alt) + 5.0, t, 14.0, white, 1);
    }
    if low {
        let pts: Vec<(f32, f32)> = (0..=26)
            .map(|i| {
                let d = range * i as f32 / 26.0;
                let fi = i as f32;
                let hh = 250.0 + 600.0 * (0.5 + 0.5 * (fi * 1.3 + 0.7).sin()) * (0.6 + 0.4 * (fi * 0.37).sin());
                (dx(d), ay(hh).min(y1))
            })
            .collect();
        s.fill_under(&pts, y1, rgb(0x6b3d17));
        s.poly(&pts, 1.5, rgb(0xa45b22), false);
    }
    if sel >= a0 && sel <= a0 + span {
        s.dashed(x0, ay(sel), x1, ay(sel), 2.0, col::CYAN, 10.0, 7.0);
    }
    let path: Vec<(f32, f32)> = (0..=20)
        .map(|i| {
            let d = range * i as f32 / 20.0;
            let mut alt = st.alt + st.vs * (d / gs * 60.0);
            if st.vs > 0.0 {
                alt = alt.min(st.alt.max(sel));
            }
            if st.vs < 0.0 {
                alt = alt.max(st.alt.min(sel)).max(0.0);
            }
            (dx(d), ay(alt))
        })
        .collect();
    s.poly(&path, 3.0, col::GREEN, false);
    let ya = ay(st.alt.clamp(a0, a0 + span));
    let (tx, ty) = (dx(range * 0.62), ya);
    let star = [(0.0, -9.0), (3.0, -3.0), (9.0, -3.0), (4.0, 1.0), (6.0, 8.0), (0.0, 4.0), (-6.0, 8.0), (-4.0, 1.0), (-9.0, -3.0), (-3.0, -3.0)].map(|(x, y): (f32, f32)| (tx + x, ty + y));
    s.poly(&star, 1.6, col::MAGENTA, true);
    s.tb(tx, ty - 14.0, target, 13.0, col::MAGENTA, 0);
    s.poly(&[(x0 + 2.0, ya), (x0 + 20.0, ya), (x0 + 14.0, ya - 7.0)], 3.5, col::YELLOW, false);
    s.line(x0 + 20.0, ya, x0 + 14.0, ya + 7.0, 3.5, col::YELLOW);
    s.line(x0, y1, x1, y1, 2.0, white);
    for k in [0.0f32, 0.25, 0.5, 0.75, 1.0] {
        s.line(dx(range * k), y1, dx(range * k), y1 + 7.0, 2.0, white);
        if k > 0.0 {
            s.tb(dx(range * k), y1 + 24.0, format!("{}", (range * k).round()), 14.0, col::CYAN, if k == 1.0 { 1 } else { 0 });
        }
    }
    s.tb(8.0, h - 10.0, "VD", 13.0, white, -1);
}

/// Skrzynka łączności z kontrolą ruchu (CPDLC) pod PFD. 520 × 230.
pub fn mailbox(s: &Scr, st: &CkState) {
    let w = 520.0f32;
    let h = 230.0f32;
    let msg = if st.ground {
        "CLEARED TO LFBO VIA ROUTE · SQUAWK 4421".to_string()
    } else if st.alt > 20000.0 {
        let verb = if st.alt_sel < st.alt - 500.0 { "DESCEND" } else { "CLIMB" };
        format!("{verb} TO AND MAINTAIN FL{}", (st.alt_sel / 100.0).round())
    } else {
        "CONTACT WARSZAWA 128.775".to_string()
    };
    s.rect(0.0, 0.0, w, 30.0, F_BAR);
    s.tb(12.0, 21.0, "ATC MAILBOX", 15.0, col::WHITE, -1);
    s.tb(w - 12.0, 21.0, "ATC: EPWW", 14.0, col::GREEN, 1);
    s.tb(14.0, 60.0, "1235Z FROM EPWW", 13.0, col::CYAN, -1);
    s.rrect(10.0, 68.0, w - 20.0, 62.0, 4.0, rgb(0x0d141c), Some(rgb(0x3a4a5c)));
    s.tb(20.0, 95.0, msg, 15.0, col::WHITE, -1);
    s.tb(20.0, 119.0, "OPEN", 13.0, col::GREEN, -1);
    for (i, k) in ["WILCO", "UNABLE", "STBY", "MSG LIST"].iter().enumerate() {
        let x = 12.0 + i as f32 * 126.0;
        s.rrect(x, 150.0, 116.0, 34.0, 4.0, BTN, Some(rgb(0x4a5a6c)));
        s.tb(x + 58.0, 172.0, k, 14.0, if i == 0 { col::GREEN } else { BTN_TXT }, 0);
    }
    s.tb(14.0, h - 14.0, "CPDLC · 2 MSG", 12.0, rgb(0x8796a6), -1);
}

/// Prawa połowa środkowego ekranu: ograniczenia (LIMITATIONS) i MEMO. 360 × 480.
pub fn memo(s: &Scr, st: &CkState) {
    s.tb(180.0, 34.0, "LIMITATIONS", 18.0, col::WHITE, 0);
    s.line(126.0, 38.0, 234.0, 38.0, 1.2, col::WHITE);
    s.line(20.0, 52.0, 340.0, 52.0, 2.0, col::WHITE);
    s.line(180.0, 52.0, 180.0, 150.0, 2.0, col::WHITE);
    s.tb(30.0, 80.0, "ALL PHASES", 14.0, col::AMBER, -1);
    s.tb(196.0, 80.0, "APPR & LDG", 14.0, col::AMBER, -1);
    s.line(20.0, 160.0, 340.0, 160.0, 2.0, col::WHITE);
    let lines: Vec<&str> = if st.memo.is_empty() {
        if st.ground { vec!["PARK BRK", "SEAT BELTS", "REMOTE C/B CTL ON"] } else { vec!["SEAT BELTS", "NO SMOKING", if st.alt > 20000.0 { "" } else { "LDG INHIBIT" }] }
    } else {
        st.memo.clone()
    };
    for (i, m) in lines.iter().filter(|m| !m.is_empty()).enumerate() {
        s.tb(190.0, 200.0 + i as f32 * 30.0, m, 16.0, col::GREEN, -1);
    }
}

/// Dolny ekran: mapa trasy z obrazem pogody (morze, ląd, opady, trasa, samolot). 760 × 480.
pub fn map(s: &Scr, st: &CkState) {
    s.rect(0.0, 0.0, 760.0, 480.0, rgb(0x1f9bd6));
    let land = path((0.0, 300.0), &[[(90.0, 270.0), (160.0, 330.0), (250.0, 300.0)], [(340.0, 270.0), (380.0, 330.0), (470.0, 320.0)], [(560.0, 310.0), (600.0, 260.0), (760.0, 280.0)]]);
    s.fill_under(&land, 480.0, rgb(0xb9d98f));
    let north = path((430.0, 0.0), &[[(470.0, 60.0), (520.0, 80.0), (560.0, 150.0)], [(600.0, 210.0), (660.0, 200.0), (760.0, 230.0)]]);
    s.fill_under(&north, 0.0, rgb(0xc9de9a));
    let island = path((60.0, 60.0), &[[(120.0, 40.0), (170.0, 90.0), (150.0, 140.0)], [(130.0, 180.0), (70.0, 170.0), (50.0, 130.0)]]);
    s.fill(&island, rgb(0xc9de9a));
    let blob = |start: (f32, f32), segs: &[[(f32, f32); 3]], c: Color32| s.fill(&path(start, segs), c);
    let yel = |a: f32| Color32::from_rgba_unmultiplied(0xf2, 0xd7, 0x3c, (a * 255.0) as u8);
    blob((180.0, 180.0), &[[(230.0, 150.0), (300.0, 170.0), (330.0, 210.0)], [(350.0, 245.0), (300.0, 270.0), (250.0, 255.0)], [(200.0, 240.0), (160.0, 215.0), (180.0, 180.0)]], yel(0.9));
    blob((240.0, 195.0), &[[(265.0, 185.0), (285.0, 200.0), (280.0, 220.0)], [(270.0, 235.0), (245.0, 230.0), (238.0, 215.0)]], rgb(0xe2231a));
    blob((480.0, 330.0), &[[(540.0, 300.0), (640.0, 310.0), (690.0, 350.0)], [(700.0, 380.0), (640.0, 400.0), (580.0, 390.0)], [(520.0, 380.0), (470.0, 360.0), (480.0, 330.0)]], yel(0.85));
    blob((380.0, 90.0), &[[(420.0, 70.0), (470.0, 80.0), (470.0, 110.0)], [(460.0, 140.0), (410.0, 140.0), (385.0, 120.0)]], yel(0.8));
    s.poly(&[(90.0, 420.0), (210.0, 330.0), (360.0, 250.0), (520.0, 170.0), (690.0, 90.0)], 4.0, col::GREEN, false);
    for (i, (x, y)) in [(210.0f32, 330.0f32), (360.0, 250.0), (520.0, 170.0)].iter().enumerate() {
        s.poly(&[(*x, y - 8.0), (x + 8.0, *y), (*x, y + 8.0), (x - 8.0, *y)], 2.0, Color32::WHITE, true);
        s.tb(x + 12.0, y - 8.0, ["ABUDO", "BAMSU", "LFBO"][i], 14.0, Color32::WHITE, -1);
    }
    // samolot (obrócony o 50° wokół (162, 360))
    let (sn, cs) = 50.0f32.to_radians().sin_cos();
    let rot = |x: f32, y: f32| {
        let (dx, dy) = (x - 162.0, y - 360.0);
        (162.0 + dx * cs - dy * sn, 360.0 + dx * sn + dy * cs)
    };
    s.fill(&[rot(150.0, 372.0), rot(162.0, 348.0), rot(162.0, 366.0)], col::YELLOW);
    s.fill(&[rot(162.0, 348.0), rot(174.0, 372.0), rot(162.0, 366.0)], col::YELLOW);
    let bar = Color32::from_rgba_unmultiplied(0x1d, 0x25, 0x30, 235);
    s.rect(0.0, 0.0, 760.0, 30.0, bar);
    s.tb(12.0, 21.0, "MAP · WXR", 14.0, col::WHITE, -1);
    let a = if st.alt > 18000.0 { format!("FL{}", (st.alt / 100.0).round()) } else { format!("{} FT", st.alt.round()) };
    s.tb(748.0, 21.0, a, 13.0, col::GREEN, 1);
    s.rect(0.0, 456.0, 760.0, 24.0, bar);
    s.tb(12.0, 473.0, "RANGE 640 NM · WXR ON · TERR OFF", 12.0, rgb(0xc8d4e0), -1);
}

/// Lewa połowa lewego OIT: plan lotu (F-PLN). 360 × 480.
pub fn fpln(s: &Scr) {
    fms_bar(s);
    s.tb(14.0, 56.0, "F-PLN", 14.0, col::WHITE, -1);
    s.tb(150.0, 56.0, "UTC", 11.0, LABEL, -1);
    s.tb(260.0, 56.0, "ALT", 11.0, LABEL, -1);
    let rows = [("EPWA", "1235", "---"), ("ABUDO", "1251", "FL250"), ("BAMSU", "1318", "FL370"), ("(T/D)", "1442", "FL370"), ("LFBO", "1512", "  499")];
    for (i, (wp, t, a)) in rows.iter().enumerate() {
        let y = 92.0 + i as f32 * 46.0;
        s.tb(14.0, y, wp, 16.0, if i == 1 { col::WHITE } else { col::GREEN }, -1);
        s.tb(150.0, y, t, 15.0, col::GREEN, -1);
        s.tb(260.0, y, a, 15.0, col::MAGENTA, -1);
        s.line(14.0, y + 10.0, 346.0, y + 10.0, 1.0, rgb(0x2a3440));
    }
    s.tb(14.0, 360.0, "----- END OF F-PLN -----", 13.0, col::WHITE, -1);
    s.tb(14.0, 388.0, "----- NO ALTN F-PLN -----", 13.0, col::WHITE, -1);
}

/// MFD – strona komputera zarządzania lotem (INIT): pola do wpisania (niebieskie) i wartości (zielone). 360 × 480.
pub fn mfd(s: &Scr, st: &CkState) {
    fms_bar(s);
    s.tb(14.0, 56.0, "INIT", 14.0, col::WHITE, -1);
    let rows = [("FROM", "EPWA", "TO  LFBO"), ("FLT NBR", "LOT351", ""), ("CRZ FL", if st.alt > 18000.0 { "FL370" } else { "FL350" }, "TROPO 36090"), ("CI", "45", ""), ("ZFW", "226.5", "ZFWCG 28.0"), ("BLOCK", "58.2", "")];
    let frame = Color32::from_rgba_unmultiplied(0x38, 0xd6, 0xee, 128);
    for (i, (l, v, r)) in rows.iter().enumerate() {
        let y = 92.0 + i as f32 * 54.0;
        s.tb(14.0, y, l, 11.0, LABEL, -1);
        s.rrect(14.0, y + 6.0, 150.0, 24.0, 3.0, rgb(0x0f1720), Some(frame));
        s.tb(22.0, y + 24.0, v, 15.0, col::CYAN, -1);
        if !r.is_empty() {
            s.tb(186.0, y + 24.0, r, 13.0, col::GREEN, -1);
        }
    }
    s.rrect(250.0, 430.0, 98.0, 34.0, 4.0, BTN, None);
    s.tb(299.0, 452.0, "RETURN", 12.0, BTN_TXT, 0);
}

/// ISIS – zapasowy horyzont z prędkością i wysokością. 200 × 200.
pub fn isis(s: &Scr, st: &CkState) {
    let c = s.clip(40.0, 20.0, 120.0, 160.0);
    let (sb, cb) = (-st.bank.to_radians()).sin_cos();
    let tf = |x: f32, y: f32| {
        let (dx, dy) = (x - 100.0, y - 100.0 + st.pitch * 3.0);
        (100.0 + dx * cb - dy * sb, 100.0 + dx * sb + dy * cb)
    };
    c.fill(&[tf(-200.0, -200.0), tf(400.0, -200.0), tf(400.0, 100.0), tf(-200.0, 100.0)], col::SKY);
    c.fill(&[tf(-200.0, 100.0), tf(400.0, 100.0), tf(400.0, 400.0), tf(-200.0, 400.0)], col::GROUND);
    let (a, b) = (tf(-200.0, 100.0), tf(400.0, 100.0));
    c.line(a.0, a.1, b.0, b.1, 2.0, Color32::WHITE);
    s.line(70.0, 100.0, 92.0, 100.0, 5.0, col::YELLOW);
    s.line(108.0, 100.0, 130.0, 100.0, 5.0, col::YELLOW);
    s.tb(20.0, 105.0, format!("{}", st.ias.round()), 15.0, Color32::WHITE, 0);
    s.tb(182.0, 105.0, format!("{}", (st.alt / 100.0).round()), 12.0, Color32::WHITE, 0);
}
