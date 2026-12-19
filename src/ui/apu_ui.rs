//! Nakładka APU A320: przepływ powietrza i spalin przez APU (wspólne cząstki), żar komory spalania, prądnica,
//! liczby ciśnienia i temperatury w stacjach, prąd i powietrze płynące do samolotu, pożar i środek gaśniczy.
//! W ramce: przyciski panelu górnego A320 (APU, AIR, FIRE, ENG MASTER) wciskane przez załogę scenariusza,
//! strona APU z ECAM (N, EGT, AVAIL, klapa, prądnica, zawór upustowy, alarmy) i wykres N i EGT.

use eframe::egui::{pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};
use glam::Vec3;

use super::lab::{f, txt, Ctx, Info, C_PITCH, C_ROLL, ORANGE, SKY, YELLOW};
use super::particles::{along, pipe, Look};
use super::theme;
use crate::ap::{Agent, ApMode, ApuSim};
use crate::model::a320::{engine_inlet, pt};
use crate::model::a320_apu as apu;
use crate::tl::Params;

const HOT: Color32 = Color32::from_rgb(239, 68, 68);
/// Kolory ekranów i przycisków Airbusa.
const E_GREEN: Color32 = Color32::from_rgb(0, 230, 90);
const E_AMBER: Color32 = Color32::from_rgb(255, 170, 0);
const E_RED: Color32 = Color32::from_rgb(255, 50, 40);
const E_BLUE: Color32 = Color32::from_rgb(60, 200, 255);
const E_WHITE: Color32 = Color32::from_rgb(235, 235, 235);
const E_CYAN: Color32 = Color32::from_rgb(0, 210, 230);

