//! Podparcia widoczne również po zdjęciu osłon w przekroju.
use super::*;
use std::f32::consts::{PI, TAU};

const CAST: Mat = Mat::metal(0x68737c, 0.42);
const CLAMP: Mat = Mat::metal(0xbdc3c6, 0.74);
const HOSE: Mat = Mat::new(0x242931, 0.26);
const UNION: Mat = Mat::metal(0xa48253, 0.58);

fn radial(a: f32) -> Vec3 {
    Vec3::new(0.0, a.cos(), a.sin())
}

// Obie obręcze zachowują współrzędne kierownic przy rozsuwaniu stopni.
pub(super) fn vanes(
    m: &mut MeshBuilder,
    f: &Frame,
    x: f32,
    radii: (f32, f32),
    chord: f32,
    n: usize,
    twist: f32,
    mat: Mat,
    id: u32,
) {
    let (inner, outer) = radii;
    m.add_all(
        &blade_ring(f, x, inner, outer, chord, n, twist, 0.0),
        mat,
        id,
    );
    for (r, sign) in [(inner, -1.0), (outer, 1.0)] {
        let w = chord * 0.32;
        // Mała zakładka skrywa krawędzie nasad między próbkami obwodu.
        let a = r - sign * 0.24;
        let b = r + sign * if sign > 0.0 { 2.35 } else { 1.05 };
        m.add(
            &rev(
                f,
                &[(x - w, a), (x - w, b), (x + w, b), (x + w, a), (x - w, a)],
                96,
            ),
            if sign > 0.0 { CAST } else { STEEL },
            id,
        );
        if sign > 0.0 {
            m.add(
                &rev(
                    f,
                    &[
                        (x - 0.18, b),
                        (x - 0.13, b + 0.24),
                        (x + 0.13, b + 0.24),
                        (x + 0.18, b),
                    ],
                    96,
                ),
                CLAMP,
                id,
            );
        }
    }
}

// Wspornik kołnierzy oraz gniazda wtryskiwaczy pozostają przy komorze.
pub(super) fn injector(m: &mut MeshBuilder, f: &Frame, a: f32, spread: f32, id: u32) {
    let axis = radial(a);
    let tangent = Vec3::X.cross(axis);
    let at = |x, r| f.p(x - 24.0 * spread, r + 40.0 * spread, a);
    let base = at(451., 69.);
    m.add(
        &Piece::cylinder(base, axis, f.r(5.1), f.r(2.4), 20),
        CAST,
        id,
    );
    for i in 0..4 {
        let t = i as f32 * TAU / 4.0 + 0.785;
        let p = base + axis * f.r(1.45) + (Vec3::X * t.cos() + tangent * t.sin()) * f.r(3.9);
        m.add(&Piece::cylinder(p, axis, f.r(0.66), f.r(0.9), 6), CLAMP, id);
    }
    m.add(
        &Piece::cylinder(at(449., 71.5), axis, f.r(2.55), f.r(3.2), 12),
        UNION,
        id,
    );
    m.add(
        &Piece::cylinder(at(449., 74.2), axis, f.r(1.75), f.r(2.5), 6),
        STEEL,
        id,
    );
    m.add(
        &Piece::cylinder(at(456.6, 48.), Vec3::X, f.r(2.3), f.r(3.6), 16),
        CAST,
        id,
    );
}

// Rura z nakrętkami na obu króćcach. Łuki są domknięte także na ostrych zakrętach.
fn line(m: &mut MeshBuilder, f: &Frame, pts: &[Vec3], r: f32, mat: Mat, id: u32) {
    for pair in pts.windows(2) {
        m.add(&Piece::tube(pair[0], pair[1], f.r(r), 8), mat, id);
    }
    for &p in &pts[1..pts.len() - 1] {
        m.add(&Piece::sphere(p, f.r(r), 4), mat, id);
    }
    for (p, q) in [(pts[0], pts[1]), (pts[pts.len() - 1], pts[pts.len() - 2])] {
        let d = (q - p).normalize();
        m.add(
            &Piece::cylinder(p + d * f.r(1.2), d, f.r(r * 1.6), f.r(2.6), 6),
            UNION,
            id,
        );
    }
}

