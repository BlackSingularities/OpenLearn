//! Nakładka modułu „Kadłub i kabina”: przewody etapów (bieżący jasny, wcześniejsze przygaszone), urządzenia
//! podpisane w każdym etapie, efekty w 3D (dym, gaz gaśniczy, mgiełka z masztu, kontener w drodze), ramki
//! z liczbami i wykresami w panelu bocznym (profil ciśnienia, dekompresja, woda, stężenie gazu, plan
//! załadunku i środek ciężkości), ekran ECAM i opis etapu.

use eframe::egui::{self, pos2, vec2, Align2, Color32, Painter, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use super::cockpit::{col, ecam};
use super::engine_ui::txt;
use super::particles;
use super::theme;
use super::tl_ui::{f, Ctx, Info};
use crate::app::App;
use crate::fus::{self, FusMode};
use crate::model::a350;
use crate::cy::{self, N_CAN};
use crate::model::cabin::{AFT_SLOTS, CARGO_DOORS, FLOOR, FWD_HOLD_X, FWD_SLOTS, HOLD_FLOOR, WASTE_X, WATER_X};
use crate::story;

const CYAN: Color32 = Color32::from_rgb(34, 211, 238);
const GREY: Color32 = Color32::from_rgb(148, 163, 184);
const AMBER: Color32 = Color32::from_rgb(245, 158, 11);
const RED: Color32 = Color32::from_rgb(239, 68, 68);
const GREEN: Color32 = Color32::from_rgb(34, 197, 94);
const PALE: Color32 = Color32::from_rgb(224, 242, 254);
/// Strop ładowni (pod belkami podłogi kabiny).
const HOLD_TOP: f32 = -1.42;

pub fn draw(app: &App, ui: &egui::Ui) {
    let Some(story::Story::Fus(mode)) = app.tab().story else { return };
    let _o = particles::occlude();
    let run = app.target.on(crate::lesson::EP::Run);
    let t = if run { app.story_t } else { -1.0 };
    let stages = fus::stages(mode);
    let stage = story::stage_at(stages, t);
    let c = Ctx { app, p: ui.painter().with_clip_rect(app.scene.rect), world: app.scene.nodes[a350::node::STATIC as usize] };
    // przewody etapów
    for (st, path, cl) in fus::flows(mode) {
        let s = st as i32;
        if stage < 0 || s > stage {
            continue;
        }
        let all = stage >= stages.len() as i32;
        let color = Color32::from_rgb(cl[0], cl[1], cl[2]);
        particles::pipe(c.world, &path, color, all || s == stage, 7.0, app.time as f32);
        // przewód bieżącego etapu widać też przez skrzydło, podłogę czy kontenery – słabiej, „na prześwietleniu”
        // (nie w czasie przelotu kamery do kokpitu – rury nie mogą prześwitywać przez nos i szyby)
        if s == stage && !app.dir.in_ck && app.dir.fly.is_none() {
            let _x = particles::xray();
            particles::pipe(c.world, &path, color.gamma_multiply(0.7), false, 7.0, app.time as f32);
        }
    }
    // czas od początku bieżącego etapu
    let ts = if stage >= 0 && (stage as usize) < stages.len() { t - story::start(stages, stage as usize) } else { 0.0 };
    match mode {
        FusMode::Press => press(&c, t, stage),
        FusMode::Decomp => decomp(&c, t),
        FusMode::Water => water(&c, t, stage, ts),
        FusMode::Fire => fire(&c, t, stage, ts),
        FusMode::Cargo => cargo(&c, t, stage),
    }
    super::elec_ui::caption(&c.p, app.scene.rect, stages, stage);
}

/* ======================= wspólne ======================= */

/// Ile pikseli ma metr w punkcie `q` (układ samolotu) – plamki dymu i znaczniki w skali sceny.
fn ppm(c: &Ctx, q: Vec3) -> f32 {
    match (c.pr(q), c.pr(q + Vec3::Y)) {
        (Some(a), Some(b)) => (a - b).length().max(0.5),
        _ => 0.0,
    }
}

/// Okrągła plamka w scenie (punkt w układzie samolotu, średnica w metrach).
fn blob(c: &Ctx, q: Vec3, d: f32, col: Color32, a: f32) {
    let w = c.world.transform_point3(q);
    let px = ppm(c, q) * d;
    if px > 0.5 && a > 0.01 {
        particles::ribbon(&[w, w + Vec3::new(0.001, 0.0, 0.0)], col, px / 1.24, a);
    }
}

/// Plamka zwrócona do kamery (dym, płomień, lampka) – miękki krążek rysowany jak bryła, więc widoczny także
/// przy wyłączonych cząsteczkach; `r` – promień w metrach.
fn puff(c: &Ctx, q: Vec3, r: f32, col: Color32, a: f32) {
    if a <= 0.01 || r <= 0.0 {
        return;
    }
    let w = c.world.transform_point3(q);
    let r = r * c.world.transform_vector3(Vec3::X).length();
    let d = (c.app.scene.cam.eye() - w).normalize_or_zero();
    let up0 = if d.y.abs() > 0.95 { Vec3::X } else { Vec3::Y };
    let rt = d.cross(up0).normalize_or_zero();
    let up = rt.cross(d);
    let [cr, cg, cb, _] = col.to_srgba_unmultiplied();
    let mid = Color32::from_rgba_unmultiplied(cr, cg, cb, (a.min(1.0) * 255.0) as u8);
    let edge = Color32::from_rgba_unmultiplied(cr, cg, cb, 0);
    let half = Color32::from_rgba_unmultiplied(cr, cg, cb, (a.min(1.0) * 140.0) as u8);
    // środek, pierścień w połowie promienia, brzeg
    let n = 10u32;
    let mut verts = vec![(w, mid)];
    for k in 0..n {
        let t = k as f32 / n as f32 * std::f32::consts::TAU;
        let o = rt * t.cos() + up * t.sin();
        verts.push((w + o * r * 0.5, half));
    }
    for k in 0..n {
        let t = k as f32 / n as f32 * std::f32::consts::TAU;
        let o = rt * t.cos() + up * t.sin();
        verts.push((w + o * r, edge));
    }
    let mut idx = Vec::with_capacity(n as usize * 9);
    for k in 0..n {
        let j = (k + 1) % n;
        idx.extend([0, 1 + k, 1 + j]);
        idx.extend([1 + k, 1 + n + k, 1 + n + j, 1 + k, 1 + n + j, 1 + j]);
    }
    particles::mesh(&verts, &idx);
}

/// Prostopadłościan w scenie (układ samolotu) – półprzezroczysty, zasłaniany przez samolot.
fn cuboid(c: &Ctx, lo: Vec3, hi: Vec3, col: Color32) {
    let p = |x: f32, y: f32, z: f32| c.world.transform_point3(Vec3::new(x, y, z));
    let v = [p(lo.x, lo.y, lo.z), p(hi.x, lo.y, lo.z), p(hi.x, hi.y, lo.z), p(lo.x, hi.y, lo.z), p(lo.x, lo.y, hi.z), p(hi.x, lo.y, hi.z), p(hi.x, hi.y, hi.z), p(lo.x, hi.y, hi.z)];
    let verts: Vec<(Vec3, Color32)> = v.iter().map(|&q| (q, col)).collect();
    let idx = [0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6, 0, 4, 5, 0, 5, 1, 3, 2, 6, 3, 6, 7, 0, 3, 7, 0, 7, 4, 1, 5, 6, 1, 6, 2];
    particles::mesh(&verts, &idx);
}

/// Wykres: serie (punkty, kolor), zakresy osi, poziome linie odniesienia (wartość, kolor, podpis), znacznik x.
struct Chart {
    xr: (f32, f32),
    yr: (f32, f32),
    series: Vec<(Vec<(f32, f32)>, Color32)>,
    hlines: Vec<(f32, Color32, &'static str)>,
    band: Option<(f32, f32, Color32)>,
    marker: Option<f32>,
    label: String,
    xlabel: &'static str,
}

impl Chart {
    fn paint(&self, p: &Painter, r: Rect) {
        p.rect_filled(r, 6.0, Color32::from_white_alpha(8));
        let map = |x: f32, y: f32| pos2(r.left() + (x - self.xr.0) / (self.xr.1 - self.xr.0) * r.width(), r.bottom() - 4.0 - (y - self.yr.0) / (self.yr.1 - self.yr.0) * (r.height() - 22.0));
        if let Some((a, b, cl)) = self.band {
            p.rect_filled(Rect::from_two_pos(map(self.xr.0, a), map(self.xr.1, b)), 0.0, cl);
        }
        for (y, cl, s) in &self.hlines {
            let a = map(self.xr.0, *y);
            let b = map(self.xr.1, *y);
            p.add(Shape::dashed_line(&[a, b], Stroke::new(1.0_f32, *cl), 5.0, 4.0));
            txt(p, b + vec2(-4.0, -2.0), Align2::RIGHT_BOTTOM, *s, 10.0, *cl);
        }
        for (pts, cl) in &self.series {
            let line: Vec<Pos2> = pts.iter().map(|&(x, y)| map(x, y.clamp(self.yr.0, self.yr.1))).collect();
            if line.len() > 1 {
                p.add(Shape::line(line, Stroke::new(2.0_f32, *cl)));
            }
        }
        if let Some(x) = self.marker {
            let a = map(x, self.yr.0);
            p.line_segment([a, pos2(a.x, r.top() + 16.0)], Stroke::new(1.5_f32, Color32::from_rgb(244, 114, 182)));
            for (pts, cl) in &self.series {
                if let Some(&(_, y)) = pts.iter().min_by(|a, b| (a.0 - x).abs().total_cmp(&(b.0 - x).abs())) {
                    p.circle_filled(map(x, y.clamp(self.yr.0, self.yr.1)), 4.0, *cl);
                }
            }
        }
        txt(p, r.left_top() + vec2(6.0, 3.0), Align2::LEFT_TOP, &self.label, 10.5, theme::PAPER_3);
        txt(p, r.right_bottom() + vec2(-6.0, -4.0), Align2::RIGHT_BOTTOM, self.xlabel, 10.0, theme::PAPER_3);
    }
}

fn chart(i: &mut Info, h: f32, ch: Chart) {
    i.draw(h, move |p, r| ch.paint(p, r));
}

/// Pasek postępu z podpisem.
fn bar(i: &mut Info, frac: f32, cl: Color32, label: String) {
    i.draw(26.0, move |p, r| {
        let t = Rect::from_min_size(r.min + vec2(0.0, 14.0), vec2(r.width(), 8.0));
        p.rect_filled(t, 4.0, Color32::from_white_alpha(16));
        p.rect_filled(Rect::from_min_size(t.min, vec2(t.width() * frac.clamp(0.0, 1.0), 8.0)), 4.0, cl);
        txt(p, r.min, Align2::LEFT_TOP, &label, 11.0, theme::PAPER_2);
    });
}

fn ecam_cruise(app: &App, dp: f32, cab: f32, cab_vs: f32, warning: Option<ecam::Warning>) {
    ecam_eng(app, dp, cab, cab_vs, warning, false);
}

/// ECAM ze stroną CRUISE; `idle` – silniki na biegu jałowym (zniżanie awaryjne).
fn ecam_eng(app: &App, dp: f32, cab: f32, cab_vs: f32, warning: Option<ecam::Warning>, idle: bool) {
    let ec = ecam::Ecam {
        thr_mode: Some(if idle { ("IDLE", 24.0) } else { ("CLB", 92.4) }),
        n1: if idle { (24.2, 24.0) } else { (84.6, 84.6) },
        egt: if idle { (420.0, 422.0) } else { (688.0, 692.0) },
        warning,
        page: Some(ecam::SdPage::Cruise(ecam::Cruise { ff: if idle { (600.0, 610.0) } else { (2400.0, 2400.0) }, fu: (9000.0, 9000.0), delta_p: dp, cab_alt: cab, cab_vs: (cab_vs / 50.0).round() * 50.0, ldg_elev: 300.0, temps: [22.0, 23.5, 22.5] })),
        time: app.time as f32,
        ..Default::default()
    };
    super::ckview::put_ecam(app, ec);
}

/* ======================= ciśnienie i klimatyzacja ======================= */

/// Zawór wylotowy: ciemny otwór w poszyciu i klapa uchylona na zewnątrz o kąt zależny od otwarcia.
fn outflow_flap(c: &Ctx, open: f32) {
    let (o, n, ax, len, wid) = a350::aircon::outflow();
    let u = n.cross(ax).normalize();
    let w = |q: Vec3| c.world.transform_point3(q);
    let hinge = o - ax * len / 2.0;
    // kawałek poszycia wokół zaworu (reszta prawej burty jest w przekroju zdjęta)
    let (pl, pw) = (len / 2.0 + 0.45, wid / 2.0 + 0.3);
    let patch = [o - ax * pl - u * pw, o - ax * pl + u * pw, o + ax * pl + u * pw, o + ax * pl - u * pw];
    let skin = Color32::from_rgb(200, 206, 213);
    particles::mesh(&patch.map(|q| (w(q - n * 0.006), skin)), &[0, 1, 2, 0, 2, 3]);
    let hole = [hinge - u * wid / 2.0, hinge + u * wid / 2.0, hinge + ax * len + u * wid / 2.0, hinge + ax * len - u * wid / 2.0];
    let dark = Color32::from_rgb(40, 46, 54);
    particles::mesh(&hole.map(|q| (w(q - n * 0.002), dark)), &[0, 1, 2, 0, 2, 3]);
    let a = open.clamp(0.0, 1.0) * 0.6;
    let d = ax * a.cos() + n * a.sin();
    let flap = [hinge - u * wid / 2.0, hinge + u * wid / 2.0, hinge + d * len + u * wid / 2.0, hinge + d * len - u * wid / 2.0];
    let col = Color32::from_rgb(150, 160, 172);
    let rim = Color32::from_rgb(96, 104, 114);
    let mut verts: Vec<(Vec3, Color32)> = flap.iter().map(|&q| (w(q + n * 0.004), col)).collect();
    verts.extend(flap.iter().map(|&q| (w(q - n * 0.004), rim)));
    particles::mesh(&verts, &[0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6]);
}

/// ECAM z daną stroną SD; `idle` – silniki na biegu jałowym (zniżanie).
fn ecam_page(app: &App, page: ecam::SdPage, idle: bool) {
    let ec = ecam::Ecam {
        thr_mode: Some(if idle { ("IDLE", 24.0) } else { ("CLB", 92.4) }),
        n1: if idle { (24.2, 24.0) } else { (84.6, 84.6) },
        egt: if idle { (420.0, 422.0) } else { (688.0, 692.0) },
        page: Some(page),
        time: app.time as f32,
        ..Default::default()
    };
    super::ckview::put_ecam(app, ec);
}

fn press(c: &Ctx, t: f32, stage: i32) {
    use a350::aircon::{self as ac, FAN, HEPA, MIXER, PACK_VALVE, PACK_Z, TRIM_Y, TRIM_Z, ZONES_X};
    let e = a350::engine_origin();
    let v = Vec3::new;
    let time = c.app.time as f32;
    let pr = fus::press(t);
    let total = fus::press_total();
    let n_st = fus::stages(FusMode::Press).len() as i32;
    let all = stage >= n_st;
    let on = |k: i32| stage == k;
    // strefy temperatury: każda ma własną nastawę, a do zimnego powietrza z mieszalnika dodaje się
    // odrobinę gorącego powietrza z upustu (tzw. trim)
    let tp = fus::temps(t);
    let zones: [(&str, f32, f32, f32); 3] = std::array::from_fn(|k| (["przód", "środek", "tył"][k], tp.actual[k + 1], tp.duct[k + 1], tp.trim[k + 1]));
    match stage {
        0 => c.tag(e + v(0.6, 1.6, 0.0), "upust ze sprężarki · po chłodnicy ok. 200 °C", PALE),
        1 => {
            c.tag(PACK_VALVE + v(0.0, 0.45, 0.0), "zawór pakietu", PALE);
            c.tag(v(-6.6, -3.05, PACK_Z), "wymienniki ciepła", PALE);
            c.tag(v(-5.3, -3.2, 0.95), "maszyna chłodząca", PALE);
            c.tag(v(-6.6, -4.45, 0.95), "wlot powietrza chłodzącego · −56 °C", Color32::from_rgb(125, 199, 255));
            c.tag(v(-4.45, -2.95, 0.62), "oddzielacz wody · wylot ok. 2 °C", PALE);
        }
        2 => {
            c.tag(MIXER + v(0.0, 0.8, 0.0), &format!("mieszalnik · ok. {} °C", f(tp.mixer, 0)), PALE);
            c.tag(HEPA + v(0.0, 0.35, 0.0), "filtr HEPA", Color32::from_rgb(167, 139, 250));
            c.tag(FAN + v(0.0, -0.4, 0.0), "wentylator recyrkulacji", Color32::from_rgb(167, 139, 250));
        }
        3 => c.tag(v(MIXER.x - 0.1, 0.4, 2.45), "pion do kanału nad sufitem", PALE),
        4 => {
            c.tag(v(-8.4, 1.8, 2.2), "nawiewy nad schowkami · 22 °C", PALE);
            c.tag(v(-3.6, -0.75, 2.3), "kratki wywiewne przy podłodze", PALE);
        }
        6 => c.tag(v(8.0, 0.9, 0.0), &format!("w kabinie {} ft · {} ft/min", f(pr.cab, 0), f(pr.cab_vs, 0)), CYAN),
        _ => {}
    }
    if on(3) || all {
        for (k, (name, temp, _, trim)) in zones.iter().enumerate() {
            let x = ZONES_X[k];
            c.tag(v(x, TRIM_Y + 0.45, TRIM_Z), &format!("{name}: {} °C · trim {}%", f(*temp, 1), f(trim * 100.0, 0)), Color32::from_rgb(251, 146, 60));
            // gorące powietrze wstrzykiwane za zaworem do kanału strefy
            let ph = (time * 0.8 + k as f32 * 0.33).fract();
            blob(c, v(x, TRIM_Y - ph * (TRIM_Y - a350::aircon::DUCT_Y), TRIM_Z * (1.0 - ph)), 0.16, Color32::from_rgb(251, 146, 60), 0.9 * (1.0 - ph));
        }
    }
    // zawór wylotowy: klapa uchyla się zgodnie z otwarciem, powietrze uchodzi za burtę
    if stage >= 5 || stage < 0 {
        outflow_flap(c, pr.valve);
        let (o, n, ax, _, _) = ac::outflow();
        if pr.dp > 0.1 {
            for k in 0..10 {
                let ph = (time * 1.4 + k as f32 / 10.0).fract();
                let q = o + n * (0.1 + ph * 0.8) + ax * (0.2 + ph * 1.8);
                blob(c, q, 0.12 + ph * 0.35, Color32::from_rgb(203, 213, 225), (1.0 - ph) * 0.5 * pr.valve.max(0.3));
            }
        }
        if on(5) || on(7) || all {
            c.tag(o + n * 0.6, &format!("zawór wylotowy · otwarty w {}%", f(pr.valve * 100.0, 0)), GREY);
        }
    }
    // zawory bezpieczeństwa: w ostatnim etapie pulsują (zamknięte – zielone)
    if on(7) || all {
        let pulse = 0.5 + 0.5 * (time * 3.0).sin();
        for (k, (q, nn)) in ac::safety_valves().iter().enumerate() {
            blob(c, *q + *nn * 0.12, 0.42 + 0.12 * pulse, GREEN, 0.35 + 0.3 * pulse);
            if k == 0 {
                c.tag(*q + *nn * 0.3 + v(0.0, 0.5, 0.0), "zawory bezpieczeństwa · zamknięte", GREEN);
            }
        }
    }
    // ECAM: upust i pakiety – BLEED, mieszanie i strefy – COND, ciśnienie – CAB PRESS
    let idle = t > total * 0.625;
    let k = pr.alt / fus::CRZ;
    match stage {
        0 | 1 => ecam_page(c.app, ecam::SdPage::Bleed(ecam::Bleed {
            psi: [44.0, 43.0],
            temp: [if stage == 0 { 198.0 } else { 196.0 }; 2],
            ip: [true; 2],
            hp: [false; 2],
            pack: [true; 2],
            flow: [100.0; 2],
            pack_out: [if stage == 0 { 6.0 } else { 2.0 }, 3.0],
            xbleed: false,
            apu: false,
            ram: if pr.alt < 500.0 { 0.0 } else { 0.35 + 0.3 * k },
        }), false),
        2..=4 => ecam_page(c.app, ecam::SdPage::Cond(ecam::Cond {
            zones: std::iter::once(("CKPT", tp.actual[0], tp.duct[0], tp.trim[0])).chain([("FWD", 0usize), ("MID", 1), ("AFT", 2)].map(|(n, k)| (n, zones[k].1, zones[k].2, zones[k].3))).collect(),
            hot_air: [true; 2],
            fans: true,
            mixer: tp.mixer,
        }), false),
        st if st >= 5 => ecam_page(c.app, ecam::SdPage::Press(ecam::CabPress { dp: pr.dp, cab_vs: pr.cab_vs, cab_alt: pr.cab, ldg_elev: fus::FIELD, outflow: pr.valve, safety_open: false, packs: [true; 2] }), idle),
        _ => ecam_cruise(c.app, pr.dp, pr.cab, pr.cab_vs, None),
    }
    let mut i = Info::new(&c.p, 0.0);
    i.head(format!("lot {} ft · kabina {} ft", f(pr.alt, 0), f(pr.cab, 0)), theme::PAPER);
    i.line(format!("różnica ciśnień ΔP = {} psi – na każdy m² ścian kabiny ok. {} t", f(pr.dp, 1), f(pr.dp * 6895.0 / 9810.0, 1)), theme::PAPER_2);
    let spd = match pr.mach { Some(m) => format!("M {} ({} kt)", f(m, 2), f(pr.ias, 0)), None => format!("{} kt", f(pr.ias, 0)) };
    i.line(format!("w prawdziwym locie: {spd} · samolot {} ft/min · na FCU {} ft", f(pr.vs, 0), f(pr.alt_sel, 0)), theme::PAPER_2);
    // wartości bieżącego etapu
    let rows: Vec<(String, Color32)> = match stage {
        0 => vec![
            ("upust ze środka sprężarki (zwykle): ok. 300 °C".into(), AMBER),
            ("upust z końca sprężarki (mały ciąg): do ok. 500 °C".into(), RED),
            ("powietrze z wentylatora do chłodnicy: ok. 0 °C".into(), Color32::from_rgb(125, 199, 255)),
            ("za chłodnicą i zaworem: ok. 200 °C, ok. 40 psi".into(), Color32::from_rgb(255, 90, 31)),
        ],
        1 => vec![
            ("wejście do pakietu: ok. 200 °C".into(), Color32::from_rgb(255, 90, 31)),
            ("za wymiennikami: ok. 60 °C".into(), AMBER),
            ("za turbiną: poniżej 0 °C – rozprężanie chłodzi".into(), Color32::from_rgb(125, 199, 255)),
            ("za oddzielaczem wody: ok. 2 °C, suche".into(), Color32::from_rgb(56, 189, 248)),
            ("powietrze chłodzące zza burty: −56 °C".into(), theme::PAPER_2),
        ],
        2 => vec![("powietrze z kabiny po filtrach HEPA: ok. 50%".into(), Color32::from_rgb(167, 139, 250)), ("filtr HEPA zatrzymuje ponad 99,9% bakterii i wirusów".into(), theme::PAPER_2), ("za mieszalnikiem: ok. 13 °C".into(), CYAN)],
        3 => {
            let mut r = vec![
                (format!("kokpit: nastawa {} °C (pokrętło COCKPIT) · jest {} °C · nawiew {} °C", f(tp.sel[0], 0), f(tp.actual[0], 1), f(tp.duct[0], 0)), CYAN),
                (format!("kabina: nastawa {} °C (pokrętło CABIN) · za mieszalnikiem {} °C", f(tp.sel[2], 0), f(tp.mixer, 0)), CYAN),
            ];
            r.extend(zones.iter().map(|(n, tz, du, tr)| (format!("strefa {n}: {} °C · nawiew {} °C · trim {}%", f(*tz, 1), f(*du, 0), f(tr * 100.0, 0)), Color32::from_rgb(251, 146, 60))));
            r.push(("cieplej = zawór trim dodaje więcej gorącego powietrza; chłodniej = pakiety chłodzą mocniej".into(), theme::PAPER_2));
            r.push(("naprawdę strefa zmienia temperaturę przez kilka minut – tu w kilka sekund".into(), theme::PAPER_3));
            r
        }
        4 => vec![("całe powietrze w kabinie wymienia się co ok. 2,5 min".into(), theme::PAPER_2), ("płynie z góry w dół, w poprzek kabiny – nie wzdłuż".into(), theme::PAPER_2), ("wilgotność w przelocie: ok. 10–20%".into(), theme::PAPER_2)],
        5 => vec![(format!("zawór wylotowy otwarty w {}% · kabina zmienia wysokość {} ft/min", f(pr.valve * 100.0, 0), f(pr.cab_vs, 0)), GREY)],
        6 => vec![
            (format!("samolot zniża, kabina tylko {} ft/min – ok. 100 m na minutę", f(pr.cab_vs, 0)), CYAN),
            ("cel automatu: wysokość lotniska wpisana przez pilotów".into(), theme::PAPER_2),
        ],
        7 => vec![
            (format!("zawór wylotowy otwarty w {}%", f(pr.valve * 100.0, 0)), GREY),
            ("zawory bezpieczeństwa: otwierają się przy ΔP > ok. 9 psi albo gdy na zewnątrz ciśnienie jest wyższe".into(), GREEN),
        ],
        _ => vec![],
    };
    for (s, cl) in rows {
        i.line(s, cl);
    }
    let n = 90;
    let alt: Vec<(f32, f32)> = (0..=n).map(|k| { let s = total * k as f32 / n as f32; (s, fus::press(s).alt) }).collect();
    let cab: Vec<(f32, f32)> = (0..=n).map(|k| { let s = total * k as f32 / n as f32; (s, fus::press(s).cab) }).collect();
    chart(&mut i, 120.0, Chart {
        xr: (0.0, total),
        yr: (0.0, 43000.0),
        series: vec![(alt, GREY), (cab, CYAN)],
        hlines: vec![(8000.0, AMBER, "najwyżej 8000 ft w kabinie")],
        band: None,
        marker: (t >= 0.0).then_some(t.min(total)),
        label: "wysokość lotu (szara) i wysokość w kabinie (błękitna), ft".into(),
        xlabel: "wznoszenie · przelot · zniżanie",
    });
    bar(&mut i, pr.valve, GREY, format!("zawór wylotowy otwarty w {}% (przymknięty – wyższe ciśnienie)", f(pr.valve * 100.0, 0)));
    bar(&mut i, pr.dp / 9.6, CYAN, format!("ΔP {} psi (w przelocie blisko dopuszczalnej)", f(pr.dp, 1)));
    i.note("Do kabiny wpływa stale mniej więcej tyle samo powietrza – ok. 0,3 kg na sekundę na każde 100 osób. Wysokością kabiny steruje tylko zawór wylotowy. Lot jest tu skrócony do niecałej minuty, ale prędkości i wysokości na ekranach są takie jak w prawdziwym locie.");
    i.show(c.app, "Ciśnienie w kabinie");
}

/* ======================= dekompresja ======================= */

fn decomp(c: &Ctx, t: f32) {
    let d = fus::decomp(t.max(-1.0));
    super::ckview::put_flight(c.app, super::ckview::Flight { pitch: d.pitch, bank: d.bank, ias: d.ias, mach: d.mach, alt: d.alt, alt_sel: d.alt_sel, vs: d.vs, hdg: d.hdg, spd_sel: d.spd_sel, fma: d.fma, spoilers: d.spoilers, hdg_sel: d.hdg_sel, course: d.course, spd_selected: d.spd_selected, pos: d.pos });
    // przeskok w czasie: napis na środku sceny
    if d.cut > 0.01 {
        let r = c.app.scene.rect;
        let a = (d.cut * 255.0) as u8;
        let ctr = egui::pos2(r.center().x, r.top() + r.height() * 0.42);
        let font = egui::FontId::proportional(26.0);
        let g = c.p.layout_no_wrap(format!("ok. {} minuty później", f(fus::CUT_MIN, 0)), font, Color32::from_rgba_unmultiplied(255, 255, 255, a));
        let br = egui::Rect::from_center_size(ctr, g.size() + egui::vec2(36.0, 20.0));
        c.p.rect_filled(br, 10.0, Color32::from_rgba_unmultiplied(15, 23, 42, (d.cut * 210.0) as u8));
        c.p.galley(br.center() - g.size() / 2.0, g, Color32::WHITE);
    }
    if d.fog > 0.01 {
        c.p.rect_filled(c.app.scene.rect, 0.0, Color32::from_rgba_unmultiplied(225, 230, 236, (d.fog * 185.0) as u8));
    }
    let warn = t > 5.5 && d.cab > 9550.0;
    // zniżanie awaryjne: od początku zniżania do wyrównania lotu, silniki na biegu jałowym
    let descent = t > fus::DES0 && t < fus::CUT + 18.0;
    ecam_eng(
        c.app,
        d.dp,
        d.cab,
        d.cab_vs,
        warn.then(|| ecam::Warning {
            title: "CAB PR EXCESS CAB ALT".into(),
            color: col::RED,
            lines: vec!["CREW OXY MASKS.......USE".into(), "SIGNS..................ON".into(), "EMER DESCENT....INITIATE".into(), "PAX OXY MASKS.....MAN ON".into()],
            master: t < 20.0,
        }),
        descent,
    );
    // maski nad fotelami nad skrzydłem
    if d.masks > 0.5 && t < fus::CUT + 21.0 {
        c.tag(Vec3::new(-4.5, FLOOR + 1.05, 1.6), "maski tlenowe: pociągnij do siebie i załóż", Color32::from_rgb(250, 204, 21));
    }
    let mut i = Info::new(&c.p, 0.0);
    let tuc = fus::tuc(d.cab);
    // faza zdarzenia
    let (pc, ph, px) = if t < 5.0 {
        (Color32::from_rgb(125, 211, 252), "przelot na 12,5 km – w kabinie jak na 1800 m", "Kadłub jest napompowany: w środku ciśnienie jak na ok. 1800 m, na zewnątrz – jak na 12,5 km.")
    } else if d.masks < 0.5 {
        (RED, "nagła dekompresja!", "Powietrze ucieka w ułamku sekundy. Rozprężając się, gwałtownie się ochładza – para wodna skrapla się w mgłę. Robi się zimno, uszy „trzaskają”.")
    } else if t < fus::DES0 {
        (AMBER, "maski tlenowe wypadły", "Pociągnij maskę do siebie – to uruchamia generator tlenu – i załóż ją na nos i usta. Najpierw sobie, potem dziecku lub sąsiadowi.")
    } else if t < fus::CUT + 18.0 {
        (Color32::from_rgb(250, 204, 21), "zniżanie awaryjne", "Silniki na biegu jałowym, hamulce aerodynamiczne wysunięte, prędkość największa dopuszczalna. Zniżanie jest strome (ok. 35 m na sekundę), ale pod pełną kontrolą. Tlen z generatora wystarcza na ok. 12–15 min.")
    } else {
        (GREEN, "na 3 km – bezpiecznie", "Na tej wysokości można oddychać bez maski. Samolot leci do najbliższego lotniska.")
    };
    i.head(ph, pc);
    i.line(px, theme::PAPER_2);
    i.line(format!("lot {} ft · kabina {} ft · ΔP {} psi", f(d.alt, 0), f(d.cab, 0), f(d.dp, 1)), if d.cab > 14000.0 { RED } else if d.cab > 9550.0 { AMBER } else { theme::PAPER });
    let spd = match d.mach { Some(m) => format!("M {} ({} kt)", f(m, 2), f(d.ias, 0)), None => format!("{} kt", f(d.ias, 0)) };
    i.line(format!("PFD: {spd} · {} ft/min · na FCU {} ft · {}", f(d.vs, 0), f(d.alt_sel, 0), d.fma[1]), if d.vs < -1000.0 { AMBER } else { theme::PAPER_2 });
    let tu = match tuc {
        None => "bez ograniczeń".to_string(),
        Some(s) if s >= 120.0 => format!("ok. {} min", f(s / 60.0, 0)),
        Some(s) => format!("ok. {} s", f(s, 0)),
    };
    i.line(format!("świadomość bez tlenu: {tu} · maski: {}", if d.masks > 0.5 { "wypadły" } else { "w panelach nad fotelami" }), if tuc.is_some_and(|s| s < 60.0) { RED } else if tuc.is_some() { AMBER } else { theme::PAPER_2 });
    if d.masks > 0.5 {
        // generator tlenu: ok. 12–15 minut od pociągnięcia maski
        let left = (1.0 - ((t - 8.0) / 40.0).clamp(0.0, 1.0)) * 100.0;
        bar(&mut i, left / 100.0, Color32::from_rgb(250, 204, 21), format!("tlen z generatora nad fotelem: {}% zapasu (ok. 12–15 min)", f(left, 0)));
    }
    let end = fus::CUT + 29.0;
    let n = 120;
    let alt: Vec<(f32, f32)> = (0..=n).map(|k| { let s = end * k as f32 / n as f32; (s, fus::decomp(s).alt) }).collect();
    let cab: Vec<(f32, f32)> = (0..=n).map(|k| { let s = end * k as f32 / n as f32; (s, fus::decomp(s).cab) }).collect();
    chart(&mut i, 130.0, Chart {
        xr: (0.0, end),
        yr: (0.0, 43000.0),
        series: vec![(alt, GREY), (cab, RED)],
        hlines: vec![(14000.0, AMBER, "maski wypadają same"), (10000.0, GREEN, "da się oddychać")],
        band: None,
        marker: (t >= 0.0).then_some(t.min(end)),
        label: "wysokość lotu (szara) i w kabinie (czerwona), ft".into(),
        xlabel: "czas (s; przeskok o ok. 4 min)",
    });
    i.note("Po pęknięciu ciśnienie w kabinie w 2–3 s spada do takiego, jak za oknem. Zniżanie awaryjne trwa ok. 4–5 minut – przebieg pokazuje jego początek i koniec w prawdziwym tempie, a środek pomija.");
    i.show(c.app, "Dekompresja");
}

/* ======================= woda i toalety ======================= */

fn water(c: &Ctx, t: f32, stage: i32, _ts: f32) {
    use crate::model::cabin::plumbing as pl;
    let v = Vec3::new;
    let w = fus::water(t);
    let l = fus::water_lav();
    let g = fus::water_galley();
    let time = c.app.time as f32;
    let up = |q: Vec3, dy: f32| q + Vec3::Y * dy;
    let tags: Vec<(i32, Vec3, String)> = vec![
        (0, up(pl::water_port(), -0.45), "panel obsługi wody: wąż z wozu".into()),
        (0, v(WATER_X, -1.15, 0.9), format!("zbiorniki wody pitnej · 2 × 550 l · teraz {} l", f(w.water * fus::WATER_L, 0))),
        (0, up(pl::fill_line()[1], 0.1), "rura napełniania – grzana przy poszyciu".into()),
        (1, up(pl::COMPRESSOR, 0.35), "sprężarka powietrza (zamiast pompy)".into()),
        (1, v(WATER_X + 0.25, -1.1, 0.55), "przetwornik ilości wody".into()),
        (1, v(WATER_X - 2.6, pl::SUPPLY_Y + 0.12, pl::SUPPLY_Z), "woda wypychana do magistrali".into()),
        (2, v(-13.0, pl::SUPPLY_Y + 0.15, pl::SUPPLY_Z), "woda pitna – w otulinie".into()),
        (2, v(-15.0, pl::DRAIN_Y - 0.1, pl::DRAIN_Z), "szara woda".into()),
        (2, v(-15.6, pl::VAC_Y - 0.12, pl::VAC_Z), "ścieki (rura podciśnieniowa)".into()),
        (3, up(pl::supply_valve(&g), 0.18), "zawór odcinający kuchni".into()),
        (3, v(g.x, FLOOR + 1.25, g.z), "ekspresy, warniki, zlew".into()),
        (4, v(l.x + 0.5, FLOOR + 1.3, 1.0), "w środku: umywalka, podgrzewacz do 50 °C".into()),
        (4, v(l.x - 0.08, pl::SUPPLY_Y - 0.05, l.z - 0.3), "pion wody pitnej".into()),
        (4, v(l.x + 0.08, pl::DRAIN_Y - 0.12, l.z), "syfon – szara woda w dół".into()),
        (5, up(pl::mast_leg(0)[3], 0.25), "zejście do masztu wzdłuż ściany ładowni".into()),
        (5, v(pl::MASTS[0] - 0.6, -4.45, 0.0), "przedni maszt – podgrzewany".into()),
        (5, v(pl::MASTS[1], -4.15, 0.0), "tylny maszt".into()),
        (6, v(l.bx, FLOOR - 0.12, l.bz), "pod muszlą: zawór spłukiwania".into()),
        (6, v(l.bx, pl::VAC_Y - 0.12, 0.6), "do rury podciśnieniowej".into()),
        (7, v(WASTE_X, -1.25, 0.9), format!("zbiorniki ścieków · 2 × 350 l · teraz {} l", f(w.waste * fus::WASTE_L, 0))),
        (7, up(pl::VAC_GEN, -0.35), if w.vac_gen { "generator podciśnienia: PRACUJE".to_string() } else { format!("generator wyłączony – ssie różnica ciśnień {} psi", f(w.dp, 1)) }),
        (7, up(pl::vent_port(), -0.3), "powietrze za burtę".into()),
        (7, v(WASTE_X + 0.25, -1.15, -0.2), "separator: ścieki zostają, powietrze wychodzi".into()),
        (8, up(pl::waste_port(), -0.45), "panel obsługi toalet: wąż do wozu".into()),
        (8, up(pl::rinse_line()[2], 0.15), "płukanie zbiorników".into()),
        (9, up(pl::water_port(), -0.45), "spust wody przez panel".into()),
        (9, v(pl::MASTS[1], -4.15, 0.0), "resztki z rur przez maszt".into()),
    ];
    for (s, q, txt) in &tags {
        if *s == stage {
            c.tag(*q, txt, PALE);
        }
    }
    // urządzenia: świecą w swoim etapie (pulsując), później przygaszone, gdy pracują
    let pulse = 0.75 + 0.25 * (time * 4.0).sin();
    let dev = |s: i32, on: bool, q: Vec3, d: f32, cl: Color32| {
        if stage >= s && on {
            blob(c, q, d, cl, if stage == s { pulse } else { 0.35 });
        }
    };
    let blue = Color32::from_rgb(59, 130, 246);
    dev(0, stage == 0 || stage == 9, pl::water_port(), 0.35, blue);
    dev(1, w.compressor, pl::COMPRESSOR, 0.4, Color32::from_rgb(199, 210, 254));
    dev(3, stage == 3, pl::supply_valve(&g), 0.16, Color32::from_rgb(234, 179, 8));
    dev(4, stage == 4, v(l.x, FLOOR + 0.3, l.z), 0.2, AMBER);
    for m in pl::MASTS {
        dev(5, w.mast_hot, v(m, a350::fus_sec(m).0 - a350::fus_sec(m).1 + 0.05, 0.0), 0.22, Color32::from_rgb(249, 115, 22));
    }
    dev(6, stage == 6, v(l.bx, FLOOR + 0.05, l.bz), 0.2, Color32::from_rgb(161, 98, 7));
    dev(7, w.vac_gen, pl::VAC_GEN, 0.42, Color32::from_rgb(148, 163, 184));
    dev(8, stage == 8, pl::waste_port(), 0.35, Color32::from_rgb(120, 113, 108));
    // mgiełka szarej wody za masztami (w locie, w czasie spustu na ziemi – kapie w dół)
    if (stage >= 2 && stage <= 7) || stage == 9 {
        // pod kadłubem, od strony zdjętej połowy – bez zasłaniania przez model (tak jak przewody etapu)
        let _x = particles::xray();
        for (mi, mx) in pl::MASTS.iter().enumerate() {
            if stage == 9 && mi == 0 {
                continue;
            }
            let (yc, h, _) = a350::fus_sec(*mx);
            let yb = yc - h - 0.18;
            let air = !w.ground;
            for k in 0..12 {
                let ph = (time * 0.7 + k as f32 / 12.0 + mi as f32 * 0.37).fract();
                let z = 0.12 + ((k as f32 * 2.3).sin()).abs() * 0.3 * ph;
                let pts: Vec<Vec3> = (0..6)
                    .map(|j| {
                        let s = (ph - 0.05 * (5 - j) as f32).max(0.0);
                        let q = if air { v(mx + 0.1 + s * 9.0, yb - s * (0.6 + 0.12 * (k % 4) as f32 * 2.0), z) } else { v(mx + 0.05, yb - s * 1.6, z * 0.2) };
                        c.world.transform_point3(q)
                    })
                    .collect();
                let a = if air { (1.0 - ph) * 0.8 } else { (1.0 - ph) * 0.6 };
                particles::ribbon(&pts, Color32::from_rgb(140, 175, 215), if air { 5.0 } else { 3.5 }, a);
            }
        }
    }
    // odpowietrzenie zbiorników ścieków – smużka powietrza za burtą
    if stage == 7 {
        let _x = particles::xray();
        let vp = pl::vent_port();
        for k in 0..6 {
            let ph = (time * 0.9 + k as f32 / 6.0).fract();
            let pts: Vec<Vec3> = (0..5).map(|j| { let s = (ph - 0.06 * (4 - j) as f32).max(0.0); c.world.transform_point3(v(vp.x + s * 4.0, vp.y - 0.05 - s * 0.3, vp.z)) }).collect();
            particles::ribbon(&pts, Color32::from_rgb(203, 213, 225), 2.0, (1.0 - ph) * 0.5);
        }
    }
    // spłukanie: najpierw woda na misę (niebieska), potem szybki „syk” ścieków rurą do zbiornika
    if w.flush.0 > 0 {
        let path: Vec<Vec3> = if w.flush.0 == 1 { vec![v(l.bx, FLOOR + 0.5, l.bz + 0.1), v(l.bx, FLOOR + 0.3, l.bz)] } else { pl::flush_path(&l) };
        let path: Vec<Vec3> = path.iter().map(|q| c.world.transform_point3(*q)).collect();
        let tr = particles::Track::new(&path);
        let len = tr.len();
        let s = w.flush.1.clamp(0.0, 1.0);
        let (col, n, gap) = if w.flush.0 == 1 { (Color32::from_rgb(96, 165, 250), 5, 0.05) } else { (Color32::from_rgb(202, 138, 4), 10, 0.7) };
        let head = if w.flush.0 == 1 { s * len } else { (s * 1.6).min(1.0) * (len + n as f32 * gap) };
        let pts: Vec<Vec3> = (0..n).map(|j| tr.at((head - (n - 1 - j) as f32 * gap).clamp(0.0, len))).collect();
        particles::ribbon(&pts, col, if w.flush.0 == 1 { 4.0 } else { 6.0 }, 1.0);
        let q = v(l.bx, FLOOR + 1.3, 1.0);
        c.tag(q, if w.flush.0 == 1 { "1. płukanie misy" } else { "2. zawór otwarty – ssanie" }, AMBER);
    }

    // ekran systemów w okienku: na ziemi strona drzwi (panele obsługi), w locie strona przelotu z ΔP
    let page = if w.ground {
        ecam::SdPage::Door(ecam::Door { open: [false; 8], armed: [false; 8], cargo: [false; 3] })
    } else {
        ecam::SdPage::Cruise(ecam::Cruise { ff: (2400.0, 2400.0), fu: (9000.0, 9000.0), delta_p: w.dp, cab_alt: (fus::CAB_CRZ * w.alt / fus::CRZ / 50.0).round() * 50.0, cab_vs: 0.0, ldg_elev: 300.0, temps: [22.0, 23.0, 22.0] })
    };
    ecam_page(c.app, page, w.ground || stage >= 7);

    // ---- ramka z liczbami
    let mut i = Info::new(&c.p, 0.0);
    let phase = if w.ground { if stage >= 8 { "na ziemi po locie" } else { "na ziemi przed lotem" } } else if w.alt >= fus::CRZ - 1.0 { "przelot" } else if stage >= 7 { "zniżanie" } else { "wznoszenie" };
    i.head(format!("{} · {} ft · za burtą {} °C", phase, f((w.alt / 100.0).round() * 100.0, 0), f(w.oat, 0)), theme::PAPER);
    bar(&mut i, w.water, Color32::from_rgb(96, 165, 250), format!("woda pitna: {} l z {}", f(w.water * fus::WATER_L, 0), f(fus::WATER_L, 0)));
    bar(&mut i, w.waste, Color32::from_rgb(161, 98, 7), format!("ścieki: {} l z {}", f(w.waste * fus::WASTE_L, 0), f(fus::WASTE_L, 0)));
    let on_off = |b: bool| if b { "pracuje" } else { "wyłączona" };
    i.line(format!("sprężarka: {} · nad wodą {} bar", on_off(w.compressor), f(w.air_bar, 1)), theme::PAPER_2);
    let vac = if w.vac_gen { "generator podciśnienia".to_string() } else { format!("różnica ciśnień {} psi", f(w.dp, 1)) };
    i.line(format!("ścieki zasysa: {}", vac), if w.vac_gen { AMBER } else { theme::PAPER_2 });
    i.line(format!("maszty: {} · spłukań od startu: {}", if w.mast_hot { "grzane" } else { "bez grzania" }, w.flushes), theme::PAPER_2);
    // panel personelu przy drzwiach: wskazania ilości wody i ścieków jak na ekranie FAP
    let (wq, sq) = (w.water, w.waste);
    i.draw(64.0, move |p, r| {
        p.rect_filled(r, 6.0, Color32::from_rgb(12, 20, 32));
        p.rect_stroke(r, 6.0, Stroke::new(1.0f32, Color32::from_white_alpha(30)), egui::StrokeKind::Inside);
        txt(p, r.min + vec2(8.0, 5.0), Align2::LEFT_TOP, "PANEL PERSONELU · WODA / ŚCIEKI", 10.0, Color32::from_rgb(125, 211, 252));
        for (k, (lab, q, cl)) in [("WODA", wq, Color32::from_rgb(96, 165, 250)), ("ŚCIEKI", sq, Color32::from_rgb(202, 138, 4))].into_iter().enumerate() {
            let y = r.top() + 24.0 + k as f32 * 18.0;
            txt(p, pos2(r.left() + 8.0, y), Align2::LEFT_TOP, lab, 11.0, theme::PAPER_2);
            let bx = Rect::from_min_size(pos2(r.left() + 64.0, y + 2.0), vec2(r.width() - 120.0, 10.0));
            p.rect_stroke(bx, 2.0, Stroke::new(1.0f32, Color32::from_white_alpha(60)), egui::StrokeKind::Inside);
            for j in 1..4 {
                let x = bx.left() + bx.width() * j as f32 / 4.0;
                p.line_segment([pos2(x, bx.top()), pos2(x, bx.bottom())], Stroke::new(1.0f32, Color32::from_white_alpha(40)));
            }
            p.rect_filled(Rect::from_min_size(bx.min, vec2(bx.width() * q.clamp(0.0, 1.0), 10.0)), 2.0, cl);
            txt(p, pos2(r.right() - 8.0, y), Align2::RIGHT_TOP, &format!("{} %", (q * 100.0).round() as i32), 11.0, theme::PAPER);
        }
    });
    // przebieg całego lotu: wysokość, pasek pracy generatora podciśnienia
    let stages = fus::stages(FusMode::Water);
    let total: f32 = stages.iter().map(|s| s.dur).sum();
    let n = 120;
    let alt: Vec<(f32, f32)> = (0..=n).map(|k| { let s = total * k as f32 / n as f32; (s, fus::water(s).alt / 1000.0) }).collect();
    let water_s: Vec<(f32, f32)> = (0..=n).map(|k| { let s = total * k as f32 / n as f32; (s, fus::water(s).water * 41.0) }).collect();
    let waste_s: Vec<(f32, f32)> = (0..=n).map(|k| { let s = total * k as f32 / n as f32; (s, fus::water(s).waste * 41.0) }).collect();
    chart(&mut i, 120.0, Chart {
        xr: (0.0, total),
        yr: (0.0, 43.0),
        series: vec![(alt, theme::PAPER_2), (water_s, Color32::from_rgb(96, 165, 250)), (waste_s, Color32::from_rgb(202, 138, 4))],
        hlines: vec![(fus::VAC_GEN_FT / 1000.0, AMBER, "16 000 ft")],
        band: Some((0.0, fus::VAC_GEN_FT / 1000.0, Color32::from_rgba_unmultiplied(245, 158, 11, 26))),
        marker: (stage >= 0).then_some(t),
        label: "lot: wysokość (szara), woda (niebieska), ścieki (brązowa)".into(),
        xlabel: "przebieg lotu",
    });
    i.note("Żółte pole: poniżej ok. 16 000 ft różnica ciśnień jest za mała, więc ścieki zasysa generator podciśnienia.");
    i.show(c.app, "Woda i toalety");
}

/* ======================= pożar w ładowni ======================= */

/// Tlący się kontener (lewy rząd) – w modelu w przekroju, z bagażem.
const FIRE_CAN_X: f32 = fus::FIRE_CAN_X;

fn fire(c: &Ctx, t: f32, stage: i32, ts: f32) {
    use crate::model::cabin::fire as fr;
    let v = Vec3::new;
    let time = c.app.time as f32;
    let fx = FIRE_CAN_X + 0.765;
    let fs = fus::fire(t);
    let conc = fs.agent;
    // płonący kontener (w modelu w przekroju): poświata we wnętrzu, płomienie nad walizką z baterią,
    // żar na pokrywie, dym pod dachem kontenera i uchodzący pod strop ładowni. Wszystko bryłami – widać je
    // także przy wyłączonych cząsteczkach.
    let _o = particles::occlude();
    let glow = if stage < 0 { 0.0 } else { fs.glow };
    let flame = glow * glow;
    let bt = fr::bag_top(fr::BURNING);
    let (lo, hi) = fr::can_inside();
    if glow > 0.01 {
        let fl = 0.8 + 0.2 * (time * 13.0).sin() * (time * 7.3).sin();
        cuboid(c, lo, hi, Color32::from_rgba_unmultiplied(255, 120, 40, (glow * fl * 16.0) as u8));
        // żar: drobne plamki na rozdartej pokrywie
        for k in 0..9 {
            let f2 = 0.5 + 0.5 * (time * (5.0 + k as f32) + k as f32 * 2.1).sin();
            let q = bt + v(((k * 37) % 9) as f32 * 0.04 - 0.16, 0.02, ((k * 53) % 7) as f32 * 0.035 - 0.1);
            puff(c, q, 0.05 + 0.025 * f2, Color32::from_rgb(255, 150 + (60.0 * f2) as u8, 40), glow * (0.6 + 0.4 * f2));
        }
        // płomienie: języki z pokrywy, od żółtego u dołu do czerwieni na końcu
        if flame > 0.02 {
            for k in 0..22 {
                let ph = (time * 1.5 + k as f32 / 22.0 + (k as f32 * 0.37).sin() * 0.1).fract();
                let sway = (time * 3.0 + k as f32 * 1.7).sin();
                let q = bt + v(((k * 31) % 11) as f32 * 0.03 - 0.15 + sway * 0.05 * ph, 0.03 + ph * 0.8 * flame, ((k * 17) % 7) as f32 * 0.03 - 0.09);
                let col = if ph < 0.35 {
                    Color32::from_rgb(255, 230, 140).lerp_to_gamma(Color32::from_rgb(255, 150, 40), ph / 0.35)
                } else {
                    Color32::from_rgb(255, 150, 40).lerp_to_gamma(Color32::from_rgb(190, 50, 20), (ph - 0.35) / 0.65)
                };
                puff(c, q, (0.15 - 0.1 * ph) * (0.5 + 0.5 * flame), col, (1.0 - ph).powf(0.7) * 0.85 * flame);
            }
            puff(c, bt + v(0.0, 0.1 * flame, 0.0), 0.12 * flame, Color32::from_rgb(255, 245, 200), 0.9 * flame);
        }
    }
    // dym: z ognia pod dach kontenera, pod dachem rozlewa się i uchodzi do przejścia między rzędami,
    // potem wznosi się pod strop ładowni (do czujników) i rozchodzi wzdłuż niej
    if stage >= 0 && fs.smoke > 0.02 {
        let spread = if stage == 0 { 0.3 + 0.7 * (ts / 8.0).min(1.0) } else { 1.0 };
        let roof = hi.y - 0.08;
        for k in 0..40 {
            let ph = (time * 0.16 + k as f32 / 40.0).fract();
            let r1 = (k as f32 * 2.3).sin();
            let r2 = (k as f32 * 1.3).cos();
            let (q, size, a) = if ph < 0.3 {
                // słup dymu nad ogniem
                let u = ph / 0.3;
                (bt + v(r1 * 0.12 * u, 0.6 * flame * (1.0 - u) + (roof - bt.y) * u, r2 * 0.1 * u), 0.12 + 0.18 * u, 0.55)
            } else if ph < 0.55 {
                // pod dachem kontenera: rozlewa się na całą jego głębokość i ku przejściu
                let u = (ph - 0.3) / 0.25;
                (v(fr::CAN_X + 0.75 + r1 * 0.6 * u, roof - 0.04 * r2.abs(), bt.z + (0.0 - bt.z) * u + r2 * 0.25), 0.3, 0.6)
            } else {
                // w ładowni: w górę pod strop i wzdłuż niej
                let u = (ph - 0.55) / 0.45;
                let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
                let y = roof + (HOLD_TOP - 0.1 - roof) * (u * 3.0).min(1.0);
                (v(fr::CAN_X + 0.75 + r1 * 0.6 + dir * u * 6.0 * spread * (0.4 + 0.6 * r2.abs()), y, -0.05 + u * (fr::DET_Z - 0.2)), 0.3 + 0.4 * u, 0.5 * (1.0 - u))
            };
            puff(c, q, size, Color32::from_rgb(125, 125, 130), 1.3 * a * fs.smoke * (1.0 - (1.0 - ph * 6.0).max(0.0)));
        }
    }
    // dym wypełniający ładownię (szara mgła), rzednie po wyrzucie gazu – tylko w widocznej połowie
    let hold = |col: Color32| cuboid(c, v(FWD_HOLD_X.0, HOLD_FLOOR, 0.0), v(FWD_HOLD_X.1, HOLD_TOP, 2.3), col);
    if stage >= 0 && fs.smoke > 0.05 && conc < 2.0 {
        hold(Color32::from_rgba_unmultiplied(70, 74, 82, (fs.smoke * 0.28 * 255.0) as u8));
    }
    // czujniki dymu (pary): przy dymie migają na czerwono – najpierw jeden, potem drugi z pary
    let on = (time * 3.0).fract() < 0.5;
    for (x, _) in fr::detectors() {
        for (j, dx) in [-0.16f32, 0.16].into_iter().enumerate() {
            let near = (x - fx).abs() < 4.0 && stage >= 1 && stage <= 6;
            let lit = near && (j as u8) < fs.det;
            let col = if lit { if on { RED } else { Color32::from_rgb(90, 30, 30) } } else { GREEN };
            puff(c, v(x + dx + 0.1, fr::DET_Y - 0.04, fr::DET_Z + 0.06), 0.035, col, 1.0);
        }
    }
    // wentylacja ładowni: pracuje, dopóki zawory jej nie odetną
    if stage >= 0 && fs.vent_open {
        particles::pipe(c.world, &fr::vent_in_path()[1..], GREY, true, 4.0, time);
        particles::pipe(c.world, &fr::vent_out_path(), GREY, true, 4.0, time);
    }
    if stage >= 0 {
        for q in [fr::VENT_IN, fr::VENT_OUT + v(0.55, 0.3, 0.0)] {
            puff(c, q + v(0.0, 0.0, -0.2), 0.06, if fs.vent_open { GREEN } else { RED }, 1.0);
        }
    }
    // gaz gaśniczy: wyrzut przez dysze w stropie (białe smugi w dół i w bok), potem słaby strumień z dozowania
    let nozzles = fr::nozzles(0);
    let st4 = story::start(fus::stages(FusMode::Fire), 4) + 1.5;
    let burst = t - st4;
    if stage >= 4 && stage <= 7 {
        let (n, a0, len) = if (0.0..3.0).contains(&burst) { (4, 1.0 - burst / 3.0, 1.3) } else if stage >= 5 { (1, 0.35, 0.6) } else { (0, 0.0, 0.0) };
        for q in &nozzles {
            for j in 0..n {
                let ph = (time * 1.6 + j as f32 / n as f32).fract();
                let sp = (j as f32 - (n as f32 - 1.0) / 2.0) * 0.6;
                puff(c, *q + v(sp * ph, -ph * len, -0.5 * ph), 0.06 + 0.25 * ph, Color32::WHITE, (1.0 - ph) * a0 * 0.8);
            }
        }
    }
    if conc > 0.05 {
        let a = (conc / 6.5).min(1.0) * 0.3;
        hold(Color32::from_rgba_unmultiplied(226, 232, 240, (a * 255.0) as u8));
    }
    // butle: stan na manometrach (zielone – pełna, czerwone – pusta) i zawór kierujący do przedniej ładowni
    for i in 0..2 {
        let q = fr::head(i) + v(-0.04, -0.07, -0.11);
        let b = fs.bottle[i];
        puff(c, q, 0.04, if b > 0.5 { GREEN } else if b > 0.05 { AMBER } else { RED }, 1.0);
    }
    if stage >= 4 {
        puff(c, fr::dir_valve(0) + v(0.0, 0.07, -0.12), 0.05, GREEN, if stage == 4 { 0.75 + 0.25 * (time * 4.0).sin() } else { 0.5 });
    }
    // podpisy etapu
    let tags: Vec<(i32, Vec3, String)> = vec![
        (0, bt + v(0.0, 0.25, -0.1), "w walizce zapaliła się bateria litowa".into()),
        (0, fr::VENT_IN + v(-4.0, 0.15, -0.3), "wentylacja ładowni pracuje".into()),
        (1, v(-15.0, fr::DET_Y + 0.2, fr::DET_Z), format!("para czujników dymu: {} z 2", fs.det)),
        (1, v(fx, HOLD_TOP - 0.15, 0.3), "dym unosi się pod strop".into()),
        (2, v(-17.0, -0.6, 0.6), "SMOKE FWD CARGO SMOKE – alarm w kokpicie".into()),
        (3, fr::VENT_OUT + v(0.55, 0.55, -0.3), "zawór wylotowy zamknięty, wentylator stoi".into()),
        (3, fr::VENT_IN + v(0.0, 0.2, -0.4), "zawór wlotowy zamknięty".into()),
        (4, nozzles[nozzles.len() / 2] + v(0.0, 0.25, -0.3), "dysze w stropie – wyrzut gazu".into()),
        (4, v(-14.0, HOLD_FLOOR + 1.0, 0.0), format!("w ładowni {}% gazu", f(conc, 1))),
        (5, fr::head(1) + v(0.0, 0.35, 0.0), "butla 2: podawanie środka gaśniczego".into()),
        (5, fr::head(0) + v(0.0, 0.25, -0.2), "butla 1: pusta".into()),
        (5, fr::meter() + v(0.0, 0.2, -0.2), "reduktor – mały strumień".into()),
        (5, fr::dir_valve(0) + v(0.0, 0.3, -0.3), "zawór kierujący: do przedniej ładowni".into()),
        (7, bt + v(0.0, 0.2, -0.1), "żar przygasł, ale burta jest ciepła – straż sprawdza ją kamerą termowizyjną".into()),
        (7, v(fx - 3.0, HOLD_TOP - 0.2, 0.3), "ładownia zamknięta – gaz trzyma stężenie".into()),
    ];
    for (s_, q, txt) in &tags {
        if *s_ == stage {
            c.tag(*q, txt, if *s_ == 2 { RED } else { PALE });
        }
    }
    if stage >= 2 {
        // od zmiany kursu silniki na biegu jałowym – zniżanie do lotniska
        let lines = ["FWD ISOL VALVE.......CLOSED", "FWD AGENT 1.............DISCH", "FWD AGENT 2..........AUTO", "LAND ASAP"];
        ecam_eng(
            c.app,
            if fs.ground { 0.0 } else { fus::cabin_dp(fs.alt) },
            (fus::CAB_CRZ * fs.alt / fus::CRZ / 50.0).round() * 50.0,
            if stage == 6 { -400.0 } else { 0.0 },
            (stage <= 6).then(|| ecam::Warning {
                title: "SMOKE FWD CARGO SMOKE".into(),
                color: col::RED,
                lines: lines.iter().skip((stage as usize).saturating_sub(3).min(3)).map(|s| s.to_string()).collect(),
                master: stage == 2,
            }),
            stage >= 6,
        );
    }
    // ---- ramka z liczbami
    let mut i = Info::new(&c.p, 0.0);
    let status = |b: bool, a: &str, z: &str| if b { a.to_string() } else { z.to_string() };
    i.head(format!("stężenie gazu w ładowni: {}%", f(conc, 1)), if conc >= 3.0 { GREEN } else if conc > 0.0 { AMBER } else { theme::PAPER });
    i.line(format!("czujniki: {} · wentylacja: {}", match fs.det { 0 => "cisza".to_string(), 1 => "1 z 2 – czeka na drugi".to_string(), _ => "alarm (2 z 2)".to_string() }, status(fs.vent_open, "pracuje", "odcięta")), theme::PAPER_2);
    bar(&mut i, fs.bottle[0], Color32::from_rgb(226, 232, 240), format!("butla 1 (szybki wyrzut): {}", status(fs.bottle[0] > 0.95, "pełna", if fs.bottle[0] > 0.05 { "wyrzuca" } else { "pusta" })));
    bar(&mut i, fs.bottle[1], Color32::from_rgb(165, 180, 252), format!("butla 2 (podawanie środka gaśniczego): zapas na ok. {} min", f(fs.reserve, 0)));
    let land = if fs.ground { "samolot na ziemi".to_string() } else { format!("do lądowania: ok. {} min · {} ft", f(fs.to_land, 0), f((fs.alt / 100.0).round() * 100.0, 0)) };
    i.line(land, if fs.ground { GREEN } else if stage >= 6 { AMBER } else { theme::PAPER_2 });
    let total: f32 = fus::stages(FusMode::Fire).iter().map(|s| s.dur).sum();
    let n = 120;
    let curve: Vec<(f32, f32)> = (0..=n).map(|k| { let s = total * k as f32 / n as f32; (s, fus::agent(s)) }).collect();
    chart(&mut i, 120.0, Chart {
        xr: (0.0, total),
        yr: (0.0, 8.0),
        series: vec![(curve, Color32::from_rgb(165, 180, 252))],
        hlines: vec![(3.0, GREEN, "najmniej, żeby ogień nie wrócił")],
        band: None,
        marker: (t >= 0.0).then_some(t.min(total)),
        label: "stężenie gazu gaśniczego (%)".into(),
        xlabel: "czas (skrócony – naprawdę kilka godzin)",
    });
    i.note("Zapas drugiej butli musi być dłuższy niż lot do najbliższego lotniska – z zapasem.");
    i.show(c.app, "Pożar w ładowni");
}

/* ======================= ładownie i załadunek ======================= */

/// Masa kontenera `j` ładowni `h` (t): bagaż i poczta, ok. 0,6–1,6 t, stała dla kontenera.
fn can_mass(h: usize, j: usize) -> f32 {
    0.6 + ((h * 14 + j) * 37 % 11) as f32 / 10.0
}

/// Kontenery stojące już w ładowniach w chwili `ct` załadunku: (ładownia, miejsce, masa).
fn loaded(ct: f32) -> Vec<(usize, Vec3, f32)> {
    (0..2).flat_map(|h| (0..N_CAN[h]).filter(move |&j| cy::stowed(h, j, ct)).map(move |j| (h, cy::stow_pos(h, j), can_mass(h, j)))).collect()
}

/// Środek ciężkości (% średniej cięciwy) pustego samolotu z paliwem i pasażerami plus załadowane kontenery.
fn cg(cans: &[(usize, Vec3, f32)]) -> f32 {
    let (m0, x0, mac, cg0) = (220.0f32, -6.0f32, 7.6f32, 32.0f32);
    let (mut mm, mut mx) = (m0, m0 * x0);
    for (_, q, m) in cans {
        mm += m;
        mx += m * q.x;
    }
    cg0 + (mx / mm - x0) / mac * 100.0
}

fn cargo(c: &Ctx, t: f32, stage: i32) {
    let ct = fus::cargo_t(t);
    let g = a350::GROUND;
    // podpisy sprzętu (drzwi, podnośniki i wózki rysuje model załadunku w scenie)
    if stage == 0 {
        for (h, x) in CARGO_DOORS.iter().enumerate() {
            c.tag(Vec3::new(*x, -0.9, -3.0), if h == 0 { "drzwi ładowni przedniej" } else { "drzwi ładowni tylnej" }, PALE);
            c.tag(Vec3::new(*x, g + 1.4, cy::LZ - 1.4), "podnośnik: pomost i platforma", Color32::from_rgb(250, 204, 21));
        }
    }
    if stage == 1 {
        for h in 0..2 {
            let lead = (0..4).find_map(|m| cy::train_lead(h, m, ct));
            if let Some((x, z, _)) = lead.and_then(|s| cy::train_at(h, s + cy::TUG_D)) {
                c.tag(Vec3::new(x, g + 2.4, z), "ciągnik z wózkami", PALE);
            }
        }
    }
    let cans = loaded(ct);
    let now = cg(&cans);
    let mut i = Info::new(&c.p, 0.0);
    // (+ 0,0: suma pustej listy to −0,0)
    let mf: f32 = cans.iter().filter(|k| k.0 == 0).map(|k| k.2).sum::<f32>() + 0.0;
    let ma: f32 = cans.iter().filter(|k| k.0 == 1).map(|k| k.2).sum::<f32>() + 0.0;
    let (nf, na) = (cans.iter().filter(|k| k.0 == 0).count(), cans.iter().filter(|k| k.0 == 1).count());
    let door = cy::cargo_door(ct);
    i.head(format!("kontenery: {} z {} · ładunek ok. {} t", nf + na, N_CAN[0] + N_CAN[1], f(mf + ma, 1)), theme::PAPER);
    i.line(
        format!(
            "drzwi ładowni: {} · przód {nf} ({} t), tył {na} ({} t){}",
            if door < 0.02 { "zamknięte".to_string() } else if door > 0.98 { "otwarte".to_string() } else { format!("{}%", f(door * 100.0, 0)) },
            f(mf, 1),
            f(ma, 1),
            if mf + ma > 0.0 { format!(" · przód : tył = {} : {}", f(mf / (mf + ma) * 100.0, 0), f(ma / (mf + ma) * 100.0, 0)) } else { String::new() }
        ),
        theme::PAPER_2,
    );
    i.line(format!("środek ciężkości: {}% średniej cięciwy skrzydła", f(now, 0)), if (14.0..=40.0).contains(&now) { GREEN } else { RED });
    // środek ciężkości w scenie: znak na osi kadłuba
    let cg_x = -6.0 + (now - 32.0) / 100.0 * 7.6;
    if stage >= 4 {
        c.cg_mark(Vec3::new(cg_x, -0.4, 0.0), 9.0);
        c.tag(Vec3::new(cg_x, 0.4, 0.0), &format!("środek ciężkości {}%", f(now, 0)), Color32::from_rgb(239, 68, 68));
    }
    // plan załadunku: stanowiska obu ładowni (widok z góry, nos z lewej, górny rząd – lewa burta);
    // obwódka – miejsce z planu, wypełnienie – kontener już stoi
    let planned: Vec<(usize, Vec3)> = (0..2).flat_map(|h| (0..N_CAN[h]).map(move |j| (h, cy::stow_pos(h, j)))).collect();
    let filled: Vec<(usize, Vec3)> = cans.iter().map(|k| (k.0, k.1)).collect();
    i.draw(58.0, move |p, r| {
        let total = 12.0 + 10.0 + 1.5;
        let w = r.width() / total;
        let slots = |h: usize| if h == 0 { &FWD_SLOTS[..] } else { &AFT_SLOTS[..] };
        let at = |list: &[(usize, Vec3)], h: usize, x: f32, row: usize| list.iter().any(|(hh, q)| *hh == h && (q.x - x - 0.765).abs() < 0.3 && (q.z > 0.0) == (row == 0));
        for h in 0..2 {
            for (k, &x) in slots(h).iter().enumerate() {
                for row in 0..2 {
                    let rr = Rect::from_min_size(pos2(r.left() + (k as f32 + if h == 0 { 0.0 } else { 13.5 }) * w + 1.0, r.top() + 14.0 + row as f32 * 20.0), vec2(w - 2.0, 18.0));
                    if at(&filled, h, x, row) {
                        p.rect_filled(rr, 3.0, Color32::from_rgb(167, 139, 250));
                    } else {
                        p.rect_filled(rr, 3.0, Color32::from_white_alpha(10));
                        if at(&planned, h, x, row) {
                            p.rect_stroke(rr, 3.0, Stroke::new(1.0_f32, Color32::from_rgb(167, 139, 250).gamma_multiply(0.7)), egui::StrokeKind::Inside);
                        }
                    }
                }
            }
        }
        txt(p, r.min, Align2::LEFT_TOP, "ładownia przednia", 10.5, theme::PAPER_3);
        txt(p, pos2(r.left() + 13.5 * w, r.top()), Align2::LEFT_TOP, "tylna", 10.5, theme::PAPER_3);
    });
    // środek ciężkości w miarę załadunku
    let total: f32 = fus::stages(FusMode::Cargo).iter().map(|s| s.dur).sum();
    let n = 100;
    let curve: Vec<(f32, f32)> = (0..=n).map(|k| { let s = total * k as f32 / n as f32; (s, cg(&loaded(fus::cargo_t(s)))) }).collect();
    chart(&mut i, 110.0, Chart {
        xr: (0.0, total),
        yr: (0.0, 50.0),
        series: vec![(curve, Color32::from_rgb(239, 68, 68))],
        hlines: vec![],
        band: Some((14.0, 40.0, Color32::from_rgba_unmultiplied(34, 197, 94, 26))),
        marker: (t >= 0.0).then_some(t.min(total)),
        label: "środek ciężkości (% cięciwy), zielone – dozwolone".into(),
        xlabel: "przebieg załadunku",
    });
    i.note("Obie ładownie ładuje się naraz, każdą przez swoje drzwi – środek ciężkości tylko lekko się waha. Dziś leci 26 kontenerów, a zmieściłoby się 44: miejsca wybiera plan załadunku przygotowany przed lotem. Liczby są przybliżone.");
    i.show(c.app, "Załadunek");
}
