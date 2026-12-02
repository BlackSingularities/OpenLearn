//! Nakładka cyklu „Od lądowania do lądowania”: dymek z opisem przy miejscu, w którym coś się dzieje, nazwa etapu
//! i zegar, tablica dokowania na terminalu, biel chmur przy przejściach i ekrany kokpitu (PFD, dopóki samolot jedzie
//! albo leci, ND w czasie kołowania i ECAM ze stroną pasującą do zdarzenia).

use eframe::egui::{self, pos2, vec2, Color32, FontId, Rect, Stroke};
use glam::Vec3;

use super::cockpit::{col, ecam, nd, pfd, Dock};
use super::theme;
use crate::app::App;
use crate::cy::{self, Page, St};
use crate::model::a350::GROUND;

/// Zegar lokalny: przylot na stanowisko o 9:40.
fn clock(min: f32) -> String {
    let m = (9.0 * 60.0 + 40.0 + min).round() as i32;
    format!("{}:{:02}", (m / 60).rem_euclid(24), m.rem_euclid(60))
}

pub fn draw(app: &App, ui: &egui::Ui) {
    let Some(st) = app.cy else { return };
    let (seg, t, k) = cy::at(app.cy_t);
    let p = ui.painter().with_clip_rect(app.scene.rect);
    docking(app, &p, &st);
    let fog = cy::cloud(seg, t);
    if fog > 0.0 {
        p.rect_filled(app.scene.rect, 0.0, Color32::from_rgba_unmultiplied(232, 238, 244, (fog * 255.0) as u8));
    }
    let taken = screens(app, &p, &st, seg);
    bubble(app, &p, &st, seg, t, k, &taken);
    title(app, &p, &st, seg, t);
}

/// Napis na tablicy dokowania: typ samolotu, odległość do zatrzymania, STOP.
fn docking(app: &App, p: &egui::Painter, st: &St) {
    if !st.airport() || st.h > 0.0 {
        return;
    }
    let d = (st.u - cy::GATE.0).hypot(st.v - cy::GATE.1);
    if d > 150.0 {
        return;
    }
    let m = cy::airport_mat(st);
    let c = Vec3::new(-cy::GATE.0, GROUND + 11.0, cy::TERM_V + 0.4);
    // napis tylko od strony płyty
    if (app.scene.cam.eye() - m.transform_point3(c)).dot(m.transform_vector3(Vec3::Z)) < 0.0 {
        return;
    }
    let at = |y: f32| app.project(m.transform_point3(c + Vec3::Y * y));
    let (Some(o), Some(top)) = (at(0.0), at(1.0)) else { return };
    let h = (o - top).length();
    if h < 4.0 || !app.scene.rect.expand(200.0).contains(o) {
        return;
    }
    // kilka stałych wielkości pisma (każda nowa zajmuje miejsce w teksturze czcionek), tablica ma co najwyżej 90 px
    let h = [5.0f32, 7.0, 9.0, 12.0, 16.0, 21.0, 28.0, 37.0, 50.0, 66.0, 90.0].into_iter().take_while(|q| *q <= h * 1.1).last().unwrap_or(5.0);
    let (a, b, c) = if d < 0.4 {
        ("STOP".to_string(), "OK", col::RED)
    } else if d < 60.0 {
        (format!("{} m", d.ceil()), "↓", col::AMBER)
    } else {
        ("A350".to_string(), "-1000", col::AMBER)
    };
    p.text(o - vec2(0.0, h * 0.4), egui::Align2::CENTER_CENTER, a, FontId::new(h * 0.95, theme::bold()), c);
    p.text(o + vec2(0.0, h * 0.5), egui::Align2::CENTER_CENTER, b, FontId::new(h * 0.6, theme::bold()), col::AMBER);
}