pub(super) fn equipment(m: &mut MeshBuilder, f: &Frame, rb: f32, fr: f32) {
    let id = |i| i | (en::NACELLE << 16);
    let at = |x, h, a| f.p(x, rb + h, PI + a);
    // Dolna część ramy wentylatora pod skrzynką, filtrami i sterownikiem.
    let radius = |x| lerp_table(NAC_IN, x) * fr;
    let shell = Piece::grid(
        &[189., 230., 260., 300., 320., 342.],
        &lin(-1.43, 1.43, 64),
        |x, a| f.p(x, radius(x) + 0.4, PI + a),
        None,
    );
    m.add(&shell, Mat::metal(0x414951, 0.35), id(40));
    for x in [206., 246., 289., 319.] {
        let ring: Vec<_> = lin(-1.4, 1.4, 64)
            .iter()
            .map(|a| {
                let r = radius(x);
                vec![
                    f.p(x - 1.6, r, PI + a),
                    f.p(x - 1.6, r + 2., PI + a),
                    f.p(x + 1.6, r + 2., PI + a),
                    f.p(x + 1.6, r, PI + a),
                ]
            })
            .collect();
        m.add(&Piece::loft(&ring, true), CAST, id(40));
    }
    for (part, x, a, h) in [
        (40, 246., -0.45, 3.),
        (40, 290., 0.45, 3.),
        (40, 246., 0.4, 3.),
        (40, 290., -0.35, 3.),
        (46, 206., 0.72, 7.),
        (46, 220., 0.72, 7.),
        (47, 316., 0.62, 6.),
        (49, 316., -0.62, 6.),
        (48, 258., -0.78, 8.),
        (48, 279., -0.78, 8.),
        (51, 231., -1.15, 8.),
        (51, 250., -1.15, 8.),
        (56, 322., -0.92, 8.),
    ] {
        let n = radial(PI + a);
        m.add(
            &Piece::tube(f.p(x, radius(x) - 0.25, PI + a), at(x, h, a), f.r(3.6), 8),
            CAST,
            id(part),
        );
        m.add(
            &Piece::cylinder(f.p(x, radius(x) + 1., PI + a), n, f.r(5.3), f.r(1.4), 12),
            STEEL,
            id(part),
        );
    }
    // Połączenia zbiornika, filtra oleju, wymiennika i zespołu paliwowego.
    for (part, r, mat, path) in [
        (
            45,
            1.15,
            STEEL,
            [
                (226., 10., 0.72),
                (238., 15., 0.72),
                (243., 17., 0.59),
                (276., 14., 0.47),
            ],
        ),
        (
            47,
            1.0,
            STEEL,
            [
                (291., 13., 0.47),
                (295., 15., 0.56),
                (298., 15., 0.62),
                (316., 15., 0.62),
            ],
        ),
        (
            49,
            1.05,
            UNION,
            [
                (283., 9., -0.78),
                (294., 14., -0.78),
                (303., 14., -0.62),
                (316., 14., -0.62),
            ],
        ),
        (
            52,
            0.8,
            HOSE,
            [
                (244., 15., -1.15),
                (261., 17., -1.13),
                (299., 13., -1.04),
                (322., 10., -0.92),
            ],
        ),
        (
            52,
            0.95,
            HOSE,
            [
                (235., 15., -1.15),
                (220., 17., -1.07),
                (219., 13., -0.64),
                (239., 15., -0.42),
            ],
        ),
        (
            76,
            1.1,
            STEEL,
            [
                (263., 14., 0.17),
                (270., 16., 0.28),
                (297., 15., 0.4),
                (312., 9., 0.42),
            ],
        ),
    ] {
        line(m, f, &path.map(|(x, h, a)| at(x, h, a)), r, mat, id(part));
    }
    for (part, a) in [(47, 0.62), (49, -0.62)] {
        for h in [7., 16., 18.5] {
            m.add(
                &Piece::cylinder(at(316., h, a), radial(PI + a), f.r(4.95), f.r(0.95), 20),
                CLAMP,
                id(part),
            );
        }
        m.add(
            &Piece::cylinder(at(316., 19.5, a), radial(PI + a), f.r(2.25), f.r(1.4), 6),
            CAST,
            id(part),
        );
    }
}

