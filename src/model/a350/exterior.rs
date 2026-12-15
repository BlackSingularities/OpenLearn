//! Detale poszycia w układzie kadłuba. Okna zajmują pełne pola siatki,
//! a obwód każdego pola łączy się z owalnym kołnierzem bez nakładania szyb na lakier.
use super::{
    fus_n, fus_pt, fus_theta, node, side_canvas, side_outline, side_pt, side_rect, Part, DOOR_HW,
    DOOR_YB, DOOR_YT, FRAME0_X, PAINT, WIN_PITCH, WIN_Y,
};
use crate::geom::{lin, Mat, MeshBuilder, Piece, F_SKIN};
use glam::Vec3;
use std::f32::consts::PI;

pub const HALF: f32 = 0.21;
const STEP: f32 = PI / 48.0;
const RUBBER: Mat = Mat::new(0x282e36, 0.18).finish(crate::geom::Finish::Rubber);
const SATIN: Mat = Mat::metal(0xb9c0c6, 0.60);

pub fn cut(xs: &[f32], x: f32, th: f32) -> bool {
    if !(17.0 * STEP..24.0 * STEP).contains(&th.abs()) {
        return false;
    }
    let i = xs.partition_point(|&w| w < x - HALF);
    xs.get(i).is_some_and(|&w| w < x + HALF)
}

fn coating(x: f32) -> Mat {
    let section = ((x - FRAME0_X) / (6.0 * WIN_PITCH)).floor() as i32;
    Mat {
        gloss: [0.61, 0.65, 0.60, 0.63][section.rem_euclid(4) as usize],
        ..PAINT
    }
}

pub fn skin(mut piece: Piece) -> Piece {
    piece.cols = Some(piece.pos.iter().map(|p| coating(p.x)).collect());
    piece
}

pub fn windows(m: &mut MeshBuilder, xs: &[f32]) {
    let part = Part::Fuselage.id();
    for (i, &x) in xs.iter().enumerate() {
        let at = |u, v, lift| side_pt(x + u, WIN_Y + v, lift);
        // Siedem przedziałów na każdym boku, tak jak w siatce obwodu kadłuba.
        let border: Vec<_> = (0..28)
            .map(|k| {
                let t = (k % 7) as f32;
                let a = x - HALF;
                let b = x + HALF;
                let point = |x, j| fus_pt(x, j * STEP, 0.0);
                match k / 7 {
                    0 => point(a, 17.0).lerp(point(b, 17.0), t / 7.0),
                    1 => point(b, 17.0 + t),
                    2 => point(b, 24.0).lerp(point(a, 24.0), t / 7.0),
                    _ => point(a, 24.0 - t),
                }
            })
            .collect();
        let ring = |scale: f32, lift: f32| -> Vec<Vec3> {
            (0..28)
                .map(|k| {
                    let t = PI * (0.75 - k as f32 / 14.0);
                    let se = |v: f32| v.signum() * v.abs().powf(2.0 / 2.8);
                    at(
                        0.16 * scale * se(t.cos()),
                        0.235 * scale * se(t.sin()),
                        lift,
                    )
                })
                .collect()
        };
        let outer = ring(1.11, 0.0);
        let mut rows = vec![border];
        for t in [0.25, 0.5, 0.75] {
            rows.push(
                rows[0]
                    .iter()
                    .zip(&outer)
                    .map(|(&a, &b)| {
                        let p = a.lerp(b, t);
                        side_pt(p.x, p.y, 0.0)
                    })
                    .collect(),
            );
        }
        rows.push(outer);
        m.add_sym(&Piece::loft(&rows, false), coating(x), part | F_SKIN);
        for (mat, profile) in [
            (SATIN, [(1.11, 0.0), (1.07, 0.003), (1.01, -0.003)]),
            (RUBBER, [(1.01, -0.003), (0.97, -0.010), (0.95, -0.036)]),
            (
                Mat::new(0x98a2ae, 0.36),
                [(0.95, -0.036), (0.96, -0.069), (1.05, -0.125)],
            ),
        ] {
            m.add_sym(
                &Piece::loft(&profile.map(|(s, h)| ring(s, h)), false),
                mat,
                part,
            );
        }
        // Szyba wewnętrzna i zewnętrzna. Współrzędne rolety są w tym samym owalu.
        let width = |v: f32| 0.154 * (1.0 - (v / 0.226).abs().powf(2.8)).max(0.0).powf(1.0 / 2.8);
        let pane = |bottom, lift| {
            Piece::grid(
                &lin(bottom, 0.226, 18),
                &[-1.0, 0.0, 1.0],
                |v, u| at(u * width(v), v, lift),
                None,
            )
        };
        m.add_sym(
            &pane(-0.226, -0.062),
            Mat::glass(0x52667c).finish(crate::geom::Finish::CabinGlass),
            part,
        );
        m.add_sym(
            &pane(-0.226, -0.017),
            Mat::glass(0x20364d).finish(crate::geom::Finish::CabinGlass),
            part,
        );
        for side in [-1.0, 1.0] {
            let seed = (i * 13 + if side > 0.0 { 3 } else { 8 }) % 17;
            if seed >= 6 {
                continue;
            }
            let y = [0.13, 0.065, -0.045, 0.106, -0.12, 0.016][seed];
            let flip = |p: Piece| if side > 0.0 { p } else { p.mirrored_z() };
            let id = part | node::bits(node::FURNISH);
            m.add(&flip(pane(y, -0.089)), Mat::new(0xd5d4cb, 0.18), id);
            let edge = |u| at(width(y) * u, y, -0.085);
            m.add(
                &flip(Piece::tube(edge(-0.98), edge(0.98), 0.006, 8)),
                SATIN,
                id,
            );
            m.add(
                &flip(Piece::tube(edge(-0.19), edge(0.19), 0.009, 8)),
                RUBBER,
                id,
            );
        }
    }
}

