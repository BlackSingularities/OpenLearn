use super::*;
use crate::geom::Finish;

const AL: Mat = Mat::metal(0xb7bfc6, 0.68).finish(Finish::Brushed);
const SEAL: Mat = Mat::new(0x282e36, 0.24).finish(Finish::Rubber);

pub(super) fn winglet() -> Piece {
    use wing_lights::{ROWS, SECTORS};
    let mut colors = Vec::new();
    let blue = Mat::new(0x122b68, 0.72).finish(Finish::Paint);
    let rows: Vec<Vec<Vec3>> = lin(W_TIP, W_REND, ROWS)
        .into_iter()
        .map(|r| {
            let u = (r - W_TIP) / W_WL;
            (0..SECTORS)
                .map(|i| {
                    let s = 0.5 - 0.5 * (i as f32 * std::f32::consts::TAU / SECTORS as f32).cos();
                    let band = u + 0.24 * s * s;
                    colors.push(if s < 0.015 {
                        AL
                    } else if band > 0.64 {
                        blue
                    } else if band > 0.60 {
                        WING
                    } else if band > 0.49 {
                        Mat::new(0x235db1, 0.68).finish(Finish::Paint)
                    } else {
                        WING
                    });
                    Surf::Wing.pt(r, s, i < SECTORS / 2)
                })
                .collect()
        })
        .collect();
    let mut piece = Piece::loft(&rows, true);
    colors.resize(colors.len() + rows[0].len() + 1, WING);
    colors.resize(piece.pos.len(), blue);
    wing_lights::cut(&mut piece);
    // Obie połówki pola pobierają płaską flagę metalu z tej samej
    // kolumny. Obrót indeksów zachowuje kierunek i wspólne normalne.
    let caps = SECTORS * 6;
    let skin = piece.idx.len() - caps;
    for quad in piece.idx[..skin].chunks_exact_mut(6) {
        if quad[0] as usize % SECTORS < SECTORS / 2 {
            quad[3..].rotate_left(1);
        } else {
            quad[..3].rotate_right(1);
        }
    }
    piece.cols = Some(colors);
    piece
}

// Oba końce siłownika mają osobne układy odniesienia. Tłoczysko śledzi
// sworzeń klapy, cylinder obraca się wokół nieruchomego sworznia.
fn drive(k: usize, side: usize) -> (Vec3, Vec3, u32, u32) {
    let r = W_CANOES[k];
    // Napęd leży na osi owiewki, między jej ściankami.
    let sign = if side == 0 {
        Vec3::ONE
    } else {
        Vec3::new(1.0, 1.0, -1.0)
    };
    let flap = if k == 0 {
        node::FLAP_IN
    } else {
        node::FLAP_OUT
    };
    (
        wing_lo(r, 0.688, -0.145) * sign,
        wing_lo(r, 0.842, -0.145) * sign,
        node::FLAP_DRIVE + (k * 4 + side * 2) as u32,
        flap[side],
    )
}

pub(super) fn pose_drives(out: &mut [Mat4], side: usize) {
    for k in 0..W_CANOES.len() {
        let (a, b, id, flap) = drive(k, side);
        let end = out[flap as usize].transform_point3(b);
        let rot = Mat4::from_quat(Quat::from_rotation_arc(
            (b - a).normalize(),
            (end - a).normalize(),
        ));
        out[id as usize] = Mat4::from_translation(a) * rot * Mat4::from_translation(-a);
        out[id as usize + 1] = Mat4::from_translation(end) * rot * Mat4::from_translation(-b);
    }
}

pub(super) fn drives(m: &mut MeshBuilder) {
    for k in 0..W_CANOES.len() {
        for side in 0..2 {
            let (a, b, id, flap) = drive(k, side);
            let part = |n| Part::Wing.id() | node::bits(n);
            let p = |t| a.lerp(b, t);
            let z = Vec3::Z * if side == 0 { 1.0 } else { -1.0 };
            for (q, n) in [(a, 0), (b, flap)] {
                m.add(&Piece::tube(q, q + Vec3::Y * 0.148, 0.049, 8), AL, part(n));
                m.add(&Piece::cylinder(q, z, 0.056, 0.136, 14), SEAL, part(n));
                m.add(&Piece::cylinder(q, z, 0.032, 0.157, 6), AL, part(n));
            }
            m.add(&Piece::tube(a, p(0.65), 0.047, 14), AL, part(id));
            m.add(&Piece::tube(p(0.61), p(0.66), 0.051, 14), SEAL, part(id));
            m.add(
                &Piece::tube(p(0.32), b, 0.028, 14),
                Mat::metal(0xe4e9ef, 0.94),
                part(id + 1),
            );
            for s in [-1.0, 1.0] {
                let offset = z * s * 0.066;
                m.add(
                    &Piece::tube(a + offset, p(0.62) + offset, 0.013, 6),
                    AL,
                    part(id),
                );
                m.add(
                    &Piece::tube(p(0.32) + offset, b + offset, 0.009, 6),
                    AL,
                    part(id + 1),
                );
                let hose = [
                    a,
                    p(0.1) + offset - Vec3::Y * 0.056,
                    p(0.36) + offset - Vec3::Y * 0.073,
                    p(0.54) - Vec3::Y * 0.04,
                ];
                for w in hose.windows(2) {
                    m.add(&Piece::tube(w[0], w[1], 0.009, 6), SEAL, part(id));
                }
            }
        }
    }
}

#[cfg(test)]
pub(super) fn check_drives(plane: &Plane) {
    for step in 0..=10 {
        let st = PlaneState {
            flaps: step as f32 / 10.0,
            ..Default::default()
        };
        let world = plane.pose(&st, 0.0, 0.0);
        for k in 0..W_CANOES.len() {
            for side in 0..2 {
                let (a, b, id, flap) = drive(k, side);
                let barrel = world[id as usize];
                let rod = world[id as usize + 1];
                let end = world[flap as usize].transform_point3(b);
                assert!(barrel.transform_point3(a).distance(a) < 1e-4);
                assert!(rod.transform_point3(b).distance(end) < 1e-4);
                let axis = (end - a).normalize();
                let overlap = barrel.transform_point3(a.lerp(b, 0.65))
                    - rod.transform_point3(a.lerp(b, 0.32));
                assert!(overlap.cross(axis).length() < 1e-4);
                assert!(
                    overlap.dot(axis) > 0.0,
                    "span {k} step {step}, overlap {}",
                    overlap.dot(axis)
                );
            }
        }
    }
}
