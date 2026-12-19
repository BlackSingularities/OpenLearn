//! Nakładka „pod podłogą” A320: woda i ścieki (przepływy w rurach etapami, mgiełka z masztów, poziomy zbiorników),
//! załadunek (podpisy sprzętu, liczba kontenerów, środek ciężkości) i pożar ładowni (żar i dym w kontenerze,
//! czujniki, wyrzut halonu, komunikat ECAM, stężenie gazu i zapas czasu).

use eframe::egui::{vec2, Align2, Color32, Rect, Stroke};
use glam::Vec3;

use super::air_ui::{bar, mono, Chart};
use super::lab::{f, stage_list, txt, Ctx, Info, ORANGE, YELLOW};
use super::particles::{along, pipe, Look};
use super::theme;
use crate::fu::{self, FusMode};
use crate::model::a320::pt;
use crate::model::a320_hold as h;
use crate::story::{stage_at, start};

const BLUE: Color32 = Color32::from_rgb(96, 165, 250);
const GREY: Color32 = Color32::from_rgb(156, 163, 175);
const BROWN: Color32 = Color32::from_rgb(180, 130, 80);
const AIRC: Color32 = Color32::from_rgb(196, 181, 253);
const RED: Color32 = Color32::from_rgb(239, 68, 68);
const GREEN: Color32 = Color32::from_rgb(34, 197, 94);
const PALE: Color32 = Color32::from_rgb(226, 232, 240);
const E_RED: Color32 = Color32::from_rgb(255, 50, 40);
const E_CYAN: Color32 = Color32::from_rgb(0, 210, 230);
const E_AMBER: Color32 = Color32::from_rgb(255, 170, 0);

pub(crate) fn draw(c: &Ctx, m: FusMode) {
    let s = fu::stages(m);
    let t = fu::clock(m, c.app.tl.t);
    let i = stage_at(s, t).clamp(0, s.len() as i32 - 1) as usize;
    match m {
        FusMode::Water => water(c, t, i),
        FusMode::Cargo => cargo(c, t, i),
        _ => fire(c, t, i),
    }
}

fn head(i: &mut Info, m: FusMode, stage: usize) {
    let st = &fu::stages(m)[stage];
    i.head(format!("{}. {}", stage + 1, st.title), Color32::from_rgb(st.color[0], st.color[1], st.color[2]));
    i.line(st.text, theme::PAPER);
}

/* ======================= woda i ścieki ======================= */

