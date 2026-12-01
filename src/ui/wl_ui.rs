//! Nakładka laboratorium skrzydła: strugi powietrza (wiatr, opływ za spojlerami, wiry brzegowe), siły na
//! samolocie, ekrany kokpitu i ramka z obliczeniami.

use eframe::egui::{self, pos2, vec2, Color32, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use super::cockpit::{col, ecam, nd, pfd, Dock};
use super::theme;
use super::tl_ui::{f, Ctx, Info, C_PITCH, C_ROLL, C_YAW, CG, ORANGE, PURPLE, SKY, YELLOW};
use crate::model::a350;
use crate::tl::Params;
use crate::wl;

const GREEN: Color32 = C_PITCH;
const PINK: Color32 = Color32::from_rgb(252, 165, 165);
const PALE: Color32 = Color32::from_rgb(155, 215, 255);
const GOLD: Color32 = Color32::from_rgb(253, 230, 138);

/* ======================= strugi ======================= */

/// Punkt na łamanej w odległości `d` od początku (długości odcinków w `cum`).
fn at(path: &[Vec3], cum: &[f32], d: f32) -> Vec3 {
    let i = cum.partition_point(|&c| c < d).clamp(1, path.len() - 1);
    let (a, b) = (cum[i - 1], cum[i]);
    path[i - 1].lerp(path[i], ((d - a) / (b - a).max(1e-4)).clamp(0.0, 1.0))
}

/// Cząstki płynące po torach: `count` smug o długości `trail` (m), prędkość `speed` (m/s).
pub(crate) fn streaks(c: &Ctx, paths: &[Vec<Vec3>], count: usize, color: Color32, speed: f32, trail: f32, width: f32, follow: bool) {
    if paths.is_empty() {
        return;
    }
    let t = c.app.time as f32;
    let cums: Vec<Vec<f32>> = paths
        .iter()
        .map(|p| {
            let mut acc = 0.0;
            let mut v = vec![0.0];
            for w in p.windows(2) {
                acc += (w[1] - w[0]).length();
                v.push(acc);
            }
            v
        })
        .collect();
    for i in 0..count {
        let k = i % paths.len();
        let (path, cum) = (&paths[k], &cums[k]);
        let len = *cum.last().unwrap_or(&0.0);
        if path.len() < 2 || len < 0.01 {
            continue;
        }
        let h = (i as f32 * 0.618_034 + k as f32 * 0.137).fract();
        let ph = (t * speed / len + h).fract();
        let d = ph * len;
        let fade = (ph * 8.0).min(1.0) * ((1.0 - ph) * 8.0).min(1.0);
        let pts: Vec<Pos2> = (0..5)
            .filter_map(|j| {
                let q = at(path, cum, (d - trail * (1.0 - j as f32 / 4.0)).max(0.0));
                if follow { c.pr(q) } else { c.pw(q) }
            })
            .collect();
        if pts.len() > 1 {
            c.p.add(Shape::line(pts, Stroke::new(width, color.gamma_multiply(fade))));
        }
    }
}

/// Wiatr wokół samolotu: smugi płynące do tyłu, lekko odchylane w dół za skrzydłem.
fn ambient(c: &Ctx, cl: f32, count: usize) {
    let mut seed = 3u64;
    let mut rnd = || {
        seed = seed * 16807 % 2147483647;
        seed as f32 / 2147483647.0
    };
    let paths: Vec<Vec<Vec3>> = (0..60)
        .map(|_| {
            let y = -14.0 + rnd() * 26.0;
            let z = -40.0 + rnd() * 80.0;
            (0..12).map(|i| {
                let x = -70.0 + i as f32 * 14.0;
                let down = if x > 0.0 && z.abs() < 33.0 { -(x / 70.0) * cl * 2.5 } else { 0.0 };
                Vec3::new(x, y + down, z)
            }).collect()
        })
        .collect();
    streaks(c, &paths, count, Color32::from_rgba_unmultiplied(200, 225, 245, 150), 40.0, 6.0, 1.4, false);
}

/// Punkt powierzchni skrzydła odsunięty od niej o `off` (m; w górę dla strony górnej, w dół dla dolnej).
fn wing(r: f32, s: f32, upper: bool, off: f32) -> Vec3 {
    a350::wing_pt(r, s, upper) + Vec3::Y * if upper { off } else { -off }
}

/* ======================= wzór na siłę nośną ======================= */

pub(crate) fn lift(c: &Ctx, pr: &Params) {
    let s = wl::lift_state(pr);
    ambient(c, s.cl, 160);
    let sc = 9.0;
    let lh = (s.ratio * sc).min(22.0);
    let ok = (s.ratio - 1.0).abs() < 0.03;
    c.arrow(Vec3::new(0.0, 3.4, 0.0), Vec3::Y * lh, GREEN, 5.0);
    c.arrow(Vec3::new(0.0, -5.2, 0.0), Vec3::Y * -sc, C_ROLL, 5.0);
    c.tag(Vec3::new(0.0, 4.8 + lh, 0.0), &format!("L = {} kN", f(s.l / 1000.0, 0)), GREEN);
    c.tag(Vec3::new(0.0, -6.6 - sc, 0.0), &format!("Q = {} kN", f(s.w / 1000.0, 0)), C_ROLL);
    // kokpit: PFD z prędkością przyrządową i wysokością, ECAM ze stroną CRUISE (ciśnienie w kabinie)
    let dock = Dock::new(c.app.scene.rect, theme::TOP_BAR_H);
    let ias = s.v * 1.944 * (s.rho / 1.225).sqrt();
    let mut pf = super::tl_ui::pfd_of(c.app, ias, s.h * 3.281, (s.ratio - 1.0).clamp(-1.0, 1.0) * 6000.0, 0.0);
    pf.mach = Some(s.v / 295.0);
    pf.alt_sel = Some((s.h * 3.281 / 1000.0).round() * 1000.0);
    pf.draw(&c.p, dock.pfd);
    let sat = wl::isa_t(s.h);
    let cab = s.h.min(1830.0);
    let ff = 2690.0 * (s.m / 230000.0) * (s.v / 250.0).powf(1.2);
    let ec = ecam::Ecam {
        thr_mode: Some(("CLB", 98.0)),
        n1: (82.9, 82.9),
        egt: (747.0, 743.0),
        page: Some(ecam::SdPage::Cruise(ecam::Cruise { ff: (ff, ff), fu: (10840.0, 10840.0), delta_p: (wl::isa_p(cab) - wl::isa_p(s.h)) / 6895.0, cab_alt: cab * 3.281, cab_vs: 0.0, ldg_elev: 300.0, temps: [21.0, 22.0, 22.0] })),
        tat: sat + s.v * s.v / 2010.0,
        sat,
        isa: 0.0,
        flt: "03:16".into(),
        gw: Some(s.m),
        gwcg: Some(30.6),
        fob: Some((s.m - 175000.0).max(4000.0)),
        time: c.app.time as f32,
        ..Default::default()
    };
    let r = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), dock.nd.width() * ec.height() / ecam::W));
    ec.draw(&c.p, r);
    let mut i = Info::new(&c.p, 390.0);
    i.text("L = ½ · ρ · v² · S · CL", 17.0, theme::PAPER, true);
    i.line(format!("ρ = {} kg/m³ (wys. {} m) · v = {} km/h · S = {} m² · CL = {}", f(s.rho, 3), f(s.h, 0), f(s.v * 3.6, 0), f(wl::S, 1), f(s.cl, 2)), theme::PAPER_2);
    let (st, cl) = if ok {
        ("lot poziomy: L ≈ Q", GREEN)
    } else if s.ratio > 1.0 {
        ("L > Q – samolot się wznosi", YELLOW)
    } else {
        ("L < Q – samolot opada", C_ROLL)
    };
    i.head(st, cl);
    i.line(format!("masa {} t · do lotu poziomego potrzeba v = {} km/h · q = ½ρv² = {} kPa", f(s.m / 1000.0, 0), f(s.v_req * 3.6, 0), f(s.q / 1000.0, 1)), theme::PAPER_2);
    i.show(c.app, "Wzór na siłę nośną");
}

