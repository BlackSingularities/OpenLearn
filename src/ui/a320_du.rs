//! Ekrany kokpitu A320 malowane od zera: PFD (sztuczny horyzont, taśmy prędkości, wysokości i kursu,
//! tryby autopilota), ND (róża kursów w trybie ARC, trasa), E/WD (obroty N1, temperatura spalin, klapy, memo)
//! i SD (strona podwozia). Obraz idzie do atlasu, a atlas na szkła ekranów w scenie 3D.

use std::sync::Arc;

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use crate::app::App;
use crate::ck::{self, Fcu, NdMode, Warn};
use crate::model::a320::{node, PlaneState};
use crate::model::a320_cockpit::{self as cp, du_corners};
use crate::render::screens::{Quad, ATLAS};

const S: f32 = 768.0;
const BG: Color32 = Color32::from_rgb(4, 6, 8);
const GREEN: Color32 = Color32::from_rgb(60, 232, 96);
const CYAN: Color32 = Color32::from_rgb(40, 220, 235);
const AMBER: Color32 = Color32::from_rgb(255, 168, 30);
const YELLOW: Color32 = Color32::from_rgb(255, 232, 40);
const WHITE: Color32 = Color32::from_rgb(236, 240, 244);
const RED: Color32 = Color32::from_rgb(255, 50, 40);
const MAGENTA: Color32 = Color32::from_rgb(255, 90, 235);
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
    n2: [f32; 2],
    egt: [f32; 2],
    ff: [f32; 2],
    flaps: f32,
    gear: f32,
    air: bool,
    run: bool,
    rev: f32,
    time: f32,
    /// APU pracuje (0–1) i strona dolnego ekranu ECAM.
    apu: f32,
    page: u32,
    /// Radar pogodowy: obraz na ND (0 – wyłączony, 1 – burze, 2 – obejście) i pochylenie anteny (°).
    wx: u32,
    tilt: f32,
    /// Zasięg ND (NM) i obraz radaru z modelu pogody (`wx`): siatka łuku ND, liczba pierścieni i promieni.
    range: f32,
    grid: Option<Arc<Vec<Option<[u8; 3]>>>>,
    /// Laboratorium uskoku wiatru: stan podejścia (PFD, symbol uskoku na ND).
    pws: Option<crate::wx::Approach>,
    turb: bool,
    /// Laboratoria elektryki: stan sieci na stronie ELEC.
    elec: Option<crate::el::State>,
    /// Laboratoria kokpitu: lot, tryby, mapa, silniki i ostrzeżenia z przebiegu.
    ck: Option<ck::State>,
}

/// Siatka obrazu radaru na ND: pierścienie i promienie łuku.
const GRID: (usize, usize) = (64, 90);

thread_local! {
    /// Ostatnio policzony obraz radaru (klucz: tryb, WX+T, pochylenie, położenie) – liczony raz, nie co klatkę.
    static WX_CACHE: std::cell::RefCell<Option<(i64, Arc<Vec<Option<[u8; 3]>>>)>> = const { std::cell::RefCell::new(None) };
}

/// Obraz radaru z modelu pogody: 3 – linia burz w przelocie (WX albo WX+T), 4 – podejście przez mikroburst.
fn model_grid(wx: u32, wxt: bool, tilt: f32, range: f32, pws: Option<&crate::wx::Approach>) -> Option<Arc<Vec<Option<[u8; 3]>>>> {
    use crate::wx::{self as w, Ac, Opts};
    let (cells, ac, o) = match (wx, pws) {
        (3, _) => (w::line_cells(), Ac { x: 0.0, y: 0.0, hdg: 0.0, alt: w::CRZ }, Opts { tilt, gcs: true, turb: wxt }),
        (4, Some(a)) => (w::pws_cells(), a.ac, Opts { tilt: 0.0, gcs: true, turb: true }),
        _ => return None,
    };
    let key = wx as i64 * 1_000_000_000 + wxt as i64 * 100_000_000 + ((tilt * 10.0).round() as i64 + 500) * 100_000 + (range as i64) * 1000 + (ac.y * 50.0).round() as i64;
    WX_CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if let Some((k, g)) = c.as_ref() {
            if *k == key {
                return Some(g.clone());
            }
        }
        let g = Arc::new(w::nd_grid(&cells, &o, &ac, range, GRID.0, GRID.1));
        *c = Some((key, g.clone()));
        Some(g)
    })
}

