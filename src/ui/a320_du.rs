//! Ekrany kokpitu A320 malowane od zera: PFD (sztuczny horyzont, taśmy prędkości, wysokości i kursu,
//! tryby autopilota), ND (róża kursów w trybie ARC, trasa), E/WD (obroty N1, temperatura spalin, klapy, memo)
//! i SD (strona podwozia). Obraz idzie do atlasu, a atlas na szkła ekranów w scenie 3D.

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use crate::app::App;
use crate::model::a320::{node, PlaneState};
use crate::model::a320_cockpit::du_corners;
use crate::render::screens::{Quad, ATLAS};

const S: f32 = 768.0;
const BG: Color32 = Color32::from_rgb(4, 6, 8);
const GREEN: Color32 = Color32::from_rgb(60, 232, 96);
const CYAN: Color32 = Color32::from_rgb(40, 220, 235);
const MAGENTA: Color32 = Color32::from_rgb(232, 90, 232);
const AMBER: Color32 = Color32::from_rgb(255, 168, 30);
const YELLOW: Color32 = Color32::from_rgb(255, 232, 40);
const WHITE: Color32 = Color32::from_rgb(236, 240, 244);
const GREY: Color32 = Color32::from_rgb(92, 96, 102);
const SKY: Color32 = Color32::from_rgb(40, 120, 205);
const EARTH: Color32 = Color32::from_rgb(128, 82, 40);

#[derive(Clone, Copy, PartialEq)]
pub enum Fmt {
    Pfd,
    Nd,
    Ewd,
    Sd,
}

impl Fmt {
    /// Prostokąt formatu w atlasie (piksele).
    pub fn rect(self) -> Rect {
        let (c, r) = match self {
            Fmt::Pfd => (0, 0),
            Fmt::Nd => (1, 0),
            Fmt::Ewd => (2, 0),
            Fmt::Sd => (0, 1),
        };
        Rect::from_min_size(pos2(c as f32 * S, r as f32 * S), vec2(S, S))
    }
}

/// Format na każdym z sześciu ekranów (kolejność jak `DUS` w modelu kokpitu).
pub const LAYOUT: [Fmt; 6] = [Fmt::Pfd, Fmt::Nd, Fmt::Ewd, Fmt::Sd, Fmt::Nd, Fmt::Pfd];

/// Wartości pokazywane na ekranach, wyliczone z położenia samolotu.
struct Data {
    ias: f32,
    alt: f32,
    vs: f32,
    hdg: f32,
    pitch: f32,
    bank: f32,
    n1: [f32; 2],
    n2: f32,
    egt: f32,
    ff: f32,
    flaps: f32,
    gear: f32,
    air: bool,
    run: bool,
    rev: f32,
    time: f32,
}

fn data(st: &PlaneState, time: f32) -> Data {
    let air = st.air > 0.5;
    let thr = st.thrust.clamp(0.0, 1.0);
    let n1 = st.n1() * 100.0;
    let n2 = st.n2() * 100.0;
    Data {
        ias: if air { 180.0 + 90.0 * thr - 40.0 * st.flaps } else { 0.0 },
        alt: if air { 5000.0 } else { 0.0 },
        vs: if air { st.att_pitch.to_degrees() * 250.0 } else { 0.0 },
        hdg: (270.0 + st.att_yaw.to_degrees()).rem_euclid(360.0),
        pitch: st.att_pitch.to_degrees() + if air { 2.5 } else { 0.0 },
        bank: st.bank.to_degrees(),
        n1: [n1, n1],
        n2,
        egt: if st.run > 0.05 { 350.0 + 500.0 * thr * st.run + 150.0 * (1.0 - st.run).min(0.6) } else { 20.0 },
        ff: if st.run > 0.05 { (300.0 + 2600.0 * thr) * st.run } else { 0.0 },
        flaps: st.flaps,
        gear: st.gear_up,
        air,
        run: st.run > 0.5,
        rev: st.reverser,
        time,
    }
}

fn mono(px: f32) -> FontId {
    FontId::monospace(px)
}

