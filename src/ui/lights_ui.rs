//! Nakładka laboratorium świateł A320: sektory świateł pozycyjnych i mapka obserwatora, rytm błysków beaconu
//! i stroboskopów, światła lotniska (krawędzie i oś pasa, próg, podejście z „biegnącym” błyskiem, PAPI, oś
//! i krawędzie dróg kołowania) na prawdziwym pasie, reflektor skrzydła ze śniegiem i lodem, światła logo.

use eframe::egui::{self, pos2, vec2, Align2, Color32, Pos2, Shape, Stroke};
use glam::Vec3;

use super::lab::{f, txt, Ctx, Info, C_PITCH, C_ROLL, SKY, YELLOW};
use super::theme;
use crate::lesson::EP;
use crate::ll;
use crate::model::a320::{self, fus_row, pt, GROUND};
use crate::tl::Params;

const WARM: Color32 = Color32::from_rgb(255, 240, 205);
const NAV_R: Color32 = Color32::from_rgb(255, 60, 50);
const NAV_G: Color32 = Color32::from_rgb(60, 255, 110);
const BLUE_L: Color32 = Color32::from_rgb(70, 130, 255);
const GREEN_L: Color32 = Color32::from_rgb(60, 230, 120);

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

/// Punkt pasa (u wzdłuż, v w poprzek, w m) w układzie świata – lotnisko przesuwa się pod samolotem.
fn rw(c: &Ctx, u: f32, v: f32) -> Vec3 {
    let e = |k| c.app.live.e(k);
    let (cs, sn) = (e(EP::AptH).cos(), e(EP::AptH).sin());
    let (du, dv) = (u - e(EP::AptU), v - e(EP::AptV));
    Vec3::new(-cs * du - sn * dv, GROUND - e(EP::AptAlt) + 0.08, -sn * du + cs * dv)
}

/// Lampa lotniska: wielkość maleje z odległością, dalekie pomijane.
fn lamp(c: &Ctx, u: f32, v: f32, col: Color32, r: f32, a: f32) {
    let q = rw(c, u, v);
    let d = (c.app.scene.cam.eye() - q).length().max(5.0);
    if d > 2600.0 {
        return;
    }
    if let Some(p) = c.pw(q) {
        glow(&c.p, p, col, (r * 60.0 / d).clamp(0.8, 4.5), a);
    }
}

/// Światła pasa 0–3000 m: krawędzie co 60 m, oś co 15 m (ostatnie 900 m czerwono-białe), próg zielony, koniec
/// czerwony.
fn runway_lights(c: &Ctx) {
    for k in 0..=50 {
        let u = k as f32 * 60.0;
        let col = if u > 2400.0 { YELLOW } else { WARM };
        lamp(c, u, 23.5, col, 1.0, 0.9);
        lamp(c, u, -23.5, col, 1.0, 0.9);
    }
    for k in 1..200 {
        let u = k as f32 * 15.0;
        let left = 3000.0 - u;
        let col = if left < 300.0 || (left < 900.0 && k % 2 == 0) { NAV_R } else { Color32::WHITE };
        lamp(c, u, 0.0, col, 0.7, 0.7);
    }
    for k in 0..15 {
        let v = -21.0 + 3.0 * k as f32;
        lamp(c, 0.0, v, GREEN_L, 1.0, 1.0);
        lamp(c, 3000.0, v, NAV_R, 1.0, 0.9);
    }
}

/* ======================= światła pozycyjne ======================= */

fn tip() -> Vec3 {
    a320::wing_chord(a320::WING_TIP, 0.0) + Vec3::new(0.05, 0.0, 0.1)
}
fn tail() -> Vec3 {
    pt(37.32, fus_row(37.25)[3] + 0.12, 0.0)
}

