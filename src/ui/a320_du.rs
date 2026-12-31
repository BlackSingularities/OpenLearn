//! Ekrany kokpitu A320 malowane od zera: PFD (sztuczny horyzont, taśmy prędkości, wysokości i kursu,
//! tryby autopilota), ND (róża kursów w trybie ARC, trasa), E/WD (obroty N1, temperatura spalin, klapy, memo)
//! i SD (strona podwozia). Obraz idzie do atlasu, a atlas na szkła ekranów w scenie 3D.

use std::sync::Arc;

use eframe::egui::{self, pos2, vec2, Align2, Color32, Painter, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use crate::app::App;
use crate::ck::{self, Fcu, NdMode, Warn};
use crate::model::a320::{node, PlaneState};
use crate::model::a320_cockpit::{self as cp, du_corners};
use crate::render::screens::{Quad, ATLAS};

const S: f32 = 768.0;
const BG: Color32 = Color32::from_rgb(7, 8, 11);
const GREEN: Color32 = Color32::from_rgb(40, 226, 78);
const CYAN: Color32 = Color32::from_rgb(30, 200, 240);
const AMBER: Color32 = Color32::from_rgb(255, 168, 30);
const YELLOW: Color32 = Color32::from_rgb(255, 232, 40);
const WHITE: Color32 = Color32::from_rgb(236, 240, 244);
const RED: Color32 = Color32::from_rgb(255, 50, 40);
const MAGENTA: Color32 = Color32::from_rgb(255, 90, 235);
const GREY: Color32 = Color32::from_rgb(84, 92, 100);
const SKY: Color32 = Color32::from_rgb(62, 160, 232);
const EARTH: Color32 = Color32::from_rgb(158, 92, 40);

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

/// Kreskowe pismo wyświetlaczy Airbusa (ścięte narożniki): łamane na siatce 4 × 6, punkt = dwie cyfry (x, y w dół).
fn glyph(c: char) -> &'static str {
    match c {
        'A' => "0602204246 0444",
        'B' => "06003041423303 3344453606",
        'C' => "4130100105163645",
        'D' => "00062644422000",
        'E' => "40000646 0333",
        'F' => "400006 0333",
        'G' => "41301001051636454323",
        'H' => "0006 4046 0343",
        'I' => "2026",
        'J' => "4045361605",
        'K' => "0006 400346",
        'L' => "000646",
        'M' => "0600234046",
        'N' => "06004640",
        'O' => "103041453616050110",
        'P' => "06003041423303",
        'Q' => "103041453616050110 2446",
        'R' => "06003041423303 2346",
        'S' => "413010010213334445361605",
        'T' => "0040 2026",
        'U' => "000516364540",
        'V' => "002640",
        'W' => "0006234640",
        'X' => "0046 4006",
        'Y' => "002340 2326",
        'Z' => "00400646",
        '0' => "103041453616050110",
        '1' => "112026",
        '2' => "01103041420646",
        '3' => "01103041423313 334445361605",
        '4' => "36300444",
        '5' => "400002324345361605",
        '6' => "4130100105163645443313 1304",
        '7' => "004016",
        '8' => "103041423313020110 1304051636454433",
        '9' => "0516364541301001021333 3342",
        '-' | '–' | '−' => "0343",
        '+' => "0343 2125",
        '.' => "1626",
        ',' => "2517",
        ':' => "2122 2425",
        '/' => "0640",
        '°' => "2031221120",
        '%' => "0640 0010110100 3545463635",
        '(' => "30212536",
        ')' => "10212516",
        '=' => "0242 0444",
        '*' => "0145 4105 2026",
        '<' => "310335",
        '>' => "114315",
        '_' => "0646",
        '[' => "30101636",
        ']' => "10303616",
        'Δ' => "06204606",
        _ => "",
    }
}

fn text(p: &Painter, at: Pos2, align: Align2, s: &str, px: f32, c: Color32) {
    let (gw, gh, adv) = (px * 0.42, px * 0.70, px * 0.60);
    let n = s.chars().count() as f32;
    let size = vec2((n * adv - (adv - gw)).max(0.0), gh);
    let r = align.anchor_size(at, size);
    let w = Stroke::new((px * 0.095).max(0.8), c);
    for (i, ch) in s.chars().flat_map(char::to_uppercase).enumerate() {
        let o = r.min + vec2(i as f32 * adv, 0.0);
        for run in glyph(ch).split_whitespace() {
            let pts: Vec<Pos2> = run.as_bytes().chunks(2).map(|q| o + vec2((q[0] - b'0') as f32 / 4.0 * gw, (q[1] - b'0') as f32 / 6.0 * gh)).collect();
            if pts.len() > 2 && pts[0] == pts[pts.len() - 1] {
                p.add(Shape::closed_line(pts[1..].to_vec(), w));
            } else {
                p.add(Shape::line(pts, w));
            }
        }
    }
}

fn line(p: &Painter, a: Pos2, b: Pos2, w: f32, c: Color32) {
    p.line_segment([a, b], Stroke::new(w, c));
}

/* ------------------------------------------------------------------ PFD */

/// Środek horyzontu i skala pochylenia (px na stopień).
const HC: Pos2 = pos2(340.0, 388.0);
const PPD: f32 = 8.6;
const TAPE_H: f32 = 182.0;

/// Część wypukłego wielokąta po stronie `n` prostej przechodzącej przez `q`.
fn half_poly(poly: &[Pos2], q: Pos2, n: egui::Vec2) -> Vec<Pos2> {
    let side = |a: Pos2| (a - q).dot(n);
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (sa, sb) = (side(a), side(b));
        if sa >= 0.0 {
            out.push(a);
        }
        if (sa >= 0.0) != (sb >= 0.0) {
            out.push(a + (b - a) * (sa / (sa - sb)));
        }
    }
    out
}

/// Sztuczny horyzont: koło z prostymi bokami (jak na prawdziwym PFD), kreski pochylenia, skala przechylenia u góry.
fn attitude(p: &Painter, o: Pos2, d: &Data) {
    let c = o + HC.to_vec2();
    let (rad, hw) = (200.0f32, 166.0f32);
    let a0 = (hw / rad).acos();
    let mut ball = Vec::new();
    for s in [0.0f32, std::f32::consts::PI] {
        // górny i dolny łuk; boki powstają same z połączenia ich końców
        for i in 0..=28 {
            let a = s + a0 + (std::f32::consts::PI - 2.0 * a0) * i as f32 / 28.0;
            ball.push(c + vec2(a.cos(), -a.sin()) * rad);
        }
    }
    let (sb, cb) = (-d.bank.to_radians()).sin_cos();
    let rot = |x: f32, y: f32| c + vec2(x * cb - y * sb, x * sb + y * cb);
    let off = d.pitch * PPD;
    let up = vec2(sb, -cb);
    p.add(Shape::convex_polygon(ball.clone(), EARTH, Stroke::NONE));
    let sky = half_poly(&ball, rot(0.0, off), up);
    if sky.len() > 2 {
        p.add(Shape::convex_polygon(sky, SKY, Stroke::NONE));
    }
    // linia horyzontu i kreski co 2,5°, przycięte do środkowej części kuli
    let inside = |q: Pos2| (q.x - c.x).abs() < hw && (q - c).length() < rad;
    let hor: Vec<Pos2> = (-60..=60).map(|i| rot(i as f32 * 4.0, off)).filter(|q| inside(*q)).collect();
    if hor.len() > 1 {
        line(p, hor[0], hor[hor.len() - 1], 3.0, WHITE);
    }
    for k in -32..=32i32 {
        let deg = k as f32 * 2.5;
        let y = off - deg * PPD;
        if k == 0 || y.abs() > 128.0 {
            continue;
        }
        let w = if k % 4 == 0 { 46.0 } else if k % 2 == 0 { 24.0 } else { 11.0 };
        line(p, rot(-w, y), rot(w, y), 2.4, WHITE);
        if k % 4 == 0 {
            let s = format!("{}", deg.abs() as i32);
            text(p, rot(-w - 26.0, y), Align2::CENTER_CENTER, &s, 25.0, WHITE);
            text(p, rot(w + 26.0, y), Align2::CENTER_CENTER, &s, 25.0, WHITE);
        }
    }
    // skala przechylenia: ramki 10° i 20°, dłuższe kreski 30° i 45°, zielone znaki ograniczenia 67°
    for a in [-45.0f32, -30.0, -20.0, -10.0, 10.0, 20.0, 30.0, 45.0] {
        let t = (a - 90.0).to_radians();
        let (u, n) = (vec2(t.cos(), t.sin()), vec2(-t.sin(), t.cos()));
        if a.abs() < 25.0 {
            p.add(Shape::line(vec![c + u * rad - n * 5.0, c + u * (rad + 13.0) - n * 5.0, c + u * (rad + 13.0) + n * 5.0, c + u * rad + n * 5.0], Stroke::new(2.4_f32, WHITE)));
        } else {
            line(p, c + u * rad, c + u * (rad + if a.abs() < 31.0 { 22.0 } else { 14.0 }), 2.6, WHITE);
        }
    }
    for a in [-67.0f32, 67.0] {
        let t = (a - 90.0).to_radians();
        let (u, n) = (vec2(t.cos(), t.sin()), vec2(-t.sin(), t.cos()));
        for k in [-4.0f32, 4.0] {
            line(p, c + u * (rad - 4.0) + n * k, c + u * (rad + 14.0) + n * k, 2.4, GREEN);
        }
    }
    // stały trójkąt u góry, pod nim wskaźnik przechylenia z belką ślizgu
    let top = c + vec2(0.0, -rad);
    p.add(Shape::closed_line(vec![top, top + vec2(-12.0, -18.0), top + vec2(12.0, -18.0)], Stroke::new(3.0_f32, YELLOW)));
    let q = |x: f32, y: f32| rot(x, -rad + y);
    p.add(Shape::closed_line(vec![q(0.0, 3.0), q(-13.0, 22.0), q(13.0, 22.0)], Stroke::new(3.0_f32, YELLOW)));
    p.add(Shape::closed_line(vec![q(-16.0, 26.0), q(16.0, 26.0), q(20.0, 34.0), q(-20.0, 34.0)], Stroke::new(3.0_f32, YELLOW)));
    // białe narożniki pola wskazań
    for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let k = c + vec2(sx * 122.0, sy * 118.0);
        p.add(Shape::line(vec![k - vec2(sx * 26.0, 0.0), k, k - vec2(0.0, sy * 22.0)], Stroke::new(2.0_f32, WHITE)));
    }
    // zielony krzyż dyrektora lotu
    if d.air {
        line(p, c + vec2(-62.0, 0.0), c + vec2(62.0, 0.0), 3.4, GREEN);
        line(p, c + vec2(0.0, -62.0), c + vec2(0.0, 62.0), 3.4, GREEN);
    }
    // symbol samolotu: czarne „skrzydła” w żółtej obwódce i kwadrat w środku
    for s in [-1.0f32, 1.0] {
        let bx = |x0: f32, y0: f32, x1: f32, y1: f32| {
            let r = Rect::from_two_pos(c + vec2(s * x0, y0), c + vec2(s * x1, y1));
            p.rect_filled(r, 0.0, BG);
        };
        bx(76.0, -5.0, 146.0, 5.0);
        bx(76.0, -5.0, 88.0, 24.0);
        p.add(Shape::closed_line(
            vec![c + vec2(s * 146.0, -6.0), c + vec2(s * 75.0, -6.0), c + vec2(s * 75.0, 25.0), c + vec2(s * 89.0, 25.0), c + vec2(s * 89.0, 6.0), c + vec2(s * 146.0, 6.0)],
            Stroke::new(3.0_f32, YELLOW),
        ));
    }
    let sq = Rect::from_center_size(c, vec2(12.0, 12.0));
    p.rect_filled(sq, 0.0, BG);
    p.rect_stroke(sq, 0.0, Stroke::new(3.0_f32, YELLOW), egui::StrokeKind::Middle);
}