fn text(p: &Painter, at: Pos2, align: Align2, s: &str, px: f32, c: Color32) {
    p.text(at, align, s, mono(px), c);
}

fn line(p: &Painter, a: Pos2, b: Pos2, w: f32, c: Color32) {
    p.line_segment([a, b], Stroke::new(w, c));
}

/* ------------------------------------------------------------------ PFD */

fn pfd(p: &Painter, r: Rect, d: &Data) {
    let o = r.min;
    let at = |x: f32, y: f32| o + vec2(x, y);
    // sztuczny horyzont: niebo i ziemia obrócone o przechylenie, przesunięte o pochylenie (8 px na stopień)
    let c = at(340.0, 370.0);
    let ppd = 8.0;
    let ar = Rect::from_center_size(c, vec2(300.0, 320.0));
    let ap = p.with_clip_rect(ar);
    let (sb, cb) = (-d.bank.to_radians()).sin_cos();
    let rot = |x: f32, y: f32| c + vec2(x * cb - y * sb, x * sb + y * cb);
    let off = d.pitch * ppd;
    let big = 600.0;
    ap.add(Shape::convex_polygon(vec![rot(-big, -big + off), rot(big, -big + off), rot(big, off), rot(-big, off)], SKY, Stroke::NONE));
    ap.add(Shape::convex_polygon(vec![rot(-big, off), rot(big, off), rot(big, big + off), rot(-big, big + off)], EARTH, Stroke::NONE));
    line(&ap, rot(-big, off), rot(big, off), 2.5, WHITE);
    for k in -8..=8i32 {
        if k == 0 {
            continue;
        }
        let deg = k as f32 * 2.5;
        let y = off - deg * ppd;
        let w = if k % 4 == 0 { 70.0 } else if k % 2 == 0 { 40.0 } else { 18.0 };
        line(&ap, rot(-w, y), rot(w, y), 2.0, WHITE);
        if k % 4 == 0 {
            let s = format!("{}", deg.abs() as i32);
            text(&ap, rot(-w - 22.0, y), Align2::CENTER_CENTER, &s, 20.0, WHITE);
            text(&ap, rot(w + 22.0, y), Align2::CENTER_CENTER, &s, 20.0, WHITE);
        }
    }
    // skala przechylenia i wskaźnik
    for a in [-45.0f32, -30.0, -20.0, -10.0, 0.0, 10.0, 20.0, 30.0, 45.0] {
        let t = (a - 90.0).to_radians();
        let (r0, r1) = (145.0, if a.abs() == 30.0 || a == 0.0 { 165.0 } else { 155.0 });
        line(p, c + vec2(t.cos(), t.sin()) * r0, c + vec2(t.cos(), t.sin()) * r1, 2.5, WHITE);
    }
    let t = (-d.bank - 90.0).to_radians();
    let tip = c + vec2(t.cos(), t.sin()) * 143.0;
    let n = vec2(-t.sin(), t.cos());
    p.add(Shape::convex_polygon(vec![tip, tip - vec2(t.cos(), t.sin()) * 18.0 + n * 10.0, tip - vec2(t.cos(), t.sin()) * 18.0 - n * 10.0], YELLOW, Stroke::NONE));
    // symbol samolotu
    for s in [-1.0f32, 1.0] {
        let pts = vec![c + vec2(s * 110.0, -4.0), c + vec2(s * 45.0, -4.0), c + vec2(s * 45.0, 18.0), c + vec2(s * 37.0, 18.0), c + vec2(s * 37.0, 4.0), c + vec2(s * 110.0, 4.0)];
        p.add(Shape::closed_line(pts, Stroke::new(3.0_f32, YELLOW)));
    }
    p.rect_filled(Rect::from_center_size(c, vec2(10.0, 10.0)), 0.0, BG);
    p.rect_stroke(Rect::from_center_size(c, vec2(10.0, 10.0)), 0.0, Stroke::new(2.5_f32, YELLOW), egui::StrokeKind::Middle);

    // taśma prędkości
    let sr = Rect::from_min_max(at(40.0, 210.0), at(140.0, 530.0));
    p.rect_filled(sr, 0.0, GREY);
    let sp = p.with_clip_rect(sr);
    let kpx = 4.0;
    let base = d.ias.max(30.0);
    let mut v = ((base - 45.0) / 10.0).floor() * 10.0;
    while v < base + 45.0 {
        if v >= 30.0 {
            let y = c.y - (v - base) * kpx;
            line(&sp, pos2(sr.right() - 14.0, y), pos2(sr.right(), y), 2.0, WHITE);
            if (v as i32) % 20 == 0 {
                text(&sp, pos2(sr.right() - 20.0, y), Align2::RIGHT_CENTER, &format!("{:03}", v as i32), 24.0, WHITE);
            }
        }
        v += 10.0;
    }
    line(p, pos2(sr.left() - 6.0, c.y), pos2(sr.right() + 14.0, c.y), 3.0, YELLOW);
    // taśma wysokości i prędkość pionowa
    let hr = Rect::from_min_max(at(520.0, 210.0), at(610.0, 530.0));
    p.rect_filled(hr, 0.0, GREY);
    let hp = p.with_clip_rect(hr);
    let fpx = 0.4;
    let mut h = ((d.alt - 500.0) / 100.0).floor() * 100.0;
    while h < d.alt + 500.0 {
        let y = c.y - (h - d.alt) * fpx;
        line(&hp, pos2(hr.left(), y), pos2(hr.left() + 12.0, y), 2.0, WHITE);
        if (h as i32) % 500 == 0 {
            text(&hp, pos2(hr.left() + 18.0, y), Align2::LEFT_CENTER, &format!("{:03}", (h / 100.0) as i32), 22.0, WHITE);
        }
        h += 100.0;
    }
    let box_r = Rect::from_center_size(pos2(hr.center().x + 6.0, c.y), vec2(100.0, 40.0));
    p.rect_filled(box_r, 0.0, BG);
    p.rect_stroke(box_r, 0.0, Stroke::new(2.0_f32, YELLOW), egui::StrokeKind::Middle);
    text(p, box_r.center(), Align2::CENTER_CENTER, &format!("{:05}", d.alt.round() as i32), 26.0, GREEN);
    let vr = Rect::from_min_max(at(630.0, 240.0), at(680.0, 500.0));
    p.rect_filled(vr, 0.0, Color32::from_rgb(40, 44, 48));
    let vy = c.y - (d.vs / 2000.0).clamp(-1.0, 1.0) * 120.0;
    line(p, pos2(vr.right(), c.y), pos2(vr.left() + 6.0, vy), 3.0, GREEN);
    // taśma kursu
    let kr = Rect::from_min_max(at(200.0, 600.0), at(480.0, 650.0));
    p.rect_filled(kr, 0.0, GREY);
    let kp = p.with_clip_rect(kr);
    let dpx = 7.0;
    let mut k = ((d.hdg - 25.0) / 5.0).floor() * 5.0;
    while k < d.hdg + 25.0 {
        let x = c.x - 0.0 + (k - d.hdg) * dpx;
        let x = x + (kr.center().x - c.x);
        line(&kp, pos2(x, kr.top()), pos2(x, kr.top() + if (k as i32) % 10 == 0 { 14.0 } else { 8.0 }), 2.0, WHITE);
        if (k as i32) % 10 == 0 {
            text(&kp, pos2(x, kr.top() + 30.0), Align2::CENTER_CENTER, &format!("{}", (k.rem_euclid(360.0) / 10.0) as i32), 22.0, WHITE);
        }
        k += 5.0;
    }
    line(p, pos2(kr.center().x, kr.top() - 10.0), pos2(kr.center().x, kr.top() + 16.0), 3.0, YELLOW);
    // tryby (FMA) – pięć kolumn u góry
    p.rect_filled(Rect::from_min_max(at(20.0, 20.0), at(748.0, 150.0)), 0.0, BG);
    for x in [170.0f32, 320.0, 470.0, 600.0] {
        line(p, at(x, 25.0), at(x, 140.0), 2.0, GREY);
    }
    let (thr, vert, lat) = if d.air { ("SPEED", "ALT", "NAV") } else if d.run && d.n1[0] > 70.0 { ("MAN", "SRS", "RWY") } else { ("", "", "") };
    text(p, at(95.0, 50.0), Align2::CENTER_CENTER, thr, 26.0, GREEN);
    if !d.air && d.run && d.n1[0] > 70.0 {
        text(p, at(95.0, 82.0), Align2::CENTER_CENTER, "TOGA", 26.0, WHITE);
    }
    text(p, at(245.0, 50.0), Align2::CENTER_CENTER, vert, 26.0, GREEN);
    text(p, at(395.0, 50.0), Align2::CENTER_CENTER, lat, 26.0, GREEN);
    text(p, at(535.0, 50.0), Align2::CENTER_CENTER, if d.air { "" } else { "CAT 3" }, 22.0, WHITE);
    text(p, at(675.0, 50.0), Align2::CENTER_CENTER, if d.air { "AP1" } else { "" }, 24.0, WHITE);
    text(p, at(675.0, 82.0), Align2::CENTER_CENTER, "1 FD 2", 24.0, WHITE);
    text(p, at(675.0, 114.0), Align2::CENTER_CENTER, "A/THR", 24.0, if d.air { WHITE } else { CYAN });
}

