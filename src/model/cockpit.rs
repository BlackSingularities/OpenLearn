//! Kokpit A350 budowany w kodzie (bez cudzych siatek): podłoga, panel główny z sześcioma ekranami,
//! osłona przeciwsłoneczna z panelem autopilota (FCU) i panelami EFIS, pulpit środkowy z dźwigniami ciągu,
//! klap i hamulców aerodynamicznych, konsole boczne z drążkami, fotele, panel górny i tylna ściana.
//!
//! Układ kokpitu (metry): x – w prawo, y – w górę od podłogi stanowiska, −z – do przodu; oczy kapitana
//! w (−0,53; ok. 1,1; 0). `ck` przelicza go na układ samolotu.

use glam::{Mat4, Vec3};

use super::a350::{node, Part, NOSE_X};
use crate::geom::{Mat, MeshBuilder, Piece};

/// Oczy pilotów (x samolotu) i podłoga stanowiska (y samolotu) – według dokumentacji Airbusa.
pub const EYE_X: f32 = NOSE_X + 3.04;
pub const FLOOR: f32 = -1.08;

/// Punkt kokpitu → układ samolotu.
pub fn ck(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(EYE_X + z, FLOOR + y, -x)
}

/// Ekran (DU): środek, szerokość i wysokość (m) w układzie kokpitu, pochylenie do tyłu (rad).
#[derive(Clone, Copy, Debug)]
pub struct Du {
    pub c: [f32; 3],
    pub w: f32,
    pub h: f32,
    pub tilt: f32,
}

/// Sześć ekranów A350: OIT kapitana, PFD+ND kapitana, ECAM (środek), ND+PFD pierwszego oficera, OIT p. oficera,
/// dolny ekran na czole pulpitu.
pub const DUS: [Du; 6] = [
    Du { c: [-0.86, 0.76, -0.74], w: 0.3, h: 0.2, tilt: 0.25 },
    Du { c: [-0.44, 0.76, -0.77], w: 0.38, h: 0.22, tilt: 0.2 },
    Du { c: [0.0, 0.79, -0.78], w: 0.38, h: 0.22, tilt: 0.2 },
    Du { c: [0.44, 0.76, -0.77], w: 0.38, h: 0.22, tilt: 0.2 },
    Du { c: [0.86, 0.76, -0.74], w: 0.3, h: 0.2, tilt: 0.25 },
    Du { c: [0.0, 0.56, -0.66], w: 0.34, h: 0.2, tilt: 0.75 },
];

/// Narożniki ekranu w układzie samolotu (lewy górny, prawy górny, prawy dolny, lewy dolny).
pub fn du_corners(d: &Du) -> [Vec3; 4] {
    let (s, c) = d.tilt.sin_cos();
    let up = Vec3::new(0.0, c, s);
    let right = Vec3::X;
    let cc = Vec3::from_array(d.c);
    let pts = [cc - right * d.w / 2.0 + up * d.h / 2.0, cc + right * d.w / 2.0 + up * d.h / 2.0, cc + right * d.w / 2.0 - up * d.h / 2.0, cc - right * d.w / 2.0 - up * d.h / 2.0];
    pts.map(|p| ck(p.x, p.y, p.z))
}

/// Przegub drążka (lewy, prawy), dźwigni ciągu, klap i hamulców aerodynamicznych (układ kokpitu).
pub const STICK: [[f32; 3]; 2] = [[-0.89, 0.6, -0.36], [0.89, 0.6, -0.36]];
pub const THR: [[f32; 3]; 2] = [[-0.03, 0.42, -0.3], [0.03, 0.42, -0.3]];
pub const FLAP_LEVER: [f32; 3] = [0.12, 0.44, -0.12];
pub const SPD_LEVER: [f32; 3] = [-0.12, 0.44, -0.12];

/// Zaokrąglona płyta jako prostopadłościan w układzie kokpitu, obrócony o `tilt` wokół osi x.
fn slab(m: &mut MeshBuilder, c: [f32; 3], half: [f32; 3], tilt: f32, mat: Mat, part: u32) {
    let rot = Mat4::from_rotation_x(tilt);
    let cc = Vec3::from_array(c);
    let pieces = Piece::cuboid(Vec3::ZERO, Vec3::from_array(half));
    for pc in pieces {
        let t = pc.transformed(|p| {
            let q = rot.transform_point3(p) + cc;
            ck(q.x, q.y, q.z)
        });
        m.add(&t, mat, part);
    }
}

fn tube(m: &mut MeshBuilder, a: [f32; 3], b: [f32; 3], r: f32, mat: Mat, part: u32) {
    m.add(&Piece::tube(ck(a[0], a[1], a[2]), ck(b[0], b[1], b[2]), r, 12), mat, part);
}

