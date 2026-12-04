//! Usterzenie A350 jak w dawnej wersji: płetwa grzbietowa przed statecznikiem pionowym, ciemne szczeliny przed
//! sterami, linie łączeń paneli wzdłuż dźwigarów, wyładowniki statyczne na sterach (obracają się razem z nimi),
//! siłowniki sterów oraz oś obrotu i śruba trymera przestawianego statecznika poziomego (pokazywane
//! w prześwietleniu, gdy usterzenie jest „otwarte”).

use super::{fus_sec, se, Surf, HTP_TIP, TAIL_X, VTP_TIP};
use crate::geom::{refine, Mat, MeshBuilder, Piece};
use glam::Vec3;

/// Rozpiętość sterów wysokości (stacje statecznika poziomego) i steru kierunku (wysokość na stateczniku pionowym).
pub const ELEV: (f32, f32) = (2.1, 9.0);
pub const RUDDER: (f32, f32) = (2.9, 10.55);
/// Koniec części stałej (tylny dźwigar) – tu zaczynają się stery.
pub const HTP_END: f32 = 0.72;
pub const VTP_END: f32 = 0.7;

const COVE: Mat = Mat::new(0x2a2f36, 0.3);
const SEAM: Mat = Mat::new(0xb9c0c8, 0.3);
const DIS: Mat = Mat::metal(0x3d434b, 0.45);
const ACT: Mat = Mat::new(0xc084fc, 0.4);
const PIVOT: Mat = Mat::metal(0xfacc15, 0.5);
const JACK: Mat = Mat::metal(0xfb923c, 0.5);

/// Oś obrotu statecznika poziomego: okucia na tylnym dźwigarze, w płaszczyźnie symetrii.
pub fn ths_pivot() -> Vec3 {
    Surf::Htp.mid(1.0, 0.62) * Vec3::new(1.0, 1.0, 0.0)
}

/// Nakrętka śruby trymera na przednim dźwigarze statecznika poziomego.
pub fn ths_jack() -> Vec3 {
    Surf::Htp.mid(1.0, 0.14) * Vec3::new(1.0, 1.0, 0.0)
}

/// Części budowane przez ten moduł, z numerami części i węzłów nadanymi przez model samolotu.
pub struct Parts {
    /// Stała część pionowa (płetwa grzbietowa, szczelina i łączenia statecznika pionowego).
    pub fin: u32,
    /// Statecznik poziomy (obraca się przy trymowaniu).
    pub htp: u32,
    pub elev: [u32; 2],
    pub rudder: u32,
    pub rudder_act: u32,
    pub elev_act: u32,
    pub mech: u32,
}

