//! Kokpit: obraz sześciu ekranów narysowany na ekranach w kokpicie (PFD, ND, ECAM, MEMO, OIT, mapa),
//! powiększony ekran w doku, panel autopilota (FCU), panel górny i dźwignie ciągu oraz opis czynności.

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Stroke};

use super::cockpit::{col, ecam, mfd, nd, pfd, Dock, Scr};
use super::theme;
use crate::app::App;
use crate::ck::{self, CkMode, CkState};
use crate::model::cockpit::{du_point, DUS};
use crate::render::screens::{Quad, ATLAS};

pub fn ck_state(app: &App) -> Option<(CkMode, i32, CkState, f32)> {
    let m = app.tab().ck?;
    let scn = app.target.e(crate::lesson::EP::CkScn).round() as i32;
    let run = app.target.on(crate::lesson::EP::Run);
    let t = if run { app.ck_t } else { -1.0 };
    Some((m, scn, ck::state(m, scn, t), t))
}

pub fn pfd_of(s: &CkState, time: f32) -> pfd::Pfd {
    pfd::Pfd {
        pitch: s.pitch,
        bank: s.bank,
        ias: s.ias,
        ias_target: Some(s.spd_sel),
        mach: s.mach,
        vls: (!s.ground).then_some(if s.flaps > 0.5 { 132.0 } else { 210.0 }),
        v_alpha_prot: (!s.ground && s.flaps < 0.5).then_some(190.0),
        v_alpha_max: (!s.ground && s.flaps < 0.5).then_some(175.0),
        vmax: Some(if s.flaps > 0.5 { 186.0 } else if s.flaps > 0.1 { 230.0 } else { 340.0 }),
        alt: s.alt,
        alt_sel: Some(s.alt_sel),
        vs: s.vs,
        heading: s.hdg,
        track: Some(s.hdg),
        qnh: (s.alt < 10000.0).then_some(1013.0),
        fma: s.fma,
        ra: (s.alt < 2500.0).then_some(s.alt),
        fd: if s.ground && s.ias < 1.0 { None } else { Some((0.0, 0.0)) },
        time,
        ..Default::default()
    }
}

pub fn nd_of(s: &CkState) -> nd::Nd {
    nd::Nd {
        ac: crate::radar::Ac { x: 0.0, y: 0.0, hdg: 0.0, alt: s.alt },
        base_hdg: s.hdg,
        range: s.nd_range,
        gs: if s.ground { s.ias } else { s.ias * 1.7 },
        tas: if s.ground { s.ias } else { s.ias * 1.68 },
        wind: if s.ground { (250.0, 8.0) } else { (270.0, 45.0) },
        target: "RIVAK",
        route: vec![(0.0, -10.0), (0.0, 30.0), (12.0, 70.0), (12.0, 160.0)],
        wpts: vec![nd::Wpt { name: "ABLOG", x: 0.0, y: 30.0 }, nd::Wpt { name: "RIVAK", x: 12.0, y: 70.0 }],
        mora: Some(29),
        vor: Some([("BUK", 38), ("BKT", 41)]),
        ..Default::default()
    }
}

pub fn ecam_of(s: &CkState, time: f32) -> ecam::Ecam {
    let e = ecam::EngData { ff: if s.n1 > 1.0 { 600.0 + 25.0 * s.n1 } else { 0.0 }, n2: s.n2 * 0.93, n3: s.n2, oil_q: 18.5, oil_t: if s.n2 > 1.0 { 90.0 } else { 18.0 }, oil_p: if s.n2 > 1.0 { 48.0 } else { 0.0 }, vib: [0.3, 0.2, 0.2] };
    ecam::Ecam {
        thr_mode: if s.ground && s.thr_lever < 0.5 { None } else { Some(if s.ground || s.alt < 2000.0 { ("FLX", 91.0) } else { ("CLB", 92.4) }) },
        n1: (s.n1, s.n1),
        egt: (s.egt, s.egt + 4.0),
        memo: s.memo.iter().map(|m| (m.to_string(), col::GREEN)).collect(),
        warning: s.warning.as_ref().map(|(t, l, master)| ecam::Warning { title: t.to_string(), color: col::RED, lines: l.iter().map(|x| x.to_string()).collect(), master: *master }),
        page: Some(ecam::SdPage::Eng([e, e])),
        tat: if s.ground { 18.0 } else { -36.0 },
        sat: if s.ground { 18.0 } else { -66.0 },
        isa: 3.0,
        flt: if s.ground { "00:00".into() } else { "02:14".into() },
        gw: Some(310000.0),
        gwcg: Some(29.1),
        fob: Some(98000.0),
        time,
        ..Default::default()
    }
}