fn pfd(p: &Painter, r: Rect, d: &Data) {
    let o = r.min;
    let at = |x: f32, y: f32| o + vec2(x, y);
    attitude(p, o, d);
    let c = o + HC.to_vec2();
    let tri = |x: f32, y: f32, s: f32, w: f32, h: f32, col: Color32, fill: bool| {
        let v = vec![pos2(x, y), pos2(x + s * w, y - h), pos2(x + s * w, y + h)];
        p.add(if fill { Shape::convex_polygon(v, col, Stroke::NONE) } else { Shape::closed_line(v, Stroke::new(3.2_f32, col)) });
    };

    // taśma prędkości
    let sr = Rect::from_min_max(at(26.0, c.y - o.y - TAPE_H), at(112.0, c.y - o.y + TAPE_H));
    p.rect_filled(sr, 0.0, GREY);
    let sp = p.with_clip_rect(sr);
    let kpx = 4.35;
    let base = d.ias.max(30.0);
    let mut v = ((base - 45.0) / 10.0).floor() * 10.0;
    while v < base + 45.0 {
        if v >= 30.0 {
            let y = c.y - (v - base) * kpx;
            line(&sp, pos2(sr.right() - 13.0, y), pos2(sr.right(), y), 2.4, WHITE);
            if (v as i32) % 20 == 0 {
                text(&sp, pos2(sr.right() - 19.0, y), Align2::RIGHT_CENTER, &format!("{:03}", v as i32), 33.0, WHITE);
            }
        }
        v += 10.0;
    }
    line(p, sr.left_top(), pos2(sr.right() + 18.0, sr.top()), 2.6, WHITE);
    line(p, sr.left_bottom(), pos2(sr.right() + 18.0, sr.bottom()), 2.6, WHITE);
    line(p, sr.right_top(), sr.right_bottom(), 2.6, WHITE);
    if d.air {
        // granice prędkości: bursztynowa belka najmniejszej, czerwono-czarna taśma największej
        let f = d.flaps.clamp(0.0, 1.0);
        let (lo, hi) = (200.0 - 72.0 * f, if f > 0.05 { 230.0 - 53.0 * f } else { 350.0 });
        let sq = p.with_clip_rect(Rect::from_min_max(sr.right_top(), pos2(sr.right() + 18.0, sr.bottom())));
        let y = c.y - (lo - base) * kpx;
        sq.add(Shape::line(vec![pos2(sr.right() + 1.0, y), pos2(sr.right() + 8.0, y), pos2(sr.right() + 8.0, sr.bottom() + 9.0)], Stroke::new(3.0_f32, AMBER)));
        let y = c.y - (hi - base) * kpx;
        let mut k = 0.0;
        while y - k > sr.top() - 12.0 {
            sq.rect_filled(Rect::from_min_max(pos2(sr.right() + 2.0, y - k - 9.0), pos2(sr.right() + 12.0, y - k)), 0.0, RED);
            k += 18.0;
        }
    }
    line(p, pos2(sr.left() - 14.0, c.y), pos2(sr.left() + 8.0, c.y), 4.0, YELLOW);
    tri(sr.right() - 2.0, c.y, 1.0, 20.0, 9.0, YELLOW, true);

    // taśma wysokości: wartość w ramce, dziesiątki na przewijanym bębenku
    let hr = Rect::from_min_max(at(548.0, c.y - o.y - TAPE_H), at(606.0, c.y - o.y + TAPE_H));
    p.rect_filled(hr, 0.0, GREY);
    let hp = p.with_clip_rect(Rect::from_min_max(hr.min - vec2(26.0, 0.0), hr.max));
    let fpx = 0.33;
    let mut h = ((d.alt - 600.0) / 100.0).floor() * 100.0;
    while h < d.alt + 600.0 {
        let y = c.y - (h - d.alt) * fpx;
        line(&hp, pos2(hr.right() - 10.0, y), pos2(hr.right(), y), 2.4, WHITE);
        if (h as i32) % 500 == 0 {
            text(&hp, pos2(hr.left() - 4.0, y), Align2::LEFT_CENTER, &format!("{:03}", (h / 100.0).abs() as i32), 31.0, WHITE);
            line(&hp, pos2(hr.left() - 20.0, y - 8.0), pos2(hr.left() - 10.0, y), 2.4, WHITE);
            line(&hp, pos2(hr.left() - 20.0, y + 8.0), pos2(hr.left() - 10.0, y), 2.4, WHITE);
        }
        h += 100.0;
    }
    line(p, hr.left_top(), pos2(hr.right() + 26.0, hr.top()), 2.6, WHITE);
    line(p, hr.left_bottom(), pos2(hr.right() + 26.0, hr.bottom()), 2.6, WHITE);
    line(p, hr.right_top(), hr.right_bottom(), 2.6, WHITE);
    // blisko ziemi: czerwona wstęga od poziomu gruntu w dół
    let agl = d.pws.map(|a| a.ac.alt).or((!d.air).then_some(0.0));
    if let Some(g) = agl {
        let y = c.y + g * fpx;
        if y < hr.bottom() {
            p.rect_filled(Rect::from_min_max(pos2(hr.right() + 2.0, y), pos2(hr.right() + 13.0, hr.bottom())), 0.0, RED);
        }
        text(p, c + vec2(0.0, 174.0), Align2::CENTER_CENTER, &format!("{}", g.round() as i32), 34.0, GREEN);
    }
    let (bl, bm, br) = (hr.left() - 2.0, hr.right() + 2.0, hr.right() + 46.0);
    let frame = vec![pos2(bl, c.y - 23.0), pos2(bm, c.y - 23.0), pos2(bm, c.y - 42.0), pos2(br, c.y - 42.0), pos2(br, c.y + 42.0), pos2(bm, c.y + 42.0), pos2(bm, c.y + 23.0), pos2(bl, c.y + 23.0)];
    p.rect_filled(Rect::from_min_max(pos2(bl, c.y - 23.0), pos2(bm, c.y + 23.0)), 0.0, BG);
    p.rect_filled(Rect::from_min_max(pos2(bm, c.y - 42.0), pos2(br, c.y + 42.0)), 0.0, BG);
    let alt = d.alt.max(0.0);
    text(p, pos2(bm - 4.0, c.y), Align2::RIGHT_CENTER, &format!("{:3}", (alt / 100.0) as i32), 36.0, GREEN);
    let dp = p.with_clip_rect(Rect::from_min_max(pos2(bm, c.y - 41.0), pos2(br, c.y + 41.0)));
    let t0 = (alt / 20.0).floor() as i32;
    for k in -2..=2 {
        let y = c.y - ((t0 + k) as f32 * 20.0 - alt) * 1.55;
        text(&dp, pos2((bm + br) / 2.0, y), Align2::CENTER_CENTER, &format!("{:02}", ((t0 + k) * 20).rem_euclid(100)), 30.0, GREEN);
    }
    p.add(Shape::closed_line(frame, Stroke::new(3.0_f32, YELLOW)));
    // ciśnienie odniesienia pod taśmą
    if d.alt > 10000.0 {
        let sb = Rect::from_center_size(at(612.0, 612.0), vec2(86.0, 38.0));
        p.rect_stroke(sb, 0.0, Stroke::new(2.6_f32, YELLOW), egui::StrokeKind::Middle);
        text(p, sb.center(), Align2::CENTER_CENTER, "STD", 32.0, CYAN);
    } else {
        text(p, at(538.0, 612.0), Align2::LEFT_CENTER, "QNH", 27.0, WHITE);
        text(p, at(596.0, 612.0), Align2::LEFT_CENTER, "1013", 27.0, CYAN);
    }

    // prędkość pionowa: szare tło ze ściętymi rogami i zielona wskazówka
    let vx = 680.0 + o.x;
    p.add(Shape::convex_polygon(vec![pos2(vx, c.y - 196.0), pos2(vx + 28.0, c.y - 196.0), pos2(vx + 50.0, c.y - 110.0), pos2(vx + 50.0, c.y + 110.0), pos2(vx + 28.0, c.y + 196.0), pos2(vx, c.y + 196.0)], GREY, Stroke::NONE));
    let vy = |f: f32| {
        let a = f.abs() / 1000.0;
        let y = if a < 1.0 { a * 95.0 } else if a < 2.0 { 95.0 + (a - 1.0) * 45.0 } else { 140.0 + (a.min(6.0) - 2.0) * 10.0 };
        -y * f.signum()
    };
    for (f, s) in [(500.0f32, ""), (1000.0, "1"), (1500.0, ""), (2000.0, "2"), (6000.0, "6")] {
        for g in [-1.0f32, 1.0] {
            let y = c.y + vy(f * g);
            line(p, pos2(vx + 20.0, y), pos2(vx + 30.0, y), 2.4, WHITE);
            text(p, pos2(vx + 12.0, y), Align2::RIGHT_CENTER, s, 24.0, WHITE);
        }
    }
    line(p, pos2(vx - 6.0, c.y), pos2(vx + 20.0, c.y), 4.0, YELLOW);
    let y = c.y + vy(d.vs);
    let root = pos2(vx + 78.0, c.y + (y - c.y) * 0.35);
    p.with_clip_rect(Rect::from_min_max(pos2(vx, c.y - 200.0), pos2(vx + 50.0, c.y + 200.0))).line_segment([root, pos2(vx + 22.0, y)], Stroke::new(4.5_f32, GREEN));
    if d.vs.abs() > 200.0 {
        let q = pos2(vx + 27.0, y + if d.vs > 0.0 { -17.0 } else { 17.0 });
        p.rect_filled(Rect::from_center_size(q, vec2(42.0, 25.0)), 0.0, BG);
        text(p, q, Align2::CENTER_CENTER, &format!("{:02}", (d.vs.abs() / 100.0).round() as i32), 25.0, GREEN);
    }

    // taśma kursu
    let kr = Rect::from_min_max(at(190.0, 672.0), at(490.0, 728.0));
    p.rect_filled(kr, 0.0, GREY);
    let kp = p.with_clip_rect(kr);
    let dpx = 6.25;
    let mut k = ((d.hdg - 25.0) / 5.0).floor() * 5.0;
    while k < d.hdg + 27.0 {
        let x = c.x + (k - d.hdg) * dpx;
        let i = k.rem_euclid(360.0) as i32;
        line(&kp, pos2(x, kr.top()), pos2(x, kr.top() + if i % 10 == 0 { 15.0 } else { 9.0 }), 2.4, WHITE);
        if i % 10 == 0 {
            text(&kp, pos2(x, kr.top() + 34.0), Align2::CENTER_CENTER, &format!("{}", i / 10), if i % 30 == 0 { 33.0 } else { 27.0 }, WHITE);
        }
        k += 5.0;
    }
    p.add(Shape::line(vec![kr.left_bottom(), kr.left_top(), kr.right_top(), kr.right_bottom()], Stroke::new(2.6_f32, WHITE)));
    line(p, pos2(c.x, kr.top() - 26.0), pos2(c.x, kr.top() + 6.0), 5.0, YELLOW);
    let gd = pos2(c.x, kr.top() + 10.0);
    p.add(Shape::closed_line(vec![gd + vec2(0.0, -10.0), gd + vec2(7.0, 0.0), gd + vec2(0.0, 10.0), gd + vec2(-7.0, 0.0)], Stroke::new(2.6_f32, GREEN)));

    // cele autopilota: trójkąt prędkości (różowy – wybiera komputer, niebieski – pilot), wysokość, znacznik kursu
    if let Some(k) = &d.ck {
        if d.air {
            let f = &k.fcu;
            let (v, col) = match f.spd {
                Some(v) if !f.spd_dot => (v, CYAN),
                _ => (280.0, MAGENTA),
            };
            let y = (c.y - (v - base) * kpx).clamp(sr.top(), sr.bottom());
            tri(sr.right() + 4.0, y, 1.0, 24.0, 13.0, col, false);
            text(p, pos2(sr.left() + 4.0, sr.bottom() + 28.0), Align2::LEFT_CENTER, &format!(".{:02.0}", ck::tas(d.ias, d.alt) / 5.95), 34.0, GREEN);
            if (f.alt - d.alt).abs() < 520.0 {
                let y = c.y - (f.alt - d.alt) * fpx;
                let x = hr.left() - 8.0;
                p.add(Shape::line(vec![pos2(x + 10.0, y - 36.0), pos2(x, y - 36.0), pos2(x, y - 10.0), pos2(x + 10.0, y), pos2(x, y + 10.0), pos2(x, y + 36.0), pos2(x + 10.0, y + 36.0)], Stroke::new(3.0_f32, CYAN)));
            } else {
                let y = if f.alt > d.alt { hr.top() - 18.0 } else { hr.bottom() + 16.0 };
                text(p, pos2(hr.center().x, y), Align2::CENTER_CENTER, &format!("FL{:03}", (f.alt / 100.0) as i32), 29.0, CYAN);
            }
            if let (Some(h), false) = (f.hdg, f.hdg_dot) {
                let x = c.x + ck::turn(d.hdg, h) * dpx;
                if (x - c.x).abs() < 148.0 {
                    let q = pos2(x, kr.top());
                    p.add(Shape::closed_line(vec![q, q + vec2(-11.0, -20.0), q + vec2(11.0, -20.0)], Stroke::new(3.0_f32, CYAN)));
                } else {
                    let right = x > c.x;
                    text(p, pos2(if right { kr.right() } else { kr.left() }, kr.top() - 16.0), if right { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER }, &format!("{:03}", h as i32), 28.0, CYAN);
                }
            }
        }
    }

    // tryby (FMA) – pięć kolumn u góry
    for x in FMA_X {
        line(p, at(x, 18.0), at(x, 122.0), 2.6, WHITE);
    }
    if let Some(k) = &d.ck {
        fma(p, o, d, k);
        return;
    }
    let (thr, vert, lat) = if let Some(a) = d.pws { if a.ga { ("", "SRS", "GA TRK") } else { ("SPEED", "G/S", "LOC") } } else if d.air { ("SPEED", "ALT", "NAV") } else if d.run && d.n1[0] > 70.0 { ("", "SRS", "RWY") } else { ("", "", "") };
    let col = |i: usize, row: f32, s: &str, c: Color32| text(p, at(FMA_C[i], 34.0 + row * 36.0), Align2::CENTER_CENTER, s, 30.0, c);
    col(0, 0.0, thr, GREEN);
    if (!d.air && d.run && d.n1[0] > 70.0) || d.pws.is_some_and(|a| a.ga) {
        p.rect_stroke(Rect::from_center_size(at(FMA_C[0], 52.0), vec2(108.0, 72.0)), 0.0, Stroke::new(2.6_f32, WHITE), egui::StrokeKind::Middle);
        col(0, 0.0, "MAN", WHITE);
        col(0, 1.0, "TOGA", WHITE);
    }
    col(1, 0.0, vert, GREEN);
    col(2, 0.0, lat, GREEN);
    if d.pws.is_some_and(|a| !a.ga) {
        col(3, 0.0, "CAT 3", WHITE);
        col(3, 1.0, "DUAL", WHITE);
    }
    col(4, 0.0, if d.air && !d.pws.is_some_and(|a| a.ga) { "AP1" } else { "" }, WHITE);
    col(4, 1.0, "1 FD 2", WHITE);
    col(4, 2.0, "A/THR", if d.air { WHITE } else { CYAN });
    // uskok wiatru: ostrzeżenie radaru (W/S AHEAD) albo alarm z czujników samolotu (WINDSHEAR) w polu horyzontu
    if let Some(a) = d.pws {
        let (s, col) = if a.react { ("WINDSHEAR", RED) } else if a.ws == 2 || a.ga { ("W/S AHEAD", RED) } else if a.ws == 1 { ("W/S AHEAD", AMBER) } else { ("", WHITE) };
        if !s.is_empty() && (a.ws == 1 || (d.time * 2.5).fract() < 0.75) {
            let q = c + vec2(0.0, 112.0);
            p.rect_filled(Rect::from_center_size(q, vec2(230.0, 46.0)), 0.0, BG);
            text(p, q, Align2::CENTER_CENTER, s, 38.0, col);
        }
    }
}

