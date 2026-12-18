//! Nakładki sceny silnika: cząstki powietrza, porcja śledzona przez silnik, płaszczyzna przekroju,
//! strzałki sił, płomienie i iskry, podpisy części oraz ramki z wykresami i wskaźnikami.

use std::f32::consts::TAU;

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use super::theme;
use crate::app::App;
use crate::engine_scene::{failure_of, layout_of, scenario_of, EngScene, HOT};
use super::particles::{Dot, DotLook};
use crate::lesson::{EMode, EP};
use crate::model::engine::{EPart, Layout};
use crate::sim;

fn heat(t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let stops = [(0.0, [56, 120, 255]), (0.3, [40, 210, 230]), (0.55, [250, 220, 70]), (0.8, [255, 130, 40]), (1.0, [255, 50, 40])];
    for w in stops.windows(2) {
        if t <= w[1].0 {
            let k = (t - w[0].0) / (w[1].0 - w[0].0);
            let c = |i: usize| (w[0].1[i] as f32 + (w[1].1[i] as f32 - w[0].1[i] as f32) * k) as u8;
            return Color32::from_rgb(c(0), c(1), c(2));
        }
    }
    Color32::from_rgb(255, 50, 40)
}

pub(crate) fn txt(p: &egui::Painter, at: Pos2, a: Align2, s: impl ToString, size: f32, c: Color32) {
    p.text(at, a, s.to_string(), FontId::proportional(size), c);
}

pub(crate) fn bold(p: &egui::Painter, at: Pos2, a: Align2, s: impl ToString, size: f32, c: Color32) {
    p.text(at, a, s.to_string(), FontId::new(size, theme::bold()), c);
}

/// Ramka z wynikami w panelu bocznym pod tytułem zakładki (na całą szerokość); zwraca malarza ramki
/// i jej wnętrze. Szerokość `_w` z czasów ramek w scenie – ramka ma teraz szerokość panelu.
/// Tytuł taki sam jak tytuł zakładki (tuż nad ramką) – pomijany.
pub(crate) fn panel(app: &App, p: &egui::Painter, _w: f32, h: f32, title: &str) -> (egui::Painter, Rect) {
    let named = app.loc.module.is_none() || title != app.tab().title;
    let head = if named { 32.0 } else { 14.0 };
    let (cp, rect) = super::card::alloc(p.ctx(), h - 32.0 + head);
    cp.rect_filled(rect, 12.0, Color32::from_white_alpha(9));
    cp.rect_stroke(rect, 12.0, Stroke::new(1.0_f32, Color32::from_white_alpha(22)), egui::StrokeKind::Inside);
    if named {
        bold(&cp, rect.left_top() + vec2(14.0, 10.0), Align2::LEFT_TOP, title, 13.0, theme::PAPER);
    }
    let inner = Rect::from_min_max(rect.min + vec2(14.0, head), rect.max - vec2(14.0, 12.0));
    (cp, inner)
}

/// Wykres liniowy w prostokącie.
fn chart(p: &egui::Painter, r: Rect, xr: (f32, f32), yr: (f32, f32), series: &[(&[(f32, f32)], Color32)], marker: Option<f32>, ylabel: &str) {
    p.rect_filled(r, 6.0, Color32::from_white_alpha(6));
    let map = |x: f32, y: f32| pos2(r.left() + (x - xr.0) / (xr.1 - xr.0) * r.width(), r.bottom() - (y - yr.0) / (yr.1 - yr.0) * r.height());
    for (pts, c) in series {
        let line: Vec<Pos2> = pts.iter().map(|&(x, y)| map(x, y.clamp(yr.0, yr.1))).collect();
        if line.len() > 1 {
            p.add(Shape::line(line, Stroke::new(2.0_f32, *c)));
        }
    }
    if let Some(x) = marker {
        let a = map(x, yr.0);
        p.line_segment([a, pos2(a.x, r.top())], Stroke::new(1.5_f32, Color32::from_rgb(244, 114, 182)));
    }
    txt(p, r.left_top() + vec2(4.0, 2.0), Align2::LEFT_TOP, ylabel, 11.0, theme::PAPER_3);
}

fn bar(p: &egui::Painter, r: Rect, frac: f32, c: Color32) {
    p.rect_filled(r, 3.0, Color32::from_white_alpha(14));
    let mut f = r;
    f.set_width(r.width() * frac.clamp(0.0, 1.0));
    p.rect_filled(f, 3.0, c);
}

/// Strzałka w przestrzeni ekranu.
fn arrow(p: &egui::Painter, a: Pos2, b: Pos2, c: Color32, w: f32) {
    p.line_segment([a, b], Stroke::new(w, c));
    let d = (b - a).normalized();
    let n = vec2(-d.y, d.x);
    let h = w * 3.5;
    p.add(Shape::convex_polygon(vec![b, b - d * h + n * h * 0.6, b - d * h - n * h * 0.6], c, Stroke::NONE));
}

/// Klucz pamięci egui z prostokątami podpisów części silnika z bieżącej klatki.
pub(crate) const LABELS_TAKEN: &str = "silnik-podpisy-zajete";

