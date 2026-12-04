//! Nakładka laboratorium skrzydła: strugi powietrza (wiatr, opływ profilu, szczeliny klap i slotów, opływ za
//! spojlerami, wiry brzegowe), siły na samolocie, ekrany kokpitu i ramka z obliczeniami.
//!
//! Smugi są zasłaniane przez samolot (rysuje je scena 3D), ścianka przekroju i pole ciśnienia też leżą w scenie.
//! Tory, które wymagają dużo liczenia (linie prądu, wiry, pole ciśnienia), są pamiętane do zmiany ustawień.

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use eframe::egui::{self, pos2, vec2, Color32, Pos2, Rect, Shape, Stroke};
use glam::{Mat4, Vec3};

use super::cockpit::{col, ecam, nd, pfd};
use super::particles::{self, Look};
use super::theme;
use super::tl_ui::{f, Ctx, Info, C_PITCH, C_ROLL, C_YAW, CG, ORANGE, PURPLE, SKY, YELLOW};
use crate::model::a350;
use crate::tl::Params;
use crate::wl;

const GREEN: Color32 = C_PITCH;
const PINK: Color32 = Color32::from_rgb(252, 165, 165);
const PALE: Color32 = Color32::from_rgb(155, 215, 255);
const GOLD: Color32 = Color32::from_rgb(253, 230, 138);
const JET: Color32 = Color32::from_rgb(250, 204, 21);
const CAP: Color32 = Color32::from_rgb(170, 179, 189);
const CAP_EDGE: Color32 = Color32::from_rgb(90, 98, 108);

/* ======================= pamięć torów ======================= */

thread_local! {
    static CACHE: RefCell<HashMap<&'static str, (u64, Rc<dyn Any>)>> = RefCell::new(HashMap::new());
}

/// Wartość liczona tylko przy zmianie klucza (jedna zapamiętana wartość na nazwę).
fn cached<T: 'static>(name: &'static str, key: u64, f: impl FnOnce() -> T) -> Rc<T> {
    let hit = CACHE.with(|c| c.borrow().get(name).filter(|(k, _)| *k == key).map(|(_, v)| v.clone()));
    if let Some(v) = hit.and_then(|v| v.downcast::<T>().ok()) {
        return v;
    }
    let v = Rc::new(f());
    CACHE.with(|c| c.borrow_mut().insert(name, (key, v.clone() as Rc<dyn Any>)));
    v
}

/// Klucz z kilku liczb (ustawienia zakładki).
fn key(vals: &[f32]) -> u64 {
    vals.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, v| (h ^ v.to_bits() as u64).wrapping_mul(0x100_0000_01b3))
}

/* ======================= strugi ======================= */

/// Cząstki płynące po torach (wspólny model cząsteczek): `follow` – tory w układzie samolotu.
pub(crate) fn streaks(c: &Ctx, paths: &[Vec<Vec3>], count: usize, color: Color32, speed: f32, trail: f32, width: f32, follow: bool) {
    let m = if follow { c.world } else { Mat4::IDENTITY };
    particles::along(m, paths, count, Look::new(color, width, speed, trail), c.app.time as f32);
}

/// Jak [`streaks`], ze zmienną prędkością wzdłuż toru (gdzie szybciej – dłuższe smugi).
fn streaks_v(c: &Ctx, paths: &[Vec<Vec3>], speeds: &[Vec<f32>], count: usize, color: Color32, speed: f32, trail: f32, width: f32, follow: bool) {
    let m = if follow { c.world } else { Mat4::IDENTITY };
    particles::along_v(m, paths, speeds, count, Look::new(color, width, speed, trail), c.app.time as f32);
}

/// Krzywa Catmulla–Roma przez punkty kontrolne (`n` punktów wyniku).
fn spline(ctrl: &[Vec3], n: usize) -> Vec<Vec3> {
    let k = ctrl.len();
    if k < 2 {
        return ctrl.to_vec();
    }
    let p = |i: isize| ctrl[i.clamp(0, k as isize - 1) as usize];
    (0..n)
        .map(|j| {
            let u = j as f32 / (n - 1) as f32 * (k - 1) as f32;
            let i = (u.floor() as isize).min(k as isize - 2);
            let t = u - i as f32;
            let (p0, p1, p2, p3) = (p(i - 1), p(i), p(i + 1), p(i + 2));
            let t2 = t * t;
            let t3 = t2 * t;
            0.5 * (2.0 * p1 + (p2 - p0) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2 + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3)
        })
        .collect()
}

/// Wiatr wokół samolotu: smugi płynące do tyłu, lekko odchylane w dół za skrzydłem.
fn ambient(c: &Ctx, cl: f32, count: usize) {
    let paths = cached("wiatr", key(&[cl]), || {
        let mut r = particles::Rng(3);
        (0..60)
            .map(|_| {
                let y = -14.0 + r.next() * 26.0;
                let z = -40.0 + r.next() * 80.0;
                (0..12).map(|i| {
                    let x = -70.0 + i as f32 * 14.0;
                    let down = if x > 0.0 && z.abs() < 33.0 { -(x / 70.0) * cl * 2.5 } else { 0.0 };
                    Vec3::new(x, y + down, z)
                }).collect::<Vec<Vec3>>()
            })
            .collect::<Vec<_>>()
    });
    streaks(c, &paths, count, Color32::from_rgba_unmultiplied(200, 225, 245, 150), 40.0, 6.0, 1.4, false);
}

/// Punkt powierzchni skrzydła odsunięty od niej o `off` (m; w górę dla strony górnej, w dół dla dolnej).
fn wing(r: f32, s: f32, upper: bool, off: f32) -> Vec3 {
    a350::wing_pt(r, s, upper) + Vec3::Y * if upper { off } else { -off }
}

/* ======================= wzór na siłę nośną ======================= */

