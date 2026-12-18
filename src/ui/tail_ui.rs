//! Nakładki laboratoriów usterzenia: siły na skrzydłach i usterzeniu, środek ciężkości i punkt neutralny na
//! skali SCA, podmuchy, tor fugoidy, boczny napływ, pasażerowie i ładunek z arkuszem załadunkowym. Przeniesione
//! z wersji webowej i A350, wymiary dla A320 (bez ekranów kokpitu – nie ma ich w rogu sceny).

use eframe::egui::{pos2, vec2, Align2, Color32, Painter, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use super::lab::{f, txt, Ctx, Info, C_PITCH, C_ROLL, C_YAW, CG, ORANGE, PURPLE, SKY, YELLOW};
use super::theme;
use crate::model::a320;
use crate::tl::{self, Params};

/// Powiększenie paska SCA.
const MAC_ZOOM: f32 = 3.0;

pub(crate) const FUEL: Color32 = Color32::from_rgb(236, 72, 153);

impl Ctx<'_> {
    /// Znak środka ciężkości (koło w ćwiartkach).
    pub(crate) fn cg_mark(&self, q: Vec3, r: f32) {
        let Some(s) = self.pr(q) else { return };
        self.p.circle_filled(s, r, Color32::WHITE);
        let k = 12;
        for (q0, q1) in [(0.0f32, 0.25f32), (0.5, 0.75)] {
            let mut pts = vec![s];
            for i in 0..=k {
                let a = (q0 + (q1 - q0) * i as f32 / k as f32) * std::f32::consts::TAU;
                pts.push(s + vec2(a.cos(), -a.sin()) * r);
            }
            self.p.add(Shape::convex_polygon(pts, Color32::from_rgb(20, 22, 26), Stroke::NONE));
        }
        self.p.circle_stroke(s, r, Stroke::new(1.5_f32, Color32::from_rgb(20, 22, 26)));
    }
    pub(crate) fn np_mark(&self, q: Vec3) {
        let Some(s) = self.pr(q) else { return };
        let d = 7.0;
        self.p.add(Shape::convex_polygon(vec![s + vec2(0.0, -d), s + vec2(d, 0.0), s + vec2(0.0, d), s + vec2(-d, 0.0)], PURPLE, Stroke::new(1.0_f32, Color32::WHITE)));
    }
    /// Pasek SCA pod samolotem: zakresy (od, do, kolor) i znaczniki (ułamek, kolor, podpis). Cięciwa A320 ma
    /// tylko ok. 4 m, więc pasek jest powiększony ×3 wokół swojego środka.
    pub(crate) fn mac_bar(&self, y: f32, z: f32, ranges: &[(f32, f32, Color32)], marks: &[(f32, Color32, String)]) {
        let x = |fr: f32| tl::mac_x(0.5) + (fr - 0.5) * tl::mac().1 * MAC_ZOOM;
        let seg = |a: f32, b: f32, c: Color32, w: f32| {
            if let (Some(pa), Some(pb)) = (self.pr(Vec3::new(x(a), y, z)), self.pr(Vec3::new(x(b), y, z))) {
                self.p.line_segment([pa, pb], Stroke::new(w, c));
            }
        };
        seg(0.0, 1.0, Color32::from_rgb(71, 85, 105), 9.0);
        for (a, b, c) in ranges {
            seg(*a, *b, *c, 9.0);
        }
        for fr in [0.0f32, 0.25, 0.5, 0.75, 1.0] {
            if let Some(s) = self.pr(Vec3::new(x(fr), y, z)) {
                self.p.line_segment([s + vec2(0.0, -7.0), s + vec2(0.0, 7.0)], Stroke::new(1.0_f32, Color32::from_white_alpha(150)));
                txt(&self.p, s + vec2(0.0, 9.0), Align2::CENTER_TOP, format!("{:.0}%", fr * 100.0), 10.0, theme::PAPER_3);
            }
        }
        for (i, (fr, c, l)) in marks.iter().enumerate() {
            if let Some(s) = self.pr(Vec3::new(x(*fr), y, z)) {
                self.p.line_segment([s + vec2(0.0, -12.0), s + vec2(0.0, 6.0)], Stroke::new(3.0_f32, *c));
                if !l.is_empty() {
                    self.tag_at(s + vec2(0.0, 36.0 + 22.0 * i as f32), l, *c);
                }
            }
        }
        self.tag(Vec3::new(x(1.0) + 4.5, y, z), "SCA – średnia cięciwa skrzydła (skala ×3)", theme::PAPER_2);
    }
}

/// Przebieg w czasie (najnowsze z prawej), zakres ±range.
fn time_chart(p: &Painter, r: Rect, data: &[f32], c: Color32, range: f32, label: &str, n: usize) {
    p.rect_filled(r, 6.0, Color32::from_white_alpha(8));
    let mid = r.center().y;
    p.line_segment([pos2(r.left(), mid), pos2(r.right(), mid)], Stroke::new(1.0_f32, Color32::from_white_alpha(60)));
    let pts: Vec<Pos2> = data.iter().enumerate().map(|(i, v)| pos2(r.right() - (data.len() - 1 - i) as f32 / n as f32 * r.width(), mid - (v / range).clamp(-1.0, 1.0) * (r.height() / 2.0 - 6.0))).collect();
    if pts.len() > 1 {
        p.add(Shape::line(pts, Stroke::new(2.0_f32, c)));
    }
    txt(p, r.left_top() + vec2(6.0, 3.0), Align2::LEFT_TOP, label, 10.5, theme::PAPER_3);
}