fn water(c: &Ctx, t: f32, stage: usize) {
    let time = c.app.time as f32;
    let w = fu::water(t);
    let lines: Vec<(usize, Vec<Vec3>, Color32)> = vec![
        (0, h::fill_line(), BLUE),
        (1, h::air_line(), AIRC),
        (2, h::supply_fwd(), BLUE),
        (2, h::supply_aft(), BLUE),
        (3, h::supply_galley_a(), BLUE),
        (3, h::grey_lav(), GREY),
        (4, h::grey_fwd(), GREY),
        (4, h::grey_aft(), GREY),
        (5, h::waste_lav(), BROWN),
        (5, h::waste_fwd(), BROWN),
        (6, h::vent_line(), PALE),
        (7, h::waste_drain(), BROWN),
        (7, h::rinse_line(), BLUE),
        (8, h::drain_line(), BLUE),
    ];
    for (k, path, cl) in &lines {
        // bieżący etap wyraźnie; woda w rurach płynie dalej przez cały lot (etapy 2–6)
        let on = *k == stage || (stage >= 2 && stage <= 6 && (2..=4).contains(k));
        if !on {
            continue;
        }
        // spłukanie: ścieki płyną tylko przy otwartym zaworze
        if *k == 5 && w.flush.0 != 2 && stage == 5 {
            continue;
        }
        pipe(c.world, path, *cl, *k == stage, if *k == 5 { 16.0 } else { 6.0 }, time);
    }
    // mgiełka z masztów w locie
    if !w.ground && (stage == 4 || stage == 3) {
        for k in 0..2 {
            let m = h::mast(k);
            let puff: Vec<Vec<Vec3>> = (0..3).map(|j| vec![m, m + Vec3::new(1.6 + j as f32 * 0.4, -0.5 - j as f32 * 0.15, (j as f32 - 1.0) * 0.2)]).collect();
            along(c.world, &puff, 10, Look::new(PALE.gamma_multiply(0.6), 2.5, 2.4, 0.25), time);
        }
    }
    let v = Vec3::new;
    match stage {
        0 => {
            c.tag(h::water_panel() + v(0.0, -0.3, 0.0), "panel obsługi wody", BLUE);
            c.tag(h::water_tank() + v(0.3, -0.05, -0.75), &format!("zbiornik wody · {} l", f(w.water * fu::WATER_L, 0)), BLUE);
        }
        1 => {
            c.tag(h::water_tank() + v(0.3, -0.05, -0.75), &format!("zbiornik wody · {} bara", f(w.air_bar, 1)), BLUE);
            c.tag(h::compressor() + v(0.25, -0.25, 0.0), if w.compressor { "sprężarka – pracuje" } else { "sprężarka" }, AIRC);
            c.tag(h::air_line()[0] + v(0.1, 0.25, 0.0), "powietrze z upustu silników", AIRC);
        }
        2 => {
            c.tag(pt(17.0, 3.62, -1.42), "woda pitna", BLUE);
            c.tag(pt(19.5, 3.62, -1.32), "szara woda", GREY);
            c.tag(pt(22.0, 3.62, -1.22), "ścieki", BROWN);
        }
        3 => {
            c.tag(h::lav() + v(0.0, 0.55, 0.0), "toaleta · umywalka z podgrzewaczem", BLUE);
            c.tag(pt(28.72, 3.65, -1.0), "żółty zawór odcinający", YELLOW);
            c.tag(pt(30.45, 4.4, -0.55), "kuchnia tylna", BLUE);
        }
        4 => {
            c.tag(h::mast(1) + v(0.25, -0.25, 0.0), if w.mast_hot { "maszt odpływowy · podgrzewany" } else { "maszt odpływowy" }, GREY);
        }
        5 => {
            let msg = match w.flush.0 {
                1 => "płukanie misy · 0,2 l",
                2 => "zawór otwarty – ssanie",
                _ => "toaleta",
            };
            c.tag(h::lav() + v(0.0, 0.5, 0.0), msg, BROWN);
            c.tag(h::waste_tank() + v(0.0, 0.5, 0.0), &format!("zbiornik ścieków · {} l", f(w.waste * fu::WASTE_L, 0)), BROWN);
        }
        6 => {
            c.tag(h::vac_gen() + v(0.0, 0.3, 0.0), if w.vac_gen { "generator podciśnienia – pracuje" } else { "generator podciśnienia – stoi" }, if w.vac_gen { GREEN } else { GREY });
            c.tag(h::vent_line()[3] + v(0.2, -0.25, 0.0), "wylot powietrza za burtę", PALE);
        }
        7 => {
            c.tag(h::waste_panel() + v(0.0, -0.3, 0.0), "panel obsługi toalet", BROWN);
            c.tag(h::waste_tank() + v(0.0, 0.5, 0.0), &format!("zbiornik ścieków · {} l", f(w.waste * fu::WASTE_L, 0)), BROWN);
        }
        _ => {
            c.tag(h::water_panel() + v(0.0, -0.3, 0.0), "spust wody", BLUE);
        }
    }

    let mut i = Info::new(&c.p);
    head(&mut i, FusMode::Water, stage);
    if w.ground {
        i.head(format!("na ziemi · za burtą {} °C", f(w.oat, 0)), theme::PAPER);
    } else {
        i.head(format!("lot {} ft · za burtą {} °C · ΔP {} psi", f(w.alt, 0), f(w.oat, 0), f(w.dp, 1)), theme::PAPER);
    }
    i.line(
        format!(
            "powietrze w zbiorniku wody: {} · podciśnienie w toaletach: {}",
            if w.air_bar < 0.2 { "brak" } else if w.compressor { "ze sprężarki" } else { "z upustu silników" },
            if w.vac_gen { "generator" } else { "różnica ciśnień" }
        ),
        theme::PAPER_2,
    );
    i.line(format!("spłukań w tym locie: {}", w.flushes), theme::PAPER_2);
    bar(&mut i, w.water, BLUE, format!("woda pitna: {} z {} l", f(w.water * fu::WATER_L, 0), f(fu::WATER_L, 0)));
    bar(&mut i, w.waste, BROWN, format!("ścieki: {} z {} l", f(w.waste * fu::WASTE_L, 0), f(fu::WASTE_L, 0)));
    let total = crate::story::total(fu::stages(FusMode::Water));
    let n = 90;
    let alt: Vec<(f32, f32)> = (0..=n).map(|k| { let s = total * k as f32 / n as f32; (s, fu::water(s).alt) }).collect();
    let ch = Chart { xr: (0.0, total), yr: (0.0, 40000.0), series: vec![(alt, GREY)], hlines: vec![(fu::VAC_GEN_FT, GREEN, "poniżej – generator podciśnienia")], marker: t.min(total), label: "wysokość lotu, ft", xlabel: "postój · lot · postój" };
    i.draw(96.0, move |p, r| ch.paint(p, r));
    stage_list(&mut i, fu::stages(FusMode::Water), t, stage);
    i.note("Woda pitna – niebieska, szara woda z umywalek – szara, ścieki – brązowe. Lot jest skrócony do kilkudziesięciu sekund.");
    i.show(c.app, "Woda i toalety");
}

