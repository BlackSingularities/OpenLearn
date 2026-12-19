//! Nakładka laboratoriów drzwi A320: lista etapów przebiegu z bieżącym etapem i opisem, podpisy części drzwi
//! (dźwignie, drążek zjeżdżalni, pojemnik), lampki w okienku (SLIDE ARMED, CABIN PRESSURE), pasażerowie na
//! zjeżdżalniach z licznikiem ewakuacji i siły ciśnienia na drzwiach w locie.

use eframe::egui::{pos2, vec2, Align2, Color32, Rect, Stroke};
use glam::Vec3;

use super::lab::{f, txt, Ctx, Info, ORANGE, SKY, YELLOW};
use super::theme;
use crate::dr::{self, DoorMode};
use crate::model::a320_doors as dd;
use crate::story::{in_stage, stage_at, start};

const RED: Color32 = Color32::from_rgb(248, 113, 113);
const GREEN: Color32 = Color32::from_rgb(74, 222, 128);
const WHITE_L: Color32 = Color32::from_rgb(255, 248, 225);

fn col(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Punkt części na węźle `n` (układ modelu) – w świecie, po ruchu węzła.
fn on_node(c: &Ctx, n: u32, q: Vec3) -> Vec3 {
    c.app.scene.nodes[n as usize].transform_point3(q)
}

/// Świecąca lampka z poświatą.
fn lamp(c: &Ctx, q: Vec3, col: Color32, r: f32) {
    if let Some(s) = c.pw(q) {
        for k in 0..4 {
            let kk = 1.0 - k as f32 / 4.0;
            c.p.circle_filled(s, r * (1.0 + 2.4 * kk), col.gamma_multiply(0.08));
        }
        c.p.circle_filled(s, r, col);
    }
}

pub(crate) fn draw(c: &Ctx, m: DoorMode) {
    let s = dr::stages(m);
    let t = dr::clock(m, c.app.tl.t);
    let i = stage_at(s, t).clamp(0, s.len() as i32 - 1) as usize;
    let sc = dr::state(m, t);
    let n_door = crate::model::a320_skin::N_DOOR;

    // podpisy w scenie
    let hp = on_node(c, dd::N_HANDLE, dd::handle_pivot(0) + Vec3::new(-0.3, -0.15, -0.05));
    let lv = on_node(c, dd::N_ARMLEV, dd::lever_pivot(0) + Vec3::new(0.0, 0.0, -0.05));
    let gb = on_node(c, dd::N_GIRT, dd::girt_rest(0) + Vec3::new(0.0, 0.0, -0.04));
    let win = on_node(c, n_door, dd::window_in(0) + Vec3::new(0.0, -0.22, -0.02));
    let armed = sc.d.lever[0] > 0.5;
    match m {
        DoorMode::Open => {
            if (1..=2).contains(&i) {
                c.tag_w(hp, "dźwignia otwierania", YELLOW);
            }
            if i >= 3 {
                c.tag(dd::door_center(0) + Vec3::new(0.0, 1.2, 0.3), if i == 5 { "blokada otwartych drzwi" } else { "drzwi na ramieniu" }, SKY);
            }
            if i == 0 {
                c.tag(dd::door_center(0) + Vec3::new(0.0, 1.25, 0.25), "drzwi zamknięte – większe od otworu", theme::PAPER);
            }
        }
        DoorMode::Arm => {
            c.tag_w(lv + Vec3::new(0.0, 0.12, 0.0), if armed { "ARMED" } else { "DISARMED" }, if armed { RED } else { GREEN });
            c.tag_w(gb + Vec3::new(0.0, -0.08, 0.0), if sc.d.girt[0] > 0.5 { "drążek w uchwytach podłogi" } else { "drążek na drzwiach" }, ORANGE);
        }
        DoorMode::Slide => {
            if i <= 1 {
                c.tag_w(lv + Vec3::new(0.0, 0.12, 0.0), "ARMED", RED);
                c.tag_w(gb + Vec3::new(0.0, -0.08, 0.0), "drążek w podłodze", ORANGE);
            }
            if i >= 4 {
                c.tag(dd::slide_point(0, 0.55, 0.0) + Vec3::Y * 0.9, if i == 4 { "zjeżdżalnia się napełnia" } else { "zjeżdżalnia gotowa" }, YELLOW);
            }
        }
        DoorMode::Wing => {
            if i <= 2 {
                c.tag(dd::exit_center(0) + Vec3::new(0.0, 0.8, 0.3), "wyjście nad skrzydłem", SKY);
            }
            if i >= 3 {
                c.tag(dd::slide_point(4, 0.5, 0.0) + Vec3::Y * 0.9, "zjeżdżalnia za skrzydłem", YELLOW);
            }
            if i == 4 {
                walkers(c, 4, t - start(s, 4), 1.2, 8);
            }
        }
        DoorMode::Evac => {
            if i >= 3 {
                let te = t - start(s, 3);
                for k in 0..4 {
                    walkers(c, k, te, 0.55, 16);
                }
                walkers(c, 4, te, 0.8, 12);
                walkers(c, 5, te, 0.8, 12);
            }
        }
        DoorMode::Press => press(c, i, t),
    }
    // lampki w okienku drzwi 1L
    if sc.slide_armed[0] {
        lamp(c, win, WHITE_L, 3.5);
        c.tag_w(win + Vec3::new(0.0, -0.12, 0.0), "SLIDE ARMED", WHITE_L);
    }
    if m == DoorMode::Press && i == 2 && (c.app.time * 2.0).fract() < 0.5 {
        lamp(c, win, RED, 3.5);
        c.tag_w(win + Vec3::new(0.0, -0.12, 0.0), "CABIN PRESSURE", RED);
    }

    // ramka: bieżący etap, opis i lista wszystkich etapów
    let st = &s[i];
    let mut inf = Info::new(&c.p);
    inf.head(format!("{}. {}", i + 1, st.title), col(st.color));
    inf.line(st.text, theme::PAPER);
    if m == DoorMode::Evac && i >= 3 {
        let te = t - start(s, 3);
        let n = dr::out_after(te);
        let real = (te / 16.0).clamp(0.0, 1.0) * 86.0;
        inf.head(format!("Na zewnątrz: {n} z {} osób · czas próby ≈ {} s", dr::PAX, f(real, 0)), GREEN);
        inf.note("Animacja jest skrócona: 16 sekund na ekranie to ok. 86 sekund prawdziwej próby.");
    }
    if m == DoorMode::Press {
        inf.head(format!("Siła na drzwiach: {} kN ≈ {} t", f(dr::press_force() / 1000.0, 0), f(dr::press_force() / 9810.0, 1)), RED);
    }
    let rows: Vec<(String, Color32, f32)> = s.iter().enumerate().map(|(k, x)| (x.title.to_string(), col(x.color), in_stage(s, t, k))).collect();
    let cur = i;
    inf.draw(rows.len() as f32 * 19.0 + 4.0, move |p, r| {
        for (k, (name, cc, prog)) in rows.iter().enumerate() {
            let y = r.top() + k as f32 * 19.0;
            let bar = Rect::from_min_size(pos2(r.left(), y + 3.0), vec2(r.width(), 15.0));
            p.rect_filled(bar, 4.0, Color32::from_white_alpha(if k == cur { 18 } else { 7 }));
            p.rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * prog, bar.height())), 4.0, cc.gamma_multiply(if k == cur { 0.45 } else { 0.22 }));
            p.circle_filled(pos2(bar.left() + 9.0, bar.center().y), 3.5, *cc);
            txt(p, pos2(bar.left() + 19.0, bar.center().y), Align2::LEFT_CENTER, format!("{}. {name}", k + 1), 11.5, if k == cur { theme::PAPER } else { theme::PAPER_3 });
        }
    });
    inf.note("Przebieg rusza sam i powtarza się w pętli; każdy etap ma własne ujęcie.");
    inf.show(c.app, title(m));
}