/// Wskaźnik ślizgu (kulka w rurce).
fn slip_ball(p: &Painter, r: Rect, ball: f32) {
    let c = r.center();
    let tube = Rect::from_center_size(c, vec2(150.0, 18.0));
    p.rect_filled(tube, 9.0, Color32::from_white_alpha(14));
    for s in [-1.0f32, 1.0] {
        p.line_segment([c + vec2(s * 11.0, -9.0), c + vec2(s * 11.0, 9.0)], Stroke::new(1.5_f32, Color32::from_white_alpha(140)));
    }
    let col = if ball.abs() < 0.1 { C_PITCH } else { YELLOW };
    p.circle_filled(c + vec2(ball.clamp(-1.0, 1.0) * 62.0, 0.0), 7.5, col);
    txt(p, tube.right_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, "kulka ślizgu", 10.5, theme::PAPER_3);
}

pub(crate) fn adverse(c: &Ctx, pr: &Params) {
    let a = pr.ail;
    let m = &tl::YAW_MODES[pr.yaw_mode];
    let lift_l = 1.0 + 0.35 * a;
    let lift_r = 1.0 - 0.35 * a;
    let extra = if m.adverse < 1.0 { 0.3 * a.abs() } else { 0.0 };
    let drag_l = 0.45 + 0.45 * a.max(0.0) + if a < 0.0 { extra } else { 0.0 } + 0.1 * (-a).max(0.0);
    let drag_r = 0.45 + 0.45 * (-a).max(0.0) + if a > 0.0 { extra } else { 0.0 } + 0.1 * a.max(0.0);
    let yaw_t = a * 12.0 * m.adverse;
    // kierunek lotu (nie obraca się z samolotem)
    c.dashed(CG + Vec3::new(-2.5, 2.4, 0.0), CG + Vec3::new(-45.0, 2.4, 0.0), Color32::from_white_alpha(130), false);
    c.tag_w(CG + Vec3::new(-35.0, 3.6, 0.0), "kierunek lotu", theme::PAPER_2);
    let mz = Vec3::new(1.0, 1.0, -1.0);
    let lp = a320::wing_pt(9.5, 0.3, true) + Vec3::Y * 0.25;
    let tip = a320::wing_pt(15.5, 0.95, true) + Vec3::X * 0.6;
    c.arrow(lp, Vec3::Y * lift_l * 4.0, C_PITCH, 4.0);
    c.arrow(lp * mz, Vec3::Y * lift_r * 4.0, C_PITCH, 4.0);
    c.tag(lp + Vec3::Y * (lift_l * 4.0 + 0.8), &format!("L lewe {}%", f(lift_l * 100.0, 0)), C_PITCH);
    c.tag(lp * mz + Vec3::Y * (lift_r * 4.0 + 0.8), &format!("L prawe {}%", f(lift_r * 100.0, 0)), C_PITCH);
    c.arrow(tip, Vec3::X * drag_l * 5.5, ORANGE, 3.5);
    c.arrow(tip * mz, Vec3::X * drag_r * 5.5, ORANGE, 3.5);
    c.tag(tip + Vec3::new(1.2 + drag_l * 5.5, 0.7, 0.0), &format!("opór {}%", f(drag_l * 100.0, 0)), ORANGE);
    c.tag(tip * mz + Vec3::new(1.2 + drag_r * 5.5, 0.7, 0.0), &format!("opór {}%", f(drag_r * 100.0, 0)), ORANGE);
    if m.rudder && a.abs() > 0.02 {
        c.arrow(a320::fin_pt(8.5, 0.9, 0.0) + Vec3::Z * 0.2, Vec3::Z * a * 3.0, C_YAW, 3.5);
    }
    let ball = (a * m.adverse).clamp(-1.0, 1.0);
    let mut i = Info::new(&c.p);
    i.head(m.name, theme::PAPER);
    i.line(m.note, theme::PAPER_2);
    let (st, col) = if a.abs() < 0.02 {
        ("lot prosty".to_string(), C_PITCH)
    } else if yaw_t.abs() < 1.0 {
        ("nos prowadzi w stronę zakrętu".to_string(), C_PITCH)
    } else {
        (format!("nos ucieka {} – przeciwnie do przechylenia (β ≈ {}°)", if yaw_t > 0.0 { "w lewo" } else { "w prawo" }, f(yaw_t.abs(), 0)), YELLOW)
    };
    i.head(st, col);
    i.draw(26.0, move |p, r| slip_ball(p, r, ball));
    i.show(c.app, "Lotki i odchylenie niekorzystne");
}

