//! Nakładka modułu „Czarne skrzynki”: prześwietlone rejestratory i przewody, dane i dźwięk płynące do
//! ogona, sygnały nadajników, efekty prób wytrzymałości oraz panele (zapis FDR, ścieżki CVR, budowa,
//! próby, poszukiwania, panel RCDR nad głowami pilotów).

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use super::cockpit::{col, Dock};
use super::theme;
use crate::app::App;
use crate::rec::{self, RecMode};
use crate::story;

const ORANGE: Color32 = Color32::from_rgb(242, 106, 27);

pub fn rec_state(app: &App) -> Option<(RecMode, rec::State, f32)> {
    let story::Story::Rec(m) = app.tab().story? else { return None };
    let run = app.target.on(crate::lesson::EP::Run) && m != RecMode::Home;
    let t = if run { app.story_t } else { -1.0 };
    Some((m, rec::state(m, t), t))
}

/// Kropki płynące wzdłuż przewodu (punkty w układzie samolotu).
fn flow(app: &App, p: &Painter, path: &[Vec3], c: Color32, speed: f32, n: usize) {
    let world = app.scene.nodes[crate::model::a350::node::STATIC as usize];
    let pts: Vec<Pos2> = path.iter().filter_map(|q| app.project(world.transform_point3(*q))).collect();
    if pts.len() != path.len() {
        return;
    }
    p.add(Shape::line(pts.clone(), Stroke::new(2.0_f32, c.gamma_multiply(0.35))));
    let total: f32 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    for i in 0..n {
        let mut d = ((app.time as f32) * speed * 0.08 + i as f32 / n as f32).fract() * total;
        for w in pts.windows(2) {
            let l = (w[1] - w[0]).length();
            if d <= l {
                p.circle_filled(w[0] + (w[1] - w[0]) * (d / l.max(1e-3)), 2.8, c);
                break;
            }
            d -= l;
        }
    }
}

/// Rozchodzące się kręgi (sygnał radiowy albo dźwiękowy).
fn rings(p: &Painter, c: Pos2, max: f32, colr: Color32, period: f32, time: f32) {
    for k in 0..3 {
        let u = ((time + k as f32 * period / 3.0) % period) / period;
        p.circle_stroke(c, 4.0 + u * max, Stroke::new(1.8_f32, colr.gamma_multiply(1.0 - u)));
    }
}