/* ------------------------------------------------------------------ ND */

fn nd(p: &Painter, r: Rect, d: &Data) {
    let o = r.min;
    let c = o + vec2(384.0, 600.0);
    let rad = 470.0;
    // łuk róży kursów (ARC): ±50° od kursu
    let pts: Vec<Pos2> = (0..=60).map(|i| {
        let a = (-50.0 + i as f32 * 100.0 / 60.0 - 90.0).to_radians();
        c + vec2(a.cos(), a.sin()) * rad
    }).collect();
    p.add(Shape::line(pts, Stroke::new(2.5_f32, WHITE)));
    let mut k = ((d.hdg - 50.0) / 5.0).ceil() * 5.0;
    while k <= d.hdg + 50.0 {
        let a = (k - d.hdg - 90.0).to_radians();
        let dir = vec2(a.cos(), a.sin());
        let l = if (k as i32) % 10 == 0 { 22.0 } else { 12.0 };
        line(p, c + dir * rad, c + dir * (rad - l), 2.5, WHITE);
        if (k as i32) % 30 == 0 {
            text(p, c + dir * (rad - 44.0), Align2::CENTER_CENTER, &format!("{}", (k.rem_euclid(360.0) / 10.0) as i32), 26.0, WHITE);
        }
        k += 5.0;
    }
    // pierścień połowy zasięgu
    let half: Vec<Pos2> = (0..=40).map(|i| {
        let a = (-50.0 + i as f32 * 2.5 - 90.0).to_radians();
        c + vec2(a.cos(), a.sin()) * rad * 0.5
    }).collect();
    p.add(Shape::dashed_line(&half, Stroke::new(2.0_f32, WHITE), 8.0, 8.0));
    // wskaźnik kursu (żółta kreska u góry) i symbol samolotu
    line(p, c + vec2(0.0, -rad - 18.0), c + vec2(0.0, -rad + 6.0), 4.0, YELLOW);
    line(p, c + vec2(-34.0, 0.0), c + vec2(34.0, 0.0), 4.0, YELLOW);
    line(p, c + vec2(0.0, -24.0), c + vec2(0.0, 30.0), 4.0, YELLOW);
    line(p, c + vec2(-12.0, 24.0), c + vec2(12.0, 24.0), 4.0, YELLOW);
    // trasa: zielona linia przez punkty (punkty drogi w kierunku 280°, 310°)
    let wp = [(280.0f32, 0.35f32, "LOMRA"), (300.0, 0.75, "OKECI"), (330.0, 1.1, "SOXER")];
    let mut prev = c;
    for (b, dist, name) in wp {
        let a = (b - d.hdg - 90.0).to_radians();
        let q = c + vec2(a.cos(), a.sin()) * rad * dist;
        line(p, prev, q, 3.0, GREEN);
        let dm = 10.0;
        p.add(Shape::closed_line(vec![q + vec2(0.0, -dm), q + vec2(dm, 0.0), q + vec2(0.0, dm), q + vec2(-dm, 0.0)], Stroke::new(2.5_f32, WHITE)));
        text(p, q + vec2(16.0, -16.0), Align2::LEFT_BOTTOM, name, 22.0, WHITE);
        prev = q;
    }
    // nagłówek: GS, TAS, wiatr; po prawej następny punkt
    text(p, o + vec2(20.0, 30.0), Align2::LEFT_CENTER, &format!("GS{:4}  TAS{:4}", (d.ias * 1.05) as i32, (d.ias * 1.08) as i32), 24.0, WHITE);
    text(p, o + vec2(20.0, 60.0), Align2::LEFT_CENTER, "250/15", 22.0, CYAN);
    text(p, o + vec2(748.0, 30.0), Align2::RIGHT_CENTER, "LOMRA", 24.0, WHITE);
    text(p, o + vec2(748.0, 60.0), Align2::RIGHT_CENTER, "12.4 NM", 22.0, GREEN);
    text(p, o + vec2(20.0, 740.0), Align2::LEFT_CENTER, "ARC  40", 22.0, CYAN);
    let hb = Rect::from_center_size(c + vec2(0.0, -rad - 42.0), vec2(80.0, 34.0));
    p.rect_stroke(hb, 0.0, Stroke::new(2.0_f32, WHITE), egui::StrokeKind::Middle);
    text(p, hb.center(), Align2::CENTER_CENTER, &format!("{:03}", d.hdg.round() as i32 % 360), 26.0, WHITE);
}