fn title(m: DoorMode) -> &'static str {
    match m {
        DoorMode::Open => "Otwieranie drzwi",
        DoorMode::Arm => "Uzbrajanie zjeżdżalni",
        DoorMode::Slide => "Otwarcie awaryjne",
        DoorMode::Wing => "Wyjście nad skrzydłem",
        DoorMode::Evac => "Ewakuacja w 90 sekund",
        DoorMode::Press => "Drzwi w locie",
    }
}

/// Droga pasażera `k`-tej zjeżdżalni w chwili `u` (0–1 zjazd, za skrzydłem: wcześniej przejście od wyjścia po
/// skrzydle do zjeżdżalni, u < 0); po zjeździe odchodzi od końca zjeżdżalni.
fn path(k: usize, u: f32) -> Vec3 {
    let mirror = |q: Vec3| if k == 5 { Vec3::new(q.x, q.y, -q.z) } else { q };
    if u < 0.0 {
        // po skrzydle: od wyjścia (na zewnątrz kadłuba) do szczytu zjeżdżalni
        let e = dd::exit_center(0);
        let a = Vec3::new(e.x, dd::wing_slide_top().y + 0.05, e.z + 0.9);
        let b = dd::wing_slide_top() - Vec3::new(0.4, 0.0, 0.0);
        return mirror(b.lerp(a, -u));
    }
    if u <= 1.0 {
        return dd::slide_point(k, u, 0.0);
    }
    let e = dd::slide_point(k, 1.0, 0.0);
    e + (e - dd::slide_point(k, 0.85, 0.0)).normalize_or_zero() * (u - 1.0) * 6.0
}