pub(crate) fn draw(c: &Ctx, pr: &Params, am: ApMode) {
    let s = &c.app.tl.apu;
    let t = c.app.time as f32;
    // przepływ przez APU: wlot → sprężarki (żółte), komora i turbina → wylot (czerwone), sprężarka obciążeniowa
    // → przewód upustowy (błękitne)
    if s.n > 2.0 && am != ApMode::Loads {
        let sp = 0.4 + 1.1 * s.n / 100.0;
        along(c.world, &[apu::flow_cold()], 30, Look::new(YELLOW, 3.0, sp, 0.09), t);
        if s.fuel_on || s.egt > 200.0 {
            along(c.world, &[apu::flow_hot()], 40, Look::new(HOT, 3.4, sp * 1.8, 0.15), t);
        }
        along(c.world, &[apu::flow_bleed(s.valve > 0.05)], 30, Look::new(SKY, 3.0, sp * 1.2, 0.09), t);
    }
    // żar w komorze spalania i prądnica pod napięciem
    let hot = if s.fuel_on { (s.egt / 900.0).min(1.0) } else { ((s.egt - 80.0) / 1200.0).max(0.0) };
    if hot > 0.02 {
        for (k, b) in apu::burners().into_iter().enumerate() {
            if let Some(q) = c.pr(b) {
                let fl = 0.85 + 0.15 * (t * 17.0 + k as f32).sin();
                c.p.circle_filled(q, 8.0, ORANGE.gamma_multiply(0.35 * hot * fl));
                c.p.circle_filled(q, 3.5, Color32::from_rgb(255, 200, 90).gamma_multiply(0.8 * hot * fl));
            }
        }
    }
    if s.gen_on() || s.starter {
        if let Some(q) = c.pr(apu::gen_center()) {
            c.p.circle_filled(q, 11.0, YELLOW.gamma_multiply(0.25 + 0.4 * s.elec_frac()));
        }
    }
    // pożar i środek gaśniczy w przedziale
    if s.fire || s.agent == Some(Agent::Disch) {
        for k in 0..14 {
            let ph = (t * 0.7 + k as f32 / 14.0).fract();
            let q = apu::bay_center() + Vec3::new((k as f32 * 1.3).sin() * 0.45, -0.2 + ph * 0.5, 0.0);
            if let Some(sq) = c.pr(q) {
                if s.fire {
                    c.p.circle_filled(sq, 5.0 + 9.0 * ph, Color32::from_rgba_unmultiplied(249, 115, 22, ((1.0 - ph) * 150.0) as u8));
                }
                if s.agent == Some(Agent::Disch) {
                    let a = (1.0 - (s.agent_t / 8.0).min(1.0)) * (1.0 - ph);
                    c.p.circle_filled(sq + vec2(12.0, -5.0), 9.0 + 16.0 * ph, Color32::from_rgba_unmultiplied(235, 240, 245, (a * 140.0) as u8));
                }
            }
        }
        c.tag(apu::bottle() + Vec3::new(0.0, 0.3, 0.0), if s.agent == Some(Agent::Disch) { "butla gaśnicza – wyładowana" } else { "butla gaśnicza" }, HOT);
    }
    match am {
        ApMode::Flow => {
            let st = s.stations();
            let pos = apu::stations();
            for (k, (name, p, tt)) in st.iter().enumerate() {
                let colr = if k == 2 || k == 3 { HOT } else if k == 4 { SKY } else { YELLOW };
                c.tag(pos[k], &format!("{name}: {} bar · {} °C", f(*p, 1), f(*tt, 0)), colr);
            }
        }
        ApMode::Loads => {
            // prąd do przedziału awioniki pod kokpitem, powietrze do pakietów klimatyzacji i rozrusznika silnika 1
            if s.gen_on() {
                let path = [apu::gen_center() + Vec3::new(0.0, 0.15, 0.0), pt(32.0, 5.45, 0.3), pt(18.0, 5.6, 0.6), pt(4.5, 2.7, 0.4)];
                pipe(c.world, &path, YELLOW, true, 9.0 * (0.4 + s.elec_frac()), t);
            }
            let packs = pt(15.2, 1.9, 0.6);
            if s.valve > 0.05 {
                let duct = [apu::bleed_end(), pt(25.0, 3.2, 0.4), pt(18.0, 2.2, 0.5), packs];
                if s.packs[0] || s.packs[1] {
                    pipe(c.world, &duct, SKY, true, 7.0, t);
                }
                if s.eng_start > 0.0 {
                    let e = engine_inlet() + Vec3::new(1.6, 0.0, 0.0);
                    let to_eng = [packs, pt(15.0, 2.3, 2.5), Vec3::new(e.x, e.y + 0.9, 3.4), e];
                    pipe(c.world, &to_eng, SKY, true, 9.0, t);
                    c.tag(e + Vec3::new(0.0, 1.6, 0.6), "rozrusznik silnika 1", SKY);
                }
            }
            c.tag(packs + Vec3::new(0.0, -0.6, 1.4), "pakiety klimatyzacji", SKY);
            c.tag(pt(4.5, 2.2, 1.0), "przedział awioniki", YELLOW);
            c.tag(apu::bay_center() + Vec3::new(0.0, 1.2, 0.0), "APU", theme::PAPER);
        }
        ApMode::Start | ApMode::Stop => {
            c.tag(apu::gen_center() + Vec3::new(-0.1, 0.45, 0.0), "rozrusznik-prądnica", YELLOW);
        }
    }
    info(c, s, am, pr);
}

/* ======================= panel górny i ECAM ======================= */

/// Przycisk panelu górnego A320: górne i dolne pole (napis, kolor, świeci), podpis pod spodem, wciskany teraz.
fn pb(p: &Painter, r: Rect, top: (&str, Color32, bool), bottom: (&str, Color32, bool), label: &str, acting: bool) {
    p.rect_filled(r, 3.0, Color32::from_rgb(28, 31, 36));
    p.rect_stroke(r, 3.0, Stroke::new(1.0_f32, Color32::from_rgb(70, 76, 86)), StrokeKind::Inside);
    let h = r.height() / 2.0;
    for (k, (s, col, on)) in [top, bottom].into_iter().enumerate() {
        if s.is_empty() {
            continue;
        }
        let at = pos2(r.center().x, r.top() + h * (k as f32 + 0.5));
        let c = if on { col } else { col.gamma_multiply(0.16) };
        p.text(at, Align2::CENTER_CENTER, s, FontId::new(10.0, theme::bold()), c);
    }
    if acting {
        p.rect_stroke(r.expand(3.0), 5.0, Stroke::new(2.0_f32, YELLOW), StrokeKind::Outside);
    }
    txt(p, pos2(r.center().x, r.bottom() + 4.0), Align2::CENTER_TOP, label, 9.5, theme::PAPER_3);
}

