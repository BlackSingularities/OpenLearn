//! Nakładki laboratoriów kokpitu: kółko i podpis przy elemencie, którego pilot właśnie dotyka, oraz ramka z opisem
//! etapu, najważniejszymi liczbami i listą etapów. Same ekrany, okienka FCU i lampki maluje `a320_du` w scenie 3D.

use eframe::egui::{pos2, vec2, Align2, Color32, FontId, Rect, Stroke};

use super::lab::{f, stage_list, txt, Ctx, Info};
use super::theme;
use crate::ck::{self, CkMode, NdMode, State, Warn};

const HAND: Color32 = Color32::from_rgb(250, 204, 21);
const OK: Color32 = Color32::from_rgb(74, 222, 128);
const COMP: Color32 = Color32::from_rgb(232, 121, 249);
const PILOT: Color32 = Color32::from_rgb(56, 189, 248);
const ALARM: Color32 = Color32::from_rgb(248, 113, 113);

/// Odstęp tysięcy: 31000 → „31 000”.
fn thousands(v: f32) -> String {
    let n = v.round() as i32;
    if n >= 1000 { format!("{} {:03}", n / 1000, n % 1000) } else { n.to_string() }
}

pub(crate) fn draw(c: &Ctx, md: CkMode) {
    let stg = ck::stages(md);
    let t = ck::clock(md, c.app.tl.t);
    let s = ck::state(md, t);
    // kółko pulsuje wokół elementu, podpis pod nim
    if let Some((at, label)) = s.act {
        if let (Some(q), false) = (c.pr(at), c.app.scene.cam.flying()) {
            // promień z odległości kamery: ok. 1,6 cm w kokpicie
            let r = c.pr(at + glam::Vec3::Z * 0.017).map_or(30.0, |e| (e - q).length()).clamp(18.0, 80.0);
            let pulse = 0.5 + 0.5 * (c.app.time as f32 * 5.0).sin();
            c.p.circle_stroke(q, r + 4.0 * pulse, Stroke::new(3.0_f32, HAND));
            c.tag_at(q + vec2(0.0, r + 20.0), label, HAND);
        }
    }
    let k = s.stage;
    let mut i = Info::new(&c.p);
    i.head(format!("{}. {}", k + 1, stg[k].title), theme::rgb(stg[k].color));
    i.line(stg[k].text, theme::PAPER);
    match md {
        CkMode::Nd => nd(&mut i, &s),
        CkMode::Start => engines(&mut i, &s, true),
        CkMode::Fire => {
            engines(&mut i, &s, false);
            drill(&mut i, &s);
        }
        CkMode::Fcu => fcu(&mut i, &s),
    }
    stage_list(&mut i, stg, t, k);
    i.show(c.app, "Przebieg");
}

/// Wiersze „nazwa – wartość”.
fn table(i: &mut Info, rows: Vec<(String, String, Color32)>) {
    i.draw(rows.len() as f32 * 20.0 + 6.0, move |p, r| {
        for (k, (a, b, c)) in rows.iter().enumerate() {
            let y = r.top() + 11.0 + k as f32 * 20.0;
            txt(p, pos2(r.left(), y), Align2::LEFT_CENTER, a, 12.5, theme::PAPER_3);
            p.text(pos2(r.right(), y), Align2::RIGHT_CENTER, b, FontId::new(12.5, theme::bold()), *c);
        }
    });
}

fn nd(i: &mut Info, s: &State) {
    let mode = match s.nd {
        NdMode::Arc => "ARC – widok do przodu",
        NdMode::Rose => "ROSE – samolot na środku",
        NdMode::Plan => "PLAN – północ u góry",
    };
    let next = ck::ROUTE[(s.leg + 1).min(ck::ROUTE.len() - 1)];
    let d = (next.0 - s.pos).length();
    table(
        i,
        vec![
            ("Tryb mapy".into(), mode.into(), PILOT),
            ("Zasięg".into(), format!("{} mil = {} km", s.range, f(s.range * 1.852, 0)), PILOT),
            (format!("Do punktu {}", next.1), format!("{} mil = {} km", f(d, 1), f(d * 1.852, 0)), OK),
            ("Kurs".into(), format!("{}°", f(s.hdg, 0)), HAND),
        ],
    );
}

