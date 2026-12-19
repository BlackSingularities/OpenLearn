//! Nakładki laboratoriów rejestratorów lotu: lista etapów i rysunek w ramce (budowa rejestratora, karta prób,
//! poszukiwania), efekty prób przy module na stole (uderzenie, kolec, prasa, płomienie, zbiornik ciśnieniowy)
//! oraz sygnały nadajników w scenie (ELT do satelitów, pisk nadajnika podwodnego). Przeniesione z wersji A350.

use eframe::egui::{pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};
use glam::Vec3;

use super::lab::{stage_list, Ctx, Info};
use super::theme;
use crate::model::a320_rec as r;
use crate::rc::{self, RecMode, State};

const ORANGE: Color32 = Color32::from_rgb(242, 106, 27);
const SKY: Color32 = Color32::from_rgb(56, 189, 248);
const VIOLET: Color32 = Color32::from_rgb(167, 139, 250);
const PING: Color32 = Color32::from_rgb(251, 146, 60);
const GREEN: Color32 = Color32::from_rgb(34, 197, 94);
const TEXT: Color32 = Color32::from_rgb(229, 231, 235);
const DIM: Color32 = Color32::from_rgb(156, 163, 175);
const CYAN: Color32 = Color32::from_rgb(0, 210, 230);

pub(crate) fn draw(c: &Ctx, m: RecMode) {
    let s = rc::stages(m);
    let t = rc::clock(m, c.app.tl.t);
    let st = rc::state(m, t);
    let time = c.app.time as f32;
    // sygnały nadajników w scenie
    if st.elt > 0 {
        if let Some(q) = c.pr(r::elt_ant() + Vec3::Y * 0.2) {
            let (max, cl) = if st.elt == 1 { (40.0, SKY) } else { (90.0, VIOLET) };
            rings(&c.p, q, max, cl, 1.5, time);
            c.tag_at(q + vec2(0.0, -24.0), if st.elt == 1 { "pozycja samolotu" } else { "ELT · 406 MHz" }, cl);
        }
    }
    if st.ping {
        if let Some(q) = c.pr(r::fdr()) {
            rings(&c.p, q, 60.0, PING, 1.0, time);
            c.tag_at(q + vec2(0.0, -22.0), "37,5 kHz", PING);
        }
    }
    if m == RecMode::Tests {
        test_fx(c, &st, time);
    }

    let mut i = Info::new(&c.p);
    let k = st.stage.max(0) as usize;
    let sg = &s[k];
    i.head(format!("{}. {}", k + 1, sg.title), Color32::from_rgb(sg.color[0], sg.color[1], sg.color[2]));
    i.line(sg.text, theme::PAPER);
    let w = super::card::width() - 28.0;
    match m {
        RecMode::Build => i.draw(w * 0.78, move |p, rr| build_screen(p, rr, st.stage)),
        RecMode::Tests => i.draw(w * 0.68, move |p, rr| tests_screen(p, rr, &st)),
        RecMode::Search => i.draw(w * 0.8, move |p, rr| search_screen(p, rr, t, st.stage)),
    }
    stage_list(&mut i, s, t, k);
    i.show(c.app, match m {
        RecMode::Build => "Rejestrator na stole",
        RecMode::Tests => "Próby modułu pamięci",
        RecMode::Search => "Poszukiwania",
    });
}

/// Rozchodzące się kręgi (sygnał radiowy albo dźwiękowy).
fn rings(p: &Painter, c: Pos2, max: f32, colr: Color32, period: f32, time: f32) {
    for k in 0..3 {
        let u = ((time + k as f32 * period / 3.0) % period) / period;
        p.circle_stroke(c, 4.0 + u * max, Stroke::new(1.8_f32, colr.gamma_multiply(1.0 - u)));
    }
}

