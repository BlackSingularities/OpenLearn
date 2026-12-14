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
use crate::model::a350::{self, PAX_DOORS as D};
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

fn water(c: &Ctx, t: f32, stage: i32, ts: f32) {
    let v = Vec3::new;
    let port = crate::cy::belly_port(WATER_X + 0.8);
    let mast = -19.5 - a350::PF;
    let lav_port = crate::cy::belly_port(WASTE_X + 0.7);
    let tags: Vec<(i32, Vec3, &str)> = vec![
        (0, v(port.x, port.y - 0.6, 0.6), "panel napełniania wody (wąż z cysterny)"),
        (1, v(WATER_X, -1.2, 0.9), "zbiorniki wody · razem ok. 1100 l"),
        (1, v(WATER_X - 0.9, -2.1, 0.6), "sprężone powietrze wypycha wodę"),
        (2, v(D[0] + 0.0, -0.1, 1.3), "do kuchni i umywalek przy drzwiach"),
        (2, v(-6.0, -1.5, 0.9), "rura pod podłogą (izolowana, grzana)"),
        (3, v(D[1] + 1.35, -0.2, 1.3), "podgrzewacz pod umywalką"),
        (3, v(mast, -4.5, 0.6), "maszt odpływowy – podgrzewany"),
        (4, v(D[2] - 1.5, 0.1, 1.2), "zawór spłukiwania pod muszlą"),
        (4, v(WASTE_X - 4.0, -1.8, 0.6), "ścieki pędzą ponad 100 km/h"),
        (5, v(WASTE_X, -1.5, 0.9), "zbiorniki ścieków"),
        (5, v(WASTE_X - 1.6, -2.6, 0.6), "pompa próżniowa (na ziemi i nisko)"),
        (5, v(lav_port.x, lav_port.y - 0.6, -0.3), "panel opróżniania – tylko na ziemi"),
    ];
    for (s, q, txt) in &tags {
        if *s == stage {
            c.tag(*q, txt, PALE);
        }
    }
    let time = c.app.time as f32;
    // urządzenia instalacji: świecą w swoim etapie, potem zostają przygaszone
    let pulse = 0.75 + 0.25 * (time * 4.0).sin();
    let dev = |s: i32, q: Vec3, d: f32, cl: Color32| {
        if stage >= s {
            let a = if stage == s { pulse } else { 0.45 };
            blob(c, q, d, cl, a);
        }
    };
    dev(0, v(port.x, port.y - 0.05, 0.6), 0.35, Color32::from_rgb(59, 130, 246));
    dev(1, v(WATER_X - 0.9, -2.3, 0.6), 0.3, Color32::from_rgb(148, 163, 184));
    for d in D {
        dev(3, v(d + 1.35, -0.45, 1.2), 0.22, Color32::from_rgb(245, 158, 11));
        dev(4, v(d - 1.5, -0.35, 1.1), 0.18, Color32::from_rgb(161, 98, 7));
    }
    dev(5, v(WASTE_X - 1.6, -2.6, 0.6), 0.36, Color32::from_rgb(120, 113, 108));
    dev(5, v(lav_port.x, lav_port.y - 0.05, -0.6), 0.35, Color32::from_rgb(87, 83, 78));
    if stage == 5 {
        c.tag(v(WASTE_X + 2.6, -2.2, 0.6), "odpowietrzenie zbiorników za burtę", GREY);
    }
    // szara woda rozpyla się za masztem w strugę mgiełki
    if stage >= 3 {
        for k in 0..12 {
            let ph = (time * 0.7 + k as f32 / 12.0).fract();
            let z = 0.6 + ((k as f32 * 2.3).sin()) * 0.25 * ph;
            let pts: Vec<Vec3> = (0..6).map(|j| { let s = (ph - 0.05 * (5 - j) as f32).max(0.0); c.world.transform_point3(v(mast + 0.1 + s * 9.0, -4.35 - s * 0.9, z)) }).collect();
            particles::ribbon(&pts, Color32::from_rgb(226, 232, 240), 3.0, (1.0 - ph) * 0.8);
        }
    }
    // spłukanie: co kilka sekund krótki, szybki „syk” w rurze do zbiorników
    if stage == 4 {
        let ph = (ts / 2.5).fract();
        if ph < 0.35 {
            let a = v(D[2] - 1.5, -0.2, 1.1);
            let b = v(D[2] - 1.5, -1.5, 0.6);
            let e = v(WASTE_X - 0.5, -1.85, 0.4);
            let s = ph / 0.35;
            let path: Vec<Vec3> = [a, b, e].iter().map(|q| c.world.transform_point3(*q)).collect();
            let tr = particles::Track::new(&path);
            let l = tr.len();
            let pts: Vec<Vec3> = (0..8).map(|j| tr.at((s * l - (7 - j) as f32 * 0.6).clamp(0.0, l))).collect();
            particles::ribbon(&pts, Color32::from_rgb(202, 138, 4), 6.0, 1.0);
        }
    }
    // stan wody i ścieków w przebiegu
    let fill = if stage < 0 { 1.0 } else if stage == 0 { (ts / 7.0).clamp(0.0, 1.0) } else { 1.0 - 0.6 * ((t - 8.0) / 40.0).clamp(0.0, 1.0) };
    let waste = if stage < 4 { 0.05 } else if stage == 4 { 0.05 + 0.4 * (ts / 8.0) } else if ts < 4.0 { 0.45 } else { 0.45 * (1.0 - (ts - 4.0) / 4.0).max(0.0) };
    let mut i = Info::new(&c.p, 0.0);
    i.head(format!("woda pitna: ok. {} l z 1100", f(fill * 1100.0, 0)), theme::PAPER);
    bar(&mut i, fill, Color32::from_rgb(96, 165, 250), "zbiorniki wody · nad wodą sprężone powietrze ok. 2,5 bar".into());
    bar(&mut i, waste, Color32::from_rgb(161, 98, 7), format!("zbiorniki ścieków: ok. {} l", f(waste * 700.0, 0)));
    i.line("spłukanie: ok. 0,2 l wody, zawór otwarty ok. 1 s (w domu 6–9 l)", theme::PAPER_2);
    // różnica ciśnień kabina – zewnątrz w zależności od wysokości lotu
    let n = 60;
    let dp: Vec<(f32, f32)> = (0..=n).map(|k| { let h = 41000.0 * k as f32 / n as f32; (h / 1000.0, fus::cabin_dp(h)) }).collect();
    let alt = if stage == 0 || stage >= 5 { 0.0 } else { 41.0 };
    chart(&mut i, 120.0, Chart {
        xr: (0.0, 41.0),
        yr: (0.0, 9.0),
        series: vec![(dp, Color32::from_rgb(161, 98, 7))],
        hlines: vec![],
        band: Some((0.0, 2.2, Color32::from_rgba_unmultiplied(245, 158, 11, 30))),
        marker: (stage >= 0).then_some(alt),
        label: "ΔP kabina – zewnątrz (psi): to ona zasysa ścieki".into(),
        xlabel: "wysokość lotu (tys. ft)",
    });
    i.note("Żółte pole: za mała różnica ciśnień (na ziemi i poniżej ok. 16 000 ft) – wtedy pracuje pompa próżniowa.");
    i.show(c.app, "Woda i toalety");
}

