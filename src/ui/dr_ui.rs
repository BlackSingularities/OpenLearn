//! Nakładka modułu drzwi: dźwignia otwierania i dźwignia uzbrajania na drzwiach 2L, drążek zjeżdżalni
//! wędrujący do uchwytów w podłodze, kontrolka SLIDE ARMED w okienku, lampka ciśnienia, siłownik awaryjny,
//! światła wzdłuż zjeżdżalni, pasażerowie zjeżdżający w czasie ewakuacji, siły ciśnienia na drzwiach
//! w locie, ECAM DOOR i opis etapu.

use eframe::egui::{self, pos2, vec2, Align2, Color32, Pos2, Rect, Stroke};
use glam::Vec3;

use super::cockpit::{ecam, Dock};
use super::engine_ui::{panel, txt};
use super::theme;
use crate::app::App;
use crate::dr::{self, DoorMode};
use crate::model::a350::{self, PAX_DOORS};
use crate::story;

const RED: Color32 = Color32::from_rgb(239, 68, 68);
const AMBER: Color32 = Color32::from_rgb(245, 158, 11);
const YEL: Color32 = Color32::from_rgb(250, 204, 21);
const PEOPLE: [Color32; 8] = [
    Color32::from_rgb(37, 99, 235),
    Color32::from_rgb(220, 38, 38),
    Color32::from_rgb(22, 163, 74),
    Color32::from_rgb(147, 51, 234),
    Color32::from_rgb(234, 88, 12),
    Color32::from_rgb(8, 145, 178),
    Color32::from_rgb(75, 85, 99),
    Color32::from_rgb(202, 138, 4),
];

fn tag(p: &egui::Painter, s: Pos2, text: &str, c: Color32) {
    let g = p.layout_no_wrap(text.to_string(), egui::FontId::new(12.0, theme::bold()), c);
    let r = Rect::from_center_size(s, g.size() + vec2(12.0, 6.0));
    p.rect_filled(r, 7.0, Color32::from_rgba_unmultiplied(14, 17, 22, 210));
    p.galley(r.min + vec2(6.0, 3.0), g, c);
}