/// Efekty prób przy module pamięci na stole.
fn test_fx(c: &Ctx, s: &State, time: f32) {
    if s.test < 0 {
        return;
    }
    let base = r::test_p() + Vec3::Y * 0.085;
    let Some(q) = c.pr(base) else { return };
    let sz = c.pr(base + Vec3::Y * 0.1).map(|o| (o - q).length()).unwrap_or(20.0).max(6.0);
    let p = &c.p;
    let u = s.test_p;
    // okopcenie po pożarze
    if s.soot > 0.0 {
        p.circle_filled(q, sz * 0.85, Color32::from_rgba_unmultiplied(30, 28, 26, (s.soot * 150.0) as u8));
    }
    match s.test {
        0 => {
            let x = q.x - sz * 6.0 * (1.0 - (u * 3.0).min(1.0));
            p.line_segment([pos2(x - sz * 2.0, q.y), pos2(x, q.y)], Stroke::new(3.0_f32, Color32::from_rgb(239, 68, 68)));
            if u > 0.33 && u < 0.45 {
                p.circle_filled(q, sz * 2.5, Color32::from_rgba_unmultiplied(255, 240, 200, 120));
            }
            p.rect_filled(Rect::from_center_size(pos2(q.x + sz * 1.3, q.y), vec2(sz * 0.4, sz * 4.0)), 2.0, Color32::from_rgb(120, 128, 138));
        }
        1 => {
            let y = q.y - sz * 6.0 * (1.0 - (u * 2.0).min(1.0)) - sz * 1.2;
            p.rect_filled(Rect::from_center_size(pos2(q.x, y - sz * 1.2), vec2(sz * 2.2, sz * 1.6)), 2.0, Color32::from_rgb(90, 96, 104));
            p.add(Shape::convex_polygon(vec![pos2(q.x - sz * 0.3, y - sz * 0.4), pos2(q.x + sz * 0.3, y - sz * 0.4), pos2(q.x, y + sz * 0.4)], Color32::from_rgb(200, 205, 212), Stroke::NONE));
        }
        2 => {
            let gap = sz * (2.2 - 0.6 * (u * 4.0).min(1.0));
            for sg in [-1.0f32, 1.0] {
                p.rect_filled(Rect::from_center_size(pos2(q.x, q.y + sg * gap), vec2(sz * 4.0, sz * 0.5)), 2.0, Color32::from_rgb(110, 116, 124));
            }
        }
        3 => {
            for k in 0..14 {
                let ph = (time * 2.2 + k as f32 * 0.37).fract();
                let x = q.x + (k as f32 - 7.0) * sz * 0.3 + (time * 5.0 + k as f32).sin() * sz * 0.1;
                let h = sz * (1.4 + 1.2 * (1.0 - ph));
                let yb = q.y + sz * 0.8;
                let colr = if k % 3 == 0 { Color32::from_rgba_unmultiplied(255, 220, 90, 190) } else { Color32::from_rgba_unmultiplied(249, 115, 22, 170) };
                p.add(Shape::convex_polygon(vec![pos2(x - sz * 0.25, yb), pos2(x + sz * 0.25, yb), pos2(x, yb - h)], colr, Stroke::NONE));
            }
        }
        4 => {
            let rr = Rect::from_center_size(q, vec2(sz * 4.5, sz * 4.0));
            p.rect_filled(rr, 6.0, Color32::from_rgba_unmultiplied(30, 90, 160, 90));
            p.rect_stroke(rr, 6.0, Stroke::new(2.0_f32, SKY), StrokeKind::Inside);
            for k in 0..6 {
                let ph = (time * 0.6 + k as f32 / 6.0).fract();
                p.circle_stroke(pos2(rr.left() + rr.width() * (0.15 + 0.13 * k as f32), rr.bottom() - ph * rr.height()), 2.0, Stroke::new(1.0_f32, Color32::from_white_alpha(120)));
            }
        }
        _ => {
            p.text(q + vec2(0.0, -sz * 2.0), Align2::CENTER_CENTER, "✓", FontId::new(sz * 1.8, theme::bold()), GREEN);
        }
    }
}

/// Okno w stylu ekranów kokpitu: ciemne tło, tytuł; zwraca wnętrze.
fn screen(p: &Painter, r: Rect, title: &str) -> Rect {
    p.rect_filled(r, 6.0, Color32::from_rgb(5, 8, 12));
    p.rect_stroke(r, 6.0, Stroke::new(1.0_f32, Color32::from_rgb(42, 50, 60)), StrokeKind::Inside);
    p.text(r.min + vec2(10.0, 8.0), Align2::LEFT_TOP, title, FontId::monospace(11.0), CYAN);
    p.line_segment([r.min + vec2(8.0, 26.0), pos2(r.right() - 8.0, r.top() + 26.0)], Stroke::new(1.0_f32, Color32::from_white_alpha(38)));
    Rect::from_min_max(r.min + vec2(10.0, 32.0), r.max - vec2(10.0, 10.0))
}

