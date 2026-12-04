//! Mały odrzutowiec pasażerski (ok. 30 m długości) – samolot lecący w śladzie wirów brzegowych A350.
//! Prosta bryła: kadłub, skośne skrzydła, usterzenie i dwa silniki pod skrzydłami; nos w stronę −x, środek
//! w początku układu (węzeł 0).

use std::f32::consts::TAU;

use glam::Vec3;

use crate::geom::{Mat, MeshBuilder, Piece};

const SKIN: Mat = Mat::new(0xeef1f4, 0.55);
const WING: Mat = Mat::new(0xc5ccd3, 0.45);
const TAIL: Mat = Mat::new(0xf4c20d, 0.45);
const NACELLE: Mat = Mat::new(0x9aa3ad, 0.5);
const WINDOW: Mat = Mat::new(0x24394c, 0.9);

/// Zamknięty przekrój profilu: cięciwa `c` od krawędzi natarcia `le`, grubość względna `t`.
fn foil_ring(le: Vec3, c: f32, t: f32, vertical: bool) -> Vec<Vec3> {
    (0..20)
        .map(|i| {
            let a = i as f32 / 20.0 * TAU;
            let s = (1.0 - a.cos()) / 2.0;
            let half = 5.0 * t * c * (0.2969 * s.sqrt() - 0.126 * s - 0.3516 * s * s + 0.2843 * s.powi(3) - 0.1036 * s.powi(4));
            let off = if a < std::f32::consts::PI { half } else { -half };
            if vertical { le + Vec3::new(s * c, 0.0, off) } else { le + Vec3::new(s * c, off, 0.0) }
        })
        .collect()
}

/// Powierzchnia nośna od przekroju u nasady do końcówki (para krawędź natarcia, cięciwa).
fn surface(root: (Vec3, f32), tip: (Vec3, f32), t: f32, vertical: bool) -> Piece {
    Piece::loft(&[foil_ring(root.0, root.1, t, vertical), foil_ring(tip.0, tip.1, t * 0.8, vertical)], true)
}

pub fn build() -> MeshBuilder {
    let mut m = MeshBuilder::default();
    // kadłub: zaokrąglony nos, walec, zwężający się ogon (lekko uniesiony)
    let prof = [(-15.0, 0.02), (-14.6, 0.55), (-13.8, 1.05), (-12.4, 1.45), (-10.0, 1.62), (7.0, 1.62), (10.5, 1.25), (13.5, 0.7), (15.0, 0.18)];
    let rows: Vec<Vec<Vec3>> = prof
        .iter()
        .map(|&(x, r)| {
            let up = if x > 7.0 { (x - 7.0) / 8.0 * 0.9 } else { 0.0 };
            (0..18).map(|k| {
                let a = k as f32 / 18.0 * TAU;
                Vec3::new(x, up + r * a.cos(), r * a.sin())
            }).collect()
        })
        .collect();
    m.add(&Piece::loft(&rows, false), SKIN, 0);
    // okna kokpitu i pas okien kabiny
    m.add(&Piece::cylinder(Vec3::new(-13.0, 0.75, 0.0), Vec3::Z, 0.32, 2.0, 12), WINDOW, 0);
    for k in 0..14 {
        let x = -10.0 + k as f32 * 1.25;
        m.add_sym(&Piece::sphere(Vec3::new(x, 0.45, 1.6), 0.14, 6), WINDOW, 0);
    }
    // skrzydła: skos ok. 25°, lekki wznios
    let wing = surface((Vec3::new(-2.6, -0.8, 1.2), 5.2), (Vec3::new(3.6, 0.3, 14.0), 1.6), 0.13, false);
    m.add_sym(&wing, WING, 0);
    // silniki pod skrzydłami
    let nac = Piece::revolve(&[(-2.0, 0.05), (-1.95, 0.72), (-1.2, 0.8), (1.2, 0.68), (2.0, 0.45), (2.3, 0.05)], 16, Vec3::new(-2.2, -1.9, 4.8));
    m.add_sym(&nac, NACELLE, 0);
    m.add_sym(&surface((Vec3::new(-1.6, -1.4, 4.8), 2.6), (Vec3::new(-0.8, -0.9, 4.8), 2.4), 0.25, true), WING, 0);
    // usterzenie poziome i pionowe
    m.add_sym(&surface((Vec3::new(10.6, 1.0, 0.6), 3.0), (Vec3::new(13.6, 1.5, 5.6), 1.2), 0.1, false), WING, 0);
    m.add(&surface((Vec3::new(9.8, 1.4, 0.0), 4.2), (Vec3::new(13.8, 6.4, 0.0), 1.8), 0.11, true), TAIL, 0);
    m
}
