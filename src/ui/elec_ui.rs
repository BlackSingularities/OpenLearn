//! Nakładki laboratoriów elektryki: prąd płynący przewodami od źródeł (IDG, APU GEN, gniazdo zasilania
//! z płyty, generator awaryjny) do przedziału elektroniki i dalej do odbiorników, płyn niebieskiego układu od
//! RAT do generatora awaryjnego, podpisy źródeł, tarcza wirującego śmigła RAT oraz ramka ze stroną ELEC ekranu
//! ECAM i listą etapów. Przeniesione z modułu „Elektryka” wersji A350.

use eframe::egui::{vec2, Color32, Pos2, Rect, Shape, Stroke, StrokeKind};
use glam::Vec3;

use super::lab::{stage_list, Ctx, Info};
use super::particles::pipe;
use super::theme;
use crate::el::{self, ElMode, Src, State};
use crate::model::a320_elec as m;

const GEN: Color32 = Color32::from_rgb(163, 230, 53);
const APU: Color32 = Color32::from_rgb(245, 158, 11);
const EXT: Color32 = Color32::from_rgb(250, 204, 21);
const EMER: Color32 = Color32::from_rgb(52, 211, 153);
const BLUE: Color32 = Color32::from_rgb(59, 130, 246);
const BUS: Color32 = Color32::from_rgb(125, 211, 252);
const USE: Color32 = Color32::from_rgb(253, 230, 138);
const BAT: Color32 = Color32::from_rgb(56, 189, 248);
const OFF: Color32 = Color32::from_rgb(148, 163, 184);
const AMBER: Color32 = Color32::from_rgb(251, 146, 60);

/// Generator awaryjny (napędzany płynem niebieskiego układu hydraulicznego) – przy wnęce podwozia głównego.
fn emer_gen() -> Vec3 {
    crate::model::a320::pt(18.6, 2.35, -0.45)
}

/// Przewód od generatora silnika (1 – lewy, −1 – prawy) przez pylon, skrzydło i pod podłogą do przedziału elektroniki.
fn feeder(side: f32) -> Vec<Vec3> {
    let g = m::idg(side);
    let i = crate::model::a320::engine_inlet();
    let e = m::ebay();
    let z = side * i.z;
    vec![g, Vec3::new(g.x + 0.5, i.y + 0.2, z), Vec3::new(i.x + 2.2, i.y + 1.3, z), Vec3::new(-3.0, -1.2, side * 2.4), Vec3::new(-8.0, -0.75, side * 0.9), e + Vec3::new(0.5, 0.1, side * 0.3)]
}

/// Prąd w przewodach: droga, kolor, czy płynie.
fn flows(s: &State) -> Vec<(Vec<Vec3>, Color32, bool)> {
    let e = m::ebay();
    let sk = m::socket();
    let g = crate::model::a320_apu::gen_center();
    let eg = emer_gen();
    let h = m::rat_hinge();
    let main = s.ac1 || s.ac2;
    let ck = crate::model::a320_cockpit::eye() - Vec3::new(-0.5, 0.45, 0.0);
    let used = |w: Src| s.src.contains(&w);
    let pumps = |side: f32| vec![e, Vec3::new(-8.0, -0.75, side * 1.0), Vec3::new(-3.0, -1.2, side * 2.4), Vec3::new(-1.5, -1.1, side * 6.5)];
    vec![
        (feeder(1.0), GEN, used(Src::Gen1)),
        (feeder(-1.0), GEN, used(Src::Gen2)),
        (vec![g, Vec3::new(g.x - 1.8, g.y - 0.1, 0.35), Vec3::new(10.0, -0.75, 0.45), Vec3::new(-9.0, -0.75, 0.45), e + Vec3::new(0.4, 0.15, 0.1)], APU, used(Src::Apu)),
        (vec![sk, sk + Vec3::new(0.0, 0.35, 0.1), e + Vec3::new(-0.1, -0.25, -0.2), e], EXT, used(Src::Ext)),
        (vec![h + Vec3::new(0.1, -0.1, 0.0), Vec3::new(h.x - 0.8, eg.y, -0.8), eg], BLUE, s.emer || (s.rat_spin > 0.5 && s.stage >= 4)),
        (vec![eg, Vec3::new(eg.x - 2.0, -0.75, -0.35), Vec3::new(-9.0, -0.75, -0.35), e + Vec3::new(0.4, 0.0, -0.1)], EMER, s.emer),
        // odbiorniki: kokpit (szyny ESS), kabina, kuchnia, pompy paliwa w skrzydłach
        (vec![e, e + Vec3::new(-0.6, 0.6, 0.0), ck], BUS, s.ac_ess),
        (vec![e, Vec3::new(-10.5, -0.5, 0.7), Vec3::new(-10.0, 1.4, 0.7), Vec3::new(14.0, 1.5, 0.7)], USE, main),
        (vec![e, Vec3::new(-11.0, -0.5, -0.6), crate::model::a320_hold::galley()], USE, main && !s.shed),
        (pumps(1.0), USE, s.ac1),
        (pumps(-1.0), USE, s.ac2),
    ]
}