/* ------------------------------------------------------------------ E/WD */

/// Zegar z łukiem 210°, wskazówką i cyfrą (N1 albo EGT).
fn dial(p: &Painter, c: Pos2, rad: f32, frac: f32, label: &str, value: &str, warn: f32) {
    let a0 = 200.0f32;
    let span = 210.0f32;
    let arc = |f0: f32, f1: f32, col: Color32, w: f32| {
        let pts: Vec<Pos2> = (0..=30).map(|i| {
            let a = (a0 - (f0 + (f1 - f0) * i as f32 / 30.0) * span).to_radians();
            c + vec2(a.cos(), -a.sin()) * rad
        }).collect();
        p.add(Shape::line(pts, Stroke::new(w, col)));
    };
    arc(0.0, warn, WHITE, 3.0);
    arc(warn, 1.0, Color32::from_rgb(220, 40, 40), 4.0);
    let a = (a0 - frac.clamp(0.0, 1.0) * span).to_radians();
    line(p, c, c + vec2(a.cos(), -a.sin()) * (rad + 8.0), 4.0, GREEN);
    let vr = Rect::from_min_size(c + vec2(4.0, 6.0), vec2(rad * 1.0, 38.0));
    p.rect_stroke(vr, 0.0, Stroke::new(1.5_f32, GREY), egui::StrokeKind::Middle);
    text(p, vr.right_center() - vec2(6.0, 0.0), Align2::RIGHT_CENTER, value, 30.0, GREEN);
    let _ = label;
}