pub fn draw(app: &App, ui: &egui::Ui) {
    let Some((mode, st, t)) = rec_state(app) else { return };
    let p = ui.painter().with_clip_rect(app.scene.rect);
    let world = app.scene.nodes[crate::model::a350::node::STATIC as usize];
    let pr = |q: Vec3| app.project(world.transform_point3(q));
    let time = app.time as f32;
    // prześwietlone rejestratory w ogonie
    for (pos, g, name) in [(rec::FDR_P, st.fdr_glow, "FDR"), (rec::CVR_P, st.cvr_glow, "CVR")] {
        if g <= 0.01 {
            continue;
        }
        if let (Some(a), Some(b)) = (pr(pos + Vec3::new(-0.45, -0.12, 0.0)), pr(pos + Vec3::new(0.27, 0.12, 0.0))) {
            let r = Rect::from_two_pos(a, b).expand(3.0);
            p.rect_filled(r, 3.0, ORANGE.gamma_multiply(0.25 + 0.5 * g));
            p.rect_stroke(r, 3.0, Stroke::new(1.5_f32, ORANGE.gamma_multiply(0.6 + 0.4 * g)), egui::StrokeKind::Outside);
            if g > 0.5 && r.width() > 18.0 {
                p.text(r.center(), Align2::CENTER_CENTER, name, FontId::new(11.0, theme::bold()), Color32::BLACK);
            }
        }
    }
    let sky = Color32::from_rgb(56, 189, 248);
    if st.sensors || st.to_dau {
        for path in rec::sensor_paths() {
            flow(app, &p, &path, sky, 5.0, 18);
        }
    }
    if st.sensors && st.stage == 0 {
        for s in rec::sensors() {
            if let Some(c) = pr(s) {
                rings(&p, c, 18.0, sky, 1.2, time);
            }
        }
    }
    if st.to_fdr {
        flow(app, &p, &rec::fdr_path(), Color32::from_rgb(245, 158, 11), 6.0, 40);
    }
    if st.mic {
        flow(app, &p, &rec::mic_path(), sky, 2.0, 10);
        if let Some(c) = pr(rec::MIC_P) {
            rings(&p, c, 14.0, sky, 0.9, time);
        }
    }
    if st.to_cvr {
        flow(app, &p, &rec::cvr_path(), Color32::from_rgb(167, 139, 250), 6.0, 40);
    }
    if mode == RecMode::Build && st.stage == 0 {
        flow(app, &p, &rec::to_bench_path(), sky, 1.4, 8);
    }
    // nadajniki: ELT (śledzenie, sygnał do satelitów) i pisk spod wody
    if st.elt > 0 {
        if let Some(c) = pr(rec::elt_ant() + Vec3::Y * 0.2) {
            let (m, cl) = if st.elt == 1 { (40.0, sky) } else { (90.0, Color32::from_rgb(167, 139, 250)) };
            rings(&p, c, m, cl, 1.5, time);
        }
    }
    if st.ping {
        if let Some(c) = pr(rec::FDR_P) {
            rings(&p, c, 60.0, Color32::from_rgb(251, 146, 60), 1.0, time);
        }
    }
    // próby wytrzymałości: efekty przy module na stanowisku
    if mode == RecMode::Tests && st.test >= 0 {
        let base = rec::test_p() + Vec3::Y * 0.085;
        if let Some(c) = pr(base) {
            let s = pr(base + Vec3::Y * 0.1).map(|q| (q - c).length()).unwrap_or(20.0).max(6.0);
            let u = st.test_p;
            match st.test {
                0 => {
                    let x = c.x - s * 6.0 * (1.0 - (u * 3.0).min(1.0));
                    p.line_segment([pos2(x - s * 2.0, c.y), pos2(x, c.y)], Stroke::new(3.0_f32, Color32::from_rgb(239, 68, 68)));
                    if u > 0.33 && u < 0.45 {
                        p.circle_filled(c, s * 2.5, Color32::from_rgba_unmultiplied(255, 240, 200, 120));
                    }
                    p.rect_filled(Rect::from_center_size(pos2(c.x + s * 1.3, c.y), vec2(s * 0.4, s * 4.0)), 2.0, Color32::from_rgb(120, 128, 138));
                }
                1 => {
                    let y = c.y - s * 6.0 * (1.0 - (u * 2.0).min(1.0)) - s * 1.2;
                    p.rect_filled(Rect::from_center_size(pos2(c.x, y - s * 1.2), vec2(s * 2.2, s * 1.6)), 2.0, Color32::from_rgb(90, 96, 104));
                    p.add(Shape::convex_polygon(vec![pos2(c.x - s * 0.3, y - s * 0.4), pos2(c.x + s * 0.3, y - s * 0.4), pos2(c.x, y + s * 0.4)], Color32::from_rgb(200, 205, 212), Stroke::NONE));
                }
                2 => {
                    let gap = s * (2.2 - 0.6 * (u * 4.0).min(1.0));
                    for sg in [-1.0f32, 1.0] {
                        p.rect_filled(Rect::from_center_size(pos2(c.x, c.y + sg * gap), vec2(s * 4.0, s * 0.5)), 2.0, Color32::from_rgb(110, 116, 124));
                    }
                }
                3 => {
                    for k in 0..14 {
                        let ph = (time * 2.2 + k as f32 * 0.37).fract();
                        let x = c.x + (k as f32 - 7.0) * s * 0.3 + (time * 5.0 + k as f32).sin() * s * 0.1;
                        let h = s * (1.4 + 1.2 * (1.0 - ph));
                        let yb = c.y + s * 0.8;
                        let colr = if k % 3 == 0 { Color32::from_rgba_unmultiplied(255, 220, 90, 190) } else { Color32::from_rgba_unmultiplied(249, 115, 22, 170) };
                        p.add(Shape::convex_polygon(vec![pos2(x - s * 0.25, yb), pos2(x + s * 0.25, yb), pos2(x, yb - h)], colr, Stroke::NONE));
                    }
                }
                4 => {
                    let r = Rect::from_center_size(c, vec2(s * 4.5, s * 4.0));
                    p.rect_filled(r, 6.0, Color32::from_rgba_unmultiplied(30, 90, 160, 90));
                    p.rect_stroke(r, 6.0, Stroke::new(2.0_f32, Color32::from_rgb(56, 189, 248)), egui::StrokeKind::Inside);
                    for k in 0..6 {
                        let ph = (time * 0.6 + k as f32 / 6.0).fract();
                        p.circle_stroke(pos2(r.left() + r.width() * (0.15 + 0.13 * k as f32), r.bottom() - ph * r.height()), 2.0, Stroke::new(1.0_f32, Color32::from_white_alpha(120)));
                    }
                }
                _ => {
                    p.text(c + vec2(0.0, -s * 2.0), Align2::CENTER_CENTER, "✓", FontId::new(s * 1.8, theme::bold()), Color32::from_rgb(34, 197, 94));
                }
            }
        }
    }
    // panel w doku i panel RCDR
    let dock = Dock::new(app.scene.rect, theme::TOP_BAR_H);
    let panel = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), dock.nd.width() * 1.0));
    match mode {
        RecMode::Data => data_screen(&p, panel, t.max(0.0), st.stage),
        RecMode::Voice => {
            voice_screen(&p, panel, t.max(0.0), st.stage);
            let pressing = st.stage == 4 && {
                let s0 = t - story::start(rec::stages(RecMode::Voice), 4);
                s0 % 4.0 > 1.5 && s0 % 4.0 < 2.3
            };
            rcdr(&p, Rect::from_min_size(pos2(dock.pfd.left(), dock.pfd.top()), vec2(dock.pfd.width(), 92.0)), pressing);
        }
        RecMode::Build => build_screen(&p, panel, st.stage),
        RecMode::Tests => tests_screen(&p, panel, &st),
        RecMode::Search => search_screen(&p, panel, t.max(0.0), st.stage),
        RecMode::Home => {}
    }
    if mode != RecMode::Home {
        super::elec_ui::caption(&p, app.scene.rect, rec::stages(mode), st.stage);
    }
}