fn overhead(p: &Painter, r: Rect, s: &ApuSim) {
    let w = (r.width() - 6.0 * 8.0) / 7.0;
    let at = |k: usize| Rect::from_min_size(pos2(r.left() + k as f32 * (w + 8.0), r.top()), vec2(w, 34.0));
    pb(p, at(0), ("FAULT", E_AMBER, s.master_fault), ("ON", E_BLUE, s.master), "MASTER SW", s.acting("MASTER SW"));
    pb(p, at(1), ("", E_GREEN, false), (if s.avail { "AVAIL" } else { "ON" }, if s.avail { E_GREEN } else { E_BLUE }, s.avail || s.start_req), "START", s.acting("START"));
    pb(p, at(2), ("FAULT", E_AMBER, false), ("ON", E_BLUE, s.bleed_sw), "APU BLEED", s.acting("APU BLEED"));
    pb(p, at(3), ("FAULT", E_AMBER, false), ("OFF", E_WHITE, !s.packs[0]), "PACK 1", s.acting("PACK 1"));
    pb(p, at(4), ("FAULT", E_AMBER, false), ("OFF", E_WHITE, !s.packs[1]), "PACK 2", s.acting("PACK 2"));
    let eng = s.eng_start > 0.0;
    pb(p, at(5), ("ON", E_WHITE, eng), ("OFF", E_WHITE, !eng), "ENG 1", s.acting("ENG MASTER 1"));
    let fire_lit = s.fire;
    let agent = match s.agent {
        Some(Agent::Disch) => ("DISCH", E_AMBER, true),
        Some(Agent::Armed) => ("SQUIB", E_WHITE, true),
        None => ("SQUIB", E_WHITE, false),
    };
    pb(p, at(6), ("FIRE", E_RED, fire_lit), agent, if s.fire_pb { "FIRE (wyciśn.)" } else { "APU FIRE" }, s.acting("APU FIRE"));
}

/// Wskazówka okrągła ECAM: wartość, zakres, czerwona granica.
fn dial(p: &Painter, c: Pos2, r: f32, v: f32, max: f32, red: f32, label: &str, unit: &str, warn: bool) {
    use std::f32::consts::PI;
    let a0 = PI * 0.75;
    let span = PI * 1.25;
    let ang = |x: f32| a0 + span * (x / max).clamp(0.0, 1.05);
    let pt_at = |a: f32, rr: f32| c + vec2(a.cos(), a.sin()) * rr;
    let arc = |from: f32, to: f32, col: Color32, w: f32| {
        let n = 24;
        let pts: Vec<Pos2> = (0..=n).map(|k| pt_at(from + (to - from) * k as f32 / n as f32, r)).collect();
        p.add(Shape::line(pts, Stroke::new(w, col)));
    };
    arc(a0, ang(red), E_WHITE, 2.0);
    arc(ang(red), ang(max), E_RED, 3.0);
    let col = if warn { E_RED } else { E_GREEN };
    p.line_segment([c, pt_at(ang(v), r - 2.0)], Stroke::new(2.5_f32, col));
    p.text(c + vec2(r * 0.55, r * 0.55), Align2::CENTER_CENTER, f(v, 0), FontId::new(13.0, theme::bold()), col);
    p.text(c + vec2(-r - 10.0, -r * 0.2), Align2::RIGHT_CENTER, label, FontId::new(12.0, theme::bold()), E_WHITE);
    p.text(c + vec2(-r - 10.0, r * 0.25), Align2::RIGHT_CENTER, unit, FontId::new(10.0, theme::bold()), E_CYAN);
}