/// Pasek trybów: kreski między kolumnami i środki kolumn.
const FMA_X: [f32; 4] = [152.0, 306.0, 452.0, 604.0];
const FMA_C: [f32; 5] = [80.0, 229.0, 379.0, 528.0, 684.0];

/// Pasek trybów (FMA) w laboratoriach kokpitu: zielone – działa, niebieskie – czeka.
fn fma(p: &Painter, o: Pos2, d: &Data, k: &ck::State) {
    let c = |i: usize, row: f32, s: &str, col: Color32| text(p, o + vec2(FMA_C[i], 34.0 + row * 36.0), Align2::CENTER_CENTER, s, 30.0, col);
    if !d.air {
        c(4, 1.0, "1 FD 2", WHITE);
        return;
    }
    let f = &k.fma;
    c(0, 0.0, f.thr, if f.thr == "THR MCT" { WHITE } else { GREEN });
    c(1, 0.0, f.vert, GREEN);
    c(1, 1.0, f.vert_arm, CYAN);
    c(2, 0.0, f.lat, GREEN);
    c(2, 1.0, f.lat_arm, CYAN);
    c(4, 0.0, if k.fcu.ap1 { "AP1" } else { "" }, WHITE);
    c(4, 1.0, "1 FD 2", WHITE);
    c(4, 2.0, "A/THR", WHITE);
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
    } else if !arc {
        let half = 180.0;
        p.add(Shape::line(ring(rad, half), Stroke::new(2.5_f32, WHITE)));
        p.extend(Shape::dashed_line(&ring(rad * 0.5, half), Stroke::new(2.2_f32, WHITE), 11.0, 10.0));
        for i in 0..72 {
            let deg = i as f32 * 5.0;
            let rel = ck::turn(k.hdg, deg);
            if rel.abs() > half {
                continue;
            }
            let v = dir(rel);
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
    vor(p, o);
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
            own_ship(p, s, dir(k.hdg));
        }
    } else if arc {
        arc_rose(p, c, rad, k.hdg, k.range);
    } else {
        line(p, c + vec2(0.0, -rad - 22.0), c + vec2(0.0, -rad + 12.0), 5.0, YELLOW);
        own_ship(p, c, vec2(0.0, -1.0));
    }
    let tas = ck::tas(k.ias, k.alt);
    let wind = 15.0 * ((250.0 - k.hdg).to_radians()).cos();
    let (q, name) = ck::ROUTE[(k.leg + 1).min(ck::ROUTE.len() - 1)];
    let v = q - k.pos;
    nd_head(p, o, (tas - wind).max(0.0), tas, k.hdg, name, ck::course(v), v.length());
}

/// Nagłówek ND: prędkość względem ziemi (GS) i powietrza (TAS), wiatr ze strzałką; po prawej następny punkt,
/// kurs do niego, odległość i godzina przelotu.
#[allow(clippy::too_many_arguments)]
fn nd_head(p: &Painter, o: Pos2, gs: f32, tas: f32, hdg: f32, name: &str, crs: f32, dist: f32) {
    let at = |x: f32, y: f32| o + vec2(x, y);
    text(p, at(24.0, 28.0), Align2::LEFT_CENTER, "GS", 24.0, WHITE);
    text(p, at(56.0, 27.0), Align2::LEFT_CENTER, &format!("{gs:.0}"), 32.0, GREEN);
    text(p, at(124.0, 28.0), Align2::LEFT_CENTER, "TAS", 24.0, WHITE);
    text(p, at(172.0, 27.0), Align2::LEFT_CENTER, &format!("{tas:.0}"), 32.0, GREEN);
    text(p, at(24.0, 62.0), Align2::LEFT_CENTER, "250", 30.0, GREEN);
    text(p, at(80.0, 62.0), Align2::LEFT_CENTER, "/", 28.0, WHITE);
    text(p, at(98.0, 62.0), Align2::LEFT_CENTER, "15", 30.0, GREEN);
    // strzałka wiatru: kierunek względem nosa samolotu
    let a = (250.0 - hdg + 180.0 - 90.0f32).to_radians();
    let (u, n) = (vec2(a.cos(), a.sin()), vec2(-a.sin(), a.cos()));
    let q = at(34.0, 104.0);
    line(p, q - u * 20.0, q + u * 20.0, 2.8, GREEN);
    p.add(Shape::line(vec![q + u * 8.0 + n * 8.0, q + u * 20.0, q + u * 8.0 - n * 8.0], Stroke::new(2.8_f32, GREEN)));
    text(p, at(664.0, 27.0), Align2::RIGHT_CENTER, name, 30.0, WHITE);
    text(p, at(744.0, 27.0), Align2::RIGHT_CENTER, &format!("{crs:03.0}°"), 30.0, GREEN);
    text(p, at(712.0, 62.0), Align2::RIGHT_CENTER, &if dist < 20.0 { format!("{dist:.1}") } else { format!("{dist:.0}") }, 30.0, GREEN);
    text(p, at(750.0, 63.0), Align2::RIGHT_CENTER, "NM", 24.0, CYAN);
    let t = 12 * 60 + (dist / gs.max(60.0) * 60.0) as i32;
    text(p, at(750.0, 97.0), Align2::RIGHT_CENTER, &format!("{:02}:{:02}", t / 60, t % 60), 30.0, GREEN);
}

/// Łuk róży kursów (ARC): podziałka na zewnątrz łuku, większe cyfry co 30°, przerywane pierścienie zasięgu
/// z niebieskimi odległościami, żółty samolot i kreska kursu.
fn arc_rose(p: &Painter, c: Pos2, rad: f32, hdg: f32, nm: f32) {
    let dir = |deg: f32| {
        let a = (deg - 90.0).to_radians();
        vec2(a.cos(), a.sin())
    };
    let ring = |r: f32, half: f32| -> Vec<Pos2> { (0..=72).map(|i| c + dir(-half + i as f32 * half / 36.0) * r).collect() };
    p.add(Shape::line(ring(rad, 50.0), Stroke::new(2.6_f32, WHITE)));
    for f in [0.25f32, 0.5, 0.75] {
        p.extend(Shape::dashed_line(&ring(rad * f, if f < 0.3 { 80.0 } else { 60.0 }), Stroke::new(2.2_f32, WHITE), 11.0, 10.0));
        if f > 0.3 {
            let v = nm * f;
            let s = if v.fract() > 0.01 { format!("{v:.1}") } else { format!("{v:.0}") };
            for a in [-62.0f32, 62.0] {
                text(p, c + dir(a) * rad * f + vec2(a.signum() * 6.0, 16.0), Align2::CENTER_CENTER, &s, 25.0, CYAN);
            }
        }
    }
    for i in 0..72 {
        let rel = ck::turn(hdg, i as f32 * 5.0);
        if rel.abs() > 50.0 {
            continue;
        }
        let v = dir(rel);
        line(p, c + v * rad, c + v * (rad + if i % 2 == 0 { 17.0 } else { 9.0 }), 2.6, WHITE);
        if i % 2 == 0 {
            text(p, c + v * (rad + 33.0), Align2::CENTER_CENTER, &format!("{}", i / 2), if i % 6 == 0 { 35.0 } else { 26.0 }, WHITE);
        }
    }
    line(p, c + vec2(0.0, -rad - 16.0), c + vec2(0.0, -rad + 16.0), 5.0, YELLOW);
    // zielony romb: tor lotu
    let g = c + vec2(0.0, -rad + 26.0);
    p.add(Shape::closed_line(vec![g + vec2(0.0, -11.0), g + vec2(7.0, 0.0), g + vec2(0.0, 11.0), g + vec2(-7.0, 0.0)], Stroke::new(2.6_f32, GREEN)));
    own_ship(p, c, vec2(0.0, -1.0));
}

/// Żółty symbol naszego samolotu na ND, skierowany w stronę `f`.
fn own_ship(p: &Painter, c: Pos2, f: egui::Vec2) {
    let n = vec2(-f.y, f.x);
    line(p, c + f * 24.0, c - f * 34.0, 5.0, YELLOW);
    line(p, c - n * 34.0, c + n * 34.0, 5.0, YELLOW);
    line(p, c - f * 30.0 - n * 13.0, c - f * 30.0 + n * 13.0, 5.0, YELLOW);
}

/// Radiolatarnie VOR 1 i VOR 2 w dolnych rogach.
fn vor(p: &Painter, o: Pos2) {
    for (x, n, id, al, s) in [(16.0f32, "VOR1", "WAR", Align2::LEFT_CENTER, 1.0f32), (752.0, "VOR2", "GRU", Align2::RIGHT_CENTER, -1.0)] {
        let q = o + vec2(x, 0.0);
        text(p, q + vec2(s * 24.0, 676.0), al, n, 25.0, WHITE);
        text(p, q + vec2(s * 24.0, 706.0), al, id, 25.0, WHITE);
        text(p, q + vec2(if s > 0.0 { 24.0 } else { -60.0 }, 736.0), al, if s > 0.0 { "24.0" } else { "61.5" }, 25.0, GREEN);
        text(p, q + vec2(if s > 0.0 { 96.0 } else { -24.0 }, 737.0), al, "NM", 20.0, CYAN);
        let a = q + vec2(s * 9.0, 662.0);
        line(p, a, a + vec2(0.0, 30.0), 2.4, WHITE);
        p.add(Shape::closed_line(vec![a, a + vec2(-7.0, 13.0), a + vec2(7.0, 13.0)], Stroke::new(2.4_f32, WHITE)));
    }
}