/// Okno panelu w stylu ekranów kokpitu: ciemne tło, niebieski tytuł; zwraca wnętrze.
fn screen(p: &Painter, r: Rect, title: &str) -> Rect {
    p.rect_filled(r, 6.0, Color32::from_rgb(5, 8, 12));
    p.rect_stroke(r, 6.0, Stroke::new(1.0_f32, Color32::from_rgb(42, 50, 60)), egui::StrokeKind::Inside);
    p.text(r.min + vec2(10.0, 8.0), Align2::LEFT_TOP, title, FontId::monospace(11.0), col::CYAN);
    p.line_segment([r.min + vec2(8.0, 26.0), pos2(r.right() - 8.0, r.top() + 26.0)], Stroke::new(1.0_f32, Color32::from_white_alpha(38)));
    Rect::from_min_max(r.min + vec2(10.0, 32.0), r.max - vec2(10.0, 10.0))
}

/// Pętla zapisu 25 godzin: głowica zapisu i nadpisywany najstarszy zapis.
fn loop_bar(p: &Painter, r: Rect, k: f32, c: Color32) {
    let bar = Rect::from_min_size(r.min, vec2(r.width(), 12.0));
    p.rect_filled(bar, 3.0, Color32::from_rgb(31, 41, 55));
    let x = bar.left() + bar.width() * k;
    p.rect_filled(Rect::from_min_max(bar.min, pos2(x, bar.bottom())), 3.0, c.gamma_multiply(0.85));
    p.rect_filled(Rect::from_min_max(pos2(x, bar.top()), bar.max), 0.0, c.gamma_multiply(0.35));
    p.line_segment([pos2(x, bar.top() - 3.0), pos2(x, bar.bottom() + 3.0)], Stroke::new(2.0_f32, Color32::WHITE));
    p.text(pos2(bar.left(), bar.bottom() + 3.0), Align2::LEFT_TOP, "25 h – najstarszy zapis nadpisywany", FontId::monospace(9.0), Color32::from_rgb(156, 163, 175));
}

