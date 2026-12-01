//! Nakładka laboratorium świateł: sektory świateł pozycyjnych i mapka obserwatora, rytm błysków i panel
//! przełączników EXT LT, światła pasa (krawędzie, oś, próg, podejście z „biegnącym” błyskiem, PAPI) i plamy
//! reflektorów na pasie, kołowanie z reflektorami zjazdu, reflektor skrzydła ze śniegiem i lodem, światła logo.

use eframe::egui::{self, pos2, vec2, Align2, Color32, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use super::cockpit::{pfd, Dock};
use super::engine_ui::{bold, txt};
use super::theme;
use super::tl_ui::{f, Ctx, Info, C_PITCH, C_ROLL, SKY, YELLOW};
use crate::ll;
use crate::model::a350::{self, GROUND};
use crate::tl::{Params, TlMode};

const WARM: Color32 = Color32::from_rgb(255, 240, 205);
const NAV_R: Color32 = Color32::from_rgb(255, 60, 50);
const NAV_G: Color32 = Color32::from_rgb(60, 255, 110);
const BLUE_L: Color32 = Color32::from_rgb(70, 130, 255);
const GREEN_L: Color32 = Color32::from_rgb(60, 230, 120);

pub(crate) fn draw(c: &Ctx, pr: &Params, mode: TlMode) {
    match mode {
        TlMode::LNav => nav(c, pr),
        TlMode::LAnti => anti(c, pr),
        TlMode::LLand => land(c),
        TlMode::LTaxi => taxi(c),
        TlMode::LWing => wing(c, pr),
        TlMode::LLogo => logo(c),
        _ => {}
    }
}

/* ======================= pomocnicze ======================= */

/// Świecący punkt z poświatą.
fn glow(p: &egui::Painter, s: Pos2, col: Color32, r: f32, a: f32) {
    if a <= 0.01 {
        return;
    }
    for k in 0..4 {
        let kk = 1.0 - k as f32 / 4.0;
        p.circle_filled(s, r * (1.0 + 2.6 * kk), col.gamma_multiply(0.07 * a));
    }
    p.circle_filled(s, r, col.gamma_multiply(a).lerp_to_gamma(Color32::WHITE, 0.4));
}

/// Stożek światła: jasny przy lampie, zanikający na końcu (`follow` – w układzie samolotu).
fn beam(c: &Ctx, apex: Vec3, dir: Vec3, len: f32, half: f32, col: Color32, a: f32, follow: bool) {
    let pj = |q: Vec3| if follow { c.pr(q) } else { c.pw(q) };
    let d = dir.normalize();
    let u = d.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::Z);
    let v = u.cross(d);
    let Some(pa) = pj(apex) else { return };
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(pa, col.gamma_multiply(0.55 * a));
    let n = 16;
    for k in 0..=n {
        let ph = k as f32 / n as f32 * std::f32::consts::TAU;
        let q = apex + (d * half.cos() + (u * ph.cos() + v * ph.sin()) * half.sin()) * len;
        let Some(s) = pj(q) else { return };
        mesh.colored_vertex(s, col.gamma_multiply(0.0));
    }
    for k in 0..n as u32 {
        mesh.add_triangle(0, 1 + k, 2 + k);
    }
    c.p.add(Shape::mesh(mesh));
}

/// Plama światła na ziemi (elipsa, jasny środek) w układzie świata.
fn pool(c: &Ctx, center: Vec3, rx: f32, rz: f32, col: Color32, a: f32) {
    let Some(s0) = c.pw(center) else { return };
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(s0, col.gamma_multiply(0.5 * a));
    let n = 28;
    for k in 0..=n {
        let ph = k as f32 / n as f32 * std::f32::consts::TAU;
        let Some(s) = c.pw(center + Vec3::new(ph.cos() * rx, 0.0, ph.sin() * rz)) else { return };
        mesh.colored_vertex(s, col.gamma_multiply(0.0));
    }
    for k in 0..n as u32 {
        mesh.add_triangle(0, 1 + k, 2 + k);
    }
    c.p.add(Shape::mesh(mesh));
}