pub fn draw(app: &mut App, ui: &egui::Ui) {
    ui.ctx().data_mut(|d| d.remove::<Vec<Rect>>(egui::Id::new(LABELS_TAKEN)));
    let Some(mode) = app.engine_mode() else { return };
    let p = ui.painter().clone();
    let t = app.target;
    let f = app.eng.frame();
    let cfg = app.eng.engine.cfg;
    let time = app.time as f32;

    // ---- cząstki powietrza
    let show_flow = match mode {
        EMode::View3d | EMode::Thrust | EMode::Bypass | EMode::Reverser | EMode::Afterburner => true,
        EMode::AirPath | EMode::Stations => true,
        EMode::Start => app.eng.n1 > 0.05,
        EMode::Failures => app.eng.n1 > 0.05,
        _ => false,
    } && !(mode == EMode::Thrust && t.e(EP::View).round() as i32 == 1);
    if show_flow {
        let stream = t.e(EP::Stream).round() as i32;
        let q = t.e(EP::Q).round() as i32;
        let cyc = &app.eng.cycle;
        let route = app.eng.route();
        let eng = &app.eng;
        let x0 = eng.jet_x0();
        let blue = Color32::from_rgb(110, 190, 255);
        let pos = |d: &Dot, x: f32| route.point(d, x, &f, |s| eng.flow_r(d.kind == HOT, s, d.b - 0.5));
        let look = |d: &Dot| {
            let hot = d.kind == HOT;
            if (mode == EMode::AirPath && ((stream == 1 && !hot) || (stream == 2 && hot))) || (!cfg.has_fan() && !hot) {
                return None;
            }
            let x = d.s;
            let v = eng.flow_v(hot, x);
            let (pp, tt, _) = cyc.at(x.clamp(0.0, x0));
            let tt = if x > x0 && hot { eng.jet_t(x) } else { tt };
            let col = match (mode, q) {
                (EMode::Stations, 0) => heat((pp / cyc.st[3].p.max(1.0)).powf(0.6)),
                (EMode::Stations, 2) => heat(v / cyc.v_core.max(300.0)),
                (EMode::Stations, _) => heat((tt - 250.0) / 1500.0),
                (EMode::Reverser, _) if hot => blue.lerp_to_gamma(Color32::from_rgb(255, 164, 64), sm01((x - 250.0) / 210.0)),
                _ if hot => heat(((tt - 250.0) / 1400.0).max(0.45)),
                _ => blue,
            };
            let col = if !hot && mode == EMode::Stations { heat(0.1) } else { col };
            let reversed = route.turns(d);
            let col = if reversed && !hot {
                col.lerp_to_gamma(Color32::from_rgb(44, 241, 209), sm01((x - 330.0) / 110.0))
            } else { col };
            // przed wlotem i daleko za dyszą to już zwykłe powietrze – kolor przechodzi w niebieski
            let air = if mode == EMode::Stations { 0.0 } else { sm01((60.0 - x) / 120.0).max(if hot { sm01((x - x0 - 600.0) / 900.0) } else { 0.0 }) };
            let color = col.lerp_to_gamma(blue, air);
            let tail = (v * 0.115).clamp(7.0, if reversed { 28.0 } else { 42.0 });
            Some(DotLook { color, width: if hot && x > 150.0 { 3.2 } else if reversed { 2.8 } else { 2.2 }, tail })
        };
        // Prześwietlamy tylko odsłonięty wycinek rdzenia, zgodnie z scene.wgsl.
        let exposed = |d: &Dot| t.on(EP::Cut) && d.kind == HOT && (64.0..765.0).contains(&d.s)
            && (d.a * TAU < 2.3562 || d.a * TAU > TAU - 0.2618);
        for overlay in [false, true] {
            let _depth = if overlay { super::particles::xray() } else { super::particles::occlude() };
            eng.particles.draw(app.eng_mount(), pos, |d| if exposed(d) == overlay { look(d) } else { None }, |d| route.end(d));
        }
    }

    // ---- porcja powietrza śledzona przez silnik
    if mode == EMode::AirPath && t.on(EP::Follow) {
        let hot = t.e(EP::Stream).round() as i32 != 2;
        let pos = |x: f32| f.p(x, app.eng.flow_r(hot, x, 0.0), 0.8);
        let pts: Vec<Pos2> = app.eng.trail.iter().filter_map(|&x| app.project_e(pos(x))).collect();
        if pts.len() > 1 {
            p.add(Shape::line(pts, Stroke::new(3.0_f32, Color32::from_rgba_unmultiplied(255, 240, 160, 150))));
        }
        if let Some(s) = app.project_e(pos(app.eng.parcel)) {
            p.circle_filled(s, 11.0, Color32::from_rgba_unmultiplied(255, 240, 170, 60));
            p.circle_filled(s, 6.0, Color32::from_rgb(255, 245, 190));
        }
    }

    // ---- płaszczyzna przekroju (stacje)
    if mode == EMode::Stations {
        let x = t.e(EP::X);
        let rr = 120.0;
        let quad: Vec<Pos2> = [(rr, 0.0f32), (rr, std::f32::consts::FRAC_PI_2), (rr, std::f32::consts::PI), (rr, -std::f32::consts::FRAC_PI_2)]
            .iter()
            .filter_map(|&(r, a)| app.project_e(f.p(x, r, a)))
            .collect();
        if quad.len() == 4 {
            p.add(Shape::convex_polygon(quad, Color32::from_rgba_unmultiplied(244, 114, 182, 50), Stroke::new(1.5_f32, Color32::from_rgb(244, 114, 182))));
        }
        if t.on(EP::Stations) {
            for st in app.eng.cycle.st.iter().skip(1) {
                if let Some(s) = app.project_e(f.p(st.x, 205.0, 0.75)) {
                    p.circle_filled(s, 11.0, Color32::from_rgba_premultiplied(16, 18, 22, 220));
                    p.circle_stroke(s, 11.0, Stroke::new(1.5_f32, Color32::from_rgb(244, 114, 182)));
                    bold(&p, s, Align2::CENTER_CENTER, st.num, 11.0, theme::PAPER);
                }
            }
        }
    }

    // ---- płomień w komorze spalania i dopalaczu
    let flame = match mode {
        EMode::Start | EMode::Failures => app.eng.gauges.as_ref().map(|g| if g.flame { 0.5 + g.egt / 1600.0 } else { 0.0 }).unwrap_or(0.0),
        EMode::Combustor => 0.3 + t.e(EP::Fuel),
        EMode::Accessories => if t.on(EP::EngRun) { 0.4 } else { 0.0 },
        _ => if app.eng.n2 > 0.3 { 0.3 + 0.5 * t.e(EP::Throttle) } else { 0.0 },
    };
    if flame > 0.01 && t.on(EP::Cut) {
        for i in 0..14 {
            let a = 0.1 + i as f32 * 0.1;
            let flick = 0.8 + 0.2 * (time * 23.0 + i as f32 * 1.7).sin();
            if let Some(s) = app.project_e(f.p(485.0, 50.0, a)) {
                let rad = 7.0 * flame * flick;
                p.circle_filled(s, rad * 2.2, Color32::from_rgba_unmultiplied(255, 120, 30, 40));
                p.circle_filled(s, rad, Color32::from_rgba_unmultiplied(255, 200, 90, 160));
            }
        }
    }
    if mode == EMode::Afterburner && t.on(EP::Ab) {
        // płomień dopalacza z „diamentami” fal uderzeniowych
        let open = t.e(EP::Nozzle);
        for i in 0..22 {
            let x = 1090.0 + i as f32 * 14.0;
            if let Some(s) = app.project_e(f.p(x, 0.0, 0.0)) {
                let w = (34.0 - i as f32 * 1.2).max(6.0) * f.k * 100.0 * 0.4 * (0.7 + 0.5 * open);
                let flick = 0.85 + 0.15 * (time * 31.0 + i as f32).sin();
                p.circle_filled(s, w * flick * 2.0, Color32::from_rgba_unmultiplied(255, 140, 40, 26));
                p.circle_filled(s, w * flick, Color32::from_rgba_unmultiplied(120, 170, 255, 70));
                if i % 4 == 2 {
                    p.circle_filled(s, w * 0.55, Color32::from_rgba_unmultiplied(255, 250, 220, 200));
                }
            }
        }
    }

    // ---- pożar, pył, pompaż (awarie)
    if let (EMode::Failures, Some(g)) = (mode, app.eng.gauges.as_ref()) {
        let kind = failure_of(t.e(EP::Failure));
        if g.fire {
            for i in 0..30 {
                let a = (i as f32 * 0.37).fract() * std::f32::consts::TAU;
                let x = 300.0 + (i as f32 * 0.61).fract() * 300.0;
                if let Some(s) = app.project_e(f.p(x, 115.0 + 10.0 * (time * 7.0 + i as f32).sin(), a)) {
                    let rr = 9.0 + 5.0 * (time * 13.0 + i as f32).sin();
                    p.circle_filled(s, rr * 1.8, Color32::from_rgba_unmultiplied(255, 80, 20, 40));
                    p.circle_filled(s, rr, Color32::from_rgba_unmultiplied(255, 170, 40, 120));
                }
            }
        }
        if kind == "surge" && g.ecam.is_some() && ((time * 1.3).fract() < 0.15) {
            for (x, r) in [(60.0f32, 60.0f32), (900.0, 30.0)] {
                if let Some(s) = app.project_e(f.p(x, r, 0.8)) {
                    p.circle_filled(s, 40.0, Color32::from_rgba_unmultiplied(255, 160, 40, 90));
                }
            }
        }
        if kind == "ash" && g.ecam.is_some() {
            for i in 0..40 {
                let a = (i as f32 * 0.29 + time * 0.3).fract() * std::f32::consts::TAU;
                if let Some(s) = app.project_e(f.p(70.0, 150.0 + 25.0 * (i as f32).sin(), a)) {
                    p.circle_filled(s, 2.0, Color32::from_rgb(140, 200, 255));
                }
            }
        }
    }

    // ---- paliwo i powietrze rozruchowe (rozruch), obiegi oleju i paliwa (osprzęt)
    let bot = std::f32::consts::PI - 0.25;
    let dots = |pts: &[(f32, f32, f32)], color: Color32, rate: f32| {
        // wspólny model cząsteczek: przewód z wstęgami (tempo – ułamek przewodu na sekundę)
        let path: Vec<Vec3> = pts.iter().map(|&(x, r, a)| f.p(x, r, a)).collect();
        if rate <= 0.0 {
            return;
        }
        let len = super::particles::Track::new(&path).len();
        super::particles::pipe(app.eng_mount(), &path, color, true, rate * 0.12 * len, time);
    };
    let fuel_path = [(330.0, 330.0, 0.0), (330.0, 200.0, 0.0), (300.0, 190.0, bot), (270.0, 205.0, bot), (250.0, 190.0, bot), (300.0, 120.0, bot), (452.0, 90.0, bot), (452.0, 55.0, bot)];
    match mode {
        EMode::Start => {
            if let Some(g) = app.eng.gauges.as_ref() {
                if g.starter {
                    dots(&[(420.0, 330.0, 0.0), (420.0, 200.0, 0.0), (280.0, 195.0, bot - 0.2), (270.0, 205.0, bot - 0.42)], Color32::from_rgb(125, 211, 252), 3.0);
                }
                if g.fuel_on {
                    dots(&fuel_path, Color32::from_rgb(251, 146, 60), g.ff / 400.0);
                }
            }
        }
        EMode::Accessories => {
            if t.on(EP::EngRun) {
                dots(&fuel_path, Color32::from_rgb(251, 146, 60), 1.5);
                dots(&[(270.0, 205.0, bot + 0.45), (270.0, 205.0, bot + 0.28), (300.0, 120.0, bot), (200.0, 26.0, 0.8), (548.0, 26.0, 0.8), (300.0, 120.0, bot + 0.1), (270.0, 205.0, bot + 0.05), (270.0, 205.0, bot + 0.45)], Color32::from_rgb(250, 204, 21), 1.2);
            }
        }
        _ => {}
    }

    // ---- podpisy części
    // złota zasada: na stronie głównej modułu (zakładka 0) podpisy wszystkich zespołów, w innych zakładkach –
    // gdy są potrzebne (przełącznik „Podpisy” albo zakładki, w których podpisy są treścią)
    let show_labels = app.module_home() || t.on(EP::Labels) || matches!(mode, EMode::Accessories | EMode::Shafts | EMode::Afterburner);
    if show_labels {
        // w zakładce osprzętu – podpisy pojedynczych urządzeń, gdzie indziej – zespołów
        let labels = if mode == EMode::Accessories { app.eng.engine.sub_labels.clone() } else { app.eng.engine.labels.clone() };
        // najpierw miejsca wszystkich podpisów, potem rozsunięcie tych, które na siebie nachodzą
        let mut items: Vec<(u32, Pos2, Rect, std::sync::Arc<egui::Galley>, [u8; 3])> = Vec::new();
        for (id, at) in labels {
            // Dolne zatrzaski i drzwiczki znikają razem z pokrywą gondoli.
            if mode == EMode::Accessories && matches!(id, 68 | 73) {
                continue;
            }
            let Some((name, _, col)) = crate::model::engine::info(id) else { continue };
            // podpis jedzie razem ze swoją częścią przy rozkładzie silnika
            let nd = crate::model::engine::label_node(id) as usize;
            let at = app.eng.nodes.get(nd).map(|m| m.transform_point3(at)).unwrap_or(at);
            let Some(s) = app.project_e(at) else { continue };
            if !app.scene.rect.contains(s) {
                continue;
            }
            let g = p.layout_no_wrap(name.to_string(), FontId::proportional(12.5), theme::PAPER);
            let r = Rect::from_center_size(s, g.size() + vec2(16.0, 8.0));
            items.push((id, s, r, g, col));
        }
        spread_labels(&mut items.iter_mut().map(|it| &mut it.2).collect::<Vec<_>>());
        // miejsca podpisów – numery zakładek omijają je (player::numbers)
        let taken: Vec<Rect> = items.iter().map(|it| it.2).collect();
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(LABELS_TAKEN), taken));
        let mut open = None;
        for (id, s, r, g, [cr, cg, cb]) in items {
            let col = Color32::from_rgb(cr, cg, cb);
            if !r.expand(2.0).contains(s) {
                // podpis odsunięty – kreska do miejsca na części
                let end = r.center() + (s - r.center()).clamp(-r.size() / 2.0, r.size() / 2.0);
                p.line_segment([s, end], Stroke::new(1.0_f32, col.gamma_multiply(0.7)));
                p.circle_filled(s, 2.5, col);
            }
            let resp = ui.interact(r, egui::Id::new(("silnik-podpis", id)), egui::Sense::click());
            let on = app.eng.selected == Some(id) || resp.hovered();
            p.rect_filled(r, r.height() / 2.0, if on { col.gamma_multiply(0.45) } else { Color32::from_rgba_premultiplied(16, 18, 22, 210) });
            p.galley(r.center() - g.size() / 2.0, g, theme::PAPER);
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                app.eng.selected = if app.eng.selected == Some(id) { None } else { Some(id) };
                app.element = None;
            }
            if app.eng.selected == Some(id) {
                open = Some((r, id, col));
            }
        }
        if let Some((r, id, col)) = open {
            if let Some((name, desc, _)) = crate::model::engine::info(id) {
                super::player::bubble(ui.ctx(), r, name, desc, col, app.scene.rect);
            }
        }
    }
    if mode == EMode::Shafts && t.on(EP::Bearings) {
        let mut labels = Vec::new();
        let three = app.eng.engine.cfg.layout == Layout::Tf3;
        for (x, _, radius, ball) in crate::model::engine::supports(three) {
            let Some(s) = app.project_e(f.p(x, radius + 3.0, 1.45)) else { continue };
            if !app.scene.rect.contains(s) { continue; }
            let kind = if ball { "kulkowe" } else { "wałeczkowe" };
            let g = p.layout_no_wrap(kind.into(), FontId::proportional(11.0), Color32::from_rgb(255, 195, 120));
            let r = Rect::from_center_size(s + vec2(0.0, 65.0), g.size() + vec2(12.0, 6.0));
            labels.push((s, r, g));
        }
        spread_labels(&mut labels.iter_mut().map(|item| &mut item.1).collect::<Vec<_>>());
        for (s, r, g) in labels {
            let c = Color32::from_rgb(208, 138, 74);
            p.line_segment([s, r.center_top()], Stroke::new(1.0_f32, c));
            p.circle_filled(s, 2.0, c);
            p.rect_filled(r, 6.0, Color32::from_black_alpha(205));
            p.galley(r.center() - g.size() * 0.5, g, c);
        }
    }

    // ---- strzałki: ciąg, siły na częściach, objętość kontrolna
    if mode == EMode::Thrust {
        let view = t.e(EP::View).round() as i32;
        let c = &app.eng.cycle;
        let kn = c.thrust / 1000.0;
        if let (Some(a), Some(b)) = (app.project_e(f.p(40.0, 0.0, 0.0)), app.project_e(f.p(40.0 - kn * 0.9, 0.0, 0.0))) {
            arrow(&p, a, b, Color32::from_rgb(74, 222, 128), 5.0);
            bold(&p, b + vec2(0.0, -14.0), Align2::CENTER_BOTTOM, format!("ciąg {kn:.0} kN"), 13.0, Color32::from_rgb(74, 222, 128));
        }
        if view == 1 {
            // siły na częściach: + do przodu, − do tyłu (umowne proporcje typowego turbowentylatora)
            for (x, r, share, name) in [(158.0f32, 120.0f32, 0.75f32, "wentylator"), (360.0, 80.0, 1.1, "sprężarka"), (495.0, 60.0, 0.45, "komora"), (620.0, 60.0, -0.85, "turbiny"), (800.0, 50.0, -0.25, "dysza i stożek"), (300.0, 150.0, -0.2, "gondola")] {
                let len = share * kn * 0.5;
                if let (Some(a), Some(b)) = (app.project_e(f.p(x, r, 0.8)), app.project_e(f.p(x - len, r, 0.8))) {
                    let col = if share > 0.0 { Color32::from_rgb(74, 222, 128) } else { Color32::from_rgb(248, 113, 113) };
                    arrow(&p, a, b, col, 3.0);
                    txt(&p, a + vec2(0.0, 12.0), Align2::CENTER_TOP, name, 11.0, theme::PAPER_2);
                }
            }
        }
        if view == 2 {
            let (x0, x1, rr) = (20.0, 950.0, 230.0);
            let corners: Vec<Pos2> = [(x0, rr), (x1, rr), (x1, -rr), (x0, -rr)].iter().filter_map(|&(x, r)| app.project_e(Vec3::new(f.x(x), f.r(r), 0.0))).collect();
            if corners.len() == 4 {
                let mut c4 = corners.clone();
                c4.push(corners[0]);
                for w in c4.windows(2) {
                    p.add(Shape::dashed_line(&[w[0], w[1]], Stroke::new(1.5_f32, Color32::from_rgb(244, 114, 182)), 8.0, 6.0));
                }
                let mid_in = (corners[0] + corners[3].to_vec2()) * 0.5;
                let mid_out = (corners[1] + corners[2].to_vec2()) * 0.5;
                arrow(&p, mid_in - vec2(60.0, 0.0), mid_in, Color32::from_rgb(125, 211, 252), 3.0);
                txt(&p, mid_in + vec2(-60.0, -16.0), Align2::LEFT_BOTTOM, format!("wchodzi: ṁ·v₀ = {:.0} kN", c.mdot * c.v0 / 1000.0), 12.0, theme::PAPER);
                arrow(&p, mid_out, mid_out + vec2(70.0, 0.0), Color32::from_rgb(251, 146, 60), 3.0);
                txt(&p, mid_out + vec2(-10.0, -16.0), Align2::RIGHT_BOTTOM, format!("wychodzi: ṁ·vⱼ = {:.0} kN", (c.mdot_core * c.v_core + (c.mdot - c.mdot_core) * c.v_bypass) / 1000.0), 12.0, theme::PAPER);
            }
        }
    }

    frames(app, &p, mode);
}

