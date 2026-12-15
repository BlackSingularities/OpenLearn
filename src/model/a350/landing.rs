//! Reflektory w stałych nasadach skrzydeł. Wymiary optyki oszacowane ze zdjęć.
use super::*;
use crate::geom::Finish;
use std::f32::consts::TAU;

pub(super) const CUT: f32 = 0.016;
const N: usize = 96;
const AL: Mat = Mat::metal(0xbdc5cf, 0.65);
const SEAL: Mat = Mat::new(0x151b21, 0.21).finish(Finish::Rubber);
const PANEL: Mat = Mat::new(0xcbd1d9, 0.49).finish(Finish::Paint);
const GLASS: Mat = Mat::glass(0x88afc6).finish(Finish::OpticalGlass);

// u to odległość od środka oprawy, v to podpisany pierwiastek z cięciwy.
// Dzięki temu oba płaty poszycia spotykają się bez załamania na nosku.
fn skin(uv: Vec2, recess: f32) -> Vec3 {
    let r = (FLAP_IN_SPAN.0 + wing::DROOP.0) * 0.5 + uv.x;
    Surf::Wing.pt(r, uv.y * uv.y, uv.y >= 0.0) + Vec3::X * recess
}

pub(super) fn center() -> Vec3 {
    skin(Vec2::new(0.0, -0.009), -0.007)
}

pub(super) fn optics() -> [Vec3; 2] {
    [-0.126, 0.126].map(|u| skin(Vec2::new(u, -0.013), 0.109))
}

fn oval(a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    let x = c.signum() * c.abs().powf(0.82);
    let y = s.signum() * s.abs().powf(0.85);
    Vec2::new(0.3 * x, -0.009 + 0.062 * y * (1.0 + 0.13 * x) - 0.005 * x)
}

fn ring(f: impl Fn(f32) -> Vec3) -> Vec<Vec3> {
    (0..N).map(|i| f(TAU * i as f32 / N as f32)).collect()
}

pub(super) fn build(m: &mut MeshBuilder) {
    let id = Part::Lights.id();
    let surround = |scale: f32, d: f32| ring(|a| skin(oval(a) * scale, d));
    let strip = |m: &mut MeshBuilder, profile: &[(f32, f32)], mat| {
        let rows: Vec<_> = profile.iter().map(|&(s, d)| surround(s, d)).collect();
        m.add_sym(&Piece::loft(&rows, false), mat, id);
    };
    let extent = Vec2::new((wing::DROOP.0 - FLAP_IN_SPAN.0) * 0.5, CUT.sqrt());
    let rows: Vec<_> = lin(0.0, 1.0, 10)
        .into_iter()
        .map(|t| {
            ring(|a| {
                let v = Vec2::from_angle(a);
                let edge = extent * v / v.abs().max_element();
                skin(edge.lerp(oval(a) * 1.17, t), 0.0)
            })
        })
        .collect();
    m.add_sym(&Piece::loft(&rows, false), WING, Part::Wing.id());
    strip(
        m,
        &[(1.17, 0.0), (1.159, 0.002), (1.145, 0.0)],
        Mat::new(0x67717b, 0.4),
    );
    strip(
        m,
        &[(1.145, 0.0), (1.12, -0.002), (1.02, -0.002), (1.0, 0.002)],
        PANEL,
    );
    strip(m, &[(1.0, 0.002), (0.978, 0.004), (0.966, 0.014)], SEAL);
    for i in 0..28 {
        let uv = oval(i as f32 * TAU / 28.0) * 1.085;
        let c = skin(uv, -0.003);
        let du = skin(uv + Vec2::X * 0.001, 0.0) - skin(uv - Vec2::X * 0.001, 0.0);
        let dv = skin(uv + Vec2::Y * 0.001, 0.0) - skin(uv - Vec2::Y * 0.001, 0.0);
        let axis = du.cross(dv).normalize();
        m.add_sym(
            &Piece::cylinder(c, axis, 0.0042, 0.0025, 10),
            Mat::new(0x838991, 0.54),
            id,
        );
    }

    // Ściany wnęki i tylna ścianka, bez zaślepki od strony szkła.
    let mut well = vec![
        surround(0.966, 0.014),
        surround(1.04, 0.08),
        surround(1.06, 0.31),
    ];
    let rear = center() + Vec3::X * 0.35;
    well.push(vec![rear; N]);
    m.add_sym(&Piece::loft(&well, false), Mat::new(0x495868, 0.36), id);
    for c in optics() {
        optic(m, c);
    }
    let dome: Vec<_> = lin(0.0, 1.0, 20)
        .into_iter()
        .map(|t| {
            ring(|a| {
                let uv = Vec2::new(0.0, -0.009).lerp(oval(a) * 0.978, t);
                skin(uv, 0.004 - 0.011 * (1.0 - t * t))
            })
        })
        .collect();
    m.add_sym(&Piece::loft(&dome, false), GLASS, id);
}