/* ======================= siły w zakręcie ======================= */

pub(crate) fn turn(c: &Ctx, pr: &Params) {
    let t = wl::turn(pr);
    ambient(c, 0.5 * t.n, 180);
    let sc = 9.0;
    let lv = t.n * sc;
    let cg = c.world.transform_point3(CG);
    let ldir = c.world.transform_vector3(Vec3::Y).normalize();
    let side = Vec3::new(0.0, 0.0, ldir.z.signum());
    let base = 4.4;
    // siła nośna prostopadła do skrzydeł i ciężar pozorny w kabinie (w stronę podłogi)
    c.arrow(Vec3::new(0.0, 3.4, 0.0), Vec3::Y * lv, GREEN, 5.0);
    c.tag(Vec3::new(0.0, 4.8 + lv, 0.0), &format!("siła nośna L = {} Q", f(t.n, 2)), GREEN);
    c.arrow(Vec3::new(-14.0, -5.0, 0.0), Vec3::Y * (-t.n * sc * 0.55), PURPLE, 3.5);
    c.tag(Vec3::new(-14.0, -6.4 - t.n * sc * 0.55, 0.0), &format!("ciężar pozorny w kabinie: {} g", f(t.n, 2)), PURPLE);
    let full = lv + base;
    // rozkład na składową pionową i dośrodkową (w świecie)
    if let (Some(a), Some(b)) = (c.pw(cg), c.pw(cg + Vec3::Y * full * t.phi.cos())) {
        c.arrow2(a, b, C_YAW, 3.0);
    }
    c.tag_w(cg + Vec3::Y * (full * t.phi.cos() + 1.2) + side * -3.0, "pionowa: L·cos φ = Q", C_YAW);
    if t.phi > 0.01 {
        if let (Some(a), Some(b)) = (c.pw(cg), c.pw(cg + side * full * t.phi.sin())) {
            c.arrow2(a, b, YELLOW, 3.0);
        }
        c.tag_w(cg + side * (full * t.phi.sin() + 2.0) - Vec3::Y * 1.4, "dośrodkowa: L·sin φ", YELLOW);
        let arc: Vec<Pos2> = (0..24).filter_map(|k| {
            let a = t.phi * k as f32 / 23.0;
            c.pw(cg + (Vec3::Y * a.cos() + side * a.sin()) * 7.0)
        }).collect();
        if arc.len() > 1 {
            c.p.add(Shape::line(arc, Stroke::new(2.5_f32, ORANGE)));
        }
        let h = t.phi / 2.0;
        c.tag_w(cg + (Vec3::Y * h.cos() + side * h.sin()) * 8.8, &format!("φ = {}°", f(pr.bank, 0)), ORANGE);
    }
    c.dashed(cg, cg + Vec3::Y * (full + 2.0), Color32::from_white_alpha(90), false);
    if let (Some(a), Some(b)) = (c.pw(cg + Vec3::Y * -5.0), c.pw(cg + Vec3::Y * (-5.0 - sc))) {
        c.arrow2(a, b, C_ROLL, 5.0);
    }
    c.tag_w(cg + Vec3::new(0.0, -15.5, 2.5), "ciężar Q", C_ROLL);
    // kokpit: PFD (przechylenie, prędkość przeciągnięcia w zakręcie) i ND (kurs obraca się z prędkością zakrętu)
    let dock = Dock::new(c.app.scene.rect, theme::TOP_BAR_H);
    let hdg = c.app.tl.hdg;
    let kt = t.v * 1.944;
    let vst = t.vs_t * 1.944;
    let pf = pfd::Pfd {
        pitch: 2.5,
        bank: pr.bank,
        ias: kt,
        ias_target: Some(kt.round()),
        mach: Some(t.v / 328.0),
        v_alpha_max: Some(vst),
        v_alpha_prot: Some(vst * 1.06),
        vls: Some(vst * 1.23),
        vmax: Some(340.0),
        track: Some(hdg),
        alt: 10000.0,
        alt_sel: Some(10000.0),
        vs: 0.0,
        heading: hdg,
        fma: ["SPEED", "ALT", "HDG", "", "AP1\n1FD2\nA/THR"],
        time: c.app.time as f32,
        ..Default::default()
    };
    pf.draw(&c.p, dock.pfd);
    let n = nd::Nd { base_hdg: hdg, range: 10.0, gs: kt, tas: kt, wind: (0.0, 0.0), target: "HDG", ac: crate::radar::Ac { x: 0.0, y: 0.0, hdg: 0.0, alt: 10000.0 }, ..Default::default() };
    n.draw(&c.p, dock.nd, None);
    let margin = t.v / t.vs_t;
    let mut i = Info::new(&c.p, 400.0);
    i.line(format!("współczynnik obciążenia n = 1 / cos φ = {} – skrzydła niosą {}× ciężar samolotu", f(t.n, 2), f(t.n, 2)), theme::PAPER);
    i.line(
        format!(
            "promień zakrętu r = v²/(g·tg φ) = {} · prędkość kątowa {}°/s · pełny okrąg w {}",
            if t.phi < 0.01 { "–".into() } else { format!("{} m", f(t.r, 0)) },
            f(t.omega, 1),
            if t.phi < 0.01 { "–".into() } else { format!("{} min", f(t.t360 / 60.0, 1)) }
        ),
        theme::PAPER_2,
    );
    i.line(format!("prędkość przeciągnięcia w zakręcie: {} km/h × √n = {} km/h (lecimy {} km/h)", f(t.vs1 * 3.6, 0), f(t.vs_t * 3.6, 0), f(t.v * 3.6, 0)), theme::PAPER_2);
    let bar_c = if margin < 1.15 { C_ROLL } else if margin < 1.3 { YELLOW } else { GREEN };
    let frac = (t.vs_t / t.v).min(1.0);
    i.draw(10.0, move |p, r| {
        p.rect_filled(r, 4.0, Color32::from_white_alpha(25));
        p.rect_filled(Rect::from_min_size(r.min, vec2(r.width() * frac, r.height())), 4.0, bar_c);
    });
    i.note(if margin < 1.0 {
        "Za wolno – w tym zakręcie skrzydło przeciągnie!".to_string()
    } else if margin < 1.3 {
        "Mały zapas nad prędkością przeciągnięcia (zwykle wymaga się ≥ 1,3×).".to_string()
    } else {
        format!("Zapas prędkości: {}× prędkości przeciągnięcia.", f(margin, 2))
    });
    let (st, sc) = if pr.bank <= 25.0 {
        ("typowy zakręt samolotu pasażerskiego (autopilot przechyla do 25°)", GREEN)
    } else if pr.bank <= 33.0 {
        ("zakręt ostrzejszy niż zwykle – granica normalnej pracy (33°)", YELLOW)
    } else if pr.bank <= 67.0 {
        ("ochrona przechylenia: powyżej 33° samolot sam wraca do 33°, jeśli pilot puści drążek", ORANGE)
    } else {
        ("ponad granicą 67° – system sterowania na to nie pozwoli (n ≈ 2,5)", C_ROLL)
    };
    i.head(st, sc);
    i.show(c.app, "Siły w zakręcie");
}