pub fn build(m: &mut MeshBuilder, k: &Parts) {
    dorsal(m, k.fin);
    // szczeliny przed sterami (widać je przy wychyleniu)
    let cove = |sf: Surf, (r0, r1): (f32, f32), s: f32| {
        Piece::grid(&[0.0, 1.0], &refine(&[r0, r1], 0.5), |u, r| {
            let (a, b) = (sf.pt(r, s, true), sf.pt(r, s, false));
            let c = (a + b) / 2.0;
            let q = if u > 0.5 { a } else { b };
            c + (q - c) * 0.96
        }, None)
    };
    let hc = cove(Surf::Htp, ELEV, HTP_END + 0.001);
    m.add(&hc, COVE, k.htp);
    m.add(&hc.mirrored_z(), COVE, k.htp);
    m.add(&cove(Surf::Vtp, RUDDER, VTP_END + 0.001), COVE, k.fin);
    // linie łączeń paneli wzdłuż przedniego i tylnego dźwigara
    for s in [0.13f32, 0.62] {
        for upper in [true, false] {
            let g = seam(Surf::Htp, (1.0, HTP_TIP - 0.05), s, upper);
            m.add(&g, SEAM, k.htp);
            m.add(&g.mirrored_z(), SEAM, k.htp);
        }
    }
    for s in [0.13f32, 0.6] {
        for upper in [true, false] {
            m.add(&seam(Surf::Vtp, (1.6, VTP_TIP - 0.05), s, upper), SEAM, k.fin);
        }
    }
    // wyładowniki statyczne na krawędziach spływu sterów
    let dis = |sf: Surf, r: f32| {
        let p = sf.mid(r, 0.985);
        Piece::tube(p, p + Vec3::new(0.42, -0.02, 0.0), 0.012, 6)
    };
    for r in [4.0f32, 6.5, 8.6] {
        let g = dis(Surf::Htp, r);
        m.add(&g, DIS, k.elev[0]);
        m.add(&g.mirrored_z(), DIS, k.elev[1]);
    }
    for r in [4.6f32, 7.3, 10.0] {
        m.add(&dis(Surf::Vtp, r), DIS, k.rudder);
    }
    // siłowniki: cylinder przy tylnym dźwigarze i tłoczysko do okucia na sterze
    let act = |m: &mut MeshBuilder, sf: Surf, r: f32, part: u32, mirror: bool| {
        let (a, b, c) = (sf.mid(r, 0.56), sf.mid(r, 0.66), sf.mid(r, 0.71));
        for g in [Piece::tube(a, b, 0.14, 12), Piece::tube(b, c, 0.06, 8)] {
            m.add(&g, ACT, part);
            if mirror {
                m.add(&g.mirrored_z(), ACT, part);
            }
        }
    };
    for r in [3.8f32, 6.4, 9.0] {
        act(m, Surf::Vtp, r, k.rudder_act, false);
    }
    for r in [3.0f32, 6.8] {
        act(m, Surf::Htp, r, k.elev_act, true);
    }
    // oś obrotu statecznika (okucia na tylnym dźwigarze) i śruba trymera z przekładnią na przednim
    let pv = ths_pivot();
    m.add(&Piece::tube(pv - Vec3::Z * 1.3, pv + Vec3::Z * 1.3, 0.14, 14), PIVOT, k.mech);
    for s in [-1.0f32, 1.0] {
        let c = pv + Vec3::Z * 0.9 * s;
        m.add(&Piece::tube(c - Vec3::Y * 0.6, c, 0.11, 12), PIVOT, k.mech);
    }
    let j = ths_jack();
    m.add(&Piece::tube(j - Vec3::Y * 1.4, j + Vec3::Y * 0.45, 0.12, 14), JACK, k.mech);
    m.add_all(&Piece::cuboid(j - Vec3::Y * 1.55, Vec3::new(0.275, 0.175, 0.35)), JACK, k.mech);
    m.add_all(&Piece::cuboid(j - Vec3::Y * 0.05, Vec3::new(0.14, 0.1, 0.14)), JACK, k.mech);
}

/// Pasek łączenia na powierzchni statecznika: szerokość 3 cm, odsunięty 6 mm nad poszycie.
fn seam(sf: Surf, (r0, r1): (f32, f32), s: f32, upper: bool) -> Piece {
    let side = if upper { 1.0 } else { -1.0 };
    Piece::grid(&refine(&[r0, r1], 0.4), &[-1.0, 1.0], |r, v| {
        let st = sf.st(r);
        let ds = 0.015 / st.c;
        sf.pt(r, s + v * ds * side, upper) + st.n * (0.006 * side)
    }, None)
}

/// Płetwa grzbietowa: zaczyna się płasko na grzbiecie kadłuba, łagodnie (wklęsło) rośnie i wchodzi
/// w krawędź natarcia statecznika pionowego – jej koniec leży już wewnątrz statecznika.
fn dorsal(m: &mut MeshBuilder, part: u32) {
    // koniec płetwy leży już w stateczniku (krawędź natarcia na wysokości jej grzbietu jest bliżej)
    let x1 = TAIL_X - 8.9;
    let x0 = x1 - 5.0;
    let ths: Vec<f32> = (0..=24).map(|i| i as f32 / 24.0 * std::f32::consts::TAU).collect();
    let rows: Vec<Vec<Vec3>> = refine(&[x0, x1], 0.25)
        .iter()
        .map(|&x| {
            let u = (x - x0) / (x1 - x0);
            let (yc, h, _) = fus_sec(x);
            let top = yc + h;
            let hgt = 1.35 * u.powf(2.2);
            let (cy, hh) = (top + hgt / 2.0 - 0.15, hgt / 2.0 + 0.15);
            let w = 0.06 + 0.3 * (std::f32::consts::FRAC_PI_2 * (u * 1.25).min(1.0)).sin().powf(0.9);
            ths.iter().map(|&t| Vec3::new(x, cy + hh * se(t.cos(), 2.2), w * se(t.sin(), 2.2))).collect()
        })
        .collect();
    m.add(&Piece::loft(&rows, true), super::PAINT, part);
}