fn data_screen(p: &Painter, r: Rect, t: f32, st: i32) {
    let rec_on = st >= 3;
    let inner = screen(p, r, &format!("FDR · ZAPIS DANYCH {}", if rec_on { "● REC" } else { "" }));
    type F = fn(f32) -> f32;
    let ch: [(&str, &str, [u8; 3], F, f32, f32, usize); 4] = [
        ("WYSOKOŚĆ", "ft", [34, 197, 94], |u| 37000.0 + 60.0 * (u * 0.9).sin() + 25.0 * (u * 3.1).sin(), 36800.0, 37200.0, 0),
        ("PRĘDKOŚĆ", "kt", [56, 189, 248], |u| 278.0 + 4.0 * (u * 0.7).sin() + 1.5 * (u * 4.3).sin(), 268.0, 288.0, 0),
        ("PRZECHYLENIE", "°", [245, 158, 11], |u| 22.0 * (u * 0.35).sin().max(0.0).powf(0.6) + 1.5 * (u * 2.7).sin(), -10.0, 30.0, 1),
        ("N1 SILNIKÓW", "%", [167, 139, 250], |u| 84.0 + 1.2 * (u * 0.5).sin() + 0.4 * (u * 3.7).sin(), 80.0, 88.0, 1),
    ];
    let h = (inner.height() - 40.0) / 4.0;
    for (i, (name, unit, c, f, lo, hi, dp)) in ch.iter().enumerate() {
        let y0 = inner.top() + i as f32 * h;
        let colr = Color32::from_rgb(c[0], c[1], c[2]);
        p.text(pos2(inner.left(), y0), Align2::LEFT_TOP, *name, FontId::monospace(9.5), colr);
        p.text(pos2(inner.right(), y0), Align2::RIGHT_TOP, format!("{:.*} {unit}", *dp, f(t)), FontId::monospace(9.5), Color32::from_rgb(229, 231, 235));
        let g = Rect::from_min_size(pos2(inner.left(), y0 + 13.0), vec2(inner.width(), h - 17.0));
        p.rect_filled(g, 0.0, Color32::from_rgb(11, 17, 24));
        let n = 60;
        let pts: Vec<Pos2> = (0..n)
            .map(|k| {
                let u = t - (n - 1 - k) as f32 * 0.1;
                let v = ((f(u) - lo) / (hi - lo)).clamp(0.0, 1.0);
                pos2(g.left() + g.width() * k as f32 / (n - 1) as f32, g.bottom() - 2.0 - v * (g.height() - 4.0))
            })
            .collect();
        p.add(Shape::line(pts, Stroke::new(1.4_f32, if rec_on { colr } else { colr.gamma_multiply(0.55) })));
    }
    let yb = inner.bottom() - 36.0;
    p.text(pos2(inner.left(), yb), Align2::LEFT_TOP, "…i kilka tysięcy innych parametrów", FontId::monospace(9.0), Color32::from_rgb(156, 163, 175));
    if st >= 4 {
        loop_bar(p, Rect::from_min_size(pos2(inner.left(), yb + 14.0), vec2(inner.width(), 20.0)), (t * 0.05) % 1.0, Color32::from_rgb(249, 115, 22));
    }
}

