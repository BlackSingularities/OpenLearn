//! Nakładka laboratorium podwozia: obciążenie goleni i wykres ciśnienia gazu w amortyzatorze, pas przesuwający
//! się pod kołami przy dobiegu i żarzące się tarcze hamulców, nawierzchnia ze śladami kół i końcówek skrzydeł przy
//! zawracaniu; ekrany kokpitu (PFD, ECAM WHEEL) i ramka z obliczeniami.

use eframe::egui::{self, pos2, vec2, Color32, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use super::cockpit::{ecam, pfd, Dock};
use super::theme;
use super::tl_ui::{f, Ctx, Info, C_PITCH, C_ROLL, C_YAW, ORANGE, PURPLE, SKY, YELLOW};
use crate::gl;
use crate::model::a350::GROUND;
use crate::tl::{Params, TlMode};

pub(crate) fn draw(c: &Ctx, pr: &Params, mode: TlMode) {
    match mode {
        TlMode::Shock => shock(c, pr),
        TlMode::Brakes => brakes(c, pr),
        TlMode::Steer => steer(c, pr),
        _ => {}
    }
}

/// Ekran kół (WHEEL) z temperaturą hamulców, w doku.
fn wheel_ecam(c: &Ctx, temp: f32, steer: bool) {
    let dock = Dock::new(c.app.scene.rect, theme::TOP_BAR_H);
    let ec = ecam::Ecam {
        thr_mode: None,
        n1: (21.0, 21.0),
        egt: (430.0, 432.0),
        page: Some(ecam::SdPage::Wheel(ecam::Wheel { brake_t: [temp; 12], tyre: [212.0; 12], steer, park_brk: false, gear: ecam::GearInd::Down, accu: (3.5, 3.5) })),
        tat: 18.0,
        sat: 18.0,
        isa: 3.0,
        flt: "07:11".into(),
        gw: Some(gl::MASS),
        gwcg: Some(28.5),
        fob: Some(9800.0),
        time: c.app.time as f32,
        ..Default::default()
    };
    let r = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), dock.nd.width() * ec.height() / ecam::W));
    ec.draw(&c.p, r);
}

fn pfd_ground(c: &Ctx, v: f32, h: f32, pitch: f32) {
    let dock = Dock::new(c.app.scene.rect, theme::TOP_BAR_H);
    let kt = v * 1.944;
    let pf = pfd::Pfd {
        pitch,
        bank: 0.0,
        ias: kt,
        ias_target: Some(140.0),
        vls: Some(130.0),
        vmax: Some(180.0),
        alt: 300.0 + h * 3.281,
        alt_sel: Some(5000.0),
        vs: if h > 0.05 { -600.0 } else { 0.0 },
        heading: 84.0,
        track: Some(84.0),
        ra: Some(h * 3.281),
        fma: if h > 0.05 { ["SPEED", "G/S", "LOC", "", "CAT3\nDUAL"] } else { ["IDLE", "", "", "", "AUTO BRK"] },
        time: c.app.time as f32,
        ..Default::default()
    };
    pf.draw(&c.p, dock.pfd);
}

/* ======================= amortyzator ======================= */