/// Format ekranu: miejsce w atlasie (piksele) – rozmiary jak kanwy w dawnej wersji.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fmt {
    Pfd,
    Nd,
    Ecam,
    Memo,
    Fpln,
    Mfd,
    Mbx,
    Vd,
    Oit,
    Map,
    Isis,
}

impl Fmt {
    fn rect(self) -> [f32; 4] {
        match self {
            Fmt::Pfd => [0.0, 0.0, 720.0, 660.0],
            Fmt::Nd => [720.0, 0.0, 720.0, 660.0],
            Fmt::Ecam => [1440.0, 0.0, 720.0, 960.0],
            Fmt::Memo => [2160.0, 0.0, 360.0, 480.0],
            Fmt::Fpln => [2160.0, 480.0, 360.0, 480.0],
            Fmt::Mfd => [2160.0, 960.0, 360.0, 480.0],
            Fmt::Mbx => [0.0, 664.0, 520.0, 230.0],
            Fmt::Vd => [524.0, 664.0, 520.0, 230.0],
            Fmt::Oit => [0.0, 964.0, 760.0, 480.0],
            Fmt::Map => [764.0, 964.0, 760.0, 480.0],
            Fmt::Isis => [1528.0, 964.0, 200.0, 200.0],
        }
    }
    fn r(self) -> Rect {
        let q = self.rect();
        Rect::from_min_size(pos2(q[0], q[1]), vec2(q[2], q[3]))
    }
}

/// Wycinek ekranu w kokpicie: który format, środek i rozmiar na szybie DU (m) – jak w dawnej wersji: ekran
/// 0,372 × 0,214 m dzielony na dwa formaty obok siebie, u pilotów pod nimi pasy dolnych sekcji.
struct Part {
    du: usize,
    fmt: Fmt,
    c: (f32, f32),
    s: (f32, f32),
    id: &'static str,
}