fn ewd(p: &Painter, r: Rect, d: &Data) {
    let o = r.min;
    for (i, x) in [180.0f32, 470.0].into_iter().enumerate() {
        let n1 = d.n1[i];
        dial(p, o + vec2(x, 150.0), 95.0, n1 / 110.0, "N1", &format!("{:.1}", n1), 0.93);
        dial(p, o + vec2(x, 380.0), 70.0, (d.egt / 1100.0).clamp(0.0, 1.0), "EGT", &format!("{}", d.egt as i32), 0.86);
        if d.rev > 0.05 {
            text(p, o + vec2(x, 110.0), Align2::CENTER_CENTER, "REV", 26.0, if d.rev > 0.9 { GREEN } else { AMBER });
        }
    }
    text(p, o + vec2(325.0, 150.0), Align2::CENTER_CENTER, "N1", 26.0, WHITE);
    text(p, o + vec2(325.0, 180.0), Align2::CENTER_CENTER, "%", 22.0, CYAN);
    text(p, o + vec2(325.0, 380.0), Align2::CENTER_CENTER, "EGT", 26.0, WHITE);
    text(p, o + vec2(325.0, 410.0), Align2::CENTER_CENTER, "°C", 22.0, CYAN);
    for (k, (lab, v)) in [("N2", format!("{:.1}", d.n2)), ("FF", format!("{}", (d.ff / 10.0).round() as i32 * 10))].into_iter().enumerate() {
        let y = 490.0 + k as f32 * 40.0;
        text(p, o + vec2(325.0, y), Align2::CENTER_CENTER, lab, 24.0, WHITE);
        text(p, o + vec2(230.0, y), Align2::RIGHT_CENTER, &v, 28.0, GREEN);
        text(p, o + vec2(520.0, y), Align2::RIGHT_CENTER, &v, 28.0, GREEN);
    }
    // klapy: pozycje 0, 1, 2, 3, FULL – zielony wskaźnik na skali
    text(p, o + vec2(650.0, 70.0), Align2::CENTER_CENTER, "FLAP", 22.0, WHITE);
    let fp = ["0", "1", "1+F", "2", "3", "FULL"];
    let i = (d.flaps * 5.0).round().clamp(0.0, 5.0) as usize;
    let fs = o + vec2(600.0, 110.0);
    for k in 0..5 {
        let q = fs + vec2(k as f32 * 22.0, k as f32 * 9.0);
        p.circle_filled(q, 3.5, WHITE);
    }
    let q = fs + vec2(d.flaps * 88.0, d.flaps * 36.0);
    p.circle_filled(q, 7.0, GREEN);
    text(p, o + vec2(650.0, 180.0), Align2::CENTER_CENTER, fp[i], 26.0, GREEN);
    // memo
    line(p, o + vec2(20.0, 600.0), o + vec2(748.0, 600.0), 2.0, WHITE);
    let memo: Vec<(&str, Color32)> = if !d.run {
        vec![("SEAT BELTS", GREEN), ("NO SMOKING", GREEN), ("APU AVAIL", GREEN)]
    } else if !d.air {
        vec![("T.O. MEMO", WHITE), ("AUTO BRK MAX", GREEN), ("SIGNS ON", GREEN), ("SPLRS ARM", GREEN), ("FLAPS T.O", GREEN)]
    } else {
        vec![("SEAT BELTS", GREEN), ("NO SMOKING", GREEN)]
    };
    for (k, (s, c)) in memo.iter().enumerate() {
        text(p, o + vec2(40.0, 630.0 + k as f32 * 30.0), Align2::LEFT_CENTER, s, 24.0, *c);
    }
    text(p, o + vec2(560.0, 630.0), Align2::LEFT_CENTER, "FOB: 9800 KG", 22.0, WHITE);
    let _ = d.time;
}