/// Panel przełączników świateł zewnętrznych (górny panel kokpitu) w doku.
fn ext_panel(c: &Ctx, sw: &[(&str, &str, bool)]) {
    let dock = Dock::new(c.app.scene.rect, theme::TOP_BAR_H);
    let r = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), 118.0));
    let p = &c.p;
    p.rect_filled(r, 6.0, Color32::from_rgb(58, 66, 76));
    p.rect_stroke(r, 6.0, Stroke::new(1.0_f32, Color32::from_rgb(30, 34, 40)), egui::StrokeKind::Inside);
    bold(p, r.left_top() + vec2(10.0, 6.0), Align2::LEFT_TOP, "EXT LT", 11.0, Color32::WHITE);
    let w = (r.width() - 20.0) / sw.len() as f32;
    for (k, (name, pos, on)) in sw.iter().enumerate() {
        let x = r.left() + 10.0 + w * (k as f32 + 0.5);
        txt(p, pos2(x, r.top() + 26.0), Align2::CENTER_TOP, *name, 9.5, Color32::WHITE);
        let base = pos2(x, r.top() + 70.0);
        p.circle_filled(base, 9.0, Color32::from_rgb(30, 34, 40));
        let tip = base + vec2(0.0, if *on { -18.0 } else { 14.0 });
        p.line_segment([base, tip], Stroke::new(5.0_f32, Color32::from_rgb(200, 205, 212)));
        p.circle_filled(tip, 4.0, Color32::from_rgb(230, 233, 238));
        txt(p, pos2(x, r.bottom() - 6.0), Align2::CENTER_BOTTOM, *pos, 9.5, if *on { Color32::from_rgb(120, 230, 140) } else { Color32::from_rgb(170, 176, 184) });
    }
}

/* ======================= światła pozycyjne ======================= */

