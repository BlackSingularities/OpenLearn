//! Nakładka modułu radaru pogodowego: miniatura burz przed samolotem (w skróconej skali), wiązka anteny
//! i ślad echa w scenie, a w doku kokpitu – ND z obrazem radaru i profilem pionowym, PFD przy podejściu,
//! panel radaru (WXR) i dźwignie ciągu; w rogu ramka z trybem i odległością od burzy.

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Stroke};
use glam::Vec3;

use super::cockpit::{col, nd, pfd, Dock};
use super::engine_ui::{bold, panel, txt};
use super::theme;
use crate::app::App;
use crate::radar::{self, Cell, RMode};

/// Punkt pogody (X, Y NM; h ft) → punkt sceny (miniatura przed anteną, poziomo bez przechylenia samolotu).
fn to_scene(app: &App, sc: radar::Scale, x: f32, y: f32, h: f32) -> Vec3 {
    let s = &app.radar;
    let a = s.ac.hdg.to_radians();
    let (dx, dy) = (x - s.ac.x, y - s.ac.y);
    let f = dx * a.sin() + dy * a.cos();
    let rt = dx * a.cos() - dy * a.sin();
    let base = app.scene.nodes[crate::model::a350::node::STATIC as usize].transform_point3(crate::model::a350::radar_face(0.0, 0.0));
    base + Vec3::new(-f * sc.k, (h - s.ac.alt) * sc.kv, -rt * sc.k)
}

/// Kłęby chmur komórki: (punkt X, Y, h, promień w NM, jasność 0–1).
fn puffs(c: &Cell) -> Vec<(f32, f32, f32, f32, f32)> {
    let mut out = Vec::new();
    let base = 2500.0f32;
    let n = ((c.top - base) / 4000.0).ceil().max(2.0) as usize;
    for i in 0..n {
        let f = i as f32 / (n - 1) as f32;
        let h = base + (c.top - base) * f;
        // kowadło: u szczytu wysokich burz chmura rozlewa się z wiatrem (w prawo)
        let anvil = if c.top > 33000.0 { ((f - 0.78) / 0.22).clamp(0.0, 1.0) } else { 0.0 };
        let r = c.r * (0.95 - 0.35 * f + 1.1 * anvil);
        let k = 5 + (r * 0.8) as usize;
        for j in 0..k {
            let a = j as f32 / k as f32 * std::f32::consts::TAU + c.seed * 3.1 + i as f32 * 0.7;
            let rr = r * (0.45 + 0.35 * ((c.seed * 7.0 + j as f32 * 1.7).sin() * 0.5 + 0.5));
            let x = c.x + rr * a.cos() + anvil * c.r * 1.2;
            let y = c.y + rr * a.sin() * 0.8;
            let dark = (c.peak - 30.0).max(0.0) / 30.0 * (1.0 - f) * (1.0 - 0.5 * (rr / r.max(0.1)));
            out.push((x, y, h, r * 0.36, 1.0 - dark.clamp(0.0, 0.6)));
        }
        out.push((c.x + anvil * c.r * 1.2, c.y, h, r * 0.5, 1.0 - ((c.peak - 30.0).max(0.0) / 30.0 * (1.0 - f)).clamp(0.0, 0.6)));
    }
    out
}

