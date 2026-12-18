//! Kokpit A320: podłoga i wykładzina ścian z otworami okien, panel główny z sześcioma ekranami, osłona
//! przeciwodblaskowa z FCU, pedestał (MCDU, dźwignie ciągu, klap i hamulców aerodynamicznych, panel silników,
//! radia), panel górny, konsole boczne z sidestickami i tillerami, fotele pilotów i pedały.
//!
//! Wymiary: panel środkowy 0,53 × 0,40 m, pedestał 0,52 m szerokości, panel górny 0,57 × 0,71 m, panele EFIS
//! 0,16 m, panel ENG MASTER 0,11 × 0,21 m – pomiar własnych modeli kokpitu autora; położenie w kadłubie
//! dopasowane do okien kokpitu i obrysu nosa. Lewa strona (+z) – kapitan, prawa – pierwszy oficer.
//! Układ pomiarów (jak tabele w `a320.rs`).

use glam::{Mat4, Quat, Vec3};

use super::a320::{hinge, node, pt, Part, PlaneState};
use super::a320_cabin::{inner, FLOOR};
use super::a320_skin::{at_angle, in_cockpit_window};
use crate::geom::{lin, refine, Mat, MeshBuilder, Piece};

/// Węzły: sidesticki L/P, dźwignie ciągu L/P, hamulce aerodynamiczne, klapy, podwozie, pedały (lewe, prawe).
pub const N_STICK: u32 = 100;
pub const N_THR: u32 = 102;
pub const N_SPDBRK: u32 = 104;
pub const N_FLAPS: u32 = 105;
pub const N_GEAR: u32 = 106;
pub const N_PEDAL: u32 = 107;

/// Panel główny (MIP): dolna i górna krawędź (x, y), półszerokość.
const MIP_LO: (f32, f32) = (2.10, 3.90);
const MIP_HI: (f32, f32) = (2.025, 4.36);
/// Ekrany: szkło (bok kwadratu) i ramka.
const DU_GLASS: f32 = 0.162;
const DU_BEZEL: f32 = 0.20;
/// Ekrany: (z środka, wysokość środka y) – PFD kapitana, ND kapitana, E/WD, SD, ND i PFD pierwszego oficera.
pub const DUS: [(f32, f32); 6] = [(0.80, 4.16), (0.505, 4.16), (0.0, 4.25), (0.0, 4.035), (-0.505, 4.16), (-0.80, 4.16)];
/// Pedestał: x od – do, półszerokość, wysokość blatu z przodu i z tyłu.
const PED: (f32, f32, f32) = (2.10, 2.98, 0.26);
const PED_TOP: (f32, f32) = (4.20, 4.04);
/// Panel górny: przednia i tylna krawędź (x, y), półszerokość.
const OVH: ((f32, f32), (f32, f32), f32) = ((2.25, 4.98), (2.93, 5.28), 0.285);
/// Fotele: środek siedziska (x, |z|), sidestick (x, |z|).
const SEAT: (f32, f32) = (3.05, 0.57);
const STICK: (f32, f32) = (2.66, 1.20);
const CONSOLE_Y: f32 = 4.10;
/// Dźwignie ciągu: oś obrotu w pedestale.
const THR_PIVOT: (f32, f32) = (2.50, 4.02);

const LINING: Mat = Mat::new(0x8c939b, 0.3);
const PANEL: Mat = Mat::new(0x7b858f, 0.35);
const DARK: Mat = Mat::new(0x23272c, 0.35);
const BLACK: Mat = Mat::new(0x101215, 0.5);
const FLOOR_MAT: Mat = Mat::new(0x3a3f46, 0.1);
const SEAT_MAT: Mat = Mat::new(0x30353d, 0.2);
const SHEEP: Mat = Mat::new(0x8d8576, 0.1);
const KNOB: Mat = Mat::new(0x1b1d21, 0.45);
const STEEL: Mat = Mat::metal(0xa5abb2, 0.55);
const WHITE: Mat = Mat::emit(0xe8edf2);
const AMBER: Mat = Mat::emit(0xffa31a);
const GREEN: Mat = Mat::emit(0x40e070);
const BLUE: Mat = Mat::emit(0x40a8ff);
const LCD: Mat = Mat::emit(0x3a2a10);