fn nav(c: &Ctx, pr: &Params) {
    let tip = a350::wing_pt(a350::W_TIP + 0.1, 0.03, true);
    let tail = Vec3::new(a350::TAIL_X - 0.1, a350::fus_sec(a350::TAIL_X).0 + 0.55, 0.0);
    // sektory świecenia na płaszczyźnie lotu
    let fan = |o: Vec3, a0: f32, a1: f32, map: &dyn Fn(f32) -> Vec3, col: Color32| {
        let r = 30.0;
        let mut pts = vec![o];
        for k in 0..=24 {
            let a = (a0 + (a1 - a0) * k as f32 / 24.0).to_radians();
            pts.push(o + map(a) * r);
        }
        let s: Vec<Pos2> = pts.iter().filter_map(|q| c.pr(*q)).collect();
        if s.len() == pts.len() {
            let mut mesh = egui::Mesh::default();
            mesh.colored_vertex(s[0], col.gamma_multiply(0.45));
            for q in &s[1..] {
                mesh.colored_vertex(*q, col.gamma_multiply(0.08));
            }
            for k in 1..s.len() as u32 - 1 {
                mesh.add_triangle(0, k, k + 1);
            }
            c.p.add(Shape::mesh(mesh));
            c.p.line_segment([s[0], s[1]], Stroke::new(1.5_f32, col));
            c.p.line_segment([s[0], s[s.len() - 1]], Stroke::new(1.5_f32, col));
        }
    };
    if pr.lview == 4 {
        fan(tip, 0.0, 110.0, &|a| Vec3::new(-a.cos(), 0.0, a.sin()), NAV_R);
        fan(tip * Vec3::new(1.0, 1.0, -1.0), 0.0, 110.0, &|a| Vec3::new(-a.cos(), 0.0, -a.sin()), NAV_G);
        fan(tail, -70.0, 70.0, &|a| Vec3::new(a.cos(), 0.0, a.sin()), Color32::WHITE);
        c.tag(tip + Vec3::new(-14.0, 1.0, 16.0), "czerwone – 110° w lewo", NAV_R);
        c.tag(tip * Vec3::new(1.0, 1.0, -1.0) + Vec3::new(-14.0, 1.0, -16.0), "zielone – 110° w prawo", NAV_G);
        c.tag(tail + Vec3::new(20.0, 1.0, 0.0), "białe – 140° do tyłu", Color32::WHITE);
    }
    let (what, seen) = match pr.lview {
        0 => ("Widzisz czerwone – to lewy bok samolotu: przecina twoją drogę z prawej na lewo.", "czerwone"),
        1 => ("Widzisz zielone – to prawy bok: samolot przecina drogę z lewej na prawo.", "zielone"),
        2 => ("Czerwone i zielone naraz – samolot leci prosto na ciebie! Czerwone po twojej prawej.", "czerwone i zielone"),
        3 => ("Tylko białe – samolot oddala się od ciebie.", "białe"),
        _ => ("Sektory prawie na siebie nie zachodzą – z każdej strony widać inne światło.", ""),
    };
    let lview = pr.lview;
    let mut i = Info::new(&c.p, 380.0);
    if !seen.is_empty() {
        i.head(format!("widać: {seen}"), YELLOW);
    }
    i.line(what, theme::PAPER_2);
    i.draw(150.0, move |p, r| {
        // mapka z góry: samolot nosem w górę, sektory i miejsce obserwatora
        p.rect_filled(r, 6.0, Color32::from_white_alpha(8));
        let o = r.center();
        let rr = r.height() * 0.42;
        let sector = |a0: f32, a1: f32, col: Color32| {
            let mut pts = vec![o];
            for k in 0..=16 {
                let a = (a0 + (a1 - a0) * k as f32 / 16.0).to_radians();
                pts.push(o + vec2(a.sin(), -a.cos()) * rr);
            }
            let mut mesh = egui::Mesh::default();
            for q in &pts {
                mesh.colored_vertex(*q, col.gamma_multiply(0.35));
            }
            for k in 1..pts.len() as u32 - 1 {
                mesh.add_triangle(0, k, k + 1);
            }
            p.add(Shape::mesh(mesh));
        };
        sector(-110.0, 0.0, NAV_R);
        sector(0.0, 110.0, NAV_G);
        sector(110.0, 250.0, Color32::WHITE);
        // samolot (nos w górę)
        p.line_segment([o + vec2(0.0, -18.0), o + vec2(0.0, 16.0)], Stroke::new(4.0_f32, theme::PAPER));
        p.line_segment([o + vec2(-16.0, 0.0), o + vec2(16.0, 0.0)], Stroke::new(3.0_f32, theme::PAPER));
        let obs = match lview {
            0 => Some(-90.0f32),
            1 => Some(90.0),
            2 => Some(0.0),
            3 => Some(180.0),
            _ => None,
        };
        if let Some(a) = obs {
            let a = a.to_radians();
            let q = o + vec2(a.sin(), -a.cos()) * (rr + 8.0);
            p.circle_filled(q, 6.0, YELLOW);
            txt(p, q + vec2(0.0, 10.0), Align2::CENTER_TOP, "ty", 10.0, YELLOW);
        }
    });
    i.note("Światła pozycyjne włącza przełącznik NAV & LOGO. Są zapalone zawsze, gdy samolot ma prąd – także na postoju. Tak samo oznakowane są statki.");
    i.show(c.app, "Światła pozycyjne (NAV)");
}

/* ======================= beacon i strobo ======================= */

