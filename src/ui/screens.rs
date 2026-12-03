//! Ekrany kokpitu w modułach samolotu (jak w dawnej wersji): każda zakładka pokazuje w doku te ekrany,
//! które w prawdziwym kokpicie pokazują jej temat – PFD w locie, ECAM ze stroną systemu (F/CTL przy
//! sterach, WHEEL przy podwoziu, DOOR przy drzwiach, APU, CRUISE przy ciśnieniu w kabinie, FUEL przy
//! tankowaniu). Wartości pochodzą z bieżącego stanu modelu.

use eframe::egui::{self, pos2, vec2, Rect};

use super::cockpit::{col, ecam, pfd, Dock};
use super::theme;
use crate::app::App;
use crate::lesson::Anim;

/// Strona ECAM dla zakładki (moduł, numer zakładki, tytuł).
fn page_for(app: &App, module: &str, title: &str) -> Option<ecam::Page> {
    use ecam::Page as P;
    match module {
        "usterzenie" => Some(P::Fctl),
        // skrzydło: tylko zakładki, w których ruszają się klapy, sloty, spojlery i lotki (budowa skrzydła,
        // siła nośna i przekroje profilu nie mają odpowiednika na ekranach)
        "skrzydlo" if matches!(title, "Klapy i sloty" | "Spojlery" | "Lotki i przechylanie" | "Siły w zakręcie") => Some(P::Fctl),
        // podwozie: wskaźniki położenia, temperatury hamulców i sterowanie kołem – nie przy budowie i amortyzatorze
        "podwozie" if !matches!(title, "Podwozie z bliska" | "Amortyzator") => Some(P::Wheel),
        "drzwi" => Some(P::Door),
        "apu" => Some(P::Apu),
        "silnik" if app.tab().refuel => Some(P::Fuel),
        "elektryka" => Some(P::Elec),
        _ => None,
    }
}

/// Dane strony ECAM z bieżącego stanu samolotu.
fn sd(app: &App, page: ecam::Page) -> ecam::SdPage {
    let p = &app.live.plane;
    let air = p.air > 0.5;
    match page {
        ecam::Page::Fctl => {
            let sp = p.spoilers * 50.0;
            let sp_l = [sp + (-p.roll).max(0.0) * 25.0; 7];
            let sp_r = [sp + p.roll.max(0.0) * 25.0; 7];
            let k = (p.flaps * 4.0).round() as i32;
            ecam::SdPage::Fctl(ecam::Fctl {
                sp_l,
                sp_r,
                ail_l: p.roll * 25.0,
                ail_r: -p.roll * 25.0,
                elev: -p.pitch * 25.0,
                rudder: p.yaw * 30.0,
                pitch_trim: if air { 0.6 } else { 2.4 },
                slat: (p.flaps * 1.3).min(1.0),
                flap: p.flaps,
                conf: Some(["CONF 0", "CONF 1", "CONF 2", "CONF 3", "FULL"][k.clamp(0, 4) as usize]),
            })
        }
        ecam::Page::Wheel => {
            let hot = matches!(app.running.as_ref().map(|r| r.anim), Some(Anim::Touchdown));
            ecam::SdPage::Wheel(ecam::Wheel {
                brake_t: [if hot { 210.0 } else if air { 60.0 } else { 35.0 }; 12],
                tyre: [212.0; 12],
                steer: true,
                park_brk: !air && !hot,
                gear: if p.gear_up < 0.02 { ecam::GearInd::Down } else if p.gear_up > 0.98 { ecam::GearInd::Up } else { ecam::GearInd::Transit },
                accu: (3.5, 3.5),
            })
        }
        ecam::Page::Door => {
            let mut open = [false; 8];
            for (k, o) in open.iter_mut().enumerate() {
                *o = p.doors[k] > 0.04 || (k == 0 && p.door > 0.04);
            }
            ecam::SdPage::Door(ecam::Door { open, armed: [air; 8], cargo: [false; 3] })
        }
        ecam::Page::Apu => ecam::SdPage::Apu(ecam::Apu {
            n: 100.0,
            egt: 385.0,
            egt_limit: 1050.0,
            avail: true,
            flap_open: true,
            gen_on: true,
            gen_load: 38.0,
            gen_v: 115.0,
            gen_hz: 400.0,
            bleed_open: true,
            bleed_psi: 42.0,
            fuel_used: Some(96.0),
            low_oil: false,
            fault: None,
        }),
        ecam::Page::Cruise => ecam::SdPage::Cruise(ecam::Cruise { ff: (2400.0, 2400.0), fu: (9000.0, 9000.0), delta_p: if air { 8.4 } else { 0.0 }, cab_alt: if air { 6000.0 } else { 300.0 }, cab_vs: 0.0, ldg_elev: 300.0, temps: [22.0, 23.0, 22.0] }),
        ecam::Page::Fuel => {
            let (_, t) = super::refuel::stage(app.refuel_t);
            ecam::SdPage::Fuel(ecam::Fuel { l: t[0] * 1000.0, c: t[1] * 1000.0, r: t[2] * 1000.0, fu: (0.0, 0.0), block: None, pumps: true, temps: (15.0, 15.0), all_ff: 0.0 })
        }
        ecam::Page::Eng => ecam::SdPage::Eng([ecam::EngData::default(); 2]),
        ecam::Page::Elec => match super::elec_ui::elec_state(app) {
            Some((_, s)) => ecam::SdPage::Elec(ecam::Elec { gen: [s.g1, s.g1, s.g2, s.g2], gen_fault: [s.g1f, s.g1f && s.g2f, s.g2f, s.g1f && s.g2f], apu: s.apu, ext: s.ext, rat: s.rat, bat: s.bat, ac1: s.ac1, ac2: s.ac2, ac_ess: s.ac_ess, dc1: s.dc1, dc2: s.dc2, dc_ess: s.dc_ess, shed: s.shed }),
            None => ecam::SdPage::Elec(ecam::Elec { gen: [air; 4], gen_fault: [false; 4], apu: !air, ext: false, rat: false, bat: true, ac1: true, ac2: true, ac_ess: true, dc1: true, dc2: true, dc_ess: true, shed: false }),
        },
    }
}