/* ======================= spojlery ======================= */

pub(crate) fn spoiler(c: &Ctx, pr: &Params) {
    let u = pr.use_;
    // wychylenie spojlerów (rad) na lewym (+z) i prawym (−z) skrzydle; przy przechylaniu w prawo – na prawym
    let base = [0.5f32, 0.87, 0.0][u];
    let ail = if u == 2 { 0.3f32 } else { 0.0 };
    let dep = |sd: f32| base + if sd < 0.0 { ail * 1.6 } else { 0.0 };
    let (mut smooth, mut broken, mut eddies, mut lower) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for sd in [1.0f32, -1.0] {
        let d = dep(sd);
        let m = Vec3::new(1.0, 1.0, sd);
        for r in [5.0f32, 8.0, 11.6, 14.0, 16.5, 19.0, 21.0] {
            let ch = a350::wing_pt(r, 1.0, true).x - a350::wing_pt(r, 0.0, true).x;
            let hgt = 0.13 * ch * d.sin();
            let pt = |s: f32, dy: f32| (wing(r, s.min(1.0), true, dy) + Vec3::X * (s - 1.0).max(0.0) * ch) * m;
            lower.push((0..18).map(|i| {
                let s = i as f32 / 17.0 * 1.35;
                (wing(r, s.min(1.0), false, 0.12) + Vec3::new((s - 1.0).max(0.0) * ch, -(s - 1.0).max(0.0) * 0.6, 0.0)) * m
            }).collect::<Vec<_>>());
            if d < 0.05 {
                smooth.push((0..22).map(|i| {
                    let s = i as f32 / 21.0 * 1.4;
                    pt(s, 0.12) - Vec3::Y * (s - 1.0).max(0.0) * 0.9
                }).collect::<Vec<_>>());
                continue;
            }
            smooth.push((0..12).map(|i| pt(i as f32 / 11.0 * 0.63, 0.12)).collect::<Vec<_>>());
            broken.push((0..24).map(|i| {
                let s = 0.63 + i as f32 / 23.0 * 0.85;
                let k = ((s - 0.63) / 0.13).min(1.0);
                pt(s, 0.12 + (hgt + 0.08) * (k * std::f32::consts::FRAC_PI_2).sin() + (s - 0.76).max(0.0) * 0.25 * hgt)
            }).collect::<Vec<_>>());
            for k in [0.0f32, 1.0] {
                let rr = (hgt * (0.42 - 0.1 * k)).max(0.06);
                let ctr = pt(0.8 + 0.07 * k, 0.1 + rr);
                eddies.push((0..26).map(|i| {
                    let a = i as f32 / 25.0 * std::f32::consts::TAU;
                    ctr + Vec3::new(-a.cos() * rr * 1.4, a.sin() * rr, 0.0)
                }).collect::<Vec<_>>());
            }
        }
    }
    streaks(c, &smooth, 160, PALE, 22.0, 3.0, 2.0, true);
    streaks(c, &broken, 150, Color32::from_rgb(229, 231, 235), 18.0, 3.0, 2.0, true);
    streaks(c, &eddies, 90, ORANGE, 4.0, 0.8, 1.6, true);
    streaks(c, &lower, 120, PINK.gamma_multiply(0.8), 22.0, 3.0, 2.0, true);
    let dock = Dock::new(c.app.scene.rect, theme::TOP_BAR_H);
    let ground = u == 1;
    let ec = ecam::Ecam {
        thr_mode: if u == 2 { Some(("CLB", 90.0)) } else { None },
        n1: if u == 2 { (79.0, 79.0) } else { (21.0, 21.0) },
        egt: if u == 2 { (700.0, 700.0) } else { (430.0, 432.0) },
        memo: if ground { vec![("GND SPLRS".to_string(), col::GREEN)] } else if u == 0 { vec![("SPEED BRK".to_string(), col::GREEN)] } else { Vec::new() },
        page: Some(ecam::SdPage::Fctl(ecam::Fctl {
            sp_l: [dep(1.0).to_degrees(); 7],
            sp_r: [dep(-1.0).to_degrees(); 7],
            ail_l: ail.to_degrees(),
            ail_r: -ail.to_degrees(),
            elev: 0.0,
            rudder: 0.0,
            pitch_trim: 2.2,
            slat: if ground { 1.0 } else { 0.0 },
            flap: if ground { 1.0 } else { 0.0 },
            conf: Some(if ground { "FULL" } else { "CONF 0" }),
        })),
        tat: if ground { 18.0 } else { -10.0 },
        sat: if ground { 18.0 } else { -22.0 },
        isa: 3.0,
        flt: if ground { "07:11".into() } else { "06:52".into() },
        gw: Some(194000.0),
        gwcg: Some(28.5),
        fob: Some(55400.0),
        time: c.app.time as f32,
        ..Default::default()
    };
    let r = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), dock.nd.width() * ec.height() / ecam::W));
    ec.draw(&c.p, r);
    if !ground {
        let pf = super::tl_ui::pfd_of(c.app, if u == 0 { 300.0 } else { 280.0 }, if u == 0 { 18000.0 } else { 35000.0 }, if u == 0 { -2500.0 } else { 0.0 }, 0.0);
        pf.draw(&c.p, dock.pfd);
    }
    let mut i = Info::new(&c.p, 400.0);
    i.head(format!("Spojlery: {}", ["hamulce aerodynamiczne (w locie)", "gaszenie siły nośnej (po przyziemieniu)", "pomoc lotkom (przechylanie)"][u]), theme::PAPER);
    i.line(
        match u {
            0 => "Wszystkie płyty na górze skrzydła unoszą się o ok. 30°. Zaburzają opływ górnej powierzchni: siła nośna trochę spada, a opór wyraźnie rośnie. Samolot może szybciej zwolnić albo zejść stromiej bez nabierania prędkości.",
            1 => "Tuż po przyziemieniu (koła podwozia głównego dotykają pasa, ciąg na biegu jałowym) płyty odchylają się do ok. 50°. Gaszą siłę nośną: cały ciężar przechodzi na koła, więc hamulce kół działają skutecznie, a samolot nie odbija się od pasa. Klapy zostają w konfiguracji do lądowania.",
            _ => "Przy przechylaniu w prawo lewa lotka idzie w dół, a prawa w górę. Na prawym skrzydle unoszą się też spojlery: zmniejszają tam siłę nośną i pomagają lotkom, a przy okazji równoważą opór, który ciągnąłby nos w złą stronę.",
        },
        theme::PAPER_2,
    );
    i.note("Niebieskie smugi – powietrze przylega do skrzydła i schodzi w dół (siła nośna). Białe – za uniesionym spojlerem strumień odrywa się i płynie wyżej, prawie bez odchylenia w dół. Pomarańczowe – zawirowania w martwej strefie za płytą (opór). Różowe – spód skrzydła.");
    i.note("Spojlerami steruje komputer sterowania lotem – pilot ustawia dźwignię hamulców aerodynamicznych albo uzbraja ich automatyczne wysunięcie przy lądowaniu.");
    i.show(c.app, "Spojlery");
}

