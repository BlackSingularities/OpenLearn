//! Kokpit: obraz sześciu ekranów narysowany na ekranach w kokpicie 3D (PFD, ND, ECAM, MEMO, OIT, mapa) – w każdej
//! zakładce lekcji, ze stanem z `ckview` – oraz w module „Kokpit” obwódka wskazanego ekranu i opis czynności.

use eframe::egui::{self, pos2, vec2, FontId, Painter, Pos2, Rect, Stroke};

use super::cockpit::{col, ecam, mfd, nd, pfd, Scr};
use super::ckview::Displays;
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
        // gładko: VMO 340 kt, a wysoko – MMO 0,89 (na FL400 to ok. 270 kt)
        vmax: Some(if s.flaps > 0.5 { 186.0 } else if s.flaps > 0.1 { 230.0 } else { 340f32.min(crate::fus::cas_of_mach(0.89, s.alt)) }),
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
    /// Zapasowy wyświetlacz nawigacyjny (kurs) – po prawej od dolnego ekranu; ISIS – po lewej.
    Sby,
    /// Okienka LCD na FCU: SPD i HDG, ALT i V/S.
    FcuL,
    FcuR,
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
            Fmt::Sby => [1528.0, 1170.0, 200.0, 200.0],
            Fmt::FcuL => [0.0, 1460.0, 770.0, 140.0],
            Fmt::FcuR => [780.0, 1460.0, 770.0, 140.0],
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
}