pub fn build(m: &mut MeshBuilder) {
    let p = Part::Cockpit.id();
    let panel = Mat::new(0x3b4048, 0.35);
    let dark = Mat::new(0x23272d, 0.3);
    let black = Mat::new(0x0b0d10, 0.6);
    let grey = Mat::new(0x5d646d, 0.35);
    let carpet = Mat::new(0x2f343a, 0.1);
    let seat = Mat::new(0x30363e, 0.25);
    let leather = Mat::new(0x1f2328, 0.4);
    let knob = Mat::new(0xc8ccd2, 0.5);

    // podłoga stanowiska
    slab(m, [0.0, -0.01, -0.1], [1.15, 0.01, 1.1], 0.0, carpet, p);
    // panel główny (lekko odchylony do tyłu) z ramkami ekranów
    slab(m, [0.0, 0.76, -0.8], [1.08, 0.2, 0.03], 0.2, panel, p);
    for d in DUS.iter().take(5) {
        slab(m, [d.c[0], d.c[1], d.c[2] - 0.012], [d.w / 2.0 + 0.02, d.h / 2.0 + 0.02, 0.012], d.tilt, dark, p);
        slab(m, [d.c[0], d.c[1], d.c[2] - 0.002], [d.w / 2.0, d.h / 2.0, 0.004], d.tilt, black, p);
    }
    // osłona przeciwsłoneczna nad ekranami, FCU pośrodku i panele EFIS przed pilotami
    // (węższa od panelu: nos zwęża się ku przodowi, narożniki nie mogą wyjść przez poszycie pod szybami)
    slab(m, [0.0, 1.0, -0.72], [0.95, 0.035, 0.14], -0.1, dark, p);
    slab(m, [0.0, 1.035, -0.6], [0.32, 0.045, 0.035], 0.35, panel, p);
    for x in [-0.5f32, 0.5] {
        slab(m, [x, 1.03, -0.6], [0.13, 0.04, 0.03], 0.35, panel, p);
    }
    for k in 0..4 {
        let x = -0.24 + k as f32 * 0.16;
        tube(m, [x, 1.03, -0.57], [x, 1.03, -0.55], 0.014, knob, p);
    }
    // pulpit środkowy: czoło z dolnym ekranem, blat z dźwigniami, część tylna z klawiaturami (KCCU)
    slab(m, [0.0, 0.3, -0.62], [0.24, 0.3, 0.08], 0.0, panel, p);
    let d = DUS[5];
    slab(m, [d.c[0], d.c[1], d.c[2] + 0.01], [d.w / 2.0 + 0.02, d.h / 2.0 + 0.02, 0.012], d.tilt, dark, p);
    slab(m, [d.c[0], d.c[1], d.c[2] + 0.022], [d.w / 2.0, d.h / 2.0, 0.004], d.tilt, black, p);
    slab(m, [0.0, 0.2, -0.05], [0.24, 0.2, 0.5], 0.0, panel, p);
    slab(m, [0.0, 0.405, -0.05], [0.24, 0.006, 0.5], 0.0, grey, p);
    for x in [-0.12f32, 0.12] {
        slab(m, [x, 0.42, 0.25], [0.1, 0.012, 0.12], -0.15, dark, p);
        m.add(&Piece::sphere(ck(x, 0.44, 0.3), 0.02, 10), knob, p);
    }
    // przełączniki ENG MASTER
    for x in [-0.05f32, 0.05] {
        slab(m, [x, 0.43, 0.05], [0.02, 0.025, 0.02], 0.0, Mat::new(0xd04a3a, 0.4), p);
    }
    // konsole boczne
    for s in [-1.0f32, 1.0] {
        slab(m, [s * 0.98, 0.28, -0.15], [0.17, 0.28, 0.55], 0.0, panel, p);
        slab(m, [s * 0.98, 0.565, -0.15], [0.17, 0.006, 0.55], 0.0, grey, p);
        // podłokietnik
        slab(m, [s * 0.83, 0.58, 0.0], [0.05, 0.03, 0.18], 0.0, leather, p);
    }
    // fotele pilotów
    for s in [-1.0f32, 1.0] {
        let x = s * 0.53;
        slab(m, [x, 0.25, 0.42], [0.08, 0.25, 0.08], 0.0, dark, p);
        slab(m, [x, 0.47, 0.35], [0.24, 0.05, 0.24], 0.0, seat, p);
        slab(m, [x, 0.95, 0.62], [0.23, 0.42, 0.05], -0.2, seat, p);
        slab(m, [x, 1.44, 0.7], [0.12, 0.08, 0.05], -0.2, seat, p);
        for a in [-1.0f32, 1.0] {
            slab(m, [x + a * 0.24, 0.66, 0.38], [0.025, 0.025, 0.16], 0.0, leather, p);
        }
    }
    // panel górny (pochylony nad głowami) z blokami przełączników
    // (cały pod sufitem: nos szybko się zwęża, przedni brzeg nie może wyjść przez poszycie)
    slab(m, [0.0, 1.79, 0.28], [0.5, 0.025, 0.39], 0.3, panel, p);
    for i in 0..5 {
        for j in 0..6 {
            let x = -0.4 + i as f32 * 0.2;
            let z = -0.02 + j as f32 * 0.12;
            let y = 1.77 - (z - 0.28) * 0.309;
            slab(m, [x, y, z], [0.06, 0.008, 0.035], 0.3, dark, p);
        }
    }
    // tylna ściana z drzwiami
    slab(m, [0.0, 1.0, 1.05], [1.2, 1.0, 0.02], 0.0, Mat::new(0x9aa0a8, 0.2), p);
    slab(m, [0.0, 0.95, 1.03], [0.4, 0.95, 0.01], 0.0, Mat::new(0x6d747d, 0.3), p);

    // ruchome: drążki boczne
    for (i, s) in STICK.iter().enumerate() {
        let part = p | ((node::CK_STICK[i]) << 16);
        tube(m, *s, [s[0], s[1] + 0.11, s[2] + 0.02], 0.012, dark, part);
        m.add(&Piece::cylinder(ck(s[0], s[1] + 0.17, s[2] + 0.03), Vec3::Y, 0.026, 0.12, 14), leather, part);
        m.add(&Piece::sphere(ck(s[0], s[1], s[2]), 0.04, 10), black, p);
    }
    // dźwignie ciągu
    for (i, t) in THR.iter().enumerate() {
        let part = p | ((node::CK_THR[i]) << 16);
        tube(m, *t, [t[0], t[1] + 0.14, t[2] - 0.03], 0.01, grey, part);
        slab(m, [t[0], t[1] + 0.15, t[2] - 0.035], [0.018, 0.022, 0.03], 0.0, Mat::new(0x1a1d21, 0.5), part);
    }
    // dźwignia klap i hamulców aerodynamicznych
    let fp = p | (node::CK_FLAP << 16);
    tube(m, FLAP_LEVER, [FLAP_LEVER[0], FLAP_LEVER[1] + 0.09, FLAP_LEVER[2]], 0.008, grey, fp);
    slab(m, [FLAP_LEVER[0], FLAP_LEVER[1] + 0.1, FLAP_LEVER[2]], [0.02, 0.012, 0.03], 0.0, knob, fp);
    let sp = p | (node::CK_SPD << 16);
    tube(m, SPD_LEVER, [SPD_LEVER[0], SPD_LEVER[1] + 0.08, SPD_LEVER[2]], 0.008, grey, sp);
    slab(m, [SPD_LEVER[0], SPD_LEVER[1] + 0.09, SPD_LEVER[2]], [0.015, 0.012, 0.025], 0.0, black, sp);
}