/* ======================= wiry brzegowe ======================= */

pub(crate) fn vortex(c: &Ctx, pr: &Params) {
    let cl = pr.cl;
    let v = wl::vortex(pr);
    let tip = if pr.winglets { a350::wing_pt(a350::W_REND - 0.05, 0.55, true) } else { a350::wing_pt(a350::W_TIP, 0.6, true) };
    let vis = 0.5 + cl * 0.8;
    ambient(c, cl * 0.6, 120);
    let sides = [1.0f32, -1.0];
    let mut surf_up = Vec::new();
    let mut surf_lo = Vec::new();
    for sd in sides {
        let m = Vec3::new(1.0, 1.0, sd);
        for r in [6.0f32, 10.0, 14.0, 18.0, 22.0, 26.0] {
            let drift = 0.9 * cl * (r / 30.0).powi(2);
            surf_up.push((0..16).map(|i| {
                let s = i as f32 / 15.0;
                (wing(r - drift * s, s, true, 0.14) + Vec3::X * if s > 0.98 { 0.6 } else { 0.0 }) * m
            }).collect::<Vec<_>>());
            surf_lo.push((0..16).map(|i| {
                let s = i as f32 / 15.0;
                wing((r + drift * s).min(a350::W_TIP), s, false, 0.14) * m
            }).collect::<Vec<_>>());
        }
    }
    let mut spill = Vec::new();
    for sd in sides {
        for k in 0..5 {
            spill.push((0..30).map(|i| {
                let t = i as f32 / 29.0;
                let a = -std::f32::consts::FRAC_PI_2 - t * std::f32::consts::PI * 1.3;
                let r = 0.7 + 0.25 * k as f32;
                Vec3::new(tip.x - 2.5 + t * 6.0 + k as f32 * 1.2, tip.y + a.sin() * r, sd * (tip.z + a.cos() * r * 0.9))
            }).collect::<Vec<_>>());
        }
    }
    let zc = |x: f32| tip.z + (v.b0 / 2.0 - tip.z) * (1.0 - (-(x - tip.x) / 60.0).exp());
    let yc = |x: f32| tip.y - (x - tip.x) * v.sink * 6.0 / v.v - 0.04 * (x - tip.x) * cl;
    let mut cores = Vec::new();
    for sd in sides {
        for k in 0..8 {
            let ph = k as f32 / 8.0 * std::f32::consts::TAU;
            let r0 = 0.35 + (k % 3) as f32 * 0.3;
            cores.push((0..220).map(|i| {
                let u = i as f32 / 219.0;
                let x = tip.x + 2.0 + u * 260.0;
                let ang = ph + sd * u * 60.0 * vis * if pr.winglets { 0.85 } else { 1.15 };
                let rr = (0.25 + (u * 3.0).min(1.0) * 2.2) * r0 * if pr.winglets { 1.25 } else { 0.85 };
                Vec3::new(x, yc(x) + ang.sin() * rr, sd * zc(x) + ang.cos() * rr)
            }).collect::<Vec<_>>());
        }
    }
    let mut sheet = Vec::new();
    for sd in sides {
        for r in [9.0f32, 13.0, 17.0, 21.0, 25.0, 28.5] {
            let p0 = a350::wing_pt(r, 1.0, true);
            let ph = r * 0.7;
            sheet.push((0..90).map(|i| {
                let u = i as f32 / 89.0;
                let x = p0.x + u * 120.0;
                let k = 1.0 - (-u * 4.0).exp();
                let rr = (1.0 - k) * (p0.z - zc(x)).abs() + 0.6 + 1.6 * k;
                let ang = ph + sd * k.powf(1.4) * 9.0;
                Vec3::new(x, (1.0 - k) * p0.y + k * yc(x) + ang.sin() * rr * k, sd * ((1.0 - k) * p0.z + k * zc(x)) + ang.cos() * rr * k * sd)
            }).collect::<Vec<_>>());
        }
    }
    let down: Vec<Vec<Vec3>> = (0..10).map(|k| {
        let z = -20.0 + 40.0 * k as f32 / 9.0;
        (0..30).map(|i| {
            let u = i as f32 / 29.0;
            Vec3::new(8.0 + u * 90.0, 1.2 - u * u * 7.0 * cl, z)
        }).collect()
    }).collect();
    streaks(c, &surf_up, 110, PALE, 22.0, 3.0, 1.8, false);
    streaks(c, &surf_lo, 110, PINK, 22.0, 3.0, 1.8, false);
    streaks(c, &spill, 70, GOLD, 12.0, 2.0, 1.8, false);
    streaks(c, &cores, 300, Color32::from_rgb(230, 242, 255), 40.0, 8.0, 2.2, false);
    streaks(c, &sheet, 180, Color32::from_rgba_unmultiplied(203, 213, 225, 150), 30.0, 6.0, 1.6, false);
    streaks(c, &down, 90, Color32::from_rgb(96, 165, 250), 26.0, 6.0, 2.2, false);
    // siła nośna odchylona do tyłu o ε (×5 na rysunku): pionowa część niesie, pozioma to opór indukowany
    let st = wing(18.0, 0.35, true, 0.3);
    let ll = 7.0;
    let tilt = v.eps * 5.0;
    c.arrow(st, Vec3::new(tilt.sin() * ll, tilt.cos() * ll, 0.0), GREEN, 3.0);
    c.arrow(st, Vec3::new(tilt.sin() * ll, 0.0, 0.0), ORANGE, 2.5);
    c.tag(st + Vec3::new(-1.0, ll + 1.0, 0.0), "siła nośna (odchylona o ε)", GREEN);
    c.tag(st + Vec3::new(tilt.sin() * ll + 2.5, -0.8, 0.0), "opór indukowany", ORANGE);
    c.tag_w(tip + Vec3::new(30.0, 5.0, 0.0), "wir brzegowy", theme::PAPER);
    c.tag_w(tip + Vec3::new(2.0, 2.4, 1.0), "przelewanie z dołu na górę", GOLD);
    c.tag_w(wing(14.0, 0.5, true, 1.2), "nad skrzydłem – ku kadłubowi", PALE);
    c.tag_w(wing(20.0, 0.5, false, 1.4), "pod skrzydłem – ku końcówce", PINK);
    c.tag_w(Vec3::new(70.0, -8.0, 0.0), "odchylenie strumienia w dół", Color32::from_rgb(96, 165, 250));
    c.tag_w(Vec3::new(110.0, -4.0, v.b0 / 2.0), "warstwa wirowa zwija się w wir", Color32::from_rgb(203, 213, 225));
    let mut i = Info::new(&c.p, 410.0);
    i.head(format!("{} · v ≈ {} km/h · masa 220 t", if v.approach { "podejście do lądowania" } else { "przelot" }, f(v.v * 3.6, 0)), theme::PAPER);
    i.line(format!("cyrkulacja wiru Γ ≈ {} m²/s · rozstaw wirów b₀ = π/4·b ≈ {} m · wiry opadają ok. {} m/s", f(v.gamma, 0), f(v.b0, 1), f(v.sink, 1)), theme::PAPER_2);
    i.line(format!("odchylenie strumienia ε ≈ {}° · CDi = CL²/(π·e·λ) = {} (λ = {}, e = {}) · ok. {}% całego oporu", f(v.eps.to_degrees(), 1), f(v.cdi, 4), f(v.ar, 1), f(v.e, 2), f(v.cdi / (v.cdi + v.cd0) * 100.0, 0)), theme::PAPER_2);
    i.note(format!(
        "{} A350-1000 należy do kategorii turbulencji Heavy (RECAT-EU: „Upper Heavy”) – za nim kontrolerzy zachowują odstęp 4–6 NM, zależnie od wielkości kolejnego samolotu.",
        if pr.winglets { "Winglety rozpraszają wir i zmniejszają opór indukowany o kilka procent." } else { "Bez wingletów wir jest bardziej skupiony, a opór indukowany większy (model samolotu zostaje ten sam – zmieniają się obliczenia i wir)." }
    ));
    i.show(c.app, "Wiry brzegowe i opór indukowany");
    let _ = (pos2, SKY);
}