fn voice_screen(p: &Painter, r: Rect, t: f32, st: i32) {
    let inner = screen(p, r, &format!("CVR · 4 ŚCIEŻKI {}", if st >= 2 { "● REC" } else { "" }));
    let noise = |a: f32| {
        let x = (a * 12.9898).sin() * 43758.547;
        x - x.floor()
    };
    let tracks: [(&str, [u8; 3]); 4] = [("KAPITAN", [56, 189, 248]), ("PIERWSZY OFICER", [34, 197, 94]), ("TRZECI CZŁONEK ZAŁOGI", [167, 139, 250]), ("MIKROFON KOKPITU", [245, 158, 11])];
    let talk = |k: usize, u: f32| match k {
        0 => (u * 0.9).sin() > 0.3,
        1 => (u * 0.9 + 2.6).sin() > 0.4,
        2 => (u * 0.37 + 1.0).sin() > 0.85,
        _ => true,
    };
    let h = (inner.height() - 40.0) / 4.0;
    for (k, (name, c)) in tracks.iter().enumerate() {
        let y0 = inner.top() + k as f32 * h;
        let colr = Color32::from_rgb(c[0], c[1], c[2]);
        p.text(pos2(inner.left(), y0), Align2::LEFT_TOP, *name, FontId::monospace(9.5), colr);
        let g = Rect::from_min_size(pos2(inner.left(), y0 + 13.0), vec2(inner.width(), h - 17.0));
        p.rect_filled(g, 0.0, Color32::from_rgb(11, 17, 24));
        let n = 70;
        for i in 0..n {
            let u = t - (n - 1 - i) as f32 * 0.06;
            let step = (u * 16.0).floor();
            let base = if k == 3 { 0.18 + 0.12 * noise(step + 7.0) } else { 0.04 };
            let a = if talk(k, u) { 0.35 + 0.6 * noise(step * 3.0 + k as f32) } else { base };
            let hh = (a * (g.height() - 2.0)).max(1.0);
            let x = g.left() + g.width() * i as f32 / n as f32;
            p.rect_filled(Rect::from_center_size(pos2(x + g.width() / n as f32 / 2.0, g.center().y), vec2(g.width() / n as f32 - 1.0, hh)), 0.0, colr.gamma_multiply(0.85));
        }
    }
    if st >= 3 {
        loop_bar(p, Rect::from_min_size(pos2(inner.left(), inner.bottom() - 22.0), vec2(inner.width(), 20.0)), (t * 0.05) % 1.0, Color32::from_rgb(167, 139, 250));
    }
}

/// Panel RCDR nad głowami pilotów: GND CTL, CVR ERASE (wciśnięty w etapie kasowania), CVR TEST.
fn rcdr(p: &Painter, r: Rect, pressing: bool) {
    p.rect_filled(r, 6.0, Color32::from_rgb(52, 57, 64));
    p.text(pos2(r.left() + 10.0, r.top() + 8.0), Align2::LEFT_TOP, "RCDR", FontId::monospace(10.0), Color32::from_rgb(230, 232, 235));
    let w = r.width() / 3.0;
    for (i, (label, lit)) in [("GND CTL", false), ("CVR ERASE", pressing), ("CVR TEST", false)].iter().enumerate() {
        let c = pos2(r.left() + w * (i as f32 + 0.5), r.top() + 52.0);
        let b = Rect::from_center_size(c, vec2(40.0, 34.0));
        p.rect_filled(b, 3.0, if *lit { Color32::from_rgb(70, 75, 82) } else { Color32::from_rgb(28, 31, 35) });
        p.rect_stroke(b, 3.0, Stroke::new(1.0_f32, Color32::from_rgb(110, 116, 124)), egui::StrokeKind::Inside);
        if i == 0 {
            p.text(b.center() + vec2(0.0, 8.0), Align2::CENTER_CENTER, "ON", FontId::monospace(8.5), col::CYAN.gamma_multiply(0.4));
        }
        if *lit {
            p.rect_stroke(b.shrink(4.0), 2.0, Stroke::new(1.5_f32, Color32::WHITE), egui::StrokeKind::Inside);
        }
        p.text(pos2(c.x, b.top() - 7.0), Align2::CENTER_CENTER, *label, FontId::monospace(8.0), Color32::from_rgb(220, 224, 228));
    }
}