fn layout() -> Vec<Part> {
    const W: f32 = 0.184;
    const X: f32 = 0.094;
    let mut v = Vec::new();
    let mut split = |du: usize, l: Fmt, r: Fmt, lo: Option<[Fmt; 2]>| {
        if let Some(lo) = lo {
            v.push(Part { du, fmt: l, c: (-X, 0.036), s: (W, 0.142) });
            v.push(Part { du, fmt: r, c: (X, 0.036), s: (W, 0.142) });
            v.push(Part { du, fmt: lo[0], c: (-X, -0.073), s: (W, 0.068) });
            v.push(Part { du, fmt: lo[1], c: (X, -0.073), s: (W, 0.068) });
        } else {
            v.push(Part { du, fmt: l, c: (-X, 0.0), s: (W, 0.214) });
            v.push(Part { du, fmt: r, c: (X, 0.0), s: (W, 0.214) });
        }
    };
    // kapitan: PFD i ND, pod nimi skrzynka ATC i profil pionowy; środek: ECAM i MEMO; pierwszy oficer: ND i PFD
    split(1, Fmt::Pfd, Fmt::Nd, Some([Fmt::Mbx, Fmt::Vd]));
    split(2, Fmt::Ecam, Fmt::Memo, None);
    split(3, Fmt::Nd, Fmt::Pfd, Some([Fmt::Vd, Fmt::Mbx]));
    // skrajne OIT: z lewej plan lotu i strona komputera, z prawej mapa lotniska; dolny ekran – mapa z pogodą
    split(0, Fmt::Fpln, Fmt::Mfd, None);
    v.push(Part { du: 4, fmt: Fmt::Oit, c: (0.0, 0.0), s: (0.372, 0.214) });
    v.push(Part { du: 5, fmt: Fmt::Map, c: (0.0, 0.0), s: (0.372, 0.214) });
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
fn draw_fmt(p: &Painter, r: Rect, f: Fmt, d: &Displays, wx: &mut Option<&mut nd::WxLayer>) {
    let scr = |w: f32, h: f32| Scr::new(p, r, w, h);
    let s = &d.s;
    match f {
        Fmt::Pfd => d.pfd.draw(p, r),
        Fmt::Nd => d.nd.draw(p, r, if d.wx { wx.as_deref_mut() } else { None }),
        Fmt::Ecam => {
            // jak w dawnej wersji: obraz wyrównany do góry
            let ec = &d.ecam;
            let h = (r.width() * ec.height() / ecam::W).min(r.height());
            ec.draw(p, Rect::from_min_size(r.min, vec2(h * ecam::W / ec.height(), h)));
        }
        Fmt::Memo => mfd::memo(&scr(360.0, 480.0), s),
        Fmt::Fpln => mfd::fpln(&scr(360.0, 480.0)),
        Fmt::Mfd => mfd::mfd(&scr(360.0, 480.0), s),
        Fmt::Mbx => mfd::mailbox(&scr(520.0, 230.0), s),
        Fmt::Vd => mfd::vd(&scr(520.0, 230.0), s, d.nd.target),
        Fmt::Oit => mfd::oit(&scr(760.0, 480.0)),
        Fmt::Map => mfd::map(&scr(760.0, 480.0), s),
        Fmt::Isis => mfd::isis(&scr(200.0, 200.0), s),
        Fmt::Sby => standby_nav(&scr(200.0, 200.0), s),
        Fmt::FcuL | Fmt::FcuR => fcu_lcd(&Scr::new(p, r, 770.0, 140.0), f == Fmt::FcuR, d),
    }
}

/// Okienko LCD na FCU: napisy u góry, pod nimi cyfry siedmiosegmentowe. Wartość wybrana – liczba, prowadzenie
/// przez komputer (managed) – kreski i kropka, jak w prawdziwym A350.
fn fcu_lcd(sc: &Scr, right: bool, d: &Displays) {
    const LCD: egui::Color32 = egui::Color32::from_rgb(232, 238, 242);
    sc.rect(0.0, 0.0, 770.0, 140.0, egui::Color32::from_rgb(10, 12, 15));
    let label = |x: f32, t: &str| {
        sc.p.text(sc.pt(x, 10.0), egui::Align2::LEFT_TOP, t, FontId::proportional(24.0 * sc.k), LCD);
    };
    let pf = &d.pfd;
    let fma = |i: usize| pf.fma[i].lines().next().unwrap_or("");
    if !right {
        label(470.0, "HDG");
        // prędkość wybrana (pokrętło wyciągnięte): wysoko jako liczba Macha, niżej w węzłach; prowadzona przez
        // komputer (managed) – kreski i kropka
        match pf.ias_target.filter(|_| pf.spd_selected) {
            Some(v) => {
                let m = crate::fus::mach_of_cas(v, pf.alt);
                if m >= 0.82 {
                    label(28.0, "MACH");
                    seg(sc, 40.0, &format!(".{:02}", (m * 100.0).round() as i32));
                } else {
                    label(28.0, "SPD");
                    seg(sc, 40.0, &format!("{:3}", v.round() as i32));
                }
            }
            None => {
                label(28.0, "SPD");
                managed(sc, 40.0, 3);
            }
        }
        // kurs wybrany tylko w trybie HDG; w NAV, LOC, RWY kurs prowadzi komputer
        if fma(2).starts_with("HDG") {
            seg(sc, 460.0, &format!("{:03}", (d.s.hdg_sel.round() as i32).rem_euclid(360)));
        } else {
            managed(sc, 460.0, 3);
        }
    } else {
        label(28.0, "ALT");
        label(650.0, "V/S");
        let alt = pf.alt_sel.unwrap_or(d.s.alt_sel);
        seg(sc, 30.0, &format!("{:5}", (alt / 100.0).round() as i32 * 100));
        if fma(1).starts_with("V/S") {
            let vs = (pf.vs / 100.0).round() as i32 * 100;
            seg(sc, 430.0, &format!("{}{:04}", if vs < 0 { '-' } else { '+' }, vs.abs()));
        } else {
            seg(sc, 430.0, "-----");
        }
    }
}

/// Zapasowy wskaźnik kursu: róża kompasowa z bieżącym kursem i znacznikiem samolotu.
fn standby_nav(sc: &Scr, s: &CkState) {
    use egui::Color32;
    let (cx, cy, r) = (100.0f32, 108.0f32, 72.0f32);
    sc.circle(cx, cy, r, 2.0, Color32::from_rgb(200, 205, 210));
    for k in 0..36 {
        let a = (k as f32 * 10.0 - s.hdg).to_radians();
        let (sn, cs) = a.sin_cos();
        let l = if k % 3 == 0 { 12.0 } else { 6.0 };
        sc.line(cx + sn * r, cy - cs * r, cx + sn * (r - l), cy - cs * (r - l), 1.6, Color32::WHITE);
        if k % 9 == 0 {
            let t = ["N", "E", "S", "W"][k / 9];
            sc.p.text(sc.pt(cx + sn * (r - 24.0), cy - cs * (r - 24.0)), egui::Align2::CENTER_CENTER, t, FontId::proportional(16.0 * sc.k), Color32::WHITE);
        }
    }
    // samolot i kreska kursu
    sc.poly(&[(cx, cy - 26.0), (cx, cy + 22.0)], 3.0, col::YELLOW, false);
    sc.poly(&[(cx - 18.0, cy - 4.0), (cx + 18.0, cy - 4.0)], 3.0, col::YELLOW, false);
    sc.fill(&[(cx - 6.0, 22.0), (cx + 6.0, 22.0), (cx, 34.0)], col::YELLOW);
    sc.p.text(sc.pt(cx, 14.0), egui::Align2::CENTER_CENTER, format!("{:03}", (s.hdg.round() as i32).rem_euclid(360)), FontId::monospace(16.0 * sc.k), col::GREEN);
}

/// Kreski z kropką „prowadzi komputer”.
fn managed(sc: &Scr, x: f32, n: usize) {
    seg(sc, x, &"-".repeat(n));
    sc.disc(x + n as f32 * 58.0 + 18.0, 84.0, 9.0, egui::Color32::from_rgb(232, 238, 242));
}

/// Cyfry siedmiosegmentowe (cyfry, minus, plus i spacja) od lewego brzegu `x`.
fn seg(sc: &Scr, x: f32, t: &str) {
    const C: egui::Color32 = egui::Color32::from_rgb(232, 238, 242);
    let (w, h, th, y0) = (40.0f32, 76.0f32, 8.0f32, 48.0f32);
    for (i, ch) in t.chars().enumerate() {
        let x0 = x + i as f32 * 58.0;
        // segmenty: a (góra), b, c (prawe), d (dół), e, f (lewe), g (środek)
        let on: [bool; 7] = match ch {
            '0' => [true, true, true, true, true, true, false],
            '1' => [false, true, true, false, false, false, false],
            '2' => [true, true, false, true, true, false, true],
            '3' => [true, true, true, true, false, false, true],
            '4' => [false, true, true, false, false, true, true],
            '5' => [true, false, true, true, false, true, true],
            '6' => [true, false, true, true, true, true, true],
            '7' => [true, true, true, false, false, false, false],
            '8' => [true; 7],
            '9' => [true, true, true, true, false, true, true],
            '-' => [false, false, false, false, false, false, true],
            '.' => {
                sc.rect(x0 + w - th * 1.5, y0 + h - th * 1.5, th * 1.5, th * 1.5, C);
                continue;
            }
            '+' => {
                sc.rect(x0 + 4.0, y0 + h / 2.0 - th / 2.0, w - 8.0, th, C);
                sc.rect(x0 + w / 2.0 - th / 2.0, y0 + h / 2.0 - w / 2.0 + 4.0, th, w - 8.0, C);
                continue;
            }
            _ => continue,
        };
        let hm = h / 2.0;
        let segs = [
            (x0 + th, y0, w - 2.0 * th, th),
            (x0 + w - th, y0 + th, th, hm - 1.5 * th),
            (x0 + w - th, y0 + hm + th / 2.0, th, hm - 1.5 * th),
            (x0 + th, y0 + h - th, w - 2.0 * th, th),
            (x0, y0 + hm + th / 2.0, th, hm - 1.5 * th),
            (x0, y0 + th, th, hm - 1.5 * th),
            (x0 + th, y0 + hm - th / 2.0, w - 2.0 * th, th),
        ];
        for (k, r) in segs.iter().enumerate() {
            if on[k] {
                sc.rect(r.0, r.1, r.2, r.3, C);
            }
        }
    }
}

/// Czy ekrany kokpitu mogą być widoczne (kamera w kokpicie albo blisko nosa) – tylko wtedy warto je malować.
pub fn screens_visible(app: &App) -> bool {
    let world = app.scene.nodes[crate::model::a350::node::STATIC as usize];
    let ck = world.transform_point3(crate::model::cockpit::ck(0.0, 0.9, -0.5));
    // drugi ekran (pulpit w okienku) też potrzebuje obrazu ekranów
    app.scene.cam.inside || app.scene.cam.eye().distance(ck) < 9.0 || app.inset.vis > 0.01
}

/// Obraz ekranów kokpitu do atlasu (prymitywy egui) i ich czworokąty w scenie. None – poza lekcją.
pub fn screens(app: &mut App, ctx: &egui::Context) -> Option<(Vec<egui::ClippedPrimitive>, Vec<Quad>)> {
    if !screens_visible(app) || !app.plane_visible() {
        return None;
    }
    let d = super::ckview::displays(app)?;
    let mut wx_layer = std::mem::take(&mut app.wx);
    let mut wx = Some(&mut wx_layer);
    let layer = egui::LayerId::new(egui::Order::Background, egui::Id::new("ekrany kokpitu"));
    let p = Painter::new(ctx.clone(), layer, Rect::from_min_size(Pos2::ZERO, vec2(ATLAS[0] as f32, ATLAS[1] as f32)));
    for f in [Fmt::Pfd, Fmt::Nd, Fmt::Ecam, Fmt::Memo, Fmt::Fpln, Fmt::Mfd, Fmt::Mbx, Fmt::Vd, Fmt::Oit, Fmt::Map, Fmt::Isis, Fmt::Sby, Fmt::FcuL, Fmt::FcuR] {
        let r = f.r();
        p.rect_filled(r, 0.0, col::BG);
        draw_fmt(&p.with_clip_rect(r), r, f, &d, &mut wx);
    }
    app.wx = wx_layer;
    let shapes: Vec<egui::epaint::ClippedShape> = ctx.graphics_mut(|g| {
        let l = g.entry(layer);
        let v = l.all_entries().cloned().collect();
        *l = Default::default();
        v
    });
    let prims = ctx.tessellate(shapes, 1.0);
    let mut quads: Vec<Quad> = layout()
        .iter()
        .map(|part| {
            let q = part.fmt.rect();
            Quad { corners: corners(app, part), uv: [q[0], q[1], q[0] + q[2], q[1] + q[3]], bright: d.s.screens_on }
        })
        .collect();
    let world = app.scene.nodes[crate::model::a350::node::STATIC as usize];
    // małe ekrany po bokach dolnego ekranu (jak na zdjęciach A350): z lewej ISIS, z prawej zapasowy kurs
    for (s, f) in [(-1.0f32, Fmt::Isis), (1.0, Fmt::Sby)] {
        let d5 = &DUS[5];
        let (cx, cy, h) = (s * 0.225, 0.07, 0.021);
        let c = [(-h, h), (h, h), (h, -h), (-h, -h)].map(|(u, v)| world.transform_point3(du_point(d5, cx + u, cy + v, -0.0255)));
        let q = f.rect();
        quads.push(Quad { corners: c, uv: [q[0], q[1], q[0] + q[2], q[1] + q[3]], bright: d.s.screens_on });
    }
    for (i, f) in [Fmt::FcuL, Fmt::FcuR].into_iter().enumerate() {
        if let Some(c) = crate::model::ck_ctl::lcd(i) {
            let q = f.rect();
            quads.push(Quad { corners: c.map(|p| world.transform_point3(p)), uv: [q[0], q[1], q[0] + q[2], q[1] + q[3]], bright: d.s.screens_on });
        }
    }
    Some((prims, quads))
}

/// Podpis wycinka ekranu w zakładce „Sześć ekranów”.
fn caption(f: Fmt) -> &'static str {
    match f {
        Fmt::Pfd => "PFD",
        Fmt::Nd => "ND",
        Fmt::Mbx => "ATC MAILBOX",
        Fmt::Vd => "VD – profil pionowy",
        Fmt::Ecam => "ECAM",
        Fmt::Memo => "ograniczenia i MEMO",
        Fmt::Fpln => "OIT – plan lotu",
        Fmt::Mfd => "OIT – komputer lotu",
        Fmt::Oit => "OIT – dokumentacja",
        Fmt::Map => "mapa i pogoda",
        Fmt::Isis => "przyrządy zapasowe",
        Fmt::Sby => "zapasowy kompas",
        Fmt::FcuL | Fmt::FcuR => "",
    }
}

