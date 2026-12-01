//! Nakładka modułu kadłuba: przewody etapów (bieżący jasny, wcześniejsze przygaszone), mgła i ramka przy
//! dekompresji, dym i gaz gaśniczy w ładowni, ECAM (CRUISE, alarmy) i opis etapu.

use eframe::egui::{self, pos2, vec2, Align2, Color32, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use super::cockpit::{col, ecam, Dock};
use super::engine_ui::{bold, panel, txt};
use super::theme;
use crate::app::App;
use crate::fus::{self, FusMode};
use crate::story;

fn flow(app: &App, p: &egui::Painter, path: &[Vec3], c: Color32, bright: bool) {
    let world = app.scene.nodes[crate::model::a350::node::STATIC as usize];
    let pts: Vec<Pos2> = path.iter().filter_map(|q| app.project(world.transform_point3(*q))).collect();
    if pts.len() != path.len() {
        return;
    }
    let a = if bright { 1.0 } else { 0.35 };
    p.add(Shape::line(pts.clone(), Stroke::new(if bright { 3.0_f32 } else { 2.0 }, c.gamma_multiply(0.45 * a))));
    let total: f32 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let n = ((total / 22.0) as usize).clamp(4, 60);
    let t = app.time as f32;
    for i in 0..n {
        let mut d = (t * 0.3 + i as f32 / n as f32).fract() * total;
        for w in pts.windows(2) {
            let l = (w[1] - w[0]).length();
            if d <= l {
                let q = w[0] + (w[1] - w[0]) * (d / l.max(1e-3));
                if bright {
                    // strzałka w kierunku przepływu
                    let dir = (w[1] - w[0]) / l.max(1e-3);
                    let nrm = vec2(-dir.y, dir.x);
                    p.add(Shape::convex_polygon(vec![q + dir * 5.0, q - dir * 3.0 + nrm * 3.5, q - dir * 3.0 - nrm * 3.5], c, Stroke::NONE));
                } else {
                    p.circle_filled(q, 2.0, c.gamma_multiply(a));
                }
                break;
            }
            d -= l;
        }
    }
}

pub fn draw(app: &App, ui: &egui::Ui) {
    let Some(story::Story::Fus(mode)) = app.tab().story else { return };
    let run = app.target.on(crate::lesson::EP::Run);
    let t = if run { app.story_t } else { -1.0 };
    let stages = fus::stages(mode);
    let stage = story::stage_at(stages, t);
    let p = ui.painter().with_clip_rect(app.scene.rect);
    let world = app.scene.nodes[crate::model::a350::node::STATIC as usize];
    let pr = |q: Vec3| app.project(world.transform_point3(q));
    // przewody etapów
    for (st, path, c) in fus::flows(mode) {
        let s = st as i32;
        if stage < 0 || s > stage {
            continue;
        }
        let all = stage >= stages.len() as i32;
        flow(app, &p, &path, Color32::from_rgb(c[0], c[1], c[2]), all || s == stage);
    }
    let dock = Dock::new(app.scene.rect, theme::TOP_BAR_H);
    let time = app.time as f32;
    match mode {
        FusMode::Decomp => {
            let d = fus::decomp(t.max(-1.0));
            if d.fog > 0.01 {
                p.rect_filled(app.scene.rect, 0.0, Color32::from_rgba_unmultiplied(225, 230, 236, (d.fog * 215.0) as u8));
            }
            let warn = t > 5.5 && t < 40.0;
            let ec = ecam::Ecam {
                thr_mode: Some(("CLB", 92.4)),
                n1: (84.6, 84.6),
                egt: (688.0, 692.0),
                warning: warn.then(|| ecam::Warning {
                    title: "CAB PR EXCESS CAB ALT".into(),
                    color: col::RED,
                    lines: vec!["CREW OXY MASKS.......USE".into(), "SIGNS..................ON".into(), "EMER DESCENT....INITIATE".into(), "PAX OXY MASKS.....MAN ON".into()],
                    master: t < 12.0,
                }),
                page: Some(ecam::SdPage::Cruise(ecam::Cruise { ff: (2400.0, 2400.0), fu: (9000.0, 9000.0), delta_p: d.dp, cab_alt: d.cab, cab_vs: d.cab_vs, ldg_elev: 300.0, temps: [22.0, 23.0, 22.0] })),
                time,
                ..Default::default()
            };
            let r = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), dock.nd.width() * ec.height() / ecam::W));
            ec.draw(&p, r);
            let fr = panel(app, &p, 340.0, 120.0, "Dekompresja");
            let line = |i: usize, k: &str, v: String, c: Color32| {
                let y = fr.top() + i as f32 * 19.0;
                txt(&p, pos2(fr.left(), y), Align2::LEFT_TOP, k, 12.5, theme::PAPER_2);
                bold(&p, pos2(fr.right(), y), Align2::RIGHT_TOP, v, 12.5, c);
            };
            line(0, "wysokość lotu", format!("{:.0} ft", d.alt), theme::PAPER);
            line(1, "wysokość w kabinie", format!("{:.0} ft", d.cab), if d.cab > 10000.0 { Color32::from_rgb(239, 68, 68) } else { theme::PAPER });
            let tuc = fus::tuc(d.cab);
            line(2, "czas bez tlenu", tuc.map(|s| format!("ok. {s:.0} s")).unwrap_or_else(|| "bez ograniczeń".into()), if tuc.is_some() { Color32::from_rgb(250, 204, 21) } else { theme::PAPER });
            line(3, "maski tlenowe", if d.masks > 0.5 { "wypadły".into() } else { "w panelach".into() }, theme::PAPER);
        }
        FusMode::Fire => {
            let src = Vec3::new(-17.0, -2.3, 0.6);
            if stage >= 0 && stage <= 3 {
                if let Some(c) = pr(src) {
                    for k in 0..16 {
                        let ph = (time * 0.4 + k as f32 / 16.0).fract();
                        let q = c + vec2((k as f32 * 1.7).sin() * 18.0 * ph, -60.0 * ph);
                        let a = ((1.0 - ph) * 120.0 * if stage >= 3 { 0.4 } else { 1.0 }) as u8;
                        p.circle_filled(q, 6.0 + 14.0 * ph, Color32::from_rgba_unmultiplied(90, 92, 96, a));
                    }
                    if stage == 0 {
                        p.circle_filled(c, 7.0 + 2.0 * (time * 9.0).sin(), Color32::from_rgba_unmultiplied(249, 115, 22, 200));
                    }
                }
            }
            if stage == 1 {
                for x in [-20.0f32, -17.0, -14.0, -11.5] {
                    if let Some(c) = pr(Vec3::new(x, -1.35, 0.0)) {
                        let on = (time * 3.0).fract() < 0.5;
                        p.circle_filled(c, 5.0, if on { Color32::from_rgb(239, 68, 68) } else { Color32::from_rgb(90, 30, 30) });
                    }
                }
            }
            if stage >= 3 && stage <= 4 {
                if let (Some(a), Some(b)) = (pr(Vec3::new(-21.4, -1.4, 0.0)), pr(Vec3::new(-9.9, -3.0, 0.0))) {
                    p.rect_filled(Rect::from_two_pos(a, b), 4.0, Color32::from_rgba_unmultiplied(226, 232, 240, if stage == 3 { 90 } else { 55 }));
                }
            }
            for z in [-0.8f32, 0.8] {
                if let Some(c) = pr(Vec3::new(-10.6, -2.6, z)) {
                    p.circle_filled(c, 6.0, Color32::from_rgb(220, 38, 38));
                }
            }
            if stage >= 1 {
                let ec = ecam::Ecam {
                    thr_mode: Some(("CLB", 92.4)),
                    n1: (84.6, 84.6),
                    egt: (688.0, 692.0),
                    warning: (stage <= 4).then(|| ecam::Warning {
                        title: "SMOKE FWD CARGO SMOKE".into(),
                        color: col::RED,
                        lines: ["FWD ISOL VALVE.........CLOSE", "FWD AGENT 1.............DISCH", "FWD AGENT 2.............DISCH", "LAND ASAP"].iter().skip((stage as usize).saturating_sub(2).min(3)).map(|s| s.to_string()).collect(),
                        master: stage == 1,
                    }),
                    page: Some(ecam::SdPage::Cruise(ecam::Cruise { ff: (2400.0, 2400.0), fu: (9000.0, 9000.0), delta_p: 8.4, cab_alt: 6000.0, cab_vs: 0.0, ldg_elev: 300.0, temps: [22.0, 23.0, 22.0] })),
                    time,
                    ..Default::default()
                };
                let r = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), dock.nd.width() * ec.height() / ecam::W));
                ec.draw(&p, r);
            }
        }
        FusMode::Press => {
            let ec = ecam::Ecam {
                thr_mode: Some(("CLB", 92.4)),
                n1: (84.6, 84.6),
                egt: (688.0, 692.0),
                page: Some(ecam::SdPage::Cruise(ecam::Cruise { ff: (2400.0, 2400.0), fu: (9000.0, 9000.0), delta_p: 8.4, cab_alt: 6000.0, cab_vs: 0.0, ldg_elev: 300.0, temps: [22.0, 23.0, 22.0] })),
                time,
                ..Default::default()
            };
            let r = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), dock.nd.width() * ec.height() / ecam::W));
            ec.draw(&p, r);
        }
        FusMode::Cargo => {
            // kontener w drodze: z wózka przez podnośnik do drzwi ładowni (prawa burta)
            if (2..=3).contains(&stage) {
                let door = if stage == 2 { crate::model::cabin::CARGO_DOORS[0] } else { crate::model::cabin::CARGO_DOORS[1] };
                let ph = (time * 0.45).fract();
                let q = if ph < 0.4 {
                    Vec3::new(door, crate::model::a350::GROUND + 1.0, -6.0).lerp(Vec3::new(door, crate::model::a350::GROUND + 1.0, -4.2), ph / 0.4)
                } else if ph < 0.7 {
                    Vec3::new(door, crate::model::a350::GROUND + 1.0, -4.2).lerp(Vec3::new(door, -2.3, -4.2), (ph - 0.4) / 0.3)
                } else {
                    Vec3::new(door, -2.3, -4.2).lerp(Vec3::new(door, -2.3, -2.4), (ph - 0.7) / 0.3)
                };
                if let (Some(a), Some(b)) = (pr(q + Vec3::new(-0.75, -0.8, 0.0)), pr(q + Vec3::new(0.75, 0.8, 0.0))) {
                    let r = Rect::from_two_pos(a, b);
                    p.rect_filled(r, 2.0, Color32::from_rgb(185, 192, 200));
                    p.rect_stroke(r, 2.0, Stroke::new(1.0_f32, Color32::from_rgb(90, 96, 104)), egui::StrokeKind::Inside);
                }
                // podnośnik: platforma i pomost przy progu drzwi
                if let (Some(a), Some(b)) = (pr(Vec3::new(door - 1.2, crate::model::a350::GROUND, -6.6)), pr(Vec3::new(door + 1.2, -3.1, -4.0))) {
                    p.rect_stroke(Rect::from_two_pos(a, b), 2.0, Stroke::new(2.0_f32, Color32::from_rgb(250, 204, 21)), egui::StrokeKind::Inside);
                }
            }
        }
        FusMode::Water => {}
    }
    super::elec_ui::caption(&p, app.scene.rect, stages, stage);
}
