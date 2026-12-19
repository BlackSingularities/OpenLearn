//! Nakładki laboratoriów radaru pogodowego: miniatura burz przed nosem samolotu (w skróconej skali), wiązka
//! anteny i ślad echa w scenie; przy podejściu – przekrój ścieżki z mikroburstem. Obraz radaru na ND i alarmy
//! na PFD malują ekrany kokpitu (`a320_du`), tu tylko ramka z danymi.

use eframe::egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Shape, Stroke};
use glam::Vec3;

use super::lab::{f, txt, Ctx, Info, ORANGE, SKY, YELLOW};
use super::theme;
use crate::model::a320_structure::radar_face;
use crate::tl::Params;
use crate::wx::{self, Ac, Cell, Opts, WxMode};

/// Skala miniatury: metry sceny na milę morską (poziomo) i na stopę (pionowo).
const K: f32 = 1.5;
const KV: f32 = 0.0007;
/// Ślad echa: jak długo punkt świeci po przejściu wiązki (s).
const TRAIL: f32 = 1.4;
const RED: Color32 = Color32::from_rgb(255, 107, 91);

pub(crate) fn draw(c: &Ctx, pr: &Params, m: WxMode) {
    match m {
        WxMode::Scan => scan(c, pr),
        WxMode::Pws => pws(c, pr),
    }
}

fn c32(c: [u8; 3], a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], a)
}

/// Punkt pogody (X, Y NM; h ft) → punkt sceny: miniatura przed anteną (przód samolotu to −x, prawa burta −z).
fn to_scene(c: &Ctx, x: f32, y: f32, h: f32) -> Vec3 {
    let base = c.world.transform_point3(radar_face(0.0, 0.0));
    base + Vec3::new(-y * K, (h - wx::CRZ) * KV, -x * K)
}

/// Kłęby chmur komórki: (punkt X, Y, h, promień w NM, jasność 0–1). Wysokie burze mają kowadło znoszone wiatrem.
fn puffs(c: &Cell) -> Vec<(f32, f32, f32, f32, f32)> {
    let mut out = Vec::new();
    let base = 2500.0f32;
    let n = ((c.top - base) / 4000.0).ceil().max(2.0) as usize;
    for i in 0..n {
        let f = i as f32 / (n - 1) as f32;
        let h = base + (c.top - base) * f;
        let anvil = if c.top > 33000.0 { ((f - 0.78) / 0.22).clamp(0.0, 1.0) } else { 0.0 };
        let r = c.r * (0.95 - 0.35 * f + 1.1 * anvil);
        let k = 5 + (r * 0.8) as usize;
        let dark = |rr: f32| ((c.peak - 30.0).max(0.0) / 30.0 * (1.0 - f) * (1.0 - 0.5 * rr)).clamp(0.0, 0.6);
        for j in 0..k {
            let a = j as f32 / k as f32 * std::f32::consts::TAU + c.seed * 3.1 + i as f32 * 0.7;
            let rr = r * (0.45 + 0.35 * ((c.seed * 7.0 + j as f32 * 1.7).sin() * 0.5 + 0.5));
            out.push((c.x + rr * a.cos() + anvil * c.r * 1.2, c.y + rr * a.sin() * 0.8, h, r * 0.36, 1.0 - dark(rr / r.max(0.1))));
        }
        out.push((c.x + anvil * c.r * 1.2, c.y, h, r * 0.5, 1.0 - dark(0.0)));
    }
    out
}