pub(crate) fn draw(c: &Ctx, md: ElMode) {
    let stg = el::stages(md);
    let t = el::clock(md, c.app.tl.t);
    let s = el::state(md, t);
    let time = c.app.time as f32;
    for (path, cl, on) in flows(&s) {
        if on {
            pipe(c.world, &path, cl, true, 8.0, time);
        }
    }
    tags(c, md, &s);
    rat_disc(c, &s);

    let mut i = Info::new(&c.p);
    let k = s.stage.max(0) as usize;
    let sg = &stg[k];
    i.head(format!("{}. {}", k + 1, sg.title), theme::rgb(sg.color));
    i.line(sg.text, theme::PAPER);
    let w = super::card::width() - 28.0;
    i.draw(w * 570.0 / 768.0 + 34.0, move |p, r| {
        let scr = Rect::from_min_size(r.min, vec2(r.width(), r.height()));
        p.rect_filled(scr, 8.0, Color32::from_rgb(4, 6, 8));
        p.rect_stroke(scr, 8.0, Stroke::new(1.0_f32, Color32::from_white_alpha(30)), StrokeKind::Inside);
        p.text(scr.center_top() + vec2(0.0, 14.0), eframe::egui::Align2::CENTER_CENTER, "ELEC", eframe::egui::FontId::monospace(13.0), Color32::from_rgb(236, 240, 244));
        let inner = Rect::from_min_size(scr.min + vec2(4.0, 28.0), vec2(scr.width() - 8.0, (scr.width() - 8.0) * 570.0 / 768.0));
        super::a320_du::elec_page(p, inner, &s, time);
    });
    i.note("Strona ELEC dolnego ekranu ECAM: zielone – jest prąd, bursztynowe – brak.");
    stage_list(&mut i, stg, t, k);
    i.show(c.app, "Sieć elektryczna");
}

/// Podpisy źródeł prądu przy częściach: zielony – zasila sieć, bursztynowy – gotowe albo uszkodzone, szary – wyłączone.
fn tags(c: &Ctx, md: ElMode, s: &State) {
    let used = |w: Src| s.src.contains(&w);
    let col = |on: bool, warn: bool| if on { GEN } else if warn { AMBER } else { OFF };
    let air = el::flight(md);
    if s.run > 0.05 || air || md == ElMode::Eng {
        c.tag(m::idg(1.0) + Vec3::new(0.0, -0.35, 0.3), "GEN 1 · IDG", col(used(Src::Gen1), false));
        c.tag(m::idg(-1.0) + Vec3::new(0.0, -0.35, -0.3), if s.gen2_fault { "GEN 2 · FAULT" } else { "GEN 2 · IDG" }, col(used(Src::Gen2), s.gen2_fault));
    }
    if s.apu_n > 0.02 || md == ElMode::Apu {
        c.tag(crate::model::a320_apu::gen_center() + Vec3::new(0.0, 0.8, 0.0), if s.apu_av && !used(Src::Apu) { "APU GEN · AVAIL" } else { "APU GEN" }, col(used(Src::Apu), s.apu_av));
    }
    if s.gpu > 0.02 && s.gpu < 1.98 {
        c.tag(m::socket() + Vec3::new(0.0, -0.45, -0.2), if s.ext { "EXT PWR · ON" } else if s.ext_av { "EXT PWR · AVAIL" } else { "EXT PWR" }, col(s.ext, s.ext_av));
        let (d, _) = m::gpu_offset(s.gpu);
        c.tag(m::gpu_park() + d + Vec3::new(0.0, 1.75, 0.0), "GPU", EXT);
    }
    let bc = if s.charge { GEN } else if s.bat { BAT } else { OFF };
    c.tag(m::battery(-1.0) + Vec3::new(0.0, -0.5, -0.4), if s.charge { "BAT 1 · 2 · ładowanie" } else if s.bat { "BAT 1 · 2 · 28 V" } else { "BAT 1 · 2 · OFF" }, bc);
    if s.rat > 0.02 {
        c.tag(m::rat_tip(s.rat) + Vec3::new(0.0, -0.95, -0.2), "RAT", EXT);
    }
    if s.emer || (md == ElMode::Rat && s.stage >= 4) {
        c.tag(emer_gen() + Vec3::new(0.0, -0.4, -0.5), "EMER GEN", col(s.emer, true));
    }
    if s.shed {
        c.tag(crate::model::a320_hold::galley() + Vec3::new(0.0, 0.5, 0.0), "GALY SHED", AMBER);
    }
}

/// Tarcza wirującego śmigła RAT (rozmycie ruchu) – obrys koła w płaszczyźnie śmigła.
fn rat_disc(c: &Ctx, s: &State) {
    if s.rat_spin < 0.05 || s.rat < 0.98 {
        return;
    }
    let tip = m::rat_tip(1.0) + Vec3::new(-0.2, 0.0, 0.0);
    let pts: Vec<Pos2> = (0..28)
        .filter_map(|k| {
            let a = k as f32 / 28.0 * std::f32::consts::TAU;
            c.pr(tip + Vec3::new(0.0, a.cos(), a.sin()) * m::PROP_R)
        })
        .collect();
    if pts.len() == 28 {
        let a = (34.0 * s.rat_spin) as u8;
        c.p.add(Shape::convex_polygon(pts.clone(), Color32::from_rgba_unmultiplied(200, 205, 212, a), Stroke::NONE));
        c.p.add(Shape::closed_line(pts, Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(220, 224, 230, a * 2))));
    }
}
