//! Nakładka kadłuba A320: droga powietrza klimatyzacji etapami (cząstki w przewodach – upust, pakiety,
//! mieszalnik, piony i kanały, nawiew w kabinie, zawór wylotowy), podpisy części, powietrze uchodzące zaworem
//! wylotowym i pulsujące zawory bezpieczeństwa; przy dekompresji mgła, napis przeskoku w czasie i maski.
//! W ramce: bieżący etap, liczby lotu i kabiny, strona ECAM (BLEED, COND albo CAB PRESS), wykres wysokości
//! lotu i kabiny, paski zaworu i różnicy ciśnień, lista etapów.

use eframe::egui::{pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};
use glam::Vec3;

use super::lab::{f, stage_list, txt, Ctx, Info, ORANGE, SKY, YELLOW};
use super::particles::{along, pipe, Look};
use super::theme;
use crate::fu::{self, right, right_path, FusMode};
use crate::model::a320::pt;
use crate::model::a320_air as air;
use crate::story::stage_at;

const CYAN: Color32 = Color32::from_rgb(34, 211, 238);
const GREY: Color32 = Color32::from_rgb(148, 163, 184);
const AMBER: Color32 = Color32::from_rgb(245, 158, 11);
const RED: Color32 = Color32::from_rgb(239, 68, 68);
const GREEN: Color32 = Color32::from_rgb(34, 197, 94);
const PALE: Color32 = Color32::from_rgb(224, 242, 254);
const BLEED: Color32 = Color32::from_rgb(255, 90, 31);
const RAM: Color32 = Color32::from_rgb(125, 199, 255);
const PACK: Color32 = Color32::from_rgb(226, 232, 240);
const COLD: Color32 = Color32::from_rgb(56, 189, 248);
const RECIRC: Color32 = Color32::from_rgb(167, 139, 250);
/// Kolory ekranów Airbusa.
const E_GREEN: Color32 = Color32::from_rgb(0, 230, 90);
const E_AMBER: Color32 = Color32::from_rgb(255, 170, 0);
const E_RED: Color32 = Color32::from_rgb(255, 50, 40);
const E_WHITE: Color32 = Color32::from_rgb(235, 235, 235);
const E_CYAN: Color32 = Color32::from_rgb(0, 210, 230);

pub(crate) fn draw(c: &Ctx, m: FusMode) {
    let s = fu::stages(m);
    let t = fu::clock(m, c.app.tl.t);
    let i = stage_at(s, t).clamp(0, s.len() as i32 - 1) as usize;
    match m {
        FusMode::Press => press(c, t, i),
        FusMode::Decomp => decomp(c, t, i),
        _ => super::hold_ui::draw(c, m),
    }
}

/* ======================= wspólne ======================= */

/// Przewody etapów: (etap, tor, kolor). Instalacja prawej burty (lewą zdjął przekrój).
fn flows() -> Vec<(usize, Vec<Vec3>, Color32)> {
    let mut out = vec![
        (0, right_path(air::bleed_path()), BLEED),
        (1, right_path(air::ram_path()), RAM),
        (1, right_path(air::pack_path()), PACK),
        (2, right_path(air::to_mixer()), COLD),
        (2, right_path(air::recirc_path()), RECIRC),
        (3, right_path(air::riser_path()), CYAN),
        (3, right_path(air::duct_path(12.6, 30.6)), CYAN),
        (3, right_path(air::duct_path(12.6, 4.2)), CYAN),
        (3, right_path(air::trim_path()), ORANGE),
        (5, air::outflow_path(), GREY),
    ];
    for x in [8.5f32, 11.0, 16.6, 19.2, 21.8, 24.4] {
        out.push((4, right_path(air::cabin_path(x)), PALE));
    }
    out
}