pub fn draw(app: &App, ui: &egui::Ui) {
    let Some(story::Story::Door(mode)) = app.tab().story else { return };
    let run = app.target.on(crate::lesson::EP::Run);
    let t = if run { app.story_t } else { -1.0 };
    let stages = dr::stages(mode);
    let stage = story::stage_at(stages, t);
    let p = ui.painter().with_clip_rect(app.scene.rect);
    let world = app.scene.nodes[a350::node::STATIC as usize];
    let pr = |q: Vec3| app.project(world.transform_point3(q));
    let time = app.time as f32;
    let (x, z, fl) = (dr::xl2(), dr::zl2(), dr::FLOOR);
    let ds = dr::state(mode, t, 1, 1.0);
    let zi = z - 0.25; // wnętrze drzwi (strona kabiny)
    // dźwignia otwierania (obraca się w górę)
    if matches!(mode, DoorMode::Open | DoorMode::Slide) && ds.u < 0.1 {
        let o = Vec3::new(x + 0.3, fl + 1.05, zi);
        let a = -0.9 + 1.7 * ds.handle;
        if let (Some(a0), Some(a1)) = (pr(o), pr(o + Vec3::new(-a.cos() * 0.35, a.sin() * 0.35, 0.0))) {
            p.line_segment([a0, a1], Stroke::new(6.0_f32, Color32::from_rgb(220, 224, 230)));
            p.circle_filled(a0, 5.0, Color32::from_rgb(90, 96, 104));
            tag(&p, a1 + vec2(0.0, -18.0), "dźwignia otwierania", theme::PAPER);
        }
    }
    // dźwignia uzbrajania i drążek zjeżdżalni
    if matches!(mode, DoorMode::Arm | DoorMode::Slide) && ds.u < 0.1 {
        let o = Vec3::new(x - 0.2, fl + 0.55, zi);
        let a = 0.4 + 1.2 * ds.lever;
        if let (Some(a0), Some(a1)) = (pr(o), pr(o + Vec3::new(a.cos() * 0.2, a.sin() * 0.2, 0.0))) {
            p.line_segment([a0, a1], Stroke::new(5.0_f32, if ds.lever > 0.5 { RED } else { Color32::from_rgb(34, 197, 94) }));
            tag(&p, a0 + vec2(-60.0, 0.0), if ds.lever > 0.5 { "ARMED" } else { "DISARMED" }, if ds.lever > 0.5 { RED } else { Color32::from_rgb(34, 197, 94) });
        }
        let pack = Vec3::new(x, fl + 0.18, zi);
        let floor = Vec3::new(x, fl + 0.02, zi - 0.45);
        let gb = pack.lerp(floor, ds.girt);
        if let (Some(a0), Some(a1)) = (pr(gb - Vec3::X * 0.5), pr(gb + Vec3::X * 0.5)) {
            p.line_segment([a0, a1], Stroke::new(5.0_f32, AMBER));
            tag(&p, a1 + vec2(70.0, 6.0), if ds.girt > 0.95 { "drążek w uchwytach podłogi" } else { "drążek zjeżdżalni w pojemniku" }, AMBER);
        }
    }
    // kontrolka SLIDE ARMED w okienku i lampka ciśnienia
    if ds.ind && ds.u < 0.3 {
        if let Some(s) = pr(Vec3::new(x, fl + 1.2, zi + 0.05)) {
            let on = (time * 2.0).fract() < 0.75;
            p.circle_filled(s, 14.0, RED.gamma_multiply(if on { 0.35 } else { 0.15 }));
            p.circle_filled(s, 5.0, RED);
            tag(&p, s + vec2(0.0, -22.0), "SLIDE ARMED", RED);
        }
    }
    if ds.press {
        if let Some(s) = pr(Vec3::new(x + 0.25, fl + 1.35, zi)) {
            tag(&p, s, "CABIN PRESSURE – sprawdzone", AMBER);
        }
    }
    if ds.actuator {
        if let Some(s) = pr(Vec3::new(x - 0.6, fl + 1.2, z + 0.3)) {
            p.circle_filled(s, 10.0, YEL.gamma_multiply(0.4));
            tag(&p, s + vec2(0.0, -20.0), "siłownik awaryjny", YEL);
        }
    }
    // światła wzdłuż napompowanych zjeżdżalni i pasażerowie
    for k in 0..8 {
        let side = if k < 4 { 1.0 } else { -1.0 };
        let s = dr::state(mode, t, k % 4, side);
        // zjeżdżalnie z drugiej burty zasłania kadłub – bez świateł i ludzi prześwitujących przez niego
        if s.k < 0.95 || app.scene.cam.eye().z * side < 0.0 {
            continue;
        }
        let dx = PAX_DOORS[k % 4];
        for j in 0..10 {
            let u = j as f32 / 9.0;
            for w in [-1.05f32, 1.05] {
                if let Some(q) = pr(a350::slide_point(dx, side, u, w) + Vec3::Y * 0.35) {
                    p.circle_filled(q, 2.5, Color32::from_rgb(255, 250, 220));
                }
            }
        }
        if mode == DoorMode::Evac && stage >= 3 {
            let n = 6;
            for j in 0..n {
                let ph = (time * 0.55 + j as f32 / n as f32 + k as f32 * 0.13).fract();
                let q = if ph < 0.6 {
                    let u = ph / 0.6;
                    a350::slide_point(dx, side, u, if j % 2 == 0 { -0.5 } else { 0.5 }) + Vec3::Y * 0.5
                } else {
                    let e = a350::slide_point(dx, side, 1.0, 0.0);
                    e + Vec3::new(2.0 * (ph - 0.6), 0.3, side * 12.0 * (ph - 0.6))
                };
                if let Some(s) = pr(q) {
                    p.circle_filled(s, 4.0, PEOPLE[(j + k) % 8]);
                }
            }
        }
    }
    // drzwi w locie: ciśnienie dociska drzwi do ramy, ograniczniki
    if mode == DoorMode::Press && stage >= 0 {
        for yy in [-0.6f32, -0.2, 0.2, 0.6] {
            for xx in [-0.3f32, 0.0, 0.3] {
                let to = Vec3::new(x + xx, yy, zi);
                if let (Some(a), Some(b)) = (pr(to - Vec3::Z * 0.9), pr(to)) {
                    let d = (b - a).normalized();
                    p.line_segment([a, b - d * 6.0], Stroke::new(2.5_f32, RED));
                    p.add(egui::Shape::convex_polygon(vec![b, b - d * 9.0 + vec2(-d.y, d.x) * 5.0, b - d * 9.0 - vec2(-d.y, d.x) * 5.0], RED, Stroke::NONE));
                }
            }
        }
        if let Some(s) = pr(Vec3::new(x, 0.9, zi - 0.6)) {
            tag(&p, s, "nadciśnienie ok. 0,6 bara → ok. 12 t na drzwi", RED);
        }
        if stage >= 1 {
            for yy in [-0.8f32, -0.4, 0.0, 0.4, 0.8] {
                for xx in [-0.54f32, 0.54] {
                    if let Some(s) = pr(Vec3::new(x + xx, yy, z + 0.02)) {
                        p.circle_filled(s, 4.5, AMBER);
                    }
                }
            }
            if let Some(s) = pr(Vec3::new(x + 0.9, -0.9, z + 0.1)) {
                tag(&p, s, "ograniczniki drzwi i ramy", AMBER);
            }
        }
    }
    // ECAM DOOR: otwarte drzwi i uzbrojone zjeżdżalnie
    let dock = Dock::new(app.scene.rect, theme::TOP_BAR_H);
    let mut open = [false; 8];
    let mut armed = [false; 8];
    for k in 0..8 {
        let s = dr::state(mode, t, k % 4, if k < 4 { 1.0 } else { -1.0 });
        open[k] = s.u > 0.04;
        armed[k] = s.lever > 0.5;
    }
    let air = dr::flight(mode);
    let ec = ecam::Ecam {
        thr_mode: if air { Some(("CLB", 92.4)) } else { None },
        n1: if air { (84.6, 84.6) } else { (0.0, 0.0) },
        egt: if air { (688.0, 692.0) } else { (18.0, 18.0) },
        page: Some(ecam::SdPage::Door(ecam::Door { open, armed, cargo: [false; 3] })),
        tat: if air { -36.0 } else { 15.0 },
        sat: if air { -66.0 } else { 15.0 },
        isa: 0.0,
        flt: if air { "02:14".into() } else { "--:--".into() },
        gw: Some(260000.0),
        gwcg: Some(29.0),
        fob: Some(60000.0),
        time,
        ..Default::default()
    };
    let r = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), dock.nd.width() * ec.height() / ecam::W));
    ec.draw(&p, r);
    if mode == DoorMode::Evac && stage >= 3 {
        let te = (t - story::start(stages, 3)).max(0.0);
        let out = ((te / 16.0) * 440.0).min(440.0) as i32;
        let fr = panel(app, &p, 280.0, 64.0, "Ewakuacja");
        txt(&p, pos2(fr.left(), fr.top()), Align2::LEFT_TOP, format!("na zewnątrz: {out} z 440 osób"), 13.0, theme::PAPER);
        txt(&p, pos2(fr.left(), fr.top() + 18.0), Align2::LEFT_TOP, "8 wyjść · ok. 110 osób na drzwi", 11.5, theme::PAPER_3);
    }
    super::elec_ui::caption(&p, app.scene.rect, stages, stage);
}