fn optic(m: &mut MeshBuilder, c: Vec3) {
    let id = Part::Lights.id();
    let axis = Quat::from_rotation_y(0.16) * Quat::from_rotation_z(0.1);
    let lathe = |p: &[(f32, f32)]| Piece::revolve(p, 64, Vec3::ZERO).transformed(|q| c + axis * q);
    m.add_sym(
        &lathe(&[
            (0.145, 0.07),
            (0.07, 0.11),
            (0.01, 0.125),
            (-0.002, 0.124),
            (-0.002, 0.109),
        ]),
        SEAL,
        id,
    );
    m.add_sym(
        &lathe(&[
            (0.003, 0.118),
            (-0.006, 0.116),
            (-0.008, 0.111),
            (0.0, 0.105),
        ]),
        AL,
        id,
    );
    // Wklęsły odbłyśnik paraboliczny z pierścieniami na obrzeżu.
    let profile: Vec<_> = lin(0.016, 0.106, 18)
        .into_iter()
        .map(|r| (0.091 * (1.0 - (r / 0.106).powi(2)), r))
        .collect();
    m.add_sym(&lathe(&profile), Mat::metal(0xf4f5ee, 0.91), id);
    for r in [0.094, 0.098, 0.102] {
        let x = 0.091 * (1.0 - (r / 0.106_f32).powi(2));
        m.add_sym(
            &lathe(&[(x, r - 0.001), (x - 0.003, r), (x - 0.002, r + 0.001)]),
            AL,
            id,
        );
    }
    m.add_sym(
        &lathe(&[(0.104, 0.02), (0.055, 0.02), (0.048, 0.014), (0.048, 0.0)]),
        AL,
        id,
    );
    m.add_sym(
        &lathe(&[(0.048, 0.012), (0.031, 0.011), (0.026, 0.0)]),
        Mat::new(0xfff1cc, 0.83),
        id,
    );
    m.add_sym(
        &lathe(&[(0.0, 0.105), (-0.009, 0.072), (-0.014, 0.0)]),
        GLASS,
        id,
    );
    m.add_sym(
        &lathe(&[(0.003, 0.104), (-0.005, 0.072), (-0.010, 0.0)]),
        Mat::emit(0xfff9eb),
        id | node::bits(node::LANDING),
    );
}

#[test]
fn lamps_are_recessed_and_switch_independently_of_the_cover() {
    let mut m = MeshBuilder::default();
    build(&mut m);
    for side in [-1.0, 1.0] {
        let mirror = Vec3::new(1.0, 1.0, side);
        for c in optics() {
            let at = c * mirror;
            let nearby = |p: Vec3| (p.z - at.z).abs() < 0.025 && (p.y - at.y).abs() < 0.025;
            let mut lens = false;
            let mut cover = false;
            for v in &m.verts {
                let p = Vec3::from_array(v.pos);
                if !nearby(p) {
                    continue;
                }
                if node::of(v.part) == node::LANDING as usize {
                    assert!(p.x > at.x - 0.03);
                    lens = true;
                } else if v.part & crate::geom::F_GLASS != 0 && p.x < at.x - 0.06 {
                    cover = true;
                }
            }
            assert!(lens && cover);
        }
    }
}
