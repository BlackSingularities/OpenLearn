//! Nakładka modułu elektryki: prąd płynący przewodami (wspólne cząstki od źródeł do szaf rozdzielczych i dalej do
//! odbiorników), wirujące śmigło RAT i opis bieżącego etapu przebiegu.

use eframe::egui::{self, vec2, Color32, Rect, Stroke};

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
        if on {
            super::particles::pipe(world, &path, Color32::from_rgb(c[0], c[1], c[2]), true, 8.0, time);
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

/// Opis bieżącego etapu przebiegu (tytuł w kolorze etapu, tekst, postęp etapów) na pasku u dołu sceny.
pub fn caption(p: &egui::Painter, r: Rect, stages: &[crate::story::Stage], stage: i32) {
    if stage >= 0 && !stages.is_empty() {
        let i = (stage as usize).min(stages.len() - 1);
        let s = &stages[i];
        let accent = Color32::from_rgb(s.color[0], s.color[1], s.color[2]);
        theme::bottom_note(p, r, theme::Note { title: Some(format!("{}. {}", i + 1, s.title)), body: s.text, accent, progress: Some((stages.len(), i, 1.0)), right: None, alpha: 1.0 });
    }
}