pub fn draw(app: &mut App, ui: &egui::Ui) {
    let Some(mode) = app.tab().radar else { return };
    if mode == RMode::Home {
        return;
    }
    let p = ui.painter().clone();
    let rp = app.radar_params();
    let cf = radar::conf(mode, &rp);
    let sc = cf.scale;
    let eye = app.scene.cam.eye();

    // ---- miniatura burz (kłęby posortowane od najdalszych)
    let mut items: Vec<(f32, Pos2, f32, f32)> = Vec::new();
    let cells = app.radar.cells.clone();
    for c in &cells {
        for (x, y, h, r, light) in puffs(c) {
            let w = to_scene(app, sc, x, y, h);
            let (Some(s0), Some(s1)) = (app.project(w), app.project(w + Vec3::Y * r * sc.k)) else { continue };
            let rad = (s1 - s0).length();
            if rad < 0.5 || !app.scene.rect.expand(rad).contains(s0) {
                continue;
            }
            items.push(((w - eye).length(), s0, rad, light));
        }
    }
    items.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let clip = p.with_clip_rect(app.scene.rect);
    for (_, s, rad, light) in &items {
        let g = (150.0 + 95.0 * light) as u8;
        for (k, a) in [(1.0f32, 16u8), (0.7, 22), (0.42, 30)] {
            clip.circle_filled(*s, rad * k, Color32::from_rgba_unmultiplied(g, g, (g as f32 * 1.02).min(255.0) as u8, a));
        }
    }
    // ---- wiązka: klin od anteny w kierunku przemiatania
    let face = app.scene.nodes[crate::model::a350::node::STATIC as usize].transform_point3(crate::model::a350::radar_face(app.radar.az, app.radar.tilt_now));
    let ac = app.radar.ac;
    let end = |az: f32, r: f32| {
        let (x, y) = radar::world_at(&ac, r, az);
        to_scene(app, sc, x, y, radar::beam_center(ac.alt, r, app.radar.tilt_now))
    };
    let rng = cf.range;
    if let (Some(a), Some(b), Some(c)) = (app.project(face), app.project(end(app.radar.az - radar::BEAM_HALF * 2.0, rng)), app.project(end(app.radar.az + radar::BEAM_HALF * 2.0, rng))) {
        clip.add(egui::Shape::convex_polygon(vec![a, b, c], Color32::from_rgba_unmultiplied(56, 214, 238, 34), Stroke::NONE));
        if let Some(m) = app.project(end(app.radar.az, rng)) {
            clip.line_segment([a, m], Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(56, 214, 238, 150)));
        }
    }
    // ---- ślad echa
    let t = app.radar.t;
    for &(x, y, h, c, at) in &app.radar.echoes {
        let w = to_scene(app, sc, x, y, h);
        if let Some(s) = app.project(w) {
            let a = (1.0 - (t - at) / 1.4).clamp(0.0, 1.0);
            clip.circle_filled(s, 2.6, Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a * 230.0) as u8));
        }
    }

    // ---- dok kokpitu: ND (z VD), PFD przy podejściu, panel radaru
    let dock = Dock::new(app.scene.rect, theme::TOP_BAR_H);
    let pws = mode == RMode::Pws;
    let s = app.radar.clone();
    let nd = nd::Nd {
        ac: s.ac,
        range: cf.range,
        gs: if pws { s.gs } else { 480.0 },
        tas: if pws { s.gs } else { 470.0 },
        wind: if pws { (250.0, 18.0) } else { (270.0, 45.0) },
        target: if pws { "ILS27R" } else { "ABLOG" },
        route: if pws { vec![(0.0, -10.0), (0.0, 5.66)] } else { vec![(0.0, -20.0), (0.0, 140.0)] },
        off_route: s.off,
        wpts: if pws { vec![nd::Wpt { name: "RW27R", x: 0.0, y: 5.66 }] } else { vec![nd::Wpt { name: "ABLOG", x: 0.0, y: 38.0 }, nd::Wpt { name: "RIVAK", x: 0.0, y: 84.0 }, nd::Wpt { name: "TIRUL", x: 0.0, y: 130.0 }] },
        mora: Some(if pws { 24 } else { 29 }),
        vor: Some(if pws { [("BUK", 6), ("BKT", 21)] } else { [("BUK", 38), ("BKT", 41)] }),
        ws: (pws && s.ws > 0).then_some((0.0, radar::MB_Y - s.ac.y)),
        radar: Some(radar::Opts { tilt: if cf.opts.auto { s.tilt_now } else { cf.opts.tilt }, ..cf.opts }),
        vd: cf.vd,
        ..Default::default()
    };
    app.wx.update(&cells, &nd, s.az, cf.moving, app.time);
    let nd_rect = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), dock.nd.width() * nd.height() / nd::W));
    nd.draw(&p, nd_rect, Some(&mut app.wx));
    if pws || mode == RMode::Avoid {
        let pf = pfd::Pfd {
            pitch: s.pitch,
            bank: s.bank,
            ias: if pws { s.gs } else { 270.0 },
            ias_target: Some(if pws { 140.0 } else { 270.0 }),
            mach: (!pws).then_some(0.85),
            vls: pws.then_some(128.0),
            v_alpha_prot: pws.then_some(118.0),
            v_alpha_max: pws.then_some(110.0),
            vmax: Some(if pws { 182.0 } else { 340.0 }),
            alt: s.ac.alt,
            alt_sel: Some(if pws { if s.ga { 4000.0 } else { 0.0 } } else { 35000.0 }).filter(|a| *a > 0.0),
            vs: if pws { s.vs } else { 0.0 },
            heading: (if pws { 270.0 } else { 84.0 }) + s.ac.hdg,
            qnh: pws.then_some(1013.0),
            fma: if pws {
                if s.ga { ["MAN TOGA", "SRS", "GA TRK", "", "1FD2"] } else { ["SPEED", "G/S", "LOC", "CAT 3\nDUAL", "AP1+2\n1FD2\nA/THR"] }
            } else if s.off {
                ["SPEED", "ALT CRZ", "HDG", "", "AP1\n1FD2\nA/THR"]
            } else {
                ["SPEED", "ALT CRZ", "NAV", "", "AP1\n1FD2\nA/THR"]
            },
            ra: pws.then_some(s.ac.alt),
            alert: if !pws {
                None
            } else if s.ws_react {
                Some(pfd::PfdAlert::Windshear)
            } else if s.ws == 2 || (s.ga && !s.ws_react) {
                Some(pfd::PfdAlert::WsAheadRed)
            } else if s.ws == 1 {
                Some(pfd::PfdAlert::WsAheadAmber)
            } else {
                None
            },
            time: app.time as f32,
            ..Default::default()
        };
        pf.draw(&p, dock.pfd);
    }
    let panel_r = Rect::from_min_size(pos2(dock.pfd.left(), if pws || mode == RMode::Avoid { dock.pfd.bottom() + 8.0 } else { dock.pfd.top() }), vec2(dock.pfd.width(), 96.0));
    wxr_panel(&p, panel_r, &cf, rp.pws_on);
    if pws {
        thrust_levers(&p, Rect::from_min_size(pos2(panel_r.left(), panel_r.bottom() + 8.0), vec2(110.0, 120.0)), s.ga);
    }

    // ---- ramka z danymi
    let near = cells.iter().filter(|c| c.peak >= 40.0).map(|c| ((c.x - s.ac.x).powi(2) + (c.y - s.ac.y).powi(2)).sqrt() - c.r).fold(f32::INFINITY, f32::min);
    let legend = matches!(mode, RMode::Colors | RMode::Scan);
    let o = cf.opts;
    let rows = 3 + usize::from(!pws) + usize::from(!o.auto);
    let h = 62.0 + rows as f32 * 19.0 + if legend { 82.0 } else { 0.0 } + if matches!(mode, RMode::Avoid | RMode::Pws) { 24.0 } else { 0.0 };
    let r = panel(app, &p, 380.0, h, "Radar pogodowy");
    let mut y = r.top();
    if matches!(mode, RMode::Avoid | RMode::Pws) {
        let c = if s.ws == 2 || s.ws_react { Color32::from_rgb(255, 107, 91) } else if s.ws == 1 { Color32::from_rgb(255, 176, 0) } else { Color32::from_rgb(250, 204, 21) };
        bold(&p, pos2(r.left(), y), Align2::LEFT_TOP, &s.phase, 12.5, c);
        y += 24.0;
    }
    let line = |y: &mut f32, k: &str, v: String| {
        txt(&p, pos2(r.left(), *y), Align2::LEFT_TOP, k, 12.5, theme::PAPER_2);
        bold(&p, pos2(r.right(), *y), Align2::RIGHT_TOP, v, 12.5, theme::PAPER);
        *y += 19.0;
    };
    line(&mut y, "tryb", format!("{} · {}", if o.turb { "WX+T" } else { "WX" }, if o.auto { "AUTO (obraz 3D)".to_string() } else { format!("pochylenie ręczne {}{:.1}°", if o.tilt > 0.0 { "+" } else { "" }, o.tilt).replace('.', ",") }));
    line(&mut y, "zasięg ND", format!("{:.0} NM", cf.range));
    line(&mut y, "wysokość", if pws { format!("{:.0} ft nad pasem", s.ac.alt) } else { format!("FL{:.0}", s.ac.alt / 100.0) });
    if !pws && near.is_finite() {
        line(&mut y, "silne echo (≥ 40 dBZ)", if near <= 0.0 { "samolot w burzy!".into() } else { format!("{near:.0} NM od samolotu") });
    }
    if !o.auto {
        let lo = (radar::beam_center(s.ac.alt, 40.0, o.tilt - radar::BEAM_HALF) / 1000.0).max(0.0);
        let hi = radar::beam_center(s.ac.alt, 40.0, o.tilt + radar::BEAM_HALF) / 1000.0;
        line(&mut y, "wiązka w 40 NM", format!("od {lo:.1} do {hi:.1} tys. ft").replace('.', ","));
    }
    if legend {
        y += 4.0;
        for (_, c, name, rain) in radar::LEVELS.iter().rev() {
            p.rect_filled(Rect::from_min_size(pos2(r.left(), y + 2.0), vec2(14.0, 12.0)), 2.0, Color32::from_rgb(c[0], c[1], c[2]));
            txt(&p, pos2(r.left() + 22.0, y), Align2::LEFT_TOP, format!("{name} – {rain}"), 12.0, theme::PAPER_2);
            y += 19.0;
        }
    }
    let note = match mode {
        RMode::Turb => "Magenta do 40 NM – turbulencja z rozrzutu prędkości kropel (efekt Dopplera).",
        RMode::Avoid => "Wiatr z lewej (270°/45 kt) znosi kowadło i grad w prawo – omija się pod wiatr.",
        _ => "Burze w scenie w skróconej skali; kolorowe punkty – echo tam, gdzie trafia wiązka.",
    };
    p.text(pos2(r.left(), r.bottom() - 2.0), Align2::LEFT_BOTTOM, note, FontId::proportional(11.0), theme::PAPER_3);
}