/* ------------------------------------------------------------------ SD (WHEEL) */

fn sd(p: &Painter, r: Rect, d: &Data) {
    let o = r.min;
    text(p, o + vec2(384.0, 40.0), Align2::CENTER_CENTER, "WHEEL", 30.0, WHITE);
    line(p, o + vec2(330.0, 60.0), o + vec2(438.0, 60.0), 2.0, WHITE);
    // trzy golenie: zielone trójkąty – wypuszczone i zablokowane; czerwone – w ruchu; brak – schowane
    let col = if d.gear < 0.02 { Some(GREEN) } else if d.gear < 0.98 { Some(Color32::from_rgb(230, 40, 40)) } else { None };
    for (x, y) in [(384.0f32, 150.0f32), (190.0, 330.0), (578.0, 330.0)] {
        let c = o + vec2(x, y);
        p.rect_stroke(Rect::from_center_size(c, vec2(90.0, 60.0)), 4.0, Stroke::new(2.0_f32, GREY), egui::StrokeKind::Middle);
        if let Some(cl) = col {
            for s in [-1.0f32, 1.0] {
                let t = c + vec2(s * 20.0, 0.0);
                p.add(Shape::convex_polygon(vec![t + vec2(-14.0, -14.0), t + vec2(14.0, -14.0), t + vec2(0.0, 14.0)], cl, Stroke::NONE));
            }
        }
    }
    // drzwi wnęki (UP LOCK) i hamulce z temperaturą
    text(p, o + vec2(384.0, 230.0), Align2::CENTER_CENTER, if d.gear > 0.02 && d.gear < 0.98 { "UPLOCK" } else { "" }, 22.0, AMBER);
    for (k, x) in [110.0f32, 270.0, 498.0, 658.0].into_iter().enumerate() {
        let c = o + vec2(x, 470.0);
        p.rect_stroke(Rect::from_center_size(c, vec2(110.0, 90.0)), 6.0, Stroke::new(2.0_f32, WHITE), egui::StrokeKind::Middle);
        text(p, c + vec2(0.0, -18.0), Align2::CENTER_CENTER, &format!("{}", 60 + k as i32 * 5), 26.0, GREEN);
        text(p, c + vec2(0.0, 18.0), Align2::CENTER_CENTER, &format!("{}", k + 1), 22.0, WHITE);
    }
    text(p, o + vec2(384.0, 470.0), Align2::CENTER_CENTER, "°C", 22.0, CYAN);
    text(p, o + vec2(384.0, 560.0), Align2::CENTER_CENTER, "AUTO BRK", 24.0, GREEN);
    // dolny pasek: temperatura, czas, masa
    line(p, o + vec2(20.0, 640.0), o + vec2(748.0, 640.0), 2.0, WHITE);
    let secs = d.time as i32;
    text(p, o + vec2(40.0, 690.0), Align2::LEFT_CENTER, "TAT +15 °C", 24.0, GREEN);
    text(p, o + vec2(384.0, 690.0), Align2::CENTER_CENTER, &format!("{:02} H {:02}", 12 + (secs / 3600) % 12, (secs / 60) % 60), 26.0, GREEN);
    text(p, o + vec2(728.0, 690.0), Align2::RIGHT_CENTER, "GW 64200 KG", 24.0, GREEN);
    let _ = MAGENTA;
}

