//! Rejestratory lotu – sprzęt laboratoriów: nadajnik awaryjny ELT pod sufitem tylnej części kabiny z anteną
//! na grzbiecie kadłuba (zawsze w modelu) oraz stół przy ogonie z rejestratorem parametrów rozkładanym na części
//! (pokrywa, moduł pamięci: pancerz, izolacja, blok parafiny, płytka pamięci; nadajnik podwodny) i moduł
//! pamięci na stanowisku prób – widoczne tylko w przebiegach.

use glam::{Mat4, Vec3};

use super::a320::{fus_row, node, pt, Part, PlaneState, GROUND};
use super::a320_structure::{REC_X, REC_Z};
use crate::geom::{Mat, MeshBuilder, Piece};

pub const N_TABLE: u32 = 184;
pub const N_BODY: u32 = 185;
pub const N_COVER: u32 = 186;
pub const N_SHELL: u32 = 187;
pub const N_INS: u32 = 188;
pub const N_WAX: u32 = 189;
pub const N_BOARD: u32 = 190;
pub const N_ULB: u32 = 191;
pub const N_TEST: u32 = 192;

/// Nadajnik ELT: położenie wzdłuż kadłuba (układ pomiarów).
const ELT_X: f32 = 28.6;

const ORANGE: Mat = Mat::new(0xf26a1b, 0.55);
const STRIPE: Mat = Mat::new(0xe8ecef, 0.8);
const DARK: Mat = Mat::new(0x23272d, 0.3);
const STEEL: Mat = Mat::metal(0x9ba1a8, 0.5);
const WOOD: Mat = Mat::new(0x8a6f4e, 0.35);
const BOARD: Mat = Mat::new(0x1d6b3a, 0.45);
const ELT: Mat = Mat::new(0xd4a017, 0.5);
const ANT: Mat = Mat::new(0xeef1f4, 0.6);

/// Rejestrator parametrów lotu w samolocie (układ programu).
pub fn fdr() -> Vec3 {
    pt(REC_X, 4.06, REC_Z[0])
}
/// Antena ELT na grzbiecie kadłuba i sam nadajnik pod sufitem.
pub fn elt_ant() -> Vec3 {
    pt(ELT_X, fus_row(ELT_X)[0], 0.0)
}
pub fn elt_p() -> Vec3 {
    elt_ant() - Vec3::Y * 0.32
}
/// Stół na ziemi przy ogonie (lewa burta) i wysokość blatu.
pub fn table() -> Vec3 {
    pt(29.6, 0.2, 3.9)
}
pub fn top() -> f32 {
    GROUND + 0.86
}
/// Rejestrator na stole i moduł pamięci na stanowisku prób.
pub fn bench() -> Vec3 {
    let t = table();
    Vec3::new(t.x - 0.15, top(), t.z)
}
pub fn test_p() -> Vec3 {
    let t = table();
    Vec3::new(t.x + 0.05, top(), t.z)
}

fn cuboid(m: &mut MeshBuilder, c: Vec3, h: Vec3, mat: Mat, tag: u32) {
    m.add_all(&Piece::cuboid(c, h), mat, tag);
}