fn layout() -> Vec<Part> {
    const W: f32 = 0.184;
    const X: f32 = 0.094;
    let mut v = Vec::new();
    let mut split = |du: usize, l: (Fmt, &'static str), r: (Fmt, &'static str), lo: Option<[(Fmt, &'static str); 2]>| {
        if let Some(lo) = lo {
            v.push(Part { du, fmt: l.0, c: (-X, 0.036), s: (W, 0.142), id: l.1 });
            v.push(Part { du, fmt: r.0, c: (X, 0.036), s: (W, 0.142), id: r.1 });
            v.push(Part { du, fmt: lo[0].0, c: (-X, -0.073), s: (W, 0.068), id: lo[0].1 });
            v.push(Part { du, fmt: lo[1].0, c: (X, -0.073), s: (W, 0.068), id: lo[1].1 });
        } else {
            v.push(Part { du, fmt: l.0, c: (-X, 0.0), s: (W, 0.214), id: l.1 });
            v.push(Part { du, fmt: r.0, c: (X, 0.0), s: (W, 0.214), id: r.1 });
        }
    };
    // kapitan: PFD i ND, pod nimi skrzynka ATC i profil pionowy; środek: ECAM i MEMO; pierwszy oficer: ND i PFD
    split(1, (Fmt::Pfd, "pfd"), (Fmt::Nd, "nd"), Some([(Fmt::Mbx, "mbx"), (Fmt::Vd, "vd")]));
    split(2, (Fmt::Ecam, "ewd"), (Fmt::Memo, "memo"), None);
    split(3, (Fmt::Nd, "nd"), (Fmt::Pfd, "pfd"), Some([(Fmt::Vd, "vd"), (Fmt::Mbx, "mbx")]));
    // skrajne OIT: z lewej plan lotu i strona komputera, z prawej mapa lotniska; dolny ekran – mapa z pogodą
    split(0, (Fmt::Fpln, "oit"), (Fmt::Mfd, "oit"), None);
    v.push(Part { du: 4, fmt: Fmt::Oit, c: (0.0, 0.0), s: (0.372, 0.214), id: "oit" });
    v.push(Part { du: 5, fmt: Fmt::Map, c: (0.0, 0.0), s: (0.372, 0.214), id: "map" });
    v
}

/// Narożniki wycinka w układzie świata (lewy górny, prawy górny, prawy dolny, lewy dolny).
fn corners(app: &App, p: &Part) -> [glam::Vec3; 4] {
    let world = app.scene.nodes[crate::model::a350::node::STATIC as usize];
    let d = &DUS[p.du];
    let (hx, hy) = (p.s.0 / 2.0, p.s.1 / 2.0);
    [(-hx, hy), (hx, hy), (hx, -hy), (-hx, -hy)].map(|(u, v)| world.transform_point3(du_point(d, p.c.0 + u, p.c.1 + v, 0.0015)))
}

/// Rysuje dany format w prostokącie `r` (obraz jak na ekranie w kokpicie).
fn draw_fmt(p: &Painter, r: Rect, f: Fmt, s: &CkState, pf: &pfd::Pfd, ndd: &nd::Nd, ec: &ecam::Ecam) {
    let scr = |w: f32, h: f32| Scr::new(p, r, w, h);
    match f {
        Fmt::Pfd => pf.draw(p, r),
        Fmt::Nd => ndd.draw(p, r, None),
        Fmt::Ecam => {
            // jak w dawnej wersji: obraz wyrównany do góry
            let h = (r.width() * ec.height() / ecam::W).min(r.height());
            ec.draw(p, Rect::from_min_size(r.min, vec2(h * ecam::W / ec.height(), h)));
        }
        Fmt::Memo => mfd::memo(&scr(360.0, 480.0), s),
        Fmt::Fpln => mfd::fpln(&scr(360.0, 480.0)),
        Fmt::Mfd => mfd::mfd(&scr(360.0, 480.0), s),
        Fmt::Mbx => mfd::mailbox(&scr(520.0, 230.0), s),
        Fmt::Vd => mfd::vd(&scr(520.0, 230.0), s, ndd.target),
        Fmt::Oit => mfd::oit(&scr(760.0, 480.0)),
        Fmt::Map => mfd::map(&scr(760.0, 480.0), s),
        Fmt::Isis => mfd::isis(&scr(200.0, 200.0), s),
    }
}

/// Obraz ekranów kokpitu do atlasu (prymitywy egui) i ich czworokąty w scenie. None – poza zakładkami kokpitu.
pub fn screens(app: &App, ctx: &egui::Context) -> Option<(Vec<egui::ClippedPrimitive>, Vec<Quad>)> {
    let (_, _, s, _) = ck_state(app)?;
    let time = app.time as f32;
    let (pf, ndd, ec) = (pfd_of(&s, time), nd_of(&s), ecam_of(&s, time));
    let layer = egui::LayerId::new(egui::Order::Background, egui::Id::new("ekrany kokpitu"));
    let p = Painter::new(ctx.clone(), layer, Rect::from_min_size(Pos2::ZERO, vec2(ATLAS[0] as f32, ATLAS[1] as f32)));
    for f in [Fmt::Pfd, Fmt::Nd, Fmt::Ecam, Fmt::Memo, Fmt::Fpln, Fmt::Mfd, Fmt::Mbx, Fmt::Vd, Fmt::Oit, Fmt::Map, Fmt::Isis] {
        let r = f.r();
        p.rect_filled(r, 0.0, col::BG);
        draw_fmt(&p.with_clip_rect(r), r, f, &s, &pf, &ndd, &ec);
    }
    let shapes: Vec<egui::epaint::ClippedShape> = ctx.graphics_mut(|g| {
        let l = g.entry(layer);
        let v = l.all_entries().cloned().collect();
        *l = Default::default();
        v
    });
    let prims = ctx.tessellate(shapes, 1.0);
    let quads = layout()
        .iter()
        .map(|part| {
            let q = part.fmt.rect();
            Quad { corners: corners(app, part), uv: [q[0], q[1], q[0] + q[2], q[1] + q[3]], bright: s.screens_on }
        })
        .collect();
    Some((prims, quads))
}

/// Ekran tekstowy (do powiększenia w doku): tytuł i wiersze.
fn text_screen(p: &Painter, r: Rect, title: &str, lines: &[(&str, Color32)]) {
    let s = Scr::new(p, r, 360.0, 330.0);
    s.text(12.0, 16.0, title, 16.0, col::WHITE, Align2::LEFT_CENTER);
    s.line(8.0, 30.0, 352.0, 30.0, 1.0, col::GREY);
    for (i, (l, c)) in lines.iter().enumerate() {
        s.text(14.0, 50.0 + i as f32 * 22.0, *l, 14.0, *c, Align2::LEFT_CENTER);
    }
}

/// Element ekranu podświetlany w zakładce „Sześć ekranów”.
const ITEMS: [&str; 10] = ["pfd", "nd", "vd", "mbx", "ewd", "sd", "memo", "map", "oit", "isis"];

pub fn draw(app: &App, ui: &egui::Ui) {
    let Some((mode, scn, s, t)) = ck_state(app) else { return };
    let p = ui.painter().with_clip_rect(app.scene.rect);
    let time = app.time as f32;
    let pf = pfd_of(&s, time);
    let mut ndd = nd_of(&s);
    let ec = ecam_of(&s, time);
    let _ = &text_screen;
    // ---- zakładka „Sześć ekranów”: wyróżniony element – obwódka na ekranie w kokpicie i powiększenie w doku
    let dock = Dock::new(app.scene.rect, theme::TOP_BAR_H);
    if mode == CkMode::Screens {
        let item = if scn == 0 { ITEMS[((time / 5.0) as usize) % ITEMS.len()] } else { ITEMS[((scn - 1) as usize).min(ITEMS.len() - 1)] };
        let key = match item {
            "sd" => "ewd",
            k => k,
        };
        for part in layout().iter().filter(|q| q.id == key) {
            let pts: Option<Vec<Pos2>> = corners(app, part).iter().map(|c| app.project(*c)).collect();
            if let Some(pts) = pts {
                p.add(egui::Shape::closed_line(pts, Stroke::new(3.0_f32, col::CYAN)));
            }
        }
        let big = |f: Fmt| {
            let q = f.rect();
            let r = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), dock.nd.width() * q[3] / q[2]));
            draw_fmt(&p, r, f, &s, &pf, &ndd, &ec);
        };
        match item {
            "pfd" => big(Fmt::Pfd),
            "nd" => big(Fmt::Nd),
            "vd" => big(Fmt::Vd),
            "mbx" => big(Fmt::Mbx),
            "ewd" | "sd" => big(Fmt::Ecam),
            "memo" => big(Fmt::Memo),
            "map" => big(Fmt::Map),
            "oit" => big(Fmt::Oit),
            _ => {
                let r = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width() * 0.6, dock.nd.width() * 0.6));
                draw_fmt(&p, r, Fmt::Isis, &s, &pf, &ndd, &ec);
            }
        }
    }
    // ---- powiększony ekran tematu zakładki
    match mode {
        CkMode::Pfd | CkMode::Stick | CkMode::Fcu => pf.draw(&p, dock.nd),
        CkMode::Nd => {
            ndd.range = s.nd_range;
            ndd.draw(&p, dock.nd, None);
        }
        CkMode::Ecam | CkMode::Pedestal | CkMode::Overhead => {
            let r = Rect::from_min_size(dock.nd.min, vec2(dock.nd.width(), dock.nd.width() * ec.height() / ecam::W));
            ec.draw(&p, r);
        }
        _ => {}
    }
    match mode {
        CkMode::Fcu => fcu(&p, Rect::from_min_size(pos2(dock.pfd.left() - dock.pfd.width() * 0.4, dock.pfd.top()), vec2(dock.pfd.width() * 1.4, 84.0)), &s),
        CkMode::Overhead => overhead(&p, Rect::from_min_size(dock.pfd.min, vec2(dock.pfd.width(), dock.pfd.width() * 1.1)), &s),
        CkMode::Pedestal => levers(&p, Rect::from_min_size(dock.pfd.min, vec2(140.0, 150.0)), &s),
        CkMode::Stick => stick(&p, Rect::from_min_size(dock.pfd.min, vec2(130.0, 130.0)), s.stick),
        _ => {}
    }
    // ---- czynność (dymek)
    if t >= 0.0 && !s.action.is_empty() {
        let r = app.scene.rect;
        let g = p.layout_no_wrap(s.action.to_string(), FontId::new(14.5, theme::bold()), theme::PAPER);
        let b = Rect::from_center_size(pos2(r.center().x, r.bottom() - 70.0), g.size() + vec2(30.0, 18.0));
        p.rect_filled(b, 12.0, theme::GLASS_FILL);
        p.rect_stroke(b, 12.0, Stroke::new(1.0_f32, theme::BRASS.gamma_multiply(0.6)), egui::StrokeKind::Inside);
        p.galley(b.center() - g.size() / 2.0, g, theme::PAPER);
    }
}