fn p(x: f32, y: f32, z: f32) -> Vec3 {
    pt(x, y, z)
}

fn cube(c: Vec3, h: Vec3) -> Vec<Piece> {
    Piece::cuboid(c, h)
}

/// Punkt na płaszczyźnie panelu głównego: `z` w poprzek, `y` wysokość, `d` – odsunięcie ku pilotom.
fn mip(z: f32, y: f32, d: f32) -> Vec3 {
    let k = (y - MIP_LO.1) / (MIP_HI.1 - MIP_LO.1);
    let x = MIP_LO.0 + (MIP_HI.0 - MIP_LO.0) * k;
    p(x, y, z) + mip_normal() * d
}

fn mip_normal() -> Vec3 {
    // prostopadła do panelu, ku pilotom (+x) i lekko w górę
    let t = p(MIP_HI.0, MIP_HI.1, 0.0) - p(MIP_LO.0, MIP_LO.1, 0.0);
    Vec3::new(t.y, -t.x, 0.0).normalize()
}

/// Narożniki szkła ekranu `i` (lewy górny, prawy górny, prawy dolny, lewy dolny – patrząc od pilotów).
pub fn du_corners(i: usize) -> [Vec3; 4] {
    let (z, y) = DUS[i];
    let h = DU_GLASS * 0.5;
    let up = (mip(0.0, MIP_HI.1, 0.0) - mip(0.0, MIP_LO.1, 0.0)).normalize();
    let c = mip(z, y, 0.026);
    // patrząc od pilotów (z tyłu ku przodowi) lewa strona to +z
    let l = Vec3::Z * h;
    [c + l + up * h, c - l + up * h, c - l - up * h, c + l - up * h]
}

/// Płyta na panelu głównym (prostokąt z, y, szerokość, wysokość) wysunięta o `d`.
fn mip_plate(z: f32, y: f32, w: f32, h: f32, d: f32) -> Piece {
    Piece::grid(&[z - w * 0.5, z + w * 0.5], &[y - h * 0.5, y + h * 0.5], |zz, yy| mip(zz, yy, d), None)
}

/// Przyciski panelu: siatka małych klawiszy z podświetleniem w kilku miejscach.
fn buttons(mesh: &mut MeshBuilder, part: u32, at: impl Fn(f32, f32) -> Vec3, n: Vec3, cols: &[f32], rows: &[f32], s: f32, lit: impl Fn(usize, usize) -> Option<Mat>) {
    for (i, &u) in cols.iter().enumerate() {
        for (j, &v) in rows.iter().enumerate() {
            let c = at(u, v);
            let q = Quat::from_rotation_arc(Vec3::Y, n);
            for f in cube(Vec3::ZERO, Vec3::new(s, 0.008, s)) {
                mesh.add(&f.transformed(|w| c + q * w + n * 0.008), KNOB, part);
            }
            if let Some(m) = lit(i, j) {
                let g = Piece::grid(&[-s * 0.7, s * 0.7], &[-s * 0.25, s * 0.25], |a, b| c + q * Vec3::new(a, 0.0, b) + n * 0.0165, None);
                mesh.add(&g, m, part);
            }
        }
    }
}