pub(crate) fn balance(c: &Ctx, pr: &Params) {
    let xcg = pr.cg / 100.0;
    let b = tl::balance(xcg);
    let (st, col) = if b.sm < 0.0 {
        ("NIESTATECZNY – środek ciężkości za punktem neutralnym", C_ROLL)
    } else if b.sm < 0.05 {
        ("prawie obojętny – samolot „nerwowy”", YELLOW)
    } else if xcg < tl::FWD_LIM {
        ("stateczny, ale za ciężki na nos – brak steru do wyrównania", YELLOW)
    } else {
        ("stateczny", C_PITCH)
    };
    let x_cg = tl::mac_x(xcg);
    let x_ac = tl::mac_x(tl::X_AC);
    let ht = tl::htp_ac();
    const Z: f32 = 2.2;
    const S: f32 = 5.0;
    c.dashed(Vec3::new(x_cg, -2.6, Z), Vec3::new(x_cg, 2.4, Z), Color32::from_white_alpha(110), true);
    c.dashed(Vec3::new(x_ac, -2.6, Z), Vec3::new(x_ac, 2.4, Z), Color32::from_white_alpha(110), true);
    c.cg_mark(Vec3::new(x_cg, CG.y, Z), 9.0);
    c.arrow(Vec3::new(x_cg, -2.6, Z), Vec3::Y * -S, C_ROLL, 4.5);
    c.tag(Vec3::new(x_cg + 1.2, -2.6 - S - 0.5, Z), "Q – ciężar (100%)", C_ROLL);
    c.arrow(Vec3::new(x_ac, 2.4, Z), Vec3::Y * b.lw * S, C_PITCH, 4.5);
    c.tag(Vec3::new(x_ac - 1.4, 2.4 + b.lw * S + 0.7, Z), &format!("L skrzydła = {}% Q", f(b.lw * 100.0, 1)), C_PITCH);
    let tc = if b.lt < 0.0 { YELLOW } else { C_YAW };
    let sgn = if b.lt < 0.0 { -1.0 } else { 1.0 };
    c.arrow(ht + Vec3::Y * 0.4 * sgn, Vec3::Y * b.lt * S * 20.0, tc, 4.0);
    c.tag(ht + Vec3::new(1.2, b.lt * S * 20.0 + 0.8 * sgn, 0.0), &format!("usterzenie {} {}% Q (×20)", if b.lt < 0.0 { "↓ dociska" } else { "↑ unosi" }, f(b.lt.abs() * 100.0, 1)), tc);
    c.tag(Vec3::new(x_ac - 2.4, 0.9, Z), "moment profilu M₀ – nos w dół", PURPLE);
    c.mac_bar(-9.0, Z, &[(tl::FWD_LIM, tl::AFT_LIM, Color32::from_rgb(22, 163, 74)), (tl::X_NP, 1.0, Color32::from_rgb(185, 28, 28))], &[(tl::X_AC, C_PITCH, "środek aerodynamiczny 25%".into()), (tl::X_NP, PURPLE, format!("punkt neutralny {}%", f(tl::X_NP * 100.0, 0))), (xcg, col, format!("SC {}%", f(pr.cg, 0)))]);
    let mac = tl::mac().1;
    let mut i = Info::new(&c.p);
    i.head(st, col);
    i.line(format!("środek ciężkości {}% SCA (SCA = {} m) · zapas stateczności statycznej {}% SCA", f(pr.cg, 0), f(mac, 1), f(b.sm * 100.0, 0)), theme::PAPER_2);
    i.line(format!("usterzenie {} siłą {}% ciężaru, więc skrzydło niesie {}% ciężaru{}", if b.lt < 0.0 { "dociska ogon w dół" } else { "unosi ogon" }, f(b.lt.abs() * 100.0, 1), f(b.lw * 100.0, 1), if b.lw > 1.0 { " – to dodatkowy opór (opór wyważenia)." } else { "." }), theme::PAPER_2);
    let sm = b.sm;
    i.draw(150.0, move |p, r| cm_chart(p, r, sm, col));
    i.line(if sm > 0.0 { "nachylenie ujemne → moment przywraca trym" } else { "nachylenie dodatnie → moment pogłębia wytrącenie" }, col);
    i.show(c.app, "Równowaga momentów");
}

/// Moment pochylający Cm w funkcji kąta natarcia (−4°…14°) dla zapasu stateczności `sm`.
fn cm_chart(p: &Painter, r: Rect, sm: f32, c: Color32) {
    p.rect_filled(r, 6.0, Color32::from_white_alpha(8));
    let gx = |al: f32| r.left() + 10.0 + (al + 4.0) / 18.0 * (r.width() - 20.0);
    let gy = |cm: f32| r.center().y - cm / 0.3 * (r.height() / 2.0 - 12.0);
    p.line_segment([pos2(r.left() + 10.0, gy(0.0)), pos2(r.right() - 10.0, gy(0.0))], Stroke::new(1.0_f32, Color32::from_white_alpha(90)));
    let line = |s: f32, st: Stroke, dashed: bool| {
        let pts = [-4.0f32, 14.0].map(|al| pos2(gx(al), gy((-0.1 * s * (al - 4.0)).clamp(-0.3, 0.3))));
        if dashed {
            p.add(Shape::dashed_line(&pts, st, 5.0, 5.0));
        } else {
            p.line_segment([pts[0], pts[1]], st);
        }
    };
    line(tl::X_NP - tl::FWD_LIM, Stroke::new(1.0_f32, Color32::from_white_alpha(60)), true);
    line(tl::X_NP - tl::AFT_LIM, Stroke::new(1.0_f32, Color32::from_white_alpha(60)), true);
    line(sm, Stroke::new(3.0_f32, c), false);
    p.circle_filled(pos2(gx(4.0), gy(0.0)), 5.0, c);
    txt(p, pos2(gx(4.0) + 8.0, gy(0.0) - 6.0), Align2::LEFT_BOTTOM, "trym", 10.0, theme::PAPER_2);
    txt(p, r.left_top() + vec2(6.0, 3.0), Align2::LEFT_TOP, "+ nos w górę", 10.0, theme::PAPER_3);
    txt(p, r.left_bottom() + vec2(6.0, -3.0), Align2::LEFT_BOTTOM, "− nos w dół", 10.0, theme::PAPER_3);
    txt(p, r.right_bottom() + vec2(-6.0, -3.0), Align2::RIGHT_BOTTOM, "moment Cm w funkcji kąta natarcia α", 10.0, theme::PAPER_3);
}

