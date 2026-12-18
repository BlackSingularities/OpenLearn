//! Detale widoczne od strony wlotu, w przekroju i od strony dyszy.
use super::*;
use std::f32::consts::TAU;

pub(super) const ACOUSTIC: Mat =
    Mat::new(0x596068, 0.21).finish(crate::geom::Finish::AcousticLiner);
const SEAL: Mat = Mat::new(0x191d22, 0.18);
const SATIN: Mat = Mat::metal(0x89949e, 0.66).finish(crate::geom::Finish::Brushed);

pub(super) fn intake(m: &mut MeshBuilder, f: &Frame, radius: f32, count: usize) {
    let inlet = node_part(EPart::Inlet, en::INLET, F_SKIN);
    let fan = node_part(EPart::Fan, en::FAN, 0);
    let wall = |x| lerp_table(NAC_IN, x) * radius / 166.0;
    // Pierścienie kończące panele akustyczne i ciemna wykładzina nad końcówkami łopat.
    for (x0, x1, mat) in [
        (66.0, 68.0, SATIN),
        (69.0, 69.8, SEAL),
        (126.0, 127.5, SATIN),
        (139.0, 140.0, SEAL),
        (141.0, 174.8, Mat::new(0x34383b, 0.22)),
    ] {
        let profile: Vec<_> = lin(x0, x1, 6)
            .into_iter()
            .map(|x| (x, wall(x) - 0.58))
            .collect();
        m.add(&rev(f, &profile, 72), mat, inlet);
    }
    // Kołpak, pierścień mocujący i segmenty pod stopkami łopat obracają się razem.
    m.add(
        &rev(
            f,
            &[
                (131.0, 30.4),
                (133.0, 31.2),
                (138.0, 32.2),
                (141.0, 36.3),
                (175.0, 37.7),
                (183.0, 38.0),
                (183.0, 12.0),
            ],
            96,
        ),
        DARK,
        fan,
    );
    m.add(
        &rev(f, &[(132.0, 30.9), (133.0, 31.5), (134.0, 31.5)], 96),
        SEAL,
        fan,
    );
    m.add(
        &rev(f, &[(138.0, 32.3), (140.8, 36.4), (142.0, 36.6)], 96),
        SATIN,
        fan,
    );
    let pitch = TAU / count as f32;
    for i in 0..count {
        let a = i as f32 * pitch;
        let platform = Piece::grid(
            &[141.0, 143.0, 173.0, 177.0],
            &lin(-0.478, 0.478, 5),
            |x, u| {
                let t = (x - 141.0) / 36.0;
                f.p(x, 36.9 + 1.6 * t, a + pitch * u + (t - 0.5) * 0.43)
            },
            None,
        );
        m.add(&platform, Mat::metal(0x424a54, 0.5), fan);
        m.add(
            &Piece::cylinder(
                f.p(136.0, 31.98, a),
                Vec3::new(-0.22, a.cos(), a.sin()).normalize(),
                f.r(0.82),
                f.r(0.42),
                6,
            ),
            TITAN,
            fan,
        );
    }
    // Płaski, zwężający się ślad farby zamiast rurki na kołpaku.
    let spiral = Piece::grid(
        &lin(0.0, 1.0, 96),
        &lin(-1.0, 1.0, 6),
        |u, v| {
            let x = 80.0 + 51.5 * u;
            let r = lerp_table(SPINNER, x);
            f.p(x, r + 0.19, 4.6 * u + v * (0.78 + 1.7 * u) / r)
        },
        None,
    );
    m.add(&spiral, BRIGHT, fan);
}

pub(super) fn stage(
    m: &mut MeshBuilder,
    f: &Frame,
    x: f32,
    r: f32,
    w: f32,
    part: EPart,
    node: u32,
) {
    let id = node_part(part, node, 0);
    // Obręcz i stopnie uszczelnienia są przypisane do konkretnej tarczy.
    for side in [-1.0, 1.0] {
        let a = x + side * w * 0.6;
        let b = a + side * w * 0.13;
        m.add(
            &rev(
                f,
                &[(a, r - 1.8), (b, r - 1.5), (b, r - 0.65), (a, r - 0.45)],
                64,
            ),
            SATIN,
            id,
        );
    }
}