pub fn door(m: &mut MeshBuilder, x: f32, side: f32, id: u32) {
    let at = side_canvas(x, side);
    let rim = |k, h| {
        super::round_rect(x, DOOR_YB + k, DOOR_YT - k, DOOR_HW - k, 0.20 - k)
            .into_iter()
            .map(|[a, b]| side_pt(a, b, h) * Vec3::new(1.0, 1.0, side))
            .collect::<Vec<_>>()
    };
    m.add(
        &Piece::loft(
            &[
                rim(0.0, 0.009),
                rim(0.005, 0.013),
                rim(0.012, 0.008),
                rim(0.018, -0.09),
            ],
            false,
        ),
        RUBBER,
        id,
    );
    m.add(
        &Piece::tube(at(-0.04, 0.0, 0.024), at(0.24, 0.0, 0.025), 0.013, 12),
        SATIN,
        id,
    );
    m.add(
        &Piece::cylinder(at(-0.04, 0.0, 0.023), Vec3::Z, 0.024, 0.023, 18),
        SATIN,
        id,
    );
    m.add(
        &Piece::cylinder(at(-0.04, 0.0, 0.036), Vec3::Z, 0.008, 0.006, 6),
        RUBBER,
        id,
    );
    for v in [-0.62f32, 0.51] {
        let p = |dy| at(-side * (DOOR_HW - 0.036), v + dy, 0.012);
        m.add(&Piece::tube(p(-0.078), p(0.078), 0.013, 12), SATIN, id);
        for dy in [-0.055, 0.055] {
            m.add(
                &Piece::tube(p(dy - 0.017), p(dy + 0.017), 0.018, 12),
                PAINT,
                id,
            );
        }
    }
}

pub fn panels(m: &mut MeshBuilder) {
    let id = Part::Fuselage.id();
    for (x, y, hw, hh) in [
        (-27.0, -1.68, 0.32, 0.215),
        (-25.85, -1.62, 0.19, 0.15),
        (16.15, -1.85, 0.28, 0.21),
        (24.15, -0.65, 0.24, 0.165),
    ] {
        for side in [1.0, -1.0] {
            if side < 0.0 && x > 0.0 && x < 20.0 {
                continue;
            }
            m.add(
                &side_rect(x, y - hh, y + hh, hw, 0.055, 0.0, side, 0.004),
                Mat {
                    gloss: 0.48,
                    ..PAINT
                },
                id,
            );
            m.add(
                &side_outline(x, y - hh, y + hh, hw, 0.055, 0.008, side),
                Mat::new(0x757e89, 0.32),
                id,
            );
            for u in [-hw + 0.04, 0.0, hw - 0.04] {
                for v in [y - hh + 0.032, y + hh - 0.032] {
                    let th = fus_theta(x + u, v) * side;
                    m.add(
                        &Piece::cylinder(
                            fus_pt(x + u, th, 0.009),
                            fus_n(x + u, th),
                            0.009,
                            0.005,
                            8,
                        ),
                        SATIN,
                        id,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_cut_preserves_frames_and_blank_sections() {
        let windows = [-2.0, -2.0 + WIN_PITCH, 1.0];
        for side in [-1.0, 1.0] {
            for x in windows {
                for j in 0..48 {
                    let th = side * (j as f32 + 0.5) * STEP;
                    assert_eq!(cut(&windows, x, th), (17..24).contains(&j));
                    assert!(!cut(&windows, x + HALF + 0.01, th));
                    assert!(!cut(&windows, x - HALF - 0.01, th));
                }
            }
        }
    }
}