/* ======================= plaster skrzydła ======================= */

const BLUE_P: Color32 = Color32::from_rgb(96, 165, 250);
const RED_P: Color32 = Color32::from_rgb(248, 113, 113);

/// Pełny przekrój na ściance plastra od strony kamery (żeby było widać kształt profilu, a nie puste wnętrze).
fn slice_cap(c: &Ctx, sec: &wl::Section) {
    let z = wl::SLAB.1;
    let mut mesh = egui::Mesh::default();
    let fill = Color32::from_rgb(170, 179, 189);
    for (u, l) in sec.up.iter().zip(&sec.lo) {
        let (Some(a), Some(b)) = (c.pr(Vec3::new(u.x, u.y, z)), c.pr(Vec3::new(l.x, l.y, z))) else { return };
        mesh.colored_vertex(a, fill);
        mesh.colored_vertex(b, fill);
    }
    let n = sec.up.len() as u32;
    for i in 0..n - 1 {
        let (a, b, c2, d) = (2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 3);
        mesh.add_triangle(a, b, c2);
        mesh.add_triangle(b, d, c2);
    }
    c.p.add(Shape::mesh(mesh));
    let outline: Vec<Pos2> = sec.up.iter().chain(sec.lo.iter().rev()).filter_map(|q| c.pr(Vec3::new(q.x, q.y, z))).collect();
    c.p.add(Shape::closed_line(outline, Stroke::new(1.5_f32, Color32::from_rgb(90, 98, 108))));
}

/// Smugi cząstek opływu (cząstki w układzie profilu, płaszczyzny po obu stronach plastra).
fn particle_flow(c: &Ctx, m: &wl::Map, flow: &wl::Flow, col: Color32) {
    for p in &flow.ps {
        let edge = ((p.x - wl::FX0) / 0.5).min((wl::FX1 + 0.6 - p.x) / 0.8).clamp(0.0, 1.0);
        let pts: Vec<Pos2> = p.trail.iter().filter_map(|&(x, y)| c.pw(m.scene(x, y, p.z))).collect();
        if pts.len() > 1 {
            let n = pts.len();
            for (k, w) in pts.windows(2).enumerate() {
                let a = (k + 1) as f32 / n as f32;
                c.p.line_segment([w[0], w[1]], Stroke::new(1.0 + 1.4 * a, col.gamma_multiply(edge * a)));
            }
        }
    }
}