pub(crate) fn gust(c: &Ctx, pr: &Params) {
    let s = &c.app.tl;
    let sm = tl::X_NP - pr.cg / 100.0;
    let w2 = tl::GUST_K * sm + if pr.fbw { 25.0 } else { 0.0 };
    let damp = 2.5 + if pr.fbw { 4.0 } else { 0.0 };
    let zeta = if w2 > 0.0 { damp / (2.0 * w2.sqrt()) } else { 0.0 };
    // podmuch wznoszący: smugi powietrza od dołu
    let sg = s.since_gust();
    if (0.0..0.9).contains(&sg) {
        let mut seed = 11u64;
        let mut rnd = || {
            seed = seed * 16807 % 2147483647;
            seed as f32 / 2147483647.0
        };
        let a = (1.0 - sg / 0.9).min(1.0);
        for k in 0..46 {
            let x0 = -17.0 + rnd() * 34.0;
            let z0 = -17.0 + rnd() * 34.0;
            let ph = (sg * 1.6 + k as f32 * 0.137).fract();
            let q0 = Vec3::new(x0 + ph * 8.0, -12.0 + ph * 18.0, z0);
            let q1 = q0 + Vec3::new(1.1, 2.6, 0.0);
            if let (Some(p0), Some(p1)) = (c.pw(q0), c.pw(q1)) {
                c.p.line_segment([p0, p1], Stroke::new(2.0_f32, SKY.gamma_multiply(0.9 * a)));
            }
        }
        c.tag_w(Vec3::new(-8.0, -9.0, 4.5), "podmuch wznoszący", SKY);
    }
    const Z: f32 = 2.2;
    let x_np = tl::mac_x(tl::X_NP);
    let x_cg = tl::mac_x(pr.cg / 100.0);
    c.cg_mark(Vec3::new(x_cg, CG.y, Z), 9.0);
    c.np_mark(Vec3::new(x_np, -2.6, Z));
    c.tag(Vec3::new(x_np + 0.6, -3.5, Z), "punkt neutralny", PURPLE);
    c.arrow(Vec3::new(x_np, 2.4, Z), Vec3::Y * (s.a * 0.45).clamp(-5.0, 5.0), if sm > 0.0 { C_PITCH } else { C_ROLL }, 4.0);
    if pr.fbw {
        let ht = tl::htp_ac();
        c.arrow(ht + Vec3::Y * 0.4, Vec3::Y * (-s.a * 0.35).clamp(-3.5, 3.5), PURPLE, 3.5);
    }
    let mut i = Info::new(&c.p);
    let (st, col) = if s.lost >= 0.0 {
        ("wytrącenie narasta – samolot wymyka się spod kontroli", C_ROLL)
    } else if w2 <= 0.0 {
        ("niestateczny – wychylenie rośnie wykładniczo", C_ROLL)
    } else if sm < 0.0 {
        ("aerodynamicznie niestateczny, stabilizowany przez komputer", YELLOW)
    } else if zeta >= 1.0 {
        ("stateczny, ruch przetłumiony", C_PITCH)
    } else {
        ("stateczny – gasnące wahania", C_PITCH)
    };
    i.head(st, col);
    i.line(
        format!(
            "środek ciężkości {}% SCA · zapas {}% · {}",
            f(pr.cg, 0),
            f(sm * 100.0, 0),
            if w2 > 0.0 { format!("okres wahań ≈ {} s, tłumienie ζ = {}", f(std::f32::consts::TAU / w2.sqrt(), 1), f(zeta, 2)) } else { "brak położenia równowagi".into() }
        ),
        theme::PAPER_2,
    );
    let hist = s.hist.clone();
    let lab = format!("zmiana pochylenia Δθ(t) – teraz {}°", f(s.a, 1));
    let hc = if w2 > 0.0 { C_PITCH } else { C_ROLL };
    i.draw(80.0, move |p, r| time_chart(p, r, &hist, hc, 30.0, &lab, 270));
    let (a, b, y, de, da, dr) = (s.a, s.b, s.y, s.de, s.da, s.dr);
    i.draw(36.0, move |p, r| {
        let cw = r.width() / 3.0;
        for (k, (t1, c1, t2)) in [
            (format!("pochylenie {}°", f(a, 1)), C_PITCH, format!("ster wys. {}°", f(de.abs().to_degrees(), 0))),
            (format!("przechylenie {}°", f(b, 1)), C_ROLL, format!("lotki {}°", f(da.abs().to_degrees(), 0))),
            (format!("odchylenie {}°", f(y, 1)), C_YAW, format!("ster kier. {}°", f(dr.abs().to_degrees(), 0))),
        ]
        .into_iter()
        .enumerate()
        {
            let x = r.left() + cw * k as f32;
            txt(p, pos2(x, r.top()), Align2::LEFT_TOP, t1, 11.5, c1);
            txt(p, pos2(x, r.top() + 17.0), Align2::LEFT_TOP, t2, 11.5, theme::PAPER_2);
        }
    });
    i.note(format!(
        "Czas płynie 2× wolniej. Strzałka nad fioletowym znacznikiem to przyrost siły nośnej – działa w punkcie neutralnym. Gdy leży on za środkiem ciężkości, siła obraca nos z powrotem (zielona), gdy przed – pogłębia wytrącenie (czerwona).{}",
        if pr.fbw {
            " Komputer sam koryguje wszystkie trzy osie: ster wysokości (fioletowa strzałka na ogonie), lotki ze spoilerami i ster kierunku, a sidestick pilota stoi pośrodku."
        } else {
            " Bez komputera stery stoją: pochylenie wraca dzięki stateczności, przechylenie zostaje, a odchylenie się waha."
        }
    ));
    i.show(c.app, "Podmuch: stateczność dynamiczna");
}