/// Dwa silniki: paski obrotów rdzenia N2 i wentylatora N1, temperatura spalin i paliwo.
fn engines(i: &mut Info, s: &State, start: bool) {
    let s = *s;
    i.draw(96.0, move |p, r| {
        let half = r.width() * 0.5;
        for k in 0..2 {
            let x = r.left() + k as f32 * half;
            let w = half - 10.0;
            let title = if k == 0 { "Silnik 1 (lewy)" } else { "Silnik 2 (prawy)" };
            p.text(pos2(x, r.top() + 8.0), Align2::LEFT_CENTER, title, FontId::new(12.5, theme::bold()), if !start && k == 0 && s.fire { ALARM } else { theme::PAPER });
            for (j, (name, v, max)) in [("rdzeń N2", s.n2[k], 100.0f32), ("wentylator N1", s.n1[k], 100.0)].into_iter().enumerate() {
                let bar = Rect::from_min_size(pos2(x, r.top() + 20.0 + j as f32 * 19.0), vec2(w, 15.0));
                p.rect_filled(bar, 4.0, Color32::from_white_alpha(9));
                p.rect_filled(Rect::from_min_size(bar.min, vec2(w * (v / max).clamp(0.0, 1.0), 15.0)), 4.0, OK.gamma_multiply(0.35));
                if start && j == 0 {
                    // progi rozruchu: świeca, paliwo, odłączenie rozrusznika
                    for q in [16.0f32, 22.0, 50.0] {
                        p.line_segment([pos2(x + w * q / max, bar.bottom() - 4.0), pos2(x + w * q / max, bar.bottom() + 2.0)], Stroke::new(2.0_f32, HAND));
                    }
                }
                txt(p, bar.left_center() + vec2(5.0, 0.0), Align2::LEFT_CENTER, name, 10.5, theme::PAPER);
                txt(p, bar.right_center() - vec2(5.0, 0.0), Align2::RIGHT_CENTER, format!("{}%", f(v, 0)), 11.0, theme::PAPER);
            }
            txt(p, pos2(x, r.top() + 68.0), Align2::LEFT_CENTER, format!("spaliny {} °C", f(s.egt[k], 0)), 12.0, theme::PAPER);
            txt(p, pos2(x, r.top() + 86.0), Align2::LEFT_CENTER, format!("paliwo {} kg/h", f((s.ff[k] / 10.0).round() * 10.0, 0)), 12.0, theme::PAPER);
        }
    });
    if start {
        i.note("Żółte kreski na pasku N2: świeca (16%), paliwo (22%), odłączenie rozrusznika (50%). Rozruch jest skrócony – naprawdę trwa ok. minuty na silnik.");
    }
}

/// Lista czynności po polsku, z odhaczonymi punktami.
fn drill(i: &mut Info, s: &State) {
    let done = match s.warn {
        Warn::None => return,
        Warn::Fire(n) => n as usize,
        Warn::Shut => 4,
    };
    let names = ["dźwignia ciągu 1 na bieg jałowy", "ENG MASTER 1 – odcięcie paliwa", "przycisk ENG 1 FIRE", "gaśnica AGENT 1"];
    i.draw(names.len() as f32 * 19.0 + 4.0, move |p, r| {
        for (k, n) in names.iter().enumerate() {
            let y = r.top() + 10.0 + k as f32 * 19.0;
            let c = if k < done { OK } else if k == done { PILOT } else { theme::PAPER_3 };
            p.circle_stroke(pos2(r.left() + 6.0, y), 4.5, Stroke::new(1.5_f32, c));
            if k < done {
                p.circle_filled(pos2(r.left() + 6.0, y), 4.5, c);
            }
            txt(p, pos2(r.left() + 19.0, y), Align2::LEFT_CENTER, n, 12.0, c);
        }
    });
}

fn fcu(i: &mut Info, s: &State) {
    let q = &s.fcu;
    let who = |sel: bool| if sel { ("wybiera pilot", PILOT) } else { ("wybiera komputer", COMP) };
    let (a, b) = (who(q.spd.is_some() && !q.spd_dot), who(q.hdg.is_some() && !q.hdg_dot));
    table(
        i,
        vec![
            ("Autopilot".into(), if q.ap1 { "AP1 włączony".into() } else { "wyłączony".into() }, if q.ap1 { OK } else { theme::PAPER_3 }),
            (format!("Prędkość {} w", f(s.ias, 0)), a.0.into(), a.1),
            (format!("Kurs {}°", f(s.hdg, 0)), b.0.into(), b.1),
            (format!("Wysokość {} ft", thousands((s.alt / 20.0).round() * 20.0)), format!("ustawione {} ft", thousands(q.alt)), PILOT),
        ],
    );
    i.note("1 węzeł (w) = 1,85 km/h, 1000 stóp (ft) = ok. 300 m. Lot przyspieszony ok. 6 razy.");
}
