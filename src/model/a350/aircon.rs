//! Klimatyzacja i ciśnienie w kabinie (widoczne tylko w zakładce o ciśnieniu – węzeł `node::AIRCON`):
//! dwa pakiety pod owiewką centropłata (zawór przepływu, wloty powietrza chłodzącego, wymienniki ciepła,
//! maszyna chłodząca – sprężarka, turbina i wentylator na jednym wale, oddzielacz wody, wylot powietrza
//! chłodzącego), mieszalnik przed centropłatem, filtry HEPA i wentylator recyrkulacji, zawory gorącego
//! powietrza (trim) stref nad sufitem, kratki wywiewne przy podłodze i zawory bezpieczeństwa w tylnej grodzi.

use glam::Vec3;

use super::{belly_y, fus_sec, Part, FUS_DY};
use crate::geom::{Mat, MeshBuilder, Piece};

const STEEL: Mat = Mat::metal(0xa4adb7, 0.6);
const HX: Mat = Mat::metal(0xc9a46a, 0.45);
const FIN: Mat = Mat::new(0x6b5a3e, 0.3);
const DARK: Mat = Mat::new(0x3b4048, 0.35);
const DUCT: Mat = Mat::new(0x8b96a3, 0.4);
const VALVE: Mat = Mat::metal(0x7dd3fc, 0.5);
const WHITE: Mat = Mat::new(0xd4d9de, 0.45);
const FILTER: Mat = Mat::new(0xf1f5f9, 0.3);
const TRIM: Mat = Mat::new(0xf97316, 0.4);
const GRILLE: Mat = Mat::new(0x2a3038, 0.3);
const SAFETY: Mat = Mat::metal(0x94a3b8, 0.6);

/// Środek pakietu w poprzek (lewy; prawy – odbicie).
pub const PACK_Z: f32 = 1.1;
/// Zawór przepływu pakietu (lewego) – tu kończy się przewód upustu.
pub const PACK_VALVE: Vec3 = Vec3::new(-7.5, -3.2, PACK_Z);
/// Mieszalnik: pionowy walec w szczelinie między ładownią przednią a centropłatem, na osi samolotu
/// (w przekroju widać jego wnętrze).
pub const MIXER: Vec3 = Vec3::new(-7.01, -2.45, 0.0);
pub const MIXER_R: f32 = 0.24;
/// Filtr HEPA i wentylator recyrkulacji (lewa strona, obok mieszalnika).
pub const HEPA: Vec3 = Vec3::new(-7.01, -1.8, 0.95);
pub const FAN: Vec3 = Vec3::new(-7.01, -2.5, 0.72);
/// Kanał gorącego powietrza (trim) nad sufitem: wysokość i odsunięcie w bok.
pub const TRIM_Y: f32 = 2.62 + FUS_DY;
pub const TRIM_Z: f32 = 0.55;
/// Główny kanał nawiewu nad sufitem (oś; zob. `cabin::detail::overhead`).
pub const DUCT_Y: f32 = 2.42 + FUS_DY;
/// Strefy temperatury: środek każdej (x) – tam siedzi zawór trim.
pub const ZONES_X: [f32; 3] = [-22.0, -3.0, 12.0];
/// Kratki wywiewne przy podłodze (x).
pub fn grilles_x() -> impl Iterator<Item = f32> {
    (0..10).map(|k| -22.0 + k as f32 * 4.6)
}

/// Zawory bezpieczeństwa w tylnej grodzi (lewa połowa kopuły): środek i kierunek na zewnątrz (ku ogonowi).
pub fn safety_valves() -> [(Vec3, Vec3); 2] {
    let bx = crate::model::cabin::BULKHEAD_X;
    let r = 3.2f32;
    let yc = fus_sec(bx).0;
    let tmax = (crate::model::cabin::half_w(bx, yc) / r).min(0.99).asin();
    let c = Vec3::new(bx - r * tmax.cos(), yc, 0.0);
    [(0.6f32, 1.3f32), (0.6, 1.85)].map(|(u, ph)| {
        let a = u * tmax;
        let n = Vec3::new(a.cos(), a.sin() * ph.cos(), a.sin() * ph.sin());
        (c + n * (r + 0.01), n)
    })
}