pub(super) fn bearings(m: &mut MeshBuilder, f: &Frame, three: bool, colors: bool) {
    let id = |node| node_part(EPart::Shafts, node, 0);
    if three {
        let mat = if colors { spool_mat(1) } else { SATIN };
        m.add(
            &solid_ring(
                f,
                &[(186.0, 11.8), (598.0, 11.8)],
                &[
                    (186.0, 9.6),
                    (260.0, 9.6),
                    (264.0, 11.0),
                    (273.0, 11.0),
                    (277.0, 9.6),
                    (598.0, 9.6),
                ],
                48,
                mat,
                DARK,
            ),
            mat,
            id(en::SHAFT_IP) | F_SKIN | F_SOLID,
        );
    }
    // Bieżnia wewnętrzna podąża za wałem, koszyk ma własny węzeł.
    // Uproszczone rozmieszczenie w przekroju. Jedno łożysko kulkowe na wał.
    // Wały LP i IP Trenta mają też po dwa podparcia wałeczkowe, HP jedno.
    for (x, node, r, ball) in supports(three) {
        let scale = if x == 268. { 0.29 } else { 1.0 };
        let radial = |offset: f32| r + scale * offset;
        let cage = match node {
            en::SHAFT_HP => en::CAGE_HP,
            en::SHAFT_IP => en::CAGE_IP,
            _ => en::CAGE_LP,
        };
        let race = |r0, r1| {
            solid_ring(
                f,
                &[(x - 3.1, r1), (x + 3.1, r1)],
                &[(x - 3.1, r0), (x + 3.1, r0)],
                48,
                SATIN,
                DARK,
            )
        };
        m.add(&race(r, radial(1.1)), SATIN, id(node));
        m.add(
            &race(radial(5.1), radial(6.6)),
            DARK,
            id(en::STATIC) | F_SKIN | F_SOLID,
        );
        for side in [-1.0, 1.0] {
            let a = x + side * 2.35;
            m.add(
                &rev(
                    f,
                    &[
                        (a, radial(1.5)),
                        (a, radial(4.7)),
                        (a + side * 0.5, radial(4.7)),
                        (a + side * 0.5, radial(1.5)),
                    ],
                    48,
                ),
                COPPER,
                id(cage),
            );
        }
        let n = if r > 20.0 { 28 } else { 16 };
        for j in 0..n {
            let a = TAU * j as f32 / n as f32;
            let c = f.p(x, radial(3.1), a);
            let element = if ball {
                Piece::sphere(c, f.r(1.98), 7)
            } else {
                Piece::cylinder(c, Vec3::X, f.r(1.98 * scale), f.r(4.6), 10)
            };
            m.add(&element, TITAN, id(cage));
        }
    }
}

pub(super) fn exhaust(m: &mut MeshBuilder, f: &Frame) {
    let nozzle = node_part(EPart::Nozzle, en::NOZZLE, 0);
    for x in [722.0, 766.0, 838.0, 914.0] {
        let r = lerp_table(PLUG, x);
        m.add(
            &rev(
                f,
                &[
                    (x - 0.65, lerp_table(PLUG, x - 0.65)),
                    (x, r + 0.32),
                    (x + 0.65, lerp_table(PLUG, x + 0.65)),
                ],
                64,
            ),
            HOT,
            nozzle,
        );
    }
    for i in 0..12 {
        let a = TAU * i as f32 / 12.0 + 0.2;
        let pad = Piece::grid(
            &lin(693.0, 719.0, 8),
            &lin(-1.0, 1.0, 6),
            |x, v| {
                let u = (x - 706.0) / 13.0;
                f.p(
                    x,
                    lerp_table(PLUG, x) + 0.3 + 1.6 * (1.0 - u * u) * (1.0 - v * v),
                    a + v * 0.115,
                )
            },
            None,
        );
        m.add(&pad, TRF, nozzle);
        for x in [726.0, 773.0] {
            m.add(
                &Piece::cylinder(
                    f.p(x, lerp_table(PLUG, x) + 0.14, a),
                    Vec3::new(0.0, a.cos(), a.sin()),
                    f.r(0.74),
                    f.r(0.6),
                    6,
                ),
                NOZZLE_LIP,
                nozzle,
            );
        }
    }
}

pub(crate) fn supports(three: bool) -> impl Iterator<Item = (f32, u32, f32, bool)> {
    let supports: &[(f32, u32, bool)] = if three {
        &[
            (165., en::SHAFT_LP, true),
            (268., en::SHAFT_LP, false),
            (705., en::SHAFT_LP, false),
            (191., en::SHAFT_IP, false),
            (293., en::SHAFT_IP, true),
            (580., en::SHAFT_IP, false),
            (302., en::SHAFT_HP, true),
            (548., en::SHAFT_HP, false),
        ][..]
    } else {
        &[
            (165., en::SHAFT_LP, true),
            (705., en::SHAFT_LP, false),
            (280., en::SHAFT_HP, true),
            (548., en::SHAFT_HP, false),
        ][..]
    };
    supports.iter().map(|&(x, node, ball)| {
        let r = match node {
            en::SHAFT_HP => 22.0,
            en::SHAFT_IP => 11.8,
            _ => 9.0,
        };
        (x, node, r, ball)
    })
}