fn panel_bg(p: &Painter, r: Rect, title: &str) {
    p.rect_filled(r, 6.0, Color32::from_rgb(52, 57, 64));
    p.rect_stroke(r, 6.0, Stroke::new(1.0_f32, Color32::from_rgb(90, 96, 104)), egui::StrokeKind::Inside);
    p.text(r.min + vec2(8.0, 5.0), Align2::LEFT_TOP, title, FontId::monospace(9.5), Color32::from_rgb(230, 232, 235));
}

/// Panel autopilota: okienka SPD, HDG, ALT, V/S, przyciski AP1, AP2, A/THR.
fn fcu(p: &Painter, r: Rect, s: &CkState) {
    panel_bg(p, r, "FCU");
    let w = r.width() / 6.0;
    let win = |i: f32, label: &str, val: String| {
        let c = pos2(r.left() + w * (i + 0.5), r.top() + 36.0);
        p.text(pos2(c.x, r.top() + 18.0), Align2::CENTER_CENTER, label, FontId::monospace(9.0), Color32::from_rgb(230, 232, 235));
        let b = Rect::from_center_size(c, vec2(w * 0.85, 20.0));
        p.rect_filled(b, 2.0, Color32::from_rgb(10, 12, 14));
        p.text(b.center(), Align2::CENTER_CENTER, val, FontId::monospace(13.0), Color32::from_rgb(255, 176, 60));
        p.circle_filled(pos2(c.x, r.bottom() - 16.0), 10.0, Color32::from_rgb(28, 31, 35));
        p.circle_stroke(pos2(c.x, r.bottom() - 16.0), 10.0, Stroke::new(1.0_f32, Color32::from_rgb(140, 146, 154)));
    };
    win(0.0, "SPD", format!("{:.0}", s.spd_sel));
    win(1.0, "HDG", format!("{:03.0}", s.hdg_sel.rem_euclid(360.0)));
    win(3.5, "ALT", format!("{:05.0}", s.alt_sel));
    win(4.7, "V/S", if s.vs.abs() > 1.0 { format!("{:+05.0}", (s.vs / 100.0).round() * 100.0) } else { "-----".into() });
    for (k, (label, on)) in [("AP1", s.ap), ("AP2", false), ("A/THR", s.athr)].iter().enumerate() {
        let c = pos2(r.left() + w * 2.2 + k as f32 * w * 0.45, r.top() + 52.0);
        let b = Rect::from_center_size(c, vec2(w * 0.4, 22.0));
        p.rect_filled(b, 2.0, Color32::from_rgb(28, 31, 35));
        p.text(b.center() - vec2(0.0, 3.0), Align2::CENTER_CENTER, *label, FontId::monospace(8.5), Color32::from_rgb(220, 224, 228));
        if *on {
            p.line_segment([b.left_bottom() + vec2(5.0, -4.0), b.right_bottom() + vec2(-5.0, -4.0)], Stroke::new(2.5_f32, col::GREEN));
        }
    }
}