fn nd(p: &Painter, r: Rect, d: &Data) {
    let o = r.min;
    if let Some(k) = &d.ck {
        nd_map(p, o, k);
        return;
    }
    let c = o + vec2(384.0, 610.0);
    let rad = 470.0;
    if let Some(g) = &d.grid {
        model_weather(p, c, rad, g);
    } else if d.wx > 0 {
        weather(p, c, rad, d);
    }
    vor(p, o);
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
        if dist > 1.0 {
            // punkt za krawędzią łuku: tylko linia do brzegu
            let a = (b - d.hdg - 90.0).to_radians();
            line(p, prev, c + vec2(a.cos(), a.sin()) * rad * 0.985, 3.0, GREEN);
            break;
        }
        let a = (b - d.hdg - 90.0).to_radians();
        let q = c + vec2(a.cos(), a.sin()) * rad * dist;
        line(p, prev, q, 3.0, GREEN);
        let dm = 10.0;
        p.add(Shape::closed_line(vec![q + vec2(0.0, -dm), q + vec2(dm, 0.0), q + vec2(0.0, dm), q + vec2(-dm, 0.0)], Stroke::new(2.8_f32, if prev == c { WHITE } else { GREEN })));
        text(p, q + vec2(16.0, -12.0), Align2::LEFT_BOTTOM, name, 26.0, if prev == c { WHITE } else { GREEN });
        prev = q;
    }
    arc_rose(p, c, rad, d.hdg, d.range);
    let (next, crs, dist) = match d.pws {
        Some(a) => ("RW27", 270.0, (1800.0 / 318.0 - a.ac.y).max(0.0)),
        None => ("LOMRA", 280.0, 14.0),
    };
    nd_head(p, o, d.ias * 1.05, d.ias * 1.08, d.hdg, next, crs, dist);
    if d.grid.is_some() && d.wx == 3 {
        text(p, o + vec2(752.0, 560.0), Align2::RIGHT_CENTER, if d.pws.is_none() && d.turb { "WX+T" } else { "WX" }, 25.0, CYAN);
    }
    if d.wx > 0 {
        text(p, o + vec2(752.0, 594.0), Align2::RIGHT_CENTER, "TILT", 25.0, CYAN);
        text(p, o + vec2(752.0, 626.0), Align2::RIGHT_CENTER, &format!("{:+.1}°", d.tilt), 27.0, CYAN);
    }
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

/// Zegar silnika: łuk z cyframi podziałki, czerwony koniec, bursztynowa kreska granicy, wskazówka od połowy
/// promienia i wartość w ramce pod nią.
struct Dial<'a> {
    c: Pos2,
    rad: f32,
    /// Łuk od – do (° od osi x, w górę) i wartość jako ułamek łuku.
    arc: (f32, f32),
    frac: f32,
    red: f32,
    amber: Option<f32>,
    marks: &'a [(f32, &'a str)],
}

impl Dial<'_> {
    fn dir(&self, f: f32) -> egui::Vec2 {
        let a = (self.arc.0 + (self.arc.1 - self.arc.0) * f).to_radians();
        vec2(a.cos(), -a.sin())
    }
    fn draw(&self, p: &Painter, col: Color32) {
        let seg = |a: f32, b: f32, c: Color32, w: f32| {
            p.add(Shape::line((0..=30).map(|i| self.c + self.dir(a + (b - a) * i as f32 / 30.0) * self.rad).collect(), Stroke::new(w, c)));
        };
        seg(0.0, self.red, WHITE, 3.0);
        if self.red < 1.0 {
            seg(self.red, 1.0, RED, 4.5);
        }
        for (f, s) in self.marks {
            let u = self.dir(*f);
            line(p, self.c + u * self.rad, self.c + u * (self.rad - 10.0), 2.6, WHITE);
            text(p, self.c + u * (self.rad - 25.0), Align2::CENTER_CENTER, s, 23.0, WHITE);
        }
        if let Some(f) = self.amber {
            let u = self.dir(f);
            line(p, self.c + u * (self.rad - 2.0), self.c + u * (self.rad + 13.0), 6.0, AMBER);
        }
        let u = self.dir(self.frac.clamp(0.0, 1.0));
        line(p, self.c + u * self.rad * 0.35, self.c + u * (self.rad + 9.0), 4.0, col);
    }
}

/// Liczba z mniejszą cyfrą po kropce (jak N1, N2 na prawdziwym ekranie), dosunięta do prawej.
fn decimal(p: &Painter, right: Pos2, v: f32, px: f32, c: Color32) {
    let s = format!("{v:.1}");
    let (a, b) = s.split_at(s.len() - 1);
    text(p, right, Align2::RIGHT_BOTTOM, b, px * 0.78, c);
    text(p, right - vec2(px * 0.44, 0.0), Align2::RIGHT_BOTTOM, a, px, c);
}

/// Krótkie skośne kreski od podpisu w środku do wartości silników 1 i 2.
fn wings(p: &Painter, c: Pos2, dx: f32, len: f32) {
    for s in [-1.0f32, 1.0] {
        line(p, c + vec2(s * dx, 0.0), c + vec2(s * (dx + len), 9.0), 2.6, WHITE);
    }
}

/// Środki zegarów silnika 1 i 2 oraz kolumna podpisów na E/WD.
const EX: [f32; 2] = [218.0, 526.0];
const EM: f32 = 372.0;

fn ewd(p: &Painter, r: Rect, d: &Data) {
    let o = r.min;
    let at = |x: f32, y: f32| o + vec2(x, y);
    for (i, x) in EX.into_iter().enumerate() {
        let n1 = d.n1[i];
        let c = at(x, 122.0);
        Dial { c, rad: 74.0, arc: (205.0, 0.0), frac: n1 / 110.0, red: 0.945, amber: Some(0.93), marks: &[(0.455, "5"), (0.91, "10")] }.draw(p, GREEN);
        let b = Rect::from_min_max(c + vec2(-14.0, 10.0), c + vec2(78.0, 46.0));
        p.rect_filled(b, 0.0, BG);
        p.rect_stroke(b, 0.0, Stroke::new(2.0_f32, GREY), egui::StrokeKind::Middle);
        decimal(p, b.right_bottom() - vec2(6.0, 7.0), n1, 33.0, GREEN);
        if d.rev > 0.05 {
            let b = Rect::from_center_size(c + vec2(8.0, -14.0), vec2(74.0, 34.0));
            p.rect_filled(b, 0.0, BG);
            p.rect_stroke(b, 0.0, Stroke::new(2.0_f32, GREY), egui::StrokeKind::Middle);
            text(p, b.center(), Align2::CENTER_CENTER, "REV", 32.0, if d.rev > 0.9 { GREEN } else { AMBER });
        }
        let c = at(x, 262.0);
        Dial { c, rad: 70.0, arc: (180.0, 0.0), frac: d.egt[i] / 1100.0, red: 0.865, amber: Some(0.83), marks: &[(0.5, "")] }.draw(p, GREEN);
        let b = Rect::from_center_size(c + vec2(4.0, -8.0), vec2(76.0, 36.0));
        p.rect_filled(b, 0.0, BG);
        p.rect_stroke(b, 0.0, Stroke::new(2.0_f32, GREY), egui::StrokeKind::Middle);
        text(p, b.center(), Align2::CENTER_CENTER, &format!("{}", d.egt[i] as i32), 33.0, GREEN);
        // szare tło pod N2 – trwa rozruch silnika
        if d.ck.is_some_and(|c| c.start[i].grey) {
            p.rect_filled(Rect::from_min_max(at(x - 52.0, 300.0), at(x + 52.0, 340.0)), 0.0, GREY);
        }
        decimal(p, at(x + 44.0, 333.0), d.n2[i], 34.0, GREEN);
        text(p, at(x + 44.0, 392.0), Align2::RIGHT_CENTER, &format!("{}", (d.ff[i] / 10.0).round() as i32 * 10), 34.0, GREEN);
    }
    for (y, s, u) in [(118.0f32, "N1", "%"), (236.0, "EGT", "°C"), (312.0, "N2", "%"), (384.0, "FF", "KG/H")] {
        text(p, at(EM, y), Align2::CENTER_CENTER, s, 31.0, WHITE);
        text(p, at(EM, y + 28.0), Align2::CENTER_CENTER, u, 24.0, CYAN);
    }
    wings(p, at(EM, 312.0), 32.0, 46.0);
    wings(p, at(EM, 384.0), 32.0, 46.0);
    // tryb granicznego ciągu
    let (m, v) = if d.air { ("CLB", "91.4") } else { ("TOGA", "98.2") };
    text(p, at(740.0, 34.0), Align2::RIGHT_CENTER, m, 31.0, CYAN);
    text(p, at(716.0, 68.0), Align2::RIGHT_CENTER, v, 31.0, GREEN);
    text(p, at(740.0, 68.0), Align2::RIGHT_CENTER, "%", 26.0, CYAN);
    // paliwo na pokładzie
    text(p, at(24.0, 484.0), Align2::LEFT_CENTER, "FOB :", 30.0, WHITE);
    text(p, at(136.0, 484.0), Align2::LEFT_CENTER, "9800", 32.0, GREEN);
    text(p, at(236.0, 485.0), Align2::LEFT_CENTER, "KG", 26.0, CYAN);
    slats_flaps(p, at(590.0, 456.0), d.flaps);
    // część dolna: ostrzeżenia i czynności po lewej, przypomnienia (memo) po prawej
    line(p, at(18.0, 514.0), at(470.0, 514.0), 3.4, WHITE);
    line(p, at(512.0, 514.0), at(750.0, 514.0), 3.4, WHITE);
    line(p, at(492.0, 526.0), at(492.0, 742.0), 3.4, WHITE);
    if let Some(k) = &d.ck {
        if k.warn != Warn::None {
            warnings(p, o, k);
            return;
        }
    }
    let row = |x: f32, i: usize, s: &str, c: Color32| text(p, at(x, 542.0 + i as f32 * 33.0), Align2::LEFT_CENTER, s, 27.0, c);
    let to = d.run && !d.air && d.ck.is_none();
    if to {
        row(18.0, 0, "T.O", GREEN);
        line(p, at(18.0, 558.0), at(64.0, 558.0), 2.4, GREEN);
        for (i, s) in ["AUTO BRK MAX", "SIGNS ON", "SPLRS ARM", "FLAPS T.O", "T.O CONFIG NORMAL"].iter().enumerate() {
            row(82.0, i, s, GREEN);
        }
    } else {
        row(18.0, 0, "SEAT BELTS", GREEN);
        row(18.0, 1, "NO SMOKING", GREEN);
    }
    let right: &[&str] = if d.ck.is_some() && !d.air { &["PARK BRK", "APU BLEED"] } else if !d.run { if d.apu > 0.9 { &["PARK BRK", "APU AVAIL"] } else { &["PARK BRK"] } } else { &[] };
    for (i, s) in right.iter().enumerate() {
        row(512.0, i, s, GREEN);
    }
}

/// Sloty (S) i klapy (F): mały przekrój skrzydła, kropki położeń i zielone znaczniki, które suną po skosie.
/// Przy schowanych zostaje samo skrzydło.
fn slats_flaps(p: &Painter, c: Pos2, f: f32) {
    let f = f.clamp(0.0, 1.0);
    let quad = |q: Pos2, a: egui::Vec2, w: f32| {
        let n = vec2(-a.y, a.x);
        p.add(Shape::closed_line(vec![q - a * w - n * 5.0, q + a * w - n * 9.0, q + a * w + n * 5.0, q - a * w + n * 5.0], Stroke::new(3.0_f32, GREEN)));
    };
    p.add(Shape::closed_line(vec![c + vec2(-28.0, 8.0), c + vec2(-20.0, -8.0), c + vec2(20.0, -8.0), c + vec2(28.0, 8.0)], Stroke::new(3.0_f32, GREEN)));
    // sloty: w lewo i w dół (18°, 22°, 27°), klapy: w prawo i w dół (10°, 15°, 20°, 35°)
    let (us, uf) = (vec2(-0.93, 0.37), vec2(0.93, 0.37));
    let (s0, f0) = (c + vec2(-46.0, 4.0), c + vec2(46.0, 4.0));
    if f < 0.03 {
        quad(s0, us, 9.0);
        quad(f0, uf, 9.0);
        return;
    }
    for k in 1..=3 {
        p.circle_filled(s0 + us * (k as f32 * 21.0) + vec2(0.0, 16.0), 3.4, WHITE);
    }
    for k in 1..=4 {
        p.circle_filled(f0 + uf * (k as f32 * 18.0) + vec2(0.0, 16.0), 3.4, WHITE);
    }
    let sl = (f / 0.6).min(1.0) * 63.0;
    let fl = ((f - 0.2) / 0.8).max(0.0) * 72.0;
    line(p, s0, s0 + us * sl, 3.0, GREEN);
    line(p, f0, f0 + uf * fl, 3.0, GREEN);
    quad(s0 + us * sl, us, 9.0);
    quad(f0 + uf * fl, uf, 9.0);
    text(p, c + vec2(-104.0, -6.0), Align2::CENTER_CENTER, "S", 28.0, WHITE);
    text(p, c + vec2(118.0, -6.0), Align2::CENTER_CENTER, "F", 28.0, WHITE);
    let i = (f * 5.0).round().clamp(0.0, 5.0) as usize;
    text(p, c + vec2(0.0, 34.0), Align2::CENTER_CENTER, ["0", "1", "1+F", "2", "3", "FULL"][i], 32.0, GREEN);
}

