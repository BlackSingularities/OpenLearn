//! Nakładka APU: przepływ powietrza i spalin przez APU (wspólne cząstki), żar komory spalania, prądnica,
//! liczby ciśnienia i temperatury w stacjach, prąd i powietrze płynące do samolotu, pożar i środek gaśniczy,
//! przyciski panelu górnego (wciskany podświetlony), ECAM ze stroną APU i alarmami, ramka z wykresem N i EGT.

use eframe::egui::{self, pos2, vec2, Align2, Color32, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use super::cockpit::{col, ecam, Dock};
use super::engine_ui::{bold, txt};
use super::particles::{along, pipe, Look};
use super::theme;
use super::tl_ui::{f, Ctx, Info, C_PITCH, C_ROLL, ORANGE, SKY, YELLOW};
use crate::ap::{Agent, ApMode, ApuSim};
use crate::model::apu::{self, AY};
use crate::tl::{Params, TlMode};

const HOT: Color32 = Color32::from_rgb(239, 68, 68);

pub(crate) fn draw(c: &Ctx, pr: &Params, mode: TlMode) {
    let Some(am) = mode.ap() else { return };
    let s = &c.app.tl.apu;
    let t = c.app.time as f32;
    let proj = |q: Vec3| c.pr(q);
    // przepływ przez APU: wlot → sprężarki (żółte), komora i turbina → wylot (czerwone), sprężarka
    // obciążeniowa → przewód upustowy (błękitne)
    if s.n > 2.0 && am != ApMode::Loads {
        let sp = 0.6 + 1.6 * s.n / 100.0;
        let cold = vec![apu::flap_mid(), Vec3::new(33.82, -0.05, 0.32), Vec3::new(33.86, AY - 0.3, 0.14), Vec3::new(34.0, AY - 0.2, 0.14), Vec3::new(34.15, AY - 0.28, 0.14), Vec3::new(34.28, AY - 0.3, 0.14)];
        along(&c.p, &proj, &[cold], 26, Look::new(YELLOW, 3.0, sp, 0.12), t);
        if s.fuel_on || s.egt > 200.0 {
            let hot = vec![Vec3::new(34.28, AY - 0.3, 0.14), Vec3::new(34.5, AY - 0.26, 0.14), Vec3::new(34.75, AY - 0.18, 0.12), Vec3::new(35.3, AY + 0.0, 0.1), Vec3::new(35.8, AY + 0.08, 0.06), Vec3::new(36.3, 0.53, 0.0)];
            along(&c.p, &proj, &[hot], 40, Look::new(HOT, 3.4, sp * 1.8, 0.2), t);
        }
        let mut bleed = vec![Vec3::new(33.86, AY - 0.3, 0.14), Vec3::new(33.7, AY - 0.2, 0.12), Vec3::new(33.62, AY + 0.36, 0.08), Vec3::new(33.58, AY + 0.55, 0.04), Vec3::new(33.3, AY + 0.62, 0.02)];
        if s.valve > 0.05 {
            bleed.extend([Vec3::new(33.0, AY + 0.62, 0.02), Vec3::new(32.0, AY + 0.7, 0.02), Vec3::new(30.6, AY + 0.82, 0.02)]);
        }
        along(&c.p, &proj, &[bleed], 30, Look::new(SKY, 3.0, sp * 1.2, 0.12), t);
    }
    // żar w komorze spalania i prądnica pod napięciem
    let hot = if s.fuel_on { (s.egt / 900.0).min(1.0) } else { ((s.egt - 80.0) / 1200.0).max(0.0) };
    if hot > 0.02 {
        for k in 0..6 {
            let a = k as f32 / 6.0 * std::f32::consts::PI - 0.2;
            if let Some(q) = c.pr(Vec3::new(34.4, AY + a.cos() * 0.3, a.sin().abs() * 0.3)) {
                let fl = 0.85 + 0.15 * (t * 17.0 + k as f32).sin();
                c.p.circle_filled(q, 9.0, ORANGE.gamma_multiply(0.35 * hot * fl));
                c.p.circle_filled(q, 4.0, Color32::from_rgb(255, 200, 90).gamma_multiply(0.8 * hot * fl));
            }
        }
    }
    if s.gen_on() || s.starter {
        if let Some(q) = c.pr(Vec3::new(33.1, AY, 0.18)) {
            c.p.circle_filled(q, 12.0, YELLOW.gamma_multiply(0.25 + 0.4 * s.elec_frac()));
        }
    }
    // pożar i środek gaśniczy w przedziale
    if s.fire || s.agent == Some(Agent::Disch) {
        for k in 0..14 {
            let ph = (t * 0.7 + k as f32 / 14.0).fract();
            let q = Vec3::new(33.6 + (k as f32 * 1.3).sin() * 0.5, AY + ph * 0.7, 0.25);
            if let Some(sq) = c.pr(q) {
                if s.fire {
                    c.p.circle_filled(sq, 6.0 + 10.0 * ph, Color32::from_rgba_unmultiplied(249, 115, 22, ((1.0 - ph) * 150.0) as u8));
                }
                if s.agent == Some(Agent::Disch) {
                    let a = (1.0 - (s.agent_t / 8.0).min(1.0)) * (1.0 - ph);
                    c.p.circle_filled(sq + vec2(14.0, -6.0), 10.0 + 18.0 * ph, Color32::from_rgba_unmultiplied(235, 240, 245, (a * 140.0) as u8));
                }
            }
        }
    }
    match am {
        ApMode::Flow => {
            let st = s.stations();
            let pos = [apu::flap_mid() + Vec3::new(0.0, -0.25, 0.1), Vec3::new(34.2, AY + 0.55, 0.2), Vec3::new(34.6, AY + 0.6, 0.2), Vec3::new(35.8, AY + 0.4, 0.0), Vec3::new(33.0, AY + 0.85, 0.0)];
            for (k, (name, p, tt)) in st.iter().enumerate() {
                let colr = if k == 2 || k == 3 { HOT } else if k == 4 { SKY } else { YELLOW };
                c.tag(pos[k], &format!("{name}: {} bar · {} °C", f(*p, 1), f(*tt, 0)), colr);
            }
        }
        ApMode::Loads => {
            // prąd do szaf rozdzielczych pod kokpitem, powietrze do klimatyzacji i do rozrusznika silnika 1
            if s.gen_on() {
                let path = [Vec3::new(33.1, AY + 0.2, 0.1), Vec3::new(30.0, 1.4, 0.5), Vec3::new(0.0, 2.0, 1.0), Vec3::new(-25.0, -1.6, 0.8)];
                pipe(&c.p, &proj, &path, YELLOW, true, 9.0 * (0.4 + s.elec_frac()), t);
            }
            if s.valve > 0.05 {
                let duct = [Vec3::new(30.6, AY + 0.82, 0.02), Vec3::new(20.0, 1.6, 0.3), Vec3::new(4.0, -0.8, 0.5), Vec3::new(-2.0, -2.2, 0.6)];
                if s.packs[0] || s.packs[1] {
                    pipe(&c.p, &proj, &duct, SKY, true, 7.0, t);
                    c.tag(Vec3::new(-2.0, -2.6, 1.6), "pakiety klimatyzacji", SKY);
                }
                if s.eng_start > 0.0 {
                    let to_eng = [Vec3::new(-2.0, -2.2, 0.6), Vec3::new(-2.5, -1.4, 4.0), Vec3::new(-4.0, -1.6, 9.0), Vec3::new(-5.0, -2.6, 10.6)];
                    pipe(&c.p, &proj, &to_eng, SKY, true, 9.0, t);
                    c.tag(Vec3::new(-5.0, -0.8, 11.2), "rozrusznik silnika 1", SKY);
                }
            }
            c.tag(Vec3::new(-25.0, -1.0, 1.4), "szafy rozdzielcze", YELLOW);
            c.tag(Vec3::new(33.2, AY + 1.2, 0.4), "APU", theme::PAPER);
        }
        _ => {}
    }
    overhead(c, s, am);
    apu_ecam(c, s);
    info(c, s, am, pr);
}

/// Przyciski panelu górnego (APU, BLEED, PACK, rozruch silnika, gaszenie); wciskany jest podświetlony.
fn overhead(c: &Ctx, s: &ApuSim, am: ApMode) {
    let dock = Dock::new(c.app.scene.rect, theme::TOP_BAR_H);
    let r = Rect::from_min_size(dock.pfd.min, vec2(dock.pfd.width(), 150.0));
    let p = &c.p;
    p.rect_filled(r, 6.0, Color32::from_rgb(58, 66, 76));
    bold(p, r.left_top() + vec2(10.0, 6.0), Align2::LEFT_TOP, "APU · AIR COND · ENG", 10.5, Color32::WHITE);
    let btn = |k: usize, name: &str, lo: Option<(&str, Color32)>, hi: Option<(&str, Color32)>, act: bool| {
        let cols = 4;
        let w = (r.width() - 20.0) / cols as f32;
        let x = r.left() + 10.0 + w * (k % cols) as f32;
        let y = r.top() + 26.0 + 60.0 * (k / cols) as f32;
        txt(p, pos2(x + w / 2.0, y), Align2::CENTER_TOP, name, 9.0, Color32::WHITE);
        let b = Rect::from_min_size(pos2(x + 8.0, y + 13.0), vec2(w - 16.0, 36.0));
        p.rect_filled(b, 3.0, Color32::from_rgb(28, 31, 36));
        if let Some((t, col)) = hi {
            bold(p, pos2(b.center().x, b.top() + 9.0), Align2::CENTER_CENTER, t, 10.0, col);
        }
        if let Some((t, col)) = lo {
            bold(p, pos2(b.center().x, b.bottom() - 9.0), Align2::CENTER_CENTER, t, 10.0, col);
        }
        if act {
            p.rect_stroke(b.expand(3.0), 4.0, Stroke::new(2.5_f32, YELLOW), egui::StrokeKind::Outside);
        }
    };
    let blue = Color32::from_rgb(80, 180, 255);
    let amber = Color32::from_rgb(255, 176, 0);
    let green = Color32::from_rgb(70, 230, 110);
    btn(0, "MASTER SW", s.master.then_some(("ON", blue)), s.master_fault.then_some(("FAULT", amber)), s.acting("MASTER SW"));
    btn(1, "START", s.start_req.then_some(("ON", blue)), s.avail.then_some(("AVAIL", green)), s.acting("START"));
    btn(2, "APU BLEED", s.bleed_sw.then_some(("ON", blue)), None, s.acting("APU BLEED"));
    btn(3, "APU FIRE", s.fire_pb.then_some(("PUSHED", Color32::WHITE)), s.fire.then_some(("FIRE", HOT)), s.acting("APU FIRE"));
    btn(4, "PACK 1", s.packs[0].then_some(("ON", blue)), None, s.acting("PACK 1"));
    btn(5, "PACK 2", s.packs[1].then_some(("ON", blue)), None, s.acting("PACK 2"));
    btn(6, "ENG 1 START", (s.eng_start > 0.0).then_some(("ON", blue)), None, s.acting("ENG 1 START"));
    btn(
        7,
        "AGENT",
        (s.agent == Some(Agent::Disch)).then_some(("DISCH", amber)),
        (s.agent == Some(Agent::Armed)).then_some(("SQUIB", Color32::WHITE)),
        false,
    );
    let _ = am;
}

/// ECAM: silniki stoją, strona APU, alarmy pożaru i samoczynnego wyłączenia.
fn apu_ecam(c: &Ctx, s: &ApuSim) {
    let dock = Dock::new(c.app.scene.rect, theme::TOP_BAR_H);
    let warning = if s.fire || s.agent == Some(Agent::Disch) && s.agent_t < 6.0 {
        let mut lines = Vec::new();
        if !s.fire_pb {
            lines.push("APU FIRE P/B..........PUSH".to_string());
        }
        if s.agent != Some(Agent::Disch) {
            lines.push("AGENT AFTER 10 S.....DISCH".to_string());
        }
        if s.master {
            lines.push("MASTER SW..............OFF".to_string());
        }
        Some(ecam::Warning { title: "APU FIRE".into(), color: col::RED, lines, master: s.fire })
    } else if s.auto_shut.is_some() && s.master_fault {
        Some(ecam::Warning { title: "APU AUTO SHUT DOWN".into(), color: col::AMBER, lines: if s.master { vec!["MASTER SW..............OFF".into()] } else { Vec::new() }, master: false })
    } else {
        None
    };
    let ec = ecam::Ecam {
        thr_mode: None,
        n1: (if s.eng_start > 0.0 { 8.0 } else { 0.0 }, 0.0),
        egt: (if s.eng_start > 0.0 { 120.0 } else { 18.0 }, 18.0),
        warning,
        page: Some(ecam::SdPage::Apu(ecam::Apu {
            n: s.n,
            egt: s.egt,
            egt_limit: s.egt_limit(),
            avail: s.avail,
            flap_open: s.flap > 0.98,
            gen_on: s.gen_on(),
            gen_load: s.elec_frac() * 100.0,
            gen_v: if s.gen_on() { 115.0 } else { 0.0 },
            gen_hz: if s.gen_on() { 400.0 } else { 0.0 },
            bleed_open: s.valve > 0.5,
            bleed_psi: if s.valve > 0.05 { 35.0 + 10.0 * s.n / 100.0 } else { 0.0 },
            fuel_used: Some(s.fuel_used),
            low_oil: s.oil_p < 20.0 && s.n > 50.0,
            fault: s.auto_shut,
        })),
        tat: 15.0,
        sat: 15.0,
        isa: 0.0,
        flt: "--:--".into(),
        gw: Some(255000.0),
        gwcg: Some(29.0),
        fob: Some(40000.0),
        time: c.app.time as f32,
        ..Default::default()
    };
    let r = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), dock.nd.width() * ec.height() / ecam::W));
    ec.draw(&c.p, r);
}

fn info(c: &Ctx, s: &ApuSim, am: ApMode, pr: &Params) {
    let title = match am {
        ApMode::Start => "Rozruch APU",
        ApMode::Flow => "Przepływ przez APU",
        ApMode::Loads => "Prąd i powietrze dla samolotu",
        ApMode::Stop => "Wyłączanie i zabezpieczenia",
    };
    let mut i = Info::new(&c.p, 390.0);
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
    let (hn, he) = (s.hist_n.clone(), s.hist_egt.clone());
    i.draw(80.0, move |p, r| {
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
    i.note("Czas symulacji płynie 3× szybciej. Przyciski panelu górnego przestawia załoga – wciskany jest podświetlony.");
    i.show(c.app, title);
}