fn data(st: &PlaneState, time: f32, page: u32, wx: u32, tilt: f32) -> Data {
    let air = st.air > 0.5;
    let thr = st.thrust.clamp(0.0, 1.0);
    let n1 = st.n1() * 100.0;
    let n2 = st.n2() * 100.0;
    let egt = if st.run > 0.05 { 350.0 + 500.0 * thr * st.run + 150.0 * (1.0 - st.run).min(0.6) } else { 20.0 };
    let ff = if st.run > 0.05 { (300.0 + 2600.0 * thr) * st.run } else { 0.0 };
    Data {
        ias: if air { 180.0 + 90.0 * thr - 40.0 * st.flaps } else { 0.0 },
        alt: if air { 5000.0 } else { 0.0 },
        vs: if air { st.att_pitch.to_degrees() * 250.0 } else { 0.0 },
        hdg: (270.0 + st.att_yaw.to_degrees()).rem_euclid(360.0),
        pitch: st.att_pitch.to_degrees() + if air { 2.5 } else { 0.0 },
        bank: st.bank.to_degrees(),
        n1: [n1, n1],
        n2: [n2; 2],
        egt: [egt; 2],
        ff: [ff; 2],
        flaps: st.flaps,
        gear: st.gear_up,
        air,
        run: st.run > 0.5,
        rev: st.reverser,
        time,
        apu: st.apu,
        page,
        wx,
        tilt,
        range: 40.0,
        grid: None,
        pws: None,
        turb: false,
        elec: None,
        ck: None,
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
    // cele autopilota: trójkąt prędkości (różowy – wybiera komputer, niebieski – pilot), wysokość, znacznik kursu
    if let Some(k) = &d.ck {
        if d.air {
            let f = &k.fcu;
            let (v, col) = match f.spd {
                Some(v) if !f.spd_dot => (v, CYAN),
                _ => (280.0, MAGENTA),
            };
            let y = (c.y - (v - base) * kpx).clamp(sr.top(), sr.bottom());
            let x = sr.right() + 2.0;
            p.add(Shape::closed_line(vec![pos2(x, y), pos2(x + 20.0, y - 11.0), pos2(x + 20.0, y + 11.0)], Stroke::new(3.0_f32, col)));
            text(p, pos2(sr.center().x, sr.bottom() + 26.0), Align2::CENTER_CENTER, &format!(".{:02.0}", ck::tas(d.ias, d.alt) / 5.95), 26.0, GREEN);
            let near = (f.alt - d.alt).abs() < 380.0;
            if near {
                let y = c.y - (f.alt - d.alt) * fpx;
                p.add(Shape::line(vec![pos2(hr.left() - 4.0, y - 30.0), pos2(hr.left() - 4.0, y - 8.0), pos2(hr.left() + 8.0, y), pos2(hr.left() - 4.0, y + 8.0), pos2(hr.left() - 4.0, y + 30.0)], Stroke::new(3.0_f32, CYAN)));
            } else {
                let y = if f.alt > d.alt { hr.top() - 18.0 } else { hr.bottom() + 18.0 };
                text(p, pos2(hr.center().x, y), Align2::CENTER_CENTER, &format!("FL{:03}", (f.alt / 100.0) as i32), 26.0, CYAN);
            }
            if let (Some(h), false) = (f.hdg, f.hdg_dot) {
                let x = pos2(340.0 + o.x + ck::turn(d.hdg, h) * 7.0, o.y + 598.0);
                if (x.x - o.x - 340.0).abs() < 138.0 {
                    p.add(Shape::closed_line(vec![x, x + vec2(-11.0, -18.0), x + vec2(11.0, -18.0)], Stroke::new(3.0_f32, CYAN)));
                } else {
                    let right = x.x - o.x > 340.0;
                    text(p, at(if right { 484.0 } else { 196.0 }, 585.0), if right { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER }, &format!("{:03}", h as i32), 24.0, CYAN);
                }
            }
        }
    }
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
    if let Some(k) = &d.ck {
        fma(p, o, d, k);
        return;
    }
    // tryby (FMA) – pięć kolumn u góry
    p.rect_filled(Rect::from_min_max(at(20.0, 20.0), at(748.0, 150.0)), 0.0, BG);
    for x in [170.0f32, 320.0, 470.0, 600.0] {
        line(p, at(x, 25.0), at(x, 140.0), 2.0, GREY);
    }
    let (thr, vert, lat) = if let Some(a) = d.pws { if a.ga { ("MAN", "SRS", "GA TRK") } else { ("SPEED", "G/S", "LOC") } } else if d.air { ("SPEED", "ALT", "NAV") } else if d.run && d.n1[0] > 70.0 { ("MAN", "SRS", "RWY") } else { ("", "", "") };
    text(p, at(95.0, 50.0), Align2::CENTER_CENTER, thr, 26.0, GREEN);
    if (!d.air && d.run && d.n1[0] > 70.0) || d.pws.is_some_and(|a| a.ga) {
        text(p, at(95.0, 82.0), Align2::CENTER_CENTER, "TOGA", 26.0, WHITE);
    }
    // uskok wiatru: ostrzeżenie radaru (W/S AHEAD) albo alarm z czujników samolotu (WINDSHEAR) w polu horyzontu
    if let Some(a) = d.pws {
        let red = Color32::from_rgb(255, 50, 40);
        let (s, col) = if a.react { ("WINDSHEAR", red) } else if a.ws == 2 || a.ga { ("W/S AHEAD", red) } else if a.ws == 1 { ("W/S AHEAD", AMBER) } else { ("", WHITE) };
        if !s.is_empty() && (a.ws == 1 || (d.time * 2.5).fract() < 0.75) {
            p.rect_filled(Rect::from_center_size(at(340.0, 482.0), vec2(220.0, 44.0)), 0.0, BG);
            text(p, at(340.0, 482.0), Align2::CENTER_CENTER, s, 34.0, col);
        }
        // wysokość radiowa nad ziemią
        text(p, at(340.0, 560.0), Align2::CENTER_CENTER, &format!("{}", a.ac.alt.round() as i32), 28.0, GREEN);
    }
    text(p, at(245.0, 50.0), Align2::CENTER_CENTER, vert, 26.0, GREEN);
    text(p, at(395.0, 50.0), Align2::CENTER_CENTER, lat, 26.0, GREEN);
    text(p, at(535.0, 50.0), Align2::CENTER_CENTER, if d.air { "" } else { "CAT 3" }, 22.0, WHITE);
    text(p, at(675.0, 50.0), Align2::CENTER_CENTER, if d.air { "AP1" } else { "" }, 24.0, WHITE);
    text(p, at(675.0, 82.0), Align2::CENTER_CENTER, "1 FD 2", 24.0, WHITE);
    text(p, at(675.0, 114.0), Align2::CENTER_CENTER, "A/THR", 24.0, if d.air { WHITE } else { CYAN });
}

/// Pasek trybów (FMA) w laboratoriach kokpitu: zielone – działa, niebieskie – czeka; ramka wokół świeżej zmiany.
fn fma(p: &Painter, o: Pos2, d: &Data, k: &ck::State) {
    let at = |x: f32, y: f32| o + vec2(x, y);
    for x in [170.0f32, 320.0, 470.0, 600.0] {
        line(p, at(x, 25.0), at(x, 140.0), 2.0, GREY);
    }
    let c = |x: f32, y: f32, s: &str, col: Color32| text(p, at(x, y), Align2::CENTER_CENTER, s, 26.0, col);
    if !d.air {
        c(675.0, 82.0, "1 FD 2", WHITE);
        return;
    }
    let f = &k.fma;
    c(95.0, 50.0, f.thr, if f.thr == "THR MCT" { WHITE } else { GREEN });
    c(245.0, 50.0, f.vert, GREEN);
    c(245.0, 84.0, f.vert_arm, CYAN);
    c(395.0, 50.0, f.lat, GREEN);
    c(395.0, 84.0, f.lat_arm, CYAN);
    c(675.0, 50.0, if k.fcu.ap1 { "AP1" } else { "" }, WHITE);
    c(675.0, 82.0, "1 FD 2", WHITE);
    c(675.0, 114.0, "A/THR", WHITE);
}

/* ------------------------------------------------------------------ ND */

/// Mapa ND laboratoriów kokpitu: prawdziwe położenie nad trasą, tryby ARC, ROSE i PLAN, lotniska, inny samolot.
fn nd_map(p: &Painter, o: Pos2, k: &ck::State) {
    let at = |x: f32, y: f32| o + vec2(x, y);
    let arc = k.nd == NdMode::Arc;
    let plan = k.nd == NdMode::Plan;
    // środek i promień: w ARC samolot na dole, w ROSE i PLAN na środku (promień = pół zasięgu)
    let (c, rad, nm) = if arc { (at(384.0, 610.0), 470.0, k.range) } else { (at(384.0, 395.0), 280.0, k.range * 0.5) };
    let up = if plan { 0.0 } else { k.hdg };
    // PLAN: mapa stoi, na środku następny punkt trasy
    let mid = if plan { ck::ROUTE[(k.leg + 1).min(ck::ROUTE.len() - 1)].0 } else { k.pos };
    let (sh, ch) = up.to_radians().sin_cos();
    let to = |q: glam::Vec2| {
        let v = (q - mid) * rad / nm;
        c + vec2(v.x * ch - v.y * sh, -(v.x * sh + v.y * ch))
    };
    let vis = |q: Pos2| (q - c).length() < rad * if arc { 1.0 } else { 1.2 } && q.y < o.y + 700.0 && q.y > o.y + 90.0;
    let dir = |deg: f32| {
        let a = (deg - 90.0).to_radians();
        vec2(a.cos(), a.sin())
    };
    let ring = |r: f32, half: f32| -> Vec<Pos2> { (0..=72).map(|i| c + dir(-half + i as f32 * half / 36.0) * r).collect() };
    if plan {
        p.add(Shape::line(ring(rad, 180.0), Stroke::new(2.5_f32, WHITE)));
        p.extend(Shape::dashed_line(&ring(rad * 0.5, 180.0), Stroke::new(2.0_f32, WHITE), 10.0, 10.0));
        for (a, s) in [(0.0f32, "N"), (90.0, "E"), (180.0, "S"), (270.0, "W")] {
            text(p, c + dir(a) * (rad - 22.0), Align2::CENTER_CENTER, s, 26.0, WHITE);
        }
    } else {
        let half = if arc { 50.0 } else { 180.0 };
        p.add(Shape::line(ring(rad, half), Stroke::new(2.5_f32, WHITE)));
        for f in if arc { &[0.25f32, 0.5, 0.75][..] } else { &[0.5f32][..] } {
            p.extend(Shape::dashed_line(&ring(rad * f, half), Stroke::new(if *f == 0.5 { 2.2_f32 } else { 1.2 }, if *f == 0.5 { WHITE } else { GREY }), 8.0, 9.0));
        }
        for i in 0..72 {
            let deg = i as f32 * 5.0;
            let rel = ck::turn(k.hdg, deg);
            if rel.abs() > half {
                continue;
            }
            let v = dir(rel);
            // w ARC podziałka na zewnątrz łuku, jak na prawdziwym ekranie
            let l = if i % 2 == 0 { 20.0 } else { 11.0 };
            line(p, c + v * rad, c + v * (rad + l), 2.5, WHITE);
            if i % 6 == 0 {
                text(p, c + v * (rad + 36.0), Align2::CENTER_CENTER, &format!("{}", i / 2), 26.0, WHITE);
            }
        }
        // odległości na pierścieniu połowy zasięgu
        for a in [-42.0f32, 42.0] {
            text(p, c + dir(a) * rad * 0.5 + vec2(0.0, 18.0), Align2::CENTER_CENTER, &format!("{}", nm * 0.5), 20.0, CYAN);
        }
    }
    // trasa: próbki linii wewnątrz tarczy; ciągła, gdy autopilot jej pilnuje, przerywana przy kursie z pokrętła
    for (i, w) in ck::ROUTE.windows(2).enumerate() {
        if i < k.leg {
            continue;
        }
        // odcinek, którym lecimy, zaczyna się przy samolocie – miniętej trasy nie widać
        let from = if i == k.leg {
            let dir = (w[1].0 - w[0].0).normalize();
            w[0].0 + dir * (k.pos - w[0].0).dot(dir)
        } else {
            w[0].0
        };
        let (a, b) = (to(from), to(w[1].0));
        let n = 160;
        let pts: Vec<Pos2> = (0..=n).map(|j| a + (b - a) * j as f32 / n as f32).filter(|q| vis(*q)).collect();
        if pts.len() > 1 {
            let seg = [pts[0], pts[pts.len() - 1]];
            if k.nav {
                line(p, seg[0], seg[1], 3.5, GREEN);
            } else {
                p.extend(Shape::dashed_line(&seg, Stroke::new(3.5_f32, GREEN), 16.0, 12.0));
            }
        }
    }
    for (i, (q, name)) in ck::ROUTE.iter().enumerate() {
        let s = to(*q);
        if i <= k.leg || !vis(s) {
            continue;
        }
        let col = if i == k.leg + 1 { WHITE } else { GREEN };
        let m = 11.0;
        p.add(Shape::closed_line(vec![s + vec2(0.0, -m), s + vec2(m, 0.0), s + vec2(0.0, m), s + vec2(-m, 0.0)], Stroke::new(3.0_f32, col)));
        text(p, s + vec2(18.0, -12.0), Align2::LEFT_CENTER, name, 24.0, col);
    }
    if k.arpt {
        for (q, name) in ck::AIRPORTS {
            let s = to(q);
            if vis(s) {
                for a in [0.0f32, 45.0, 90.0, 135.0] {
                    line(p, s - dir(a) * 12.0, s + dir(a) * 12.0, 3.0, MAGENTA);
                }
                text(p, s + vec2(18.0, 2.0), Align2::LEFT_CENTER, name, 24.0, MAGENTA);
            }
        }
    }
    // inny samolot (TCAS): biały pełny romb i różnica wysokości w setkach stóp
    if let Some((q, dh)) = k.traffic {
        let s = to(q);
        if vis(s) {
            let m = 14.0;
            p.add(Shape::convex_polygon(vec![s + vec2(0.0, -m), s + vec2(m, 0.0), s + vec2(0.0, m), s + vec2(-m, 0.0)], WHITE, Stroke::NONE));
            text(p, s + vec2(0.0, if dh < 0 { 28.0 } else { -28.0 }), Align2::CENTER_CENTER, &format!("{}{:02}", if dh < 0 { "−" } else { "+" }, dh.abs()), 24.0, WHITE);
        }
    }
    // kurs wybrany pokrętłem HDG i linia, po której leci samolot
    if let (Some(h), false, false) = (k.fcu.hdg, k.fcu.hdg_dot, plan) {
        let rel = ck::turn(k.hdg, h);
        if !arc || rel.abs() < 50.0 {
            let v = dir(rel);
            let n = vec2(-v.y, v.x);
            let b = c + v * rad;
            p.add(Shape::closed_line(vec![b, b + v * 22.0 + n * 12.0, b + v * 22.0 - n * 12.0], Stroke::new(3.0_f32, CYAN)));
        }
        line(p, c, c + vec2(0.0, -rad), 2.5, GREEN);
    }
    if plan {
        // samolot nad nieruchomą mapą, obrócony zgodnie z kursem
        let s = to(k.pos);
        if vis(s) {
            let f = dir(k.hdg);
            let n = vec2(-f.y, f.x);
            line(p, s - f * 28.0, s + f * 24.0, 4.0, YELLOW);
            line(p, s - n * 28.0, s + n * 28.0, 4.0, YELLOW);
            line(p, s - f * 24.0 - n * 11.0, s - f * 24.0 + n * 11.0, 4.0, YELLOW);
        }
    } else {
        line(p, c + vec2(0.0, -rad - 22.0), c + vec2(0.0, -rad + 12.0), 4.5, YELLOW);
        line(p, c + vec2(-34.0, 0.0), c + vec2(34.0, 0.0), 4.5, YELLOW);
        line(p, c + vec2(0.0, -24.0), c + vec2(0.0, 32.0), 4.5, YELLOW);
        line(p, c + vec2(-13.0, 26.0), c + vec2(13.0, 26.0), 4.5, YELLOW);
    }
    // nagłówek: prędkość względem ziemi i powietrza, wiatr; po prawej następny punkt
    let tas = ck::tas(k.ias, k.alt);
    let wind = 15.0 * ((250.0 - k.hdg).to_radians()).cos();
    text(p, at(16.0, 28.0), Align2::LEFT_CENTER, "GS", 22.0, WHITE);
    text(p, at(50.0, 28.0), Align2::LEFT_CENTER, &format!("{:.0}", tas - wind), 26.0, GREEN);
    text(p, at(110.0, 28.0), Align2::LEFT_CENTER, "TAS", 22.0, WHITE);
    text(p, at(158.0, 28.0), Align2::LEFT_CENTER, &format!("{:.0}", tas), 26.0, GREEN);
    text(p, at(16.0, 60.0), Align2::LEFT_CENTER, "250/15", 24.0, GREEN);
    let (q, name) = ck::ROUTE[(k.leg + 1).min(ck::ROUTE.len() - 1)];
    let v = q - k.pos;
    text(p, at(752.0, 28.0), Align2::RIGHT_CENTER, &format!("{name}  {:03.0}°", ck::course(v)), 26.0, WHITE);
    text(p, at(752.0, 60.0), Align2::RIGHT_CENTER, &format!("{:.1} NM", v.length()), 26.0, GREEN);
    if let Some((sq, on)) = match k.nd { NdMode::Arc => None, NdMode::Rose => Some(("ROSE NAV", true)), NdMode::Plan => Some(("PLAN", true)) } {
        if on {
            text(p, at(16.0, 742.0), Align2::LEFT_CENTER, sq, 22.0, CYAN);
        }
    }
    if arc {
        text(p, at(16.0, 742.0), Align2::LEFT_CENTER, &format!("{} NM", k.range), 22.0, CYAN);
    }
}

fn nd(p: &Painter, r: Rect, d: &Data) {
    let o = r.min;
    if let Some(k) = &d.ck {
        nd_map(p, o, k);
        return;
    }
    let c = o + vec2(384.0, 600.0);
    let rad = 470.0;
    if let Some(g) = &d.grid {
        model_weather(p, c, rad, g);
    } else if d.wx > 0 {
        weather(p, c, rad, d);
    }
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
    let wp: &[(f32, f32, &str)] = if let Some(a) = d.pws {
        // podejście: prosto na pas (kurs 270), ok. 5,7 NM od początku ścieżki
        &[(270.0, ((1800.0 / 318.0 - a.ac.y) / d.range).max(0.02), "RW27")]
    } else {
        &[(280.0, 0.35, "LOMRA"), (300.0, 0.75, "OKECI"), (330.0, 1.1, "SOXER")]
    };
    if let Some(a) = d.pws {
        windshear(p, c, rad, a.ws, (crate::wx::MB_Y - a.ac.y) / d.range);
    }
    if d.wx == 2 {
        // obejście burzy: kurs wybrany o 40° w lewo (niebieska przerywana linia), potem powrót na trasę
        let a = (-40.0f32 - 90.0).to_radians();
        let q = c + vec2(a.cos(), a.sin()) * rad * 0.55;
        let b = (280.0f32 - d.hdg - 90.0).to_radians();
        let back = c + vec2(b.cos(), b.sin()) * rad * 0.95;
        p.add(Shape::dashed_line(&[c, q, back], Stroke::new(3.0_f32, CYAN), 14.0, 10.0));
    }
    let mut prev = c;
    for &(b, dist, name) in wp {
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
    let (next, dist) = match d.pws {
        Some(a) => ("RW27".to_string(), format!("{:.1} NM", (1800.0 / 318.0 - a.ac.y).max(0.0))),
        None => ("LOMRA".to_string(), "12.4 NM".to_string()),
    };
    text(p, o + vec2(748.0, 30.0), Align2::RIGHT_CENTER, &next, 24.0, WHITE);
    text(p, o + vec2(748.0, 60.0), Align2::RIGHT_CENTER, &dist, 22.0, GREEN);
    text(p, o + vec2(20.0, 740.0), Align2::LEFT_CENTER, &format!("ARC  {}", d.range as i32), 22.0, CYAN);
    if d.grid.is_some() && d.wx == 3 {
        text(p, o + vec2(748.0, 684.0), Align2::RIGHT_CENTER, if d.pws.is_none() && d.turb { "WX+T" } else { "WX" }, 22.0, CYAN);
    }
    if d.wx > 0 {
        text(p, o + vec2(748.0, 712.0), Align2::RIGHT_CENTER, "WXR", 22.0, CYAN);
        text(p, o + vec2(748.0, 740.0), Align2::RIGHT_CENTER, &format!("{:+.1}", d.tilt), 22.0, CYAN);
    }
    let hb = Rect::from_center_size(c + vec2(0.0, -rad - 42.0), vec2(80.0, 34.0));
    p.rect_stroke(hb, 0.0, Stroke::new(2.0_f32, WHITE), egui::StrokeKind::Middle);
    text(p, hb.center(), Align2::CENTER_CENTER, &format!("{:03}", d.hdg.round() as i32 % 360), 26.0, WHITE);
}

/// Kolory radaru pogodowego: zielony – umiarkowany deszcz, żółty – silny, czerwony – bardzo silny, fioletowy – turbulencja.
const WX: [Color32; 4] = [Color32::from_rgb(30, 170, 60), Color32::from_rgb(230, 210, 30), Color32::from_rgb(215, 40, 30), Color32::from_rgb(200, 40, 210)];

/// Liczba pseudolosowa 0–1 z dwóch liczb całkowitych (stała w czasie – obraz nie migocze).
fn hash(a: i32, b: i32) -> f32 {
    let mut h = (a as u32).wrapping_mul(374761393) ^ (b as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}

/// Obraz radaru pogodowego na ND: komórki burzowe jako kolorowe plamy w siatce biegunowej.
/// Pochylenie anteny: za wysoko – wiązka mija mokry dół chmur i obraz blednie, za nisko – odbicia od ziemi.
fn weather(p: &Painter, c: Pos2, rad: f32, d: &Data) {
    // komórki: (kąt od kursu °, odległość w ułamku zasięgu, rozmiar, siła 0–1)
    let cells: [(f32, f32, f32, f32); 4] = [(4.0, 0.62, 0.15, 1.0), (-22.0, 0.80, 0.10, 0.6), (30.0, 0.88, 0.09, 0.45), (14.0, 0.42, 0.05, 0.35)];
    // za wysoko: echo słabnie; ideał ok. −1°
    let fade = (1.0 - (d.tilt - 0.5).max(0.0) / 4.0).clamp(0.15, 1.0);
    // za nisko: wiązka trafia w ziemię od odległości zależnej od pochylenia
    let ground = if d.tilt < -2.0 { (0.95 + (d.tilt + 2.0) * 0.12).clamp(0.25, 0.95) } else { 2.0 };
    let (nr, na) = (60, 80);
    let cell_r = rad / nr as f32;
    for i in 0..nr {
        let fr = (i as f32 + 0.5) / nr as f32;
        for j in 0..na {
            let ang = -50.0 + (j as f32 + 0.5) * 100.0 / na as f32;
            let mut v = 0.0f32;
            for &(ca, cd, cs, cw) in &cells {
                let dx = (ang - ca).to_radians() * cd;
                let dy = fr - cd;
                let k = (dx * dx + dy * dy).sqrt() / cs;
                let n = 0.75 + 0.5 * hash(i / 2, j / 2);
                v = v.max(cw * (1.0 - k * n).max(0.0) * 1.6);
            }
            v *= fade;
            if fr > ground {
                v = v.max(0.25 + 0.5 * hash(i * 7, j * 3) * (fr - ground) / (1.0 - ground + 0.01));
            }
            let lvl = if v > 0.9 { 3 } else if v > 0.65 { 2 } else if v > 0.4 { 1 } else if v > 0.18 { 0 } else { continue };
            let a = (ang - 90.0).to_radians();
            let q = c + vec2(a.cos(), a.sin()) * rad * fr;
            p.circle_filled(q, cell_r * 0.95 + rad * fr * 0.022, WX[lvl]);
        }
    }
}

/// Obraz radaru z modelu pogody (siatka łuku ND ±50°).
fn model_weather(p: &Painter, c: Pos2, rad: f32, g: &[Option<[u8; 3]>]) {
    let (nr, na) = GRID;
    for i in 0..nr {
        let fr = (i as f32 + 0.5) / nr as f32;
        for j in 0..na {
            let Some(col) = g[i * na + j] else { continue };
            let ang = -50.0 + (j as f32 + 0.5) * 100.0 / na as f32;
            let a = (ang - 90.0).to_radians();
            let q = c + vec2(a.cos(), a.sin()) * rad * fr;
            p.circle_filled(q, rad / nr as f32 * 0.9 + rad * fr * 0.018, Color32::from_rgb(col[0], col[1], col[2]));
        }
    }
}

/// Symbol uskoku wiatru na ND: wycinek w czerwono-czarne pasy na kursie, w ułamku zasięgu `fr`.
fn windshear(p: &Painter, c: Pos2, rad: f32, ws: u8, fr: f32) {
    if ws == 0 || !(0.0..=1.0).contains(&fr) {
        return;
    }
    let col = if ws == 2 { Color32::from_rgb(255, 50, 40) } else { AMBER };
    let (r0, r1) = ((fr - 0.07).max(0.02) * rad, (fr + 0.07) * rad);
    let arc = |r: f32| -> Vec<Pos2> { (0..=12).map(|k| { let a = (-12.0 + k as f32 * 2.0 - 90.0f32).to_radians(); c + vec2(a.cos(), a.sin()) * r }).collect() };
    for k in 0..6 {
        let a = (-12.0 + k as f32 * 4.0 + 2.0 - 90.0f32).to_radians();
        let d = vec2(a.cos(), a.sin());
        line(p, c + d * r0, c + d * r1, 6.0, col);
    }
    p.add(Shape::line(arc(r0), Stroke::new(3.0_f32, col)));
    p.add(Shape::line(arc(r1), Stroke::new(3.0_f32, col)));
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
        dial(p, o + vec2(x, 380.0), 70.0, (d.egt[i] / 1100.0).clamp(0.0, 1.0), "EGT", &format!("{}", d.egt[i] as i32), 0.86);
        if d.rev > 0.05 {
            text(p, o + vec2(x, 110.0), Align2::CENTER_CENTER, "REV", 26.0, if d.rev > 0.9 { GREEN } else { AMBER });
        }
    }
    text(p, o + vec2(325.0, 150.0), Align2::CENTER_CENTER, "N1", 26.0, WHITE);
    text(p, o + vec2(325.0, 180.0), Align2::CENTER_CENTER, "%", 22.0, CYAN);
    text(p, o + vec2(325.0, 380.0), Align2::CENTER_CENTER, "EGT", 26.0, WHITE);
    text(p, o + vec2(325.0, 410.0), Align2::CENTER_CENTER, "°C", 22.0, CYAN);
    for (k, lab) in ["N2", "FF"].into_iter().enumerate() {
        let y = 490.0 + k as f32 * 40.0;
        text(p, o + vec2(325.0, y), Align2::CENTER_CENTER, lab, 24.0, WHITE);
        for (e, x) in [230.0f32, 520.0].into_iter().enumerate() {
            // szare tło pod N2 – trwa rozruch silnika
            if k == 0 && d.ck.is_some_and(|c| c.start[e].grey) {
                p.rect_filled(Rect::from_min_max(o + vec2(x - 84.0, y - 18.0), o + vec2(x + 6.0, y + 18.0)), 0.0, GREY);
            }
            let v = if k == 0 { format!("{:.1}", d.n2[e]) } else { format!("{}", (d.ff[e] / 10.0).round() as i32 * 10) };
            text(p, o + vec2(x, y), Align2::RIGHT_CENTER, &v, 28.0, GREEN);
        }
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
    if let Some(k) = &d.ck {
        if k.warn != Warn::None {
            warnings(p, o, k);
            return;
        }
    }
    let starting = d.ck.is_some() && !d.air;
    let memo: Vec<(&str, Color32)> = if starting {
        vec![("SEAT BELTS", GREEN), ("NO SMOKING", GREEN), ("APU BLEED", GREEN)]
    } else if !d.run {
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

/// Dolna część E/WD przy pożarze silnika: czerwony tytuł, pod nim niebieska lista czynności; wykonane znikają.
fn warnings(p: &Painter, o: Pos2, k: &ck::State) {
    let row = |i: usize, s: &str, c: Color32| text(p, o + vec2(24.0, 626.0 + i as f32 * 26.0), Align2::LEFT_CENTER, s, 23.0, c);
    // „ENG” z podkreśleniem jak na prawdziwym ekranie
    let title = |s: &str, c: Color32| {
        row(0, s, c);
        line(p, o + vec2(24.0, 639.0), o + vec2(66.0, 639.0), 2.0, c);
    };
    text(p, o + vec2(744.0, 626.0), Align2::RIGHT_CENTER, "LAND ASAP", 23.0, RED);
    match k.warn {
        Warn::Fire(done) => {
            title("ENG 1 FIRE", RED);
            let agent = match k.count {
                Some(c) if c > 0 => format!("-AGENT 1 AFTER {c:2} S....DISCH"),
                Some(_) => "-AGENT 1..............DISCH".to_string(),
                None => "-AGENT 1 AFTER 10 S....DISCH".to_string(),
            };
            let list = ["-THR LEVER 1...........IDLE", "-ENG MASTER 1...........OFF", "-ENG 1 FIRE P/B........PUSH", &agent, "-ATC.................NOTIFY"];
            for (i, s) in list.iter().skip(done as usize).enumerate() {
                row(i + 1, s, CYAN);
            }
        }
        Warn::Shut => {
            title("ENG 1 SHUT DOWN", AMBER);
            row(1, "-TCAS MODE SEL...........TA", CYAN);
            row(2, "-IMBALANCE..........MONITOR", CYAN);
        }
        Warn::None => {}
    }
}

/* ------------------------------------------------------------------ SD (strony systemów) */

/// Strony dolnego ekranu ECAM: 0 – podwozie, 1 – hydraulika, 2 – prąd, 3 – paliwo, 4 – powietrze,
/// 5 – silniki, 6 – stan samolotu po usterce, 7 – przelot.
fn sd(p: &Painter, r: Rect, d: &Data) {
    let o = r.min;
    let title = ["WHEEL", "HYD", "ELEC", "FUEL", "BLEED", "ENGINE", "STATUS", "CRUISE"][(d.page as usize).min(7)];
    text(p, o + vec2(384.0, 40.0), Align2::CENTER_CENTER, title, 30.0, WHITE);
    let w = title.len() as f32 * 9.5 + 20.0;
    line(p, o + vec2(384.0 - w, 60.0), o + vec2(384.0 + w, 60.0), 2.0, WHITE);
    match d.page {
        1 => sd_hyd(p, o, d),
        2 => sd_elec(p, o, d),
        3 => sd_fuel(p, o, d),
        4 => sd_bleed(p, o, d),
        5 => sd_engine(p, o, d),
        6 => sd_status(p, o),
        7 => sd_cruise(p, o, d),
        _ => sd_wheel(p, o, d),
    }
    // dolny pasek: temperatura, czas, masa
    line(p, o + vec2(20.0, 640.0), o + vec2(748.0, 640.0), 2.0, WHITE);
    let secs = d.time as i32;
    text(p, o + vec2(40.0, 690.0), Align2::LEFT_CENTER, "TAT +15 °C", 24.0, GREEN);
    text(p, o + vec2(384.0, 690.0), Align2::CENTER_CENTER, &format!("{:02} H {:02}", 12 + (secs / 3600) % 12, (secs / 60) % 60), 26.0, GREEN);
    text(p, o + vec2(728.0, 690.0), Align2::RIGHT_CENTER, "GW 64200 KG", 24.0, GREEN);
}

fn sd_wheel(p: &Painter, o: Pos2, d: &Data) {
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
}

/// Strona ENGINE: olej (ilość, ciśnienie, temperatura), drgania, a przy rozruchu świeca, zawór rozrusznika
/// i ciśnienie powietrza.
fn sd_engine(p: &Painter, o: Pos2, d: &Data) {
    let lab = |y: f32, s: &str, u: &str| {
        text(p, o + vec2(384.0, y), Align2::CENTER_CENTER, s, 24.0, WHITE);
        text(p, o + vec2(384.0, y + 26.0), Align2::CENTER_CENTER, u, 20.0, CYAN);
    };
    lab(104.0, "F.USED", "KG");
    lab(186.0, "OIL", "QT");
    lab(268.0, "PSI", "");
    lab(322.0, "°C", "");
    lab(384.0, "VIB N1", "");
    lab(424.0, "VIB N2", "");
    for (k, x) in [200.0f32, 568.0].into_iter().enumerate() {
        let (n1, n2) = (d.n1[k], d.n2[k]);
        let turn = (n2 / 58.0).clamp(0.0, 1.1);
        let val = |y: f32, s: String, ok: bool| text(p, o + vec2(x, y), Align2::CENTER_CENTER, &s, 28.0, if ok { GREEN } else { AMBER });
        val(104.0, format!("{}", if d.air { 1840 } else { 0 }), true);
        val(186.0, format!("{:.1}", 16.5 - 1.8 * turn), true);
        // ciśnienie oleju: poniżej 13 psi – bursztynowe/czerwone, rośnie z obrotami rdzenia
        let psi = 34.0 * turn + (n2 - 58.0).max(0.0) * 0.6;
        val(268.0, format!("{:.0}", psi), psi > 13.0 || n2 < 1.0);
        val(322.0, format!("{:.0}", 32.0 + d.egt[k] * 0.07), true);
        val(384.0, format!("{:.1}", n1 * 0.006), true);
        val(424.0, format!("{:.1}", n2 * 0.007), true);
        // rozrusznik: świeca A, zawór (kółko z kreską) i ciśnienie powietrza
        let s = d.ck.map(|c| c.start[k]).unwrap_or_default();
        if !d.air {
            if s.ign {
                text(p, o + vec2(x, 478.0), Align2::CENTER_CENTER, "A", 28.0, GREEN);
            }
            let c = o + vec2(x, 530.0);
            p.circle_stroke(c, 20.0, Stroke::new(2.5_f32, GREEN));
            let v = if s.valve { vec2(0.0, 1.0) } else { vec2(1.0, 0.0) };
            line(p, c - v * 20.0, c + v * 20.0, 3.0, GREEN);
            if s.valve {
                line(p, c + vec2(0.0, 20.0), c + vec2(0.0, 44.0), 3.0, GREEN);
                line(p, c - vec2(0.0, 44.0), c - vec2(0.0, 20.0), 3.0, GREEN);
            }
            text(p, o + vec2(x, 598.0), Align2::CENTER_CENTER, if s.valve { "34" } else { "38" }, 28.0, GREEN);
        }
    }
    if !d.air {
        text(p, o + vec2(384.0, 478.0), Align2::CENTER_CENTER, "IGN", 24.0, WHITE);
        text(p, o + vec2(384.0, 598.0), Align2::CENTER_CENTER, "PSI", 24.0, CYAN);
    }
}

/// Strona CRUISE (przelot): zużyte paliwo, olej, drgania, a niżej ciśnienie i temperatura w kabinie.
fn sd_cruise(p: &Painter, o: Pos2, d: &Data) {
    let t = |x: f32, y: f32, a: Align2, s: &str, px: f32, c: Color32| text(p, o + vec2(x, y), a, s, px, c);
    for (y, name, unit, v) in [(110.0f32, "F.USED", "KG", ["1840".to_string(), "1850".to_string()]), (180.0, "OIL", "QT", ["14.5".into(), "14.6".into()]), (250.0, "VIB", "N1", [format!("{:.1}", d.n1[0] * 0.006), format!("{:.1}", d.n1[1] * 0.006)])] {
        t(384.0, y, Align2::CENTER_CENTER, name, 24.0, WHITE);
        t(384.0, y + 26.0, Align2::CENTER_CENTER, unit, 20.0, CYAN);
        t(200.0, y, Align2::CENTER_CENTER, &v[0], 28.0, GREEN);
        t(568.0, y, Align2::CENTER_CENTER, &v[1], 28.0, GREEN);
    }
    line(p, o + vec2(30.0, 320.0), o + vec2(738.0, 320.0), 2.0, WHITE);
    t(40.0, 350.0, Align2::LEFT_CENTER, "AIR", 24.0, WHITE);
    for (y, name, v, unit) in [(400.0f32, "ΔP", "7.9", "PSI"), (450.0, "CAB V/S", "0", "FT/MIN"), (500.0, "CAB ALT", "5700", "FT")] {
        t(400.0, y, Align2::LEFT_CENTER, name, 24.0, WHITE);
        t(630.0, y, Align2::RIGHT_CENTER, v, 28.0, GREEN);
        t(644.0, y, Align2::LEFT_CENTER, unit, 20.0, CYAN);
    }
    for (x, name, v) in [(80.0f32, "CKPT", "22"), (190.0, "FWD", "23"), (300.0, "AFT", "23")] {
        t(x, 560.0, Align2::CENTER_CENTER, name, 22.0, WHITE);
        t(x, 594.0, Align2::CENTER_CENTER, v, 28.0, GREEN);
    }
    t(370.0, 594.0, Align2::CENTER_CENTER, "°C", 20.0, CYAN);
}

/// Strona STATUS po wyłączeniu silnika 1: ograniczenia i urządzenia, które nie działają.
fn sd_status(p: &Painter, o: Pos2) {
    for (i, (s, c)) in [("CAT 3 SINGLE ONLY", GREEN)].iter().enumerate() {
        text(p, o + vec2(30.0, 110.0 + i as f32 * 34.0), Align2::LEFT_CENTER, s, 26.0, *c);
    }
    line(p, o + vec2(480.0, 90.0), o + vec2(480.0, 620.0), 2.0, WHITE);
    text(p, o + vec2(614.0, 110.0), Align2::CENTER_CENTER, "INOP SYS", 26.0, WHITE);
    line(p, o + vec2(552.0, 126.0), o + vec2(676.0, 126.0), 2.0, WHITE);
    for (i, s) in ["CAT 3 DUAL", "ENG 1 BLEED", "PACK 1", "GEN 1", "G ENG 1 PUMP", "MAIN GALLEY"].iter().enumerate() {
        text(p, o + vec2(500.0, 156.0 + i as f32 * 36.0), Align2::LEFT_CENTER, s, 26.0, AMBER);
    }
}

/// Prostokąt z napisem: zielony – działa, bursztynowy – nie działa.
fn tag(p: &Painter, c: Pos2, size: egui::Vec2, s: &str, ok: bool) {
    let col = if ok { GREEN } else { AMBER };
    p.rect_stroke(Rect::from_center_size(c, size), 3.0, Stroke::new(2.0_f32, col), egui::StrokeKind::Middle);
    text(p, c, Align2::CENTER_CENTER, s, 22.0, col);
}

/// Linia przepływu: zielona, gdy płynie, bursztynowa (cienka), gdy nie.
fn flow(p: &Painter, pts: &[Pos2], on: bool) {
    let (w, c) = if on { (3.5_f32, GREEN) } else { (2.0_f32, AMBER) };
    p.add(Shape::line(pts.to_vec(), Stroke::new(w, c)));
}

fn sd_hyd(p: &Painter, o: Pos2, d: &Data) {
    let ac = d.run || d.apu > 0.5;
    let eng = d.run;
    // trzy niezależne układy: zielony (pompa silnika 1), niebieski (pompa elektryczna), żółty (pompa silnika 2)
    let sys = [("GREEN", 150.0f32, eng, "ENG 1"), ("BLUE", 384.0, ac && eng, "ELEC"), ("YELLOW", 618.0, eng, "ENG 2")];
    for (name, x, on, src) in sys {
        let c = o + vec2(x, 0.0);
        text(p, c + vec2(0.0, 100.0), Align2::CENTER_CENTER, name, 26.0, if on { WHITE } else { AMBER });
        let psi = if on { 3000 } else { 0 };
        text(p, c + vec2(0.0, 140.0), Align2::CENTER_CENTER, &format!("{psi}"), 30.0, if on { GREEN } else { AMBER });
        flow(p, &[c + vec2(0.0, 165.0), c + vec2(0.0, 330.0)], on);
        tag(p, c + vec2(0.0, 360.0), vec2(110.0, 50.0), src, on);
        flow(p, &[c + vec2(0.0, 385.0), c + vec2(0.0, 470.0)], on);
        // zbiornik płynu
        let tr = Rect::from_center_size(c + vec2(0.0, 530.0), vec2(40.0, 110.0));
        p.rect_stroke(tr, 0.0, Stroke::new(2.0_f32, WHITE), egui::StrokeKind::Middle);
        let lv = Rect::from_min_max(pos2(tr.left() + 4.0, tr.top() + 30.0), pos2(tr.right() - 4.0, tr.bottom() - 4.0));
        p.rect_filled(lv, 0.0, GREEN);
    }
    // PTU – pompa łącząca zielony i żółty bez wymiany płynu
    let a = o + vec2(150.0, 250.0);
    let b = o + vec2(618.0, 250.0);
    flow(p, &[a, o + vec2(340.0, 250.0)], d.run);
    flow(p, &[o + vec2(428.0, 250.0), b], d.run);
    text(p, o + vec2(384.0, 250.0), Align2::CENTER_CENTER, "PTU", 22.0, if d.run { GREEN } else { AMBER });
    // RAT – turbinka awaryjna dla niebieskiego
    text(p, o + vec2(470.0, 300.0), Align2::LEFT_CENTER, "RAT", 22.0, WHITE);
}

fn sd_elec(p: &Painter, o: Pos2, d: &Data) {
    let st = d.elec.unwrap_or_else(|| crate::el::steady(d.run, d.apu > 0.5, d.air));
    elec_page(p, Rect::from_min_size(o + vec2(0.0, 66.0), vec2(S, 570.0)), &st, d.time);
}

/// Strona ELEC (schemat sieci): akumulatory, szyny DC i AC, prostowniki, źródła prądu. Rysowana w prostokącie
/// `r` o proporcjach 768 × 570 (na dolnym ekranie ECAM i w ramce laboratorium).
pub fn elec_page(p: &Painter, r: Rect, s: &crate::el::State, time: f32) {
    use crate::el::Src;
    let k = r.width() / S;
    let at = |x: f32, y: f32| r.min + vec2(x, y) * k;
    let tx = |x: f32, y: f32, s: &str, px: f32, c: Color32| p.text(at(x, y), Align2::CENTER_CENTER, s, mono(px * k), c);
    let fl = |pts: &[(f32, f32)], on: bool| {
        if on {
            p.add(Shape::line(pts.iter().map(|q| at(q.0, q.1)).collect(), Stroke::new(3.5 * k, GREEN)));
        }
    };
    let bx = |x: f32, y: f32, w: f32, h: f32, name: &str, on: bool| {
        let c = if on { GREEN } else { AMBER };
        p.rect_stroke(Rect::from_center_size(at(x, y), vec2(w, h) * k), 3.0 * k, Stroke::new(2.0 * k, c), egui::StrokeKind::Middle);
        tx(x, y, name, 22.0, c);
    };
    let any = s.ac1 || s.ac2;
    // akumulatory i szyna DC BAT
    for (n, x, sd) in [(1, 120.0f32, 1.0f32), (2, 648.0, -1.0)] {
        let c = at(x, 40.0);
        p.rect_stroke(Rect::from_center_size(c, vec2(130.0, 64.0) * k), 3.0 * k, Stroke::new(2.0 * k, WHITE), egui::StrokeKind::Middle);
        tx(x, 24.0, &format!("BAT {n}"), 20.0, WHITE);
        if s.bat {
            let v = if s.charge { "28 V" } else { "25 V" };
            let a = if s.charge { "+8 A" } else if s.dc_bat { "−12 A" } else { "0 A" };
            tx(x - 28.0, 52.0, v, 18.0, GREEN);
            tx(x + 32.0, 52.0, a, 18.0, if s.charge { GREEN } else { AMBER });
        } else {
            tx(x, 52.0, "OFF", 18.0, WHITE);
        }
        let xi = x + sd * 65.0;
        fl(&[(xi, 40.0), (384.0 - sd * 64.0, 40.0)], s.bat);
    }
    bx(384.0, 40.0, 128.0, 40.0, "DC BAT", s.dc_bat);
    // szyny DC, prostowniki, szyny AC
    for (n, x, ac, dc) in [(1, 130.0f32, s.ac1, s.dc1), (2, 638.0, s.ac2, s.dc2)] {
        bx(x, 140.0, 130.0, 40.0, &format!("DC {n}"), dc);
        bx(x, 240.0, 110.0, 40.0, &format!("TR {n}"), dc);
        bx(x, 340.0, 130.0, 40.0, &format!("AC {n}"), ac);
        fl(&[(x, 320.0), (x, 260.0)], ac);
        fl(&[(x, 220.0), (x, 160.0)], dc);
    }
    // DC 1 i DC 2 ładują DC BAT; DC BAT zasila DC ESS; AC 1 zasila AC ESS
    fl(&[(130.0, 120.0), (130.0, 90.0), (330.0, 90.0), (330.0, 60.0)], s.dc1);
    fl(&[(638.0, 120.0), (638.0, 90.0), (438.0, 90.0), (438.0, 60.0)], s.dc2);
    bx(384.0, 140.0, 128.0, 40.0, "DC ESS", s.dc_ess);
    fl(&[(384.0, 60.0), (384.0, 120.0)], s.dc_bat && !s.ess_tr);
    bx(384.0, 240.0, 110.0, 40.0, "ESS TR", s.ess_tr);
    fl(&[(384.0, 220.0), (384.0, 160.0)], s.ess_tr);
    bx(384.0, 340.0, 128.0, 40.0, "AC ESS", s.ac_ess);
    fl(&[(195.0, 340.0), (320.0, 340.0)], s.ac1);
    fl(&[(384.0, 320.0), (384.0, 260.0)], s.ess_tr);
    if s.inv {
        tx(560.0, 290.0, "STAT INV", 20.0, GREEN);
        fl(&[(500.0, 290.0), (448.0, 290.0), (448.0, 320.0)], true);
    }
    // łącznik szyn i źródła
    let gen = |x: f32, name: &str, on: bool, avail: bool, fault: bool| {
        let c = at(x, 490.0);
        p.rect_stroke(Rect::from_center_size(c, vec2(128.0, 100.0) * k), 3.0 * k, Stroke::new(2.0 * k, if fault { AMBER } else { WHITE }), egui::StrokeKind::Middle);
        tx(x, 455.0, name, 19.0, if fault { AMBER } else { WHITE });
        if on {
            let load = 22.0 + 6.0 * (time * 0.3 + x).sin();
            tx(x, 480.0, &format!("{:.0} %", load), 18.0, GREEN);
            tx(x, 503.0, "115 V", 18.0, GREEN);
            tx(x, 526.0, "400 HZ", 18.0, GREEN);
        } else if avail {
            tx(x, 495.0, "AVAIL", 20.0, GREEN);
        } else if fault {
            tx(x, 495.0, "FAULT", 20.0, AMBER);
        }
    };
    let used = |w: Src| s.src.contains(&w);
    gen(80.0, "GEN 1", used(Src::Gen1), false, false);
    gen(232.0, "APU GEN", used(Src::Apu), s.apu_av, false);
    gen(384.0, "EMER GEN", s.emer, false, false);
    gen(536.0, "EXT PWR", used(Src::Ext), s.ext_av, false);
    gen(688.0, "GEN 2", used(Src::Gen2), false, s.gen2_fault);
    fl(&[(80.0, 440.0), (80.0, 400.0), (130.0, 400.0), (130.0, 360.0)], s.src[0] == Src::Gen1);
    fl(&[(688.0, 440.0), (688.0, 400.0), (638.0, 400.0), (638.0, 360.0)], s.src[1] == Src::Gen2);
    // łącznik szyn: z boku źródła na szynę (APU, EXT) albo z jednego generatora na obie szyny
    let tie_l = s.src[0] != Src::Gen1 && s.ac1;
    let tie_r = s.src[1] != Src::Gen2 && s.ac2;
    fl(&[(130.0, 360.0), (130.0, 412.0), (366.0, 412.0)], tie_l || (s.btc && s.src[1] == Src::Gen1));
    fl(&[(402.0, 412.0), (638.0, 412.0), (638.0, 360.0)], tie_r || (s.btc && s.src[0] == Src::Gen2));
    fl(&[(366.0, 412.0), (402.0, 412.0)], s.btc && (s.src[0] == Src::Gen2 || s.src[1] == Src::Gen1));
    fl(&[(232.0, 440.0), (232.0, 412.0)], used(Src::Apu));
    fl(&[(536.0, 440.0), (536.0, 412.0)], used(Src::Ext));
    fl(&[(384.0, 440.0), (384.0, 360.0)], s.emer);
    if s.shed {
        tx(384.0, 562.0, "GALY SHED", 20.0, WHITE);
    } else if !any && !s.emer && !s.inv && s.bat {
        tx(384.0, 562.0, "BAT ONLY", 20.0, AMBER);
    }
}

fn sd_fuel(p: &Painter, o: Pos2, d: &Data) {
    let eng = d.run;
    // obrys skrzydeł ze zbiornikami: lewy, środkowy (w kadłubie), prawy
    let wing = |s: f32| {
        let c = o + vec2(384.0, 0.0);
        vec![c + vec2(s * 90.0, 330.0), c + vec2(s * 340.0, 410.0), c + vec2(s * 340.0, 470.0), c + vec2(s * 90.0, 520.0)]
    };
    for s in [-1.0f32, 1.0] {
        p.add(Shape::closed_line(wing(s), Stroke::new(2.0_f32, WHITE)));
    }
    p.rect_stroke(Rect::from_min_max(o + vec2(294.0, 330.0), o + vec2(474.0, 520.0)), 0.0, Stroke::new(2.0_f32, WHITE), egui::StrokeKind::Middle);
    let used = if eng { (d.time * 0.4) % 200.0 } else { 0.0 };
    let kg = [(150.0f32, 3650.0 - used * 0.5), (384.0, 2500.0), (618.0, 3650.0 - used * 0.5)];
    for (x, v) in kg {
        text(p, o + vec2(x, 455.0), Align2::CENTER_CENTER, &format!("{}", (v / 10.0).round() as i32 * 10), 30.0, GREEN);
    }
    text(p, o + vec2(384.0, 495.0), Align2::CENTER_CENTER, "CTR", 20.0, WHITE);
    // pompy i przewody do silników
    for (x, n) in [(240.0f32, 1), (528.0, 2)] {
        let c = o + vec2(x, 0.0);
        tag(p, c + vec2(0.0, 380.0), vec2(40.0, 40.0), "", eng);
        flow(p, &[c + vec2(0.0, 360.0), c + vec2(0.0, 170.0)], eng);
        text(p, c + vec2(0.0, 140.0), Align2::CENTER_CENTER, &format!("{n}"), 30.0, WHITE);
        text(p, c + vec2(0.0, 100.0), Align2::CENTER_CENTER, if eng { "PUMP ON" } else { "LO" }, 20.0, if eng { GREEN } else { AMBER });
    }
    text(p, o + vec2(40.0, 590.0), Align2::LEFT_CENTER, "F.USED", 22.0, WHITE);
    text(p, o + vec2(220.0, 590.0), Align2::LEFT_CENTER, &format!("{} KG", (used as i32 / 10) * 10), 22.0, GREEN);
    text(p, o + vec2(728.0, 590.0), Align2::RIGHT_CENTER, &format!("FOB {} KG", ((9800.0 - used) / 10.0).round() as i32 * 10), 24.0, GREEN);
}

fn sd_bleed(p: &Painter, o: Pos2, d: &Data) {
    let eng = d.run;
    let apu = d.apu > 0.5;
    let air = eng || apu;
    // klimatyzacja: dwa pakiety (PACK) chłodzą gorące powietrze z silników albo APU
    for (k, x) in [200.0f32, 568.0].into_iter().enumerate() {
        let c = o + vec2(x, 0.0);
        tag(p, c + vec2(0.0, 220.0), vec2(150.0, 50.0), &format!("PACK {}", k + 1), air);
        text(p, c + vec2(0.0, 150.0), Align2::CENTER_CENTER, if air { "14 °C" } else { "" }, 24.0, GREEN);
        flow(p, &[c + vec2(0.0, 245.0), c + vec2(0.0, 400.0)], air);
        // zawór upustu z silnika
        p.circle_stroke(c + vec2(0.0, 470.0), 22.0, Stroke::new(2.5_f32, if eng { GREEN } else { AMBER }));
        line(p, c + vec2(0.0, if eng { 448.0 } else { 470.0 }) - vec2(if eng { 0.0 } else { 22.0 }, 0.0), c + vec2(0.0, if eng { 492.0 } else { 470.0 }) + vec2(if eng { 0.0 } else { 22.0 }, 0.0), 2.5, if eng { GREEN } else { AMBER });
        text(p, c + vec2(0.0, 530.0), Align2::CENTER_CENTER, &format!("{}", k + 1), 28.0, WHITE);
        text(p, c + vec2(0.0, 565.0), Align2::CENTER_CENTER, if eng { "45 PSI" } else { "" }, 22.0, GREEN);
        flow(p, &[c + vec2(0.0, 448.0), c + vec2(0.0, 400.0)], eng);
    }
    // wspólny kolektor i zawór APU
    flow(p, &[o + vec2(200.0, 400.0), o + vec2(568.0, 400.0)], air);
    p.circle_stroke(o + vec2(384.0, 470.0), 22.0, Stroke::new(2.5_f32, if apu { GREEN } else { WHITE }));
    flow(p, &[o + vec2(384.0, 448.0), o + vec2(384.0, 400.0)], apu && !eng);
    text(p, o + vec2(384.0, 530.0), Align2::CENTER_CENTER, "APU", 24.0, WHITE);
    text(p, o + vec2(384.0, 330.0), Align2::CENTER_CENTER, "X BLEED", 20.0, WHITE);
    text(p, o + vec2(384.0, 110.0), Align2::CENTER_CENTER, if air { "CAB 22 °C" } else { "" }, 24.0, GREEN);
}

/* ------------------------------------------------------------------ FCU i lampki */

/// Okienka FCU (jeden pas nad pokrętłami) i ciśnienia w panelach EFIS: prostokąty w atlasie.
const FCU_R: [f32; 4] = [0.0, 1552.0, 2048.0, 1696.0];
const BARO_R: [f32; 4] = [0.0, 1712.0, 256.0, 1840.0];
/// Kolor cyfr ciekłokrystalicznych FCU.
const LCD: Color32 = Color32::from_rgb(255, 214, 150);

/// Lampka: napis, kolor, rozmiar w atlasie.
#[derive(Clone, Copy, PartialEq)]
enum Lamp {
    /// Zielone kreski włączonego przycisku.
    Bars,
    Warn,
    Fire,
    FirePush,
    Squib,
    Disch,
}

impl Lamp {
    const ALL: [Lamp; 6] = [Lamp::Bars, Lamp::Warn, Lamp::Fire, Lamp::FirePush, Lamp::Squib, Lamp::Disch];
    fn rect(self) -> [f32; 4] {
        let x = 300.0 + self as i32 as f32 * 180.0;
        let (w, h) = match self {
            Lamp::Bars => (132.0, 58.0),
            Lamp::Warn => (160.0, 160.0),
            Lamp::FirePush => (170.0, 126.0),
            _ => (164.0, 82.0),
        };
        [x, 1712.0, x + w, 1712.0 + h]
    }
    fn draw(self, p: &Painter) {
        let q = self.rect();
        let r = Rect::from_min_max(pos2(q[0], q[1]), pos2(q[2], q[3]));
        let c = r.center();
        let two = |bg: Color32, fg: Color32, a: &str, b: &str, px: f32| {
            p.rect_filled(r, 0.0, bg);
            text(p, c - vec2(0.0, px * 0.55), Align2::CENTER_CENTER, a, px, fg);
            text(p, c + vec2(0.0, px * 0.55), Align2::CENTER_CENTER, b, px, fg);
        };
        let one = |fg: Color32, s: &str| {
            p.rect_filled(r, 0.0, BG);
            text(p, c, Align2::CENTER_CENTER, s, 50.0, fg);
        };
        match self {
            Lamp::Bars => {
                p.rect_filled(r, 0.0, BG);
                for k in -1..=1 {
                    p.rect_filled(Rect::from_center_size(c + vec2(k as f32 * 40.0, 0.0), vec2(32.0, 30.0)), 0.0, Color32::from_rgb(90, 255, 120));
                }
            }
            Lamp::Warn => two(Color32::from_rgb(255, 40, 30), Color32::from_rgb(40, 0, 0), "MASTER", "WARN", 40.0),
            Lamp::FirePush => two(Color32::from_rgb(255, 40, 30), WHITE, "FIRE", "PUSH", 46.0),
            Lamp::Fire => one(RED, "FIRE"),
            Lamp::Squib => one(WHITE, "SQUIB"),
            Lamp::Disch => one(AMBER, "DISCH"),
        }
    }
}

/// Pas okienek FCU: prędkość, kurs, tryb, wysokość, prędkość pionowa. Kreski i kropka – wybiera komputer.
fn fcu(p: &Painter, f: &Fcu) {
    let r = Rect::from_min_max(pos2(FCU_R[0], FCU_R[1]), pos2(FCU_R[2], FCU_R[3]));
    p.rect_filled(r, 0.0, Color32::from_rgb(10, 9, 8));
    let at = |x: f32, y: f32| r.min + vec2(x, y);
    let lab = |x: f32, s: &str| text(p, at(x, 22.0), Align2::LEFT_CENTER, s, 30.0, LCD);
    let num = |x: f32, s: &str| text(p, at(x, 88.0), Align2::LEFT_CENTER, s, 92.0, LCD);
    let dot = |x: f32, on: bool| {
        if on {
            p.circle_filled(at(x, 90.0), 15.0, LCD);
        }
    };
    lab(60.0, "SPD");
    num(60.0, &f.spd.map_or("---".into(), |v| format!("{:03.0}", v)));
    dot(260.0, f.spd_dot);
    lab(430.0, "HDG");
    lab(560.0, "LAT");
    num(430.0, &f.hdg.map_or("---".into(), |v| format!("{:03.0}", v.rem_euclid(360.0))));
    dot(630.0, f.hdg_dot);
    text(p, at(900.0, 60.0), Align2::CENTER_CENTER, "HDG", 34.0, LCD);
    text(p, at(1010.0, 60.0), Align2::CENTER_CENTER, "V/S", 34.0, LCD);
    lab(1250.0, "ALT");
    num(1250.0, &format!("{:05.0}", f.alt));
    lab(1700.0, "V/S");
    num(1680.0, &f.vs.map_or("-----".into(), |v| format!("{:+05.0}", v)));
}

/// Czworokąt w kokpicie: środek, normalna ku pilotom, kierunek „w górę” obrazu, wymiary (m).
fn panel_quad(at: Vec3, n: Vec3, w: f32, h: f32, uv: [f32; 4], bright: f32, world: &glam::Mat4) -> Quad {
    let n = n.normalize();
    // „w prawo” dla pilota to −z
    let x = -Vec3::Z * w * 0.5;
    let y = x.normalize().cross(n).normalize() * -h * 0.5;
    let c = at + n * 0.0008;
    Quad { corners: [c - x + y, c + x + y, c + x - y, c - x - y].map(|q| world.transform_point3(q)), uv, bright }
}

/// Okienka FCU i zapalone lampki na panelach.
fn panels(p: &Painter, d: &Data, world: &glam::Mat4, out: &mut Vec<Quad>) {
    let f = d.ck.map_or_else(
        || Fcu { spd: (!d.air).then_some(100.0), spd_dot: d.air, hdg: None, hdg_dot: true, alt: if d.air { d.alt } else { 5000.0 }, vs: None, ap1: d.air && !d.pws.is_some_and(|a| a.ga), athr: d.air },
        |k| k.fcu,
    );
    fcu(p, &f);
    for l in Lamp::ALL {
        l.draw(p);
    }
    let br = Rect::from_min_max(pos2(BARO_R[0], BARO_R[1]), pos2(BARO_R[2], BARO_R[3]));
    p.rect_filled(br, 0.0, Color32::from_rgb(10, 9, 8));
    text(p, br.center(), Align2::CENTER_CENTER, if d.alt > 10000.0 { "Std" } else { "1013" }, 84.0, LCD);
    // punkt osłony na wysokości `y` (płyta FCU i EFIS)
    let g = |y: f32, z: f32| Vec3::new(-16.0412 - (y - 0.5442) * 0.294 / 0.956, y, z);
    let mut quad = |at: Vec3, n: Vec3, w: f32, h: f32, uv: [f32; 4]| out.push(panel_quad(at, n, w, h, uv, 1.0, world));
    quad(g(0.5641, 0.0003), cp::GLARE_N, 0.211, 0.0148, FCU_R);
    for s in [1.0f32, -1.0] {
        quad(g(0.5521, 0.2505 * s), cp::GLARE_N, 0.029, 0.0145, BARO_R);
    }
    let mut bar = |at: Vec3| quad(at, cp::GLARE_N, 0.0132, 0.0058, Lamp::Bars.rect());
    if f.ap1 {
        bar(Vec3::new(-16.0372, 0.5320, 0.0105));
    }
    if f.athr {
        bar(Vec3::new(-16.0307, 0.5115, 0.0001));
    }
    // włączony przycisk ARPT na panelu EFIS kapitana
    if d.ck.is_some_and(|k| k.arpt) {
        quad(Vec3::new(-16.0454, 0.5628, 0.1425), cp::GLARE_N, 0.0088, 0.0040, Lamp::Bars.rect());
    }
    let Some(k) = d.ck else { return };
    let blink = (d.time * 2.2).fract() < 0.6;
    if k.master_warn && blink {
        for s in [1.0f32, -1.0] {
            quad(Vec3::new(-16.0373, 0.5417, 0.3980 * s), cp::GLARE_N, 0.0195, 0.0195, Lamp::Warn.rect());
        }
    }
    if k.fire {
        quad(Vec3::new(-15.6622, -0.0777, 0.0316), cp::PED_N, 0.0183, 0.0091, Lamp::Fire.rect());
        quad(FIRE_FACE, cp::OVH_N, 0.052, 0.031, Lamp::FirePush.rect());
    }
    if k.squib {
        for z in [0.1426f32, 0.0493] {
            quad(Vec3::new(-15.3356, 1.1502, z), cp::OVH_N, 0.0183, 0.0091, Lamp::Squib.rect());
        }
    }
    if k.disch {
        quad(Vec3::new(-15.3446, 1.1466, 0.1426), cp::OVH_N, 0.0183, 0.0091, Lamp::Disch.rect());
    }
}

/// Lico przycisku ENG 1 FIRE pod klapką.
const FIRE_FACE: Vec3 = Vec3::new(-15.3594, 1.1352, 0.0957);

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
    let e = |k| app.live.e(k);
    use crate::lesson::EP;
    let mut d = data(&st, app.time as f32, e(EP::SdPage).round() as u32, e(EP::Wx).round().max(0.0) as u32, e(EP::Tilt));
    // laboratoria radaru: obraz z modelu pogody; przy podejściu przez uskok wiatru – dane podejścia na PFD
    if d.wx >= 3 {
        use crate::tl::TlMode;
        use crate::wx::WxMode;
        if d.wx == 4 && app.tab().tl == Some(TlMode::Wx(WxMode::Pws)) {
            let a = crate::wx::approach(app.tl.t, e(EP::PwsOn) > 0.5);
            d.pws = Some(a);
            d.ias = a.gs;
            d.alt = a.ac.alt;
            d.vs = a.vs;
            d.pitch = a.pitch;
            d.hdg = 270.0;
        }
        d.turb = e(EP::Wxt) > 0.5;
        d.range = if d.wx == 4 { 10.0 } else { e(EP::WRange).clamp(10.0, 160.0) };
        d.grid = model_grid(d.wx, d.turb, d.tilt, d.range, d.pws.as_ref());
    }
    // laboratoria elektryki: sieć z przebiegu; ekran bez prądu jest ciemny
    let mut power = [true; 6];
    if let Some(crate::tl::TlMode::Elec(m)) = app.tab().tl {
        let s = crate::el::state(m, crate::el::clock(m, app.tl.t));
        power = s.screens;
        d.elec = Some(s);
    }
    // laboratoria kokpitu: cały stan ekranów z przebiegu
    if let Some(crate::tl::TlMode::Ck(m)) = app.tab().tl {
        let s = ck::state(m, ck::clock(m, app.tl.t));
        d.ias = s.ias;
        d.alt = s.alt;
        d.vs = s.vs;
        d.hdg = s.hdg;
        d.pitch = s.pitch;
        d.bank = s.bank;
        (d.n1, d.n2, d.egt, d.ff) = (s.n1, s.n2, s.egt, s.ff);
        d.air = ck::flight(m);
        d.gear = if d.air { 1.0 } else { 0.0 };
        d.run = s.n2.iter().all(|n| *n > 50.0) || d.air;
        d.page = s.page;
        d.ck = Some(s);
    }
    let layer = egui::LayerId::new(egui::Order::Background, egui::Id::new("ekrany kokpitu A320"));
    let p = Painter::new(ctx.clone(), layer, Rect::from_min_size(Pos2::ZERO, vec2(ATLAS[0] as f32, ATLAS[1] as f32)));
    for f in [Fmt::Pfd, Fmt::Nd, Fmt::Ewd, Fmt::Sd] {
        draw(&p, f, &d);
    }
    let world = app.scene.nodes[node::WORLD as usize];
    let mut lamps = Vec::new();
    // bez prądu (laboratoria elektryki) okienka i lampki są ciemne
    if power[0] {
        panels(&p, &d, &world, &mut lamps);
    }
    let shapes: Vec<egui::epaint::ClippedShape> = ctx.graphics_mut(|g| {
        let l = g.entry(layer);
        let v = l.all_entries().cloned().collect();
        *l = Default::default();
        v
    });
    let prims = ctx.tessellate(shapes, 1.0);
    let mut quads: Vec<Quad> = LAYOUT
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let r = f.rect();
            Quad { corners: du_corners(i).map(|c: Vec3| world.transform_point3(c)), uv: [r.min.x, r.min.y, r.max.x, r.max.y], bright: if power[i] { 1.0 } else { 0.0 } }
        })
        .collect();
    quads.extend(lamps);
    Some((prims, quads))
}