/// Dolna część E/WD przy pożarze silnika: czerwony tytuł, pod nim niebieska lista czynności; wykonane znikają.
fn warnings(p: &Painter, o: Pos2, k: &ck::State) {
    let row = |i: usize, s: &str, c: Color32| text(p, o + vec2(18.0, 542.0 + i as f32 * 33.0), Align2::LEFT_CENTER, s, 27.0, c);
    // „ENG” z podkreśleniem jak na prawdziwym ekranie
    let title = |s: &str, c: Color32| {
        row(0, s, c);
        line(p, o + vec2(18.0, 558.0), o + vec2(64.0, 558.0), 2.4, c);
    };
    text(p, o + vec2(512.0, 542.0), Align2::LEFT_CENTER, "LAND ASAP", 27.0, RED);
    match k.warn {
        Warn::Fire(done) => {
            title("ENG 1 FIRE", RED);
            let agent = match k.count {
                Some(c) if c > 0 => format!("-AGENT 1 AFT {c:2} S...DISCH"),
                Some(_) => "-AGENT 1..........DISCH".to_string(),
                None => "-AGENT 1 AFT 10 S...DISCH".to_string(),
            };
            let list = ["-THR LEVER 1.........IDLE", "-ENG MASTER 1.........OFF", "-ENG 1 FIRE P/B......PUSH", &agent, "-ATC...............NOTIFY"];
            for (i, s) in list.iter().skip(done as usize).enumerate() {
                row(i + 1, s, CYAN);
            }
        }
        Warn::Shut => {
            title("ENG 1 SHUT DOWN", AMBER);
            row(1, "-TCAS MODE SEL.........TA", CYAN);
            row(2, "-IMBALANCE........MONITOR", CYAN);
        }
        Warn::None => {}
    }
}

/* ------------------------------------------------------------------ SD (strony systemów) */

/// Strony dolnego ekranu ECAM: 0 – podwozie, 1 – hydraulika, 2 – prąd, 3 – paliwo, 4 – powietrze,
/// 5 – silniki, 6 – stan samolotu po usterce, 7 – przelot.
fn sd(p: &Painter, r: Rect, d: &Data) {
    let o = r.min;
    let at = |x: f32, y: f32| o + vec2(x, y);
    let i = (d.page as usize).min(7);
    let title = ["WHEEL", "HYD", "ELEC", "FUEL", "BLEED", "ENGINE", "STATUS", "CRUISE"][i];
    // tytuł pośrodku albo w lewym górnym rogu – zależnie od strony, z podkreśleniem
    let w = title.len() as f32 * 36.0 * 0.6;
    let x = if matches!(i, 1 | 3 | 6 | 7) { 384.0 - w / 2.0 } else { 26.0 };
    text(p, at(x, 34.0), Align2::LEFT_CENTER, title, 36.0, WHITE);
    line(p, at(x - 2.0, 53.0), at(x + w - 4.0, 53.0), 2.8, WHITE);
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
    // stały dolny pasek: temperatury, godzina, masa
    line(p, at(16.0, 664.0), at(752.0, 664.0), 3.4, WHITE);
    for x in [262.0f32, 512.0] {
        line(p, at(x, 664.0), at(x, 756.0), 3.4, WHITE);
    }
    let (tat, sat) = if d.alt > 10000.0 { ("-28", "-54") } else { ("+15", "+15") };
    for (y, n, v) in [(694.0f32, "TAT", tat), (732.0, "SAT", sat)] {
        text(p, at(40.0, y), Align2::LEFT_CENTER, n, 29.0, WHITE);
        text(p, at(110.0, y), Align2::LEFT_CENTER, v, 31.0, GREEN);
        text(p, at(196.0, y), Align2::LEFT_CENTER, "°C", 26.0, CYAN);
    }
    let secs = d.time as i32;
    text(p, at(366.0, 712.0), Align2::RIGHT_CENTER, &format!("{:02}", 12 + (secs / 3600) % 12), 33.0, GREEN);
    text(p, at(387.0, 713.0), Align2::CENTER_CENTER, "H", 25.0, CYAN);
    text(p, at(408.0, 712.0), Align2::LEFT_CENTER, &format!("{:02}", (secs / 60) % 60), 33.0, GREEN);
    text(p, at(528.0, 694.0), Align2::LEFT_CENTER, "GW", 29.0, WHITE);
    text(p, at(700.0, 694.0), Align2::RIGHT_CENTER, "64200", 31.0, GREEN);
    text(p, at(744.0, 695.0), Align2::RIGHT_CENTER, "KG", 26.0, CYAN);
}

/// Zawór: kółko z kreską wzdłuż przepływu (otwarty) albo w poprzek (zamknięty).
fn valve(p: &Painter, c: Pos2, r: f32, open: bool, along: egui::Vec2, col: Color32) {
    p.circle_filled(c, r, BG);
    p.circle_stroke(c, r, Stroke::new(3.0_f32, col));
    let v = if open { along } else { vec2(-along.y, along.x) };
    line(p, c - v * r, c + v * r, 3.0, col);
}

fn tri_open(p: &Painter, a: Pos2, dir: egui::Vec2, s: f32, col: Color32) {
    let n = vec2(-dir.y, dir.x);
    p.add(Shape::closed_line(vec![a + dir * s, a - dir * s * 0.6 + n * s * 0.8, a - dir * s * 0.6 - n * s * 0.8], Stroke::new(2.8_f32, col)));
}

fn sd_wheel(p: &Painter, o: Pos2, d: &Data) {
    let at = |x: f32, y: f32| o + vec2(x, y);
    // hamulce aerodynamiczne (spoilery) u góry – schowane: krótkie kreski
    for i in 0..5 {
        for s in [-1.0f32, 1.0] {
            let q = at(384.0 + s * (96.0 + i as f32 * 48.0), 92.0 - i as f32 * 5.0);
            line(p, q - vec2(13.0, 0.0), q + vec2(13.0, 0.0), 3.4, GREEN);
        }
    }
    // golenie: zielony kreskowany trójkąt – wypuszczona i zablokowana, czerwony – w ruchu, brak – schowana
    let col = if d.gear < 0.02 { Some(GREEN) } else if d.gear < 0.98 { Some(RED) } else { None };
    for (x, y, nose) in [(384.0f32, 196.0f32, true), (150.0, 254.0, false), (618.0, 254.0, false)] {
        let c = at(x, y);
        // klapy wnęki: poziome, gdy zamknięte, opuszczone w czasie ruchu
        let moving = d.gear > 0.02 && d.gear < 0.98;
        for s in [-1.0f32, 1.0] {
            let q = c + vec2(s * 58.0, -36.0);
            let e = if moving { q + vec2(-s * 8.0, 34.0) } else { c + vec2(s * 8.0, -36.0) };
            line(p, q, e, 3.4, if moving { AMBER } else { GREEN });
            p.circle_stroke(q, 4.0, Stroke::new(2.6_f32, GREEN));
        }
        if let Some(cl) = col {
            p.add(Shape::closed_line(vec![c + vec2(-34.0, -24.0), c + vec2(34.0, -24.0), c + vec2(0.0, 30.0)], Stroke::new(3.0_f32, cl)));
            for k in -2..=2 {
                let x = k as f32 * 11.0;
                line(p, c + vec2(x, -24.0), c + vec2(x, 30.0 - x.abs() * 54.0 / 34.0), 2.6, cl);
            }
        }
        if moving {
            text(p, c + vec2(0.0, -58.0), Align2::CENTER_CENTER, "UP LOCK", 25.0, AMBER);
        }
        if nose {
            for s in [-1.0f32, 1.0] {
                text(p, c + vec2(s * 62.0, 56.0), Align2::CENTER_CENTER, "210", 29.0, GREEN);
            }
            text(p, c + vec2(0.0, 57.0), Align2::CENTER_CENTER, "PSI", 25.0, CYAN);
        }
    }
    text(p, at(384.0, 304.0), Align2::CENTER_CENTER, "N/W STEERING", 26.0, if d.run || d.apu > 0.5 { BG } else { AMBER });
    // hamulce: temperatura pod łukiem, numer koła, ciśnienie w oponie
    for (k, x) in [70.0f32, 206.0, 562.0, 698.0].into_iter().enumerate() {
        let c = at(x, 424.0);
        for s in [-1.0f32, 1.0] {
            let pts: Vec<Pos2> = (0..=16).map(|i| {
                let a = (35.0 + i as f32 * 110.0 / 16.0f32).to_radians();
                c + vec2(a.cos() * 50.0, -s * (a.sin() * 34.0 + 32.0))
            }).collect();
            p.add(Shape::line(pts, Stroke::new(3.0_f32, WHITE)));
        }
        text(p, c + vec2(0.0, -40.0), Align2::CENTER_CENTER, &format!("{}", [35, 40, 40, 35][k]), 31.0, GREEN);
        text(p, c, Align2::CENTER_CENTER, &format!("{}", k + 1), 31.0, WHITE);
        text(p, c + vec2(0.0, 40.0), Align2::CENTER_CENTER, "200", 31.0, GREEN);
    }
    for x in [138.0f32, 630.0] {
        text(p, at(x, 384.0), Align2::CENTER_CENTER, "°C", 25.0, CYAN);
        text(p, at(x, 424.0), Align2::CENTER_CENTER, "REL", 25.0, WHITE);
        text(p, at(x, 464.0), Align2::CENTER_CENTER, "PSI", 25.0, CYAN);
    }
    if !d.run {
        text(p, at(384.0, 384.0), Align2::CENTER_CENTER, "NORM BRK", 27.0, AMBER);
    }
    text(p, at(384.0, 520.0), Align2::CENTER_CENTER, "AUTO BRK", 27.0, GREEN);
    text(p, at(384.0, 556.0), Align2::CENTER_CENTER, if d.air { "LO" } else { "MAX" }, 27.0, GREEN);
}

/// Strona ENGINE: zużyte paliwo, zegary oleju (ilość i ciśnienie), temperatura oleju, drgania, a na ziemi świeca,
/// zawór rozrusznika i ciśnienie powietrza.
fn sd_engine(p: &Painter, o: Pos2, d: &Data) {
    let lab = |y: f32, s: &str, u: &str| {
        text(p, o + vec2(384.0, y), Align2::CENTER_CENTER, s, 29.0, WHITE);
        text(p, o + vec2(384.0, y + if s.is_empty() { 0.0 } else { 29.0 }), Align2::CENTER_CENTER, u, 25.0, CYAN);
    };
    lab(92.0, "F.USED", "KG");
    lab(174.0, "OIL", "QT");
    lab(294.0, "", "PSI");
    lab(362.0, "", "°C");
    lab(412.0, "VIB N1", "");
    lab(448.0, "VIB N2", "");
    wings(p, o + vec2(384.0, 92.0), 66.0, 44.0);
    wings(p, o + vec2(384.0, 362.0), 30.0, 80.0);
    for (k, x) in [200.0f32, 568.0].into_iter().enumerate() {
        let (n1, n2) = (d.n1[k], d.n2[k]);
        let turn = (n2 / 58.0).clamp(0.0, 1.1);
        let val = |y: f32, s: String, ok: bool| text(p, o + vec2(x, y), Align2::CENTER_CENTER, &s, 32.0, if ok { GREEN } else { RED });
        val(98.0, format!("{}", if d.air { 1840 } else { 0 }), true);
        let qt = 16.5 - 1.8 * turn;
        let c = o + vec2(x, 206.0);
        Dial { c, rad: 56.0, arc: (180.0, 0.0), frac: qt / 25.0, red: 1.0, amber: None, marks: &[(0.0, ""), (0.5, ""), (1.0, "")] }.draw(p, GREEN);
        decimal(p, c + vec2(38.0, 14.0), qt, 32.0, GREEN);
        // ciśnienie oleju: poniżej 13 psi – czerwone, rośnie z obrotami rdzenia
        let psi = 34.0 * turn + (n2 - 58.0).max(0.0) * 0.6;
        let ok = psi > 13.0;
        let c = o + vec2(x, 308.0);
        Dial { c, rad: 56.0, arc: (180.0, 0.0), frac: psi / 100.0, red: 1.0, amber: None, marks: &[(1.0, "")] }.draw(p, if ok { GREEN } else { RED });
        p.add(Shape::line((0..=8).map(|i| { let a = (180.0 - i as f32 * 3.0f32).to_radians(); c + vec2(a.cos(), -a.sin()) * 56.0 }).collect(), Stroke::new(5.0_f32, RED)));
        val(306.0, format!("{:.0}", psi), ok);
        val(368.0, format!("{:.0}", 32.0 + d.egt[k] * 0.07), true);
        val(412.0, format!("{:.1}", n1 * 0.006), true);
        val(448.0, format!("{:.1}", n2 * 0.007), true);
        // rozrusznik: świeca A, zawór i ciśnienie powietrza
        let s = d.ck.map(|c| c.start[k]).unwrap_or_default();
        if !d.air {
            if s.ign {
                text(p, o + vec2(x, 502.0), Align2::CENTER_CENTER, "A", 32.0, GREEN);
            }
            let c = o + vec2(x, 560.0);
            line(p, c + vec2(0.0, 20.0), c + vec2(0.0, 42.0), 3.0, GREEN);
            if s.valve {
                line(p, c - vec2(0.0, 40.0), c - vec2(0.0, 20.0), 3.0, GREEN);
            }
            valve(p, c, 20.0, s.valve, vec2(0.0, 1.0), GREEN);
            text(p, o + vec2(x, 622.0), Align2::CENTER_CENTER, if s.valve { "34" } else { "38" }, 32.0, GREEN);
        }
    }
    if !d.air {
        text(p, o + vec2(384.0, 502.0), Align2::CENTER_CENTER, "IGN", 29.0, WHITE);
        text(p, o + vec2(384.0, 622.0), Align2::CENTER_CENTER, "PSI", 26.0, CYAN);
        wings(p, o + vec2(384.0, 618.0), 38.0, 90.0);
    }
}