/// Ekrany kokpitu w prawym górnym rogu; zwraca zajęte prostokąty.
fn screens(app: &App, p: &egui::Painter, st: &St, seg: usize) -> Vec<Rect> {
    let dock = Dock::new(app.scene.rect, theme::TOP_BAR_H);
    let time = app.time as f32;
    let hdg = (270.0 - st.psi.to_degrees()).rem_euclid(360.0);
    let moving = st.flight || st.ias > 0.3 || matches!(seg, 0 | 10 | 11 | 13 | 14);
    let mut used = Vec::new();
    if moving {
        let vs = st.vs;
        let pf = pfd::Pfd {
            pitch: st.pitch,
            ias: st.ias,
            alt: st.alt,
            vs,
            heading: hdg,
            track: Some(hdg),
            qnh: (st.alt < 10000.0).then_some(1013.0),
            mach: st.high.then_some(if st.alt > 25000.0 { 0.85 } else { 0.5 }),
            ra: (st.alt < 2500.0 && st.flight).then_some(st.alt),
            fma: if st.flight { ["SPEED", if vs > 300.0 { "CLB" } else if vs < -300.0 { "DES" } else { "ALT CRZ" }, "NAV", "", "AP1\n1FD2\nA/THR"] } else { ["", "", "", "", "1FD2"] },
            time,
            ..Default::default()
        };
        pf.draw(p, dock.pfd);
        used.push(dock.pfd);
    }
    if seg == 10 {
        let n = nd::Nd { ac: crate::radar::Ac { x: 0.0, y: 0.0, hdg: 0.0, alt: 0.0 }, base_hdg: hdg, range: 10.0, gs: st.ias, tas: st.ias, wind: (260.0, 8.0), target: "RW27R", ..Default::default() };
        let r = dock.pfd.translate(vec2(0.0, dock.pfd.height() + 8.0));
        n.draw(p, r, None);
        used.push(r);
    }
    let on = st.n1 > 5.0;
    let egt = if on { 380.0 + st.n1 * 5.0 } else { 30.0 };
    let cargo = st.cargo.is_some_and(|t| cy::cargo_door(t) > 0.05);
    let page = match st.page {
        Page::Door => ecam::SdPage::Door(ecam::Door { open: st.doors.map(|d| d > 0.05), armed: [st.armed; 8], cargo: [cargo, cargo, false] }),
        Page::Fuel => {
            // automat napełnia najpierw zbiorniki w skrzydłach, resztę – środkowy
            let w = (st.fob / 2.0).min(30000.0);
            ecam::SdPage::Fuel(ecam::Fuel { l: w, c: st.fob - 2.0 * w, r: w, fu: (0.0, 0.0), block: None, pumps: false, temps: (15.0, 15.0), all_ff: 0.0 })
        }
        Page::Cruise => {
            let ff = st.n1 * 33.0;
            ecam::SdPage::Cruise(ecam::Cruise { ff: (ff, ff), fu: (9000.0, 9000.0), delta_p: 8.4 * (st.alt / 37000.0).min(1.0), cab_alt: (st.alt * 0.17).min(6000.0), cab_vs: 0.0, ldg_elev: 300.0, temps: [22.0, 23.0, 22.0] })
        }
        Page::Apu => {
            let on = |v: f32| if st.apu { v } else { 0.0 };
            ecam::SdPage::Apu(ecam::Apu {
                n: on(100.0),
                egt: on(390.0) + 30.0,
                egt_limit: 760.0,
                avail: st.apu,
                flap_open: st.apu,
                gen_on: st.apu,
                gen_load: on(40.0),
                gen_v: on(115.0),
                gen_hz: on(400.0),
                bleed_open: st.apu,
                bleed_psi: on(38.0),
                fuel_used: None,
                low_oil: false,
                fault: None,
            })
        }
        Page::Eng => {
            let k = |a: f32, b: f32| if on { a } else { b };
            let e = ecam::EngData { ff: k(300.0 + st.n1 * 80.0, 0.0), n2: k(60.0 + st.n1 * 0.38, 0.0), n3: k(68.0 + st.n1 * 0.3, 0.0), oil_q: 21.0, oil_t: k(90.0, 20.0), oil_p: k(60.0, 0.0), vib: [0.3, 0.4, 0.3] };
            ecam::SdPage::Eng([e, e])
        }
        Page::Wheel => ecam::SdPage::Wheel(ecam::Wheel {
            brake_t: std::array::from_fn(|i| 120.0 + (i % 3) as f32 * 15.0 + if seg == 14 { 90.0 } else { 0.0 }),
            tyre: [212.0; 12],
            steer: !st.flight,
            park_brk: st.h == 0.0 && st.ias < 0.5,
            gear: if st.gear_up > 0.98 { ecam::GearInd::Up } else if st.gear_up > 0.02 { ecam::GearInd::Transit } else { ecam::GearInd::Down },
            accu: (3.0, 3.0),
        }),
    };
    let mut memo = Vec::new();
    if st.apu {
        memo.push(("APU AVAIL".to_string(), col::GREEN));
    }
    if st.spoiler > 0.3 && seg >= 13 {
        memo.push(("GND SPLRS".to_string(), col::GREEN));
    }
    let hi = st.high && st.alt > 20000.0;
    let fl = (st.clock - 107.0).max(0.0) as i32;
    let ec = ecam::Ecam {
        thr_mode: if seg == 11 && st.n1 > 60.0 { Some(("FLX", 91.0)) } else if st.high { Some(("CLB", 92.0)) } else { None },
        n1: (st.n1, st.n1),
        rev: (st.rev, st.rev),
        egt: (egt, if on { egt + 4.0 } else { egt }),
        memo,
        page: Some(page),
        tat: if hi { -36.0 } else { 14.0 },
        sat: if hi { -56.0 } else { 14.0 },
        isa: 0.0,
        flt: if st.high { format!("{:02}:{:02}", fl / 60, fl % 60) } else { "--:--".into() },
        gw: Some(205000.0 + st.fob + st.pax * 100.0),
        gwcg: Some(29.4),
        fob: Some(st.fob),
        time,
        ..Default::default()
    };
    let r = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), dock.nd.width() * ec.height() / ecam::W));
    ec.draw(p, r);
    used.push(r);
    used
}