/* ======================= pożar w ładowni ======================= */

/// Tlący się kontener: miejsce w bliższym rzędzie przedniej ładowni (prawa burta, od strony kamery).
const FIRE_CAN_X: f32 = -17.43;
/// Zewnętrzna ściana kontenera (od burty).
const CAN_OUT: f32 = -1.61;

/// Bryła w kształcie kontenera LD3 (ścięty dół od burty), trochę większa od kontenera – poświata na nim.
fn can_shell(c: &Ctx, x: f32, col: Color32) {
    let y0 = HOLD_FLOOR + 0.02;
    let e = 0.035;
    let prof = [(-e, -e), (1.56 + e, -e), (2.0 + e * 1.4, 0.65), (2.0 + e * 1.4, 1.63 + e), (-e, 1.63 + e)];
    let mut verts = Vec::new();
    for xx in [x - e, x + 1.53 + e] {
        for &(dz, dy) in &prof {
            verts.push((c.world.transform_point3(Vec3::new(xx, y0 + dy, -0.05 - dz * 0.78)), col));
        }
    }
    let n = prof.len() as u32;
    let mut idx = Vec::new();
    for k in 0..n {
        let j = (k + 1) % n;
        idx.extend([k, j, n + j, k, n + j, n + k]);
    }
    for k in 1..n - 1 {
        idx.extend([0, k, k + 1, n, n + k + 1, n + k]);
    }
    particles::mesh(&verts, &idx);
}