/// Pasażerowie na zjeżdżalni `k`: co `gap` s jeden, zjazd trwa 2,2 s (nad skrzydłem – najpierw przejście po
/// skrzydle), najwyżej `max` widocznych. Zjeżdżalnie po drugiej stronie kadłuba (zasłonięte) – bez ludzi.
fn walkers(c: &Ctx, k: usize, te: f32, gap: f32, max: usize) {
    let right = k == 2 || k == 3 || k == 5;
    let eye_z = c.world.inverse().transform_point3(c.app.scene.cam.eye()).z;
    if te <= 0.0 || (right && eye_z > 0.0) || (!right && eye_z < 0.0) {
        return;
    }
    let (ride, walk) = (2.2, if k >= 4 { 2.0 } else { 0.0 });
    let n = (te / gap).floor() as i32;
    let mut shown = 0;
    for j in (0..=n).rev() {
        let s = te - j as f32 * gap - walk;
        let u = if s < 0.0 { s / walk } else { s / ride };
        if !(-1.0..=1.25).contains(&u) {
            continue;
        }
        let q = path(k, u) + Vec3::Y * if u < 0.0 { 0.9 } else { 0.45 };
        if let Some(s) = c.pr(q) {
            c.p.circle_filled(s, 4.0, Color32::from_rgb(240, 200, 160));
            c.p.circle_stroke(s, 4.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(20, 20, 24, 200)));
        }
        shown += 1;
        if shown >= max {
            break;
        }
    }
}

/// Drzwi w locie: siatka strzałek ciśnienia od środka i siły na ogranicznikach.
fn press(c: &Ctx, i: usize, t: f32) {
    let (p0, n) = crate::model::a320_skin::at_height(crate::model::a320_skin::DOOR_FWD.0, crate::model::a320_skin::DOOR_FWD.1);
    let pulse = 0.85 + 0.15 * (t * 3.0).sin();
    for a in [-0.25f32, 0.0, 0.25] {
        for b in [-0.6f32, -0.2, 0.2, 0.6] {
            let q = p0 + Vec3::new(a, b, 0.0) - n * 0.55;
            c.arrow(q, n * 0.42 * pulse, RED, 2.2);
        }
    }
    c.tag(p0 - n * 0.75 + Vec3::new(0.55, 1.15, 0.0), "ciśnienie w kabinie", RED);
    if i >= 1 {
        for b in [-0.75f32, -0.25, 0.25, 0.75] {
            for a in [-0.43f32, 0.43] {
                let q = p0 + Vec3::new(a, b, 0.0) - n * 0.05;
                if let Some(s) = c.pr(q) {
                    c.p.circle_filled(s, 4.0, ORANGE);
                }
            }
        }
        c.tag(p0 + Vec3::new(0.62, -0.95, 0.0), "ograniczniki", ORANGE);
    }
    if i >= 2 {
        c.arrow(p0 + Vec3::new(0.0, -0.2, 0.0) - n * 0.15, Vec3::Y * 0.35, GREEN, 2.5);
        c.tag(p0 + Vec3::new(-0.75, 0.15, 0.0) + n * 0.3, "uniesienie niemożliwe", GREEN);
    }
}