/// Ramki z wynikami (po jednej na zakładkę).
fn frames(app: &App, p: &egui::Painter, mode: EMode) {
    let t = app.target;
    let c = &app.eng.cycle;
    let white = theme::PAPER;
    let grey = theme::PAPER_2;
    let line = |p: &egui::Painter, r: Rect, i: usize, k: &str, v: String| {
        let y = r.top() + i as f32 * 19.0;
        txt(p, pos2(r.left(), y), Align2::LEFT_TOP, k, 12.5, grey);
        bold(p, pos2(r.right(), y), Align2::RIGHT_TOP, v, 12.5, white);
    };
    match mode {
        EMode::View3d => {
            let to = 431.0;
            let thrust = to * c.thrust / sim::cycle(1.0, 0.0, 0.0, 9.3).thrust.max(1.0);
            let (cp, r) = panel(app, p, 330.0, 190.0, "Rolls-Royce Trent XWB-97"); let p = &cp;
            line(p, r, 0, "średnica wentylatora", "3.00 m".to_string());
            line(p, r, 1, "łopaty wentylatora", "22 (tytan)".to_string());
            line(p, r, 2, "masa silnika (ok.)", "7.6 t".to_string());
            line(p, r, 3, "ciąg startowy", format!("{to:.0} kN"));
            line(p, r, 4, "ciąg przy tej dźwigni", format!("{thrust:.0} kN"));
            line(p, r, 5, "wały / spręż / obejście", "3 · ok. 50 : 1 · ok. 9 : 1".to_string());
            line(p, r, 6, "obroty N1 / N3", format!("{:.0}% / {:.0}%", app.eng.n1 * 100.0, app.eng.n2 * 100.0));
        }
        EMode::Thrust => {
            let (cp, r) = panel(app, p, 320.0, 190.0, "F = ṁ · (vⱼ − v₀)"); let p = &cp;
            line(p, r, 0, "powietrze ṁ", format!("{:.0} kg/s", c.mdot));
            line(p, r, 1, "wylot zimny / gorący vⱼ", format!("{:.0} / {:.0} m/s", c.v_bypass, c.v_core));
            line(p, r, 2, "prędkość lotu v₀", format!("{:.0} m/s", c.v0));
            line(p, r, 3, "ciąg", format!("{:.0} kN", c.thrust / 1000.0));
            line(p, r, 4, "w tym zimny strumień", format!("{:.0}%", c.thrust_bypass / c.thrust.max(1.0) * 100.0));
            let start = sim::cycle(1.0, 0.0, 0.0, 9.3).thrust;
            line(p, r, 5, "względem startu", format!("{:.0}%", c.thrust / start * 100.0));
            bar(p, Rect::from_min_size(pos2(r.left(), r.bottom() - 10.0), vec2(r.width(), 8.0)), c.thrust / start, Color32::from_rgb(74, 222, 128));
        }
        EMode::AirPath => {
            let hot = t.e(EP::Stream).round() as i32 != 2;
            let x = app.eng.parcel;
            let (part, stage) = if hot { EngScene::zone(x) } else if x < 196.0 { (EPart::Fan, "ssanie") } else { (EPart::Bypass, "obejście – bez spalania") };
            let (pp, tt, _) = if hot { c.at(x) } else { (c.st[1].p * 1.4, c.st[1].t + 30.0, 0.0) };
            let (cp, r) = panel(app, p, 340.0, 168.0, "Porcja powietrza"); let p = &cp;
            line(p, r, 0, "etap", stage.to_string());
            line(p, r, 1, "część silnika", part.name().to_string());
            line(p, r, 2, "ciśnienie", format!("{:.1} bar", pp / 1e5));
            line(p, r, 3, "temperatura", format!("{:.0} °C", tt - 273.15));
            // pasek czterech etapów i cylinder samochodu
            let stages = [("ssanie", 0.0, 196.0), ("sprężanie", 196.0, 445.0), ("spalanie", 445.0, 545.0), ("rozprężanie", 545.0, 920.0)];
            let y = r.top() + 84.0;
            let w = r.width() / 4.0;
            for (i, (name, a, b)) in stages.iter().enumerate() {
                let cell = Rect::from_min_size(pos2(r.left() + i as f32 * w + 2.0, y), vec2(w - 4.0, 18.0));
                let on = hot && x >= *a && x < *b || !hot && i == 0 && x < 196.0;
                p.rect_filled(cell, 4.0, if on { Color32::from_rgb(250, 204, 21) } else { Color32::from_white_alpha(14) });
                txt(p, cell.center(), Align2::CENTER_CENTER, *name, 10.5, if on { theme::ON_ACCENT } else { grey });
                // cylinder: tłok w dół/górę, iskra, płomień
                let cyl = Rect::from_min_size(pos2(cell.center().x - 10.0, y + 24.0), vec2(20.0, 24.0));
                p.rect_stroke(cyl, 2.0, Stroke::new(1.0_f32, grey), egui::StrokeKind::Inside);
                let piston_y = match i {
                    0 | 3 => cyl.bottom() - 6.0,
                    _ => cyl.top() + 8.0,
                };
                p.rect_filled(Rect::from_min_size(pos2(cyl.left() + 2.0, piston_y), vec2(16.0, 4.0)), 1.0, grey);
                if i == 2 {
                    p.circle_filled(pos2(cyl.center().x, cyl.top() + 4.0), 3.0, Color32::from_rgb(251, 146, 60));
                }
            }
        }
        EMode::Stations => {
            let q = t.e(EP::Q).round() as i32;
            let x = t.e(EP::X);
            let (cp, r) = panel(app, p, 380.0, 220.0, match q {
                4 => "Obieg Braytona: ciśnienie–objętość",
                5 => "Obieg Braytona: temperatura–entropia",
                _ => "Wzdłuż silnika",
            }); let p = &cp;
            let chart_r = Rect::from_min_size(r.min, vec2(r.width(), 120.0));
            match q {
                4 | 5 => {
                    let pts: Vec<(f32, f32)> = c.st.iter().skip(1).map(|s| {
                        let v = 287.0 * s.t / s.p;
                        let ent = 1005.0 * (s.t / 288.15).ln() - 287.0 * (s.p / 101325.0).ln();
                        if q == 4 { (v, s.p / 1e5) } else { (ent, s.t - 273.15) }
                    }).collect();
                    let mut loop_pts = pts.clone();
                    loop_pts.push(pts[0]);
                    let (xmin, xmax) = loop_pts.iter().fold((f32::MAX, f32::MIN), |a, b| (a.0.min(b.0), a.1.max(b.0)));
                    let (ymin, ymax) = loop_pts.iter().fold((f32::MAX, f32::MIN), |a, b| (a.0.min(b.1), a.1.max(b.1)));
                    chart(p, chart_r, (xmin - (xmax - xmin) * 0.05, xmax * 1.05 + 0.01), (ymin.min(0.0), ymax * 1.1), &[(&loop_pts, Color32::from_rgb(250, 204, 21))], None, if q == 4 { "p [bar] / v" } else { "T [°C] / s" });
                }
                _ => {
                    let xs: Vec<f32> = (0..=90).map(|i| i as f32 * 10.0).collect();
                    let pser: Vec<(f32, f32)> = xs.iter().map(|&x| (x, c.at(x).0 / c.st[3].p)).collect();
                    let tser: Vec<(f32, f32)> = xs.iter().map(|&x| (x, (c.at(x).1 - 250.0) / 1600.0)).collect();
                    let vser: Vec<(f32, f32)> = xs.iter().map(|&x| (x, c.at(x).2 / c.v_core.max(300.0))).collect();
                    let mut ser: Vec<(&[(f32, f32)], Color32)> = Vec::new();
                    if q == 0 || q == 3 {
                        ser.push((&pser, Color32::from_rgb(96, 165, 250)));
                    }
                    if q == 1 || q == 3 {
                        ser.push((&tser, Color32::from_rgb(251, 146, 60)));
                    }
                    if q == 2 || q == 3 {
                        ser.push((&vser, Color32::from_rgb(74, 222, 128)));
                    }
                    chart(p, chart_r, (0.0, 900.0), (0.0, 1.1), &ser, Some(x), ["ciśnienie", "temperatura", "prędkość", "p, T, v"][q.clamp(0, 3) as usize]);
                }
            }
            // tabela stacji
            let (pp, tt, vv) = c.at(x);
            txt(p, pos2(r.left(), chart_r.bottom() + 6.0), Align2::LEFT_TOP, format!("w płaszczyźnie: {:.1} bar · {:.0} °C · {:.0} m/s", pp / 1e5, tt - 273.15, vv), 12.0, white);
            let ty = chart_r.bottom() + 28.0;
            let cw = r.width() / 7.0;
            for (i, s) in c.st.iter().skip(1).enumerate() {
                let cx = r.left() + cw * (i as f32 + 0.5);
                bold(p, pos2(cx, ty), Align2::CENTER_TOP, s.num, 11.5, Color32::from_rgb(244, 114, 182));
                txt(p, pos2(cx, ty + 16.0), Align2::CENTER_TOP, format!("{:.1}", s.p / 1e5), 10.5, grey);
                txt(p, pos2(cx, ty + 30.0), Align2::CENTER_TOP, format!("{:.0}°", s.t - 273.15), 10.5, grey);
            }
        }
        EMode::Compressor => {
            let stages = t.e(EP::Stages).round() as u32;
            let (pr, flow, _surge, margin) = sim::compressor(stages, t.e(EP::Pis), t.e(EP::N2), t.on(EP::Vsv));
            let (cp, r) = panel(app, p, 360.0, 230.0, "Charakterystyka sprężarki WP"); let p = &cp;
            let chart_r = Rect::from_min_size(r.min, vec2(r.width(), 130.0));
            let design = t.e(EP::Pis).powi(stages as i32);
            let surge_line: Vec<(f32, f32)> = (0..=40).map(|i| {
                let n = 0.3 + i as f32 * 0.02;
                let s = sim::compressor(stages, t.e(EP::Pis), n, t.on(EP::Vsv));
                (s.1, s.2)
            }).collect();
            let work: Vec<(f32, f32)> = (0..=40).map(|i| {
                let n = 0.3 + i as f32 * 0.02;
                let s = sim::compressor(stages, t.e(EP::Pis), n, true);
                (s.1, s.0)
            }).collect();
            chart(p, chart_r, (0.2, 1.15), (1.0, design * 1.6 + 1.0), &[(&surge_line, Color32::from_rgb(239, 68, 68)), (&work, Color32::from_rgb(125, 211, 252))], None, "spręż / przepływ");
            let map = |x: f32, y: f32| pos2(chart_r.left() + (x - 0.2) / 0.95 * chart_r.width(), chart_r.bottom() - (y - 1.0) / (design * 1.6) * chart_r.height());
            let pt = map(flow, pr);
            p.circle_filled(pt, 6.0, if margin < 0.0 { Color32::from_rgb(239, 68, 68) } else { Color32::from_rgb(250, 204, 21) });
            txt(p, chart_r.right_top() + vec2(-4.0, 2.0), Align2::RIGHT_TOP, "— linia pompażu", 10.5, Color32::from_rgb(239, 68, 68));
            let y0 = chart_r.bottom() + 8.0;
            let rr = Rect::from_min_max(pos2(r.left(), y0), r.max);
            line(p, rr, 0, "spręż całkowity", format!("{:.1} × ({:.2}^{stages})", design, t.e(EP::Pis)));
            line(p, rr, 1, "temperatura za sprężarką", format!("{:.0} °C", 15.0 + (288.0 * (pr.powf(0.2857) - 1.0) / 0.88)));
            if margin < 0.0 {
                bold(p, pos2(rr.left(), rr.top() + 42.0), Align2::LEFT_TOP, "POMPAŻ – przepływ się zrywa!", 13.0, Color32::from_rgb(239, 68, 68));
            } else {
                line(p, rr, 2, "zapas do pompażu", format!("{:.0}%", margin * 100.0));
            }
        }
        EMode::Combustor => {
            let air = t.e(EP::Air).round() as i32;
            let (cp, r) = panel(app, p, 330.0, 200.0, "Komora spalania"); let p = &cp;
            let tit = 600.0 + 1000.0 * t.e(EP::Fuel);
            line(p, r, 0, "temperatura przed turbiną", format!("{tit:.0} °C"));
            line(p, r, 1, "przepływ paliwa", format!("{:.1} kg/s", 0.4 + 2.6 * t.e(EP::Fuel)));
            let splits = [("zawirowywacze (strefa pierwotna)", 0.25), ("otwory pierwotne", 0.15), ("otwory rozcieńczające", 0.35), ("chłodzenie ścianek", 0.25)];
            for (i, (name, share)) in splits.iter().enumerate() {
                let y = r.top() + 48.0 + i as f32 * 30.0;
                let on = air == 0 || air == i as i32 + 1;
                txt(p, pos2(r.left(), y), Align2::LEFT_TOP, format!("{name} – {:.0}%", share * 100.0), 11.5, if on { white } else { theme::PAPER_3 });
                bar(p, Rect::from_min_size(pos2(r.left(), y + 15.0), vec2(r.width(), 7.0)), *share / 0.35, if on { heat(0.3 + i as f32 * 0.15) } else { Color32::from_white_alpha(30) });
            }
        }
        EMode::Shafts => {
            let (_, name) = layout_of(t.e(EP::Cfg));
            let sp = sim::spools(name, t.e(EP::Throttle));
            let (cp, r) = panel(app, p, 330.0, 40.0 + sp.len() as f32 * 34.0, "Obroty wałów"); let p = &cp;
            for (i, (label, rpm, col)) in sp.iter().enumerate() {
                let y = r.top() + i as f32 * 34.0;
                let c = match col {
                    0 => Color32::from_rgb(56, 189, 248),
                    1 => Color32::from_rgb(74, 222, 128),
                    _ => Color32::from_rgb(248, 113, 113),
                };
                txt(p, pos2(r.left(), y), Align2::LEFT_TOP, *label, 12.0, white);
                bold(p, pos2(r.right(), y), Align2::RIGHT_TOP, format!("{rpm:.0} obr./min"), 12.0, c);
                bar(p, Rect::from_min_size(pos2(r.left(), y + 17.0), vec2(r.width(), 8.0)), rpm / 22000.0, c);
            }
        }
        EMode::Bypass => {
            let bpr = t.e(EP::Bpr);
            let v0 = t.e(EP::V0);
            let (cp, r) = panel(app, p, 360.0, 230.0, "Po co wielki wentylator"); let p = &cp;
            let chart_r = Rect::from_min_size(r.min, vec2(r.width(), 120.0));
            let eta: Vec<(f32, f32)> = (0..=52).map(|i| { let b = i as f32 * 0.25; (b, sim::bypass_tradeoff(b, v0).0) }).collect();
            let base = sim::bypass_tradeoff(0.0, v0).1;
            let net: Vec<(f32, f32)> = (0..=52).map(|i| { let b = i as f32 * 0.25; (b, sim::bypass_tradeoff(b, v0).1 / base * 0.35) }).collect();
            chart(p, chart_r, (0.0, 13.0), (0.0, 1.0), &[(&eta, Color32::from_rgb(74, 222, 128)), (&net, Color32::from_rgb(250, 204, 21))], Some(bpr * 900.0 / 13.0 * 13.0 / 900.0 * 1.0), "sprawność napędowa / ciąg z paliwa");
            let (e, _, vj) = sim::bypass_tradeoff(bpr, v0);
            let rr = Rect::from_min_max(pos2(r.left(), chart_r.bottom() + 8.0), r.max);
            line(p, rr, 0, "prędkość wylotu", format!("{vj:.0} m/s"));
            line(p, rr, 1, "sprawność napędowa", format!("{:.0}%", e * 100.0));
            let kind = if bpr < 0.4 { "silnik turboodrzutowy" } else if bpr < 3.0 { "małe obejście – wspólna dysza" } else if bpr > 12.0 { "bardzo duże obejście – przekładnia" } else { "duże obejście – osobny wylot" };
            line(p, rr, 2, "budowa", kind.to_string());
            // znacznik na wykresie
            let mx = chart_r.left() + bpr / 13.0 * chart_r.width();
            p.line_segment([pos2(mx, chart_r.top()), pos2(mx, chart_r.bottom())], Stroke::new(1.5_f32, Color32::from_rgb(244, 114, 182)));
        }
        EMode::Reverser => {
            let d = t.e(EP::Deploy);
            use crate::model::engine::Reverser;
            let (title, mechanism, flow) = match app.eng.engine.cfg.reverser {
                Reverser::Cascade => ("Kaskadowy · A350-1000", "Osłona przesuwna i kierownice", "Obejście przez kaskady"),
                Reverser::Door => ("Drzwiowy · porównanie", "Cztery obrotowe drzwi", "Obejście przez okna gondoli"),
                Reverser::Bucket => ("Czaszowy · porównanie", "Dwie czasze za dyszą", "Oba strumienie na boki"),
            };
            let (cp, r) = panel(app, p, 365.0, 120.0, title); let p = &cp;
            line(p, r, 0, "mechanizm", mechanism.to_string());
            line(p, r, 1, "wysunięcie", format!("{:.0}%", d * 100.0));
            line(p, r, 2, "przepływ", if d == 0.0 { "Do tyłu" } else { flow }.to_string());
            line(p, r, 3, "rdzeń", if d > 0.28 && app.eng.engine.cfg.reverser == Reverser::Bucket { "Odchylany przez czasze" } else { "Wylot do tyłu" }.to_string());
        }
        EMode::Afterburner => {
            let ab = t.on(EP::Ab);
            let open = t.e(EP::Nozzle);
            let ok = !ab || open >= 0.65;
            let (cp, r) = panel(app, p, 340.0, 140.0, "Dopalacz"); let p = &cp;
            let dry = 80.0;
            let wet = if ab { if ok { dry * 1.5 } else { dry * 1.1 } } else { dry };
            line(p, r, 0, "ciąg", format!("{wet:.0} kN"));
            line(p, r, 1, "zużycie paliwa", if ab { "ok. 4 × więcej" } else { "normalne" }.to_string());
            line(p, r, 2, "gardziel dyszy", format!("{:.0}% otwarcia", open * 100.0));
            if !ok {
                bold(p, pos2(r.left(), r.top() + 62.0), Align2::LEFT_TOP, "Dysza za wąska! Ciśnienie za turbiną rośnie – grozi pompaż.", 12.0, Color32::from_rgb(239, 68, 68));
            }
        }
        EMode::Start | EMode::Failures => {
            let Some(g) = app.eng.gauges.as_ref() else { return };
            let fail = mode == EMode::Failures;
            // prawdziwy ECAM: N1, EGT, strona ENG i alarm z procedurą
            super::ckview::engine_ecam(app, g, fail);
            if !fail {
                let (cp, r) = panel(app, p, 400.0, 74.0, "Rozruch – stan silnika"); let p = &cp;
                let sw = |on: bool, name: &str| format!("{} {name}", if on { "●" } else { "○" });
                txt(p, r.min, Align2::LEFT_TOP, format!("{}   {}   {}   {}", sw(g.starter, "rozrusznik kręci"), sw(g.ign, "iskra"), sw(g.fuel_on, "paliwo płynie"), sw(g.flame, "płomień")), 12.0, grey);
                txt(p, r.min + vec2(0.0, 20.0), Align2::LEFT_TOP, format!("scenariusz: {}", match scenario_of(t.e(EP::Scenario)) { "hot" => "gorący start", "hung" => "zawis", "wet" => "mokry start", _ => "prawidłowy rozruch" }), 11.5, theme::PAPER_3);
            }
            if !g.caption.is_empty() && t.on(EP::Run) {
                theme::bottom_note(p, app.scene.rect, theme::Note::text(&g.caption));
            }
        }
        EMode::Accessories => {
            let (cp, r) = panel(app, p, 300.0, 96.0, "Obiegi"); let p = &cp;
            txt(p, r.min, Align2::LEFT_TOP, "● olej: zbiornik → pompa → filtr → łożyska → wymiennik", 11.5, Color32::from_rgb(250, 204, 21));
            txt(p, r.min + vec2(0.0, 20.0), Align2::LEFT_TOP, "● paliwo: skrzydło → pylon → wymiennik → filtr → regulator", 11.5, Color32::from_rgb(251, 146, 60));
            line(p, Rect::from_min_max(r.min + vec2(0.0, 44.0), r.max), 0, "przepływ paliwa (FF)", if t.on(EP::EngRun) { "ok. 850 kg/h".to_string() } else { "0 – silnik stoi".to_string() });
        }
    }
    let _ = Layout::Tf2;
}