pub fn add(mesh: &mut MeshBuilder) {
    let part = Part::Cockpit.id();
    let x0 = 1.30;
    let x1 = super::a320_cabin::X0;

    // --- podłoga i wykładzina ścian (z otworami okien: górna część w kątach od pionu, dolna w wysokości)
    mesh.add(&Piece::grid(&refine(&[x0 + 0.2, x1], 0.1), &lin(-1.0, 1.0, 10), |x, u| p(x, FLOOR, u * inner(x, FLOOR)), None), FLOOR_MAT, part);
    let xs = refine(&[x0, 1.40, 3.26, x1], 0.007);
    let degs = lin(0.0, 80.0, 160);
    let upper = |x: f32, d: f32| {
        let (q, n) = at_angle(x, d);
        q - n * 0.06
    };
    let hole = |x: f32, d: f32| in_cockpit_window(x, d, 1.02);
    let wall = Piece::grid(&xs, &degs, upper, Some(&hole));
    mesh.add(&wall, LINING, part);
    mesh.add(&wall.mirrored_z(), LINING, part);
    // dolna część ściany: od podłogi do 80° od pionu
    let low = Piece::grid(&refine(&[x0 + 0.2, x1], 0.05), &lin(0.0, 1.0, 8), |x, v| {
        let top = upper(x, 80.0);
        let bot = p(x, FLOOR, inner(x, FLOOR));
        bot + (top - bot) * v
    }, None);
    mesh.add(&low, LINING, part);
    mesh.add(&low.mirrored_z(), LINING, part);
    // ramki okien od środka (ciemny pierścień wokół otworu)
    for w in super::a320_skin::COCKPIT {
        let c = w.iter().fold((0.0, 0.0), |s, q| (s.0 + q.0 / 4.0, s.1 + q.1 / 4.0));
        // pierścień obrysu okna przeskalowanego o `k`, odsuniętego od poszycia do środka o `inset`
        let ring = |k: f32, inset: f32| -> Vec<Vec3> {
            let mut v = Vec::new();
            for i in 0..4 {
                let (a, b) = (w[i], w[(i + 1) % 4]);
                for t in lin(0.0, 1.0, 12).into_iter().take(12) {
                    let (x, d) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                    let (q, n) = at_angle(c.0 + (x - c.0) * k, c.1 + (d - c.1) * k);
                    v.push(q - n * inset);
                }
            }
            v
        };
        // ramka na wykładzinie i wnęka okna do poszycia (zakrywa krawędź otworu w poszyciu)
        let fr = Piece::loft(&[ring(0.90, 0.06), ring(1.10, 0.06)], false);
        let reveal = Piece::loft(&[ring(0.90, 0.06), ring(0.93, 0.002)], false);
        for q in [fr, reveal] {
            mesh.add(&q, DARK, part);
            mesh.add(&q.mirrored_z(), DARK, part);
        }
    }

    // --- panel główny: płyta od ściany do ściany, ekrany w ramkach, ISIS, zegar, dźwignia podwozia
    let zmax = |y: f32| inner(MIP_LO.0, y) - 0.01;
    let mipz = lin(-1.0, 1.0, 24);
    let mipy = lin(MIP_LO.1, MIP_HI.1, 6);
    mesh.add(&Piece::grid(&mipz, &mipy, |u, y| mip(u * zmax(y), y, 0.0), None), PANEL, part);
    // dolna osłona pod panelem (kolana): od dolnej krawędzi do podłogi
    mesh.add(&Piece::grid(&mipz, &[0.0, 1.0], |u, v| {
        let a = mip(u * zmax(MIP_LO.1), MIP_LO.1, 0.0);
        let b = p(MIP_LO.0 - 0.15, FLOOR, u * inner(MIP_LO.0, FLOOR));
        a + (b - a) * v
    }, None), DARK, part);
    for (i, &(z, y)) in DUS.iter().enumerate() {
        mesh.add(&mip_plate(z, y, DU_BEZEL, DU_BEZEL, 0.012), DARK, part);
        // szkło pod obrazem (gdy ekrany zgaszone – czarne)
        let c = du_corners(i);
        mesh.add(&Piece::polygon(&c.map(|q| q - mip_normal() * 0.002), &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]), BLACK, part);
    }
    // ISIS (zapasowe przyrządy) i zegar po lewej, dźwignia podwozia i autobrake po prawej
    mesh.add(&mip_plate(0.19, 4.27, 0.09, 0.09, 0.02), DARK, part);
    mesh.add(&mip_plate(0.19, 4.27, 0.07, 0.07, 0.024), Mat::emit(0x2a5c8c), part);
    mesh.add(&mip_plate(0.19, 4.06, 0.08, 0.08, 0.02), DARK, part);
    mesh.add(&mip_plate(-0.20, 4.12, 0.08, 0.26, 0.016), DARK, part);
    for (k, m) in [GREEN, BLUE, BLUE].into_iter().enumerate() {
        mesh.add(&mip_plate(-0.20, 4.30 - k as f32 * 0.03, 0.05, 0.018, 0.02), m, part);
    }
    let gear_base = mip(-0.20, 4.12, 0.02);
    let n = mip_normal();
    mesh.add(&Piece::tube(gear_base, gear_base + n * 0.07, 0.008, 8), STEEL, part | node::bits(N_GEAR));
    mesh.add(&Piece::cylinder(gear_base + n * 0.08, n, 0.022, 0.02, 14), Mat::new(0xe8e8e8, 0.5), part | node::bits(N_GEAR));

    // --- osłona przeciwodblaskowa z FCU i panelami EFIS
    let gz = lin(-0.80, 0.80, 16);
    let gs = |z: f32, a: (f32, f32)| p(a.0, a.1, z);
    let prof = [(MIP_HI.0, MIP_HI.1), (2.145, 4.36), (2.145, 4.36), (2.145, 4.45), (2.145, 4.45), (1.95, 4.43), (1.95, 4.43), (1.95, 4.36)];
    let rows: Vec<Vec<Vec3>> = gz.iter().map(|&z| prof.iter().map(|&a| gs(z, a)).collect()).collect();
    mesh.add(&Piece::loft(&rows, true), DARK, part);
    let face = |z: f32, y: f32| p(2.148, y, z);
    let fx = Vec3::X;
    // FCU (środek), EFIS (po bokach), MASTER WARN/CAUT
    mesh.add(&Piece::grid(&[-0.25, 0.25], &[4.365, 4.445], |z, y| face(z, y) + fx * 0.004, None), PANEL, part);
    for (z, w) in [(0.40f32, 0.156f32), (-0.40, 0.156)] {
        mesh.add(&Piece::grid(&[z - w * 0.5, z + w * 0.5], &[4.365, 4.445], |zz, y| face(zz, y) + fx * 0.004, None), PANEL, part);
        for kz in [-0.035f32, 0.035] {
            mesh.add(&Piece::cylinder(face(z + kz, 4.395) + fx * 0.015, Vec3::X, 0.013, 0.02, 12), KNOB, part);
        }
    }
    for z in [-0.18f32, -0.06, 0.06, 0.18] {
        mesh.add(&Piece::cylinder(face(z, 4.39) + fx * 0.016, Vec3::X, 0.016, 0.024, 14), KNOB, part);
        mesh.add(&Piece::grid(&[z - 0.035, z + 0.035], &[4.415, 4.437], |zz, y| face(zz, y) + fx * 0.006, None), LCD, part);
    }
    for z in [0.62f32, -0.62] {
        mesh.add(&Piece::grid(&[z - 0.03, z + 0.03], &[4.40, 4.43], |zz, y| face(zz, y) + fx * 0.006, None), Mat::new(0x8a2018, 0.5), part);
        mesh.add(&Piece::grid(&[z - 0.03, z + 0.03], &[4.37, 4.395], |zz, y| face(zz, y) + fx * 0.006, None), Mat::new(0x8a6418, 0.5), part);
    }

    // --- pedestał: bryła z pochyłym blatem, MCDU, ECAM control, dźwignie, panel ENG, radia
    let (px0, px1, pw) = PED;
    let ptop = |x: f32| PED_TOP.0 + (PED_TOP.1 - PED_TOP.0) * ((x - px0) / (px1 - px0));
    let pring = |x: f32| vec![p(x, FLOOR, pw), p(x, FLOOR, pw), p(x, ptop(x), pw), p(x, ptop(x), pw), p(x, ptop(x), -pw), p(x, ptop(x), -pw), p(x, FLOOR, -pw), p(x, FLOOR, -pw)];
    mesh.add(&Piece::loft(&[pring(px0), pring(px0), pring(px1), pring(px1)], true), PANEL, part);
    let top = |x: f32, z: f32, d: f32| p(x, ptop(x) + d, z);
    let tn = (p(px1, PED_TOP.1, 0.0) - p(px0, PED_TOP.0, 0.0)).cross(Vec3::Z).normalize() * -1.0;
    let tn = if tn.y < 0.0 { -tn } else { tn };
    // dwa MCDU: ekran i klawiatura
    for z in [0.13f32, -0.13] {
        mesh.add(&Piece::grid(&[2.14, 2.40], &[z - 0.12, z + 0.12], |x, zz| top(x, zz, 0.004), None), DARK, part);
        mesh.add(&Piece::grid(&[2.15, 2.25], &[z - 0.085, z + 0.085], |x, zz| top(x, zz, 0.008), None), Mat::emit(0x0c1a12), part);
        buttons(mesh, part, |x, zz| top(x, z + zz, 0.006), tn, &lin(2.27, 2.38, 4), &lin(-0.09, 0.09, 5), 0.009, |_, _| None);
    }
    // ECAM control panel i dźwignie: ciąg (2), hamulce aerodynamiczne (lewa), klapy (prawa)
    buttons(mesh, part, |x, z| top(x, z, 0.004), tn, &lin(2.42, 2.44, 1), &lin(-0.2, 0.2, 10), 0.008, |_, j| (j == 3).then_some(WHITE));
    let tpiv = p(THR_PIVOT.0, THR_PIVOT.1, 0.0);
    for (k, z) in [(0u32, 0.055f32), (1, -0.055)] {
        let a = tpiv + Vec3::Z * z;
        mesh.add(&Piece::tube(a, a + Vec3::Y * 0.17, 0.011, 10), STEEL, part | node::bits(N_THR + k));
        for f in cube(a + Vec3::Y * 0.18, Vec3::new(0.025, 0.018, 0.035)) {
            mesh.add(&f, DARK, part | node::bits(N_THR + k));
        }
    }
    // szczelina kwadrantu ciągu z oznaczeniami zatrzasków (CL, FLX/MCT, TOGA)
    mesh.add(&Piece::grid(&[2.42, 2.60], &[-0.10, 0.10], |x, z| top(x, z, 0.003), None), BLACK, part);
    for x in [2.46f32, 2.505, 2.535] {
        mesh.add(&Piece::grid(&[x - 0.002, x + 0.002], &[-0.12, 0.12], |xx, z| top(xx, z, 0.005), None), WHITE, part);
    }
    // kółka trymera na bokach kwadrantu
    for z in [pw + 0.012, -pw - 0.012] {
        mesh.add(&Piece::cylinder(p(2.55, ptop(2.55) - 0.09, z), Vec3::Z, 0.085, 0.022, 28), Mat::new(0x22252a, 0.3), part);
        mesh.add(&Piece::cylinder(p(2.55, ptop(2.55) - 0.09, z), Vec3::Z, 0.03, 0.03, 16), Mat::new(0xdcdcdc, 0.4), part);
    }
    for (n, z, hand) in [(N_SPDBRK, 0.20f32, Mat::new(0xe6e6e6, 0.4)), (N_FLAPS, -0.20, Mat::new(0xe6e6e6, 0.4))] {
        let a = p(2.50, ptop(2.50), z);
        mesh.add(&Piece::tube(a, a + Vec3::Y * 0.12, 0.007, 8), STEEL, part | node::bits(n));
        let h = if n == N_FLAPS { Vec3::new(0.02, 0.012, 0.03) } else { Vec3::new(0.018, 0.018, 0.018) };
        for f in cube(a + Vec3::Y * 0.125, h) {
            mesh.add(&f, hand, part | node::bits(n));
        }
    }
    // panel ENG: dwa przełączniki MASTER, przełącznik trybu, czerwone FIRE
    mesh.add(&Piece::grid(&[2.62, 2.73], &[-0.105, 0.105], |x, z| top(x, z, 0.004), None), DARK, part);
    for z in [0.05f32, -0.05] {
        let b = top(2.66, z, 0.006);
        mesh.add(&Piece::tube(b, b + tn * 0.035, 0.006, 8), STEEL, part);
        mesh.add(&Piece::cylinder(b + tn * 0.04, Vec3::X, 0.014, 0.022, 12), Mat::new(0x30343a, 0.5), part);
        mesh.add(&Piece::grid(&[2.70, 2.72], &[z - 0.02, z + 0.02], |x, zz| top(x, zz, 0.007), None), Mat::new(0x8a2018, 0.4), part);
    }
    mesh.add(&Piece::cylinder(top(2.685, 0.0, 0.01), tn, 0.016, 0.014, 14), KNOB, part);
    // radia i panele audio z tyłu pedestału
    for (x, z) in [(2.79f32, 0.13f32), (2.79, -0.13), (2.90, 0.13), (2.90, -0.13)] {
        mesh.add(&Piece::grid(&[x - 0.05, x + 0.05], &[z - 0.11, z + 0.11], |xx, zz| top(xx, zz, 0.004), None), DARK, part);
        mesh.add(&Piece::grid(&[x - 0.035, x - 0.01], &[z - 0.08, z + 0.08], |xx, zz| top(xx, zz, 0.007), None), Mat::emit(0x3d2810), part);
        buttons(mesh, part, |xx, zz| top(xx, z + zz, 0.005), tn, &[x + 0.025], &lin(-0.08, 0.08, 4), 0.008, |_, _| None);
    }

    // --- panel górny: pochyła płyta z kolumnami przycisków
    let ((ax, ay), (bx, by), ow) = OVH;
    let ovh = |u: f32, z: f32, d: f32| {
        let a = p(ax, ay, z);
        let b = p(bx, by, z);
        let n = (b - a).cross(Vec3::Z).normalize();
        let n = if n.y > 0.0 { -n } else { n };
        a + (b - a) * u + n * d
    };
    mesh.add(&Piece::grid(&[0.0, 1.0], &[-ow, ow], |u, z| ovh(u, z, 0.0), None), PANEL, part);
    mesh.add(&Piece::grid(&[0.0, 1.0], &[-ow - 0.03, ow + 0.03], |u, z| ovh(u, z, -0.04), None), DARK, part);
    let on = (ovh(0.0, 0.0, 0.01) - ovh(0.0, 0.0, 0.0)).normalize();
    buttons(mesh, part, |u, z| ovh(u, z, 0.0), on, &lin(0.08, 0.92, 9), &lin(-0.24, 0.24, 8), 0.011, |i, j| match (i * 7 + j * 3) % 11 {
        0 => Some(WHITE),
        4 => Some(BLUE),
        9 => Some(AMBER),
        _ => None,
    });

    // --- konsole boczne z sidestickami i tillerami, fotele, pedały (kapitan; pierwszy oficer – odbicie)
    let mut side: Vec<(Piece, Mat, u32)> = Vec::new();
    let cz0 = 1.02f32;
    let cring = |x: f32| {
        let zw = inner(x, CONSOLE_Y) - 0.01;
        vec![p(x, FLOOR, cz0), p(x, FLOOR, cz0), p(x, CONSOLE_Y, cz0), p(x, CONSOLE_Y, cz0), p(x, CONSOLE_Y, zw), p(x, CONSOLE_Y, zw), p(x, FLOOR, inner(x, FLOOR)), p(x, FLOOR, inner(x, FLOOR))]
    };
    side.push((Piece::loft(&[cring(2.25), cring(2.25), cring(2.80), cring(3.20), cring(3.20)], true), PANEL, 0));
    let sb = p(STICK.0, CONSOLE_Y, STICK.1);
    side.push((Piece::cylinder(sb + Vec3::Y * 0.01, Vec3::Y, 0.045, 0.02, 16), DARK, 0));
    let stick = [
        (Piece::tube(sb, sb + Vec3::Y * 0.06, 0.018, 12), DARK),
        (Piece::tube(sb + Vec3::Y * 0.06, sb + Vec3::new(0.02, 0.16, 0.0), 0.026, 14), Mat::new(0x2b2e33, 0.3)),
        (Piece::sphere(sb + Vec3::new(0.02, 0.165, 0.0), 0.028, 12), Mat::new(0x2b2e33, 0.3)),
        (Piece::cylinder(sb + Vec3::new(0.035, 0.17, -0.01), Vec3::Y, 0.008, 0.012, 8), Mat::new(0xb01e1e, 0.5)),
    ];
    for (q, m) in stick {
        side.push((q, m, N_STICK));
    }
    // tiller (kółko sterowania przednim podwoziem) przed sidestickiem
    let tl = p(2.42, CONSOLE_Y + 0.01, 1.16);
    side.push((Piece::cylinder(tl, Vec3::Y, 0.06, 0.018, 20), DARK, 0));
    side.push((Piece::cylinder(tl + Vec3::new(-0.03, 0.03, 0.03), Vec3::Y, 0.009, 0.05, 8), DARK, 0));
    // stolik (składany) i panel oświetlenia na konsoli
    side.push((Piece::grid(&[2.85, 3.15], &[1.06, 1.22], |x, z| p(x, CONSOLE_Y + 0.003, z), None), DARK, 0));
    // fotel: podstawa, siedzisko, oparcie z zagłówkiem, podłokietniki
    let (sx, sz) = SEAT;
    for f in cube(p(sx, 3.72, sz), Vec3::new(0.18, 0.20, 0.16)) {
        side.push((f, DARK, 0));
    }
    for f in cube(p(sx, 4.00, sz), Vec3::new(0.24, 0.06, 0.25)) {
        side.push((f, SHEEP, 0));
    }
    let back_piv = p(sx + 0.22, 4.04, 0.0);
    for (c, h, m) in [((sx + 0.27, 4.45, sz), (0.07, 0.40, 0.25), SHEEP), ((sx + 0.33, 4.85, sz), (0.06, 0.12, 0.15), SEAT_MAT)] {
        for f in cube(p(c.0, c.1, c.2), Vec3::new(h.0, h.1, h.2)) {
            side.push((f.transformed(|w| back_piv + Quat::from_rotation_z(-0.15) * (w - back_piv)), m, 0));
        }
    }
    for dz in [0.29f32, -0.29] {
        for f in cube(p(sx + 0.02, 4.22, sz + dz), Vec3::new(0.2, 0.025, 0.03)) {
            side.push((f, SEAT_MAT, 0));
        }
    }
    // pedały orczyka (lewy i prawy) pod panelem
    for (k, dz) in [(0u32, 0.12f32), (1, -0.12)] {
        let c = p(2.18, 3.70, sz + dz);
        for f in cube(c, Vec3::new(0.015, 0.09, 0.045)) {
            side.push((f.transformed(|w| c + Quat::from_rotation_z(0.35) * (w - c)), DARK, N_PEDAL + k));
        }
        side.push((Piece::tube(c - Vec3::new(0.05, 0.12, 0.0), c, 0.012, 8), STEEL, N_PEDAL + k));
    }
    for (q, m, n) in &side {
        let bits = if *n == 0 { 0 } else { node::bits(*n) };
        mesh.add(q, *m, part | bits);
        // strona pierwszego oficera: sidestick na osobnym węźle, pedały – te same (sprzężone)
        let nr = match *n {
            0 => 0,
            N_STICK => node::bits(N_STICK + 1),
            other => node::bits(other),
        };
        mesh.add(&q.mirrored_z(), *m, part | nr);
    }
}