fn build_screen(p: &Painter, r: Rect, st: i32) {
    let inner = screen(p, r, "REJESTRATOR PARAMETRÓW · BUDOWA");
    let hi = |ids: &[i32]| ids.contains(&st);
    let dim = |on: bool| if on { 1.0 } else { 0.35 };
    let k = (inner.width() / 240.0).min(1.3);
    let o = inner.min;
    let at = |x: f32, y: f32| o + vec2(x * k, y * k);
    // z boku: elektronika, moduł pamięci, nadajnik
    let el = Rect::from_min_max(at(4.0, 18.0), at(124.0, 62.0));
    p.rect_filled(el, 0.0, ORANGE.gamma_multiply(dim(hi(&[0, 1, 5]))));
    if hi(&[1]) {
        p.rect_stroke(el, 0.0, Stroke::new(3.0_f32, VIOLET), StrokeKind::Outside);
    }
    p.text(el.center(), Align2::CENTER_CENTER, "elektronika", FontId::monospace(9.0), Color32::from_rgb(17, 17, 17));
    let a = dim(hi(&[0, 2, 3, 5]));
    let cs = Rect::from_min_max(at(126.0, 10.0), at(200.0, 60.0));
    p.rect_filled(cs, 10.0, ORANGE.gamma_multiply(a));
    for x in [14.0f32, 54.0] {
        p.rect_filled(Rect::from_min_max(at(126.0 + x, 10.0), at(132.0 + x, 60.0)), 0.0, Color32::from_rgb(244, 246, 248).gamma_multiply(a));
    }
    if hi(&[2, 3]) {
        p.rect_stroke(cs, 10.0, Stroke::new(3.0_f32, Color32::from_rgb(253, 230, 138)), StrokeKind::Outside);
    }
    p.text(pos2(cs.center().x, cs.bottom() + 8.0), Align2::CENTER_CENTER, "moduł pamięci", FontId::monospace(8.0), TEXT);
    let ulb = Rect::from_min_max(at(200.0, 28.0), at(230.0, 42.0));
    p.rect_filled(ulb, 4.0, Color32::from_rgb(217, 221, 226).gamma_multiply(dim(hi(&[0, 4, 5]))));
    if hi(&[4]) {
        p.rect_stroke(ulb, 4.0, Stroke::new(3.0_f32, CYAN), StrokeKind::Outside);
    }
    p.text(pos2(ulb.center().x, ulb.top() - 8.0), Align2::CENTER_CENTER, "nadajnik", FontId::monospace(8.0), TEXT);
    // przekrój modułu pamięci
    let c = at(50.0, 130.0);
    let a = dim(hi(&[2, 3]));
    let layers: [(f32, Color32, &str); 4] = [
        (46.0, ORANGE, "pancerz (stal lub tytan)"),
        (36.0, TEXT, "izolacja"),
        (26.0, Color32::from_rgb(243, 231, 177), "blok parafiny (pochłania ciepło)"),
        (0.0, Color32::from_rgb(21, 128, 61), "płytka z pamięcią"),
    ];
    for (rad, cl, _) in layers.iter().take(3) {
        p.circle_filled(c, rad * k, cl.gamma_multiply(a));
    }
    p.rect_filled(Rect::from_center_size(c, vec2(28.0, 12.0) * k), 0.0, layers[3].1.gamma_multiply(a));
    for x in [-9.0f32, -3.0, 3.0, 9.0] {
        p.rect_filled(Rect::from_center_size(c + vec2(x, 0.0) * k, vec2(4.0, 8.0) * k), 0.0, Color32::from_rgb(17, 24, 39).gamma_multiply(a));
    }
    let mut y = c.y - 40.0 * k;
    for (_, cl, name) in layers {
        p.circle_filled(pos2(c.x + 62.0 * k, y + 6.0), 4.5, cl.gamma_multiply(a));
        p.text(pos2(c.x + 62.0 * k + 10.0, y), Align2::LEFT_TOP, name, FontId::proportional(11.0), TEXT.gamma_multiply(a.max(0.6)));
        y += 22.0 * k;
    }
}