/// Panel radaru pogodowego (WXR) w kokpicie: przełączniki trybu, pochylenia i PWS.
fn wxr_panel(p: &Painter, r: Rect, cf: &radar::Conf, pws_on: bool) {
    p.rect_filled(r, 6.0, Color32::from_rgb(52, 57, 64));
    p.rect_stroke(r, 6.0, Stroke::new(1.0_f32, Color32::from_rgb(90, 96, 104)), egui::StrokeKind::Inside);
    let o = cf.opts;
    let knobs: [(&str, &[&str], usize); 3] = [
        ("WX", &["WX", "WX+T", "MAP"], if o.turb { 1 } else { 0 }),
        ("TILT", &["AUTO", "MAN"], if o.auto { 0 } else { 1 }),
        ("PWS", &["AUTO", "OFF"], if pws_on { 0 } else { 1 }),
    ];
    let w = r.width() / 3.0;
    for (i, (title, pos, sel)) in knobs.iter().enumerate() {
        let c = pos2(r.left() + w * (i as f32 + 0.5), r.top() + 52.0);
        p.text(pos2(c.x, r.top() + 10.0), Align2::CENTER_CENTER, *title, FontId::monospace(10.0), Color32::from_rgb(230, 232, 235));
        let n = pos.len();
        for (k, lbl) in pos.iter().enumerate() {
            let a = (-50.0 + 100.0 * k as f32 / (n as f32 - 1.0).max(1.0)).to_radians();
            let at = c + vec2(a.sin(), -a.cos()) * 27.0;
            p.text(at, Align2::CENTER_CENTER, *lbl, FontId::monospace(8.5), if k == *sel { Color32::WHITE } else { Color32::from_rgb(160, 166, 174) });
        }
        p.circle_filled(c, 13.0, Color32::from_rgb(28, 31, 35));
        p.circle_stroke(c, 13.0, Stroke::new(1.5_f32, Color32::from_rgb(110, 116, 124)));
        let a = (-50.0 + 100.0 * *sel as f32 / (n as f32 - 1.0).max(1.0)).to_radians();
        p.line_segment([c, c + vec2(a.sin(), -a.cos()) * 12.0], Stroke::new(2.5_f32, Color32::WHITE));
    }
    if !o.auto {
        p.text(pos2(r.left() + w * 1.5, r.bottom() - 10.0), Align2::CENTER_CENTER, format!("{:+.1}°", o.tilt), FontId::monospace(10.0), col::CYAN);
    }
}