/// Zawór wylotowy (prawa burta, spód za skrzydłem): środek, normalna na zewnątrz, kierunek wzdłuż kadłuba,
/// długość i szerokość klapy.
pub fn outflow() -> (Vec3, Vec3, Vec3, f32, f32) {
    let xo = 15.2 + super::PA;
    let tho = -(std::f32::consts::PI - 0.5);
    let c = super::fus_pt(xo, tho, 0.01);
    let n = super::fus_n(xo, tho);
    (c, n, Vec3::X, 0.55, (super::fus_pt(xo, tho + 0.07, 0.0) - super::fus_pt(xo, tho - 0.07, 0.0)).length())
}

fn bx(m: &mut MeshBuilder, c: Vec3, h: Vec3, mat: Mat, p: u32) {
    m.add_all(&Piece::cuboid(c, h), mat, p);
}

/// Bryła obrotowa wokół osi x: profil (x od `c`, promień).
fn rev(m: &mut MeshBuilder, c: Vec3, prof: &[(f32, f32)], mat: Mat, p: u32) {
    m.add(&Piece::revolve(prof, 24, c), mat, p);
}

pub fn build(m: &mut MeshBuilder) {
    let p = Part::Fuselage.id() | super::node::bits(super::node::AIRCON);
    // ---------------- pakiety (lewy i prawy, symetryczne)
    for s in [1.0f32, -1.0] {
        let z = |v: f32| v * s;
        let zc = z(PACK_Z);
        // komora za wlotem powietrza chłodzącego (wlot w spodzie owiewki)
        let yb = belly_y(-6.6, z(0.95));
        bx(m, Vec3::new(-6.6, (yb + 0.04 - 3.86) / 2.0, z(0.95)), Vec3::new(0.5, ((-3.86) - (yb + 0.04)).abs() / 2.0, 0.15), DARK, p);
        // wymienniki ciepła: blok z żeberkami, przedzielony na pierwotny i główny
        bx(m, Vec3::new(-6.6, -3.52, zc), Vec3::new(0.55, 0.32, 0.42), HX, p);
        for k in 0..12 {
            let x = -7.1 + k as f32 * 0.09;
            for side in [-1.0f32, 1.0] {
                bx(m, Vec3::new(x, -3.52, zc + side * 0.425), Vec3::new(0.012, 0.29, 0.006), FIN, p);
            }
        }
        bx(m, Vec3::new(-6.6, -3.52, zc), Vec3::new(0.02, 0.33, 0.43), DARK, p);
        // zawór przepływu pakietu z siłownikiem
        let v = Vec3::new(PACK_VALVE.x, PACK_VALVE.y, zc);
        m.add(&Piece::cylinder(v, Vec3::X, 0.12, 0.2, 20), VALVE, p);
        m.add(&Piece::cylinder(v, Vec3::X, 0.15, 0.04, 20), STEEL, p);
        bx(m, v + Vec3::new(0.0, 0.17, 0.0), Vec3::new(0.06, 0.07, 0.07), DARK, p);
        // maszyna chłodząca: sprężarka, turbina i wentylator na wspólnym wale
        let acm = Vec3::new(-5.95, -3.55, z(0.95));
        rev(m, acm, &[(0.0, 0.0), (0.0, 0.16), (0.1, 0.21), (0.3, 0.21), (0.36, 0.13)], STEEL, p);
        rev(m, acm, &[(0.36, 0.13), (0.62, 0.13)], DARK, p);
        rev(m, acm, &[(0.62, 0.13), (0.68, 0.19), (0.88, 0.19), (0.92, 0.14)], STEEL, p);
        rev(m, acm, &[(0.92, 0.14), (0.96, 0.25), (1.2, 0.25), (1.24, 0.0)], DUCT, p);
        // oddzielacz wody za turbiną
        let ws = Vec3::new(-4.45, -3.55, z(0.62));
        m.add(&Piece::tube(ws + Vec3::new(0.0, -0.28, 0.0), ws + Vec3::new(0.0, 0.28, 0.0), 0.14, 20), WHITE, p);
        m.add(&Piece::tube(ws + Vec3::new(0.0, 0.28, 0.0), ws + Vec3::new(0.0, 0.31, 0.0), 0.09, 16), DARK, p);
        // wylot powietrza chłodzącego: kanał od wymiennika do spodu owiewki
        let a = Vec3::new(-6.0, -3.45, z(1.48));
        let b = Vec3::new(-4.7, -3.8, z(1.48));
        let e = Vec3::new(-3.8, belly_y(-3.8, z(1.48)) + 0.05, z(1.48));
        m.add(&Piece::tube(a, b, 0.13, 16), DUCT, p);
        m.add(&Piece::tube(b, e, 0.13, 16), DUCT, p);
        // rama nośna pakietu
        for x in [-7.2f32, -4.2] {
            for dz in [-0.5f32, 0.5] {
                bx(m, Vec3::new(x, -3.18, zc + dz), Vec3::new(0.03, 0.03, 0.03), DARK, p);
            }
        }
        bx(m, Vec3::new(-5.7, -3.14, zc), Vec3::new(1.55, 0.015, 0.55), DARK, p);
    }
    // ---------------- mieszalnik: walec z dennicami i opaskami
    let (mx, my, r) = (MIXER, 0.5f32, MIXER_R);
    m.add(&Piece::tube(mx - Vec3::Y * my, mx + Vec3::Y * my, r, 32), WHITE, p);
    for dy in [-0.36f32, 0.0, 0.36] {
        m.add(&Piece::tube(mx + Vec3::new(0.0, dy - 0.02, 0.0), mx + Vec3::new(0.0, dy + 0.02, 0.0), r + 0.02, 32), STEEL, p);
    }
    for dy in [-my - 0.04, my + 0.04] {
        m.add(&Piece::cylinder(mx + Vec3::Y * dy, Vec3::Y, r * 0.85, 0.08, 32), STEEL, p);
    }
    // ---------------- recyrkulacja: filtr HEPA (plisowany wkład) i wentylator
    bx(m, HEPA, Vec3::new(0.2, 0.18, 0.3), STEEL, p);
    for k in 0..9 {
        bx(m, HEPA + Vec3::new(0.0, 0.0, -0.24 + k as f32 * 0.06), Vec3::new(0.205, 0.15, 0.012), FILTER, p);
    }
    m.add(&Piece::cylinder(FAN, Vec3::Z, 0.18, 0.3, 24), DUCT, p);
    m.add(&Piece::cylinder(FAN - Vec3::Z * 0.15, Vec3::Z, 0.21, 0.05, 24), DARK, p);
    m.add(&Piece::cylinder(FAN + Vec3::Z * 0.15, Vec3::Z, 0.21, 0.05, 24), DARK, p);
    // ---------------- zawory gorącego powietrza (trim) na kanale nad sufitem
    for x in ZONES_X {
        let c = Vec3::new(x, TRIM_Y, TRIM_Z);
        m.add(&Piece::cylinder(c, Vec3::X, 0.09, 0.18, 16), TRIM, p);
        bx(m, c + Vec3::new(0.0, 0.12, 0.0), Vec3::new(0.05, 0.05, 0.05), DARK, p);
    }
    // ---------------- kratki wywiewne przy podłodze (lewa burta – w przekroju widać tylko ją)
    for x in grilles_x() {
        let y = crate::model::cabin::FLOOR + 0.12;
        let w = crate::model::cabin::half_w(x, y) - 0.2;
        bx(m, Vec3::new(x, y, w), Vec3::new(0.3, 0.06, 0.015), GRILLE, p);
        for k in 0..7 {
            bx(m, Vec3::new(x - 0.24 + k as f32 * 0.08, y, w - 0.016), Vec3::new(0.012, 0.05, 0.004), STEEL, p);
        }
    }
    // ---------------- zawory bezpieczeństwa w tylnej grodzi
    for (c, n) in safety_valves() {
        m.add(&Piece::cylinder(c + n * 0.04, n, 0.16, 0.08, 24), SAFETY, p);
        m.add(&Piece::cylinder(c + n * 0.1, n, 0.11, 0.05, 24), DARK, p);
    }
}