fn scan(c: &Ctx, pr: &Params) {
    let app = c.app;
    let t = app.tl.t;
    let cells = wx::line_cells();
    let ac = Ac { x: 0.0, y: 0.0, hdg: 0.0, alt: wx::CRZ };
    let o = Opts { tilt: pr.tilt, gcs: false, turb: false };
    let range = pr.wrange;
    let eye = app.scene.cam.eye();

    // chmury: kłęby posortowane od najdalszych, każdy jako trzy półprzezroczyste koła
    let mut items: Vec<(f32, Pos2, f32, f32)> = Vec::new();
    for cl in &cells {
        for (x, y, h, r, light) in puffs(cl) {
            let w = to_scene(c, x, y, h);
            let (Some(s0), Some(s1)) = (c.pw(w), c.pw(w + Vec3::Y * r * K)) else { continue };
            let rad = (s1 - s0).length();
            if rad < 0.5 || !app.scene.rect.expand(rad).contains(s0) {
                continue;
            }
            items.push(((w - eye).length(), s0, rad, light));
        }
    }
    items.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, s, rad, light) in &items {
        let g = (120.0 + 120.0 * light) as u8;
        for (k, a) in [(1.0f32, 26u8), (0.7, 34), (0.42, 44)] {
            c.p.circle_filled(*s, rad * k, Color32::from_rgba_unmultiplied(g, g, g.saturating_add(3), a));
        }
    }

    // wiązka: klin od płyty anteny w kierunku przemiatania, środek wiązki na wysokości z pochylenia
    let az = wx::sweep(t);
    let face = c.world.transform_point3(radar_face(az, pr.tilt));
    let end = |a: f32, r: f32| {
        let (x, y) = wx::world_at(&ac, r, a);
        to_scene(c, x, y, wx::beam_center(ac.alt, r, pr.tilt))
    };
    if let (Some(a), Some(l), Some(r)) = (c.pw(face), c.pw(end(az - wx::BEAM_HALF * 2.0, range)), c.pw(end(az + wx::BEAM_HALF * 2.0, range))) {
        c.p.add(Shape::convex_polygon(vec![a, l, r], Color32::from_rgba_unmultiplied(56, 214, 238, 34), Stroke::NONE));
        if let Some(m) = c.pw(end(az, range)) {
            c.p.line_segment([a, m], Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(56, 214, 238, 150)));
        }
    }
    // ślad echa: miejsca, z których wróciło echo w ostatnich 1,4 s (gaśnie z czasem)
    let steps = 28;
    for s in 0..steps {
        let back = TRAIL * s as f32 / steps as f32;
        if t - back < 0.0 {
            break;
        }
        let a = wx::sweep(t - back);
        let alpha = ((1.0 - back / TRAIL) * 230.0) as u8;
        for k in 1..=28 {
            let r = range * k as f32 / 28.0;
            let e = wx::sample(&cells, &o, &ac, r, a);
            if let Some(col) = e.color() {
                let (x, y) = wx::world_at(&ac, r, a);
                if let Some(q) = c.pw(to_scene(c, x, y, e.h)) {
                    c.p.circle_filled(q, 2.6, c32(col, alpha));
                }
            }
        }
    }
    if let Some(q) = c.pw(end(az, range)) {
        c.tag_at(q + vec2(0.0, -16.0), &format!("{} NM", f(range, 0)), SKY);
    }

    // ramka z danymi
    let mut i = Info::new(&c.p);
    i.head(format!("FL350 · antena {}{}° na boki · pochylenie {}°", if az >= 0.0 { "+" } else { "" }, f(az, 0), f(pr.tilt, 1)), theme::PAPER);
    let lo = (wx::beam_center(ac.alt, 40.0, pr.tilt - wx::BEAM_HALF) / 1000.0).max(0.0);
    let hi = wx::beam_center(ac.alt, 40.0, pr.tilt + wx::BEAM_HALF) / 1000.0;
    i.line(format!("wiązka 40 NM (74 km) przed samolotem: od {} do {} tys. ft", f(lo, 1), f(hi, 1)), theme::PAPER_2);
    i.line(format!("echo wraca z 40 NM po {} µs – radar liczy z tego odległość", f(40.0 * 1852.0 * 2.0 / 299.79, 0)), theme::PAPER_2);
    i.line(format!("pełne przemiatanie ±{}° trwa ok. {} s", wx::SWEEP as i32, f(4.0 * wx::SWEEP / 45.0, 1)), theme::PAPER_2);
    let legend: Vec<([u8; 3], String)> = wx::LEVELS.iter().rev().map(|l| (l.1, format!("{} – {}", l.2, l.3))).chain([(wx::GROUND, "brązowy – odbicie od ziemi".to_string())]).collect();
    i.draw(legend.len() as f32 * 18.0, move |p, r| {
        for (k, (col, name)) in legend.iter().enumerate() {
            let y = r.top() + k as f32 * 18.0;
            p.rect_filled(Rect::from_min_size(pos2(r.left(), y + 3.0), vec2(14.0, 11.0)), 2.0, c32(*col, 255));
            txt(p, pos2(r.left() + 22.0, y), Align2::LEFT_TOP, name, 12.0, theme::PAPER_2);
        }
    });
    i.note("Burze w scenie w skróconej skali; kolorowe punkty – echo tam, gdzie właśnie przeszła wiązka.");
    i.show(app, "Radar pogodowy");
}