/// Strona APU dolnego ekranu ECAM (SD) A320.
fn ecam_apu(p: &Painter, r: Rect, s: &ApuSim) {
    p.rect_filled(r, 6.0, Color32::from_rgb(8, 10, 12));
    let mono = |at: Pos2, a: Align2, t: &str, col: Color32, size: f32| {
        p.text(at, a, t, FontId::new(size, theme::bold()), col);
    };
    mono(r.left_top() + vec2(10.0, 8.0), Align2::LEFT_TOP, "APU", E_WHITE, 13.0);
    if s.avail {
        mono(pos2(r.center().x, r.top() + 10.0), Align2::CENTER_TOP, "AVAIL", E_GREEN, 13.0);
    }
    // prądnica: obciążenie, napięcie, częstotliwość
    let g = pos2(r.left() + 14.0, r.top() + 34.0);
    let gc = if s.gen_on() { E_GREEN } else { E_WHITE };
    p.rect_stroke(Rect::from_min_size(g, vec2(88.0, 64.0)), 2.0, Stroke::new(1.5_f32, gc), StrokeKind::Inside);
    mono(g + vec2(44.0, 4.0), Align2::CENTER_TOP, "APU GEN", if s.avail && !s.gen_on() { E_AMBER } else { E_WHITE }, 10.5);
    let gl = if s.gen_on() { [(format!("{}", (s.elec_frac() * 100.0).round()), "%"), ("115".into(), "V"), ("400".into(), "HZ")] } else { [("XX".into(), "%"), ("XX".into(), "V"), ("XX".into(), "HZ")] };
    for (k, (v, u)) in gl.iter().enumerate() {
        let y = g.y + 20.0 + k as f32 * 14.0;
        mono(pos2(g.x + 52.0, y), Align2::RIGHT_TOP, v, if s.gen_on() { E_GREEN } else { E_AMBER }, 11.0);
        mono(pos2(g.x + 56.0, y), Align2::LEFT_TOP, u, E_CYAN, 10.0);
    }
    // powietrze: zawór upustowy i ciśnienie
    let b = pos2(r.right() - 104.0, r.top() + 34.0);
    let open = s.valve > 0.5;
    mono(b + vec2(44.0, 0.0), Align2::CENTER_TOP, "APU BLEED", E_WHITE, 10.5);
    let psi = if s.valve > 0.05 { 35.0 + 10.0 * s.n / 100.0 } else { 0.0 };
    mono(b + vec2(40.0, 16.0), Align2::RIGHT_TOP, &if s.avail { f(psi, 0) } else { "XX".into() }, if s.avail { E_GREEN } else { E_AMBER }, 11.0);
    mono(b + vec2(44.0, 16.0), Align2::LEFT_TOP, "PSI", E_CYAN, 10.0);
    let vc = b + vec2(44.0, 54.0);
    p.circle_stroke(vc, 11.0, Stroke::new(1.5_f32, E_GREEN));
    let d = if open { vec2(0.0, 11.0) } else { vec2(11.0, 0.0) };
    p.line_segment([vc - d, vc + d], Stroke::new(2.0_f32, E_GREEN));
    if open {
        p.line_segment([vc - vec2(0.0, 11.0), vc - vec2(0.0, 17.0)], Stroke::new(2.0_f32, E_GREEN));
    }
    // N i EGT
    let warn_n = s.n > 102.0;
    let warn_e = s.egt > s.egt_limit();
    dial(p, pos2(r.left() + 90.0, r.top() + 140.0), 30.0, s.n, 110.0, 107.0, "N", "%", warn_n);
    dial(p, pos2(r.right() - 60.0, r.top() + 140.0), 30.0, s.egt, 1100.0, s.egt_limit(), "EGT", "°C", warn_e);
    // klapa, olej, paliwo, usterki
    let y = r.top() + 188.0;
    if s.flap > 0.98 {
        mono(pos2(r.left() + 14.0, y), Align2::LEFT_TOP, "FLAP OPEN", E_GREEN, 11.0);
    }
    if s.oil_p < 20.0 && s.n > 50.0 {
        mono(pos2(r.center().x, y), Align2::CENTER_TOP, "LOW OIL LEVEL", E_AMBER, 11.0);
    }
    mono(pos2(r.right() - 14.0, y), Align2::RIGHT_TOP, &format!("FUEL USED {}", (s.fuel_used).round()), E_GREEN, 11.0);
    // alarmy na górnym ekranie (E/WD) – w ramce pod stroną
    let warn: Option<(&str, Color32, Vec<&str>)> = if fire_warn(s) {
        let mut l = Vec::new();
        if !s.fire_pb {
            l.push("- APU FIRE P/B.........PUSH");
        }
        if s.agent != Some(Agent::Disch) {
            l.push("- AGENT AFTER 10 S....DISCH");
        }
        if s.master {
            l.push("- MASTER SW.............OFF");
        }
        Some(("APU FIRE", E_RED, l))
    } else if shut_warn(s) {
        Some(("APU AUTO SHUT DOWN", E_AMBER, if s.master { vec!["- MASTER SW.............OFF"] } else { Vec::new() }))
    } else {
        None
    };
    if let Some((title, col, lines)) = warn {
        let y0 = r.top() + 208.0;
        mono(pos2(r.left() + 14.0, y0), Align2::LEFT_TOP, title, col, 12.0);
        for (k, l) in lines.iter().enumerate() {
            mono(pos2(r.left() + 14.0, y0 + 16.0 + k as f32 * 14.0), Align2::LEFT_TOP, l, E_CYAN, 10.5);
        }
    }
}