fn shock(c: &Ctx, pr: &Params) {
    let s = &c.app.tl;
    let (h, l, pitch, v) = if pr.land { gl::landing(s.t % gl::LAND_CYCLE) } else { (0.0, pr.load, 0.0, 0.0) };
    let (stroke, p) = gl::shock(l);
    // siła od pasa na koła lewej goleni i podpisy części goleni
    let z = gl::MLG_Z + 1.6;
    if l > 0.02 {
        c.arrow(Vec3::new(gl::MLG_X, GROUND - 0.2 - 3.0 * l.min(2.2), z), Vec3::Y * 3.0 * l.min(2.2), C_PITCH, 4.0);
        c.tag(Vec3::new(gl::MLG_X, GROUND - 1.0 - 3.0 * l.min(2.2), z), &format!("nacisk pasa {}% ciężaru", f(l * 100.0, 0)), C_PITCH);
    }
    c.tag(Vec3::new(gl::MLG_X, -3.1, gl::MLG_Z + 0.5), "cylinder z azotem i olejem", theme::PAPER_2);
    c.tag(Vec3::new(gl::MLG_X, GROUND + 1.55, gl::MLG_Z + 0.6), &format!("tłoczysko – skok {} cm", f(stroke * 100.0, 0)), SKY);
    c.tag(Vec3::new(gl::MLG_X - 0.5, -4.3, gl::MLG_Z - 0.4), "nożyce", PURPLE);
    if pr.land {
        pfd_ground(c, v, h, pitch);
    }
    wheel_ecam(c, 120.0, true);
    let mut i = Info::new(&c.p, 380.0);
    i.head(
        if pr.land {
            if h > 0.02 { "podejście i wyrównanie – koła nad pasem, amortyzatory wysunięte".to_string() } else { format!("przyziemienie – obciążenie {}% ciężaru", f(l * 100.0, 0)) }
        } else {
            format!("obciążenie goleni {}% ciężaru na postoju", f(l * 100.0, 0))
        },
        theme::PAPER,
    );
    i.line(format!("skok amortyzatora {} cm (na postoju {} cm) · ciśnienie azotu {} bar", f(stroke * 100.0, 0), f(gl::STROKE_STATIC * 100.0, 0), f(p, 0)), theme::PAPER_2);
    let curve: Vec<(f32, f32)> = (0..=60).map(|k| {
        let ll = k as f32 / 60.0 * 2.2;
        let (ss, pp) = gl::shock(ll);
        (ss * 100.0, pp)
    }).collect();
    let mark = (stroke * 100.0, p);
    i.draw(130.0, move |pnt, r| {
        pnt.rect_filled(r, 6.0, Color32::from_white_alpha(8));
        let inner = r.shrink2(vec2(8.0, 14.0));
        let mx = |x: f32| inner.left() + x / 56.0 * inner.width();
        let my = |y: f32| inner.bottom() - (y.min(300.0) / 300.0) * inner.height();
        let line: Vec<Pos2> = curve.iter().map(|&(x, y)| pos2(mx(x), my(y))).collect();
        pnt.add(Shape::line(line, Stroke::new(2.2_f32, SKY)));
        let st = gl::STROKE_STATIC * 100.0;
        pnt.add(Shape::dashed_line(&[pos2(mx(st), inner.top()), pos2(mx(st), inner.bottom())], Stroke::new(1.0_f32, Color32::from_white_alpha(80)), 4.0, 4.0));
        pnt.circle_filled(pos2(mx(mark.0), my(mark.1)), 5.0, YELLOW);
        super::engine_ui::txt(pnt, r.left_top() + vec2(6.0, 2.0), egui::Align2::LEFT_TOP, "ciśnienie gazu (bar) w funkcji skoku – gaz sprężynuje coraz mocniej", 10.0, theme::PAPER_2);
        super::engine_ui::txt(pnt, r.right_bottom() + vec2(-6.0, -2.0), egui::Align2::RIGHT_BOTTOM, "skok (cm) · przerywana – postój", 10.0, theme::PAPER_3);
    });
    if pr.land {
        let hist = s.hist.clone();
        i.draw(60.0, move |pnt, r| {
            pnt.rect_filled(r, 6.0, Color32::from_white_alpha(8));
            let pts: Vec<Pos2> = hist.iter().enumerate().map(|(k, v)| pos2(r.right() - (hist.len() - 1 - k) as f32 / 300.0 * r.width(), r.bottom() - 4.0 - v / 2.0 * (r.height() - 8.0))).collect();
            if pts.len() > 1 {
                pnt.add(Shape::line(pts, Stroke::new(2.0_f32, C_PITCH)));
            }
            super::engine_ui::txt(pnt, r.left_top() + vec2(6.0, 2.0), egui::Align2::LEFT_TOP, "obciążenie goleni w czasie (skok i gasnące wahania)", 10.0, theme::PAPER_3);
        });
    }
    i.note("Olej przeciska się przez małe otwory i zamienia energię uderzenia w ciepło, więc samolot po przyziemieniu nie podskakuje. Nożyce pozwalają tłoczysku wsuwać się, ale nie obracać.");
    i.show(c.app, "Amortyzator");
}

/* ======================= hamulce ======================= */