pub fn add(m: &mut MeshBuilder) {
    let part = Part::Recorders.id();
    // ELT: skrzynka pod sufitem i antena-płetwa na grzbiecie
    cuboid(m, elt_p(), Vec3::new(0.16, 0.06, 0.08), ELT, part);
    cuboid(m, elt_ant() + Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.08, 0.1, 0.01), ANT, part);
    // stół
    let tb = table();
    let t0 = top();
    let tt = part | node::bits(N_TABLE);
    cuboid(m, Vec3::new(tb.x, t0 - 0.025, tb.z), Vec3::new(0.75, 0.025, 0.42), WOOD, tt);
    for (dx, dz) in [(-0.68f32, -0.36f32), (-0.68, 0.36), (0.68, -0.36), (0.68, 0.36)] {
        m.add(&Piece::tube(Vec3::new(tb.x + dx, tb.y, tb.z + dz), Vec3::new(tb.x + dx, t0 - 0.05, tb.z + dz), 0.025, 8), STEEL, tt);
    }
    // rejestrator: korpus z elektroniką, pokrywa, moduł pamięci z przodu (−x) i jego warstwy, nadajnik podwodny
    let b = bench();
    let bp = part | node::bits(N_BODY);
    cuboid(m, b + Vec3::new(0.05, 0.1, 0.0), Vec3::new(0.18, 0.1, 0.12), ORANGE, bp);
    cuboid(m, b + Vec3::new(0.05, 0.1, 0.121), Vec3::new(0.15, 0.025, 0.002), STRIPE, bp);
    cuboid(m, b + Vec3::new(0.05, 0.1, -0.121), Vec3::new(0.15, 0.025, 0.002), STRIPE, bp);
    for k in 0..3 {
        cuboid(m, b + Vec3::new(k as f32 * 0.07, 0.2, 0.0), Vec3::new(0.025, 0.004, 0.1), BOARD, bp);
    }
    cuboid(m, b + Vec3::new(0.05, 0.004, 0.0), Vec3::new(0.24, 0.004, 0.16), DARK, bp);
    cuboid(m, b + Vec3::new(0.05, 0.207, 0.0), Vec3::new(0.185, 0.006, 0.125), ORANGE, part | node::bits(N_COVER));
    let cx = b + Vec3::new(-0.2, 0.1, 0.0);
    m.add(&Piece::cylinder(cx, Vec3::X, 0.085, 0.16, 24), ORANGE, part | node::bits(N_SHELL));
    m.add(&Piece::cylinder(cx, Vec3::X, 0.068, 0.13, 24), Mat::new(0xe5e7eb, 0.3), part | node::bits(N_INS));
    m.add(&Piece::cylinder(cx, Vec3::X, 0.05, 0.1, 20), Mat::new(0xf3e7b1, 0.4), part | node::bits(N_WAX));
    cuboid(m, cx, Vec3::new(0.035, 0.004, 0.028), BOARD, part | node::bits(N_BOARD));
    m.add(&Piece::cylinder(cx + Vec3::new(-0.13, 0.0, 0.0), Vec3::X, 0.022, 0.1, 12), DARK, part | node::bits(N_ULB));
    // moduł pamięci na stanowisku prób
    m.add(&Piece::cylinder(test_p() + Vec3::new(0.0, 0.085, 0.0), Vec3::X, 0.085, 0.16, 24), ORANGE, part | node::bits(N_TEST));
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Pozy stołu i części: [na blacie, pokrywa, rozłożenie, nadajnik, obrót, moduł na próbach]; None – sprzęt ukryty.
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    let hide = world * Mat4::from_scale(Vec3::ZERO);
    let Some(rc) = st.rec else {
        for n in N_TABLE..=N_TEST {
            out[n as usize] = hide;
        }
        return;
    };
    let show = |on: bool, m: Mat4| if on { world * m } else { hide };
    let b = bench();
    let build = rc[5] < 0.5;
    let on = rc[0] > 0.001 && build;
    let turn = Mat4::from_translation(b) * Mat4::from_rotation_y(std::f32::consts::PI * rc[4]) * Mat4::from_translation(-b);
    let base = turn * Mat4::from_translation(Vec3::Y * 0.25 * (1.0 - smooth(rc[0])));
    out[N_TABLE as usize] = world;
    out[N_BODY as usize] = show(on, base);
    out[N_COVER as usize] = show(on, base * Mat4::from_translation(Vec3::new(0.0, 0.28 * rc[1], 0.06 * rc[1])));
    for (n, d) in [(N_SHELL, 0.0f32), (N_INS, 0.2), (N_WAX, 0.38), (N_BOARD, 0.55)] {
        out[n as usize] = show(on, base * Mat4::from_translation(Vec3::new(-d * rc[2], 0.0, 0.0)));
    }
    out[N_ULB as usize] = show(on, base * Mat4::from_translation(Vec3::new(-0.06 * rc[3], 0.0, 0.0)));
    out[N_TEST as usize] = show(!build, Mat4::IDENTITY);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_beside_fuselage_and_elt_on_top() {
        // stół poza obrysem kadłuba, blat pod usterzeniem; antena ELT na grzbiecie
        let [top_y, _, hw, ..] = fus_row(29.6);
        assert!(table().z - 0.42 > hw + 0.3, "stół w kadłubie");
        assert!(top() < pt(29.6, top_y, 0.0).y);
        assert!(elt_p().y < elt_ant().y);
    }
}