fn pws(c: &Ctx, pr: &Params) {
    let app = c.app;
    let a = wx::approach(app.tl.t, pr.pws_on);
    let dist = wx::MB_Y - a.ac.y;
    let col = if a.react || a.ws == 2 || a.ga { RED } else if a.ws == 1 { ORANGE } else { YELLOW };

    let mut i = Info::new(&c.p);
    i.head(wx::phase(&a, pr.pws_on), col);
    let vs = if a.vs < 0.0 { format!("opadanie {} ft/min", f(-a.vs, 0)) } else { format!("wznoszenie {} ft/min", f(a.vs, 0)) };
    i.line(format!("wysokość {} ft · prędkość {} kt · {vs}", f(a.ac.alt, 0), f(a.gs, 0)), theme::PAPER);
    let wind = if a.head > 1.0 { format!("wiatr w nos {} kt", f(a.head, 0)) } else if a.head < -1.0 { format!("wiatr w ogon {} kt", f(-a.head, 0)) } else { "bez wiatru".into() };
    i.line(
        if dist > 0.0 { format!("mikroburst {} NM ({} km) przed samolotem · {wind}", f(dist, 1), f(dist * 1.852, 1)) } else { format!("mikroburst za samolotem · {wind}") },
        theme::PAPER_2,
    );
    i.line(format!("najniżej w tym podejściu: {} ft nad ziemią", f(a.min_alt, 0)), theme::PAPER_2);

    // przekrój: ścieżka 3°, mikroburst (prąd w dół i rozlewający się wiatr), droga samolotu do chwili obecnej
    let pws_on = pr.pws_on;
    let now = app.tl.t;
    i.draw(150.0, move |p, r| {
        let x0 = 0.0f32;
        let x1 = wx::MB_Y + 2.2;
        let hmax = 2600.0f32;
        let at = |y: f32, h: f32| pos2(r.left() + (y - x0) / (x1 - x0) * r.width(), r.bottom() - 14.0 - h / hmax * (r.height() - 20.0));
        p.line_segment([at(x0, 0.0), at(x1, 0.0)], Stroke::new(1.5_f32, theme::PAPER_3));
        // pas na końcu ścieżki 3° (1800 ft ok. 5,66 NM od początku)
        let rw = 1800.0 / 318.0;
        p.line_segment([at(rw - 0.25, 0.0), at(rw + 0.25, 0.0)], Stroke::new(4.0_f32, theme::PAPER));
        txt(p, at(rw, 0.0) + vec2(0.0, 3.0), Align2::CENTER_TOP, "pas", 10.5, theme::PAPER_3);
        p.add(Shape::dashed_line(&[at(0.0, 1800.0), at(rw, 0.0)], Stroke::new(1.2_f32, Color32::from_rgb(60, 232, 96)), 6.0, 5.0));
        // mikroburst: chmura, prąd w dół i wiatr rozlewający się przy ziemi
        let mb = at(wx::MB_Y, 2200.0);
        p.circle_filled(mb, 16.0, Color32::from_rgba_unmultiplied(150, 156, 168, 120));
        p.circle_filled(mb + vec2(14.0, 4.0), 12.0, Color32::from_rgba_unmultiplied(150, 156, 168, 110));
        for k in [-1.0f32, 0.0, 1.0] {
            let top = at(wx::MB_Y + k * 0.25, 2000.0);
            let bot = at(wx::MB_Y + k * 0.25, 250.0);
            p.line_segment([top, bot], Stroke::new(1.5_f32, SKY));
            p.add(Shape::convex_polygon(vec![bot + vec2(0.0, 6.0), bot + vec2(-4.0, -2.0), bot + vec2(4.0, -2.0)], SKY, Stroke::NONE));
        }
        for s in [-1.0f32, 1.0] {
            let a0 = at(wx::MB_Y + s * 0.3, 160.0);
            let a1 = at(wx::MB_Y + s * 1.2, 160.0);
            p.line_segment([a0, a1], Stroke::new(1.5_f32, SKY));
            p.add(Shape::convex_polygon(vec![a1 + vec2(s * 6.0, 0.0), a1 + vec2(-s * 2.0, -4.0), a1 + vec2(-s * 2.0, 4.0)], SKY, Stroke::NONE));
        }
        txt(p, at(wx::MB_Y - 1.0, 400.0), Align2::CENTER_BOTTOM, "w nos", 10.5, SKY);
        txt(p, at(wx::MB_Y + 1.0, 400.0), Align2::CENTER_BOTTOM, "w ogon", 10.5, SKY);
        // droga samolotu: kolor według ostrzeżenia
        let mut prev: Option<(Pos2, Color32)> = None;
        let n = 80;
        for k in 0..=n {
            let tk = now * k as f32 / n as f32;
            let s = wx::approach(tk, pws_on);
            let q = at(s.ac.y, s.ac.alt);
            let cc = if s.react || s.ga { RED } else if s.ws == 1 { ORANGE } else { theme::PAPER };
            if let Some((pp, _)) = prev {
                p.line_segment([pp, q], Stroke::new(2.0_f32, cc));
            }
            prev = Some((q, cc));
        }
        if let Some((q, cc)) = prev {
            p.circle_filled(q, 4.5, cc);
        }
        txt(p, r.left_top(), Align2::LEFT_TOP, "przekrój podejścia (wysokości mocno powiększone)", 10.5, theme::PAPER_3);
    });
    i.note(if pws_on {
        "PWS patrzy ok. 5 NM przed samolot poniżej 1500 ft – ostrzega, zanim samolot wleci w uskok."
    } else {
        "Bez PWS alarm WINDSHEAR włącza się dopiero w uskoku – samolot jest już niżej i wolniej."
    });
    i.show(app, "Uskok wiatru");
}
