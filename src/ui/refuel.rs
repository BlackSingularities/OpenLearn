//! Tankowanie: etapy z opisem, kropki paliwa od złącza do zbiorników i od zbiornika do silnika,
//! ramka jak strona FUEL na ekranie w kokpicie.

use eframe::egui::{self, pos2, vec2, Color32, FontId, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use super::theme;
use crate::app::App;
use crate::model::a350::{engine_origin, refuel_coupler};

/// Etap tankowania w chwili t: opis i ilość paliwa (t) w zbiornikach L, środkowym, P.
pub fn stage(t: f32) -> (&'static str, [f32; 3]) {
    let fill = |a: f32, b: f32| ((t - a) / (b - a)).clamp(0.0, 1.0);
    let wing = 3.0 + 34.0 * fill(14.0, 30.0);
    let centre = 1.0 + 49.0 * fill(28.0, 40.0);
    let txt = if t < 7.0 {
        "Cysterna podjeżdża pod prawe skrzydło"
    } else if t < 10.0 {
        "Najpierw przewód uziemiający – iskra elektryczności statycznej nie zapali oparów"
    } else if t < 14.0 {
        "Platforma w górę, wąż przykręcony do złącza tankowania pod skrzydłem"
    } else if t < 30.0 {
        "Paliwo płynie rurą wzdłuż skrzydła – najpierw do zbiorników w skrzydłach"
    } else if t < 40.0 {
        "…potem do zbiornika środkowego pod kadłubem"
    } else {
        "Pompy w zbiorniku tłoczą paliwo przez pylon do silnika – do regulatora i wtryskiwaczy"
    };
    (txt, [wing, centre, wing])
}

pub fn draw(app: &App, ui: &egui::Ui) {
    let p = ui.painter();
    let t = app.refuel_t;
    let time = app.time as f32;
    let running = app.target.on(crate::lesson::EP::Run);
    let (caption, _) = stage(t);
    // kropki wzdłuż łamanej (w przestrzeni sceny)
    let dots = |pts: &[Vec3], color: Color32| {
        let screen: Vec<Pos2> = pts.iter().filter_map(|q| app.project(*q)).collect();
        if screen.len() != pts.len() {
            return;
        }
        p.add(Shape::line(screen.clone(), Stroke::new(2.0_f32, color.gamma_multiply(0.4))));
        let total: f32 = screen.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        for i in 0..18 {
            let mut d = ((time * 0.25 + i as f32 / 18.0).fract()) * total;
            for w in screen.windows(2) {
                let l = (w[1] - w[0]).length();
                if d <= l {
                    p.circle_filled(w[0] + (w[1] - w[0]) * (d / l.max(1e-3)), 3.5, color);
                    break;
                }
                d -= l;
            }
        }
    };
    let orange = Color32::from_rgb(251, 146, 60);
    let c = refuel_coupler();
    if running && t > 14.0 && t < 40.0 {
        dots(&[c, Vec3::new(-3.5, -1.6, -8.0), Vec3::new(-5.0, -2.0, -2.0)], orange);
        dots(&[c, Vec3::new(3.0, -0.8, -22.0)], orange);
        dots(&[Vec3::new(-5.0, -2.0, -2.0), Vec3::new(-4.0, -2.0, 6.0), Vec3::new(0.0, -1.3, 14.0)], orange);
    }
    if running && t >= 40.0 {
        let e = engine_origin();
        dots(&[Vec3::new(0.0, -1.4, 12.0), Vec3::new(-3.6, -1.9, 10.6), Vec3::new(-4.4, -2.6, 10.6), e + Vec3::new(1.0, 0.0, 0.0)], orange);
    }
    // paliwo w zbiornikach pokazuje strona FUEL na ECAM (dok ekranów)
    let r = app.scene.rect;
    if running {
        let g = p.layout(caption.to_string(), FontId::new(14.5, theme::bold()), theme::PAPER, 560.0);
        let b = Rect::from_center_size(pos2(r.center().x, r.top() + 70.0), g.size() + vec2(30.0, 18.0));
        p.rect_filled(b, 12.0, theme::GLASS_FILL);
        p.galley(b.center() - g.size() / 2.0, g, theme::PAPER);
    }
}
