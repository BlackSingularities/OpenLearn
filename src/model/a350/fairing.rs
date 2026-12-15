//! Owiewki prowadnic. Jeden obrys na całym obwodzie także za krawędzią spływu.
use super::*;

const N: usize = 56;
const STEPS: usize = 8;
const BLEND: f32 = 0.49;
// Airbus A350 AC, 2-3-0, Flap Tracks Retracted / Extended, A350-1000,
// MRW / FWD CG. Czwarta stacja i pozostałe wymiary są przybliżeniem ze zdjęć.
// Prześwit, odległość od osi do przodu i tyłu, połowa szerokości [m].
const PROFILE: [(f32, f32, f32, f32); 4] = [
    (3.76, 2.98, 3.10, 0.266),
    (4.57, 2.58, 3.22, 0.232),
    (5.21, 2.24, 3.08, 0.207),
    (5.59, 2.02, 2.54, 0.187),
];

fn joint(flap: usize, side: usize, step: usize) -> u32 {
    match step {
        0 => node::STATIC,
        STEPS => [node::FLAP_IN, node::FLAP_OUT][flap][side],
        _ => node::FAIRING + ((side * 2 + flap) * (STEPS - 1) + step - 1) as u32,
    }
}

// Stopniowy obrót kilku przekrojów wokół tej samej osi tworzy zakryte
// przejście. Skrajne rzędy są sztywno związane ze skrzydłem i klapą.
pub(super) fn pose(out: &mut [Mat4], side: usize, hinges: [Hinge; 2], angle: f32) {
    for (flap, hinge) in hinges.into_iter().enumerate() {
        for j in 1..STEPS {
            let t = j as f32 / STEPS as f32;
            out[joint(flap, side, j) as usize] = hinge.rot(angle * t * t * (3.0 - 2.0 * t));
        }
    }
}

fn shell(k: usize) -> (Piece, Vec<usize>) {
    let r = W_CANOES[k];
    let st = Surf::Wing.st(r);
    let (clearance, front, aft, width) = PROFILE[k];
    let floor = GROUND + clearance;
    let pivot = wing_lo(r, 0.79, 0.0);
    let depth = pivot.y - floor;
    let tip = floor + 0.43 * depth;
    let te = 0.21 * st.c;
    let tip_height = 0.105 + 0.065 * depth;
    let tip_width = 0.27 * width;
    let bevel = 0.019;
    let mut xs = refine(&[-front, -BLEND], 0.06);
    xs.extend(lin(-BLEND, BLEND, STEPS).into_iter().skip(1));
    xs.extend([-0.025, -0.013, 0.013, 0.025]);
    xs.extend(
        refine(&[BLEND, te - 0.12, te - 0.04, te, aft - bevel], 0.042)
            .into_iter()
            .skip(1),
    );
    xs.extend(
        (1..=5).map(|i| aft - bevel + bevel * (i as f32 * std::f32::consts::FRAC_PI_2 / 5.0).sin()),
    );
    xs.sort_by(f32::total_cmp);

    let mut steps = Vec::new();
    let mut colors = Vec::new();
    let rows: Vec<Vec<Vec3>> = xs
        .into_iter()
        .map(|x| {
            let step = ((x / BLEND + 1.0) * 0.5 * STEPS as f32)
                .round()
                .clamp(0.0, STEPS as f32) as usize;
            let seam = x.abs() < 0.02;
            let paint = if seam {
                Mat::new(0x343b43, 0.24)
            } else if x < 0.0 {
                WING
            } else {
                WING_MOV
            };
            let u = (x / aft).max(0.0);
            let v = (-x / front).max(0.0);
            // Przekrój przy spływie ma szeroki, płaski grzbiet i obłe dolne narożniki.
            // Za klapą boki zbiegają się prawie liniowo do ściętego końca.
            let t = ((x - te) / (aft - te)).clamp(0.0, 1.0);
            let edge_width = width * 0.96;
            let w = if x <= te {
                width
                    * (1.0 - v * v).max(0.0).sqrt().max(0.035)
                    * (1.0 - 0.04 * (x.max(0.0) / te).powi(2))
            } else {
                edge_width + (tip_width - edge_width) * t
            };
            let end = (x - (aft - bevel)).clamp(0.0, bevel);
            let inset = bevel - (bevel * bevel - end * end).max(0.0).sqrt();
            let skin = wing_lo(r, (0.79 + x / st.c).min(1.0), 0.0);
            let bottom = floor + (skin.y - floor + 0.012) * v * v + (tip - floor) * u * u + inset;
            (0..N)
                .map(|i| {
                    let (sin, cos) = (std::f32::consts::TAU * i as f32 / N as f32).sin_cos();
                    let sin = if i % (N / 2) == 0 { 0.0 } else { sin };
                    let cos = if i % (N / 2) == N / 4 { 0.0 } else { cos };
                    let exponent = if cos >= 0.0 { 0.24 } else { 0.64 };
                    let y = cos.signum() * cos.abs().powf(exponent);
                    let z = sin.signum() * sin.abs().powf(exponent);
                    let scale = if seam { 0.986 } else { 1.0 };
                    // Wklęsły szew z łukiem na boku, zwężony kil i lekko spłaszczony grzbiet.
                    let bow = (1.0 - (x / 1.25).powi(2)).max(0.0).powi(2)
                        * depth
                        * (0.15 * y * y - 0.025 * y);
                    steps.push(step);
                    colors.push(paint);
                    let dz = z * (w - inset) * (1.0 + 0.12 * y.min(0.0)) * scale;
                    // Ukośna krawędź klapy przebiega na innej wysokości po obu
                    // stronach osłony. Prowadzimy wzdłuż niej cały rząd wierzchołków.
                    let local = Surf::Wing.pt(r + dz, 1.0, false);
                    let edge = Surf::Wing.pt(r, 1.0, false);
                    let sweep = (x / te).clamp(0.0, 1.0).powi(2) * (1.0 - t);
                    let px = pivot.x + x + bow + (local.x - edge.x) * sweep;
                    let top = if x <= te {
                        let section = Surf::Wing.st(r + dz);
                        let s = ((px - section.x) / section.c).clamp(0.0, 1.0);
                        let clearance = ((te - x) / 0.45).clamp(0.0, 1.0);
                        wing_lo(r + dz, s, 0.023 * clearance - 0.006).y
                    } else {
                        (local.y - 0.006) * (1.0 - t) + (tip + tip_height) * t - inset
                    };
                    let py = bottom + (top - bottom) * (0.5 + 0.5 * y * scale);
                    Vec3::new(px, py, pivot.z + dz + (edge.z - pivot.z) * sweep)
                })
                .collect()
        })
        .collect();
    let mut p = Piece::loft(&rows, true).flipped();
    for (j, mat) in [(0, WING), (STEPS, WING_MOV)] {
        steps.resize(steps.len() + N + 1, j);
        colors.resize(colors.len() + N + 1, mat);
    }
    p.cols = Some(colors);
    (p, steps)
}