fn anti(c: &Ctx, pr: &Params) {
    let t = c.app.time as f32;
    ext_panel(c, &[("STROBE", "AUTO", pr.lair), ("BEACON", "ON", true), ("WING", "OFF", false), ("NAV&LOGO", "ON", true), ("LAND", "OFF", false), ("NOSE", "OFF", false)]);
    let air = pr.lair;
    let mut i = Info::new(&c.p, 390.0);
    i.head(if air { "w powietrzu – stroboskopy błyskają (AUTO)" } else { "na ziemi – STROBE w AUTO czeka na oderwanie kół" }, if air { C_PITCH } else { YELLOW });
    i.draw(84.0, move |p, r| {
        // rytm błysków w oknie 3 s, kursor – teraz
        p.rect_filled(r, 6.0, Color32::from_white_alpha(8));
        let win = 3.0;
        let t0 = t - win * 0.8;
        for (row, (name, col, on)) in [("beacon", NAV_R, true), ("strobo", Color32::WHITE, air)].into_iter().enumerate() {
            let y0 = r.top() + 22.0 + row as f32 * 30.0;
            txt(p, pos2(r.left() + 6.0, y0), Align2::LEFT_CENTER, name, 10.5, theme::PAPER_2);
            let x0 = r.left() + 56.0;
            let w = r.width() - 64.0;
            p.line_segment([pos2(x0, y0 + 8.0), pos2(x0 + w, y0 + 8.0)], Stroke::new(1.0_f32, Color32::from_white_alpha(40)));
            if !on {
                continue;
            }
            let n = 240;
            for k in 0..n {
                let tt = t0 + win * k as f32 / n as f32;
                let lit = if row == 0 { ll::beacon_on(tt) } else { ll::strobe_on(tt) };
                if lit {
                    let x = x0 + w * k as f32 / n as f32;
                    p.line_segment([pos2(x, y0 + 8.0), pos2(x, y0 - 8.0)], Stroke::new(w / n as f32 + 0.6, col));
                }
            }
        }
        let xc = r.left() + 56.0 + (r.width() - 64.0) * 0.8;
        p.line_segment([pos2(xc, r.top() + 8.0), pos2(xc, r.bottom() - 6.0)], Stroke::new(1.5_f32, YELLOW));
        txt(p, pos2(r.right() - 6.0, r.bottom() - 4.0), Align2::RIGHT_BOTTOM, "teraz", 9.5, YELLOW);
    });
    i.note("Beacon błyska ok. raz na sekundę od chwili przed uruchomieniem silników. Stroboskopy na końcach skrzydeł błyskają podwójnie, na ogonie pojedynczo – tylko na pasie i w powietrzu, bo na płycie oślepiałyby innych.");
    i.show(c.app, "Beacon i strobo");
}

/* ======================= lądowanie nocą ======================= */