/// Strona CRUISE (przelot): zużyte paliwo, olej, drgania, a niżej ciśnienie i temperatura w kabinie.
fn sd_cruise(p: &Painter, o: Pos2, d: &Data) {
    let t = |x: f32, y: f32, a: Align2, s: &str, px: f32, c: Color32| text(p, o + vec2(x, y), a, s, px, c);
    use Align2 as A;
    t(26.0, 92.0, A::LEFT_CENTER, "ENG", 30.0, WHITE);
    let vib = |n: [f32; 2], k: f32| [format!("{:.1}", n[0] * k), format!("{:.1}", n[1] * k)];
    for (y, name, unit, v) in [
        (92.0f32, "F.USED", "KG", ["1840".to_string(), "1850".to_string()]),
        (170.0, "OIL", "QT", ["14.5".into(), "14.6".into()]),
        (242.0, "VIB N1", "", vib(d.n1, 0.006)),
        (280.0, "VIB N2", "", vib(d.n2, 0.007)),
    ] {
        t(384.0, y, A::CENTER_CENTER, name, 29.0, WHITE);
        t(384.0, y + 28.0, A::CENTER_CENTER, unit, 25.0, CYAN);
        t(214.0, y + 4.0, A::CENTER_CENTER, &v[0], 32.0, GREEN);
        t(554.0, y + 4.0, A::CENTER_CENTER, &v[1], 32.0, GREEN);
        wings(p, o + vec2(384.0, y), 64.0, 38.0);
    }
    t(26.0, 352.0, A::LEFT_CENTER, "AIR", 30.0, WHITE);
    t(300.0, 372.0, A::LEFT_CENTER, "LDG ELEV", 29.0, WHITE);
    t(462.0, 372.0, A::LEFT_CENTER, "AUTO", 29.0, GREEN);
    t(690.0, 372.0, A::RIGHT_CENTER, "360", 32.0, GREEN);
    t(700.0, 373.0, A::LEFT_CENTER, "FT", 25.0, CYAN);
    t(130.0, 426.0, A::LEFT_CENTER, "ΔP", 30.0, WHITE);
    t(270.0, 426.0, A::RIGHT_CENTER, "7.9", 32.0, GREEN);
    t(284.0, 427.0, A::LEFT_CENTER, "PSI", 25.0, CYAN);
    for (y, name, v, unit) in [(452.0f32, "CAB V/S", "0", "FT/MIN"), (540.0, "CAB ALT", "5700", "FT")] {
        t(500.0, y, A::LEFT_CENTER, name, 29.0, WHITE);
        t(620.0, y + 38.0, A::RIGHT_CENTER, v, 32.0, GREEN);
        t(636.0, y + 39.0, A::LEFT_CENTER, unit, 25.0, CYAN);
    }
    // strefy kabiny: ramka z trzema polami
    let b = Rect::from_min_max(o + vec2(40.0, 526.0), o + vec2(400.0, 626.0));
    p.add(Shape::line(vec![b.left_bottom(), b.left_top(), b.right_top(), b.right_bottom()], Stroke::new(3.0_f32, WHITE)));
    for (i, (name, v)) in [("CKPT", "22"), ("FWD", "23"), ("AFT", "23")].into_iter().enumerate() {
        let x = 100.0 + i as f32 * 120.0;
        if i > 0 {
            line(p, o + vec2(40.0 + i as f32 * 120.0, 526.0), o + vec2(40.0 + i as f32 * 120.0, 556.0), 3.0, WHITE);
        }
        t(x, 552.0, A::CENTER_CENTER, name, 28.0, WHITE);
        t(x, 596.0, A::CENTER_CENTER, v, 32.0, GREEN);
    }
    t(424.0, 597.0, A::CENTER_CENTER, "°C", 25.0, CYAN);
}

/// Strona STATUS po wyłączeniu silnika 1: ograniczenia i urządzenia, które nie działają.
fn sd_status(p: &Painter, o: Pos2) {
    text(p, o + vec2(26.0, 104.0), Align2::LEFT_CENTER, "CAT 3 SINGLE ONLY", 29.0, GREEN);
    line(p, o + vec2(496.0, 84.0), o + vec2(496.0, 648.0), 3.4, WHITE);
    text(p, o + vec2(628.0, 104.0), Align2::CENTER_CENTER, "INOP SYS", 30.0, WHITE);
    line(p, o + vec2(554.0, 122.0), o + vec2(700.0, 122.0), 2.6, WHITE);
    for (i, s) in ["CAT 3 DUAL", "ENG 1 BLEED", "PACK 1", "GEN 1", "G ENG 1 PUMP", "MAIN GALLEY"].iter().enumerate() {
        text(p, o + vec2(516.0, 156.0 + i as f32 * 38.0), Align2::LEFT_CENTER, s, 29.0, AMBER);
    }
}

/// Linia przepływu: zielona, gdy płynie, bursztynowa (cienka), gdy nie.
fn flow(p: &Painter, pts: &[Pos2], on: bool) {
    let (w, c) = if on { (3.2_f32, GREEN) } else { (2.2_f32, AMBER) };
    p.add(Shape::line(pts.to_vec(), Stroke::new(w, c)));
}