/// Pole ciśnienia za plastrem: niebieskie – podciśnienie, czerwone – nadciśnienie.
fn pressure_field(c: &Ctx, m: &wl::Map, af: &wl::Airfoil, alpha: f32) {
    let g = af.gamma(alpha);
    let (gw, gh) = (80usize, 40usize);
    let (y0, y1) = (-2.0f32, 2.0f32);
    let z = wl::SLAB.0 - 0.12;
    let xs = |i: usize| wl::FX0 + i as f32 / gw as f32 * (wl::FX1 - wl::FX0);
    let ys = |j: usize| y1 - j as f32 / gh as f32 * (y1 - y0);
    let mut pts = vec![None; (gw + 1) * (gh + 1)];
    for j in 0..=gh {
        for i in 0..=gw {
            pts[j * (gw + 1) + i] = c.pw(m.scene(xs(i), ys(j), z));
        }
    }
    let mut mesh = egui::Mesh::default();
    for j in 0..gh {
        for i in 0..gw {
            let (x, y) = ((xs(i) + xs(i + 1)) / 2.0, (ys(j) + ys(j + 1)) / 2.0);
            // komórki wewnątrz profilu obliczeniowego, a poza prawdziwym przekrojem: kolor tuż przy powierzchni
            let sgn = if y > 0.1 { 1.0 } else { -1.0 };
            let Some((u, v)) = (0..10).find_map(|k| af.world_vel(x, y + sgn * 0.06 * k as f32, alpha, g)) else { continue };
            let cp = 1.0 - (u * u + v * v);
            let edge = (i as f32 / 10.0).min((gw - i) as f32 / 10.0).min(j as f32 / 6.0).min((gh - j) as f32 / 6.0).min(1.0);
            let col = if cp < 0.0 { Color32::from_rgba_unmultiplied(40, 120, 255, ((-cp / 1.6).min(1.0) * 150.0 * edge) as u8) } else { Color32::from_rgba_unmultiplied(255, 90, 60, ((cp / 0.9).min(1.0) * 150.0 * edge) as u8) };
            let q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(a, b)| pts[b * (gw + 1) + a]);
            let [Some(a), Some(b), Some(cc), Some(d)] = q else { continue };
            let k = mesh.vertices.len() as u32;
            for p in [a, b, cc, d] {
                mesh.colored_vertex(p, col);
            }
            mesh.add_triangle(k, k + 1, k + 2);
            mesh.add_triangle(k, k + 2, k + 3);
        }
    }
    c.p.add(Shape::mesh(mesh));
}

/// Mały wykres krzywych w ramce.
fn mini_chart(p: &egui::Painter, r: Rect, curves: &[(Vec<(f32, f32)>, Color32, f32)], xr: (f32, f32), yr: (f32, f32), marks: &[(f32, f32, Color32)], shade: Option<(f32, f32)>, xl: &str, yl: &str) {
    p.rect_filled(r, 6.0, Color32::from_white_alpha(8));
    let inner = r.shrink2(vec2(6.0, 14.0));
    let mx = |x: f32| inner.left() + (x - xr.0) / (xr.1 - xr.0) * inner.width();
    let my = |y: f32| inner.bottom() - (y.clamp(yr.0, yr.1) - yr.0) / (yr.1 - yr.0) * inner.height();
    if let Some((a, b)) = shade {
        p.rect_filled(Rect::from_x_y_ranges(mx(a)..=mx(b), inner.y_range()), 0.0, Color32::from_rgba_unmultiplied(248, 113, 113, 26));
    }
    p.line_segment([pos2(inner.left(), my(0.0)), pos2(inner.right(), my(0.0))], Stroke::new(1.0_f32, Color32::from_white_alpha(70)));
    if xr.0 < 0.0 {
        p.line_segment([pos2(mx(0.0), inner.top()), pos2(mx(0.0), inner.bottom())], Stroke::new(1.0_f32, Color32::from_white_alpha(35)));
    }
    for (pts, col, w) in curves {
        let line: Vec<Pos2> = pts.iter().map(|&(x, y)| pos2(mx(x), my(y))).collect();
        if line.len() > 1 {
            p.add(Shape::line(line, Stroke::new(*w, *col)));
        }
    }
    for &(x, y, col) in marks {
        p.circle_filled(pos2(mx(x), my(y)), 4.0, col);
    }
    super::engine_ui::txt(p, r.left_top() + vec2(6.0, 2.0), egui::Align2::LEFT_TOP, yl, 10.5, theme::PAPER_2);
    super::engine_ui::txt(p, r.right_bottom() + vec2(-6.0, -2.0), egui::Align2::RIGHT_BOTTOM, xl, 10.0, theme::PAPER_3);
}

fn samples(f: impl Fn(f32) -> f32, a: f32, b: f32) -> Vec<(f32, f32)> {
    (0..90).map(|k| {
        let x = a + (b - a) * k as f32 / 89.0;
        (x, f(x))
    }).collect()
}

/// x, y z układu profilu obrócone do układu „świata” (profil zadarty o α).
fn to_world(x: f32, y: f32, a: f32) -> (f32, f32) {
    (x * a.cos() + y * a.sin(), -x * a.sin() + y * a.cos())
}