fn land(c: &Ctx) {
    let s = ll::approach(c.app.tl.t % ll::LAND_CYCLE);
    let shift = s.d - ll::d_threshold();
    let gx = |g: f32| g + shift;
    let y = GROUND + 0.08;
    let time = c.app.time as f32;
    let dot = |g: f32, z: f32, col: Color32, r: f32, a: f32| {
        let x = gx(g);
        if !(-1600.0..=500.0).contains(&x) {
            return;
        }
        if let Some(p) = c.pw(Vec3::new(x, y, z)) {
            let dist = (c.app.scene.cam.eye() - Vec3::new(x, y, z)).length().max(5.0);
            glow(&c.p, p, col, (r * 60.0 / dist).clamp(0.8, 4.5), a);
        }
    };
    // pas: krawędzie co 60 m, oś co 15 m, próg (zielone), podejście z „biegnącym” błyskiem
    let mut g = 0.0;
    while g > -3000.0 {
        dot(g, 22.5, WARM, 1.0, 0.9);
        dot(g, -22.5, WARM, 1.0, 0.9);
        g -= 60.0;
    }
    let mut g = -15.0;
    while g > -3000.0 {
        dot(g, 0.0, Color32::WHITE, 0.7, 0.7);
        g -= 15.0;
    }
    for k in 0..15 {
        dot(0.0, -21.0 + 3.0 * k as f32, GREEN_L, 1.0, 1.0);
    }
    let rabbit = ((time * 14.0) as i32 % 30) as f32;
    for k in 1..30 {
        let gg = 30.0 * k as f32;
        let on = (30.0 - k as f32 - rabbit).abs() < 0.5;
        dot(gg, 0.0, WARM, if on { 2.2 } else { 1.0 }, if on { 1.0 } else { 0.7 });
        if k == 10 {
            for z in [-12.0f32, -8.0, -4.0, 4.0, 8.0, 12.0] {
                dot(gg, z, WARM, 1.0, 0.7);
            }
        }
    }
    // PAPI po lewej stronie pasa, ok. 400 m za progiem (przy punkcie przyziemienia)
    let eye_x = -30.0;
    let papi_x = gx(-400.0);
    let angle = ((s.h + 3.0) / (eye_x - papi_x).max(1.0)).atan().to_degrees();
    let lamps = ll::papi(angle);
    for (k, white) in lamps.iter().enumerate() {
        dot(-400.0, 30.0 + 9.0 * k as f32, if *white { Color32::WHITE } else { NAV_R }, 1.6, 1.0);
    }
    // reflektory lądowania (przed samolotem, plama tym jaśniejsza, im niżej) i kołowania
    let world = c.world;
    if s.landing {
        for side in [1.0f32, -1.0] {
            let lamp = world.transform_point3(a350::wing_pt(4.2, 0.02, false) * Vec3::new(1.0, 1.0, side));
            beam(c, lamp, Vec3::new(-1.0, -0.12, 0.0), 55.0, 0.1, WARM, 0.35, false);
        }
        let k = 1.0 / (1.0 + s.h / 20.0);
        pool(c, Vec3::new(-40.0 - s.h * 1.5, GROUND + 0.05, 0.0), 30.0 + s.h, 14.0, WARM, k);
    }
    if s.taxi {
        let lamp = world.transform_point3(Vec3::new(-31.35, GROUND + 1.7, 0.0));
        beam(c, lamp, Vec3::new(-1.0, -0.08, 0.0), 40.0, 0.35, WARM, 0.3, false);
        pool(c, Vec3::new(-55.0 - s.h, GROUND + 0.05, 0.0), 26.0, 20.0, WARM, 0.6 / (1.0 + s.h / 10.0));
    }
    // PFD w doku
    let dock = Dock::new(c.app.scene.rect, theme::TOP_BAR_H);
    let kt = s.v * 1.944;
    let pf = pfd::Pfd {
        pitch: s.pitch,
        bank: 0.0,
        ias: kt,
        ias_target: Some(140.0),
        vls: Some(130.0),
        vmax: Some(180.0),
        alt: 300.0 + s.h * 3.281,
        alt_sel: Some(5000.0),
        vs: if s.h > 0.0 { -700.0 } else { 0.0 },
        heading: 84.0,
        track: Some(84.0),
        ra: Some(s.h * 3.281),
        fma: if s.h > 0.0 { ["SPEED", "G/S", "LOC", "", "CAT3\nDUAL"] } else { ["IDLE", "", "", "", "AUTO BRK"] },
        time,
        ..Default::default()
    };
    pf.draw(&c.p, dock.pfd);
    let nwhite = lamps.iter().filter(|w| **w).count();
    let mut i = Info::new(&c.p, 390.0);
    i.head(
        if s.h > 0.0 { format!("podejście – {} m nad pasem, {} kt", f(s.h, 0), f(kt, 0)) } else if s.landing { format!("dobieg – {} kt, reflektory lądowania świecą", f(kt, 0)) } else { "prędkość kołowania – reflektory lądowania zgaszone, świeci kołowania".to_string() },
        theme::PAPER,
    );
    if s.h > 8.0 {
        let (t, col) = match nwhite {
            2 => ("PAPI: dwie białe i dwie czerwone – ścieżka w sam raz", C_PITCH),
            0 | 1 => ("PAPI: więcej czerwonych – za nisko", C_ROLL),
            _ => ("PAPI: więcej białych – za wysoko", YELLOW),
        };
        i.line(format!("{t} (kąt {}°)", f(angle, 1)), col);
    }
    i.note("Zielone światła – początek pasa, białe – krawędzie i oś. „Biegnący” błysk świateł podejścia wskazuje, gdzie zaczyna się pas. Czas animacji jest przyspieszony.");
    i.show(c.app, "Reflektory lądowania");
}

/* ======================= kołowanie ======================= */