/// Jasny dymek nad miejscem zdarzenia, z ogonkiem; zawsze w widocznej części sceny i z dala od ekranów.
fn bubble(app: &App, p: &egui::Painter, st: &St, seg: usize, t: f32, k: usize, taken: &[Rect]) {
    let (t0, an, text) = &cy::segs()[seg].events[k];
    let a = ((t - t0) / 0.35).clamp(0.0, 1.0);
    let r = app.scene.rect;
    let ink = Color32::from_rgb(22, 32, 43);
    let g = p.layout(text.clone(), FontId::proportional(14.5), ink, 320.0);
    let size = g.size() + vec2(28.0, 22.0);
    let at = app.project(cy::anchor_pos(*an, st));
    let s = at.unwrap_or(pos2(r.center().x, r.bottom() - 200.0));
    let area = Rect::from_min_max(pos2(r.left() + 14.0, r.top() + theme::TOP_BAR_H + 12.0), pos2(r.right() - 14.0, r.bottom() - 100.0));
    let fit = |b: Rect| {
        let x = b.left().min(area.right() - b.width()).max(area.left());
        let y = b.top().min(area.bottom() - b.height()).max(area.top());
        Rect::from_min_size(pos2(x, y), b.size())
    };
    let mut b = fit(Rect::from_min_size(pos2(s.x - size.x / 2.0, s.y - size.y - 26.0), size));
    for q in taken {
        if b.expand(8.0).intersects(*q) {
            // mniejsze z dwóch przesunięć: w lewo albo pod ekrany
            let (dx, dy) = (q.left() - 14.0 - b.right(), q.bottom() + 14.0 - b.top());
            b = fit(b.translate(if dy < -dx && b.bottom() + dy < area.bottom() { vec2(0.0, dy) } else { vec2(dx, 0.0) }));
        }
    }
    let fill = Color32::from_rgb(250, 251, 252).gamma_multiply(0.97 * a);
    for (e, sh) in [(6.0, 16.0), (3.0, 26.0)] {
        p.rect_filled(b.expand(e).translate(vec2(0.0, 4.0)), 16.0, Color32::from_black_alpha((sh * a) as u8));
    }
    // ogonek wskazuje miejsce zdarzenia
    if at.is_some() && !b.expand(4.0).contains(s) && area.contains(s) && !taken.iter().any(|q| q.contains(s)) {
        let y = if s.y > b.center().y { b.bottom() - 1.0 } else { b.top() + 1.0 };
        let base = pos2(s.x.clamp(b.left() + 24.0, b.right() - 24.0), y);
        let d = s - base;
        let tip = base + d * (24.0 / d.length().max(24.0));
        p.add(egui::Shape::convex_polygon(vec![base - vec2(10.0, 0.0), base + vec2(10.0, 0.0), tip], fill, Stroke::NONE));
        if d.length() > 24.0 {
            p.line_segment([tip, s], Stroke::new(2.0_f32, fill));
            p.circle_filled(s, 4.0, fill);
        }
    }
    p.rect_filled(b, 12.0, fill);
    p.galley_with_override_text_color(b.min + vec2(14.0, 11.0), g, ink.gamma_multiply(a));
}

/// Nazwa etapu, zegar i pasek całego cyklu w lewym dolnym rogu.
fn title(app: &App, p: &egui::Painter, st: &St, seg: usize, t: f32) {
    let r = app.scene.rect;
    let g = p.layout_no_wrap(format!("{}. {}", seg + 1, cy::TITLES[seg]), FontId::new(16.0, theme::bold()), theme::PAPER);
    let h = p.layout_no_wrap(clock(st.clock), FontId::new(16.0, theme::bold()), theme::BRASS);
    let w = (g.size().x + h.size().x + 46.0).max(340.0);
    let b = Rect::from_min_size(pos2(r.left() + 16.0, r.bottom() - 90.0), vec2(w, 50.0));
    p.rect_filled(b, 12.0, theme::GLASS_FILL);
    p.galley(b.min + vec2(14.0, 8.0), g, theme::PAPER);
    p.galley(pos2(b.right() - 14.0 - h.size().x, b.top() + 8.0), h, theme::BRASS);
    let sw = (w - 28.0) / cy::N_SEG as f32;
    for i in 0..cy::N_SEG {
        let s = Rect::from_min_size(pos2(b.left() + 14.0 + i as f32 * sw, b.bottom() - 12.0), vec2(sw - 3.0, 4.0));
        p.rect_filled(s, 2.0, Color32::from_white_alpha(34));
        let f = if i < seg { 1.0 } else if i == seg { t / cy::segs()[i].dur } else { 0.0 };
        if f > 0.0 {
            p.rect_filled(Rect::from_min_size(s.min, vec2(s.width() * f, 4.0)), 2.0, theme::BRASS);
        }
    }
}