/// Podpis w pigułce w prostokącie `r`.
fn tag(p: &Painter, r: Rect, g: std::sync::Arc<egui::Galley>) {
    p.rect_filled(r, 8.0, egui::Color32::from_rgba_unmultiplied(14, 17, 22, 215));
    p.rect_stroke(r, 8.0, Stroke::new(1.0_f32, col::CYAN.gamma_multiply(0.7)), egui::StrokeKind::Inside);
    p.galley(r.center() - g.size() / 2.0, g, theme::PAPER);
}

/// Zakładka „Sześć ekranów”: podpis przy każdym ekranie – górne wycinki nad ekranem, dolne paski pod nim.
fn screen_captions(app: &App, p: &Painter) {
    let world = app.scene.nodes[crate::model::a350::node::STATIC as usize];
    // podpis tylko przy ekranie zwróconym ku kamerze (z tyłu fotela czy z boku nie prześwituje)
    let eye = app.scene.cam.eye();
    let facing = |du: usize| {
        let c = world.transform_point3(du_point(&DUS[du], 0.0, 0.0, 0.0));
        let n = world.transform_point3(du_point(&DUS[du], 0.0, 0.0, 0.1)) - c;
        n.dot(eye - c) > 0.0 && eye.distance(c) < 3.0
    };
    let at = |du: usize, u: f32, v: f32| if facing(du) { app.project(world.transform_point3(du_point(&DUS[du], u, v, 0.002))) } else { None };
    let mut items: Vec<(Rect, std::sync::Arc<egui::Galley>)> = Vec::new();
    let mut add = |s: Option<Pos2>, f: Fmt| {
        if let Some(s) = s {
            let g = p.layout_no_wrap(caption(f).to_string(), FontId::new(12.5, theme::bold()), theme::PAPER);
            items.push((Rect::from_center_size(s, g.size() + vec2(14.0, 7.0)), g));
        }
    };
    for part in layout() {
        let hy = DUS[part.du].h / 2.0;
        // dolne paski (skrzynka ATC, profil pionowy) – pod ekranem; reszta – nad ekranem
        let lower = part.c.1 < 0.0;
        let v = if lower { -hy - 0.016 } else { hy + 0.016 };
        add(at(part.du, part.c.0, v), part.fmt);
    }
    // małe ekrany po bokach dolnego ekranu – podpis pod nimi
    for (sx, f) in [(-1.0f32, Fmt::Isis), (1.0, Fmt::Sby)] {
        add(if facing(5) { app.project(world.transform_point3(du_point(&DUS[5], sx * 0.225, 0.07 - 0.04, -0.0255))) } else { None }, f);
    }
    super::engine_ui::spread_labels(&mut items.iter_mut().map(|it| &mut it.0).collect::<Vec<_>>());
    // podpis skrajnego ekranu nie wychodzi poza scenę (wąskie okno)
    let sc = app.scene.rect.shrink(6.0);
    for (r, g) in items {
        let dx = (sc.left() - r.left()).max(0.0) + (sc.right() - r.right()).min(0.0);
        tag(p, r.translate(vec2(dx, 0.0)), g);
    }
}

pub fn draw(app: &App, ui: &egui::Ui) {
    let Some((mode, _scn, s, t)) = ck_state(app) else { return };
    let p = ui.painter().with_clip_rect(app.scene.rect);
    if mode == CkMode::Screens {
        screen_captions(app, &p);
    }
    // ---- czynność (dymek) – gdy reżyser kokpitu nie pokazuje właśnie naciskanego elementu
    if t >= 0.0 && !s.action.is_empty() && !app.dir.busy() {
        let r = app.scene.rect;
        let g = p.layout_no_wrap(s.action.to_string(), FontId::new(14.5, theme::bold()), theme::PAPER);
        let b = Rect::from_center_size(pos2(r.center().x, r.bottom() - 70.0), g.size() + vec2(30.0, 18.0));
        p.rect_filled(b, 12.0, theme::GLASS_FILL);
        p.rect_stroke(b, 12.0, Stroke::new(1.0_f32, theme::BRASS.gamma_multiply(0.6)), egui::StrokeKind::Inside);
        p.galley(b.center() - g.size() / 2.0, g, theme::PAPER);
    }
}
