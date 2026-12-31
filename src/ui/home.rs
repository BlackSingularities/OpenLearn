//! Strona główna: żywy model obracający się w tle i lista modeli.

use eframe::egui::{self, Color32, FontId, RichText, Sense};

use super::theme::{self, icon};
use crate::app::App;
use crate::camera::Shot;

pub fn show(app: &mut App, ctx: &egui::Context, frame: &eframe::Frame) {
    // samolot powoli obraca się w tle
    let t = app.time as f32 * 0.06;
    let d = 50.0;
    let eye = glam::Vec3::new(t.cos() * d, 11.0, t.sin() * d);
    app.scene.cam.set(Shot { eye, target: glam::Vec3::new(-3.0, -0.5, 0.0) });
    app.hover = None;
    egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
        let screen = ui.max_rect();
        app.draw_scene(ui, frame, screen);
        // przyciemnienie po lewej pod listą modeli
        let w = 560.0f32.min(screen.width());
        let mut mesh = egui::Mesh::default();
        let r = egui::Rect::from_min_size(screen.min, egui::vec2(w + 220.0, screen.height()));
        let solid = Color32::from_rgba_premultiplied(12, 14, 18, 232);
        mesh.colored_vertex(r.left_top(), solid);
        mesh.colored_vertex(egui::pos2(r.left() + w, r.top()), solid);
        mesh.colored_vertex(r.right_top(), Color32::TRANSPARENT);
        mesh.colored_vertex(r.left_bottom(), solid);
        mesh.colored_vertex(egui::pos2(r.left() + w, r.bottom()), solid);
        mesh.colored_vertex(r.right_bottom(), Color32::TRANSPARENT);
        mesh.add_triangle(0, 1, 3);
        mesh.add_triangle(1, 4, 3);
        mesh.add_triangle(1, 2, 4);
        mesh.add_triangle(2, 5, 4);
        ui.painter().add(mesh);

        let inner = egui::Rect::from_min_size(screen.min + egui::vec2(48.0, 40.0), egui::vec2(w - 80.0, screen.height() - 60.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::Image::new(&theme::logo(ctx)).fit_to_exact_size(egui::vec2(44.0, 44.0)));
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Open Learn").size(30.0).family(theme::bold()));
                    ui.label(RichText::new("Jak to działa – od środka, krok po kroku").size(14.0).color(theme::PAPER_3));
                });
            });
            ui.add_space(26.0);
            ui.label(theme::kicker("Modele"));
            ui.add_space(4.0);
            egui::ScrollArea::vertical().auto_shrink([false, false]).max_height(inner.height() - 150.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                for i in 0..app.topics.len() {
                    let (title, summary, accent, scenes, chapters) = {
                        let t = &app.topics[i];
                        (t.title, t.summary, t.accent, t.scenario_count(), t.scenarios.len())
                    };
                    let sub = format!("Rozdziały: {chapters} · scenariusze: {scenes}");
                    if card(ui, icon::AIRPLANE_TILT, title, summary, Some(&sub), theme::rgb(accent), true).clicked() {
                        app.open_topic(i);
                    }
                }
                ui.add_space(10.0);
                ui.label(theme::kicker("Wkrótce w wersji natywnej"));
                for u in crate::topics::UPCOMING {
                    card(ui, u.glyph, u.title, u.summary, None, theme::rgb(u.color), false);
                }
            });
            ui.add_space(10.0);
            super::update_badge(app, ui);
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{}  Ctrl+K – szukaj w lekcjach", icon::MAGNIFYING_GLASS)).size(12.5).color(theme::PAPER_3));
                ui.label(RichText::new(format!("·  wersja {}", env!("CARGO_PKG_VERSION"))).size(12.5).color(theme::PAPER_3));
            });
        });
    });
}

/// Karta modelu; nieaktywna jest wyszarzona i nie reaguje na kliknięcie.
fn card(ui: &mut egui::Ui, glyph: &str, title: &str, summary: &str, sub: Option<&str>, accent: Color32, active: bool) -> egui::Response {
    let w = ui.available_width() - 12.0;
    let h = if active { 112.0 } else { 70.0 };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), if active { Sense::click() } else { Sense::hover() });
    theme::focus_ring(ui, &resp, rect, 14.0);
    let p = ui.painter();
    let hov = active && resp.hovered();
    p.rect_filled(rect, 14.0, if hov { Color32::from_white_alpha(18) } else { Color32::from_white_alpha(if active { 10 } else { 5 }) });
    if active {
        p.rect_stroke(rect, 14.0, egui::Stroke::new(1.0_f32, if hov { accent } else { Color32::from_white_alpha(20) }), egui::StrokeKind::Inside);
    }
    let fade = |c: Color32| if active { c } else { c.gamma_multiply(0.45) };
    let badge = egui::Rect::from_min_size(rect.min + egui::vec2(14.0, 14.0), egui::vec2(42.0, 42.0));
    p.rect_filled(badge, 12.0, fade(accent.gamma_multiply(0.22)));
    p.text(badge.center(), egui::Align2::CENTER_CENTER, glyph, FontId::proportional(22.0), fade(accent));
    let x = badge.right() + 14.0;
    let tw = rect.right() - x - 14.0;
    p.text(egui::pos2(x, rect.top() + 14.0), egui::Align2::LEFT_TOP, title, FontId::new(16.5, theme::bold()), fade(theme::PAPER));
    let g = p.layout(summary.to_string(), FontId::proportional(13.0), fade(theme::PAPER_2), tw);
    let lines = if active { 2 } else { 1 };
    let clip = egui::Rect::from_min_size(egui::pos2(x, rect.top() + 38.0), egui::vec2(tw, 19.0 * lines as f32));
    ui.painter().with_clip_rect(clip).galley(clip.min, g, theme::PAPER_2);
    if let Some(s) = sub {
        ui.painter().text(egui::pos2(x, rect.bottom() - 14.0), egui::Align2::LEFT_BOTTOM, s, FontId::proportional(12.0), theme::PAPER_3);
        ui.painter().text(rect.right_bottom() - egui::vec2(16.0, 14.0), egui::Align2::RIGHT_BOTTOM, format!("Otwórz {}", icon::ARROW_RIGHT), FontId::new(13.0, theme::bold()), if hov { accent } else { theme::PAPER_2 });
    }
    resp
}
