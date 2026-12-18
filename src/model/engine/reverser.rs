//! Układy demonstracyjne odwracacza. Tylko kaskadowy występuje na modelu A350.
use super::*;
use std::f32::consts::{FRAC_PI_2, TAU};

pub(super) fn cascade(m: &mut MeshBuilder, f: &Frame, scale: f32) {
    let id = node_part(EPart::Bypass, en::NACELLE, F_SKIN);
    // Otwarte kasety między podłużnicami. Łopatki zakrzywiają się ku wlotowi.
    for j in 0..24 {
        let a = j as f32 * TAU / 24.;
        let angles = lin(a, a + TAU / 24., 6);
        let rail = |x: f32, t: f32| f.p(x, (lerp_table(NAC_IN, x) + 4. + t * 15.) * scale, a);
        m.add(
            &Piece::grid(&lin(366., 449., 8), &[0., 1.], rail, None),
            DARK,
            id,
        );
        m.add(
            &Piece::tube(rail(366., 1.), rail(449., 1.), f.r(1.35), 8),
            CASE,
            id,
        );
        for k in 0..8 {
            let x = 378. + k as f32 * 9.8;
            let blade = |t: f32, th: f32| {
                f.p(
                    x - 9. * t * t,
                    (lerp_table(NAC_IN, x) + 4. + 15. * t) * scale,
                    th,
                )
            };
            m.add(
                &Piece::grid(&lin(0., 1., 5), &angles, blade, None),
                STATOR,
                id,
            );
            for w in angles.windows(2) {
                m.add(
                    &Piece::tube(blade(1., w[0]), blade(1., w[1]), f.r(0.65), 5),
                    STEEL,
                    id,
                );
            }
        }
    }
}

pub(super) fn doors(m: &mut MeshBuilder, f: &Frame) {
    let fixed = node_part(EPart::Bypass, en::SLEEVE, F_SKIN);
    let surface = |m: &mut MeshBuilder, x0: f32, x1: f32, a0: f32, a1: f32, id: u32| {
        let xs = lin(x0, x1, ((x1 - x0) / 8.).ceil() as usize + 1);
        let angles = lin(a0, a1, ((a1 - a0) * 16.).ceil() as usize + 1);
        let at = |x: f32, a: f32, t: f32| {
            f.p(
                x,
                lerp_table(NAC_IN, x) * (1. - t) + lerp_table(NAC_OUT, x) * t,
                a,
            )
        };
        for t in [0., 1.] {
            m.add(
                &Piece::grid(&xs, &angles, |x, a| at(x, a, t), None),
                if t == 0. { LINER } else { PAINT },
                id,
            );
        }
        for a in [a0, a1] {
            m.add(
                &Piece::grid(&xs, &[0., 1.], |x, t| at(x, a, t), None),
                CASE,
                id,
            );
        }
        for x in [x0, x1] {
            m.add(
                &Piece::grid(&angles, &[0., 1.], |a, t| at(x, a, t), None),
                DARK,
                id,
            );
        }
    };
    // Cztery otwory w poszyciu pozostają drożne po obrocie drzwi.
    surface(m, 366., 390., 0., TAU, fixed);
    surface(m, 470., 600., 0., TAU, fixed);
    for (i, &node) in en::DOOR.iter().enumerate() {
        let a = (i as f32 + 0.5) * FRAC_PI_2;
        let id = node_part(EPart::Bypass, node, 0);
        surface(m, 390., 470., a + 0.55, a + FRAC_PI_2 - 0.55, fixed);
        surface(m, 391., 469., a - 0.543, a + 0.543, id);
        for off in [-0.5, -0.25, 0., 0.25, 0.5] {
            let th = a + off;
            m.add(
                &Piece::tube(f.p(392., 144., th), f.p(468., 138., th), f.r(2.2), 8),
                STEEL,
                id,
            );
        }
        for side in [-1., 1.] {
            let th = a + side * 0.55;
            m.add(
                &Piece::tube(f.p(430., 142., th), f.p(430., 173., th), f.r(4.), 12),
                CASE,
                fixed,
            );
            m.add(
                &Piece::tube(f.p(430., 173., th), f.p(430., 175., th), f.r(2.5), 8),
                STEEL,
                fixed,
            );
        }
    }
}

pub(super) const BUCKET_ANGLE: f32 = 0.78;
pub(super) fn bucket_pivot(f: &Frame, side: f32) -> Vec3 {
    Vec3::new(f.x(815.), 0., side * f.r(126.))
}
pub(super) fn buckets(m: &mut MeshBuilder, f: &Frame) {
    let base = node_part(EPart::Nozzle, en::NACELLE, 0);
    for (i, &node) in en::BUCKET.iter().enumerate() {
        let side = if i == 0 { 1. } else { -1. };
        let id = node_part(EPart::Nozzle, node, 0);
        let pivot = bucket_pivot(f, side);
        let at = |u: f32, v: f32, t: f32| {
            let crown = 24. * u * (1. - u) * 4.;
            let depth = 126. + crown - 38. * v * v * (1. - u) + t;
            Vec3::new(
                f.x(815. + 176. * u),
                f.r(v * (87. + 12. * u)),
                side * f.r(depth),
            )
        };
        let us = lin(0., 1., 20);
        let vs = lin(-1., 1., 24);
        for t in [0., 3.] {
            m.add(
                &Piece::grid(&us, &vs, |u, v| at(u, v, t), None),
                if t == 0. { DARK } else { CASE },
                id,
            );
        }
        for u in [0., 1.] {
            m.add(
                &Piece::grid(&vs, &[0., 3.], |v, t| at(u, v, t), None),
                STEEL,
                id,
            );
        }
        for v in [-1., 1.] {
            m.add(
                &Piece::grid(&us, &[0., 3.], |u, t| at(u, v, t), None),
                STEEL,
                id,
            );
            let pin = at(0., v, 0.);
            let root = Vec3::new(f.x(590.), f.r(v * 87.), side * f.r(100.));
            m.add(&Piece::tube(root, pin, f.r(5.), 10), CASE, base);
            m.add(
                &Piece::tube(pin, pivot + Vec3::Y * f.r(v * 87.), f.r(4.), 10),
                STEEL,
                base,
            );
        }
        m.add(
            &Piece::tube(
                pivot - Vec3::Y * f.r(90.),
                pivot + Vec3::Y * f.r(90.),
                f.r(5.),
                14,
            ),
            STEEL,
            base,
        );
        for v in [-0.92, -0.46, 0., 0.46, 0.92] {
            for w in us.windows(2) {
                m.add(
                    &Piece::tube(at(w[0], v, 3.), at(w[1], v, 3.), f.r(1.8), 6),
                    STEEL,
                    id,
                );
            }
        }
    }
}