// Fragment płaszcza pozostawiony przy króćcu w przekroju. Sięga do
// niewyciętej dolnej części korpusu zamiast kończyć się w pustej przestrzeni.
pub(super) fn saddle(m: &mut MeshBuilder, f: &Frame, x: f32, a: f32, w: f32, id: u32) {
    let edge = if a < 0.7 { -0.33 } else { 2.42 };
    let rows: Vec<_> = lin(a + (a - edge).signum() * 0.055, edge, 18)
        .into_iter()
        .map(|t| {
            let p = |dx, dr| f.p(x + dx, lerp_table(CORE_OUT, x + dx) + dr, t);
            vec![p(-w, 1.3), p(-w, 2.7), p(w, 2.7), p(w, 1.3)]
        })
        .collect();
    m.add(&Piece::loft(&rows, true), CAST, id);
    let r = lerp_table(CORE_OUT, x) + 2.8;
    m.add(
        &Piece::cylinder(f.p(x, r, a), radial(a), f.r(w), f.r(1.7), 14),
        STEEL,
        id,
    );
}

pub(super) fn core_mounts(m: &mut MeshBuilder, f: &Frame) {
    let id = |i| i | (en::CASING << 16);
    for a in [PI - 1.25, PI + 1.25] {
        let wire = |x| f.p(x, lerp_table(COWL, x) - 4., a);
        for x in [300., 330., 395., 470., 540., 602., 640.] {
            let at = wire(x);
            let edge = if a < PI { 2.42 } else { a + 0.12 };
            let row: Vec<_> = lin(a, edge, 12)
                .into_iter()
                .map(|t| {
                    let r = lerp_table(COWL, x);
                    vec![
                        f.p(x - 1.2, r - 3., t),
                        f.p(x - 1.2, r - 1., t),
                        f.p(x + 1.2, r - 1., t),
                        f.p(x + 1.2, r - 3., t),
                    ]
                })
                .collect();
            m.add(&Piece::loft(&row, true), CAST, id(69));
            m.add(
                &Piece::cylinder(at, Vec3::X, f.r(1.45), f.r(1.7), 12),
                CLAMP,
                id(69),
            );
        }
    }
    for (x, a) in [(330., 0.9), (395., 2.2)] {
        saddle(m, f, x, a, 3.8, id(60));
        let r = lerp_table(COWL, x) - 4.5;
        m.add(
            &Piece::cylinder(f.p(x, r, a), radial(a), f.r(3.5), f.r(3.2), 16),
            CLAMP,
            id(60),
        );
    }
    for (x, a) in [(318., 1.05), (331., 1.05)] {
        let end = f.p(x, lerp_table(CORE_OUT, 305.) + 10.8, a);
        let start = f.p(x, lerp_table(CORE_OUT, x) + 2., a);
        m.add(&Piece::tube(start, end, f.r(1.6), 10), CAST, id(59));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stator_carriers_travel_with_the_vanes() {
        let f = Frame { k: 0.009 };
        let id = node_part(EPart::Hpc, en::HPC_ST, 0);
        let mut mesh = MeshBuilder::default();
        vanes(&mut mesh, &f, 380., (42., 58.), 6., 60, -0.55, STATOR, id);
        let mut radii = (f32::MAX, 0.0_f32);
        for v in mesh.verts {
            assert_eq!(v.part & (255 | (255 << 16)), id);
            let r = v.pos[1].hypot(v.pos[2]) / f.k;
            radii = (radii.0.min(r), radii.1.max(r));
        }
        assert!(radii.0 < 42. && radii.1 > 60.);
    }

    #[test]
    fn xwb_fuel_branches_reach_every_injector_in_both_views() {
        for spread in [0., 1.] {
            let engine = Engine::build(EngineCfg {
                spread_part: EPart::Comb.id(),
                spread,
                ..Default::default()
            });
            let f = Frame { k: engine.cfg.k() };
            let points = |part| {
                engine
                    .mesh
                    .verts
                    .iter()
                    .filter(move |v| {
                        v.part & 255 == part
                            && (v.part >> 16) & 255 == en::COMB
                            && v.part & F_SKIN == 0
                    })
                    .map(|v| Vec3::from_array(v.pos))
            };
            let feeds: Vec<_> = points(62).collect();
            let seats: Vec<_> = points(EPart::Comb.id()).collect();
            for i in 0..20 {
                let at = f.p(
                    449. - 24. * spread,
                    74.5 + 40. * spread,
                    i as f32 * TAU / 20.,
                );
                assert!(feeds.iter().any(|p| p.distance(at) < f.r(0.8)));
                assert!(seats.iter().any(|p| p.distance(at) < f.r(2.2)));
            }
        }
    }
}