/// N1 silników z ciągu modelu (bieg jałowy ok. 20%, stoją – 0).
fn n1_of(app: &App) -> f32 {
    let p = &app.live.plane;
    if p.air > 0.5 {
        20.0 + 75.0 * p.thrust.max(0.25)
    } else if p.thrust > 0.01 {
        20.0 + 80.0 * p.thrust
    } else {
        0.0
    }
}

pub fn draw(app: &mut App, ui: &egui::Ui) {
    if app.screen != crate::app::Screen::Lesson || app.tab().radar.is_some() || app.tab().tl.is_some() || matches!(app.tab().story, Some(crate::story::Story::Door(_))) {
        return;
    }
    let Some(m) = app.loc.module else { return };
    let module = app.topic().modules[m].id;
    let title = app.tab().title;
    let page = page_for(app, module, title);
    let p = &app.live.plane;
    let air = p.air > 0.5;
    let show_pfd = air && page.is_some() && matches!(module, "usterzenie" | "skrzydlo" | "podwozie");
    if page.is_none() && !show_pfd {
        return;
    }
    let painter = ui.painter().clone();
    let dock = Dock::new(app.scene.rect, theme::TOP_BAR_H);
    if show_pfd {
        let hdg = 84.0 + p.att_yaw.to_degrees();
        let gear_flight = module == "podwozie";
        let pf = pfd::Pfd {
            pitch: p.att_pitch.to_degrees() + 2.5,
            bank: p.bank.to_degrees(),
            ias: if gear_flight { 165.0 } else { 270.0 },
            ias_target: Some(if gear_flight { 165.0 } else { 270.0 }),
            mach: (!gear_flight).then_some(0.82),
            vls: Some(if gear_flight { 150.0 } else { 210.0 }),
            vmax: Some(if gear_flight { 250.0 } else { 340.0 }),
            alt: if gear_flight { 2000.0 } else { 35000.0 },
            alt_sel: Some(if gear_flight { 5000.0 } else { 35000.0 }),
            heading: hdg,
            track: Some(hdg),
            slip: -p.yaw * 0.6,
            fma: if gear_flight { ["SPEED", "CLB", "NAV", "", "AP1\n1FD2\nA/THR"] } else { ["SPEED", "ALT CRZ", "NAV", "", "AP1\n1FD2\nA/THR"] },
            time: app.time as f32,
            ..Default::default()
        };
        pf.draw(&painter, dock.pfd);
    }
    if let Some(pg) = page {
        let n1 = n1_of(app);
        let egt = if n1 > 0.0 { 400.0 + 3.4 * n1 } else { 20.0 };
        let mut memo = Vec::new();
        if module == "podwozie" && !air {
            memo.push(("AUTO BRK MED".to_string(), col::GREEN));
        }
        if p.spoilers > 0.3 && !air {
            memo.push(("GND SPLRS".to_string(), col::GREEN));
        }
        let ec = ecam::Ecam {
            thr_mode: if air { Some(("CLB", 92.4)) } else { None },
            n1: (n1, n1),
            egt: (egt, egt + 4.0),
            memo,
            page: Some(sd(app, pg)),
            tat: if air { -36.0 } else { 18.0 },
            sat: if air { -66.0 } else { 18.0 },
            isa: 3.0,
            flt: if air { "02:14".into() } else { "00:00".into() },
            gw: Some(310000.0),
            gwcg: Some(29.1),
            fob: Some(if module == "silnik" { super::refuel::stage(app.refuel_t).1.iter().sum::<f32>() * 1000.0 } else { 98000.0 }),
            time: app.time as f32,
            ..Default::default()
        };
        let r = if show_pfd { dock.ecam } else { dock.nd };
        let r = Rect::from_min_size(r.min, vec2(r.width(), r.width() * ec.height() / ecam::W));
        ec.draw(&painter, r);
    }
    let _ = pos2;
}