fn build_screen(p: &Painter, r: Rect, st: i32) {
    let inner = screen(p, r, "REJESTRATOR DANYCH · BUDOWA");
    let hi = |ids: &[i32]| ids.contains(&st);
    let dim = |on: bool| if on { 1.0 } else { 0.35 };
    let o = inner.min;
    // widok z boku: elektronika, moduł pamięci, nadajnik
    let el = Rect::from_min_size(o + vec2(4.0, 18.0), vec2(120.0, 44.0));
    p.rect_filled(el, 0.0, ORANGE.gamma_multiply(dim(hi(&[0, 1, 5]))));
    if hi(&[1]) {
        p.rect_stroke(el, 0.0, Stroke::new(3.0_f32, Color32::from_rgb(167, 139, 250)), egui::StrokeKind::Outside);
    }
    p.text(el.center(), Align2::CENTER_CENTER, "elektronika", FontId::monospace(9.0), Color32::from_rgb(17, 17, 17));
    let cs = Rect::from_min_size(o + vec2(126.0, 10.0), vec2(74.0, 50.0));
    p.rect_filled(cs, 10.0, ORANGE.gamma_multiply(dim(hi(&[0, 2, 3, 5]))));
    p.rect_filled(Rect::from_min_size(cs.min + vec2(14.0, 0.0), vec2(6.0, 50.0)), 0.0, Color32::from_rgb(244, 246, 248).gamma_multiply(dim(hi(&[0, 2, 3, 5]))));
    p.rect_filled(Rect::from_min_size(cs.min + vec2(54.0, 0.0), vec2(6.0, 50.0)), 0.0, Color32::from_rgb(244, 246, 248).gamma_multiply(dim(hi(&[0, 2, 3, 5]))));
    if hi(&[2, 3]) {
        p.rect_stroke(cs, 10.0, Stroke::new(3.0_f32, Color32::from_rgb(253, 230, 138)), egui::StrokeKind::Outside);
    }
    p.text(pos2(cs.center().x, cs.bottom() + 8.0), Align2::CENTER_CENTER, "moduł pamięci", FontId::monospace(8.0), Color32::from_rgb(229, 231, 235));
    let ulb = Rect::from_min_size(o + vec2(200.0, 28.0), vec2(30.0, 14.0));
    p.rect_filled(ulb, 4.0, Color32::from_rgb(217, 221, 226).gamma_multiply(dim(hi(&[0, 4, 5]))));
    if hi(&[4]) {
        p.rect_stroke(ulb, 4.0, Stroke::new(3.0_f32, col::CYAN), egui::StrokeKind::Outside);
    }
    p.text(pos2(ulb.center().x, ulb.top() - 8.0), Align2::CENTER_CENTER, "nadajnik", FontId::monospace(8.0), Color32::from_rgb(229, 231, 235));
    // przekrój modułu pamięci
    let c = o + vec2(50.0, 130.0);
    let a = dim(hi(&[2, 3]));
    let layers: [(f32, Color32, &str); 3] = [(46.0, ORANGE, "pancerz (stal lub tytan)"), (36.0, Color32::from_rgb(229, 231, 235), "izolacja"), (26.0, Color32::from_rgb(243, 231, 177), "blok parafiny (pochłania ciepło)")];
    for (rad, cl, _) in layers {
        p.circle_filled(c, rad, cl.gamma_multiply(a));
    }
    p.rect_filled(Rect::from_center_size(c, vec2(28.0, 12.0)), 0.0, Color32::from_rgb(21, 128, 61).gamma_multiply(a));
    for x in [-9.0f32, -3.0, 3.0, 9.0] {
        p.rect_filled(Rect::from_center_size(c + vec2(x, 0.0), vec2(4.0, 8.0)), 0.0, Color32::from_rgb(17, 24, 39).gamma_multiply(a));
    }
    let mut y = c.y - 40.0;
    for (_, cl, name) in layers.iter().map(|l| (l.0, l.1, l.2)).chain(std::iter::once((0.0, Color32::from_rgb(21, 128, 61), "płytka z pamięcią"))) {
        p.circle_filled(pos2(c.x + 62.0, y + 5.0), 4.5, cl.gamma_multiply(a));
        p.text(pos2(c.x + 72.0, y), Align2::LEFT_TOP, name, FontId::proportional(10.5), Color32::from_rgb(229, 231, 235).gamma_multiply(a.max(0.6)));
        y += 22.0;
    }
}