pub(super) fn build(m: &mut MeshBuilder) {
    for (k, &r) in W_CANOES.iter().enumerate() {
        let (p, steps) = shell(k);
        let flap = usize::from(k != 0);
        for side in 0..2 {
            let first = m.verts.len();
            if side == 0 {
                m.add(&p, WING, Part::Wing.id());
            } else {
                m.add(&p.mirrored_z(), WING, Part::Wing.id());
            }
            for (vertex, &j) in m.verts[first..].iter_mut().zip(&steps) {
                vertex.part |= node::bits(joint(flap, side, j));
            }
            let mirror = Vec3::new(1.0, 1.0, if side == 0 { 1.0 } else { -1.0 });
            let id = Part::Wing.id() | node::bits(joint(flap, side, STEPS));
            let h = wing_lo(r, 0.79, -0.35) * mirror;
            for s in [0.815, 0.895] {
                m.add(
                    &Piece::tube(h, wing_lo(r, s, -0.026) * mirror, 0.032, 10),
                    STEEL,
                    id,
                );
            }
            m.add(&Piece::cylinder(h, Vec3::Z, 0.06, 0.14, 14), STEEL, id);
        }
    }
}

#[cfg(test)]
pub(super) fn check(plane: &Plane) {
    for k in 0..W_CANOES.len() {
        let (p, steps) = shell(k);
        assert_eq!(p.pos.len(), steps.len());
        let shell_len = p.pos.len() - 2 * (N + 1);
        let tip = &p.pos[shell_len - N..shell_len];
        assert!(tip[0].y - tip[N / 2].y > 0.095);
        assert!(tip[N / 4].z - tip[3 * N / 4].z > 0.055);
        // Przy cienkiej krawędzi spływu grzbiet musi zostać pod górą klapy.
        for pt in &p.pos[..shell_len] {
            let st = Surf::Wing.st(pt.z);
            let s = (pt.x - st.x) / st.c;
            if (0.94..=1.0).contains(&s) {
                assert!(
                    pt.y < Surf::Wing.pt(pt.z, s, true).y,
                    "intersection at {k}: {pt:?}"
                );
            }
        }
        for i in 0..=10 {
            let world = plane.pose(
                &PlaneState {
                    flaps: i as f32 / 10.0,
                    ..Default::default()
                },
                0.0,
                0.0,
            );
            let at = |side: usize, j: usize| {
                let mut pt = p.pos[j];
                if side == 1 {
                    pt.z = -pt.z;
                }
                world[joint(usize::from(k != 0), side, steps[j]) as usize].transform_point3(pt)
            };
            let mut min_y = f32::INFINITY;
            for j in 0..shell_len {
                let left = at(0, j);
                let right = at(1, j);
                assert!(
                    left.is_finite() && (left - right * Vec3::new(1.0, 1.0, -1.0)).length() < 1e-4
                );
                min_y = min_y.min(left.y);
                // Na fazie końcówki współrzędna X po obrocie może maleć.
                // Sprawdzamy tam porządek w lokalnym układzie klapy.
                if j >= shell_len - 5 * N {
                    assert!(p.pos[j].x > p.pos[j - N].x);
                } else if j >= N {
                    assert!(
                        left.x > at(0, j - N).x,
                        "fold at station {k}, step {i}, vertex {j}"
                    );
                }
            }
            if i == 0 {
                assert!((min_y - GROUND - PROFILE[k].0).abs() < 0.015);
            }
            if i == 10 && k < 3 {
                let target = [2.86, 3.37, 4.04][k];
                assert!(
                    (min_y - GROUND - target).abs() < 0.035,
                    "station {k}: {}",
                    min_y - GROUND
                );
            }
        }
    }
}