fn sd_hyd(p: &Painter, o: Pos2, d: &Data) {
    let eng = d.run;
    // trzy niezależne układy: zielony (pompa silnika 1), niebieski (pompa elektryczna), żółty (pompa silnika 2)
    for (k, (name, x)) in [("GREEN", 132.0f32), ("BLUE", 384.0), ("YELLOW", 636.0)].into_iter().enumerate() {
        let c = o + vec2(x, 0.0);
        let col = if eng { GREEN } else { AMBER };
        let blue = k == 1;
        tri_open(p, c + vec2(0.0, 84.0), vec2(0.0, -1.0), 11.0, col);
        text(p, c + vec2(0.0, 112.0), Align2::CENTER_CENTER, name, 30.0, if eng { WHITE } else { AMBER });
        text(p, c + vec2(0.0, 152.0), Align2::CENTER_CENTER, if eng { "3000" } else { "0" }, 33.0, col);
        // przewód od zbiornika przez zawór pożarowy i pompę w górę
        flow(p, &[c + vec2(0.0, 176.0), c + vec2(0.0, 505.0)], eng);
        let py = if blue { 400.0 } else { 344.0 };
        let pr = Rect::from_center_size(c + vec2(0.0, py), vec2(42.0, 42.0));
        p.rect_filled(pr, 0.0, BG);
        p.rect_stroke(pr, 0.0, Stroke::new(3.0_f32, col), egui::StrokeKind::Middle);
        if eng {
            line(p, pr.center_top(), pr.center_bottom(), 3.0, col);
        } else {
            line(p, pr.left_center() + vec2(9.0, 0.0), pr.right_center() - vec2(9.0, 0.0), 3.0, col);
        }
        if !blue {
            valve(p, c + vec2(0.0, 444.0), 21.0, true, vec2(0.0, 1.0), GREEN);
            text(p, c + vec2(if k == 0 { 62.0 } else { -62.0 }, 384.0), Align2::CENTER_CENTER, if k == 0 { "1" } else { "2" }, 34.0, WHITE);
        }
        // zbiornik: wąska rurka z zielonym zakresem napełnienia, bursztynowym dnem i poziomem płynu
        let (t, b) = (c + vec2(0.0, 505.0), c + vec2(0.0, 640.0));
        line(p, t, b, 3.0, WHITE);
        line(p, t + vec2(9.0, 6.0), t + vec2(9.0, 34.0), 3.0, GREEN);
        p.rect_stroke(Rect::from_min_max(b + vec2(1.0, -30.0), b + vec2(11.0, 0.0)), 0.0, Stroke::new(2.6_f32, AMBER), egui::StrokeKind::Middle);
        p.add(Shape::line(vec![b + vec2(-11.0, 0.0), t + vec2(-11.0, 22.0), t + vec2(0.0, 22.0), t + vec2(-11.0, 11.0), t + vec2(-11.0, 22.0)], Stroke::new(3.0_f32, GREEN)));
    }
    for x in [258.0f32, 510.0] {
        text(p, o + vec2(x, 153.0), Align2::CENTER_CENTER, "PSI", 26.0, CYAN);
    }
    // PTU – pompa łącząca zielony i żółty bez wymiany płynu (omija niebieski łukiem)
    let col = if eng { GREEN } else { AMBER };
    let y = o.y + 214.0;
    line(p, pos2(o.x + 276.0, y), pos2(o.x + 364.0, y), 3.0, col);
    p.add(Shape::line((0..=12).map(|i| { let a = std::f32::consts::PI * (1.0 - i as f32 / 12.0); pos2(o.x + 384.0 + 20.0 * a.cos(), y - 18.0 * a.sin()) }).collect(), Stroke::new(3.0_f32, col)));
    line(p, pos2(o.x + 404.0, y), pos2(o.x + 438.0, y), 3.0, col);
    tri_open(p, pos2(o.x + 262.0, y), vec2(-1.0, 0.0), 12.0, col);
    tri_open(p, pos2(o.x + 454.0, y), vec2(-1.0, 0.0), 12.0, col);
    text(p, pos2(o.x + 500.0, y), Align2::CENTER_CENTER, "PTU", 28.0, WHITE);
    tri_open(p, pos2(o.x + 548.0, y), vec2(1.0, 0.0), 12.0, col);
    // RAT – turbinka awaryjna niebieskiego układu; pompy elektryczne
    text(p, o + vec2(306.0, 284.0), Align2::CENTER_CENTER, "RAT", 28.0, WHITE);
    tri_open(p, o + vec2(352.0, 284.0), vec2(1.0, 0.0), 11.0, WHITE);
    text(p, o + vec2(446.0, 372.0), Align2::CENTER_CENTER, "ELEC", 28.0, WHITE);
    tri_open(p, o + vec2(668.0, 284.0), vec2(-1.0, 0.0), 11.0, WHITE);
    text(p, o + vec2(718.0, 284.0), Align2::CENTER_CENTER, "ELEC", 28.0, WHITE);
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
    let tx = |x: f32, y: f32, s: &str, px: f32, c: Color32| text(p, at(x, y), Align2::CENTER_CENTER, s, px * k * 1.2, c);
    let fl = |pts: &[(f32, f32)], on: bool| {
        if on {
            p.add(Shape::line(pts.iter().map(|q| at(q.0, q.1)).collect(), Stroke::new(3.5 * k, GREEN)));
        }
    };
    let bx = |x: f32, y: f32, w: f32, _h: f32, name: &str, on: bool| {
        let c = if on { GREEN } else { AMBER };
        // szyny to szare belki, prostowniki (TR) – ramki z wartościami
        if !name.contains("TR") {
            p.rect_filled(Rect::from_center_size(at(x, y), vec2(w + 14.0, 30.0) * k), 0.0, Color32::from_rgb(66, 74, 82));
            tx(x, y, name, 23.0, c);
            return;
        }
        if name == "ESS TR" && !on {
            tx(x, y, name, 21.0, WHITE);
            return;
        }
        let r = Rect::from_center_size(at(x, y), vec2(104.0, 78.0) * k);
        p.rect_filled(r, 0.0, BG);
        p.rect_stroke(r, 0.0, Stroke::new(2.6 * k, if on { WHITE } else { AMBER }), egui::StrokeKind::Middle);
        tx(x, y - 24.0, name, 20.0, if on { WHITE } else { AMBER });
        tx(x, y, if on { "28 V" } else { "0 V" }, 19.0, c);
        tx(x, y + 24.0, if on { "62 A" } else { "0 A" }, 19.0, c);
    };
    let any = s.ac1 || s.ac2;
    // akumulatory i szyna DC BAT
    for (n, x, sd) in [(1, 120.0f32, 1.0f32), (2, 648.0, -1.0)] {
        let c = at(x, 40.0);
        p.rect_stroke(Rect::from_center_size(c, vec2(130.0, 64.0) * k), 0.0, Stroke::new(2.6 * k, WHITE), egui::StrokeKind::Middle);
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
        fl(&[(x, 325.0), (x, 279.0)], ac);
        fl(&[(x, 201.0), (x, 155.0)], dc);
    }
    // DC 1 i DC 2 ładują DC BAT; DC BAT zasila DC ESS; AC 1 zasila AC ESS
    fl(&[(130.0, 120.0), (130.0, 90.0), (330.0, 90.0), (330.0, 60.0)], s.dc1);
    fl(&[(638.0, 120.0), (638.0, 90.0), (438.0, 90.0), (438.0, 60.0)], s.dc2);
    bx(384.0, 140.0, 128.0, 40.0, "DC ESS", s.dc_ess);
    fl(&[(384.0, 60.0), (384.0, 120.0)], s.dc_bat && !s.ess_tr);
    bx(384.0, 240.0, 110.0, 40.0, "ESS TR", s.ess_tr);
    fl(&[(384.0, 201.0), (384.0, 155.0)], s.ess_tr);
    bx(384.0, 340.0, 128.0, 40.0, "AC ESS", s.ac_ess);
    fl(&[(195.0, 340.0), (320.0, 340.0)], s.ac1);
    fl(&[(384.0, 325.0), (384.0, 279.0)], s.ess_tr);
    if s.inv {
        tx(560.0, 290.0, "STAT INV", 20.0, GREEN);
        fl(&[(500.0, 290.0), (448.0, 290.0), (448.0, 320.0)], true);
    }
    // łącznik szyn i źródła
    let gen = |x: f32, name: &str, on: bool, avail: bool, fault: bool| {
        let c = at(x, 490.0);
        p.rect_stroke(Rect::from_center_size(c, vec2(128.0, 100.0) * k), 0.0, Stroke::new(2.6 * k, if fault { AMBER } else { WHITE }), egui::StrokeKind::Middle);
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
    let at = |x: f32, y: f32| o + vec2(x, y);
    let eng = d.run;
    let col = if eng { GREEN } else { AMBER };
    text(p, at(440.0, 38.0), Align2::LEFT_CENTER, "KG", 25.0, CYAN);
    let used = if eng { (d.time * 0.4) % 200.0 } else { 0.0 };
    // zużyte paliwo, zawory silników i przewody od pomp
    for (x, n) in [(168.0f32, "1"), (600.0, "2")] {
        text(p, at(x, 74.0), Align2::CENTER_CENTER, &format!("F.USED {n}"), 29.0, WHITE);
        text(p, at(x, 110.0), Align2::CENTER_CENTER, &format!("{}", (used as i32 / 10) * 10), 33.0, GREEN);
        flow(p, &[at(x, 132.0), at(x, 400.0)], eng);
        valve(p, at(x, 166.0), 23.0, eng, vec2(0.0, 1.0), col);
    }
    text(p, at(384.0, 86.0), Align2::CENTER_CENTER, "FOB", 28.0, WHITE);
    let fr = Rect::from_center_size(at(384.0, 124.0), vec2(136.0, 44.0));
    p.rect_stroke(fr, 0.0, Stroke::new(3.0_f32, WHITE), egui::StrokeKind::Middle);
    text(p, fr.center(), Align2::CENTER_CENTER, &format!("{}", ((9800.0 - used) / 10.0).round() as i32 * 10), 34.0, GREEN);
    // zasilanie APU i przewód łączący (X FEED)
    let apu = d.apu > 0.5;
    text(p, at(258.0, 186.0), Align2::CENTER_CENTER, "APU", 28.0, WHITE);
    line(p, at(258.0, 206.0), at(258.0, 284.0), if apu { 3.2 } else { 2.2 }, if apu { GREEN } else { WHITE });
    valve(p, at(258.0, 244.0), 21.0, apu, vec2(0.0, 1.0), if apu { GREEN } else { WHITE });
    line(p, at(168.0, 284.0), at(348.0, 284.0), 3.2, GREEN);
    line(p, at(420.0, 284.0), at(600.0, 284.0), 3.2, GREEN);
    line(p, at(348.0, 284.0), at(348.0, 416.0), 3.2, GREEN);
    line(p, at(420.0, 284.0), at(420.0, 416.0), 3.2, GREEN);
    valve(p, at(384.0, 284.0), 23.0, false, vec2(1.0, 0.0), GREEN);
    // pompy: po dwie w każdym zbiorniku
    let pump = |x: f32, y: f32, on: bool| {
        let r = Rect::from_center_size(at(x, y), vec2(46.0, 46.0));
        let c = if on { GREEN } else { AMBER };
        p.rect_filled(r, 0.0, BG);
        p.rect_stroke(r, 0.0, Stroke::new(3.0_f32, c), egui::StrokeKind::Middle);
        if on {
            line(p, r.center_top(), r.center_bottom(), 3.0, c);
        } else {
            line(p, r.left_center() + vec2(9.0, 0.0), r.right_center() - vec2(9.0, 0.0), 3.0, c);
        }
    };
    for (a, b, y) in [(168.0f32, 236.0f32, 420.0f32), (532.0, 600.0, 420.0), (348.0, 420.0, 436.0)] {
        if y < 430.0 {
            line(p, at(a, y - 36.0), at(b, y - 36.0), 3.2, col);
        }
        for x in [a, b] {
            if y < 430.0 {
                line(p, at(x, y - 36.0), at(x, y - 22.0), 3.2, col);
            }
            pump(x, y, eng);
        }
    }
    text(p, at(24.0, 372.0), Align2::LEFT_CENTER, "LEFT", 28.0, WHITE);
    text(p, at(384.0, 372.0), Align2::CENTER_CENTER, "CTR", 28.0, WHITE);
    text(p, at(744.0, 372.0), Align2::RIGHT_CENTER, "RIGHT", 28.0, WHITE);
    // zbiorniki: zewnętrzny i wewnętrzny w każdym skrzydle, środkowy w kadłubie; podwójna ramka
    let outline = |k: f32| vec![at(30.0 + k, 482.0 + k), at(300.0, 468.0 + k), at(468.0, 468.0 + k), at(738.0 - k, 482.0 + k), at(738.0 - k, 530.0 - k), at(468.0, 536.0 - k), at(300.0, 536.0 - k), at(30.0 + k, 530.0 - k)];
    p.add(Shape::closed_line(outline(0.0), Stroke::new(2.6_f32, WHITE)));
    p.add(Shape::closed_line(outline(6.0), Stroke::new(1.6_f32, WHITE)));
    for x in [300.0f32, 468.0] {
        line(p, at(x, 468.0), at(x, 536.0), 2.6, WHITE);
    }
    for x in [140.0f32, 628.0] {
        line(p, at(x, 462.0), at(x, 540.0), 3.2, GREEN);
        p.circle_stroke(at(x, 458.0), 5.0, Stroke::new(2.6_f32, GREEN));
    }
    let main = ((2950.0 - used * 0.5) / 10.0).round() as i32 * 10;
    for (x, v) in [(84.0f32, 700), (220.0, main), (384.0, 2500), (548.0, main), (684.0, 700)] {
        text(p, at(x, 504.0), Align2::CENTER_CENTER, &format!("{v}"), 33.0, GREEN);
    }
    for (x, u) in [(84.0f32, 220.0f32), (684.0, 548.0)] {
        text(p, at(x, 572.0), Align2::CENTER_CENTER, "15", 30.0, GREEN);
        text(p, at((x + u) / 2.0, 573.0), Align2::CENTER_CENTER, "°C", 25.0, CYAN);
        text(p, at(u, 572.0), Align2::CENTER_CENTER, "15", 30.0, GREEN);
    }
}

fn sd_bleed(p: &Painter, o: Pos2, d: &Data) {
    let at = |x: f32, y: f32| o + vec2(x, y);
    let eng = d.run;
    let apu = d.apu > 0.5;
    let air = eng || apu;
    let col = if air { GREEN } else { AMBER };
    let up = vec2(0.0, 1.0);
    // u góry wspólna rura do kabiny (trójkąty – odbiorniki)
    line(p, at(188.0, 92.0), at(580.0, 92.0), 3.0, col);
    for x in [240.0f32, 384.0, 528.0] {
        tri_open(p, at(x, 78.0), vec2(0.0, -1.0), 10.0, col);
    }
    text(p, at(384.0, 198.0), Align2::CENTER_CENTER, "RAM", 27.0, WHITE);
    text(p, at(384.0, 228.0), Align2::CENTER_CENTER, "AIR", 27.0, WHITE);
    valve(p, at(384.0, 150.0), 20.0, false, up, GREEN);
    for (x, n, sd) in [(188.0f32, "1", -1.0f32), (580.0, "2", 1.0)] {
        // pakiet klimatyzacji: temperatura za nim, wskaźnik obejścia (C–H), temperatura sprężarki, przepływ (LO–HI)
        line(p, at(x, 92.0), at(x, 118.0), 3.0, col);
        p.rect_filled(Rect::from_min_max(at(x - 56.0, 118.0), at(x + 56.0, 296.0)), 0.0, Color32::from_rgb(38, 44, 52));
        text(p, at(x - 6.0, 142.0), Align2::CENTER_CENTER, if air { "14" } else { "20" }, 31.0, GREEN);
        text(p, at(x + 34.0, 143.0), Align2::CENTER_CENTER, "°C", 22.0, CYAN);
        text(p, at(x - 6.0, 236.0), Align2::CENTER_CENTER, if air { "110" } else { "20" }, 31.0, GREEN);
        text(p, at(x + 38.0, 237.0), Align2::CENTER_CENTER, "°C", 22.0, CYAN);
        for (cy, f, a, b) in [(208.0f32, 0.45f32, "C", "H"), (304.0, 0.5, "LO", "HI")] {
            let c = at(x, cy);
            let pts = (0..=16).map(|i| { let a = (150.0 - i as f32 * 120.0 / 16.0f32).to_radians(); c + vec2(a.cos() * 54.0, -a.sin() * 42.0) }).collect();
            p.add(Shape::line(pts, Stroke::new(3.0_f32, WHITE)));
            let a1 = (150.0 - 120.0 * f).to_radians();
            line(p, c + vec2(a1.cos() * 20.0, -a1.sin() * 16.0), c + vec2(a1.cos() * 56.0, -a1.sin() * 46.0), 3.6, GREEN);
            text(p, at(x - 76.0, cy - 16.0), Align2::CENTER_CENTER, a, 25.0, WHITE);
            text(p, at(x + 76.0, cy - 16.0), Align2::CENTER_CENTER, b, 25.0, WHITE);
        }
        line(p, at(x, 330.0), at(x, 420.0), 3.0, col);
        valve(p, at(x, 318.0), 20.0, air, up, col);
        // ciśnienie i temperatura powietrza z silnika w ramce, niżej zawory
        flow(p, &[at(x, 380.0), at(x, 560.0)], eng);
        let b = Rect::from_center_size(at(x, 456.0), vec2(74.0, 74.0));
        p.rect_filled(b, 0.0, BG);
        p.rect_stroke(b, 0.0, Stroke::new(2.8_f32, WHITE), egui::StrokeKind::Middle);
        text(p, at(x, 438.0), Align2::CENTER_CENTER, if eng { "44" } else { "0" }, 31.0, if eng { GREEN } else { AMBER });
        text(p, at(x, 474.0), Align2::CENTER_CENTER, if eng { "180" } else { "20" }, 31.0, GREEN);
        text(p, at(x - sd * 66.0, 438.0), Align2::CENTER_CENTER, "PSI", 24.0, CYAN);
        text(p, at(x - sd * 66.0, 474.0), Align2::CENTER_CENTER, "°C", 24.0, CYAN);
        let ec = if eng { GREEN } else { AMBER };
        valve(p, at(x, 556.0), 20.0, eng, up, ec);
        text(p, at(x + sd * 74.0, 556.0), Align2::CENTER_CENTER, n, 34.0, WHITE);
        // pobór średniego (IP) i wysokiego ciśnienia (HP) sprężarki
        line(p, at(x, 576.0), at(x, 620.0), 3.0, ec);
        line(p, at(x, 606.0), at(x - sd * 92.0, 606.0), 3.0, ec);
        line(p, at(x - sd * 92.0, 606.0), at(x - sd * 92.0, 620.0), 3.0, ec);
        valve(p, at(x - sd * 52.0, 606.0), 16.0, false, vec2(1.0, 0.0), ec);
        text(p, at(x, 640.0), Align2::CENTER_CENTER, "IP", 24.0, WHITE);
        text(p, at(x - sd * 92.0, 640.0), Align2::CENTER_CENTER, "HP", 24.0, WHITE);
    }
    // przewód łączący z zaworem (X BLEED), przyłącze naziemne i APU
    line(p, at(188.0, 380.0), at(580.0, 380.0), 3.0, col);
    let cross = apu && !eng;
    valve(p, at(450.0, 380.0), 20.0, cross, vec2(1.0, 0.0), GREEN);
    tri_open(p, at(320.0, 394.0), vec2(0.0, -1.0), 10.0, WHITE);
    text(p, at(320.0, 420.0), Align2::CENTER_CENTER, "GND", 24.0, WHITE);
    if cross {
        line(p, at(384.0, 380.0), at(384.0, 520.0), 3.0, GREEN);
    }
    valve(p, at(384.0, 480.0), 20.0, cross, up, if apu { GREEN } else { WHITE });
    text(p, at(384.0, 536.0), Align2::CENTER_CENTER, "APU", 27.0, WHITE);
}

/* ------------------------------------------------------------------ FCU i lampki */

/// Okienka FCU (jeden pas nad pokrętłami) i ciśnienia w panelach EFIS: prostokąty w atlasie.
const FCU_R: [f32; 4] = [0.0, 1552.0, 2048.0, 1696.0];
const BARO_R: [f32; 4] = [0.0, 1712.0, 256.0, 1840.0];
/// Kolor cyfr ciekłokrystalicznych FCU.
const LCD: Color32 = Color32::from_rgb(255, 214, 150);

/// Pozostałe ekraniki kokpitu w atlasie: ISIS (przyrząd zapasowy), trzy okienka zegara, MCDU, okienka radia.
const ISIS_R: [f32; 4] = [780.0, 780.0, 1164.0, 1176.0];
const CLOCK_R: [[f32; 4]; 3] = [[1180.0, 780.0, 1380.0, 840.0], [1180.0, 850.0, 1480.0, 912.0], [1180.0, 922.0, 1380.0, 982.0]];
const RADIO_R: [[f32; 4]; 2] = [[1180.0, 1000.0, 1440.0, 1086.0], [1180.0, 1100.0, 1440.0, 1186.0]];
const MCDU_R: [f32; 4] = [1700.0, 780.0, 2348.0, 1407.0];

fn rect4(q: [f32; 4]) -> Rect {
    Rect::from_min_max(pos2(q[0], q[1]), pos2(q[2], q[3]))
}

/// ISIS: zapasowy horyzont, prędkość i wysokość na jednym małym ekranie, niezależny od głównych komputerów.
fn isis(p: &Painter, d: &Data) {
    let r = rect4(ISIS_R);
    p.rect_filled(r, 0.0, BG);
    let p = &p.with_clip_rect(r);
    let c = r.center() + vec2(-6.0, -10.0);
    let win = Rect::from_center_size(c, vec2(196.0, 262.0));
    let (sb, cb) = (-d.bank.to_radians()).sin_cos();
    let rot = |x: f32, y: f32| c + vec2(x * cb - y * sb, x * sb + y * cb);
    let (ppd, box4) = (6.0, vec![win.left_top(), win.right_top(), win.right_bottom(), win.left_bottom()]);
    let off = d.pitch * ppd;
    p.rect_filled(win, 0.0, EARTH);
    let sky = half_poly(&box4, rot(0.0, off), vec2(sb, -cb));
    if sky.len() > 2 {
        p.add(Shape::convex_polygon(sky, SKY, Stroke::NONE));
    }
    let q = p.with_clip_rect(win);
    line(&q, rot(-300.0, off), rot(300.0, off), 2.4, WHITE);
    for k in -8..=8i32 {
        let y = off - k as f32 * 5.0 * ppd;
        if k == 0 || y.abs() > 96.0 {
            continue;
        }
        let w = if k % 2 == 0 { 26.0 } else { 13.0 };
        line(&q, rot(-w, y), rot(w, y), 2.0, WHITE);
        if k % 2 == 0 {
            text(&q, rot(-w - 18.0, y), Align2::CENTER_CENTER, &format!("{}", k.abs() * 5), 18.0, WHITE);
            text(&q, rot(w + 18.0, y), Align2::CENTER_CENTER, &format!("{}", k.abs() * 5), 18.0, WHITE);
        }
    }
    for s in [-1.0f32, 1.0] {
        p.add(Shape::line(vec![c + vec2(s * 84.0, 0.0), c + vec2(s * 40.0, 0.0), c + vec2(s * 40.0, 14.0)], Stroke::new(9.0_f32, BG)));
        p.add(Shape::line(vec![c + vec2(s * 84.0, 0.0), c + vec2(s * 40.0, 0.0), c + vec2(s * 40.0, 14.0)], Stroke::new(4.0_f32, YELLOW)));
    }
    p.rect_filled(Rect::from_center_size(c, vec2(9.0, 9.0)), 0.0, YELLOW);
    // prędkość po lewej, wysokość po prawej
    let base = d.ias.max(30.0);
    let mut v = ((base - 45.0) / 20.0).floor() * 20.0;
    while v < base + 45.0 {
        let y = c.y - (v - base) * 3.2;
        if v >= 30.0 && (y - c.y).abs() < 126.0 {
            text(p, pos2(win.left() - 14.0, y), Align2::RIGHT_CENTER, &format!("{:.0}", v), 27.0, WHITE);
            line(p, pos2(win.left() - 10.0, y), pos2(win.left(), y), 2.2, WHITE);
        }
        v += 20.0;
    }
    p.add(Shape::convex_polygon(vec![pos2(win.left() - 1.0, c.y), pos2(win.left() + 14.0, c.y - 8.0), pos2(win.left() + 14.0, c.y + 8.0)], YELLOW, Stroke::NONE));
    let mut h = ((d.alt - 700.0) / 500.0).floor() * 500.0;
    while h < d.alt + 700.0 {
        let y = c.y - (h - d.alt) * 0.19;
        if (y - c.y).abs() < 126.0 {
            text(p, pos2(win.right() + 14.0, y), Align2::LEFT_CENTER, &format!("{:03}", (h / 100.0).abs() as i32), 25.0, WHITE);
        }
        h += 500.0;
    }
    let b = Rect::from_min_max(pos2(win.right() + 4.0, c.y - 18.0), pos2(r.right() - 4.0, c.y + 18.0));
    p.rect_filled(b, 0.0, BG);
    p.rect_stroke(b, 0.0, Stroke::new(2.4_f32, YELLOW), egui::StrokeKind::Middle);
    text(p, b.center(), Align2::CENTER_CENTER, &format!("{:.0}", (d.alt.max(0.0) / 20.0).round() * 20.0), 25.0, GREEN);
    text(p, pos2(r.center().x, r.bottom() - 24.0), Align2::CENTER_CENTER, if d.alt > 10000.0 { "STD" } else { "1013/29.92" }, 27.0, CYAN);
}

/// MCDU: plan lotu – punkty trasy, godziny, prędkość i wysokość nad każdym z nich.
fn mcdu(p: &Painter) {
    let r = rect4(MCDU_R);
    p.rect_filled(r, 0.0, BG);
    // 24 znaki × 14 wierszy
    let (cw, ch) = ((r.width() - 28.0) / 24.0, (r.height() - 20.0) / 14.0);
    let put = |col: f32, row: f32, s: &str, big: bool, c: Color32| {
        // każdy znak w swojej kolumnie, mniejsze pismo w wierszach podpisów
        for (i, g) in s.chars().enumerate() {
            text(p, r.min + vec2(14.0 + (col + i as f32 + 0.5) * cw, 10.0 + (row + 0.5) * ch), Align2::CENTER_CENTER, &g.to_string(), if big { 38.0 } else { 30.0 }, c);
        }
    };
    put(1.0, 0.0, "FROM", false, WHITE);
    put(15.0, 0.0, "OPL320", false, WHITE);
    put(9.0, 1.0, "TIME", false, WHITE);
    put(15.0, 1.0, "SPD/ALT", false, WHITE);
    let legs: [(&str, &str, &str, &str, &str); 5] = [("", "EPWA29", "0000", "---/  361", ""), ("LOLSI", "(DECEL)", "0006", "250/ 5000", " 18NM"), ("H280°", "LOMRA", "0011", "280/FL140", " 31"), ("L980", "OKECI", "0019", ".78/FL290", " 58"), ("L980", "SOXER", "0027", "  \"/  \"", " 61")];
    for (i, (via, name, t, sa, dist)) in legs.iter().enumerate() {
        let y = 2.0 + i as f32 * 2.0;
        if i > 0 {
            put(1.0, y - 1.0, via, false, WHITE);
            put(17.0, y - 1.0, dist, false, GREEN);
        }
        put(0.0, y, name, true, if i == 1 { WHITE } else { GREEN });
        put(9.0, y, t, true, GREEN);
        put(15.0, y, sa, true, GREEN);
    }
    put(1.0, 11.0, "DEST   TIME  DIST  EFOB", false, WHITE);
    put(0.0, 12.0, "EPGD29", true, WHITE);
    put(8.0, 12.0, "0048", true, GREEN);
    put(14.0, 12.0, "196", true, GREEN);
    put(19.0, 12.0, "7.4", true, GREEN);
}

/// Pomarańczowe okienka radia i białe cyfry zegara pokładowego.
fn small_displays(p: &Painter, d: &Data) {
    for (q, s) in RADIO_R.into_iter().zip(["118.300", "121.500"]) {
        let r = rect4(q);
        p.rect_filled(r, 0.0, Color32::from_rgb(12, 9, 7));
        text(p, r.center(), Align2::CENTER_CENTER, s, 58.0, Color32::from_rgb(255, 178, 96));
    }
    let t = d.time as i32;
    let lcd = Color32::from_rgb(226, 238, 246);
    for (q, s) in CLOCK_R.into_iter().zip(["00:00".to_string(), format!("{:02}:{:02}:{:02}", 12 + (t / 3600) % 12, (t / 60) % 60, t % 60), format!("{:02}:{:02}", (t / 3600) % 24, (t / 60) % 60)]) {
        let r = rect4(q);
        p.rect_filled(r, 0.0, BG);
        text(p, r.center(), Align2::CENTER_CENTER, &s, 52.0, lcd);
    }
}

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
    isis(p, d);
    mcdu(p);
    small_displays(p, d);
    let mip = Vec3::new(0.9595, 0.2816, 0.0);
    quad(Vec3::new(-16.2200, 0.2630, 0.1369), mip, 0.0645, 0.0648, ISIS_R);
    for (at, w, uv) in [(Vec3::new(-16.2257, 0.2756, -0.1603), 0.0305, CLOCK_R[0]), (Vec3::new(-16.2196, 0.2556, -0.1600), 0.0460, CLOCK_R[1]), (Vec3::new(-16.2143, 0.2378, -0.1602), 0.0305, CLOCK_R[2])] {
        quad(at, mip, w, 0.0098, uv);
    }
    for s in [1.0f32, -1.0] {
        quad(Vec3::new(-16.0823, -0.0021, 0.1826 * s), cp::PED_N, 0.0970, 0.0905, MCDU_R);
        // okienko ACTIVE jest zawsze po lewej, STBY/CRS po prawej
        let (a, b) = if s > 0.0 { (0.2166, 0.1491) } else { (-0.1491, -0.2166) };
        for (z, uv) in [(a, RADIO_R[0]), (b, RADIO_R[1])] {
            quad(Vec3::new(-15.8980, -0.0308, z), cp::PED_N, 0.0400, 0.0133, uv);
        }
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
