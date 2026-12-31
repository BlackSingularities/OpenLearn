//! Powietrze przepływające przez silniki w zakładkach o odwracaczu ciągu: zimny strumień z wentylatora leci
//! do tyłu, a po otwarciu drzwi – na boki i do przodu; gorący strumień z rdzenia zawsze do tyłu. Do tego podpisy
//! części lewego silnika w zakładkach, które zaglądają do środka.

use eframe::egui::{vec2, Color32, Stroke};
use glam::Vec3;

use super::lab::Ctx;
use super::particles::{along, occlude, Look};
use crate::app::App;
use crate::lesson::{Ctl, Field};
use crate::model::{a320, cfm56};

const COLD: Color32 = Color32::from_rgb(125, 211, 252);
const HOT: Color32 = Color32::from_rgb(251, 146, 60);

pub fn draw(app: &App) {
    let shown = |c: &Ctl| matches!(c, Ctl::Slider { field: Field::Reverser, .. } | Ctl::Play { anim: crate::lesson::Anim::Reverse, .. });
    let st = &app.live.plane;
    if !app.tab().controls.iter().any(shown) || st.run < 0.3 {
        return;
    }
    let _o = occlude();
    let world = app.scene.nodes[a320::node::WORLD as usize];
    let c = a320::engine_inlet();
    let both = |v: Vec<Vec<Vec3>>| -> Vec<Vec<Vec3>> {
        v.into_iter()
            .flat_map(|p| {
                let l: Vec<Vec3> = p.into_iter().map(|q| q + c).collect();
                let r = l.iter().map(|q| Vec3::new(q.x, q.y, -q.z)).collect();
                [l, r]
            })
            .collect()
    };
    let (cold, hot) = cfm56::streams(st.reverser);
    let k = st.n1();
    let time = app.time as f32;
    along(world, &both(cold), 120 + (260.0 * k) as usize, Look::new(COLD, 2.6, 4.0, 0.75), time);
    along(world, &both(hot), 16 + (32.0 * k) as usize, Look::new(HOT, 2.8, 5.0, 0.8), time);
}

/// Podpis części: (x od wlotu, promień, kąt od góry), odsunięcie pigułki na ekranie, tekst.
type Label = ((f32, f32, f32), (f32, f32), &'static str);

const UNDER: [Label; 6] = [
    ((1.80, 1.09, 101.0), (150.0, 40.0), "zbiornik oleju"),
    ((1.80, 1.06, 140.0), (170.0, 70.0), "wymiennik ciepła paliwo–olej"),
    ((1.50, 1.07, 160.0), (150.0, 120.0), "skrzynka napędów"),
    ((1.28, 1.07, 193.0), (-20.0, 130.0), "rozrusznik"),
    ((1.48, 1.08, 72.0), (-150.0, -150.0), "przepływomierz paliwa"),
    ((1.76, 1.03, 28.0), (-60.0, -190.0), "hydraulika odwracacza"),
];
const DRESS: [Label; 8] = [
    ((1.81, 0.455, 45.0), (-150.0, -60.0), "zawory upustowe"),
    ((2.13, 0.44, 72.0), (-90.0, 170.0), "siłownik kierownic"),
    ((2.40, 0.37, 50.0), (-70.0, -170.0), "upust powietrza dla samolotu"),
    ((2.64, 0.462, 88.0), (10.0, 210.0), "pierścień paliwa z wtryskiwaczami"),
    ((2.755, 0.50, 118.0), (170.0, 110.0), "świeca zapłonowa"),
    ((3.15, 0.51, 60.0), (130.0, 170.0), "sondy temperatury spalin"),
    ((3.36, 0.57, 60.0), (190.0, 60.0), "rurki chłodzące kadłub turbiny"),
    ((2.95, 0.54, 15.0), (110.0, -130.0), "cięgno ciągu"),
];
const STAGES: [Label; 5] = [
    ((1.46, 0.46, 70.0), (-60.0, -190.0), "sprężarka niskiego ciśnienia"),
    ((2.28, 0.29, 70.0), (-30.0, 200.0), "sprężarka wysokiego ciśnienia"),
    ((2.82, 0.37, 70.0), (20.0, -190.0), "komora spalania"),
    ((3.0, 0.30, 62.0), (60.0, 170.0), "turbina wysokiego ciśnienia"),
    ((3.24, 0.50, 70.0), (130.0, -120.0), "turbina niskiego ciśnienia"),
];
const SHAFTS: [Label; 4] = [
    ((1.80, 0.055, 80.0), (-90.0, 250.0), "wał N1"),
    ((1.915, 0.135, 60.0), (-20.0, -210.0), "łożysko 3"),
    ((1.995, 0.125, 120.0), (60.0, 220.0), "koła zębate do skrzynki napędów"),
    ((2.64, 0.19, 70.0), (60.0, -210.0), "wał N2"),
];

/// Podpisy z odnośnikami do części lewego silnika.
pub(crate) fn labels(c: &Ctx) {
    let st = &c.app.live.plane;
    let list: &[Label] = match c.app.tab().title {
        "Pod osłonami silnika" if st.cowl > 0.9 => &UNDER,
        "Osprzęt rdzenia" => &DRESS,
        "Sprężarka, komora spalania, turbina" => &STAGES,
        "Dwa wały" => &SHAFTS,
        _ => return,
    };
    let e = a320::engine_inlet();
    let line = Color32::from_rgba_unmultiplied(255, 255, 255, 170);
    // odsunięcia dobrane dla okna o wysokości ok. 1300 punktów
    let k = (c.app.scene.rect.height() / 1300.0).clamp(0.4, 1.2);
    for &((x, r, d), (dx, dy), text) in list {
        let Some(s) = c.pr(e + cfm56::rd(x, r, d)) else { continue };
        let t = s + vec2(dx, dy) * k;
        c.p.line_segment([s, t], Stroke::new(1.0_f32, line));
        c.p.circle_filled(s, 3.0, Color32::WHITE);
        c.tag_at(t, text, Color32::WHITE);
    }
}