/* ======================= załadunek ======================= */

fn cargo(c: &Ctx, t: f32, stage: usize) {
    let (door, l) = fu::cargo(t);
    let sl = h::slots();
    let placed = |r: std::ops::Range<usize>| r.filter(|&k| l.cans[k].is_some_and(|d| d.length() < 1e-3)).count();
    let (nf, na) = (placed(0..3), placed(3..7));
    let v = Vec3::new;
    use crate::model::a320_skin::CARGO as C;
    let can_c = |k: usize| l.cans[k].map(|d| pt(sl[k] + 0.765, crate::model::a320_cabin::HOLD_FLOOR + 1.3, 0.0) + d);
    match stage {
        0 => {
            c.tag(pt(C[0].0, C[0].1 + 0.9, -2.0), &format!("drzwi ładowni · otwarte w {}%", f(door * 100.0, 0)), PALE);
            c.tag(pt(C[0].0, h::DECK_LOW + 1.0, h::deck_z(0)), "podnośnik", YELLOW);
            c.tag(pt(C[0].0, h::DOLLY_Y + 1.4, h::dolly_z(0)), "wózek z kontenerem", YELLOW);
        }
        1 => {
            if let Some((k, _)) = l.moving[0] {
                if let Some(p) = can_c(k) {
                    c.tag(p + v(0.0, 0.2, 0.0), "kontener LD3-45 · ok. 1,1 m wysokości", PALE);
                }
            }
            c.tag(pt(C[0].0 + 1.3, (l.deck[0] + 0.45) / 2.0, h::deck_z(0)), "nożyce podnoszą pomost", YELLOW);
        }
        2 | 3 => {
            let d = if stage == 2 { 0 } else { 1 };
            if let Some((k, ph)) = l.moving[d] {
                if let Some(p) = can_c(k) {
                    let msg = match ph {
                        0 => "czeka na wózku",
                        1 => "zjeżdża na pomost",
                        2 => "pomost w górę",
                        3 => "przez drzwi",
                        _ => "po rolkach na miejsce",
                    };
                    c.tag(p + v(0.0, 0.15, 0.0), msg, PALE);
                }
            }
            c.tag(pt(if d == 0 { 7.4 } else { 20.3 }, crate::model::a320_cabin::HOLD_FLOOR + 0.08, -0.9), "rolki w podłodze", theme::PAPER_2);
            if stage == 3 && l.bulk {
                c.tag(pt(27.0, 2.9, 0.0), "bagaż luzem – układany ręcznie", ORANGE);
            }
        }
        _ => {
            c.tag(pt(10.0, 1.0, -2.2), &format!("przód: {nf} kontenery"), PALE);
            c.tag(pt(23.0, 1.0, -2.2), &format!("tył: {na} kontenery i bagaż luzem"), PALE);
        }
    }

    let mut i = Info::new(&c.p);
    head(&mut i, FusMode::Cargo, stage);
    i.head(format!("ładownia przednia: {nf} z 3 · tylna: {na} z 4{}", if l.bulk { " · bagaż luzem" } else { "" }), theme::PAPER);
    i.line(format!("drzwi ładowni otwarte w {}% · pomosty: {} m i {} m nad ziemią", f(door * 100.0, 0), f(l.deck[0] - 0.2, 1), f(l.deck[1] - 0.2, 1)), theme::PAPER_2);
    // środek ciężkości (poglądowo): pusty samolot ok. 28% MAC, kontener z przodu przesuwa go do przodu, z tyłu – do tyłu
    let cg = 28.0 - 1.1 * nf as f32 + 0.9 * na as f32 + if l.bulk { 0.6 } else { 0.0 };
    i.draw(46.0, move |p, r| {
        let bar = Rect::from_min_size(r.min + vec2(0.0, 18.0), vec2(r.width(), 12.0));
        let map = |x: f32| bar.left() + (x - 10.0) / 35.0 * bar.width();
        p.rect_filled(bar, 4.0, Color32::from_white_alpha(16));
        p.rect_filled(Rect::from_x_y_ranges(map(18.0)..=map(38.0), bar.y_range()), 4.0, GREEN.gamma_multiply(0.35));
        p.circle_filled(eframe::egui::pos2(map(cg), bar.center().y), 6.0, YELLOW);
        txt(p, r.min, Align2::LEFT_TOP, &format!("środek ciężkości ok. {} % MAC (zielone – dozwolone)", f(cg, 1)), 11.0, theme::PAPER_2);
        txt(p, bar.left_bottom() + vec2(0.0, 2.0), Align2::LEFT_TOP, "przód", 10.0, theme::PAPER_3);
        txt(p, bar.right_bottom() + vec2(0.0, 2.0), Align2::RIGHT_TOP, "tył", 10.0, theme::PAPER_3);
    });
    stage_list(&mut i, fu::stages(FusMode::Cargo), t, stage);
    i.note("Prawdziwy załadunek trwa kilkanaście–kilkadziesiąt minut. Tylna ładownia jest tu przyspieszona. Położenie środka ciężkości jest poglądowe.");
    i.show(c.app, "Załadunek ładowni");
}