/// Wykres: serie (punkty, kolor), zakresy osi, poziome linie odniesienia, znacznik chwili.
pub(super) struct Chart {
    pub(super) xr: (f32, f32),
    pub(super) yr: (f32, f32),
    pub(super) series: Vec<(Vec<(f32, f32)>, Color32)>,
    pub(super) hlines: Vec<(f32, Color32, &'static str)>,
    pub(super) marker: f32,
    pub(super) label: &'static str,
    pub(super) xlabel: &'static str,
}

impl Chart {
    pub(super) fn paint(&self, p: &Painter, r: Rect) {
        p.rect_filled(r, 6.0, Color32::from_white_alpha(8));
        let map = |x: f32, y: f32| pos2(r.left() + (x - self.xr.0) / (self.xr.1 - self.xr.0) * r.width(), r.bottom() - 4.0 - (y - self.yr.0) / (self.yr.1 - self.yr.0) * (r.height() - 22.0));
        for (y, cl, s) in &self.hlines {
            let a = map(self.xr.0, *y);
            let b = map(self.xr.1, *y);
            p.add(Shape::dashed_line(&[a, b], Stroke::new(1.0_f32, *cl), 5.0, 4.0));
            txt(p, b + vec2(-4.0, -2.0), Align2::RIGHT_BOTTOM, *s, 10.0, *cl);
        }
        for (pts, cl) in &self.series {
            let line: Vec<Pos2> = pts.iter().map(|&(x, y)| map(x, y.clamp(self.yr.0, self.yr.1))).collect();
            p.add(Shape::line(line, Stroke::new(2.0_f32, *cl)));
        }
        let a = map(self.marker, self.yr.0);
        p.line_segment([a, pos2(a.x, r.top() + 16.0)], Stroke::new(1.5_f32, Color32::from_rgb(244, 114, 182)));
        for (pts, cl) in &self.series {
            if let Some(&(_, y)) = pts.iter().min_by(|a, b| (a.0 - self.marker).abs().total_cmp(&(b.0 - self.marker).abs())) {
                p.circle_filled(map(self.marker, y.clamp(self.yr.0, self.yr.1)), 4.0, *cl);
            }
        }
        txt(p, r.left_top() + vec2(6.0, 3.0), Align2::LEFT_TOP, self.label, 10.5, theme::PAPER_3);
        txt(p, r.right_bottom() + vec2(-6.0, -4.0), Align2::RIGHT_BOTTOM, self.xlabel, 10.0, theme::PAPER_3);
    }
}

pub(super) fn bar(i: &mut Info, frac: f32, cl: Color32, label: String) {
    i.draw(26.0, move |p, r| {
        let t = Rect::from_min_size(r.min + vec2(0.0, 14.0), vec2(r.width(), 8.0));
        p.rect_filled(t, 4.0, Color32::from_white_alpha(16));
        p.rect_filled(Rect::from_min_size(t.min, vec2(t.width() * frac.clamp(0.0, 1.0), 8.0)), 4.0, cl);
        txt(p, r.min, Align2::LEFT_TOP, &label, 11.0, theme::PAPER_2);
    });
}

pub(super) fn mono(p: &Painter, at: Pos2, a: Align2, t: &str, col: Color32, size: f32) {
    p.text(at, a, t, FontId::new(size, theme::bold()), col);
}

/// Zawór na schemacie ECAM: kółko z kreską wzdłuż (otwarty) albo w poprzek (zamknięty).
fn valve(p: &Painter, c: Pos2, open: bool, vertical: bool, col: Color32) {
    p.circle_stroke(c, 9.0, Stroke::new(1.5_f32, col));
    let along_ = if vertical { vec2(0.0, 9.0) } else { vec2(9.0, 0.0) };
    let d = if open { along_ } else { vec2(along_.y, along_.x) };
    p.line_segment([c - d, c + d], Stroke::new(2.0_f32, col));
}

/// Dane stron ECAM w tej chwili.
#[derive(Clone)]
enum Page {
    Bleed { pack_out: [f32; 2], ram: f32, hp: bool },
    Cond { t: fu::Temps },
    Press { p: fu::Press },
}

fn ecam(p: &Painter, r: Rect, pg: &Page) {
    p.rect_filled(r, 6.0, Color32::from_rgb(8, 10, 12));
    let ln = |a: Pos2, b: Pos2, c: Color32| {
        p.line_segment([a, b], Stroke::new(2.0_f32, c));
    };
    match pg {
        Page::Bleed { pack_out, ram, hp } => {
            mono(p, r.left_top() + vec2(10.0, 8.0), Align2::LEFT_TOP, "BLEED", E_WHITE, 13.0);
            let y0 = r.top() + 36.0;
            // dwa pakiety u góry, dwa silniki u dołu
            for (k, x) in [r.left() + r.width() * 0.27, r.left() + r.width() * 0.73].into_iter().enumerate() {
                let pack = pos2(x, y0 + 10.0);
                mono(p, pack, Align2::CENTER_TOP, &format!("{}", f(pack_out[k], 0)), E_GREEN, 12.0);
                mono(p, pack + vec2(16.0, 0.0), Align2::LEFT_TOP, "°C", E_CYAN, 10.0);
                mono(p, pack + vec2(0.0, -12.0), Align2::CENTER_TOP, &format!("PACK {}", k + 1), E_WHITE, 10.5);
                valve(p, pos2(x, y0 + 52.0), true, true, E_GREEN);
                ln(pos2(x, y0 + 30.0), pos2(x, y0 + 43.0), E_GREEN);
                ln(pos2(x, y0 + 61.0), pos2(x, y0 + 104.0), E_GREEN);
                mono(p, pos2(x + 14.0, y0 + 72.0), Align2::LEFT_TOP, "44", E_GREEN, 12.0);
                mono(p, pos2(x + 34.0, y0 + 72.0), Align2::LEFT_TOP, "PSI", E_CYAN, 10.0);
                mono(p, pos2(x + 14.0, y0 + 88.0), Align2::LEFT_TOP, "195", E_GREEN, 12.0);
                mono(p, pos2(x + 42.0, y0 + 88.0), Align2::LEFT_TOP, "°C", E_CYAN, 10.0);
                // porty IP i HP
                let e = pos2(x, y0 + 118.0);
                valve(p, e + vec2(-14.0, 0.0), true, true, E_GREEN);
                valve(p, e + vec2(18.0, 0.0), *hp, true, E_GREEN);
                mono(p, e + vec2(-14.0, 12.0), Align2::CENTER_TOP, "IP", E_WHITE, 10.0);
                mono(p, e + vec2(18.0, 12.0), Align2::CENTER_TOP, "HP", E_WHITE, 10.0);

                mono(p, e + vec2(0.0, 28.0), Align2::CENTER_TOP, &(k + 1).to_string(), E_WHITE, 13.0);
            }
            // wlot powietrza chłodzącego (RAM AIR zamknięty) i krzyżowy (X BLEED zamknięty)
            let mid = pos2(r.center().x, y0 + 100.0);
            ln(pos2(r.left() + r.width() * 0.27, y0 + 100.0), mid - vec2(10.0, 0.0), E_GREEN);
            valve(p, mid, false, false, E_GREEN);
            mono(p, mid + vec2(0.0, -24.0), Align2::CENTER_TOP, "X BLEED", E_WHITE, 9.5);
            mono(p, pos2(r.center().x, y0 + 6.0), Align2::CENTER_TOP, &format!("RAM AIR {}", if *ram > 0.05 { "OPEN" } else { "SHUT" }), E_WHITE, 9.5);
        }
        Page::Cond { t } => {
            mono(p, r.left_top() + vec2(10.0, 8.0), Align2::LEFT_TOP, "COND", E_WHITE, 13.0);
            mono(p, r.right_top() + vec2(-10.0, 10.0), Align2::RIGHT_TOP, "TEMP: °C", E_CYAN, 10.0);
            // obrys kadłuba z trzema strefami
            let fy = r.top() + 70.0;
            let fus = Rect::from_min_max(pos2(r.left() + 30.0, fy - 26.0), pos2(r.right() - 16.0, fy + 26.0));
            p.rect_stroke(fus, 22.0, Stroke::new(1.5_f32, E_WHITE), StrokeKind::Inside);
            let names = ["CKPT", "FWD", "AFT"];
            let xs = [fus.left() + fus.width() * 0.14, fus.left() + fus.width() * 0.48, fus.left() + fus.width() * 0.8];
            for k in 0..3 {
                let x = xs[k];
                mono(p, pos2(x, fy - 20.0), Align2::CENTER_TOP, names[k], E_WHITE, 10.5);
                mono(p, pos2(x, fy - 4.0), Align2::CENTER_TOP, &f(t.actual[k], 0), E_GREEN, 14.0);
                mono(p, pos2(x, fy + 36.0), Align2::CENTER_TOP, &f(t.duct[k], 0), E_GREEN, 12.0);
                // zawór trim: wskazówka od C (zimno) do H (gorąco)
                let g = pos2(x, fy + 84.0);
                let a = (-0.5 - 0.5 * t.trim[k]) * std::f32::consts::PI + std::f32::consts::FRAC_PI_4;
                p.circle_stroke(g, 11.0, Stroke::new(1.0_f32, E_WHITE));
                p.line_segment([g, g + vec2(a.cos(), a.sin()) * 11.0], Stroke::new(2.0_f32, E_GREEN));
                mono(p, g + vec2(-16.0, -6.0), Align2::RIGHT_TOP, "C", E_WHITE, 9.5);
                mono(p, g + vec2(16.0, -6.0), Align2::LEFT_TOP, "H", E_WHITE, 9.5);
                ln(pos2(x, fy + 52.0), pos2(x, fy + 72.0), E_GREEN);
            }
            mono(p, pos2(r.left() + 10.0, fy + 110.0), Align2::LEFT_TOP, "HOT AIR", E_WHITE, 10.5);
            valve(p, pos2(r.left() + 84.0, fy + 116.0), true, false, E_GREEN);
            mono(p, pos2(r.right() - 10.0, fy + 110.0), Align2::RIGHT_TOP, &format!("MIXER {}", f(t.mixer, 0)), E_GREEN, 10.5);
        }
        Page::Press { p: pr } => {
            mono(p, r.left_top() + vec2(10.0, 8.0), Align2::LEFT_TOP, "CAB PRESS", E_WHITE, 13.0);
            mono(p, r.right_top() + vec2(-10.0, 10.0), Align2::RIGHT_TOP, &format!("LDG ELEV AUTO {}", f(fu::FIELD, 0)), E_GREEN, 10.0);
            // trzy wskazówki: ΔP, V/S i CAB ALT
            let dial = |c: Pos2, v: f32, lo: f32, hi: f32, name: &str, unit: &str, val: String| {
                let a0 = std::f32::consts::PI * 0.8;
                let span = std::f32::consts::PI * 1.4;
                let ang = |x: f32| a0 + span * ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
                let pts: Vec<Pos2> = (0..=24).map(|k| {
                    let a = a0 + span * k as f32 / 24.0;
                    c + vec2(a.cos(), a.sin()) * 26.0
                }).collect();
                p.add(Shape::line(pts, Stroke::new(1.5_f32, E_WHITE)));
                let a = ang(v);
                p.line_segment([c, c + vec2(a.cos(), a.sin()) * 24.0], Stroke::new(2.5_f32, E_GREEN));
                mono(p, c + vec2(0.0, 30.0), Align2::CENTER_TOP, &val, E_GREEN, 13.0);
                mono(p, c + vec2(0.0, -42.0), Align2::CENTER_TOP, name, E_WHITE, 10.5);
                mono(p, c + vec2(0.0, 46.0), Align2::CENTER_TOP, unit, E_CYAN, 9.5);
            };
            let y = r.top() + 78.0;
            dial(pos2(r.left() + r.width() * 0.18, y), pr.dp, -1.0, 9.0, "ΔP", "PSI", f(pr.dp, 1));
            dial(pos2(r.center().x, y), pr.cab_vs, -2000.0, 2000.0, "V/S", "FT/MIN", f(pr.cab_vs, 0));
            dial(pos2(r.left() + r.width() * 0.82, y), pr.cab, -625.0, 10000.0, "CAB ALT", "FT", f(pr.cab, 0));
            // zawór wylotowy (wskazówka otwarcia) i zawory bezpieczeństwa
            let o = pos2(r.left() + r.width() * 0.62, r.bottom() - 30.0);
            mono(p, o + vec2(-44.0, -6.0), Align2::RIGHT_TOP, "OUTFLOW", E_WHITE, 10.0);
            let a = std::f32::consts::PI * (1.0 + 0.5 * pr.valve.clamp(0.0, 1.0));
            p.circle_stroke(o, 14.0, Stroke::new(1.0_f32, E_WHITE));
            p.line_segment([o, o + vec2(a.cos(), a.sin()) * 14.0], Stroke::new(2.5_f32, E_GREEN));
            mono(p, pos2(r.left() + 10.0, r.bottom() - 22.0), Align2::LEFT_TOP, "SAFETY", E_WHITE, 10.0);
            mono(p, pos2(r.left() + 64.0, r.bottom() - 22.0), Align2::LEFT_TOP, "CLOSED", E_GREEN, 10.0);
            mono(p, pos2(r.right() - 10.0, r.bottom() - 22.0), Align2::RIGHT_TOP, "PACK 1  PACK 2", E_GREEN, 10.0);
        }
    }
}

/* ======================= ciśnienie i klimatyzacja ======================= */

fn press(c: &Ctx, t: f32, stage: usize) {
    let time = c.app.time as f32;
    let pr = fu::press(t);
    let tp = fu::temps(t);
    let s = fu::stages(FusMode::Press);
    let end = t >= fu::press_total();
    // przewody (na wierzchu – „na prześwietleniu” przez skrzydło, podłogę i ściany): przeszłe etapy
    // przygaszone, bieżący wyraźny
    for (k, path, cl) in flows() {
        if k <= stage {
            pipe(c.world, &path, cl, end || k == stage, 7.0, time);
        }
    }
    let v = Vec3::new;
    match stage {
        0 => {
            c.tag(right(air::precooler()) + v(0.0, 0.5, -0.2), "chłodnica w pylonie · za nią ok. 200 °C", PALE);
            let e = right(crate::model::a320::engine_inlet());
            c.tag(e + v(2.4, 1.0, -0.6), "upust ze sprężarki", BLEED);
        }
        1 => {
            c.tag(right(air::fcv()) + v(0.0, 0.3, 0.0), "zawór pakietu", PALE);
            c.tag(right(air::hx()) + v(0.0, -0.32, 0.0), "wymiennik ciepła", PALE);
            c.tag(right(air::acm()) + v(0.1, 0.35, 0.0), "maszyna chłodząca", PALE);
            c.tag(right(air::wsep()) + v(0.0, 0.42, 0.0), "oddzielacz wody · ok. 2 °C", COLD);
            c.tag(right(air::ram_path()[0]) + v(0.0, -0.15, 0.0), "wlot powietrza chłodzącego · −56 °C", RAM);
        }
        2 => {
            c.tag(air::mixer() + v(0.0, 0.5, 0.0), &format!("mieszalnik · ok. {} °C", f(tp.mixer, 0)), PALE);
            c.tag(right(air::hepa()) + v(0.0, 0.28, 0.0), "filtr HEPA", RECIRC);
            c.tag(right(air::fan()) + v(0.0, -0.3, 0.0), "wentylator recyrkulacji", RECIRC);
        }
        3 => {
            let zones = air::zone_centers();
            let names = ["kokpit", "przód kabiny", "tył kabiny"];
            for k in 0..3 {
                c.tag(zones[k], &format!("{}: {} °C · nawiew {} °C", names[k], f(tp.actual[k], 1), f(tp.duct[k], 0)), CYAN);
                let tv = right(air::trim_valves()[k]);
                if k == 1 {
                    c.tag(tv + v(0.0, -0.3, 0.0), "zawory trim – gorące powietrze", ORANGE);
                }
            }
            c.tag(right(air::riser_path()[4]), "pion w ścianie", PALE);
        }
        4 => {
            c.tag(pt(16.6, 5.62, -0.85), "nawiew przy suficie", PALE);
            c.tag(pt(19.2, 3.75, -1.6), "kratki wywiewne przy podłodze", PALE);
        }
        _ => {}
    }
    // zawór wylotowy: powietrze uchodzi za burtę, podpis
    if stage >= 5 {
        let (o, n) = air::outflow();
        if pr.dp > 0.1 {
            let puff: Vec<Vec<Vec3>> = (0..5).map(|k| vec![o - n * 0.02 + Vec3::X * (k as f32 - 2.0) * 0.06, o + n * 0.5 + Vec3::X * 1.4]).collect();
            along(c.world, &puff, 16, Look::new(PACK.gamma_multiply(0.7), 3.0, 1.8 + 2.0 * pr.dp / 8.0, 0.2), time);
        }
        c.tag(o + n * 0.6 + v(0.0, -0.3, 0.0), &format!("zawór wylotowy · otwarty w {}%", f(pr.valve * 100.0, 0)), GREY);
    }
    if stage == 7 {
        let pulse = 0.5 + 0.5 * (time * 3.0).sin();
        for (k, (q, _)) in air::safety_valves().iter().enumerate() {
            if let Some(sq) = c.pr(*q) {
                c.p.circle_stroke(sq, 10.0 + 6.0 * pulse, Stroke::new(2.0_f32, GREEN.gamma_multiply(0.5 + 0.4 * pulse)));
            }
            if k == 0 {
                c.tag(*q + v(0.15, 0.45, 0.0), "zawory bezpieczeństwa · zamknięte", GREEN);
            }
        }
    }

    // ramka
    let mut i = Info::new(&c.p);
    let stv = &s[stage];
    i.head(format!("{}. {}", stage + 1, stv.title), Color32::from_rgb(stv.color[0], stv.color[1], stv.color[2]));
    i.line(stv.text, theme::PAPER);
    i.head(format!("lot {} ft · kabina {} ft", f(pr.alt, 0), f(pr.cab, 0)), theme::PAPER);
    i.line(format!("różnica ciśnień ΔP = {} psi – na każdy m² ścian kabiny ok. {} t", f(pr.dp, 1), f(pr.dp * 6895.0 / 9810.0, 1)), theme::PAPER_2);
    let spd = match pr.mach { Some(m) => format!("M {} ({} kt)", f(m, 2), f(pr.ias, 0)), None => format!("{} kt", f(pr.ias, 0)) };
    i.line(format!("w prawdziwym locie: {spd} · samolot {} ft/min · kabina {} ft/min", f(pr.vs, 0), f(pr.cab_vs, 0)), theme::PAPER_2);
    let rows: Vec<(String, Color32)> = match stage {
        0 => vec![
            ("upust ze środka sprężarki (zwykle): ok. 200–300 °C".into(), AMBER),
            ("upust z końca sprężarki (mały ciąg): do ok. 400 °C".into(), RED),
            ("za chłodnicą: ok. 200 °C, ok. 44 psi".into(), BLEED),
        ],
        1 => vec![
            ("wejście do pakietu: ok. 200 °C".into(), BLEED),
            ("za wymiennikiem: ok. 60 °C".into(), AMBER),
            ("za turbiną: poniżej 0 °C – rozprężanie chłodzi".into(), RAM),
            ("za oddzielaczem wody: ok. 2 °C, suche".into(), COLD),
        ],
        2 => vec![("powietrze z kabiny po filtrach HEPA: ok. 40%".into(), RECIRC), ("filtr HEPA zatrzymuje ponad 99,9% bakterii i wirusów".into(), theme::PAPER_2)],
        3 => {
            let names = ["kokpit (COCKPIT)", "przód (FWD CABIN)", "tył (AFT CABIN)"];
            let mut r: Vec<(String, Color32)> = (0..3).map(|k| (format!("{}: nastawa {} °C · jest {} °C · trim {}%", names[k], f(tp.sel[k], 0), f(tp.actual[k], 1), f(tp.trim[k] * 100.0, 0)), ORANGE)).collect();
            r.push(("naprawdę strefa zmienia temperaturę przez kilka minut – tu w kilka sekund".into(), theme::PAPER_3));
            r
        }
        4 => vec![("całe powietrze w kabinie wymienia się co ok. 3 min".into(), theme::PAPER_2), ("wilgotność w przelocie: ok. 10–20%".into(), theme::PAPER_2)],
        _ => vec![],
    };
    for (s, cl) in rows {
        i.line(s, cl);
    }
    let page = match stage {
        0 | 1 => Page::Bleed { pack_out: [2.0 + (time * 0.3).sin(), 3.0], ram: if pr.alt > 500.0 { 0.4 } else { 0.0 }, hp: false },
        2..=4 => Page::Cond { t: tp },
        _ => Page::Press { p: pr },
    };
    i.draw(212.0, move |p, r| ecam(p, r, &page));
    let total = fu::press_total();
    let n = 90;
    let alt: Vec<(f32, f32)> = (0..=n).map(|k| { let s = total * k as f32 / n as f32; (s, fu::press(s).alt) }).collect();
    let cab: Vec<(f32, f32)> = (0..=n).map(|k| { let s = total * k as f32 / n as f32; (s, fu::press(s).cab) }).collect();
    let ch = Chart { xr: (0.0, total), yr: (0.0, 40000.0), series: vec![(alt, GREY), (cab, CYAN)], hlines: vec![(8000.0, AMBER, "najwyżej 8000 ft w kabinie")], marker: t.min(total), label: "wysokość lotu (szara) i w kabinie (błękitna), ft", xlabel: "wznoszenie · przelot · zniżanie" };
    i.draw(110.0, move |p, r| ch.paint(p, r));
    bar(&mut i, pr.valve, GREY, format!("zawór wylotowy otwarty w {}% (przymknięty – wyższe ciśnienie)", f(pr.valve * 100.0, 0)));
    bar(&mut i, pr.dp / fu::DP_SAFETY, CYAN, format!("ΔP {} psi z dopuszczalnych {} psi", f(pr.dp, 1), f(fu::DP_MAX, 2)));
    stage_list(&mut i, s, t, stage);
    i.note("Do kabiny wpływa stale mniej więcej tyle samo powietrza. Wysokością kabiny steruje tylko zawór wylotowy. Lot jest skrócony do minuty, ale wysokości i prędkości są jak w prawdziwym locie.");
    i.show(c.app, "Ciśnienie i klimatyzacja");
}

/* ======================= dekompresja ======================= */

fn decomp(c: &Ctx, t: f32, stage: usize) {
    let d = fu::decomp(t);
    let s = fu::stages(FusMode::Decomp);
    let r = c.app.scene.rect;
    if d.fog > 0.01 {
        c.p.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(225, 230, 236, (d.fog * 185.0) as u8));
    }
    if d.cut > 0.01 {
        let ctr = pos2(r.center().x, r.top() + r.height() * 0.42);
        let g = c.p.layout_no_wrap(format!("ok. {} minuty później", f(fu::CUT_MIN, 0)), FontId::proportional(26.0), Color32::from_white_alpha((d.cut * 255.0) as u8));
        let br = Rect::from_center_size(ctr, g.size() + vec2(36.0, 20.0));
        c.p.rect_filled(br, 10.0, Color32::from_rgba_unmultiplied(15, 23, 42, (d.cut * 210.0) as u8));
        c.p.galley(br.center() - g.size() / 2.0, g, Color32::WHITE);
    }
    if d.masks > 0.5 && t < fu::CUT + 21.0 {
        c.tag(pt(14.8, 4.72, -1.3), "maska tlenowa: pociągnij do siebie i załóż", YELLOW);
    }
    let mut i = Info::new(&c.p);
    let stv = &s[stage];
    i.head(format!("{}. {}", stage + 1, stv.title), Color32::from_rgb(stv.color[0], stv.color[1], stv.color[2]));
    i.line(stv.text, theme::PAPER);
    i.head(format!("lot {} ft · kabina {} ft · ΔP {} psi", f(d.alt, 0), f(d.cab, 0), f(d.dp, 1)), if d.cab > 14000.0 { RED } else if d.cab > 9550.0 { AMBER } else { theme::PAPER });
    let spd = match d.mach { Some(m) => format!("M {} ({} kt)", f(m, 2), f(d.ias, 0)), None => format!("{} kt", f(d.ias, 0)) };
    i.line(format!("prędkość {spd} · samolot {} ft/min · na panelu autopilota {} ft", f(d.vs, 0), f(d.alt_sel, 0)), if d.vs < -1000.0 { AMBER } else { theme::PAPER_2 });
    let tu = match fu::tuc(d.cab) {
        None => "bez ograniczeń".to_string(),
        Some(s) if s >= 120.0 => format!("ok. {} min", f(s / 60.0, 0)),
        Some(s) => format!("ok. {} s", f(s, 0)),
    };
    i.line(format!("świadomość bez tlenu: {tu} · maski: {}", if d.masks > 0.5 { "wypadły" } else { "w panelach nad fotelami" }), if fu::tuc(d.cab).is_some_and(|s| s < 60.0) { RED } else if fu::tuc(d.cab).is_some() { AMBER } else { theme::PAPER_2 });
    // alarm na górnym ekranie (E/WD)
    if t > 5.5 && d.cab > 9550.0 && t < fu::CUT + 18.0 {
        let master = t < 20.0 && (c.app.time * 2.0).fract() < 0.5;
        i.draw(92.0, move |p, r| {
            p.rect_filled(r, 6.0, Color32::from_rgb(8, 10, 12));
            if master {
                p.rect_stroke(r.shrink(1.0), 6.0, Stroke::new(2.0_f32, E_RED), StrokeKind::Inside);
            }
            mono(p, r.left_top() + vec2(10.0, 8.0), Align2::LEFT_TOP, "CAB PR EXCESS CAB ALT", E_RED, 12.0);
            for (k, l) in ["- CREW OXY MASKS.......USE", "- SIGNS..................ON", "- EMER DESCENT....INITIATE", "- PAX OXY MASKS.....MAN ON"].iter().enumerate() {
                mono(p, r.left_top() + vec2(10.0, 26.0 + k as f32 * 15.0), Align2::LEFT_TOP, l, E_CYAN, 10.5);
            }
        });
    }
    if d.masks > 0.5 {
        let left = (1.0 - ((t - 8.0) / 40.0).clamp(0.0, 1.0)) * 100.0;
        bar(&mut i, left / 100.0, YELLOW, format!("tlen z generatora nad fotelem: {}% zapasu (ok. 13 min)", f(left, 0)));
    }
    let end = fu::CUT + 29.0;
    let n = 120;
    let alt: Vec<(f32, f32)> = (0..=n).map(|k| { let s = end * k as f32 / n as f32; (s, fu::decomp(s).alt) }).collect();
    let cab: Vec<(f32, f32)> = (0..=n).map(|k| { let s = end * k as f32 / n as f32; (s, fu::decomp(s).cab) }).collect();
    let ch = Chart { xr: (0.0, end), yr: (0.0, 40000.0), series: vec![(alt, GREY), (cab, RED)], hlines: vec![(14000.0, AMBER, "maski wypadają same"), (10000.0, GREEN, "da się oddychać")], marker: t.min(end), label: "wysokość lotu (szara) i w kabinie (czerwona), ft", xlabel: "czas (s; przeskok o ok. 4 min)" };
    i.draw(120.0, move |p, r| ch.paint(p, r));
    stage_list(&mut i, s, t, stage);
    i.note("Po pęknięciu ciśnienie w kabinie w 2–3 s spada do takiego, jak za oknem. Zniżanie awaryjne trwa ok. 4–5 minut – przebieg pokazuje jego początek i koniec w prawdziwym tempie, a środek pomija.");
    let _ = (SKY, E_AMBER, E_WHITE);
    i.show(c.app, "Dekompresja");
}