fn taxi(c: &Ctx) {
    let t = c.app.tl.t;
    let shift = (t * 9.0) % 30.0;
    let y = GROUND + 0.06;
    // droga kołowania: zielone światła osi co 15 m, niebieskie krawędzie co 30 m (przesuwają się pod samolotem)
    for k in -6..40 {
        let x = -k as f32 * 15.0 + shift % 15.0;
        if let Some(p) = c.pw(Vec3::new(x, y, 0.0)) {
            glow(&c.p, p, GREEN_L, 2.2, 0.9);
        }
        if k % 2 == 0 {
            for z in [-14.0f32, 14.0] {
                if let Some(p) = c.pw(Vec3::new(x, y, z)) {
                    glow(&c.p, p, BLUE_L, 2.2, 0.9);
                }
            }
        }
    }
    let lamp = c.world.transform_point3(Vec3::new(-31.35, GROUND + 1.7, 0.0));
    beam(c, lamp, Vec3::new(-1.0, -0.06, 0.0), 50.0, 0.45, WARM, 0.3, false);
    pool(c, Vec3::new(-62.0, GROUND + 0.04, 0.0), 30.0, 22.0, WARM, 0.7);
    // reflektory zjazdu z pasa: ukośnie w boki, gasną po zjeździe
    let turnoff = t % 12.0 < 7.0;
    if turnoff {
        for side in [1.0f32, -1.0] {
            beam(c, lamp + Vec3::new(0.0, 0.0, 0.3 * side), Vec3::new(-0.7, -0.08, 0.7 * side), 40.0, 0.3, WARM, 0.25, false);
            pool(c, Vec3::new(-55.0, GROUND + 0.04, 30.0 * side), 18.0, 16.0, WARM, 0.55);
        }
    }
    ext_panel(c, &[("STROBE", "OFF", false), ("BEACON", "ON", true), ("NAV&LOGO", "ON", true), ("RWY TURN OFF", if turnoff { "ON" } else { "OFF" }, turnoff), ("NOSE", "TAXI", true)]);
    let mut i = Info::new(&c.p, 380.0);
    i.head(if turnoff { "zjazd z pasa – reflektory zjazdu oświetlają boki zakrętu" } else { "na drodze kołowania – reflektory zjazdu zgaszone" }, theme::PAPER);
    i.note("Na przedniej goleni świeci reflektor kołowania – szeroka wiązka przed samolotem. Zielone światła wyznaczają oś drogi kołowania, niebieskie – jej krawędzie. Wszystkie reflektory na goleni chowają się razem z podwoziem.");
    i.show(c.app, "Kołowanie i zjazd z pasa");
}

/* ======================= reflektor skrzydła ======================= */