/// Butla gaśnicza: stojący walec z kopułą i głowicą zaworu, cieniowany od góry (punkt – środek podstawy).
fn bottle(c: &Ctx, base: Vec3, r: f32, h: f32, col: Color32) {
    let seg = 18;
    let shade = |cl: Color32, k: f32| {
        let [r, g, b, a] = cl.to_srgba_unmultiplied();
        let f = |v: u8| (v as f32 * k).min(255.0) as u8;
        Color32::from_rgba_unmultiplied(f(r), f(g), f(b), a)
    };
    let mut verts = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    // pierścienie: (wysokość, promień)
    let rings: Vec<(f32, f32)> = vec![(0.0, r), (h - r, r), (h - r * 0.55, r * 0.83), (h - r * 0.2, r * 0.45), (h, r * 0.22), (h + 0.09, r * 0.22), (h + 0.09, 0.0)];
    for (k, &(y, rr)) in rings.iter().enumerate() {
        for s in 0..seg {
            let a = s as f32 / seg as f32 * std::f32::consts::TAU;
            let light = 0.55 + 0.45 * (a - 2.2).cos().max(0.0) + if k >= 2 { 0.12 } else { 0.0 };
            let cl = if k >= 4 { shade(Color32::from_rgb(60, 64, 72), light) } else { shade(col, light) };
            verts.push((c.world.transform_point3(base + Vec3::new(rr * a.cos(), y, rr * a.sin())), cl));
        }
    }
    for k in 0..rings.len() as u32 - 1 {
        for s in 0..seg {
            let (a, b) = (k * seg + s, k * seg + (s + 1) % seg);
            idx.extend([a, b, b + seg, a, b + seg, a + seg]);
        }
    }
    particles::mesh(&verts, &idx);
}