fn brakes(c: &Ctx, pr: &Params) {
    let r = c.app.tl.roll;
    let (name, a_ab) = gl::AUTOBRAKE[pr.ab];
    // pas przesuwający się pod samolotem: linia środkowa i oznaczenia krawędzi
    let y = GROUND + 0.02;
    let off = r.dist % 50.0;
    for k in -4..5 {
        let x0 = k as f32 * 50.0 + off;
        if let (Some(a), Some(b)) = (c.pw(Vec3::new(x0, y, 0.0)), c.pw(Vec3::new(x0 + 30.0, y, 0.0))) {
            c.p.line_segment([a, b], Stroke::new(3.0_f32, Color32::from_white_alpha(200)));
        }
        for zs in [-22.5f32, 22.5] {
            if let (Some(a), Some(b)) = (c.pw(Vec3::new(x0, y, zs)), c.pw(Vec3::new(x0 + 50.0, y, zs))) {
                c.p.line_segment([a, b], Stroke::new(2.0_f32, Color32::from_white_alpha(150)));
            }
        }
    }
    // tarcze hamulców: żarzą się w kołach, gdy się nagrzewają
    let glow = ((r.temp - 250.0) / 500.0).clamp(0.0, 1.0);
    if glow > 0.0 {
        for side in [1.0f32, -1.0] {
            for dx in [-1.0f32, 0.0, 1.0] {
                for dz in [-0.6f32, 0.6] {
                    let zc = side * gl::MLG_Z + dz;
                    let zo = zc + 0.26 * dz.signum() * side.signum() * if dz * side > 0.0 { 1.0 } else { -1.0 };
                    if let Some(s) = c.pr(Vec3::new(gl::MLG_X + dx, GROUND + 0.69, zo)) {
                        let col = Color32::from_rgb(255, (160.0 - 110.0 * glow) as u8, 40);
                        c.p.circle_filled(s, 9.0, col.gamma_multiply(0.25 * glow));
                        c.p.circle_filled(s, 4.5, col.gamma_multiply(0.8 * glow));
                    }
                }
            }
        }
    }
    let (d_pred, t_pred) = gl::rollout(a_ab);
    pfd_ground(c, r.v, 0.0, 0.0);
    wheel_ecam(c, r.temp, true);
    let mut i = Info::new(&c.p, 390.0);
    i.head(format!("autobrake {name} – opóźnienie {} m/s² ({} g)", f(a_ab, 1), f(a_ab / 9.81, 2)), theme::PAPER);
    let (st, col) = if r.v <= 0.0 { ("samolot stoi – hamulce stygną", C_PITCH) } else if r.t < 1.0 { ("przyziemienie – koła się rozkręcają, wysuwają się spojlery", YELLOW) } else { ("hamowanie: tarcze zamieniają ruch w ciepło", ORANGE) };
    i.head(st, col);
    i.line(format!("prędkość {} kt ({} km/h) · droga {} m · czas {} s", f(r.v * 1.944, 0), f(r.v * 3.6, 0), f(r.dist, 0), f(r.t, 1)), theme::PAPER_2);
    i.line(format!("przewidywany dobieg: {} m w {} s · tarcze ok. {} °C", f(d_pred, 0), f(t_pred, 0), f(r.temp, 0)), theme::PAPER_2);
    let hist = c.app.tl.hist.clone();
    i.draw(70.0, move |pnt, rr| {
        pnt.rect_filled(rr, 6.0, Color32::from_white_alpha(8));
        let pts: Vec<Pos2> = hist.iter().enumerate().map(|(k, v)| pos2(rr.right() - (hist.len() - 1 - k) as f32 / 400.0 * rr.width(), rr.bottom() - 4.0 - v / gl::V_TD * (rr.height() - 10.0))).collect();
        if pts.len() > 1 {
            pnt.add(Shape::line(pts, Stroke::new(2.0_f32, SKY)));
        }
        super::engine_ui::txt(pnt, rr.left_top() + vec2(6.0, 2.0), egui::Align2::LEFT_TOP, "prędkość w czasie dobiegu", 10.0, theme::PAPER_3);
    });
    i.note("Hamują tylko koła główne – wszystkie dwanaście, tarczami z kompozytu węglowego. Układ przeciwpoślizgowy pilnuje, żeby żadne koło się nie zablokowało (jak ABS). Część opóźnienia dają odwracacze ciągu i opór spojlerów.");
    i.show(c.app, "Hamulce i autobrake");
}

/* ======================= sterowanie na ziemi ======================= */