fn wing(c: &Ctx, pr: &Params) {
    let t = c.app.tl.t;
    let on = t % 5.0 < 3.2;
    let lamp = a350::fus_pt(-12.5, 1.25, 0.05);
    let aim = a350::wing_pt(10.0, 0.0, true) + Vec3::new(0.0, 0.3, 0.0);
    let dir = (aim - lamp).normalize();
    let half = 0.26f32;
    if on {
        beam(c, lamp, dir, 26.0, half, WARM, 0.4, true);
    }
    if let Some(s) = c.pr(lamp) {
        glow(&c.p, s, WARM, 4.0, if on { 1.0 } else { 0.15 });
    }
    // lód na krawędzi natarcia: biały szron, wyraźny w świetle reflektora
    if pr.ice {
        let pts: Vec<Pos2> = (0..=30).filter_map(|k| c.pr(a350::wing_pt(4.0 + 22.0 * k as f32 / 30.0, 0.0, true) + Vec3::new(-0.05, 0.02, 0.0))).collect();
        if pts.len() > 1 {
            c.p.add(Shape::line(pts, Stroke::new(4.0_f32, Color32::from_rgb(220, 240, 255).gamma_multiply(if on { 0.9 } else { 0.18 }))));
        }
        if on {
            c.tag(a350::wing_pt(14.0, 0.0, true) + Vec3::new(-1.0, 1.2, 0.0), "lód na krawędzi natarcia", SKY);
        }
    }
    // śnieg: płatki lecą z przodu do tyłu, błyszczą tylko w świetle reflektora
    if pr.snow {
        let time = c.app.time as f32;
        for k in 0..320u32 {
            let h = |n: u32| ((k.wrapping_mul(2654435761).wrapping_add(n.wrapping_mul(40503))) % 10000) as f32 / 10000.0;
            let x = -30.0 + ((h(1) * 40.0 + time * 22.0) % 40.0);
            let p = Vec3::new(x, -4.0 + h(2) * 9.0, 2.5 + h(3) * 22.0);
            let lit = on && ((p - lamp).normalize().dot(dir)).acos() < half * 1.2 && (p - lamp).length() < 28.0;
            let a = if lit { 0.95 } else { 0.07 };
            if let (Some(s0), Some(s1)) = (c.pr(p), c.pr(p + Vec3::new(0.6, 0.0, 0.0))) {
                c.p.line_segment([s0, s1], Stroke::new(if lit { 2.0_f32 } else { 1.2 }, Color32::WHITE.gamma_multiply(a)));
            }
        }
    }
    let mut i = Info::new(&c.p, 380.0);
    i.head(if on { "reflektor skrzydła świeci – widać krawędź natarcia i wlot silnika" } else { "reflektor zgaszony – skrzydła prawie nie widać" }, if on { YELLOW } else { theme::PAPER_2 });
    i.note("Załoga zapala reflektor na chwilę, żeby sprawdzić, czy na skrzydle osadza się lód i czy działa ogrzewanie przeciw oblodzeniu. Płatki śniegu błyszczą tylko w jego świetle – widać, dokąd świeci.");
    i.show(c.app, "Oświetlenie skrzydła");
}

/* ======================= światła logo ======================= */

fn logo(c: &Ctx) {
    let t = c.app.tl.t;
    let on = t % 6.0 < 4.6;
    for side in [1.0f32, -1.0] {
        let lamp = a350::htp_pt(1.2, 0.35) * Vec3::new(1.0, 1.0, side) + Vec3::Y * 0.1;
        if let Some(s) = c.pr(lamp) {
            glow(&c.p, s, WARM, 3.0, if on { 1.0 } else { 0.1 });
        }
    }
    if on {
        // statecznik pionowy oświetlony od dołu: jaśniej przy nasadzie, ciemniej u góry
        let n = 12;
        let mut mesh = egui::Mesh::default();
        let mut ok = true;
        for k in 0..=n {
            let r = 0.3 + (9.8 - 0.3) * k as f32 / n as f32;
            let a = (1.0 - k as f32 / n as f32).powf(1.3) * 0.55;
            match (c.pr(a350::vtp_pt(r, 0.04) + Vec3::Z * 0.05), c.pr(a350::vtp_pt(r, 0.97) + Vec3::Z * 0.05)) {
                (Some(p0), Some(p1)) => {
                    mesh.colored_vertex(p0, WARM.gamma_multiply(a));
                    mesh.colored_vertex(p1, WARM.gamma_multiply(a));
                }
                _ => ok = false,
            }
        }
        if ok {
            for k in 0..n as u32 {
                let b = 2 * k;
                mesh.add_triangle(b, b + 1, b + 2);
                mesh.add_triangle(b + 1, b + 3, b + 2);
            }
            c.p.add(Shape::mesh(mesh));
        }
    }
    ext_panel(c, &[("STROBE", "OFF", false), ("BEACON", "ON", true), ("NAV&LOGO", if on { "ON" } else { "OFF" }, on), ("LAND", "OFF", false), ("NOSE", "OFF", false)]);
    let mut i = Info::new(&c.p, 380.0);
    i.head(if on { "logo oświetlone – ogon widać z wieży i z innych samolotów" } else { "przełącznik NAV & LOGO na chwilę wyłączony – ogon znika w ciemności" }, theme::PAPER);
    i.note("Światła logo siedzą na górze statecznika poziomego przy kadłubie i świecą w górę. W Airbusach logo świeci tylko na ziemi albo przy wysuniętych klapach.");
    i.show(c.app, "Światła logo");
}