pub(crate) fn slice(c: &Ctx, pr: &Params, mode: crate::tl::TlMode) {
    use crate::tl::TlMode as M;
    let sec = wl::section();
    let m = wl::Map::new();
    let af = wl::foil();
    let a_deg = pr.alpha;
    let alpha = a_deg.to_radians();
    let p0 = m.p;
    let z1 = wl::SLAB.1 + 0.04;
    if mode == M::Flow && pr.pressure {
        pressure_field(c, &m, &af, alpha);
    }
    slice_cap(c, &sec);
    let flow = &c.app.tl.flow;
    match mode {
        M::Profile => {
            particle_flow(c, &m, flow, PALE);
            c.dashed(Vec3::new(p0.x - 2.0, p0.y, z1), Vec3::new(p0.x + 7.5, p0.y, z1), SKY, false);
            let r = 3.4;
            if a_deg.abs() > 0.4 {
                let arc: Vec<Pos2> = (0..24).filter_map(|i| {
                    let a = -alpha * i as f32 / 23.0;
                    c.pw(Vec3::new(p0.x + r * a.cos(), p0.y + r * a.sin(), z1))
                }).collect();
                c.p.add(Shape::line(arc, Stroke::new(2.5_f32, ORANGE)));
            }
            let at = |q: Vec3| Vec3::new(q.x, q.y, z1);
            let camber: Vec<Pos2> = sec.up.iter().zip(&sec.lo).filter_map(|(u, l)| c.pr(at((*u + *l) / 2.0))).collect();
            let mut it = 0;
            for i in 0..sec.up.len() {
                if sec.up[i].y - sec.lo[i].y > sec.up[it].y - sec.lo[it].y {
                    it = i;
                }
            }
            let t = (sec.up[it].y - sec.lo[it].y) / sec.c;
            c.dashed(at(sec.le), at(sec.te), YELLOW, true);
            c.p.add(Shape::line(camber, Stroke::new(2.0_f32, PURPLE)));
            if let (Some(a), Some(b)) = (c.pr(at(sec.up[it])), c.pr(at(sec.lo[it]))) {
                c.p.line_segment([a, b], Stroke::new(2.5_f32, GREEN));
            }
            for (q, col) in [(sec.le, SKY), (sec.te, Color32::from_rgb(244, 114, 182))] {
                if let Some(s) = c.pr(at(q)) {
                    c.p.circle_filled(s, 5.0, col);
                }
            }
            if pr.labels {
                c.tag_w(Vec3::new(p0.x + r + 1.6, p0.y - r * alpha.sin() / 2.0, z1), &format!("α = {}°", f(a_deg, 0)), ORANGE);
                c.tag(at(sec.le) + Vec3::new(-0.4, -1.0, 0.0), "krawędź natarcia", SKY);
                c.tag(at(sec.te) + Vec3::new(0.6, -0.9, 0.0), "krawędź spływu", Color32::from_rgb(244, 114, 182));
                c.tag(at((sec.le + sec.te) / 2.0) + Vec3::new(1.5, -1.2, 0.0), &format!("cięciwa c = {} m", f(sec.c, 1)), YELLOW);
                c.tag(at(sec.up[it]) + Vec3::Y * 1.0, &format!("grubość {}% c", f(t * 100.0, 0)), GREEN);
                let cm = (sec.up[40] + sec.lo[40]) / 2.0;
                c.tag(at(cm) + Vec3::new(1.2, 1.6, 0.0), "linia szkieletowa", PURPLE);
            }
            let mut i = Info::new(&c.p, 390.0);
            i.head("Przekrój prawdziwego skrzydła", theme::PAPER);
            i.line(format!("Cienki plaster lewego skrzydła, {} m od osi kadłuba. Cięciwa ma tu {} m, grubość ok. {}% cięciwy. To profil nadkrytyczny: płaski z wierzchu, z wybrzuszonym spodem przy krawędzi spływu – opóźnia powstawanie fali uderzeniowej przy prędkości bliskiej dźwięku.", f(wl::SLICE_R, 1), f(sec.c, 1), f(t * 100.0, 0)), theme::PAPER_2);
            i.note("Kąt natarcia α to kąt między cięciwą a napływem powietrza – tu cały samolot unosi nos, a powietrze płynie poziomo.");
            i.show(c.app, "Budowa profilu");
        }
        M::Flow => {
            if pr.time_lines {
                for l in &flow.lines {
                    for w in l.windows(2) {
                        let (Some(a), Some(b)) = (w[0], w[1]) else { continue };
                        if (a.0 - b.0).hypot(a.1 - b.1) > 0.6 {
                            continue;
                        }
                        if let (Some(pa), Some(pb)) = (c.pw(m.scene(a.0, a.1, z1)), c.pw(m.scene(b.0, b.1, z1))) {
                            c.p.line_segment([pa, pb], Stroke::new(2.0_f32, YELLOW));
                        }
                    }
                }
            } else {
                particle_flow(c, &m, flow, Color32::from_rgb(226, 240, 255));
            }
            let cl = af.cl(alpha);
            if cl > 0.02 {
                c.arrow_w(Vec3::new(p0.x - 0.5, p0.y + 1.2, z1), Vec3::Y * cl * 2.6, GREEN, 3.5);
                c.tag_w(Vec3::new(p0.x + 1.1, p0.y + 1.6 + cl * 2.6, z1), "siła nośna", GREEN);
            }
            let mut i = Info::new(&c.p, 380.0);
            i.head(format!("CL = {} (teoria przepływu potencjalnego)", f(cl, 2)), theme::PAPER);
            if pr.pressure {
                i.line("niebieski – ciśnienie niższe od otoczenia, czerwony – wyższe", theme::PAPER_2);
            }
            if pr.time_lines {
                i.note("Linie czasu: punkty wypuszczone razem. Górne docierają do krawędzi spływu wcześniej niż dolne – nie spotykają się ponownie!");
            }
            i.show(c.app, "Opływ skrzydła");
        }
        M::Pressure => {
            particle_flow(c, &m, flow, Color32::from_rgb(95, 143, 181));
            let pts = af.surface_cp(alpha, 160);
            for i in (3..pts.len() - 3).step_by(5) {
                let a = to_world(pts[i - 1].0, pts[i - 1].1, alpha);
                let b = to_world(pts[i + 1].0, pts[i + 1].1, alpha);
                let q = to_world(pts[i].0, pts[i].1, alpha);
                let (mut nx, mut ny) = (b.1 - a.1, -(b.0 - a.0));
                let nl = nx.hypot(ny).max(1e-6);
                nx /= nl;
                ny /= nl;
                let cp = pts[i].2.clamp(-3.0, 1.0);
                let l = cp.abs() * 0.5;
                let base = m.scene(q.0, q.1, z1 + 0.02);
                let v = Vec3::new(nx * l * m.k, ny * l * m.k, 0.0);
                if cp < 0.0 {
                    c.arrow_w(base, v, BLUE_P, 2.0);
                } else {
                    c.arrow_w(base + v, -v, RED_P, 2.0);
                }
            }
            let cl = af.cl(alpha);
            let qc = to_world(af.x_le + af.chord * 0.25, 0.0, alpha);
            if cl > 0.02 {
                c.arrow_w(m.scene(qc.0, qc.1 + 0.3, z1 + 0.06), Vec3::Y * cl * 2.6, GREEN, 4.0);
                c.tag_w(m.scene(qc.0 + 0.6, qc.1 + 0.6 + cl * 2.6 / m.k, z1 + 0.06), "wypadkowa siła nośna", GREEN);
            }
            let ile = (0..pts.len()).min_by(|&a, &b| pts[a].0.total_cmp(&pts[b].0)).unwrap_or(0);
            let interp = |arr: &[(f32, f32, f32)], u: f32| {
                let x = af.x_le + u * af.chord;
                let best = arr.iter().min_by(|a, b| (a.0 - x).abs().total_cmp(&(b.0 - x).abs())).map(|p| p.2).unwrap_or(0.0);
                (-best).min(3.0)
            };
            let upper: Vec<(f32, f32)> = samples(|u| interp(&pts[..=ile], u), 0.0, 1.0);
            let lower: Vec<(f32, f32)> = samples(|u| interp(&pts[ile..], u), 0.0, 1.0);
            let mut i = Info::new(&c.p, 380.0);
            i.head(format!("CL = {}", f(cl, 2)), theme::PAPER);
            i.draw(130.0, move |p, r| mini_chart(p, r, &[(upper.clone(), BLUE_P, 2.0), (lower.clone(), RED_P, 2.0)], (0.0, 1.0), (-1.0, 3.0), &[], None, "od krawędzi natarcia → do spływu", "−Cp: niebieska – góra, czerwona – dół"));
            i.line("Pole między krzywymi = siła nośna. Górna powierzchnia „ciągnie” (podciśnienie) mocniej, niż dolna „pcha”.", theme::PAPER_2);
            i.show(c.app, "Rozkład ciśnienia");
        }
        M::Stall => {
            let sep = ((a_deg - (wl::ALPHA_CRIT - 4.0)) / 9.0).clamp(0.0, 1.0);
            let stalled = a_deg > wl::ALPHA_CRIT;
            let a_calc = alpha.min(wl::ALPHA_CRIT.to_radians());
            let g = af.gamma(a_calc) * if stalled { 0.75 } else { 1.0 };
            let te = to_world(af.x_te, 0.0, alpha);
            let le = to_world(af.x_le, 0.0, alpha);
            let sx = te.0 + (le.0 - te.0) * sep * 0.85;
            let sy = te.1 + (le.1 - te.1) * sep * 0.85 + 0.25 * sep + 0.12;
            let bubble = 0.25 + sep * 1.4;
            let zs = [z1 + 0.04, wl::SLAB.0 - 0.08, z1 + 0.3, wl::SLAB.0 - 0.35, z1 + 0.6, wl::SLAB.0 - 0.65];
            let ys = [-1.8f32, -1.3, -0.85, -0.45, -0.1, 0.25, 0.55, 0.85, 1.2, 1.6, 2.0];
            let paths: Vec<Vec<Vec3>> = ys
                .iter()
                .enumerate()
                .map(|(k, &y0)| {
                    let (mut x, mut y) = (-3.6f32, y0);
                    let mut raw = Vec::new();
                    for _ in 0..500 {
                        let Some((u, v)) = af.world_vel(x, y, a_calc, g) else { break };
                        let sp = u.hypot(v).max(1e-3);
                        x += u / sp * 0.04;
                        y += v / sp * 0.04;
                        raw.push((x, y));
                        if x > 4.4 {
                            break;
                        }
                    }
                    let top = sy + bubble;
                    let mut out: Vec<(f32, f32)> = Vec::new();
                    let mut det = false;
                    for (x, y) in raw {
                        if sep > 0.05 && y0 > -0.1 && x > sx && (det || (y < top && y > sy - 0.6)) {
                            det = true;
                        }
                        if det {
                            let last = out.last().copied().unwrap_or((x, y));
                            let floor = top - (x - sx) * 0.12;
                            out.push((x, y.max(last.1 + (floor.max(y) - last.1) * 0.12)));
                        } else {
                            out.push((x, y));
                        }
                    }
                    out.iter().step_by(3).map(|&(x, y)| m.scene(x, y, zs[k % 6])).collect()
                })
                .collect();
            streaks(c, &paths, 170, PALE, 7.0, 2.2, 2.0, false);
            let ne = if sep > 0.05 { (2.0 + sep * 5.0).round() as usize } else { 0 };
            let t = c.app.time as f32;
            for k in 0..ne {
                let u = (k as f32 + (t * 0.5).fract()) / ne.max(1) as f32;
                let ex = sx + u * (4.2 - sx);
                let ey = sy + bubble * 0.5 * (u * 3.0).min(1.0) - u * 0.3;
                let rr = (0.15 + 0.35 * sep * (u * 2.0).min(1.0)) * m.k;
                let ctr = m.scene(ex, ey, z1 + 0.08);
                let rot = -t * 4.5 - k as f32 * 0.7;
                let ring: Vec<Pos2> = (0..22).filter_map(|i| {
                    let a = i as f32 / 21.0 * std::f32::consts::PI * 1.6 + rot;
                    c.pw(ctr + Vec3::new(a.cos() * rr, a.sin() * rr, 0.0))
                }).collect();
                c.p.add(Shape::line(ring, Stroke::new(2.0_f32, ORANGE.gamma_multiply(0.8))));
            }
            if stalled {
                c.tag_w(Vec3::new(p0.x, p0.y - 6.0, z1), "PRZECIĄGNIĘCIE", C_ROLL);
            }
            let (clv, cdv) = (wl::cl_of(a_deg), wl::cd_of(a_deg));
            let mut i = Info::new(&c.p, 380.0);
            i.head(format!("α = {}° · CL = {} · CD = {} · doskonałość {}", f(a_deg, 1), f(clv, 2), f(cdv, 3), f(clv / cdv, 0)), if stalled { C_ROLL } else { theme::PAPER });
            let (cl_c, cd_c) = (samples(wl::cl_of, -6.0, 22.0), samples(|a| wl::cd_of(a) * 5.0, -6.0, 22.0));
            i.draw(140.0, move |p, r| mini_chart(p, r, &[(cl_c.clone(), GREEN, 2.5), (cd_c.clone(), ORANGE, 1.8)], (-6.0, 22.0), (-0.4, 1.7), &[(a_deg, clv, GREEN), (a_deg, cdv * 5.0, ORANGE)], Some((wl::ALPHA_CRIT, 22.0)), "kąt natarcia α (°)", "CL (zielona) i 5 × CD (pomarańczowa); czerwone tło – za α krytycznym"));
            i.show(c.app, "Kąt natarcia i przeciągnięcie");
        }
        _ => {}
    }
}