pub(crate) fn phugoid(c: &Ctx, pr: &Params) {
    let s = &c.app.tl;
    let (_, per, zeta) = tl::phugoid(pr.v_kmh, pr.ld);
    let v = pr.v_kmh / 3.6;
    const SPAN: f32 = 40.0;
    // tor lotu za samolotem (najnowszy punkt przy samolocie)
    let l = s.hist.len();
    let pts: Vec<Pos2> = (0..l).filter_map(|i| c.pw(Vec3::new(CG.x + i as f32 / tl::PH_HIST as f32 * 1.6 * SPAN, CG.y + s.hist[l - 1 - i] * tl::PH_KV, 0.0))).collect();
    if pts.len() > 1 {
        c.p.add(Shape::line(pts, Stroke::new(2.5_f32, SKY)));
    }
    let y_top = CG.y + tl::PH_A * tl::PH_KV;
    let y_bot = CG.y - tl::PH_A * tl::PH_KV;
    c.dashed(Vec3::new(-50.0, CG.y, 0.0), Vec3::new(70.0, CG.y, 0.0), Color32::from_white_alpha(80), false);
    c.dashed(Vec3::new(-11.0, y_top, 0.0), Vec3::new(70.0, y_top, 0.0), YELLOW.gamma_multiply(0.35), false);
    c.dashed(Vec3::new(-11.0, y_bot, 0.0), Vec3::new(70.0, y_bot, 0.0), SKY.gamma_multiply(0.35), false);
    c.tag_w(Vec3::new(52.0, CG.y + 0.7, 0.0), "wysokość wyważenia", Color32::from_rgb(148, 163, 184));
    c.tag_w(Vec3::new(38.0, y_top + 0.8, 0.0), "szczyt: wyżej i najwolniej", YELLOW);
    c.tag_w(Vec3::new(38.0, y_bot - 0.8, 0.0), "dołek: niżej i najszybciej", SKY);
    if s.since_kick(pr) < 0.25 {
        c.tag_w(Vec3::new(CG.x - 17.0, CG.y + 4.0, 0.0), "podmuch – samolot przyspieszył", ORANGE);
    }
    let dv = -tl::G0 * s.h / v;
    let ek = 0.5 * (v + dv).powi(2) - 0.5 * v * v;
    let ep = tl::G0 * s.h;
    let emax = tl::G0 * tl::PH_A;
    let half = if zeta > 0.0 { 2f32.ln() / (std::f32::consts::TAU * zeta) } else { f32::INFINITY };
    let mut i = Info::new(&c.p);
    let (h, hd) = (s.h, s.hd);
    i.draw(70.0, move |p, r| {
        txt(p, r.left_top(), Align2::LEFT_TOP, format!("prędkość {} km/h ({}{})", f((v + dv) * 3.6, 0), if dv >= 0.0 { "+" } else { "−" }, f(dv.abs() * 3.6, 0)), 12.5, YELLOW);
        txt(p, r.left_top() + vec2(0.0, 20.0), Align2::LEFT_TOP, format!("wysokość {}{} m · pionowo {} m/s", if h >= 0.0 { "+" } else { "−" }, f(h.abs(), 0), f(hd, 1)), 12.5, SKY);
        for (k, (e, cl, lab)) in [(ek, YELLOW, "kinetyczna"), (ep, SKY, "potencjalna")].into_iter().enumerate() {
            let x = r.right() - 130.0 + k as f32 * 66.0;
            let bar = Rect::from_min_size(pos2(x + 13.0, r.top()), vec2(34.0, 54.0));
            p.rect_filled(bar, 4.0, Color32::from_white_alpha(12));
            let mid = bar.center().y;
            p.line_segment([pos2(bar.left(), mid), pos2(bar.right(), mid)], Stroke::new(1.0_f32, Color32::from_white_alpha(80)));
            let hh = (e / emax).clamp(-1.0, 1.0) * 25.0;
            p.rect_filled(Rect::from_two_pos(pos2(bar.left() + 3.0, mid), pos2(bar.right() - 3.0, mid - hh)), 3.0, cl);
            txt(p, pos2(bar.center().x, bar.bottom() + 2.0), Align2::CENTER_TOP, lab, 10.0, cl);
        }
    });
    i.note(format!("animacja przyspieszona ×{} · pion na rysunku powiększony", f(per / tl::PH_VIS_T, 1)));
    i.line(format!("okres fugoidy T ≈ π·√2·v / g = {} s (przy {} km/h)", f(per, 0), f(pr.v_kmh, 0)), theme::PAPER);
    i.line(format!("tłumienie ζ ≈ 1 / (√2 · L/D) = {} · amplituda maleje o połowę po ok. {} okresach", f(zeta, 3), if half.is_finite() { f(half, 1) } else { "∞".into() }), theme::PAPER_2);
    i.note("Suma energii prawie się nie zmienia – samolot wymienia prędkość na wysokość i z powrotem. Wzory Lanchestera (1908): przybliżone, ale zaskakująco dobre dla samolotów pasażerskich.");
    i.show(c.app, "Fugoida");
}