/// Stan ruchomych części kokpitu.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CkPose {
    /// Drążek: wychylenie w bok (w prawo +) i w przód/tył (do siebie +), −1–1.
    pub stick: (f32, f32),
    /// Dźwignie ciągu 0 (IDLE) – 1 (TOGA), klapy 0–1, hamulce aerodynamiczne 0–1.
    pub thr: f32,
    pub flap: f32,
    pub spd: f32,
}

/// Macierze ruchomych części kokpitu.
pub fn pose(out: &mut [Mat4], c: &CkPose) {
    let rot_at = |piv: [f32; 3], m: Mat4| {
        let p = ck(piv[0], piv[1], piv[2]);
        Mat4::from_translation(p) * m * Mat4::from_translation(-p)
    };
    for (i, s) in STICK.iter().enumerate() {
        // w układzie samolotu: w bok – obrót wokół osi x samolotu, do siebie – wokół osi z
        let m = Mat4::from_rotation_x(c.stick.0 * 0.32) * Mat4::from_rotation_z(-c.stick.1 * 0.3);
        out[node::CK_STICK[i] as usize] = rot_at(*s, m);
    }
    for (i, t) in THR.iter().enumerate() {
        out[node::CK_THR[i] as usize] = rot_at(*t, Mat4::from_rotation_z(0.9 * (c.thr - 0.35)));
    }
    out[node::CK_FLAP as usize] = rot_at(FLAP_LEVER, Mat4::from_rotation_z(0.6 * (c.flap - 0.5)));
    out[node::CK_SPD as usize] = rot_at(SPD_LEVER, Mat4::from_rotation_z(-0.6 * c.spd));
}