pub(crate) fn lift(c: &Ctx, pr: &Params) {
    let _o = particles::occlude();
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
    let ias = s.v * 1.944 * (s.rho / 1.225).sqrt();
    let mut pf = super::tl_ui::pfd_of(c.app, ias, s.h * 3.281, (s.ratio - 1.0).clamp(-1.0, 1.0) * 6000.0, 0.0);
    pf.mach = Some(s.v / 295.0);
    pf.alt_sel = Some((s.h * 3.281 / 1000.0).round() * 1000.0);
    super::ckview::put_pfd(c.app, pf);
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
    super::ckview::put_ecam(c.app, ec);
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
    // ten sam wzór dla innych samolotów: masa w tym samym % maks., ta sama wysokość i CL
    let planes: [(&str, f32, f32); 4] = [("Cessna 172", 16.2, 1111.0), ("Airbus A320", 122.6, 78000.0), ("Boeing 747-400", 525.0, 396900.0), ("Airbus A350-1000", wl::S, wl::MTOW)];
    let rows: Vec<(String, f32, f32)> = planes
        .iter()
        .map(|(n, area, mtow)| {
            let w = mtow * pr.mass / 100.0 * crate::tl::G0;
            let v = (2.0 * w / (s.rho * area * s.cl)).sqrt() * 3.6;
            (n.to_string(), v, w / area / crate::tl::G0)
        })
        .collect();
    let vmax = rows.iter().map(|r| r.1).fold(1.0f32, f32::max);
    i.text("Inne samoloty przy tej samej wysokości, CL i % masy – prędkość lotu poziomego:", 11.5, theme::PAPER_3, false);
    i.draw(rows.len() as f32 * 19.0, move |p, r| {
        for (k, (n, v, load)) in rows.iter().enumerate() {
            let y = r.top() + k as f32 * 19.0;
            let bar = Rect::from_min_size(pos2(r.left() + 118.0, y + 4.0), vec2((r.width() - 230.0) * v / vmax, 9.0));
            p.rect_filled(bar, 3.0, if k == 3 { GREEN } else { SKY.gamma_multiply(0.7) });
            p.text(pos2(r.left(), y), egui::Align2::LEFT_TOP, n, egui::FontId::proportional(11.5), theme::PAPER_2);
            p.text(pos2(r.right(), y), egui::Align2::RIGHT_TOP, format!("{} km/h · {} kg/m²", f(*v, 0), f(*load, 0)), egui::FontId::proportional(11.5), theme::PAPER);
        }
    });
    i.note("kg/m² – obciążenie powierzchni: ile masy niesie każdy metr kwadratowy skrzydła. Im większe, tym szybciej trzeba lecieć – stąd Cessna lata ok. 4 razy wolniej niż odrzutowiec.");
    i.show(c.app, "Wzór na siłę nośną");
}

/* ======================= siły w zakręcie ======================= */

pub(crate) fn turn(c: &Ctx, pr: &Params) {
    let _o = particles::occlude();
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
    super::ckview::put_pfd(c.app, pf);
    let n = nd::Nd { base_hdg: hdg, range: 10.0, gs: kt, tas: kt, wind: (0.0, 0.0), target: "HDG", ac: crate::radar::Ac { x: 0.0, y: 0.0, hdg: 0.0, alt: 10000.0 }, ..Default::default() };
    super::ckview::put_nd(c.app, n, false);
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
        ("ochrona przechylenia: powyżej 33° samolot sam wraca do 33°, jeśli pilot puści sidestick", ORANGE)
    } else {
        ("ponad granicą 67° – system sterowania na to nie pozwoli (n ≈ 2,5)", C_ROLL)
    };
    i.head(st, sc);
    i.show(c.app, "Siły w zakręcie");
}

/* ======================= spojlery ======================= */

