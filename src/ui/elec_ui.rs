//! Nakładka modułu elektryki: prąd płynący przewodami (kropki od źródeł do szaf rozdzielczych i dalej do
//! odbiorników), wirujące śmigło RAT i opis bieżącego etapu przebiegu.

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Pos2, Rect, Shape, Stroke};

use super::theme;
use crate::app::App;
use crate::elec::{self, EMode};

pub fn elec_state(app: &App) -> Option<(EMode, elec::State)> {
    let crate::story::Story::Elec(m) = app.tab().story? else { return None };
    let run = app.target.on(crate::lesson::EP::Run) && m != EMode::Home;
    Some((m, elec::state(m, if run { app.story_t } else { -1.0 })))
}

pub fn draw(app: &App, ui: &egui::Ui) {
    let Some((mode, st)) = elec_state(app) else { return };
    let p = ui.painter().with_clip_rect(app.scene.rect);
    let world = app.scene.nodes[crate::model::a350::node::STATIC as usize];
    let time = app.time as f32;
    for (path, c, on) in elec::flows(&st) {
        if !on {
            continue;
        }
        let pts: Vec<Pos2> = path.iter().filter_map(|q| app.project(world.transform_point3(*q))).collect();
        if pts.len() != path.len() {
            continue;
        }
        let col = Color32::from_rgb(c[0], c[1], c[2]);
        p.add(Shape::line(pts.clone(), Stroke::new(2.0_f32, col.gamma_multiply(0.35))));
        let total: f32 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        let n = ((total / 26.0) as usize).clamp(6, 40);
        for i in 0..n {
            let mut d = (time * 0.35 + i as f32 / n as f32).fract() * total;
            for w in pts.windows(2) {
                let l = (w[1] - w[0]).length();
                if d <= l {
                    p.circle_filled(w[0] + (w[1] - w[0]) * (d / l.max(1e-3)), 3.0, col);
                    break;
                }
                d -= l;
            }
        }
    }
    // śmigło RAT: tarcza ruchu, gdy się kręci
    if st.rat_spin > 0.05 {
        let tip = world.transform_point3(elec::rat_tip(1.0) + glam::Vec3::new(-0.27, 0.0, 0.0));
        if let (Some(c), Some(e)) = (app.project(tip), app.project(tip + glam::Vec3::Y * 0.68)) {
            let r = (e - c).length();
            p.circle_filled(c, r, Color32::from_rgba_unmultiplied(200, 205, 212, (40.0 * st.rat_spin) as u8));
            let a = time * 40.0 * st.rat_spin;
            for k in 0..2 {
                let ang = a + k as f32 * std::f32::consts::PI;
                p.line_segment([c, c + vec2(ang.cos(), ang.sin()) * r], Stroke::new(3.0_f32, Color32::from_rgba_unmultiplied(40, 44, 50, 160)));
            }
        }
    }
    caption(&p, app.scene.rect, elec::stages(mode), st.stage);
}

/// Opis bieżącego etapu przebiegu (tytuł w kolorze etapu, tekst, pasek postępu etapów) u dołu sceny.
pub fn caption(p: &egui::Painter, r: Rect, stages: &[crate::story::Stage], stage: i32) {
    if stage >= 0 && !stages.is_empty() {
        let s = &stages[(stage as usize).min(stages.len() - 1)];
        let w = (r.width() * 0.42).clamp(360.0, 620.0);
        let title = p.layout_no_wrap(format!("{}. {}", (stage as usize).min(stages.len() - 1) + 1, s.title), FontId::new(15.0, theme::bold()), Color32::from_rgb(s.color[0], s.color[1], s.color[2]));
        let body = p.layout(s.text.to_string(), FontId::proportional(13.5), theme::PAPER_2, w - 32.0);
        let h = title.size().y + body.size().y + 30.0;
        let b = Rect::from_min_size(pos2(r.center().x - w / 2.0, r.bottom() - h - 40.0), vec2(w, h));
        p.rect_filled(b, 14.0, theme::GLASS_FILL);
        p.rect_stroke(b, 14.0, Stroke::new(1.0_f32, Color32::from_rgb(s.color[0], s.color[1], s.color[2]).gamma_multiply(0.6)), egui::StrokeKind::Inside);
        p.galley(b.min + vec2(16.0, 12.0), title.clone(), theme::PAPER);
        p.galley(b.min + vec2(16.0, 20.0 + title.size().y), body, theme::PAPER_2);
        // pasek postępu etapów
        let n = stages.len();
        for i in 0..n {
            let x0 = b.left() + 16.0 + i as f32 * (w - 32.0) / n as f32;
            let seg = Rect::from_min_size(pos2(x0, b.bottom() - 8.0), vec2((w - 32.0) / n as f32 - 4.0, 3.0));
            p.rect_filled(seg, 1.5, if (i as i32) <= stage { Color32::from_rgb(s.color[0], s.color[1], s.color[2]) } else { Color32::from_white_alpha(30) });
        }
        let _ = Align2::LEFT_TOP;
    }
}