/// Rozsuwa nachodzące na siebie prostokąty podpisów (w pionie, z lekkim odsunięciem w poziomie).
pub(crate) fn spread_labels(rs: &mut [&mut Rect]) {
    const GAP: f32 = 3.0;
    for _ in 0..40 {
        let mut moved = false;
        for i in 0..rs.len() {
            for j in (i + 1)..rs.len() {
                let (a, b) = (*rs[i], *rs[j]);
                let a2 = a.expand(GAP / 2.0);
                let b2 = b.expand(GAP / 2.0);
                if !a2.intersects(b2) {
                    continue;
                }
                let ox = a2.max.x.min(b2.max.x) - a2.min.x.max(b2.min.x);
                let oy = a2.max.y.min(b2.max.y) - a2.min.y.max(b2.min.y);
                if ox <= 0.0 || oy <= 0.0 {
                    continue;
                }
                // przesuwamy wzdłuż krótszego nachodzenia, po połowie na każdy
                let d = if oy <= ox {
                    let s = if a.center().y <= b.center().y { -1.0 } else { 1.0 };
                    vec2(0.0, s * (oy / 2.0 + 0.5))
                } else {
                    let s = if a.center().x <= b.center().x { -1.0 } else { 1.0 };
                    vec2(s * (ox / 2.0 + 0.5), 0.0)
                };
                *rs[i] = a.translate(d);
                *rs[j] = b.translate(-d);
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
}

fn sm01(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