pub(crate) fn spoiler(c: &Ctx, pr: &Params) {
    let _o = particles::occlude();
    let u = pr.use_;
    // wychylenie spojlerów (rad) na lewym (+z) i prawym (−z) skrzydle; przy przechylaniu w prawo – na prawym
    let base = [0.5f32, 0.87, 0.0][u];
    let ail = if u == 2 { 0.3f32 } else { 0.0 };
    let dep = move |sd: f32| base + if sd < 0.0 { ail * 1.6 } else { 0.0 };
    let paths = cached("spojlery", u as u64, || {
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
        [smooth, broken, eddies, lower]
    });
    let [smooth, broken, eddies, lower] = &*paths;
    streaks(c, smooth, 160, PALE, 22.0, 3.0, 2.0, true);
    streaks(c, broken, 150, Color32::from_rgb(229, 231, 235), 18.0, 3.0, 2.0, true);
    streaks(c, eddies, 90, ORANGE, 4.0, 0.8, 1.6, true);
    streaks(c, lower, 120, PINK.gamma_multiply(0.8), 22.0, 3.0, 2.0, true);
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
    super::ckview::put_ecam(c.app, ec);
    if !ground {
        let pf = super::tl_ui::pfd_of(c.app, if u == 0 { 300.0 } else { 280.0 }, if u == 0 { 18000.0 } else { 35000.0 }, if u == 0 { -2500.0 } else { 0.0 }, 0.0);
        super::ckview::put_pfd(c.app, pf);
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
    let _o = particles::occlude();
    let cl = pr.cl;
    let v = wl::vortex(pr);
    let tip = v.tip;
    ambient(c, cl * 0.6, 120);
    let paths = cached("wiry", key(&[cl, pr.winglets as u8 as f32]), || {
        let vis = 0.5 + cl * 0.8;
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
                    Vec3::new(x, v.yc(x) + ang.sin() * rr, sd * v.zc(x) + ang.cos() * rr)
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
                    let rr = (1.0 - k) * (p0.z - v.zc(x)).abs() + 0.6 + 1.6 * k;
                    let ang = ph + sd * k.powf(1.4) * 9.0;
                    Vec3::new(x, (1.0 - k) * p0.y + k * v.yc(x) + ang.sin() * rr * k, sd * ((1.0 - k) * p0.z + k * v.zc(x)) + ang.cos() * rr * k * sd)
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
        [surf_up, surf_lo, spill, cores, sheet, down]
    });
    let [surf_up, surf_lo, spill, cores, sheet, down] = &*paths;
    streaks(c, surf_up, 110, PALE, 22.0, 3.0, 1.8, false);
    streaks(c, surf_lo, 110, PINK, 22.0, 3.0, 1.8, false);
    streaks(c, spill, 70, GOLD, 12.0, 2.0, 1.8, false);
    streaks(c, cores, 300, Color32::from_rgb(230, 242, 255), 40.0, 8.0, 2.2, false);
    streaks(c, sheet, 180, Color32::from_rgba_unmultiplied(203, 213, 225, 150), 30.0, 6.0, 1.6, false);
    streaks(c, down, 90, Color32::from_rgb(96, 165, 250), 26.0, 6.0, 2.2, false);
    if pr.follower {
        let fm = v.follower(c.app.time as f32);
        c.tag_w(fm.transform_point3(Vec3::new(4.0, -7.0, 0.0)), "samolot w śladzie – naprawdę 7–11 km dalej", JET);
    }
    // siła nośna odchylona do tyłu o ε (×5 na rysunku): pionowa część niesie, pozioma to opór indukowany
    let st = wing(18.0, 0.35, true, 0.3);
    let ll = 7.0;
    let tilt = v.eps * 5.0;
    c.arrow(st, Vec3::new(tilt.sin() * ll, tilt.cos() * ll, 0.0), GREEN, 3.0);
    c.arrow(st, Vec3::new(tilt.sin() * ll, 0.0, 0.0), ORANGE, 2.5);
    // podpisy przy powierzchni skrzydła tylko z bliska (ujęcie na końcówkę) – z daleka nachodzą na siebie
    if pr.cam == 3 {
        c.tag(st + Vec3::new(-1.0, ll + 1.0, 0.0), "siła nośna (odchylona o ε)", GREEN);
        c.tag(st + Vec3::new(tilt.sin() * ll + 2.5, -0.8, 0.0), "opór indukowany", ORANGE);
        c.tag_w(tip + Vec3::new(2.0, 2.4, 1.0), "przelewanie z dołu na górę", GOLD);
        c.tag_w(wing(14.0, 0.5, true, 1.2), "nad skrzydłem – ku kadłubowi", PALE);
        c.tag_w(wing(20.0, 0.5, false, 1.4), "pod skrzydłem – ku końcówce", PINK);
    }
    c.tag_w(tip + Vec3::new(30.0, 5.0, 0.0), "wir brzegowy", theme::PAPER);
    c.tag_w(Vec3::new(70.0, -8.0, 0.0), "odchylenie strumienia w dół", Color32::from_rgb(96, 165, 250));
    c.tag_w(Vec3::new(110.0, -4.0, v.b0 / 2.0), "warstwa wirowa zwija się w wir", Color32::from_rgb(203, 213, 225));
    let mut i = Info::new(&c.p, 410.0);
    i.head(format!("{} · v ≈ {} km/h · masa 220 t", if v.approach { "podejście do lądowania" } else { "przelot" }, f(v.v * 3.6, 0)), theme::PAPER);
    i.line(format!("cyrkulacja wiru Γ ≈ {} m²/s · rozstaw wirów b₀ = π/4·b ≈ {} m · wiry opadają ok. {} m/s", f(v.gamma, 0), f(v.b0, 1), f(v.sink, 1)), theme::PAPER_2);
    i.line(format!("odchylenie strumienia ε ≈ {}° · CDi = CL²/(π·e·λ) = {} (λ = {}, e = {}) · ok. {}% całego oporu", f(v.eps.to_degrees(), 1), f(v.cdi, 4), f(v.ar, 1), f(v.e, 2), f(v.cdi / (v.cdi + v.cd0) * 100.0, 0)), theme::PAPER_2);
    // wydłużenie λ = b²/S: im dłuższe i smuklejsze skrzydło, tym mniejszy opór indukowany
    let (cl, e, ar) = (v.cl, v.e, v.ar);
    let cdi = move |l: f32| cl * cl / (std::f32::consts::PI * e * l) * 100.0;
    let curve = samples(cdi, 3.0, 30.0);
    let ymax = (cdi(3.0) * 1.05).max(0.5);
    // myśliwiec, Cessna 172, A350-1000, szybowiec
    let pts: [(f32, &str, bool); 4] = [(3.2, "myśliwiec", false), (7.3, "Cessna", false), (ar, "A350", true), (25.0, "szybowiec", false)];
    let marks: Vec<(f32, f32, Color32)> = pts.iter().map(|&(l, _, me)| (l, cdi(l), if me { GREEN } else { SKY })).collect();
    i.draw(130.0, move |p, r| {
        mini_chart(p, r, &[(curve.clone(), ORANGE, 2.2)], (3.0, 30.0), (0.0, ymax), &marks, None, "wydłużenie skrzydła λ = b²/S", "100 × CDi przy tym samym CL");
        let inner = r.shrink2(vec2(6.0, 14.0));
        for (l, n, me) in pts {
            let x = inner.left() + (l - 3.0) / 27.0 * inner.width();
            let y = inner.bottom() - (cdi(l) / ymax).min(1.0) * inner.height();
            // Cessna nad punktem z lewej, A350 pod punktem z prawej – leżą blisko siebie
            let (pos, al) = if me { (pos2(x + 5.0, y + 3.0), egui::Align2::LEFT_TOP) } else if l < 5.0 { (pos2(x + 6.0, y), egui::Align2::LEFT_CENTER) } else { (pos2(x - 3.0, y - 4.0), egui::Align2::RIGHT_BOTTOM) };
            let pos = if l > 20.0 { pos2(x, y - 6.0) } else { pos };
            let al = if l > 20.0 { egui::Align2::CENTER_BOTTOM } else { al };
            p.text(pos, al, n, egui::FontId::proportional(10.5), if me { GREEN } else { theme::PAPER_2 });
        }
    });
    if pr.cam != 3 {
        i.note("Ujęcie „końcówka skrzydła” pokazuje z bliska przelewanie powietrza z dołu na górę i odchyloną siłę nośną.");
    }
    i.note(format!(
        "{} A350-1000 należy do kategorii turbulencji Heavy (RECAT-EU: „Upper Heavy”) – za nim kontrolerzy zachowują odstęp 4–6 NM, zależnie od wielkości kolejnego samolotu.",
        if pr.winglets { "Winglety rozpraszają wir i zmniejszają opór indukowany o kilka procent." } else { "Bez wingletów wir jest bardziej skupiony, a opór indukowany większy (model samolotu zostaje ten sam – zmieniają się obliczenia i wir)." }
    ));
    if pr.follower {
        i.note("Żółty samolot leci w śladzie: wir przechyla go raz w jedną, raz w drugą stronę. Odległość jest tu skrócona – w rzeczywistości przepisy każą trzymać się kilka kilometrów dalej, aż wiry opadną i osłabną.");
    }
    i.show(c.app, "Wiry brzegowe i opór indukowany");
}

/* ======================= plaster skrzydła ======================= */

const BLUE_P: Color32 = Color32::from_rgb(96, 165, 250);
const RED_P: Color32 = Color32::from_rgb(248, 113, 113);

/// Pasek trójkątów między dwiema łamanymi tej samej długości (przekrój profilu: góra i dół), w scenie.
fn cap_strip(c: &Ctx, up: &[Vec3], lo: &[Vec3], z: f32, fill: Color32) {
    let at = |q: &Vec3| c.world.transform_point3(Vec3::new(q.x, q.y, z));
    let mut v = Vec::with_capacity(up.len() * 2);
    for (u, l) in up.iter().zip(lo) {
        v.push((at(u), fill));
        v.push((at(l), fill));
    }
    let n = up.len().min(lo.len()) as u32;
    let mut idx = Vec::with_capacity(n as usize * 6);
    for i in 0..n.saturating_sub(1) {
        let (a, b, c2, d) = (2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 3);
        idx.extend_from_slice(&[a, b, c2, b, d, c2]);
    }
    particles::mesh(&v, &idx);
    let outline: Vec<Vec3> = up.iter().chain(lo.iter().rev()).chain(up.first()).map(|q| at(&Vec3::new(q.x, q.y, z + 0.004))).collect();
    particles::line(&outline, CAP_EDGE, 1.5);
}

/// Pełny przekrój na ściance plastra od strony kamery (żeby było widać kształt profilu, a nie puste wnętrze).
fn slice_cap(c: &Ctx, sec: &wl::Section) {
    cap_strip(c, &sec.up, &sec.lo, wl::SLAB.1 + 0.002, CAP);
}

/// Przekroje części skrzydła z wysuniętą mechanizacją: część stała, spojler, slot i klapa (w położeniu `f`).
fn mech_caps(c: &Ctx, f: f32) {
    let r = wl::SLICE_R;
    let (su, sl) = a350::SLAT_S;
    let run = |s0: f32, s1: f32, up: bool| -> Vec<Vec3> { (0..=16).map(|i| a350::wing_pt(r, s0 + (s1 - s0) * i as f32 / 16.0, up)).collect() };
    let (slat_m, flap_m) = a350::mech_mats(f);
    let z = wl::SLAB.1 + 0.002;
    cap_strip(c, &run(su, 0.64, true), &run(sl, 0.64, false), z, CAP);
    let sp = run(0.64, a350::FLAP_S, true);
    let sp_lo: Vec<Vec3> = sp.iter().map(|q| *q - Vec3::Y * 0.06).collect();
    cap_strip(c, &sp, &sp_lo, z, CAP);
    let mv = |m: Mat4, v: Vec<Vec3>| -> Vec<Vec3> { v.into_iter().map(|q| m.transform_point3(q)).collect() };
    cap_strip(c, &mv(slat_m, run(0.0, su, true)), &mv(slat_m, run(0.0, sl, false)), z, CAP);
    cap_strip(c, &mv(flap_m, run(a350::FLAP_S, 1.0, true)), &mv(flap_m, run(a350::FLAP_S, 1.0, false)), z, CAP);
}

/// Przekroje na stacjach wzdłuż większego wycinka (widok 3D): przesunięcie wg skosu i wzniosu, skala cięciwy.
fn stations() -> Rc<Vec<(f32, wl::Station)>> {
    cached("stacje", 0, || {
        let (z0, z1) = (wl::PIECE_Z0 - 1.5, wl::SLAB.1 + 1.5);
        (0..=40).map(|i| {
            let z = z0 + (z1 - z0) * i as f32 / 40.0;
            (z, wl::station(z))
        }).collect()
    })
}

fn station_at(tab: &[(f32, wl::Station)], z: f32) -> wl::Station {
    let i = tab.partition_point(|s| s.0 < z).clamp(1, tab.len() - 1);
    let (a, b) = (&tab[i - 1], &tab[i]);
    let t = ((z - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    wl::Station { d: a.1.d.lerp(b.1.d, t), k: a.1.k + (b.1.k - a.1.k) * t }
}

/// Punkt świata narysowany przy plastrze przeniesiony na stację `z` wycinka (samolot pochylony – przesunięcie
/// stacji obraca się razem z nim).
fn to_station(c: &Ctx, st: &wl::Station, p: Vec3, z: f32) -> Vec3 {
    let pv = c.world.transform_point3(wl::section().pivot);
    let q = pv + c.world.transform_vector3(st.d) + (p - pv) * st.k;
    Vec3::new(q.x, q.y, z)
}

/// Smugi cząstek opływu (cząstki w układzie profilu, płaszczyzny po obu stronach plastra; w widoku 3D – na
/// całej szerokości wycinka, każda na przekroju swojej stacji).
fn particle_flow(c: &Ctx, m: &wl::Map, flow: &wl::Flow, col: Color32, wide: bool) {
    let fade = |p: &particles::Mote| ((p.x - wl::FX0) / 0.5).min((wl::FX1 + 0.6 - p.x) / 0.8).clamp(0.0, 1.0);
    if wide {
        let tab = stations();
        let pv = c.world.transform_point3(wl::section().pivot);
        flow.ps.draw(
            |p, (x, y)| {
                let st = station_at(&tab, p.z);
                let q = pv + c.world.transform_vector3(st.d) + (m.scene(x, y, p.z) - pv) * st.k;
                Vec3::new(q.x, q.y, p.z)
            },
            col,
            2.2,
            fade,
        );
    } else {
        flow.ps.draw(|p, (x, y)| m.scene(x, y, p.z), col, 2.4, fade);
    }
}

/// Pole ciśnienia za plastrem (w widoku 3D – przed ścianką wycinka, bez wnętrza przekroju): niebieskie –
/// podciśnienie, czerwone – nadciśnienie. Liczone raz dla danego kąta natarcia.
fn pressure_field(c: &Ctx, m: &wl::Map, af: &wl::Airfoil, alpha: f32, wide: bool) {
    let sec_poly: Vec<(f32, f32)> = if wide {
        let sec = wl::section();
        sec.up.iter().chain(sec.lo.iter().rev()).map(|q| {
            let w = c.world.transform_point3(*q);
            (w.x, w.y)
        }).collect()
    } else {
        Vec::new()
    };
    let mesh = cached("ciśnienie", key(&[alpha, wide as u8 as f32]), || {
        let g = af.gamma(alpha);
        let (gw, gh) = (80usize, 40usize);
        let (y0, y1) = (-2.0f32, 2.0f32);
        let z = if wide { wl::SLAB.1 + 0.03 } else { wl::SLAB.0 - 0.12 };
        let xs = |i: usize| wl::FX0 + i as f32 / gw as f32 * (wl::FX1 - wl::FX0);
        let ys = |j: usize| y1 - j as f32 / gh as f32 * (y1 - y0);
        let mut v: Vec<(Vec3, Color32)> = Vec::new();
        let mut idx: Vec<u32> = Vec::new();
        for j in 0..gh {
            for i in 0..gw {
                let (x, y) = ((xs(i) + xs(i + 1)) / 2.0, (ys(j) + ys(j + 1)) / 2.0);
                let w = m.scene(x, y, z);
                if wide && crate::tl::inside(&sec_poly, w.x, w.y) {
                    continue;
                }
                // komórki wewnątrz profilu obliczeniowego, a poza prawdziwym przekrojem: kolor tuż przy powierzchni
                let sgn = if y > 0.1 { 1.0 } else { -1.0 };
                let Some((u, vv)) = (0..10).find_map(|k| af.world_vel(x, y + sgn * 0.06 * k as f32, alpha, g)) else { continue };
                let cp = 1.0 - (u * u + vv * vv);
                let edge = (i as f32 / 10.0).min((gw - i) as f32 / 10.0).min(j as f32 / 6.0).min((gh - j) as f32 / 6.0).min(1.0);
                let col = if cp < 0.0 { Color32::from_rgba_unmultiplied(40, 120, 255, ((-cp / 1.6).min(1.0) * 150.0 * edge) as u8) } else { Color32::from_rgba_unmultiplied(255, 90, 60, ((cp / 0.9).min(1.0) * 150.0 * edge) as u8) };
                let k = v.len() as u32;
                for (a, b) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)] {
                    v.push((m.scene(xs(a), ys(b), z), col));
                }
                idx.extend_from_slice(&[k, k + 1, k + 2, k, k + 2, k + 3]);
            }
        }
        (v, idx)
    });
    particles::mesh(&mesh.0, &mesh.1);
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
    let _o = particles::occlude();
    let wide = pr.dim;
    if mode == M::Flaps {
        flaps(c, pr, wide);
        return;
    }
    let sec = wl::section();
    let m = wl::Map::new();
    let af = wl::foil();
    let a_deg = pr.alpha;
    let alpha = a_deg.to_radians();
    let p0 = m.p;
    let z1 = wl::SLAB.1 + 0.04;
    if mode == M::Flow && pr.pressure {
        pressure_field(c, &m, &af, alpha, wide);
    }
    slice_cap(c, &sec);
    let flow = &c.app.tl.flow;
    match mode {
        M::Profile => {
            particle_flow(c, &m, flow, PALE, wide);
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
            // wygięcie profilu A350: największa odległość linii szkieletowej od cięciwy
            let d = (sec.te - sec.le) / sec.c;
            let nrm = Vec3::new(-d.y, d.x, 0.0);
            let camb = sec.up.iter().zip(&sec.lo).map(|(u, l)| ((*u + *l) / 2.0 - sec.le).dot(nrm) / sec.c).fold(0.0f32, f32::max);
            // profil NACA o tej samej cięciwie nałożony na przekrój (krawędzie natarcia i spływu wspólne)
            let naca = pr.profile.checked_sub(1).map(|k| &wl::NACA[k]);
            if let Some(n) = naca {
                let (up, lo, cam) = n.shape(60);
                let q = |(x, y): (f32, f32)| at(sec.le + d * x * sec.c + nrm * y * sec.c) + Vec3::Z * 0.02;
                let outline: Vec<Pos2> = up.iter().chain(lo.iter().rev()).filter_map(|p| c.pr(q(*p))).collect();
                let ncol = Color32::from_rgb(253, 224, 71);
                c.p.add(Shape::closed_line(outline, Stroke::new(2.5_f32, ncol)));
                let cl: Vec<Pos2> = cam.iter().filter_map(|p| c.pr(q(*p))).collect();
                c.p.add(Shape::dashed_line(&cl, Stroke::new(1.5_f32, ncol.gamma_multiply(0.8)), 6.0, 4.0));
                if pr.labels {
                    // pod profilem, między krawędzią natarcia a cięciwą (nad profilem są już podpisy grubości)
                    c.tag(q((0.3, -0.42)), n.name, ncol);
                }
            }
            let mut i = Info::new(&c.p, 390.0);
            i.head("Przekrój prawdziwego skrzydła", theme::PAPER);
            i.line(format!("Cienki plaster lewego skrzydła, {} m od osi kadłuba. Cięciwa ma tu {} m, grubość ok. {}% cięciwy. To profil nadkrytyczny: płaski z wierzchu, z wybrzuszonym spodem przy krawędzi spływu – opóźnia powstawanie fali uderzeniowej przy prędkości bliskiej dźwięku.", f(wl::SLICE_R, 1), f(sec.c, 1), f(t * 100.0, 0)), theme::PAPER_2);
            if let Some(n) = naca {
                i.head(n.name, Color32::from_rgb(253, 224, 71));
                i.line(n.note, theme::PAPER_2);
                i.line(format!("grubość: A350 {}% · NACA {}% cięciwy", f(t * 100.0, 0), f(n.t * 100.0, 0)), theme::PAPER_2);
                i.line(format!("wygięcie: A350 ok. {}% · NACA {}% cięciwy", f(camb * 100.0, 1), f(n.m * 100.0, 0)), theme::PAPER_2);
                i.line(format!("przy α = {}°: CL A350 ≈ {} · NACA ≈ {} (siła nośna zeruje się przy α = {}°)", f(a_deg, 0), f(wl::cl_of(a_deg), 2), f(n.cl(a_deg), 2), f(n.alpha0(), 1)), theme::PAPER_2);
            }
            i.note("Kąt natarcia α to kąt między cięciwą a napływem powietrza – tu cały samolot unosi nos, a powietrze płynie poziomo.");
            i.show(c.app, "Budowa profilu");
        }
        M::Flow => {
            if pr.time_lines {
                // linie czasu: odcinki między sąsiednimi punktami (przerwane tam, gdzie profil je rozdzielił)
                for l in &flow.lines {
                    let mut run: Vec<Vec3> = Vec::new();
                    let flush = |run: &mut Vec<Vec3>| {
                        particles::line(run, YELLOW, 2.0);
                        run.clear();
                    };
                    for w in l.windows(2) {
                        match (w[0], w[1]) {
                            (Some(a), Some(b)) if (a.0 - b.0).hypot(a.1 - b.1) <= 0.6 => {
                                if run.is_empty() {
                                    run.push(m.scene(a.0, a.1, z1));
                                }
                                run.push(m.scene(b.0, b.1, z1));
                            }
                            _ => flush(&mut run),
                        }
                    }
                    flush(&mut run);
                }
            } else {
                particle_flow(c, &m, flow, Color32::from_rgb(226, 240, 255), wide);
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
            particle_flow(c, &m, flow, Color32::from_rgb(95, 143, 181), wide);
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
            let paths = cached("przeciągnięcie", key(&[a_deg]), || -> Vec<Vec<Vec3>> { ys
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
                .collect() });
            if wide {
                // większy wycinek: te same linie na stacjach wzdłuż całego wycinka
                let tab = stations();
                let mut spread = Vec::new();
                for s in 0..8 {
                    let z = wl::PIECE_Z0 - 1.0 + (wl::SLAB.1 + 1.0 - (wl::PIECE_Z0 - 1.0)) * s as f32 / 7.0;
                    let st = station_at(&tab, z);
                    for (k, p) in paths.iter().enumerate() {
                        if k % 2 == s % 2 {
                            spread.push(p.iter().map(|q| to_station(c, &st, *q, z)).collect::<Vec<_>>());
                        }
                    }
                }
                streaks(c, &spread, 520, PALE, 7.0, 2.2, 1.8, false);
            } else {
                streaks(c, &paths, 170, PALE, 7.0, 2.2, 2.0, false);
            }
            let ne = if sep > 0.05 { (2.0 + sep * 5.0).round() as usize } else { 0 };
            let t = c.app.time as f32;
            for k in 0..ne {
                let u = (k as f32 + (t * 0.5).fract()) / ne.max(1) as f32;
                let ex = sx + u * (4.2 - sx);
                let ey = sy + bubble * 0.5 * (u * 3.0).min(1.0) - u * 0.3;
                let rr = (0.15 + 0.35 * sep * (u * 2.0).min(1.0)) * m.k;
                let ctr = m.scene(ex, ey, z1 + 0.08);
                let rot = -t * 4.5 - k as f32 * 0.7;
                let ring: Vec<Vec3> = (0..22).map(|i| {
                    let a = i as f32 / 21.0 * std::f32::consts::PI * 1.6 + rot;
                    ctr + Vec3::new(a.cos() * rr, a.sin() * rr, 0.0)
                }).collect();
                particles::line(&ring, ORANGE.gamma_multiply(0.8), 2.0);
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

/* ======================= klapy i sloty w przekroju ======================= */

/// Strumienie przez szczeliny slotu i klapy (układ samolotu, przy plastrze), wir w zatoce slotu i ślady za
/// slotem i klapą – dla położenia klap `f`.
struct Jets {
    slat: Vec<Vec<Vec3>>,
    flap: Vec<Vec<Vec3>>,
    speeds: Vec<Vec<f32>>,
    cove: Vec<Vec<Vec3>>,
    wake: Vec<Vec<Vec3>>,
}

fn jets(f: f32) -> Jets {
    let r = wl::SLICE_R;
    let at = |s: f32, up: bool| a350::wing_pt(r, s.clamp(0.0, 1.0), up);
    let off = |p: Vec3, dx: f32, dy: f32, z: f32| Vec3::new(p.x + dx, p.y + dy, z);
    let (slat_m, flap_m) = a350::mech_mats(f);
    let (z0, z1) = wl::SLAB;
    // warstwa smug z obu stron plastra (6 torów), każdy minimalnie przesunięty – czyta się jak cienki strumień
    let zs = [z1 + 0.06, z0 - 0.06, z1 + 0.2, z0 - 0.2, z1 + 0.36, z0 - 0.36];
    let flap_deg = 32.0 * f;
    let mut j = Jets { slat: Vec::new(), flap: Vec::new(), speeds: Vec::new(), cove: Vec::new(), wake: Vec::new() };
    let te = (at(1.0, true) + at(1.0, false)) / 2.0;
    if f > 0.02 {
        // slot: powietrze spod krawędzi natarcia przez szczelinę między tylną krawędzią slotu a noskiem skrzydła
        // i dalej wzdłuż górnej powierzchni
        let s_te = slat_m.transform_point3(at(0.11, true));
        let s_low = slat_m.transform_point3(at(0.05, false));
        let gap = s_te.lerp(at(0.09, false), 0.5);
        let s_nose = slat_m.transform_point3(at(0.0, true));
        for (k, &z) in zs.iter().enumerate() {
            let d = (k % 3) as f32 * 0.035;
            j.slat.push(spline(&[off(s_nose, -1.1, -0.42 - d, z), off(s_nose, -0.15, -0.2 - d * 0.6, z), off(s_low, 0.05, -0.1 - d * 0.4, z), Vec3::new(gap.x, gap.y - d * 0.2, z), off(at(0.2, true), 0.0, 0.05 + d * 0.5, z), off(at(0.45, true), 0.0, 0.09 + d, z), off(at(0.75, true), 0.0, 0.14 + d * 1.4, z)], 60));
        }
        // klapa: pod spodem skrzydła do tyłu, w szczelinie w górę między krawędzią spoilera a noskiem klapy,
        // potem po górnej powierzchni klapy i za nią w dół
        let main_te = at(a350::FLAP_S, true);
        let f_nose = flap_m.transform_point3(at(0.79, false));
        let f_te = flap_m.transform_point3(te);
        let f_mid = f_nose.lerp(f_te, 0.45);
        for (k, &z) in zs.iter().enumerate() {
            let d = (k % 3) as f32 * 0.03;
            let mid = main_te.lerp(f_nose, 0.5);
            j.flap.push(spline(&[off(at(0.5, false), 0.0, -0.16 - d, z), off(at(0.7, false), 0.0, -0.12 - d * 0.6, z), Vec3::new(mid.x, mid.y, z), off(f_mid, 0.0, 0.1 + d * 0.5, z), off(f_te, 0.25, 0.06 + d, z), off(f_te, 2.0, -0.7 - flap_deg * 0.022 + d, z)], 60));
        }
        // w szczelinie powietrze przyspiesza, dalej wzdłuż powierzchni nieco zwalnia
        let sp: Vec<f32> = (0..60).map(|i| {
            let t = i as f32 / 59.0;
            0.9 + 0.9 * (-((t - 0.45) * (t - 0.45)) / 0.02).exp() + 0.3 * t
        }).collect();
        j.speeds = vec![sp; 12];
        // wir w zatoce slotu i ślady za slotem i klapą
        let cc = s_low.lerp(s_te, 0.5);
        for z in [z1 + 0.06, z0 - 0.06, z1 + 0.25] {
            j.cove.push((0..73).map(|i| {
                let t = i as f32 / 72.0 * std::f32::consts::PI * 6.0;
                Vec3::new(cc.x + 0.06 + 0.15 * t.cos(), cc.y + 0.02 + 0.1 * t.sin(), z)
            }).collect());
        }
        for z in [z1 + 0.1, z0 - 0.1] {
            j.wake.push(spline(&[Vec3::new(s_te.x, s_te.y, z), off(at(0.3, true), 0.0, 0.28, z), off(at(0.6, true), 0.0, 0.42, z), off(at(0.95, true), 0.0, 0.55, z), off(te, 2.0, 0.3, z)], 40));
            let m = main_te.lerp(f_te, 0.5);
            j.wake.push(spline(&[off(main_te, 0.0, 0.04, z), Vec3::new(m.x, m.y + 0.3, z), off(f_te, 0.3, 0.3, z), off(f_te, 2.2, -0.25 - flap_deg * 0.01, z)], 40));
        }
    }
    j
}

fn flaps(c: &Ctx, pr: &Params, wide: bool) {
    let cfg = &wl::CONFIGS[pr.cfg];
    // położenie mechanizacji dojeżdża płynnie (symulacja zakładki) – przekroje i strumienie jadą razem z nią
    let fl = c.app.tl.pose.flaps;
    let sec = wl::section();
    let alpha = 3f32.to_radians();
    let z1 = wl::SLAB.1;
    mech_caps(c, fl);
    // opływ całego profilu: im bardziej wysunięta mechanizacja, tym większe wygięcie i mocniejsze odchylenie w dół
    let outer = cached("klapy – opływ", pr.cfg as u64, || {
        let af = cfg.foil();
        let m = wl::Map::with(&af);
        let ys: Vec<f32> = (0..16).map(|i| -1.9 + 3.9 * i as f32 / 15.0).collect();
        let (z0, z1) = wl::SLAB;
        let zs = [z1 + 0.08, z0 - 0.08, z1 + 0.35, z0 - 0.35, z1 + 0.65, z0 - 0.65];
        let lines = wl::stream_lines(&af, alpha, af.gamma(alpha), &ys);
        let paths: Vec<Vec<Vec3>> = lines.iter().enumerate().map(|(i, (p, _))| p.iter().map(|&(x, y)| m.scene(x, y, zs[i % 6])).collect()).collect();
        let speeds: Vec<Vec<f32>> = lines.into_iter().map(|(_, s)| s).collect();
        (paths, speeds)
    });
    let jt = cached("klapy – szczeliny", key(&[(fl * 200.0).round()]), || jets((fl * 200.0).round() / 200.0));
    let slat_at = |z: f32| z > 11.9 && z < 29.8;
    let flap_at = |z: f32| (z > 3.4 && z < 10.25) || (z > 11.0 && z < 21.6);
    if wide {
        // większy wycinek: opływ i strumienie powtórzone na stacjach wzdłuż wycinka; strumień przez szczelinę
        // tylko tam, gdzie na danej stacji jest slot albo klapa
        let tab = stations();
        let (mut op, mut os, mut jp) = (Vec::new(), Vec::new(), Vec::new());
        for k in 0..8 {
            let z = wl::PIECE_Z0 - 1.0 + (wl::SLAB.1 + 1.0 - (wl::PIECE_Z0 - 1.0)) * k as f32 / 7.0;
            let st = station_at(&tab, z);
            for (i, p) in outer.0.iter().enumerate() {
                if i % 2 == k % 2 {
                    op.push(p.iter().map(|q| to_station(c, &st, *q, z)).collect::<Vec<_>>());
                    os.push(outer.1[i].clone());
                }
            }
            let pv = sec.pivot;
            let map = |q: &Vec3| {
                let w = pv + st.d + (*q - pv) * st.k;
                Vec3::new(w.x, w.y, z + (q.z - z1) * 0.3)
            };
            if slat_at(z) {
                jp.extend(jt.slat.iter().map(|p| p.iter().map(map).collect::<Vec<_>>()));
            }
            if flap_at(z) {
                jp.extend(jt.flap.iter().map(|p| p.iter().map(map).collect::<Vec<_>>()));
            }
        }
        streaks_v(c, &op, &os, 560, PALE, 7.0, 2.4, 2.0, false);
        if !jp.is_empty() {
            streaks(c, &jp, 260, JET, 10.0, 1.6, 1.8, true);
        }
    } else {
        streaks_v(c, &outer.0, &outer.1, 200, PALE, 7.0, 2.4, 2.2, false);
        let jets_all: Vec<Vec<Vec3>> = jt.slat.iter().chain(&jt.flap).cloned().collect();
        if !jets_all.is_empty() {
            streaks_v(c, &jets_all, &jt.speeds, 110, JET, 8.0, 1.4, 2.0, true);
        }
        if !jt.cove.is_empty() {
            streaks(c, &jt.cove, 24, ORANGE, 1.6, 0.35, 1.4, true);
        }
        if !jt.wake.is_empty() {
            streaks(c, &jt.wake, 40, Color32::from_rgba_unmultiplied(229, 231, 235, 150), 8.0, 1.4, 1.4, true);
        }
    }
    if fl > 0.05 {
        c.tag(Vec3::new(sec.le.x - 0.8, sec.le.y - 1.8, z1), "slot – wysunięty", SKY);
        c.tag(Vec3::new(sec.te.x + 0.8, sec.te.y - 2.4, z1), &format!("klapa – {}°", f(32.0 * fl, 0)), PINK);
    }
    if pr.cfg > 0 && fl > 0.05 {
        c.tag(Vec3::new(sec.le.x + 1.2, sec.le.y + 1.4, z1), "strumień przez szczelinę", JET);
    }
    // kokpit: dźwignia klap ustawiona (ekran F/CTL pokazuje CONF), dźwignie ciągu – tryb ciągu
    let (thr, n1) = cfg.thr;
    let ec = ecam::Ecam {
        thr_mode: Some((thr, n1)),
        n1: (n1 * 0.95, n1 * 0.95),
        egt: (520.0 + 4.0 * n1, 520.0 + 4.0 * n1),
        page: Some(ecam::SdPage::Fctl(ecam::Fctl {
            sp_l: [0.0; 7],
            sp_r: [0.0; 7],
            ail_l: 0.0,
            ail_r: 0.0,
            elev: 0.0,
            rudder: 0.0,
            pitch_trim: 2.2,
            slat: fl.min(1.0),
            flap: fl,
            conf: Some(cfg.conf),
        })),
        tat: 14.0,
        sat: 12.0,
        isa: -3.0,
        flt: "01:12".into(),
        gw: Some(245000.0),
        gwcg: Some(26.5),
        fob: Some(21000.0),
        time: c.app.time as f32,
        ..Default::default()
    };
    super::ckview::put_ecam(c.app, ec);
    let vs = cfg.vs();
    let pf = super::tl_ui::pfd_of(c.app, (vs * 1.3 * 1.944).max(130.0), if pr.cfg == 0 { 12000.0 } else { 2500.0 }, 0.0, 0.0);
    super::ckview::put_pfd(c.app, pf);
    let mut i = Info::new(&c.p, 390.0);
    i.head(format!("{} · CONF {}", cfg.name, cfg.conf), theme::PAPER);
    let sel = pr.cfg;
    let curves: Vec<(Vec<(f32, f32)>, Color32, f32)> = wl::CONFIGS
        .iter()
        .enumerate()
        .map(|(k, cf)| (samples(|a| cf.cl(a), -6.0, 22.0), if k == sel { GREEN } else { Color32::from_white_alpha(60) }, if k == sel { 2.5 } else { 1.2 }))
        .collect();
    i.draw(130.0, move |p, r| mini_chart(p, r, &curves, (-6.0, 22.0), (-0.4, 3.1), &[], None, "kąt natarcia α (°)", "CL(α) dla wszystkich konfiguracji (zielona – wybrana)"));
    i.line(format!("CL max ≈ {} · prędkość przeciągnięcia przy {} t ≈ {} km/h", f(cfg.cl_max(), 2), f(wl::MLW / 1000.0, 0), f(vs * 3.6, 0)), theme::PAPER);
    i.note(cfg.note);
    if wide {
        i.note("Widok 3D: ten sam opływ na kilku przekrojach wycinka. Żółte strumienie płyną tylko tam, gdzie na danym przekroju jest slot albo klapa.");
    }
    i.show(c.app, "Klapy i sloty");
}

/* ======================= lotki i przechylanie ======================= */

pub(crate) fn roll(c: &Ctx, pr: &Params) {
    let _o = particles::occlude();
    let sim = &c.app.tl;
    let (bank, rate, ail) = (sim.b, sim.p, sim.da);
    ambient(c, 0.5, 110);
    // strugi nad lotkami: za opuszczoną lotką strumień schodzi mocniej w dół, za uniesioną – słabiej
    let paths = cached("lotki", key(&[(ail * 50.0).round()]), || {
        let mut out = Vec::new();
        for sd in [1.0f32, -1.0] {
            // przechylanie w prawo (ail > 0): lewa lotka w dół, prawa w górę
            let defl = ail * sd;
            let m = Vec3::new(1.0, 1.0, sd);
            for r in [22.5f32, 24.5, 26.5, 28.5] {
                let ch = a350::wing_pt(r, 1.0, true).x - a350::wing_pt(r, 0.0, true).x;
                for (up, off) in [(true, 0.12f32), (false, 0.12)] {
                    out.push((0..22).map(|i| {
                        let s = -0.25 + i as f32 / 21.0 * 1.75;
                        let base = wing(r, s.clamp(0.0, 1.0), up, off) + Vec3::X * (s.min(0.0) + (s - 1.0).max(0.0)) * ch;
                        let bend = (s - 0.75).max(0.0) * ch * (0.12 + 0.5 * defl);
                        (base - Vec3::Y * bend) * m
                    }).collect::<Vec<Vec3>>());
                }
            }
        }
        out
    });
    streaks(c, &paths, 200, PALE, 22.0, 3.0, 1.8, true);
    // siła nośna na obu skrzydłach: większa tam, gdzie lotka w dół
    let d = 0.28 * ail;
    for (z, k, name) in [(17.0f32, 1.0 + d, "lewe skrzydło"), (-17.0, 1.0 - d, "prawe skrzydło")] {
        let base = a350::wing_pt(17.0, 0.4, true) * Vec3::new(1.0, 1.0, z.signum()) + Vec3::Y * 0.4;
        let l = 7.0 * k;
        c.arrow(base, Vec3::Y * l, GREEN, 4.0);
        c.tag(base + Vec3::Y * (l + 1.2), &format!("{name}: {}% siły nośnej", f(50.0 * k, 0)), GREEN);
    }
    // obrót wokół osi podłużnej: łuk ze strzałką za ogonem
    if rate.abs() > 0.4 {
        let cg = c.world.transform_point3(CG);
        let ax = Vec3::new(42.0, 0.0, 0.0);
        let r = 9.0;
        let sgn = -rate.signum();
        let arc: Vec<Pos2> = (0..28).filter_map(|k| {
            let a = std::f32::consts::FRAC_PI_2 + sgn * (k as f32 / 27.0) * 1.4;
            c.pw(cg + ax + Vec3::new(0.0, a.sin() * r, a.cos() * r))
        }).collect();
        if arc.len() > 3 {
            let (a, b) = (arc[arc.len() - 3], arc[arc.len() - 1]);
            c.p.add(Shape::line(arc, Stroke::new(3.0_f32, ORANGE)));
            c.arrow2(a, b, ORANGE, 3.0);
        }
        c.tag_w(cg + ax + Vec3::new(0.0, r + 2.0, 0.0), &format!("przechylanie {} °/s", f(rate.abs(), 1)), ORANGE);
    }
    // kokpit: PFD (przechylenie, wskaźnik prędkości przechylania) i ND (kurs zmienia się w zakręcie)
    let hdg = sim.hdg;
    let pf = pfd::Pfd {
        pitch: 2.5,
        bank,
        ias: 250.0,
        ias_target: Some(250.0),
        mach: Some(0.56),
        vmax: Some(340.0),
        vls: Some(205.0),
        track: Some(hdg),
        alt: 12000.0,
        alt_sel: Some(12000.0),
        vs: 0.0,
        heading: hdg,
        fma: ["SPEED", "ALT", "", "", "1FD2\nA/THR"],
        time: c.app.time as f32,
        ..Default::default()
    };
    super::ckview::put_pfd(c.app, pf);
    let n = nd::Nd { base_hdg: hdg, range: 20.0, gs: 260.0, tas: 270.0, wind: (0.0, 0.0), target: "HDG", ac: crate::radar::Ac { x: 0.0, y: 0.0, hdg: 0.0, alt: 12000.0 }, ..Default::default() };
    super::ckview::put_nd(c.app, n, false);
    let ec = ecam::Ecam {
        thr_mode: Some(("SPEED", 62.0)),
        n1: (62.0, 62.0),
        egt: (610.0, 612.0),
        page: Some(ecam::SdPage::Fctl(ecam::Fctl {
            sp_l: std::array::from_fn(|k| if k >= 2 { (-ail).max(0.0) * 25.0 } else { 0.0 }),
            sp_r: std::array::from_fn(|k| if k >= 2 { ail.max(0.0) * 25.0 } else { 0.0 }),
            ail_l: -25.0 * ail,
            ail_r: 25.0 * ail,
            elev: 0.0,
            rudder: 0.0,
            pitch_trim: 2.2,
            slat: 0.0,
            flap: 0.0,
            conf: Some("CONF 0"),
        })),
        tat: -2.0,
        sat: -9.0,
        isa: 0.0,
        flt: "00:41".into(),
        gw: Some(250000.0),
        gwcg: Some(28.0),
        fob: Some(60000.0),
        time: c.app.time as f32,
        ..Default::default()
    };
    super::ckview::put_ecam(c.app, ec);
    let mut i = Info::new(&c.p, 400.0);
    let side = if pr.stick > 0.05 { "w prawo" } else if pr.stick < -0.05 { "w lewo" } else { "w środku" };
    i.head(format!("sidestick {side} · przechylenie φ = {}° · {} °/s", f(bank.abs(), 0), f(rate.abs(), 1)), theme::PAPER);
    i.line(format!("lotka lewa {} {}°, prawa {} {}°", if ail >= 0.0 { "w dół" } else { "w górę" }, f((25.0 * ail).abs(), 0), if ail >= 0.0 { "w górę" } else { "w dół" }, f((25.0 * ail).abs(), 0)), theme::PAPER_2);
    let frac = (bank.abs() / 67.0).min(1.0);
    let bar_c = if bank.abs() <= 33.0 { GREEN } else { ORANGE };
    i.draw(10.0, move |p, r| {
        p.rect_filled(r, 4.0, Color32::from_white_alpha(25));
        p.rect_filled(Rect::from_min_size(r.min, vec2(r.width() * frac, r.height())), 4.0, bar_c);
        let x33 = r.left() + r.width() * 33.0 / 67.0;
        p.line_segment([pos2(x33, r.top() - 2.0), pos2(x33, r.bottom() + 2.0)], Stroke::new(1.5_f32, theme::PAPER));
    });
    i.note(if pr.stick.abs() < 0.05 && bank.abs() > 33.5 {
        "Sidestick puszczony powyżej 33° – komputer sam zmniejsza przechylenie do 33°."
    } else if pr.stick.abs() < 0.05 {
        "Sidestick puszczony: samolot trzyma przechylenie (do 33°), nie wraca sam do poziomu – tak działa A350."
    } else if bank.abs() >= 66.5 {
        "Granica 67° – dalej komputer sterowania lotem nie pozwoli przechylić samolotu."
    } else {
        "Sidestick zadaje prędkość przechylania – im dalej w bok, tym szybciej (najwyżej ok. 15°/s)."
    });
    i.show(c.app, "Lotki i przechylanie");
}
