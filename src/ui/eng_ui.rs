//! Powietrze przepływające przez silniki w zakładkach o odwracaczu ciągu: zimny strumień z wentylatora leci
//! do tyłu, a po otwarciu drzwi – na boki i do przodu; gorący strumień z rdzenia zawsze do tyłu.

use eframe::egui::Color32;
use glam::Vec3;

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