/* ======================= pożar ładowni ======================= */

fn fire(c: &Ctx, t: f32, stage: usize) {
    let time = c.app.time as f32;
    let fr = fu::fire(t);
    let s = fu::stages(FusMode::Fire);
    let st = |k: usize| start(s, k);
    // kontener przy drzwiach przedniej ładowni (drugie miejsce)
    let can = pt(h::slots()[1] + 0.765, crate::model::a320_cabin::HOLD_FLOOR + 0.55, -0.6);
    if fr.glow > 0.02 {
        if let Some(q) = c.pr(can) {
            let pulse = 0.75 + 0.25 * (time * 5.0).sin() * (time * 1.7).cos();
            for (r, a) in [(34.0f32, 0.18f32), (20.0, 0.35), (10.0, 0.7)] {
                c.p.circle_filled(q, r * fr.glow.max(0.3), Color32::from_rgba_unmultiplied(255, 120, 30, (a * fr.glow * pulse * 255.0) as u8));
            }
        }
    }
    if fr.smoke > 0.03 {
        let top = crate::model::a320_cabin::HOLD_FLOOR + 1.16;
        let puffs: Vec<Vec<Vec3>> = (0..6)
            .map(|k| {
                let dx = (k as f32 - 2.5) * 0.35;
                vec![can + Vec3::new(dx * 0.3, 0.2, 0.2), pt(9.4 + dx, top, -0.3 + 0.15 * k as f32), pt(9.4 + dx * 2.5, top + 0.08, -0.2)]
            })
            .collect();
        along(c.world, &puffs, (40.0 * fr.smoke) as usize + 4, Look::new(Color32::from_rgba_unmultiplied(120, 120, 128, (200.0 * fr.smoke) as u8), 5.0, 0.4, 0.5), time);
    }
    // czujniki: czerwone kółka, gdy wyczuły dym
    if stage <= 2 {
        for k in 0..2 {
            for j in 0..2 {
                let hit = (fr.det as usize) > j;
                if let Some(q) = c.pr(h::detector(k, j)) {
                    let col = if hit { RED } else { GREEN.gamma_multiply(0.6) };
                    c.p.circle_stroke(q, 7.0 + if hit { 3.0 * (time * 6.0).sin().abs() } else { 0.0 }, Stroke::new(2.0_f32, col));
                }
            }
        }
    }
    // wyrzut: gaz w rurze i obłok z dyszy
    let dis = st(3) + 1.5;
    if t > dis - 0.2 && t < dis + 3.5 {
        pipe(c.world, &h::discharge(false), PALE, true, 14.0, time);
        let n = h::nozzle(0);
        let cloud: Vec<Vec<Vec3>> = (0..8).map(|k| { let a = k as f32 / 8.0 * std::f32::consts::TAU; vec![n, n + Vec3::new(a.cos() * 1.3, -0.9, a.sin() * 0.7)] }).collect();
        along(c.world, &cloud, 30, Look::new(Color32::from_rgba_unmultiplied(230, 236, 245, 200), 4.0, 1.6, 0.4), time);
    }
    let v = Vec3::new;
    match stage {
        0 => c.tag(can + v(0.0, 0.75, 0.0), "tlący się bagaż w kontenerze", ORANGE),
        1 => c.tag(h::detector(0, 1) + v(0.0, 0.25, 0.0), &format!("czujniki dymu · wyczuły {} z 2", fr.det), if fr.det >= 2 { RED } else { ORANGE }),
        2 => c.tag(pt(9.0, 5.6, 0.0), "SMOKE FWD CARGO SMOKE", RED),
        3 => {
            c.tag(h::bottle() + v(0.0, 0.3, 0.0), &format!("butla z halonem · {}%", f(fr.bottle * 100.0, 0)), PALE);
            c.tag(h::nozzle(0) + v(0.0, 0.2, 0.0), "dysza w stropie ładowni", PALE);
        }
        4 => c.tag(pt(9.4, 2.8, -0.2), &format!("halon w ładowni · {}%", f(fr.agent, 1)), PALE),
        5 => {}
        _ => c.tag(can + v(0.0, 0.75, 0.0), "żar jeszcze się tli – drzwi zamknięte do przyjazdu straży", ORANGE),
    }

    let mut i = Info::new(&c.p);
    head(&mut i, FusMode::Fire, stage);
    if fr.ground {
        i.head("na ziemi · przy samolocie straż pożarna".to_string(), GREEN);
    } else {
        i.head(format!("lot {} ft · do lądowania ok. {} min", f(fr.alt, 0), f(fr.to_land, 0)), theme::PAPER);
    }
    i.line(format!("gazu w ładowni starczy jeszcze na ok. {} min · wentylatory kabiny: {}", f(fr.reserve, 0), if fr.cab_fans { "pracują" } else { "wyłączone" }), theme::PAPER_2);
    if fr.alarm && !fr.ground {
        let blink = t < st(3) && (c.app.time * 2.0).fract() < 0.5;
        let done = t > dis;
        i.draw(92.0, move |p, r| {
            p.rect_filled(r, 6.0, Color32::from_rgb(8, 10, 12));
            if blink {
                p.rect_stroke(r.shrink(1.0), 6.0, Stroke::new(2.0_f32, E_RED), eframe::egui::StrokeKind::Inside);
            }
            mono(p, r.left_top() + vec2(10.0, 8.0), Align2::LEFT_TOP, "SMOKE FWD CARGO SMOKE", E_RED, 12.0);
            let rows: [(&str, Color32); 4] = [
                ("- FWD ISOL VALVE.........OFF", E_CYAN),
                ("- CAB FANS...............OFF", E_CYAN),
                (if done { "  AGENT DISCH" } else { "- AGENT................DISCH" }, if done { E_AMBER } else { E_CYAN }),
                ("LAND ASAP", E_RED),
            ];
            for (k, (l, col)) in rows.iter().enumerate() {
                mono(p, r.left_top() + vec2(10.0, 26.0 + k as f32 * 15.0), Align2::LEFT_TOP, l, *col, 10.5);
            }
        });
    }
    bar(&mut i, fr.bottle, PALE, format!("gaz w butli: {}% (jedna butla na obie ładownie)", f(fr.bottle * 100.0, 0)));
    let total = crate::story::total(s);
    let n = 90;
    let ag: Vec<(f32, f32)> = (0..=n).map(|k| { let x = total * k as f32 / n as f32; (x, fu::fire(x).agent) }).collect();
    let ch = Chart { xr: (0.0, total), yr: (0.0, 7.0), series: vec![(ag, PALE)], hlines: vec![(3.0, ORANGE, "co najmniej 3% – pożar stłumiony")], marker: t.min(total), label: "halon w ładowni, %", xlabel: "od wykrycia do lądowania (skrócone)" };
    i.draw(100.0, move |p, r| ch.paint(p, r));
    stage_list(&mut i, s, t, stage);
    i.note("Czas jest skrócony: od wykrycia dymu do lądowania mija naprawdę ok. 25 minut.");
    i.show(c.app, "Pożar ładowni");
}