pub(crate) fn lateral(c: &Ctx, pr: &Params) {
    let s = &c.app.tl;
    let roll = pr.exp == 0;
    let g_eff = pr.g_eff();
    let nb = pr.n_beta();
    if roll {
        // boczny napływ: smugi z ukosa od strony opuszczonego skrzydła
        let th = (0.3 * (s.phi / 30.0).clamp(-1.0, 1.0)).atan();
        let dir = Vec3::new(th.cos(), 0.0, th.sin());
        let mut seed = 5u64;
        let mut rnd = || {
            seed = seed * 16807 % 2147483647;
            seed as f32 / 2147483647.0
        };
        let t = c.app.time as f32;
        for _ in 0..60 {
            let y0 = -6.0 + rnd() * 12.0;
            let z0 = -22.0 + rnd() * 44.0;
            let ph = (t * 0.3 + rnd()).fract();
            let q = Vec3::new(0.0, y0, z0) + dir * (-34.0 + ph * 72.0);
            if let (Some(a), Some(b)) = (c.pw(q), c.pw(q + dir * 4.5)) {
                c.p.line_segment([a, b], Stroke::new(1.6_f32, Color32::from_rgba_unmultiplied(155, 215, 255, 120)));
            }
        }
        let beta = s.phi.abs() * 0.5;
        let da = beta * g_eff.to_radians().sin();
        if beta > 0.6 {
            // samolot przechylony w prawo (φ > 0) – opuszczone prawe skrzydło (−z)
            let low_z = if s.phi >= 0.0 { -1.0 } else { 1.0 };
            let lp = a320::wing_pt(9.0, 0.3, true) + Vec3::Y * 0.35;
            let low = lp * Vec3::new(1.0, 1.0, low_z);
            let high = lp * Vec3::new(1.0, 1.0, -low_z);
            let dl = da.clamp(-0.7, 0.7);
            let ok = g_eff > 0.0;
            let lc = if ok { C_PITCH } else if g_eff < 0.0 { C_ROLL } else { YELLOW };
            c.arrow(low, Vec3::Y * 3.5 * (1.0 + dl), lc, 4.5);
            c.arrow(high, Vec3::Y * 3.5 * (1.0 - dl), C_PITCH, 4.5);
            c.tag(low + Vec3::Y * (3.5 * (1.0 + dl) + 0.8), &format!("opuszczone skrzydło: Δα {}{}°", if da >= 0.0 { "+" } else { "−" }, f(da.abs(), 1)), lc);
            c.tag(high + Vec3::Y * (3.5 * (1.0 - dl) + 0.8), &format!("uniesione: Δα {}{}°", if da >= 0.0 { "−" } else { "+" }, f(da.abs(), 1)), theme::PAPER);
            c.tag(Vec3::new(-3.5, -3.0, low_z * 16.0), &format!("boczny napływ – ślizg β ≈ {}°", f(beta, 0)), SKY);
        }
    } else {
        c.dashed(CG + Vec3::new(-2.5, 3.5, 0.0), CG + Vec3::new(-40.0, 3.5, 0.0), Color32::from_white_alpha(115), false);
        c.tag_w(CG + Vec3::new(-32.0, 4.6, 0.0), "kierunek lotu i napływu", theme::PAPER_2);
        if s.psi.abs() > 0.6 {
            let vt = tl::vtp_ac();
            let fin_f = (pr.fin * s.psi * 0.3).clamp(-5.5, 5.5);
            let fus_f = (0.35 * s.psi * 0.3).clamp(-5.5, 5.5);
            if pr.fin > 0.05 {
                c.arrow(vt, Vec3::Z * fin_f, C_YAW, 4.5);
                c.tag(vt + Vec3::new(0.0, 1.2, fin_f + fin_f.signum() * 0.9), "statecznik: siła boczna przywraca nos", C_YAW);
            }
            c.arrow(Vec3::new(-14.0, 0.8, 0.0), Vec3::Z * fus_f, ORANGE, 3.5);
            c.tag(Vec3::new(-14.0, 2.0, fus_f + fus_f.signum() * 0.9), "kadłub z przodu – obraca dalej", ORANGE);
        }
    }
    let mut i = Info::new(&c.p);
    let hist = s.hist.clone();
    if roll {
        let (lname, leff) = tl::LAYOUTS[pr.layout];
        let ok = g_eff > 0.0;
        i.head(
            format!(
                "{lname}, wznios {}°{} → wznios efektywny {}°",
                f(pr.dih, 1),
                if leff != 0.0 { format!(" {} {}° (położenie skrzydła)", if leff > 0.0 { "+" } else { "−" }, f(leff.abs(), 0)) } else { String::new() },
                f(g_eff, 1)
            ),
            theme::PAPER,
        );
        let (st, col) = if s.hold >= 0.0 {
            ("przechylenie narasta – samolot sam się nie wyprostuje", C_ROLL)
        } else if ok {
            ("stateczny poprzecznie – samolot sam wraca do poziomu", C_PITCH)
        } else if g_eff < 0.0 {
            ("niestateczny – przechylenie narasta", C_ROLL)
        } else {
            ("obojętny – przechylenie zostaje", YELLOW)
        };
        i.head(st, col);
        let beta = s.phi.abs() * 0.5;
        i.line(format!("przechylenie φ = {}° · ślizg β ≈ {}° · zmiana kąta natarcia skrzydeł ±{}°", f(s.phi.abs(), 1), f(beta, 1), f((beta * g_eff.to_radians().sin()).abs(), 2)), theme::PAPER_2);
        let hc = if ok { C_PITCH } else { C_ROLL };
        i.draw(80.0, move |p, r| time_chart(p, r, &hist, hc, 45.0, "przechylenie φ(t) – co 8 s podmuch przechyla samolot", 240));
        i.note("Górnopłat działa jak wahadło: kadłub „wisi” pod skrzydłem i dodaje ok. 3° wzniosu, dolnopłat odejmuje. A320 to dolnopłat z wzniosem ok. 5°. Różnica długości zielonych strzałek jest na rysunku przesadzona – w rzeczywistości to kilka procent siły nośnej, ale na rozpiętości 34 m daje duży moment.");
    } else {
        let ok = nb > 0.0;
        i.head(format!("statecznik pionowy ×{} kontra kadłub (ok. ×0,35)", f(pr.fin, 2)), theme::PAPER);
        let (st, col) = if s.hold >= 0.0 {
            ("samolot obraca się bokiem – statecznik za mały", C_ROLL)
        } else if ok {
            ("stateczny kierunkowo – nos wraca w stronę napływu", C_PITCH)
        } else {
            ("niestateczny kierunkowo – kadłub przeważa", C_ROLL)
        };
        i.head(st, col);
        i.line(format!("kąt ślizgu β = {}° · siła statecznika ×{}, kadłuba ×0,35", f(s.psi.abs(), 1), f(pr.fin, 2)), theme::PAPER_2);
        let hc = if ok { C_PITCH } else { C_ROLL };
        i.draw(80.0, move |p, r| time_chart(p, r, &hist, hc, 40.0, "kąt ślizgu β(t) – co 8 s podmuch obraca nos", 240));
        i.note("Statecznik leży daleko za środkiem ciężkości – jego siła boczna ma długie ramię i obraca nos z powrotem pod wiatr (efekt wiatrowskazu). Przód kadłuba działa odwrotnie. Wielkość statecznika zmienia tu tylko obliczenia – model samolotu zostaje ten sam.");
    }
    i.show(c.app, "Wznios i statecznik pionowy");
}