/// ECAM silników w zakładkach rozruchu i awarii (EWD z N1 i EGT, strona ENG, alarm z procedurą).
pub fn engine_ecam(app: &App, p: &egui::Painter, g: &crate::sim::Gauges, fail: bool) {
    let dock = Dock::new(app.scene.rect, theme::TOP_BAR_H);
    let e = ecam::EngData { ff: g.ff, n2: g.n2 * 0.93, n3: g.n2, oil_q: if fail && g.oil_p < 25.0 { 3.2 } else { 18.5 }, oil_t: g.oil_t, oil_p: g.oil_p, vib: [g.vib.min(10.0), g.vib * 0.6, g.vib * 0.4] };
    let idle = ecam::EngData { ff: 850.0, n2: 64.0, n3: 72.0, oil_q: 18.5, oil_t: 85.0, oil_p: 48.0, vib: [0.3, 0.2, 0.2] };
    let mut memo = Vec::new();
    if !fail {
        if g.starter {
            memo.push(("ENG 1 START".to_string(), col::GREEN));
        }
        if g.ign {
            memo.push(("IGN A".to_string(), col::GREEN));
        }
    }
    let warning = g.ecam.map(|(title, c)| ecam::Warning {
        title: title.to_string(),
        color: match c {
            2 => col::RED,
            1 => col::AMBER,
            _ => col::GREEN,
        },
        lines: g.actions.iter().map(|a| format!("-{a}")).collect(),
        master: c == 2,
    });
    let ec = ecam::Ecam {
        thr_mode: if fail { Some(("CLB", 92.4)) } else { None },
        n1: (g.n1, if fail { 84.6 } else { 0.0 }),
        egt: (g.egt, if fail { 688.0 } else { 18.0 }),
        egt_limit: if fail { 1000.0 } else { 750.0 },
        memo,
        warning,
        page: Some(ecam::SdPage::Eng([e, if fail { ecam::EngData { ff: 2400.0, n2: 88.0, n3: 95.0, oil_t: 110.0, oil_p: 60.0, ..idle } } else { ecam::EngData { ff: 0.0, n2: 0.0, n3: 0.0, oil_t: 18.0, oil_p: 0.0, vib: [0.0; 3], ..idle } }])),
        tat: if fail { -36.0 } else { 18.0 },
        sat: if fail { -66.0 } else { 18.0 },
        isa: 3.0,
        flt: if fail { "03:41".into() } else { "00:00".into() },
        gw: Some(310000.0),
        gwcg: Some(29.1),
        fob: Some(98000.0),
        time: app.time as f32,
        ..Default::default()
    };
    let r = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), dock.nd.width() * ec.height() / ecam::W));
    ec.draw(p, r);
}