fn tests_screen(p: &Painter, r: Rect, s: &State) {
    let inner = screen(p, r, "PRÓBY MODUŁU PAMIĘCI");
    let cards = [("Uderzenie", "3400 g"), ("Przebicie", "227 kg z 3 m"), ("Zgniatanie", "22 kN · 5 min"), ("Pożar", "1100 °C · 60 min"), ("Głębia", "6000 m · 30 dni")];
    let mut y = inner.top();
    for (k, (name, val)) in cards.iter().enumerate() {
        let (done, now) = (s.test > k as i32, s.test == k as i32);
        let a = if done || now { 1.0 } else { 0.4 };
        let mark = if done { "✓ " } else if now { "▶ " } else { "· " };
        p.text(pos2(inner.left(), y), Align2::LEFT_TOP, format!("{mark}{name}"), if now { FontId::new(12.0, theme::bold()) } else { FontId::proportional(12.0) }, TEXT.gamma_multiply(a));
        p.text(pos2(inner.right(), y), Align2::RIGHT_TOP, *val, FontId::proportional(11.5), if now { Color32::from_rgb(253, 230, 138) } else { DIM.gamma_multiply(a) });
        y += 18.0;
        if now {
            let bar = Rect::from_min_size(pos2(inner.left(), y), vec2(inner.width(), 5.0));
            p.rect_filled(bar, 3.0, Color32::from_rgb(31, 41, 55));
            p.rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * s.test_p, 5.0)), 3.0, Color32::from_rgb(245, 158, 11));
            y += 10.0;
        }
        y += 6.0;
    }
    let ok = s.test >= 5;
    p.text(pos2(inner.left(), y + 4.0), Align2::LEFT_TOP, if ok { "PAMIĘĆ ODCZYTANA · ZAPIS KOMPLETNY ✓" } else { "pamięć: sprawdzana po próbach" }, FontId::new(11.5, theme::bold()), if ok { GREEN } else { DIM });
}