fn steer(c: &Ctx, pr: &Params) {
    let sign = if pr.tiller >= 0.0 { 1.0 } else { -1.0 };
    let y = GROUND + 0.03;
    let w = |x: f32, z: f32| Vec3::new(x, y, z * sign);
    let line = |pts: &[Vec3], col: Color32, width: f32, dashed: bool| {
        let s: Vec<Pos2> = pts.iter().filter_map(|q| c.pw(*q)).collect();
        if s.len() < 2 {
            return;
        }
        if dashed {
            c.p.add(Shape::dashed_line(&s, Stroke::new(width, col), 7.0, 6.0));
        } else {
            c.p.add(Shape::line(s, Stroke::new(width, col)));
        }
    };
    let (lname, lw, pad) = gl::LEVELS[pr.lvl];
    let Some(u) = gl::u_turn(pr.tiller) else {
        let mut i = Info::new(&c.p, 380.0);
        i.head("koło przednie na wprost – samolot jedzie prosto", theme::PAPER);
        i.show(c.app, "Sterowanie na ziemi");
        return;
    };
    let zn = u.z_min - gl::EDGE_CLR;
    let x_end = gl::TURN_X - u.r.nose - 8.0;
    // nawierzchnia: pas i ewentualna zatoczka po stronie zakrętu
    let quad = |x0: f32, x1: f32, z0: f32, z1: f32| {
        let q: Vec<Pos2> = [w(x0, z0), w(x1, z0), w(x1, z1), w(x0, z1)].iter().filter_map(|p| c.pw(*p)).collect();
        if q.len() == 4 {
            c.p.add(Shape::convex_polygon(q, Color32::from_rgba_unmultiplied(70, 76, 84, 120), Stroke::new(2.0_f32, Color32::from_white_alpha(200))));
        }
    };
    quad(x_end, x_end + 170.0, zn, zn + lw);
    if pad > 0.0 {
        quad(x_end, x_end + gl::PAD_LEN, zn + lw, zn + lw + pad);
    }
    let zf = zn + lw + pad;
    line(&[w(x_end + 5.0, zn + lw / 2.0), w(x_end + 170.0, zn + lw / 2.0)], Color32::from_white_alpha(160), 2.0, true);
    // wymagany zapas od krawędzi (4,5 m)
    line(&[w(x_end + gl::EDGE_CLR, zn + gl::EDGE_CLR), w(x_end + 170.0, zn + gl::EDGE_CLR)], ORANGE, 1.6, true);
    line(&[w(x_end + gl::EDGE_CLR, zf - gl::EDGE_CLR), w(x_end + if pad > 0.0 { gl::PAD_LEN } else { 170.0 }, zf - gl::EDGE_CLR)], ORANGE, 1.6, true);
    // ślady: koło przednie, skrajne koła wózków, końcówki skrzydeł (przewidywane i przejechane)
    let th_now = c.app.tl.th;
    let tip = gl::tip();
    let tracks: [(f32, f32, Color32, &str); 5] = [
        (gl::NOSE_X, 0.0, YELLOW, "koło przednie"),
        (gl::MLG_X, gl::MAIN_OUT, SKY, ""),
        (gl::MLG_X, -gl::MAIN_OUT, SKY, ""),
        (tip.x, tip.z, PURPLE, "końcówka skrzydła"),
        (tip.x, -tip.z, PURPLE, ""),
    ];
    for (x, z, col, name) in tracks {
        let arc = |a: f32, b: f32| -> Vec<Vec3> {
            (0..=48).map(|k| {
                let th = a + (b - a) * k as f32 / 48.0;
                let (px, pz) = gl::turned(u.r.rc, th, x, z);
                w(px, pz)
            }).collect()
        };
        if pr.hint {
            line(&arc(0.0, std::f32::consts::PI), col.gamma_multiply(0.6), 1.6, true);
        }
        if th_now > 0.01 {
            line(&arc(0.0, th_now), col, 3.0, false);
        }
        if !name.is_empty() && pr.hint {
            let (px, pz) = gl::turned(u.r.rc, std::f32::consts::FRAC_PI_2, x, z);
            c.tag_w(w(px, pz) + Vec3::Y * 1.0, name, col);
        }
    }
    // środek zakrętu
    if let Some(s) = c.pw(w(gl::TURN_X, u.r.rc)) {
        c.p.circle_stroke(s, 6.0, Stroke::new(2.0_f32, C_YAW));
        c.tag_at(s + vec2(0.0, -16.0), "środek zakrętu", C_YAW);
    }
    let avail = lw + pad;
    let off = gl::first_off(&u, avail);
    if let Some((th, px, pz)) = off {
        if th_now >= th - 1e-3 {
            if let Some(s) = c.pw(w(px, pz)) {
                c.p.circle_stroke(s, 14.0, Stroke::new(3.0_f32, C_ROLL));
                c.tag_at(s + vec2(0.0, -24.0), "koło na trawie!", C_ROLL);
            }
        }
    }
    let mut i = Info::new(&c.p, 390.0);
    i.head(format!("skręt koła przedniego {}° w {} · {lname}", f(pr.tiller.abs(), 0), if sign > 0.0 { "lewo" } else { "prawo" }), theme::PAPER);
    i.line(format!("środek zakrętu {} m od osi kadłuba · łuk koła przedniego r = {} m · końcówki skrzydła r = {} m", f(u.r.rc, 1), f(u.r.nose, 1), f(u.r.tip, 1)), theme::PAPER_2);
    i.line(format!("do zawrócenia potrzeba {} m nawierzchni (z zapasem 4,5 m z obu stron), dostępne {} m", f(u.need, 0), f(avail, 0)), theme::PAPER_2);
    match off {
        None => i.head("samolot się mieści – zawraca bez zjeżdżania z nawierzchni", C_PITCH),
        Some((th, _, _)) => i.head(format!("nie zmieści się – koło zjeżdża z nawierzchni po obrocie o {}°", f(th.to_degrees(), 0)), C_ROLL),
    }
    i.note("Samolot nie jeździ do tyłu: obraca się wokół punktu na przedłużeniu nieskrętnych osi podwozia głównego. W ciasnych zakrętach tylne osie wózków skręcają w przeciwną stronę, żeby opony nie szorowały bokiem.");
    i.show(c.app, "Sterowanie na ziemi");
    let _ = Rect::NOTHING;
}