/// Ruch elementów kokpitu z położenia sterów i dźwigni.
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    // sidestick: na siebie (pitch > 0) – górą do tyłu; w lewo/prawo – przechył (do 20°)
    for (k, side) in [(0u32, 1.0f32), (1, -1.0)] {
        let b = p(STICK.0, CONSOLE_Y + 0.03, STICK.1 * side);
        let m = Mat4::from_translation(b) * Mat4::from_rotation_z(-st.pitch.clamp(-1.0, 1.0) * 16f32.to_radians()) * Mat4::from_rotation_x(-st.roll.clamp(-1.0, 1.0) * 20f32.to_radians()) * Mat4::from_translation(-b);
        out[(N_STICK + k) as usize] = world * m;
    }
    // dźwignie ciągu: do przodu z ciągiem, do tyłu przy odwracaczu
    let tp = p(THR_PIVOT.0, THR_PIVOT.1, 0.0);
    let thr = st.thrust.clamp(0.0, 1.0) * 42.0 - 8.0 - st.reverser.clamp(0.0, 1.0) * 22.0;
    for k in 0..2u32 {
        out[(N_THR + k) as usize] = world * hinge(tp, tp + Vec3::Z, thr.to_radians());
    }
    // hamulce aerodynamiczne (do tyłu = wysunięte), klapy (do tyłu = więcej klap)
    let sb = p(2.50, PED_TOP.0 + (PED_TOP.1 - PED_TOP.0) * ((2.50 - PED.0) / (PED.1 - PED.0)), 0.0);
    out[N_SPDBRK as usize] = world * hinge(sb, sb + Vec3::Z, (12.0 - 40.0 * st.spoilers.clamp(0.0, 1.0)).to_radians());
    out[N_FLAPS as usize] = world * hinge(sb, sb + Vec3::Z, (25.0 - 55.0 * st.flaps.clamp(0.0, 1.0)).to_radians());
    // dźwignia podwozia: w górę na UP
    out[N_GEAR as usize] = world * Mat4::from_translation((mip(0.0, MIP_HI.1, 0.0) - mip(0.0, MIP_LO.1, 0.0)).normalize() * (st.gear_up.clamp(0.0, 1.0) * 0.08 - 0.04));
    // pedały: lewy do przodu przy skręcie w lewo
    let y = st.yaw.clamp(-1.0, 1.0) * 0.06;
    out[N_PEDAL as usize] = world * Mat4::from_translation(Vec3::X * -y);
    out[(N_PEDAL + 1) as usize] = world * Mat4::from_translation(Vec3::X * y);
}

/// Oko pilota (kapitan) – do widoków z fotela.
pub fn eye() -> Vec3 {
    p(SEAT.0 - 0.10, 4.72, SEAT.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cockpit_fits_the_nose() {
        // panel górny pod sufitem, panel główny i fotele w obrysie
        let ((ax, ay), (bx, by), w) = OVH;
        assert!(inner(ax, ay) > w && inner(bx, by) > w, "{} {}", inner(ax, ay), inner(bx, by));
        assert!(inner(MIP_HI.0, MIP_HI.1) > 0.85);
        assert!(inner(SEAT.0, 4.6) > SEAT.1 + 0.3);
        // oko pilota w pasie okien: przez szybę widać ziemię kilkanaście metrów przed nosem
        let e = eye();
        assert!(e.y > pt(0.0, 4.55, 0.0).y && e.y < pt(0.0, 4.9, 0.0).y);
        // ekrany nie zachodzą na siebie
        for i in 0..6 {
            for j in i + 1..6 {
                let (a, b) = (DUS[i], DUS[j]);
                assert!((a.0 - b.0).abs() >= DU_BEZEL - 1e-3 || (a.1 - b.1).abs() >= DU_BEZEL - 1e-3, "{i} {j}");
            }
        }
    }
}