/// Panel górny: bloki przełączników, zapalane po kolei przy uruchamianiu kokpitu.
fn overhead(p: &Painter, r: Rect, s: &CkState) {
    panel_bg(p, r, "OVERHEAD");
    let names = ["BAT 1/2", "EXT PWR", "APU MASTER", "FUEL PUMPS", "ADIRS", "NAV · BEACON", "SIGNS", "ENG FIRE"];
    let cols = 2;
    let cw = (r.width() - 16.0) / cols as f32;
    let rh = (r.height() - 26.0) / 4.0;
    for (i, n) in names.iter().enumerate() {
        let (cx, cy) = ((i % cols) as f32, (i / cols) as f32);
        let b = Rect::from_min_size(pos2(r.left() + 8.0 + cx * cw, r.top() + 22.0 + cy * rh), vec2(cw - 8.0, rh - 8.0));
        p.rect_filled(b, 3.0, Color32::from_rgb(28, 31, 35));
        p.text(pos2(b.center().x, b.top() + 9.0), Align2::CENTER_CENTER, *n, FontId::monospace(8.5), Color32::from_rgb(220, 224, 228));
        let on = s.overhead[i];
        let pb = Rect::from_center_size(pos2(b.center().x, b.bottom() - 13.0), vec2(36.0, 16.0));
        p.rect_filled(pb, 2.0, Color32::from_rgb(16, 18, 21));
        let (txt, c) = if i == 7 { ("", col::RED) } else if on { ("ON", col::CYAN) } else { ("OFF", Color32::WHITE) };
        if i != 7 && (on || i < 2) {
            p.text(pb.center(), Align2::CENTER_CENTER, txt, FontId::monospace(8.5), c);
        }
    }
}