fn fire(c: &Ctx, t: f32, stage: i32, ts: f32) {
    let v = Vec3::new;
    let time = c.app.time as f32;
    let fx = FIRE_CAN_X + 0.765;
    let conc = fus::agent(t);
    // tlący się kontener: poświata z wnętrza, gaśnie po wyrzucie gazu
    let glow = match stage {
        0 => (ts / 2.0).min(1.0),
        1 | 2 => 1.0,
        3 => (1.0 - ts / 2.5).max(0.15),
        4 => 0.12,
        5 => 0.06,
        _ => 0.0,
    };
    if glow > 0.0 {
        let fl = 0.75 + 0.25 * (time * 13.0).sin() * (time * 7.3).sin();
        can_shell(c, FIRE_CAN_X, Color32::from_rgba_unmultiplied(255, 110, 30, (glow * fl * 55.0) as u8));
        // żar przebija przez szczeliny: wokół plandeki drzwi kontenera i przy jego krawędziach
        let zs = CAN_OUT - 0.1;
        let (x0, x1, y0, y1) = (FIRE_CAN_X + 0.12, FIRE_CAN_X + 1.41, HOLD_FLOOR + 0.72, HOLD_FLOOR + 1.58);
        // szczeliny poziome jako smugi, pionowe jako rząd iskier (smuga pionowa nie ma szerokości)
        for (k, y) in [y0, y1].into_iter().enumerate() {
            let f2 = 0.65 + 0.35 * (time * (6.0 + k as f32 * 1.7) + k as f32).sin();
            let pts: Vec<Vec3> = (0..=8).map(|m| c.world.transform_point3(v(x0 + (x1 - x0) * m as f32 / 8.0, y, zs))).collect();
            particles::ribbon(&pts, Color32::from_rgb(255, 160, 60), 5.0 + 3.0 * f2, glow * f2);
        }
        for (k, x) in [x0, x1].into_iter().enumerate() {
            for m in 0..8 {
                let f2 = 0.6 + 0.4 * (time * 7.0 + (m + 3 * k) as f32 * 1.9).sin();
                blob(c, v(x, y0 + (y1 - y0) * (m as f32 + 0.5) / 8.0, zs), 0.05, Color32::from_rgb(255, 160, 60), glow * f2);
            }
        }
        blob(c, v(fx, HOLD_FLOOR + 1.1, zs), 0.5, Color32::from_rgb(255, 120, 30), glow * fl * 0.35);
    }
    // dym: wydobywa się ze ściany kontenera, wznosi pod strop i rozchodzi wzdłuż ładowni (między kontenerami a burtą)
    if (0..=5).contains(&stage) {
        let k_smoke = match stage {
            0 | 1 => 1.0,
            2 => 0.75,
            3 => 0.35,
            4 => 0.18,
            _ => 0.08,
        };
        let spread = if stage == 0 { 0.4 + 0.6 * (ts / 8.0).min(1.0) } else { 1.0 };
        for k in 0..34 {
            let ph = (time * 0.2 + k as f32 / 34.0).fract();
            let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
            let rise = (ph * 2.5).min(1.0);
            let y = HOLD_FLOOR + 0.6 + rise * (HOLD_TOP - 0.25 - HOLD_FLOOR - 0.6);
            let along = if ph < 0.4 { 0.0 } else { (ph - 0.4) / 0.6 };
            let x = fx + (k as f32 * 2.3).sin() * 0.4 + dir * along * 6.0 * spread * (0.5 + 0.5 * (k as f32 * 1.3).sin().abs());
            let z = CAN_OUT - 0.2 - 0.35 * ph + (k as f32 * 2.1).cos() * 0.1;
            blob(c, v(x, y, z), 0.18 + 0.6 * ph, Color32::from_rgb(88, 90, 96), (1.0 - ph) * 0.45 * k_smoke);
        }
    }
    if stage == 0 {
        c.tag(v(fx, HOLD_FLOOR + 1.0, CAN_OUT - 0.3), "tli się bagaż w kontenerze", AMBER);
    }
    // wentylacja ładowni: pracuje, dopóki zawory jej nie odetną (etapy 1–2)
    let vent_in = [v(-8.4, -1.55, -1.3), v(-12.0, -1.5, -1.3), v(-21.0, -1.5, -1.3), v(-25.0, -1.5, -1.3)];
    let vent_out = [v(-25.5, -2.9, -1.9), v(-17.0, -2.9, -1.95), v(-9.0, -2.9, -1.9), v(-8.0, -2.4, -1.6)];
    if (0..2).contains(&stage) {
        for path in [&vent_in[..], &vent_out[..]] {
            particles::pipe(c.world, path, GREY, true, 4.0, time);
        }
    }
    // zawory odcinające: zielone – otwarte, czerwone – zamknięte
    if stage >= 0 {
        for q in [vent_in[0], vent_out[3]] {
            blob(c, q, 0.13, if stage >= 2 { RED } else { GREEN }, 1.0);
        }
    }
    if stage == 0 {
        c.tag(v(-22.0, -1.2, -1.3), "wentylacja ładowni pracuje", GREY);
    }
    if stage == 2 {
        c.tag(v(-8.4, -1.15, -1.3), "zawory wentylacji zamknięte", RED);
    }
    // dym wypełniający ładownię (szara mgła), rzednie po wyrzucie gazu
    let haze = match stage {
        0 => 0.18 * (ts / 8.0).min(1.0),
        1 | 2 => 0.18 + 0.12 * if stage == 2 { 1.0 } else { ts / 8.0 },
        3 => 0.3 * (1.0 - ts / 6.0).max(0.2),
        4 => 0.05,
        _ => 0.0,
    };
    let hold = |col: Color32| cuboid(c, v(FWD_HOLD_X.0, HOLD_FLOOR, -2.25), v(FWD_HOLD_X.1, HOLD_TOP, 2.25), col);
    if haze > 0.01 && conc < 2.0 {
        hold(Color32::from_rgba_unmultiplied(70, 74, 82, (haze * 255.0) as u8));
    }
    // czujniki dymu w stropie (nad szczeliną między kontenerem a burtą): przy dymie migają na czerwono
    for x in [-24.5f32, -19.5, -14.5, -9.5] {
        let near = (x - fx).abs() < 4.0;
        let alarm = near && (1..=4).contains(&stage);
        let on = (time * 3.0).fract() < 0.5;
        blob(c, v(x, HOLD_TOP - 0.04, CAN_OUT - 0.35), 0.11, if alarm { if on { RED } else { Color32::from_rgb(90, 30, 30) } } else { GREEN }, 1.0);
    }
    if stage == 1 {
        c.tag(v(-17.0, HOLD_TOP + 0.3, CAN_OUT - 0.35), "czujniki dymu: 2 z 2 – alarm", RED);
    }
    // dysze gaśnicze w stropie ładowni
    let nozzles: Vec<Vec3> = (0..6).map(|k| v(FWD_HOLD_X.0 + 2.0 + k as f32 * 3.2, HOLD_TOP - 0.03, CAN_OUT - 0.25)).collect();
    if stage >= 0 {
        for q in &nozzles {
            blob(c, *q, 0.12, Color32::from_rgb(156, 163, 175), 1.0);
        }
    }
    if stage == 3 {
        c.tag(nozzles[3] + v(0.0, 0.3, 0.0), "dysze w stropie", PALE);
    }
    // gaz gaśniczy: wyrzut przez dysze w stropie (białe smugi w dół i w bok) i wypełnienie ładowni
    if stage == 3 && ts < 2.5 {
        for q in &nozzles {
            for j in 0..4 {
                let ph = (ts * 1.6 + j as f32 / 4.0).fract();
                let sp = (j as f32 - 1.5) * 0.6;
                let pts: Vec<Vec3> = (0..5).map(|m| { let s = (ph - 0.06 * (4 - m) as f32).max(0.0); c.world.transform_point3(*q + v(sp * s, -s * 1.3, -0.2 * s)) }).collect();
                particles::ribbon(&pts, Color32::WHITE, 4.0, 1.0 - ph);
            }
        }
    }
    if conc > 0.05 {
        let a = (conc / 6.5).min(1.0) * 0.3;
        hold(Color32::from_rgba_unmultiplied(226, 232, 240, (a * 255.0) as u8));
    }
    // butle gaśnicze pod podłogą przy centropłacie: pełne – czerwone, opróżnione – ciemne
    for (k, z) in [(1, fus::FIRE_BOTTLES_Z[0]), (2, fus::FIRE_BOTTLES_Z[1])] {
        let used = if k == 1 { stage >= 3 } else { stage >= 4 && ts > 0.5 || stage >= 5 };
        let col = if used { Color32::from_rgb(110, 40, 40) } else { Color32::from_rgb(220, 38, 38) };
        bottle(c, v(fus::FIRE_BOTTLES_X, -3.0, z), 0.2, 0.75, col);
    }
    if stage == 3 || stage == 4 {
        c.tag(v(fus::FIRE_BOTTLES_X, -1.95, fus::FIRE_BOTTLES_Z[if stage == 3 { 0 } else { 1 }]), if stage == 3 { "butla 1: wyrzut w ułamku sekundy" } else { "butla 2: dozowanie przez wiele godzin" }, PALE);
    }
    if stage == 5 {
        c.tag(v(-17.0, HOLD_TOP + 0.3, CAN_OUT - 0.35), "ładownia zamknięta – gaz trzyma stężenie", PALE);
    }
    if stage >= 1 {
        // ostatni etap: zostaje LAND ASAP, silniki na biegu jałowym – zniżanie do lotniska
        ecam_eng(
            c.app,
            8.4,
            6000.0,
            if stage >= 5 { -300.0 } else { 0.0 },
            (stage <= 5).then(|| ecam::Warning {
                title: "SMOKE FWD CARGO SMOKE".into(),
                color: col::RED,
                lines: ["FWD ISOL VALVE.........CLOSE", "FWD AGENT 1.............DISCH", "FWD AGENT 2.............DISCH", "LAND ASAP"].iter().skip((stage as usize).saturating_sub(2).min(3)).map(|s| s.to_string()).collect(),
                master: stage == 1,
            }),
            stage >= 5,
        );
    }
    let mut i = Info::new(&c.p, 0.0);
    let status = |b: bool, a: &str, z: &str| if b { a.to_string() } else { z.to_string() };
    i.head(format!("stężenie gazu w ładowni: {}%", f(conc, 1)), if conc >= 3.0 { GREEN } else if conc > 0.0 { AMBER } else { theme::PAPER });
    i.line(format!("czujniki: {} · wentylacja: {}", status(stage >= 1, "alarm (2 z 2)", "cisza"), status(stage >= 2, "odcięta", "pracuje")), theme::PAPER_2);
    i.line(format!("butla 1: {} · butla 2: {}", status(stage >= 3, "wyładowana", "pełna"), status(stage >= 4, "dozuje", "pełna")), theme::PAPER_2);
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
    i.note("Gaz tłumi ogień, ale nie gasi go do końca – dlatego zapas drugiej butli decyduje, jak daleko od lotniska samolot może latać.");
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