pub(crate) fn nav(c: &Ctx, pr: &Params) {
    // sektory świecenia na płaszczyźnie lotu
    let fan = |o: Vec3, a0: f32, a1: f32, map: &dyn Fn(f32) -> Vec3, col: Color32| {
        let r = 16.0;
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
    let mz = Vec3::new(1.0, 1.0, -1.0);
    if pr.lview == 4 {
        fan(tip(), 0.0, 110.0, &|a| Vec3::new(-a.cos(), 0.0, a.sin()), NAV_R);
        fan(tip() * mz, 0.0, 110.0, &|a| Vec3::new(-a.cos(), 0.0, -a.sin()), NAV_G);
        fan(tail(), -70.0, 70.0, &|a| Vec3::new(a.cos(), 0.0, a.sin()), Color32::WHITE);
        c.tag(tip() + Vec3::new(-8.0, 1.0, 9.0), "czerwone – 110° w lewo", NAV_R);
        c.tag(tip() * mz + Vec3::new(-8.0, 1.0, -9.0), "zielone – 110° w prawo", NAV_G);
        c.tag(tail() + Vec3::new(12.0, 1.0, 0.0), "białe – 140° do tyłu", Color32::WHITE);
    }
    let (what, seen) = match pr.lview {
        0 => ("Widzisz czerwone – to lewy bok samolotu: przecina twoją drogę z prawej na lewo.", "czerwone"),
        1 => ("Widzisz zielone – to prawy bok: samolot przecina drogę z lewej na prawo.", "zielone"),
        2 => ("Czerwone i zielone naraz – samolot leci prosto na ciebie! Czerwone po twojej prawej.", "czerwone i zielone"),
        3 => ("Tylko białe – samolot oddala się od ciebie.", "białe"),
        _ => ("Sektory prawie na siebie nie zachodzą – z każdej strony widać inne światło.", ""),
    };
    let lview = pr.lview;
    let mut i = Info::new(&c.p);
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
    i.note("Światła pozycyjne włącza przełącznik NAV & LOGO na panelu górnym. Są zapalone zawsze, gdy samolot ma prąd – także na postoju. Tak samo oznakowane są statki.");
    i.show(c.app, "Światła pozycyjne (NAV)");
}

/* ======================= beacon i stroboskopy ======================= */

pub(crate) fn anti(c: &Ctx, pr: &Params) {
    let t = c.app.time as f32;
    let air = pr.lair;
    let mut i = Info::new(&c.p);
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
    i.show(c.app, "Beacon i stroboskopy");
}

/* ======================= lądowanie nocą ======================= */

/// PAPI: ok. 400 m za progiem, po lewej stronie pasa (tam, gdzie ścieżka 3° z oczu pilota dotyka pasa).
const U_PAPI: f32 = 395.0;

pub(crate) fn land(c: &Ctx) {
    let s = ll::approach(c.app.tl.t % ll::LAND_CYCLE);
    let time = c.app.time as f32;
    runway_lights(c);
    // światła podejścia co 30 m przed progiem z poprzeczką 300 m przed pasem i „biegnącym” błyskiem
    let rabbit = ((time * 14.0) as i32 % 30) as f32;
    for k in 1..30 {
        let u = -30.0 * k as f32;
        let on = (30.0 - k as f32 - rabbit).abs() < 0.5;
        lamp(c, u, 0.0, WARM, if on { 2.4 } else { 1.0 }, if on { 1.0 } else { 0.7 });
        if k == 10 {
            for v in [-12.0f32, -8.0, -4.0, 4.0, 8.0, 12.0] {
                lamp(c, u, v, WARM, 1.0, 0.7);
            }
        }
    }
    // PAPI – kąt, pod którym pilot widzi lampy (oko ok. 15 m przed kołami głównymi i 5 m nad nimi)
    let u_eye = c.app.live.e(EP::AptU) + 15.5;
    let dist = U_PAPI - u_eye;
    let angle = ((s.h + 5.0) / dist.max(1.0)).atan().to_degrees();
    let lamps = ll::papi(angle);
    for (k, white) in lamps.iter().enumerate() {
        lamp(c, U_PAPI, 32.0 + 9.0 * k as f32, if *white { Color32::WHITE } else { NAV_R }, 1.8, 1.0);
    }
    let kt = s.v * 1.944;
    let nwhite = lamps.iter().filter(|w| **w).count();
    let mut i = Info::new(&c.p);
    i.head(
        if s.h > 0.0 {
            format!("podejście – {} m nad pasem, {} kt", f(s.h, 0), f(kt, 0))
        } else if s.landing {
            format!("dobieg – {} kt, reflektory lądowania świecą", f(kt, 0))
        } else {
            "prędkość kołowania – reflektory lądowania zgaszone, świecą kołowania i zjazdu".to_string()
        },
        theme::PAPER,
    );
    if s.h > 8.0 && dist > 0.0 {
        let (t, col) = match nwhite {
            2 => ("PAPI: dwie białe i dwie czerwone – ścieżka w sam raz", C_PITCH),
            0 | 1 => ("PAPI: więcej czerwonych – za nisko", C_ROLL),
            _ => ("PAPI: więcej białych – za wysoko", YELLOW),
        };
        i.line(format!("{t} (kąt {}°)", f(angle, 1)), col);
    }
    i.note("Zielone światła – początek pasa, białe – krawędzie i oś, na ostatnich 600 m krawędzie są żółte, a oś czerwono-biała. „Biegnący” błysk świateł podejścia wskazuje, gdzie zaczyna się pas. Czas animacji jest przyspieszony.");
    i.show(c.app, "Lądowanie nocą");
}

/* ======================= zjazd z pasa ======================= */

pub(crate) fn taxi(c: &Ctx) {
    runway_lights(c);
    // zielona oś szybkiego zjazdu: od osi pasa po łuku na drogę kołowania i dalej na drogę równoległą
    let mut d = 0.0;
    while d < 60.0 {
        lamp(c, 1740.0 + d, 0.0, GREEN_L, 0.9, 0.9);
        d += 7.5;
    }
    for k in 0..=10 {
        let a = std::f32::consts::FRAC_PI_2 * (1.0 - k as f32 / 10.0);
        lamp(c, 1800.0 + 50.0 * a.cos(), -50.0 + 50.0 * a.sin(), GREEN_L, 0.9, 0.9);
    }
    let mut v = -57.5;
    while v > -148.0 {
        lamp(c, 1850.0, v, GREEN_L, 0.9, 0.9);
        v -= 7.5;
    }
    for k in 0..=6 {
        let a = -std::f32::consts::FRAC_PI_2 * k as f32 / 6.0;
        lamp(c, 1818.0 + 32.0 * a.cos(), -148.0 + 32.0 * a.sin(), GREEN_L, 0.9, 0.9);
    }
    let mut u = 1810.0;
    while u > 1450.0 {
        lamp(c, u, -180.0, GREEN_L, 0.9, 0.9);
        u -= 15.0;
    }
    // niebieskie krawędzie dróg kołowania
    let mut v = -36.0;
    while v > -168.0 {
        lamp(c, 1837.5, v, BLUE_L, 0.9, 0.9);
        lamp(c, 1862.5, v, BLUE_L, 0.9, 0.9);
        v -= 15.0;
    }
    let mut u = 1830.0;
    while u > 1450.0 {
        if u < 1820.0 {
            lamp(c, u, -167.5, BLUE_L, 0.9, 0.9);
        }
        lamp(c, u, -192.5, BLUE_L, 0.9, 0.9);
        u -= 30.0;
    }
    let on = c.app.live.plane.turnoff;
    let mut i = Info::new(&c.p);
    i.head(if on { "zjazd z pasa – reflektory zjazdu oświetlają boki zakrętu" } else { "na drodze kołowania – reflektory zjazdu i stroboskopy zgaszone" }, theme::PAPER);
    i.note("Zielone światła wyznaczają oś drogi kołowania – na szybkim zjeździe zaczynają się już na pasie i prowadzą po łuku. Niebieskie świecą na krawędziach. Reflektory na przedniej goleni chowają się razem z podwoziem.");
    i.show(c.app, "Kołowanie i zjazd z pasa");
}

/* ======================= reflektor skrzydła ======================= */

pub(crate) fn wing(c: &Ctx, pr: &Params) {
    let on = ll::light_on(c.app.tl.t);
    let mut lamp = crate::model::a320_lights::wing_scan().0;
    lamp.z = lamp.z.abs();
    let aim = a320::wing_pt(9.0, 0.0, true) + Vec3::Y * 0.2;
    let dir = (aim - lamp).normalize();
    let half = 0.16f32;
    // lód na krawędzi natarcia: biały szron, wyraźny w świetle reflektora
    if pr.ice {
        let pts: Vec<Pos2> = (0..=30).filter_map(|k| c.pr(a320::wing_pt(3.0 + 13.5 * k as f32 / 30.0, 0.0, true) + Vec3::new(-0.04, 0.02, 0.0))).collect();
        if pts.len() > 1 {
            c.p.add(Shape::line(pts, Stroke::new(4.0_f32, Color32::from_rgb(220, 240, 255).gamma_multiply(if on { 0.9 } else { 0.15 }))));
        }
        if on {
            c.tag(a320::wing_pt(9.0, 0.0, true) + Vec3::new(-0.8, 0.9, 0.0), "lód na krawędzi natarcia", SKY);
        }
    }
    // śnieg: płatki lecą od przodu do tyłu, błyszczą tylko w świetle reflektora
    if pr.snow {
        let time = c.app.time as f32;
        for k in 0..360u32 {
            let h = |n: u32| {
                let mut x = k.wrapping_mul(0x9E37_79B9) ^ n.wrapping_mul(0x85EB_CA6B);
                x ^= x >> 15;
                x = x.wrapping_mul(0x2C1B_3C6D);
                x ^= x >> 12;
                (x % 10000) as f32 / 10000.0
            };
            let x = -20.0 + ((h(1) * 26.0 + time * 18.0) % 26.0);
            let p = Vec3::new(x, -3.0 + h(2) * 6.0, 2.2 + h(3) * 15.0);
            let to = p - lamp;
            let lit = on && to.normalize().dot(dir).acos() < half * 1.2 && to.length() < 20.0;
            let a = if lit { 0.95 } else { 0.07 };
            if let (Some(s0), Some(s1)) = (c.pr(p), c.pr(p + Vec3::new(0.35, 0.0, 0.0))) {
                c.p.line_segment([s0, s1], Stroke::new(if lit { 2.0_f32 } else { 1.2 }, Color32::WHITE.gamma_multiply(a)));
            }
        }
    }
    let mut i = Info::new(&c.p);
    i.head(if on { "reflektor skrzydła świeci – widać krawędź natarcia i wlot silnika" } else { "reflektor zgaszony – skrzydła prawie nie widać" }, if on { YELLOW } else { theme::PAPER_2 });
    i.note("Załoga zapala reflektor na chwilę (przełącznik WING na panelu górnym), żeby sprawdzić, czy na skrzydle osadza się lód i czy działa ogrzewanie przeciw oblodzeniu. Płatki śniegu błyszczą tylko w jego świetle – widać, dokąd świeci.");
    i.show(c.app, "Oświetlenie skrzydła");
}

/* ======================= światła logo ======================= */

pub(crate) fn logo(c: &Ctx) {
    let on = ll::light_on(c.app.tl.t);
    let mut i = Info::new(&c.p);
    i.head(if on { "NAV & LOGO włączony – logo oświetlone, ogon widać z wieży i z innych samolotów" } else { "NAV & LOGO wyłączony – ogon tonie w ciemności" }, theme::PAPER);
    i.note("Światła logo siedzą na górze statecznika poziomego przy kadłubie i świecą w górę, na statecznik pionowy. W A320 włącza je ten sam przełącznik co światła pozycyjne – NAV & LOGO. Świecą, gdy samolot stoi na ziemi albo ma wypuszczone klapy, czyli przy starcie i lądowaniu.");
    i.show(c.app, "Światła logo");
}
