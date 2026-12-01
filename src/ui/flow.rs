//! Strugi powietrza wokół skrzydła rysowane nad sceną: nad skrzydłem szybsze i zimne w kolorze (niższe
//! ciśnienie), pod nim wolniejsze i ciepłe (wyższe ciśnienie); przed skrzydłem lekko w górę, za nim w dół.

use eframe::egui::{self, Color32, Stroke};

use crate::app::App;
use crate::model::a350::{wing_profile, wing_section_point};

/// Położenie strugi (h – wysokość startowa w cięciwach) w miejscu u.
fn path_v(r: f32, h: f32, u: f32) -> f32 {
    let infl = (-(h.abs()) / 0.32).exp();
    let surf = |s: f32| {
        let (up, lo) = wing_profile(r, s);
        if h >= 0.0 { up } else { lo }
    };
    // przemieszczenie wymuszone przez skrzydło: dojście do krawędzi natarcia, obrys profilu, odchylenie w dół
    let shape = if u < 0.0 {
        let k = (u * 4.0).exp();
        surf(0.0) * k + 0.03 * k
    } else if u <= 1.0 {
        surf(u)
    } else {
        surf(1.0) - 0.14 * (1.0 - (-(u - 1.0) * 1.6).exp())
    };
    let down = if u > 1.0 { -0.06 * (1.0 - (-(u - 1.0) * 1.2).exp()) * (1.0 - infl) } else { 0.0 };
    h + infl * shape + down + if h >= 0.0 { 0.012 * infl } else { -0.012 * infl }
}

/// Prędkość strugi w miejscu u (1 – prędkość lotu).
fn speed(h: f32, u: f32) -> f32 {
    let infl = (-(h.abs()) / 0.32).exp();
    let bump = (-((u - 0.3) / 0.35).powi(2)).exp();
    if h >= 0.0 { 1.0 + 0.75 * infl * bump } else { 1.0 - 0.3 * infl * bump }
}

pub fn draw(app: &App, ui: &egui::Ui) {
    let p = ui.painter();
    let t = app.time as f32;
    let (u0, u1) = (-0.7f32, 2.0f32);
    for r in [26.0f32] {
        for (k, h) in [-0.5f32, -0.34, -0.22, -0.13, -0.07, -0.03, 0.02, 0.06, 0.11, 0.17, 0.25, 0.36, 0.5].iter().enumerate() {
            // linia prądu (słaba) i kreski płynące wzdłuż niej z prędkością miejscową
            let mut prev = None;
            let n = 60;
            for i in 0..=n {
                let u = u0 + (u1 - u0) * i as f32 / n as f32;
                let q = app.project(wing_section_point(r, u, path_v(r, *h, u)));
                if let (Some(a), Some(b)) = (prev, q) {
                    p.line_segment([a, b], Stroke::new(1.0_f32, Color32::from_white_alpha(28)));
                }
                prev = q;
            }
            for d in 0..6 {
                // położenie kreski: całka z prędkości przybliżona przez ruch z prędkością średnią strugi
                let phase = (t * 0.35 + d as f32 / 6.0 + k as f32 * 0.137).fract();
                let mut u = u0 + (u1 - u0) * phase;
                // na górze kreski wyprzedzają (szybciej tam, gdzie prędkość większa)
                u += (speed(*h, u) - 1.0) * 0.25;
                let len = 0.09 * speed(*h, u);
                let a = app.project(wing_section_point(r, u, path_v(r, *h, u)));
                let b = app.project(wing_section_point(r, u + len, path_v(r, *h, u + len)));
                let v = speed(*h, u);
                let c = if v > 1.0 {
                    Color32::from_rgb(90, 200, 255).lerp_to_gamma(Color32::from_rgb(170, 235, 255), ((v - 1.0) / 0.75).clamp(0.0, 1.0))
                } else {
                    Color32::from_rgb(255, 170, 90).lerp_to_gamma(Color32::from_rgb(255, 110, 70), ((1.0 - v) / 0.3).clamp(0.0, 1.0))
                };
                if let (Some(a), Some(b)) = (a, b) {
                    p.line_segment([a, b], Stroke::new(2.4_f32, c));
                }
            }
        }
    }
}