pub(crate) fn mass(c: &Ctx) {
    let ld = tl::loading(&c.app.target);
    // pasażerowie prześwietleni przez kadłub
    for (z, n) in [(&tl::FRONT, ld.pax_f), (&tl::REAR, ld.pax_r)] {
        for (k, q) in tl::seats(z).iter().enumerate() {
            if let Some(s) = c.pr(*q) {
                let on = tl::taken(k, n, z.max);
                c.p.circle_filled(s, if on { 3.2 } else { 2.4 }, if on { C_YAW } else { Color32::from_rgb(51, 65, 85) });
            }
        }
    }
    let roof = a320::pt(0.0, 6.6, 0.0).y;
    for (z, n, name) in [(&tl::FRONT, ld.pax_f, "rzędy 1–12"), (&tl::REAR, ld.pax_r, "rzędy 13–30")] {
        let (x0, x1) = z.span();
        c.tag(Vec3::new((x0 + x1) / 2.0, roof, 0.0), &format!("{name}: {n}/{}", z.max), C_YAW);
    }
    // luki: obrys i wypełnienie od środka (przekrój podłużny)
    let hy = a320::pt(0.0, crate::model::a320_cabin::HOLD_FLOOR, 0.0).y;
    for ((x0, x1, max), kg, name) in [(tl::fwd_hold(), ld.cargo_f, "luk przedni"), (tl::aft_hold(), ld.cargo_r, "luk tylny")] {
        let quad = |a: f32, b: f32| -> Option<Vec<Pos2>> { [Vec3::new(a, hy, 0.0), Vec3::new(b, hy, 0.0), Vec3::new(b, hy + 1.1, 0.0), Vec3::new(a, hy + 1.1, 0.0)].iter().map(|q| c.pr(*q)).collect() };
        if let Some(q) = quad(x0, x1) {
            c.p.add(Shape::convex_polygon(q, ORANGE.gamma_multiply(0.12), Stroke::new(1.5_f32, ORANGE.gamma_multiply(0.7))));
        }
        let fr = (kg / max).clamp(0.0, 1.0);
        let (m, l) = ((x0 + x1) / 2.0, (x1 - x0) / 2.0 * fr);
        if fr > 0.005 {
            if let Some(q) = quad(m - l, m + l) {
                c.p.add(Shape::convex_polygon(q, ORANGE.gamma_multiply(0.6), Stroke::NONE));
            }
        }
        c.tag(Vec3::new(m, hy + 1.5, 2.2), &format!("{name} {} t", f(kg / 1000.0, 1)), ORANGE);
    }
    c.tag(a320::wing_pt(10.0, 0.4, true) + Vec3::Y * 0.8, &format!("zbiorniki w skrzydłach 2 × {} t", f(ld.fs.wing / 1000.0, 1)), FUEL);
    c.tag(Vec3::new(ld.fs.center_x, hy - 0.9, 0.0), &format!("zbiornik centralny {} t", f(ld.fs.center / 1000.0, 1)), FUEL);
    let ct = if ld.ok_t { C_PITCH } else { C_ROLL };
    let cz = if ld.ok_z { C_YAW } else { C_ROLL };
    c.arrow(Vec3::new(ld.tow_x, roof + 3.6, 0.0), Vec3::Y * -3.0, ct, 4.5);
    c.tag(Vec3::new(ld.tow_x, roof + 4.3, 0.0), &format!("SC startowy {}% SCA", f(ld.tow_cg, 1)), ct);
    c.arrow(Vec3::new(ld.zfw_x, roof + 2.2, 1.2), Vec3::Y * -1.9, cz, 3.5);
    c.tag(Vec3::new(ld.zfw_x, roof + 2.8, 1.2), &format!("SC bez paliwa {}%", f(ld.zfw_cg, 1)), cz);
    c.mac_bar(a320::GROUND + 0.12, 5.0, &[(0.17, 0.41, Color32::from_rgb(22, 163, 74))], &[(ld.tow_cg / 100.0, ct, "TOW".into()), (ld.zfw_cg / 100.0, cz, "ZFW".into())]);
    let trim = ld.trim;
    let mut i = Info::new(&c.p);
    let ok = ld.ok_z && ld.ok_t;
    i.head(if ok { "załadunek w granicach – można lecieć" } else { "POZA OBWIEDNIĄ – trzeba przenieść ładunek" }, if ok { C_PITCH } else { C_ROLL });
    i.line(format!("masa bez paliwa (ZFW) {} t · SC {}% SCA{}", f(ld.zfw / 1000.0, 1), f(ld.zfw_cg, 1), if ld.zfw > tl::MZFW { " · przekroczona MZFW!" } else { "" }), if ld.ok_z { theme::PAPER } else { C_ROLL });
    i.line(format!("masa startowa (TOW) {} t · SC {}% SCA{}", f(ld.tow / 1000.0, 1), f(ld.tow_cg, 1), if ld.tow > tl::MTOW { " · przekroczona MTOW!" } else { "" }), if ld.ok_t { theme::PAPER } else { C_ROLL });
    i.line(format!("paliwo {} t: skrzydła 2 × {} t ({}%), centralny {} t ({}%) · SC paliwa {}% SCA", f(ld.fuel / 1000.0, 1), f(ld.fs.wing / 1000.0, 1), f(ld.fs.fw * 100.0, 0), f(ld.fs.center / 1000.0, 1), f(ld.fs.fc * 100.0, 0), f(tl::pct_of(ld.fs.x), 0)), FUEL);
    i.line(format!("trymer statecznika do startu: {} {}", f(trim.abs(), 1), if trim >= 0.0 { "UP (nos w górę)" } else { "DN (nos w dół)" }), YELLOW);
    let (zc, zm, tc, tm, okz, okt) = (ld.zfw_cg, ld.zfw / 1000.0, ld.tow_cg, ld.tow / 1000.0, ld.ok_z, ld.ok_t);
    i.draw(170.0, move |p, r| envelope(p, r, (zc, zm, okz), (tc, tm, okt)));
    let side = if ld.tow_cg < 17.0 || ld.zfw_cg < 17.0 {
        "za daleko do przodu – przy wyrównaniu nad pasem może zabraknąć steru wysokości"
    } else if ld.tow_cg > 41.0 || ld.zfw_cg > 41.0 {
        "za daleko do tyłu – samolot niestateczny, a na ziemi może nawet usiąść na ogonie"
    } else {
        ""
    };
    if !side.is_empty() {
        i.head(side, C_ROLL);
    }
    i.note("SC = Σ(masa · ramię) / Σ masa, przeliczony na % SCA. Paliwo najpierw trafia do zbiorników w skrzydłach, nadmiar do centralnego; w locie zużywa się najpierw centralny. Skrzydło ma skos, więc kolejne tony paliwa trafiają coraz dalej do tyłu. Dane przybliżone dla A320ceo (180 miejsc, pasażer z bagażem 95 kg, MZFW 62,5 t, MTOW 78 t).");
    i.show(c.app, "Masa i wyważenie");
}