fn search_screen(p: &Painter, r: Rect, t: f32, st: i32) {
    let inner = screen(p, r, "POSZUKIWANIA");
    let g = Rect::from_min_size(inner.min, vec2(inner.width(), inner.height() - 22.0));
    let (w, h) = (g.width(), g.height());
    let at = |x: f32, y: f32| pos2(g.left() + x / 250.0 * w, g.top() + y / 150.0 * h);
    let k = w / 250.0;
    let clip = p.with_clip_rect(g);
    let ring = |c: Pos2, max: f32, cl: Color32, period: f32| rings(&clip, c, max * k, cl, period, t);
    let sat = |c: Pos2| {
        clip.rect_filled(Rect::from_center_size(c, vec2(8.0, 8.0) * k), 0.0, Color32::from_rgb(203, 213, 225));
        clip.rect_filled(Rect::from_center_size(c + vec2(-11.0, 0.0) * k, vec2(10.0, 4.0) * k), 0.0, SKY);
        clip.rect_filled(Rect::from_center_size(c + vec2(11.0, 0.0) * k, vec2(10.0, 4.0) * k), 0.0, SKY);
    };
    let note = |s: &str| {
        p.text(pos2(inner.left(), g.bottom() + 6.0), Align2::LEFT_TOP, s, FontId::proportional(11.0), DIM);
    };
    clip.rect_filled(g, 0.0, Color32::from_rgb(11, 18, 32));
    match st {
        i32::MIN..=0 => {
            clip.circle_filled(at(125.0, 270.0), 170.0 * k, Color32::from_rgb(15, 42, 68));
            sat(at(40.0, 22.0));
            sat(at(200.0, 30.0));
            let px = 110.0 + 20.0 * (t * 0.3).sin();
            clip.rect_filled(Rect::from_center_size(at(px, 80.0), vec2(28.0, 3.0) * k), 1.0, TEXT);
            ring(at(px, 80.0), 26.0, SKY, 1.5);
            note("pozycja nadawana przez cały lot");
        }
        1 => {
            clip.rect_filled(Rect::from_min_max(at(0.0, 110.0), at(250.0, 150.0)), 0.0, Color32::from_rgb(63, 58, 46));
            ring(at(112.0, 102.0), 40.0, VIOLET, 1.4);
            sat(at(190.0, 22.0));
            clip.line_segment([at(112.0, 100.0), at(186.0, 26.0)], Stroke::new(1.0_f32, VIOLET));
            clip.line_segment([at(194.0, 28.0), at(224.0, 104.0)], Stroke::new(1.0_f32, VIOLET));
            clip.rect_filled(Rect::from_min_max(at(214.0, 104.0), at(236.0, 114.0)), 0.0, Color32::from_rgb(203, 213, 225));
            note("ELT · 406 MHz → satelity → stacja ratownicza");
        }
        2..=4 => {
            clip.rect_filled(Rect::from_min_max(at(0.0, 26.0), at(250.0, 150.0)), 0.0, Color32::from_rgb(12, 58, 92));
            clip.rect_filled(Rect::from_min_max(at(0.0, 136.0), at(250.0, 150.0)), 0.0, Color32::from_rgb(75, 63, 47));
            if st <= 3 {
                clip.rect_filled(Rect::from_min_max(at(146.0, 126.0), at(160.0, 133.0)), 2.0, ORANGE);
                ring(at(153.0, 129.0), 60.0, PING, 1.0);
            }
            let ship_x = if st == 3 { 30.0 + (t * 18.0) % 190.0 } else { 150.0 };
            clip.add(Shape::convex_polygon(vec![at(ship_x - 18.0, 18.0), at(ship_x + 18.0, 18.0), at(ship_x + 13.0, 26.0), at(ship_x - 13.0, 26.0)], TEXT, Stroke::NONE));
            if st == 3 {
                clip.line_segment([at(ship_x - 14.0, 24.0), at(ship_x - 44.0, 80.0)], Stroke::new(1.0_f32, DIM));
                clip.rect_filled(Rect::from_min_max(at(ship_x - 50.0, 78.0), at(ship_x - 38.0, 83.0)), 2.0, GREEN);
            }
            if st == 4 {
                let s4 = crate::story::start(rc::stages(RecMode::Search), 4);
                let u = ((t - s4) / 5.0).clamp(0.0, 1.0);
                let ry = 30.0 + 90.0 * if u < 0.6 { u / 0.6 } else { 1.0 - (u - 0.6) / 0.4 };
                clip.line_segment([at(ship_x, 26.0), at(ship_x, ry + 26.0)], Stroke::new(1.0_f32, DIM));
                clip.rect_filled(Rect::from_min_max(at(ship_x - 8.0, ry + 26.0), at(ship_x + 8.0, ry + 36.0)), 2.0, Color32::from_rgb(234, 179, 8));
                clip.rect_filled(Rect::from_min_max(at(ship_x - 5.0, ry + 36.0), at(ship_x + 5.0, ry + 41.0)), 1.0, ORANGE);
            }
            note(match st {
                2 => "pisk 37,5 kHz co sekundę, przez 90 dni",
                3 => "hydrofon ciągnięty za statkiem",
                _ => "robot podwodny wynosi rejestrator",
            });
        }
        _ => {
            clip.rect_filled(g, 0.0, Color32::from_rgb(17, 24, 39));
            clip.rect_filled(Rect::from_min_max(at(20.0, 90.0), at(230.0, 140.0)), 4.0, Color32::from_rgb(55, 65, 81));
            clip.rect_filled(Rect::from_min_max(at(40.0, 70.0), at(80.0, 92.0)), 3.0, ORANGE);
            clip.rect_filled(Rect::from_min_max(at(130.0, 30.0), at(220.0, 88.0)), 3.0, Color32::from_rgb(5, 8, 12));
            let pts: Vec<Pos2> = (0..40).map(|i| at(134.0 + i as f32 * 2.1, 60.0 + 18.0 * ((t * 1.5 + i as f32 * 0.3).sin()))).collect();
            clip.add(Shape::line(pts, Stroke::new(1.2_f32, GREEN)));
            note("odczyt pamięci i odtworzenie lotu");
        }
    }
}