fn draw(p: &Painter, f: Fmt, d: &Data) {
    let r = f.rect();
    p.rect_filled(r, 0.0, BG);
    let q = p.with_clip_rect(r);
    match f {
        Fmt::Pfd => pfd(&q, r, d),
        Fmt::Nd => nd(&q, r, d),
        Fmt::Ewd => ewd(&q, r, d),
        Fmt::Sd => sd(&q, r, d),
    }
}

/// Czy ekrany są dość blisko kamery, żeby je malować.
fn visible(app: &App) -> bool {
    let world = app.scene.nodes[node::WORLD as usize];
    let ck = world.transform_point3(du_corners(2)[0]);
    app.scene.cam.inside || app.scene.cam.eye().distance(ck) < 9.0
}

/// Obraz ekranów do atlasu (prymitywy egui) i czworokąty szkieł w scenie. None – ekrany daleko.
pub fn screens(app: &App, ctx: &egui::Context) -> Option<(Vec<egui::ClippedPrimitive>, Vec<Quad>)> {
    if !visible(app) {
        return None;
    }
    let st = app.live.plane;
    let d = data(&st, app.time as f32);
    let layer = egui::LayerId::new(egui::Order::Background, egui::Id::new("ekrany kokpitu A320"));
    let p = Painter::new(ctx.clone(), layer, Rect::from_min_size(Pos2::ZERO, vec2(ATLAS[0] as f32, ATLAS[1] as f32)));
    for f in [Fmt::Pfd, Fmt::Nd, Fmt::Ewd, Fmt::Sd] {
        draw(&p, f, &d);
    }
    let shapes: Vec<egui::epaint::ClippedShape> = ctx.graphics_mut(|g| {
        let l = g.entry(layer);
        let v = l.all_entries().cloned().collect();
        *l = Default::default();
        v
    });
    let prims = ctx.tessellate(shapes, 1.0);
    let world = app.scene.nodes[node::WORLD as usize];
    let quads = LAYOUT
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let r = f.rect();
            Quad { corners: du_corners(i).map(|c: Vec3| world.transform_point3(c)), uv: [r.min.x, r.min.y, r.max.x, r.max.y], bright: 1.0 }
        })
        .collect();
    Some((prims, quads))
}