fn tests_screen(p: &Painter, r: Rect, s: &rec::State) {
    let inner = screen(p, r, "PRÓBY MODUŁU PAMIĘCI");
    let cards = [("Uderzenie", "3400 g"), ("Przebicie", "227 kg z 3 m"), ("Zgniatanie", "22 kN · 5 min"), ("Pożar", "1100 °C · 60 min"), ("Głębia", "6000 m · 30 dni")];
    let mut y = inner.top();
    for (k, (name, val)) in cards.iter().enumerate() {
        let (done, now) = (s.test > k as i32, s.test == k as i32);
        let a = if s.test < 0 || done || now { 1.0 } else { 0.4 };
        let mark = if done { "✓ " } else if now { "▶ " } else { "· " };
        p.text(pos2(inner.left(), y), Align2::LEFT_TOP, format!("{mark}{name}"), if now { FontId::new(12.0, theme::bold()) } else { FontId::proportional(12.0) }, Color32::from_rgb(229, 231, 235).gamma_multiply(a));
        p.text(pos2(inner.right(), y), Align2::RIGHT_TOP, *val, FontId::proportional(11.5), if now { Color32::from_rgb(253, 230, 138) } else { Color32::from_rgb(156, 163, 175).gamma_multiply(a) });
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
    p.text(pos2(inner.left(), y + 6.0), Align2::LEFT_TOP, if ok { "PAMIĘĆ ODCZYTANA · ZAPIS KOMPLETNY ✓" } else { "pamięć: sprawdzana po próbach" }, FontId::new(11.5, theme::bold()), if ok { Color32::from_rgb(34, 197, 94) } else { Color32::from_rgb(156, 163, 175) });
}

fn search_screen(p: &Painter, r: Rect, t: f32, st: i32) {
    let inner = screen(p, r, "POSZUKIWANIA");
    let g = Rect::from_min_size(inner.min, vec2(inner.width(), inner.width() * 0.62));
    let (w, h) = (g.width(), g.height());
    let at = |x: f32, y: f32| pos2(g.left() + x / 250.0 * w, g.top() + y / 150.0 * h);
    let k = w / 250.0;
    let ring = |c: Pos2, max: f32, cl: Color32, period: f32| rings(p, c, max * k, cl, period, t);
    let sat = |c: Pos2| {
        p.rect_filled(Rect::from_center_size(c, vec2(8.0, 8.0) * k), 0.0, Color32::from_rgb(203, 213, 225));
        p.rect_filled(Rect::from_center_size(c + vec2(-11.0, 0.0) * k, vec2(10.0, 4.0) * k), 0.0, Color32::from_rgb(56, 189, 248));
        p.rect_filled(Rect::from_center_size(c + vec2(11.0, 0.0) * k, vec2(10.0, 4.0) * k), 0.0, Color32::from_rgb(56, 189, 248));
    };
    let note = |s: &str| {
        p.text(pos2(inner.left(), g.bottom() + 6.0), Align2::LEFT_TOP, s, FontId::proportional(11.0), Color32::from_rgb(156, 163, 175));
    };
    p.rect_filled(g, 0.0, Color32::from_rgb(11, 18, 32));
    let clip = p.with_clip_rect(g);
    match st {
        i32::MIN..=0 => {
            clip.circle_filled(at(125.0, 270.0), 170.0 * k, Color32::from_rgb(15, 42, 68));
            sat(at(40.0, 22.0));
            sat(at(200.0, 30.0));
            let px = 110.0 + 20.0 * (t * 0.3).sin();
            clip.rect_filled(Rect::from_center_size(at(px, 80.0), vec2(28.0, 3.0) * k), 1.0, Color32::from_rgb(229, 231, 235));
            ring(at(px, 80.0), 26.0, Color32::from_rgb(56, 189, 248), 1.5);
            note("pozycja co minutę przez satelity");
        }
        1 => {
            clip.rect_filled(Rect::from_min_max(at(0.0, 110.0), at(250.0, 150.0)), 0.0, Color32::from_rgb(63, 58, 46));
            ring(at(112.0, 102.0), 40.0, Color32::from_rgb(167, 139, 250), 1.4);
            sat(at(190.0, 22.0));
            clip.line_segment([at(112.0, 100.0), at(186.0, 26.0)], Stroke::new(1.0_f32, Color32::from_rgb(167, 139, 250)));
            clip.line_segment([at(194.0, 28.0), at(224.0, 104.0)], Stroke::new(1.0_f32, Color32::from_rgb(167, 139, 250)));
            clip.rect_filled(Rect::from_min_max(at(214.0, 104.0), at(236.0, 114.0)), 0.0, Color32::from_rgb(203, 213, 225));
            note("ELT · 406 MHz → satelity → stacja ratownicza");
        }
        2..=4 => {
            clip.rect_filled(Rect::from_min_max(at(0.0, 26.0), at(250.0, 150.0)), 0.0, Color32::from_rgb(12, 58, 92));
            clip.rect_filled(Rect::from_min_max(at(0.0, 136.0), at(250.0, 150.0)), 0.0, Color32::from_rgb(75, 63, 47));
            clip.rect_filled(Rect::from_min_max(at(146.0, 126.0), at(160.0, 133.0)), 2.0, ORANGE);
            if st <= 3 {
                ring(at(153.0, 129.0), 60.0, Color32::from_rgb(251, 146, 60), 1.0);
            }
            let ship_x = if st == 3 { 30.0 + (t * 18.0) % 190.0 } else { 150.0 };
            clip.add(Shape::convex_polygon(vec![at(ship_x - 18.0, 18.0), at(ship_x + 18.0, 18.0), at(ship_x + 13.0, 26.0), at(ship_x - 13.0, 26.0)], Color32::from_rgb(229, 231, 235), Stroke::NONE));
            if st == 3 {
                clip.line_segment([at(ship_x - 14.0, 24.0), at(ship_x - 44.0, 80.0)], Stroke::new(1.0_f32, Color32::from_rgb(156, 163, 175)));
                clip.rect_filled(Rect::from_min_max(at(ship_x - 50.0, 78.0), at(ship_x - 38.0, 83.0)), 2.0, Color32::from_rgb(34, 197, 94));
            }
            if st == 4 {
                let s4 = story::start(rec::stages(RecMode::Search), 4);
                let u = ((t - s4) / 5.0).clamp(0.0, 1.0);
                let ry = 30.0 + 90.0 * if u < 0.6 { u / 0.6 } else { 1.0 - (u - 0.6) / 0.4 };
                clip.line_segment([at(ship_x, 26.0), at(ship_x, ry + 26.0)], Stroke::new(1.0_f32, Color32::from_rgb(156, 163, 175)));
                clip.rect_filled(Rect::from_min_max(at(ship_x - 8.0, ry + 26.0), at(ship_x + 8.0, ry + 36.0)), 2.0, Color32::from_rgb(234, 179, 8));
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
            clip.add(Shape::line(pts, Stroke::new(1.2_f32, Color32::from_rgb(34, 197, 94))));
            note("odczyt pamięci i odtworzenie lotu");
        }
    }
}