/// Obwiednia środka ciężkości (%SCA × masa) z punktami ZFW (koło) i TOW (kwadrat).
fn envelope(p: &Painter, r: Rect, z: (f32, f32, bool), t: (f32, f32, bool)) {
    p.rect_filled(r, 6.0, Color32::from_white_alpha(8));
    let gx = |pc: f32| r.left() + 34.0 + (pc - 5.0) / 50.0 * (r.width() - 44.0);
    let gy = |m: f32| r.bottom() - 18.0 - (m - 36.0) / 46.0 * (r.height() - 30.0);
    for m in [40.0f32, 50.0, 60.0, 70.0, 80.0] {
        p.line_segment([pos2(gx(5.0), gy(m)), pos2(r.right() - 10.0, gy(m))], Stroke::new(1.0_f32, Color32::from_white_alpha(18)));
        txt(p, pos2(gx(5.0) - 4.0, gy(m)), Align2::RIGHT_CENTER, format!("{m:.0} t"), 9.5, theme::PAPER_3);
    }
    for pc in [10.0f32, 20.0, 30.0, 40.0, 50.0] {
        txt(p, pos2(gx(pc), r.bottom() - 3.0), Align2::CENTER_BOTTOM, format!("{pc:.0}%"), 9.5, theme::PAPER_3);
    }
    let poly: Vec<Pos2> = tl::ENVELOPE.iter().map(|&(a, b)| pos2(gx(a), gy(b))).collect();
    let mut closed = poly.clone();
    closed.push(poly[0]);
    p.add(Shape::line(closed, Stroke::new(2.0_f32, C_PITCH)));
    p.add(Shape::dashed_line(&[pos2(gx(17.0), gy(tl::MZFW / 1000.0)), pos2(gx(41.0), gy(tl::MZFW / 1000.0))], Stroke::new(1.5_f32, YELLOW), 5.0, 4.0));
    txt(p, pos2(gx(41.0) + 3.0, gy(tl::MZFW / 1000.0)), Align2::LEFT_CENTER, "MZFW", 9.5, YELLOW);
    txt(p, pos2(gx(37.0) + 3.0, gy(tl::MTOW / 1000.0) - 2.0), Align2::LEFT_BOTTOM, "MTOW", 9.5, C_PITCH);
    let cz = pos2(gx(z.0.clamp(5.0, 55.0)), gy(z.1.clamp(36.0, 82.0)));
    let ct = pos2(gx(t.0.clamp(5.0, 55.0)), gy(t.1.clamp(36.0, 82.0)));
    p.add(Shape::dashed_line(&[cz, ct], Stroke::new(2.0_f32, Color32::from_rgb(167, 139, 250)), 4.0, 4.0));
    p.circle_filled(cz, 6.0, if z.2 { C_YAW } else { C_ROLL });
    p.rect_filled(Rect::from_center_size(ct, vec2(12.0, 12.0)), 0.0, if t.2 { C_PITCH } else { C_ROLL });
}