/// Dźwignie ciągu i dźwignia klap.
fn levers(p: &Painter, r: Rect, s: &CkState) {
    panel_bg(p, r, "THR · FLAPS");
    let det = [("TOGA", 1.0), ("FLX", 0.85), ("CL", 0.55), ("IDLE", 0.0)];
    let y_of = |v: f32| r.bottom() - 16.0 - v * (r.height() - 44.0);
    for (n, v) in det {
        p.line_segment([pos2(r.left() + 34.0, y_of(v)), pos2(r.left() + 92.0, y_of(v))], Stroke::new(1.0_f32, Color32::from_rgb(110, 116, 124)));
        p.text(pos2(r.left() + 6.0, y_of(v)), Align2::LEFT_CENTER, n, FontId::monospace(8.0), Color32::from_rgb(210, 214, 220));
    }
    for k in 0..2 {
        let x = r.left() + 50.0 + k as f32 * 26.0;
        p.rect_filled(Rect::from_center_size(pos2(x, y_of(s.thr_lever)), vec2(18.0, 9.0)), 3.0, Color32::from_rgb(220, 222, 226));
    }
    let fx = r.right() - 22.0;
    p.line_segment([pos2(fx, y_of(1.0)), pos2(fx, y_of(0.0))], Stroke::new(3.0_f32, Color32::from_rgb(30, 32, 36)));
    p.rect_filled(Rect::from_center_size(pos2(fx, y_of(1.0 - s.flaps)), vec2(16.0, 8.0)), 2.0, Color32::from_rgb(220, 222, 226));
    p.text(pos2(fx, r.top() + 18.0), Align2::CENTER_CENTER, s.conf, FontId::monospace(8.0), col::GREEN);
}

/// Boczny drążek z góry: położenie rączki.
fn stick(p: &Painter, r: Rect, st: (f32, f32)) {
    panel_bg(p, r, "SIDESTICK");
    let c = r.center() + vec2(0.0, 8.0);
    let rad = r.width() * 0.32;
    p.circle_stroke(c, rad, Stroke::new(1.0_f32, Color32::from_rgb(140, 146, 154)));
    p.line_segment([c - vec2(rad, 0.0), c + vec2(rad, 0.0)], Stroke::new(1.0_f32, Color32::from_rgb(90, 96, 104)));
    p.line_segment([c - vec2(0.0, rad), c + vec2(0.0, rad)], Stroke::new(1.0_f32, Color32::from_rgb(90, 96, 104)));
    let k = c + vec2(st.0 * rad, st.1 * rad);
    p.circle_filled(k, 9.0, Color32::from_rgb(220, 222, 226));
    p.text(pos2(c.x, r.bottom() - 8.0), Align2::CENTER_CENTER, "w bok – przechylenie · do siebie – nos w górę", FontId::proportional(8.5), Color32::from_rgb(200, 204, 210));
}