/// Alarm pożaru na ekranie (pożar albo świeżo wyładowana butla) i alarm samoczynnego wyłączenia.
fn fire_warn(s: &ApuSim) -> bool {
    s.fire || s.agent == Some(Agent::Disch) && s.agent_t < 6.0
}
fn shut_warn(s: &ApuSim) -> bool {
    s.auto_shut.is_some() && s.master_fault
}

fn info(c: &Ctx, s: &ApuSim, am: ApMode, pr: &Params) {
    let title = match am {
        ApMode::Start => "Rozruch APU",
        ApMode::Flow => "Przepływ przez APU",
        ApMode::Loads => "Prąd i powietrze dla samolotu",
        ApMode::Stop => "Wyłączanie i zabezpieczenia",
    };
    let mut i = Info::new(&c.p);
    let ph = s.phase();
    let colr = if s.fire || s.auto_shut.is_some() { C_ROLL } else if s.avail { C_PITCH } else { YELLOW };
    i.head(ph, colr);
    if !s.crew.is_empty() {
        i.line(s.crew, theme::PAPER);
    }
    i.line(format!("N {}% · EGT {} °C (granica {}) · olej {} psi · paliwo {} kg/h", f(s.n, 0), f(s.egt, 0), f(s.egt_limit(), 0), f(s.oil_p, 0), f(s.ff, 0)), theme::PAPER_2);
    if am == ApMode::Loads {
        i.line(format!("prąd {} kVA z {} kVA · pobór powietrza {}%", f(pr.ap_load, 0), f(crate::ap::GEN_KVA, 0), f(s.bleed_demand() * 100.0, 0)), theme::PAPER_2);
    }
    if am != ApMode::Flow {
        let sc = s.clone();
        i.draw(52.0, move |p, r| overhead(p, Rect::from_min_size(r.min, vec2(r.width(), 34.0)), &sc));
    }
    let sc = s.clone();
    let has_warn = fire_warn(s) || shut_warn(s);
    i.draw(if has_warn { 268.0 } else { 210.0 }, move |p, r| ecam_apu(p, r, &sc));
    let (hn, he) = (s.hist_n.clone(), s.hist_egt.clone());
    i.draw(70.0, move |p, r| {
        p.rect_filled(r, 6.0, Color32::from_white_alpha(8));
        let plot = |v: &[f32], max: f32, colr: Color32| {
            let pts: Vec<Pos2> = v.iter().enumerate().map(|(k, x)| pos2(r.right() - (v.len() - 1 - k) as f32 / 120.0 * r.width(), r.bottom() - 4.0 - (x / max).min(1.1) * (r.height() - 14.0))).collect();
            if pts.len() > 1 {
                p.add(Shape::line(pts, Stroke::new(2.0_f32, colr)));
            }
        };
        plot(&hn, 110.0, C_PITCH);
        plot(&he, 1000.0, ORANGE);
        txt(p, r.left_top() + vec2(6.0, 2.0), Align2::LEFT_TOP, "obroty N (zielone) i EGT (pomarańczowe) – ostatnia minuta", 10.0, theme::PAPER_3);
    });
    i.note("Czas symulacji płynie 3× szybciej. Przyciski panelu górnego przestawia załoga – wciskany jest obwiedziony.");
    i.show(c.app, title);
}