/// Dźwignie ciągu (podejście: A/THR w zakresie CL, odejście – TOGA).
fn thrust_levers(p: &Painter, r: Rect, toga: bool) {
    p.rect_filled(r, 6.0, Color32::from_rgb(40, 44, 50));
    let detents = [("TOGA", 0.08), ("FLX\nMCT", 0.28), ("CL", 0.48), ("IDLE", 0.78), ("REV", 0.95)];
    let (x0, x1) = (r.left() + 44.0, r.right() - 10.0);
    for (name, f) in detents {
        let y = r.top() + 8.0 + (r.height() - 16.0) * f;
        p.line_segment([pos2(x0 - 4.0, y), pos2(x1, y)], Stroke::new(1.0_f32, Color32::from_rgb(110, 116, 124)));
        p.text(pos2(r.left() + 6.0, y), Align2::LEFT_CENTER, name, FontId::monospace(8.5), Color32::from_rgb(210, 214, 220));
    }
    let f = if toga { 0.08 } else { 0.48 };
    let y = r.top() + 8.0 + (r.height() - 16.0) * f;
    for k in 0..2 {
        let x = x0 + 12.0 + k as f32 * 26.0;
        p.line_segment([pos2(x, r.bottom() - 6.0), pos2(x, y)], Stroke::new(5.0_f32, Color32::from_rgb(30, 32, 36)));
        p.rect_filled(Rect::from_center_size(pos2(x, y), vec2(20.0, 10.0)), 3.0, Color32::from_rgb(220, 222, 226));
    }
    if !toga {
        p.text(pos2(r.right() - 6.0, r.bottom() - 4.0), Align2::RIGHT_BOTTOM, "A/THR", FontId::monospace(8.5), col::GREEN);
    }
}
