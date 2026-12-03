//! Szczegóły wnętrza kabiny jak w dawnej wersji: kuchnie z wózkami, piekarnikami i fotelami personelu, toalety
//! z umywalką i muszlą, fotele z podłokietnikami, ekranami i stolikami, panele nad fotelami (lampki, nawiewy,
//! przyciski wezwania), apartamenty klasy biznes, zasłonki i znaki EXIT, chodniki i ścieżki ewakuacyjne,
//! rury wody i ścieków, kanał klimatyzacji z odgałęzieniami, korytka kablowe, przedziały odpoczynku załóg
//! ze schodami i regały awioniki z modułami.

use glam::{Mat4, Vec3};

use super::{half_w, FLOOR};
use crate::geom::{Mat, MeshBuilder, Piece};
use crate::model::a350::{fus_sec, PAX_DOORS};

const FUS_DY: f32 = -0.67;
const PF: f32 = 3.5;
const PA: f32 = 3.49;
/// Przedział odpoczynku personelu pokładowego nad tylną kabiną.
pub const CREW_REST_AFT: [f32; 2] = [14.0, 18.7];

/// Półszerokość wnętrza (wyłożenia kabiny) na wysokości `y` w miejscu `x`.
fn hw(y: f32, x: f32) -> f32 {
    (half_w(x, y) - 0.14).max(0.0)
}

fn v(a: [f32; 3]) -> Vec3 {
    Vec3::from_array(a)
}

/// Pędzel: dodaje bryły w jednym kolorze do części `p`. Rozmiary są pełne (jak w dawnej wersji), nie połówkowe.
struct K<'a> {
    m: &'a mut MeshBuilder,
    p: u32,
}

impl K<'_> {
    fn mat(col: u32, emit: bool) -> Mat {
        if emit {
            Mat::emit(col)
        } else {
            Mat::new(col, 0.35)
        }
    }
    fn b(&mut self, col: u32, c: [f32; 3], s: [f32; 3]) {
        self.m.add_all(&Piece::cuboid(v(c), v(s) * 0.5), Self::mat(col, false), self.p);
    }
    /// Świecąca bryła (lampka, ekran, dioda).
    fn e(&mut self, col: u32, c: [f32; 3], s: [f32; 3]) {
        self.m.add_all(&Piece::cuboid(v(c), v(s) * 0.5), Self::mat(col, true), self.p);
    }
    /// Bryła obrócona kątami [x, y, z] (kolejność jak w dawnej wersji: najpierw z, potem y, na końcu x).
    fn r(&mut self, col: u32, c: [f32; 3], s: [f32; 3], rot: [f32; 3], emit: bool) {
        let t = Mat4::from_translation(v(c)) * Mat4::from_rotation_x(rot[0]) * Mat4::from_rotation_y(rot[1]) * Mat4::from_rotation_z(rot[2]);
        let mat = Self::mat(col, emit);
        for pc in Piece::cuboid(Vec3::ZERO, v(s) * 0.5) {
            self.m.add(&pc.transformed(|q| t.transform_point3(q)), mat, self.p);
        }
    }
    /// Walec o osi `axis`, średnicy `d` i długości `len`.
    fn cyl(&mut self, col: u32, c: [f32; 3], axis: Vec3, d: f32, len: f32, emit: bool) {
        let seg = if d > 0.2 { 18 } else { 10 };
        self.m.add(&Piece::cylinder(v(c), axis, d / 2.0, len, seg), Self::mat(col, emit), self.p);
    }
}

pub fn build(m: &mut MeshBuilder, p: u32) {
    let mut k = K { m, p };
    galleys(&mut k);
    lavatories(&mut k);
    water_waste(&mut k);
    economy(&mut k);
    business(&mut k);
    cabin_dressing(&mut k);
    overhead(&mut k);
    crew_rests(&mut k);
    avionics(&mut k);
}

/// Kuchnie za każdymi drzwiami, przodem do drzwi: wnęka z wózkami, blat, piekarniki, ekspres, schowki górne,
/// a przy drzwiach składany fotel personelu z szelkami, słuchawką interkomu i latarką.
fn galleys(k: &mut K) {
    for dx in PAX_DOORS {
        let f = dx + 0.75;
        // szerokość kuchni dopasowana do przekroju przy jej tylnej ścianie
        let gw = ((hw(FLOOR + 0.02, dx + 1.65).min(hw(FLOOR + 2.0, dx + 1.65)) - 0.3) / 1.2).min(1.0);
        let g = |k: &mut K, col: u32, c: [f32; 3], s: [f32; 3], emit: bool| {
            let (c, s) = ([c[0], c[1], c[2] * gw], [s[0], s[1], s[2] * gw]);
            if emit {
                k.e(col, c, s)
            } else {
                k.b(col, c, s)
            }
        };
        let fl = FLOOR;
        g(k, 0xe7e2d6, [dx + 1.62, fl + 1.0, 0.0], [0.06, 2.0, 2.4], false); // tylna ściana
        for z in [-1.18f32, 1.18] {
            g(k, 0xe7e2d6, [dx + 1.2, fl + 1.0, z], [0.9, 2.0, 0.04], false); // boki
        }
        g(k, 0xe7e2d6, [dx + 1.2, fl + 1.98, 0.0], [0.9, 0.04, 2.4], false); // dach
        g(k, 0x2b3036, [dx + 1.585, fl + 0.53, 0.0], [0.01, 1.04, 2.3], false); // tło wnęki na wózki
        for z in [-0.66f32, -0.22, 0.22, 0.66] {
            g(k, 0xd6d1c4, [dx + 1.2, fl + 0.53, z], [0.8, 1.04, 0.02], false); // przegródki
        }
        for z in [-0.88f32, -0.44, 0.0, 0.44, 0.88] {
            g(k, 0xc3c8ce, [f + 0.41, fl + 0.52, z], [0.8, 0.98, 0.4], false); // wózek
            g(k, 0x4b5563, [f, fl + 0.95, z], [0.02, 0.035, 0.32], false); // uchwyt
            g(k, 0xdc2626, [f + 0.005, fl + 0.1, z + 0.13], [0.02, 0.05, 0.07], false); // hamulec
        }
        g(k, 0x9aa1a9, [dx + 1.2, fl + 1.07, 0.0], [0.9, 0.05, 2.36], false); // blat
        for z in [-0.6f32, 0.6] {
            g(k, 0xd1d5db, [f + 0.245, fl + 1.42, z], [0.55, 0.42, 0.52], false); // piekarnik
            g(k, 0x111827, [f - 0.035, fl + 1.44, z], [0.01, 0.22, 0.36], false); // szyba piekarnika
        }
        g(k, 0x9ca3af, [f + 0.18, fl + 1.3, 0.0], [0.4, 0.38, 0.32], false); // ekspres do kawy
        g(k, 0x1f2937, [f - 0.05, fl + 1.16, 0.0], [0.05, 0.1, 0.12], false); // dzbanek
        for z in [-0.9f32, -0.45, 0.0, 0.45, 0.9] {
            g(k, 0xd6d1c4, [f + 0.265, fl + 1.83, z], [0.55, 0.26, 0.43], false); // schowki górne
        }
        g(k, 0xfff2cc, [f - 0.02, fl + 1.66, 0.0], [0.02, 0.025, 2.3], true); // oświetlenie blatu
        // fotel personelu przy drzwiach (po obu burtach)
        for sg in [-1.0f32, 1.0] {
            let jz = (1.62f32).min(hw(fl + 0.05, dx + 0.8) - 0.35) * sg;
            k.b(0xe7e2d6, [dx + 0.79, fl + 1.0, jz], [0.08, 2.0, 0.62]); // panel ścienny
            k.b(0x334155, [dx + 0.72, fl + 0.93, jz], [0.07, 0.55, 0.44]); // oparcie
            k.b(0x334155, [dx + 0.72, fl + 1.33, jz], [0.07, 0.2, 0.3]); // zagłówek
            k.b(0x334155, [dx + 0.55, fl + 0.56, jz], [0.34, 0.07, 0.44]); // siedzisko
            for dz in [0.23f32, -0.23] {
                k.b(0x9ca3af, [dx + 0.6, fl + 0.52, jz + dz], [0.3, 0.04, 0.02]); // wsporniki
            }
            for dz in [0.1f32, -0.1] {
                k.b(0x64748b, [dx + 0.68, fl + 0.95, jz + dz], [0.02, 0.52, 0.05]); // szelki
            }
            k.b(0x64748b, [dx + 0.53, fl + 0.61, jz], [0.02, 0.05, 0.44]); // pas biodrowy
            k.b(0x1f2937, [dx + 0.745, fl + 1.6, jz - 0.22 * sg], [0.04, 0.18, 0.07]); // słuchawka interkomu
            k.b(0xf59e0b, [dx + 0.745, fl + 0.25, jz - 0.22 * sg], [0.05, 0.2, 0.07]); // latarka
            k.e(0x22c55e, [dx + 0.72, fl + 0.37, jz - 0.22 * sg], [0.01, 0.02, 0.02]);
        }
    }
}

/// Toalety przed drzwiami 2, 3 i 4 po obu burtach: muszla przy tylnej ścianie, umywalka z szafką i lustrem
/// przy przedniej; lewa (od strony patrzącego w przekroju) bez ściany od przejścia, z otwartymi drzwiami.
fn lavatories(k: &mut K) {
    let fl = FLOOR;
    for &dx in &PAX_DOORS[1..] {
        let lx = dx - 1.25;
        for s in [1.0f32, -1.0] {
            let zc = (1.7f32).min(hw(fl + 0.02, lx + 0.5).min(hw(fl + 2.1, lx + 0.5)) - 0.65) * s;
            let zo = zc + 0.46 * s;
            let zi = zc - 0.475 * s;
            k.b(0xe8e3d8, [lx - 0.5, fl + 1.05, zc], [0.04, 2.1, 0.95]);
            k.b(0xe8e3d8, [lx + 0.5, fl + 1.05, zc], [0.04, 2.1, 0.95]);
            k.b(0xe8e3d8, [lx, fl + 1.05, zo + 0.02 * s], [1.0, 2.1, 0.04]);
            k.b(0xe8e3d8, [lx, fl + 2.1, zc], [1.0, 0.04, 0.95]);
            k.b(0x64748b, [lx, fl + 0.01, zc], [0.98, 0.02, 0.93]);
            if s < 0.0 {
                k.b(0xe8e3d8, [lx, fl + 1.05, zi], [1.0, 2.1, 0.04]);
            } else {
                // otwarte drzwi składane i nadproże z lampką „wolne”
                k.r(0xe7e2d6, [lx - 0.43, fl + 0.98, zi + 0.2 * s], [0.04, 1.9, 0.4], [0.0, 0.35 * s, 0.0], false);
                k.b(0xd6d1c4, [lx - 0.3, fl + 0.98, zi + 0.36 * s], [0.04, 1.9, 0.02]);
                k.b(0xe8e3d8, [lx, fl + 2.0, zi], [1.0, 0.2, 0.04]);
                k.e(0x22c55e, [lx - 0.25, fl + 2.0, zi - 0.025 * s], [0.12, 0.06, 0.01]);
            }
            // muszla: obudowa, misa, deska, podniesiona klapa, przycisk spłukiwania próżniowego
            k.b(0xe5e7eb, [lx + 0.27, fl + 0.2, zc], [0.44, 0.4, 0.42]);
            k.cyl(0xf8fafc, [lx + 0.22, fl + 0.43, zc], Vec3::Y, 0.38, 0.07, false);
            k.cyl(0x334155, [lx + 0.22, fl + 0.466, zc], Vec3::Y, 0.24, 0.005, false);
            k.b(0xf1f5f9, [lx + 0.455, fl + 0.72, zc], [0.03, 0.48, 0.36]);
            k.b(0x2563eb, [lx + 0.475, fl + 1.12, zc - 0.25 * s], [0.01, 0.06, 0.1]);
            k.b(0xcbd5e1, [lx + 0.25, fl + 0.68, zo - 0.03 * s], [0.14, 0.12, 0.04]); // papier
            k.b(0x9ca3af, [lx + 0.1, fl + 1.0, zo - 0.03 * s], [0.42, 0.03, 0.03]); // uchwyt
            // umywalka: szafka z drzwiczkami, blat z misą, kran, lustro z lampą
            k.b(0xded8cc, [lx - 0.33, fl + 0.42, zc], [0.32, 0.84, 0.72]);
            for dz in [0.18f32, -0.18] {
                k.b(0xece7dc, [lx - 0.165, fl + 0.42, zc + dz], [0.01, 0.74, 0.33]);
                k.b(0x9ca3af, [lx - 0.155, fl + 0.66, zc + dz * 0.15], [0.01, 0.12, 0.015]);
            }
            k.b(0xf1f5f9, [lx - 0.33, fl + 0.86, zc], [0.34, 0.04, 0.74]);
            k.cyl(0x94a3b8, [lx - 0.32, fl + 0.882, zc], Vec3::Y, 0.24, 0.01, false);
            k.cyl(0xd1d5db, [lx - 0.46, fl + 0.95, zc], Vec3::Y, 0.035, 0.14, false);
            k.b(0xd1d5db, [lx - 0.41, fl + 1.0, zc], [0.1, 0.02, 0.022]);
            k.b(0x9ca3af, [lx - 0.482, fl + 1.45, zc], [0.01, 0.68, 0.7]);
            k.b(0xbfdbfe, [lx - 0.476, fl + 1.45, zc], [0.01, 0.6, 0.62]);
            k.e(0xfff2cc, [lx - 0.47, fl + 1.82, zc], [0.02, 0.03, 0.6]);
            k.b(0xd1d5db, [lx - 0.25, fl + 1.25, zo - 0.04 * s], [0.24, 0.3, 0.06]); // ręczniki papierowe
            k.b(0x9ca3af, [lx - 0.25, fl + 0.55, zo - 0.03 * s], [0.2, 0.14, 0.02]); // klapka kosza
            // sufit: lampa, czujka dymu, maski tlenowe
            k.e(0xfff2cc, [lx, fl + 2.07, zc], [0.4, 0.01, 0.2]);
            k.cyl(0xf8fafc, [lx + 0.25, fl + 2.06, zc + 0.2 * s], Vec3::Y, 0.1, 0.03, false);
            k.b(0xd6d1c4, [lx - 0.2, fl + 2.07, zc - 0.2 * s], [0.22, 0.01, 0.14]);
        }
    }
}

/// Woda pitna (zbiorniki pod podłogą z przodu, magistrala do kuchni i umywalek) i ścieki (rura podciśnieniowa
/// od toalet do zbiorników za tylną ładownią).
fn water_waste(k: &mut K) {
    let wx = -25.3;
    for z in [0.55f32, -0.55] {
        k.cyl(0xdbeafe, [wx, -2.2, z], Vec3::X, 0.76, 1.3, false);
        for dx in [-0.38f32, 0.38] {
            k.b(0x64748b, [wx + dx, -2.6, z], [0.08, 0.14, 0.62]); // siodło
            k.cyl(0x475569, [wx + dx, -2.2, z], Vec3::X, 0.79, 0.03, false); // opaska
        }
    }
    let pipe = FLOOR - 0.5;
    k.b(0x38bdf8, [wx, (pipe - 1.76) / 2.0, 0.55], [0.05, -1.76 - pipe, 0.05]); // pion od zbiornika
    let wend = 19.5;
    k.b(0x38bdf8, [(PAX_DOORS[0] + 0.6 + wend) / 2.0, pipe, 0.95], [wend - PAX_DOORS[0] - 0.6, 0.05, 0.05]);
    k.b(0x38bdf8, [wx, pipe, 0.75], [0.05, 0.05, 0.45]);
    for (i, dx) in PAX_DOORS.iter().enumerate() {
        if dx + 1.2 < wend {
            k.b(0x38bdf8, [dx + 1.2, FLOOR - 0.25, 0.95], [0.05, 0.5, 0.05]); // do kuchni
        }
        if i > 0 && dx - 1.0 < wend {
            k.b(0x38bdf8, [dx - 1.0, FLOOR - 0.25, 0.95], [0.05, 0.5, 0.05]); // do umywalek
        }
    }
    let sx = 15.5;
    for z in [0.45f32, -0.45] {
        k.cyl(0xa8a29e, [sx, -1.78, z], Vec3::X, 0.8, 1.1, false);
        for dx in [-0.42f32, 0.42] {
            k.b(0x57534e, [sx + dx, -2.2, z], [0.08, 0.12, 0.7]);
        }
    }
    let wp = FLOOR - 0.6;
    k.b(0xb45309, [(PAX_DOORS[1] - 1.25 + sx) / 2.0, wp, 1.3], [sx - PAX_DOORS[1] + 1.25, 0.07, 0.07]);
    k.b(0xb45309, [sx, (wp - 1.4) / 2.0, 1.3], [0.07, -1.4 - wp + 0.1, 0.07]);
    for &dx in &PAX_DOORS[1..] {
        if dx - 1.03 < sx {
            k.b(0xb45309, [dx - 1.03, FLOOR - 0.3, 1.3], [0.07, 0.6, 0.07]);
        }
    }
}

/// Rzędy klasy ekonomicznej (3-3-3, co 0,81 m), w każdym: fotele z detalami, panele nad fotelami i uchwyty schowków.
pub fn economy_rows() -> Vec<f32> {
    let mut out = Vec::new();
    let mut x = -14.2f32;
    while x <= 16.5 + PA {
        if !PAX_DOORS.iter().any(|&d| x > d - 1.95 && x < d + 1.85) {
            out.push(x);
        }
        x += 0.81;
    }
    out
}

/// Skala rozstawu foteli w zwężającym się kadłubie.
pub fn row_k(x: f32) -> f32 {
    ((hw(FLOOR + 0.6, x) - 0.12) / 2.75).min(1.0)
}

pub const ECO_Z: [f32; 9] = [-2.42, -1.95, -1.48, -0.47, 0.0, 0.47, 1.48, 1.95, 2.42];

fn economy(k: &mut K) {
    let fl = FLOOR;
    let tilt = [0.0, 0.0, -0.14];
    for x in economy_rows() {
        let kk = row_k(x);
        for (i, dz) in ECO_Z.iter().enumerate() {
            let z = dz * kk;
            // siedzisko i odchylone oparcie
            k.b(0x31527a, [x, fl + 0.42, z], [0.48, 0.12, 0.44]);
            k.r(0x31527a, [x + 0.22, fl + 0.8, z], [0.1, 0.72, 0.44], tilt, false);
            k.b(0x2c4f86, [x - 0.24, fl + 0.42, z], [0.06, 0.08, 0.44]); // wałek z przodu siedziska
            for w in [0.2f32, -0.2] {
                k.r(0xe5e7eb, [x + 0.25, fl + 1.07, z + w], [0.11, 0.17, 0.05], tilt, false); // boczki zagłówka
            }
            k.r(0x94a3b8, [x + 0.28, fl + 0.84, z], [0.015, 0.3, 0.34], tilt, false); // stolik (złożony)
            k.r(0x0b1d33, [x + 0.3, fl + 1.06, z], [0.02, 0.15, 0.24], tilt, true); // ekran w oparciu
            k.r(0x33415c, [x + 0.26, fl + 0.6, z], [0.02, 0.18, 0.36], tilt, false); // kieszeń
            k.b(0xd1d5db, [x - 0.05, fl + 0.5, z + 0.12], [0.06, 0.02, 0.05]); // klamra pasa
            let first = i % 3 == 0;
            let sides: &[f32] = if first { &[0.235, -0.235] } else { &[0.235] };
            for &side in sides {
                k.b(0x3f4a5a, [x + 0.02, fl + 0.64, z + side], [0.42, 0.05, 0.05]); // podłokietnik
                k.b(0x64748b, [x + 0.2, fl + 0.5, z + side], [0.04, 0.24, 0.04]); // wspornik
            }
        }
        // nogi zespołów foteli na szynach i kamizelki ratunkowe pod siedziskami (żółta zakładka)
        for g in [-1.95f32, 0.0, 1.95] {
            for d in [-0.47f32, 0.47] {
                k.b(0x6b7280, [x - 0.02, fl + 0.18, (g + d * 0.9) * kk], [0.05, 0.36, 0.04]);
            }
            k.b(0x6b7280, [x - 0.02, fl + 0.34, g * kk], [0.04, 0.04, 1.36 * kk]);
            k.b(0xfacc15, [x - 0.18, fl + 0.33, g * kk], [0.02, 0.04, 0.12]);
        }
        // panel nad fotelami (PSU) pod schowkami: lampki, nawiewy, przyciski wezwania, znaki
        let y = fl + 1.67 - 0.02;
        let bin_z = half_w(x, fl + 1.85) - 0.4;
        for sg in [1.0f32, -1.0] {
            let pz = bin_z * sg;
            // szerokość jak schowek nad nim (szerszy panel wychodził przez poszycie nad oknami)
            k.b(0xe5e7eb, [x, y, pz], [0.6, 0.04, 0.54]);
            k.b(0xd6d1c4, [x + 0.12, y - 0.025, pz], [0.3, 0.01, 0.48]); // klapka masek
            for dz in [-0.17f32, 0.0, 0.17] {
                k.cyl(0xfff2cc, [x - 0.16, y - 0.03, pz + dz - 0.04], Vec3::Y, 0.05, 0.02, true); // lampka
                k.cyl(0x9ca3af, [x - 0.16, y - 0.035, pz + dz + 0.04], Vec3::Y, 0.04, 0.03, false); // nawiew
                k.e(0x3b82f6, [x - 0.24, y - 0.025, pz + dz], [0.03, 0.01, 0.03]); // wezwanie personelu
            }
            k.e(0xf59e0b, [x + 0.2, y - 0.025, pz - 0.1], [0.08, 0.008, 0.1]); // „zapiąć pasy”
            k.e(0xf59e0b, [x + 0.2, y - 0.025, pz + 0.1], [0.08, 0.008, 0.1]); // „zakaz palenia”
            // uchwyty klap schowków: bocznych od przejścia i środkowych z obu stron
            k.b(0x475569, [x, fl + 1.72, (bin_z - 0.29) * sg], [0.28, 0.035, 0.04]);
            if !(x > CREW_REST_AFT[0] - 0.85 && x < CREW_REST_AFT[1] + 0.85) {
                k.b(0x475569, [x, fl + 1.84, 0.52 * sg], [0.28, 0.035, 0.04]);
            }
        }
    }
}

/// Klasa biznes: apartamenty 1-2-1 w „jodełkę” – fotel skośnie, osłona prywatności, konsola z lampką, podnóżek
/// z ekranem, pościel; ciepła wykładzina.
fn business(k: &mut K) {
    const LEATHER: u32 = 0x6b4f3f;
    const SHELL: u32 = 0xddd5c6;
    const WOOD: u32 = 0x8b6b4a;
    let mut x = -24.6 - PF;
    while x <= -19.5 {
        for z in [-2.05f32, -0.45, 0.45, 2.05] {
            let th = z.signum() * if z.abs() > 1.0 { -0.36 } else { 0.36 };
            let at = |dx: f32, dy: f32, dz0: f32| -> [f32; 3] {
                let dz = dz0 * z.signum();
                [x + dx * th.cos() + dz * th.sin(), FLOOR + dy, z - dx * th.sin() + dz * th.cos()]
            };
            let r = |rz: f32| [0.0, th, rz];
            let win = z.abs() > 1.0;
            let (shl, shx) = if win { (1.5, 0.12) } else { (2.0, -0.1) };
            k.r(0x3b2f28, at(0.15, 0.13, 0.0), [1.0, 0.26, 0.56], r(0.0), false);
            k.r(LEATHER, at(0.12, 0.44, 0.0), [0.62, 0.12, 0.54], r(0.0), false);
            k.r(LEATHER, at(0.56, 0.86, 0.0), [0.13, 0.78, 0.54], r(-0.22), false);
            k.r(0xe7e2d6, at(0.68, 1.33, 0.0), [0.11, 0.24, 0.44], r(-0.22), false);
            k.r(LEATHER, at(0.2, 0.64, -0.33), [0.62, 0.08, 0.1], r(0.0), false);
            // podnóżek i ścianka przednia z ekranem
            k.r(0x4a3a30, at(-0.78, 0.33, 0.0), [0.44, 0.36, 0.5], r(0.0), false);
            k.r(LEATHER, at(-0.78, 0.52, 0.0), [0.42, 0.04, 0.48], r(0.0), false);
            k.r(0xcfc7b8, at(-1.02, 0.55, 0.0), [0.05, 1.1, 0.66], r(0.0), false);
            k.r(0x1f2937, at(-0.995, 0.98, 0.0), [0.02, 0.42, 0.62], r(0.0), false);
            k.r(0x12304f, at(-0.985, 0.98, 0.0), [0.01, 0.36, 0.56], r(0.0), true);
            // osłona prywatności z listwą z drewna, schowek z lusterkiem
            k.r(SHELL, at(shx, 0.62, 0.37), [shl, 1.24, 0.05], r(0.0), false);
            k.r(WOOD, at(shx, 1.25, 0.37), [shl, 0.035, 0.1], r(0.0), false);
            k.r(0xcfc7b8, at(0.62, 0.92, 0.31), [0.32, 0.26, 0.1], r(0.0), false);
            k.r(0xc7d2fe, at(0.62, 0.92, 0.255), [0.24, 0.18, 0.01], r(0.0), false);
            // konsola od przejścia: blat, lampka, panel sterowania fotelem
            k.r(SHELL, at(0.55, 0.36, -0.42), [0.55, 0.72, 0.2], r(0.0), false);
            k.r(WOOD, at(0.55, 0.735, -0.42), [0.57, 0.03, 0.22], r(0.0), false);
            k.cyl(0x9ca3af, at(0.72, 0.85, -0.44), Vec3::Y, 0.03, 0.2, false);
            k.cyl(0xfff2cc, at(0.72, 0.97, -0.44), Vec3::Y, 0.1, 0.05, true);
            k.r(0x1f2937, at(0.32, 0.69, -0.34), [0.14, 0.01, 0.06], r(0.0), false);
            k.r(0x3b82f6, at(0.32, 0.696, -0.34), [0.1, 0.005, 0.04], r(0.0), true);
            // poduszka na oparciu, złożony koc na podnóżku
            k.r(0xf1f5f9, at(0.45, 0.63, 0.0), [0.12, 0.22, 0.38], r(-0.25), false);
            k.r(0x475569, at(-0.78, 0.57, 0.0), [0.36, 0.05, 0.44], r(0.0), false);
        }
        x += 2.0;
    }
    k.b(0x5a4a42, [-24.0, FLOOR + 0.006, 0.0], [10.0, 0.004, 2.0 * (hw(FLOOR, -24.0) - 0.05)]);
}

/// Zasłonki między klasami, znaki EXIT nad drzwiami, chodniki w przejściach, szyny foteli, światła nad schowkami
/// i sufitu, ścieżki ewakuacyjne w podłodze, listwa pod oknami.
fn cabin_dressing(k: &mut K) {
    let fl = FLOOR;
    for sg in [1.0f32, -1.0] {
        k.b(0x9ca3af, [-14.68, fl + 1.98, 0.97 * sg], [0.03, 0.03, 0.6]); // szyna
        k.b(0x2b3a55, [-14.68, fl + 1.0, (0.97 + 0.17) * sg], [0.03, 1.94, 0.26]); // zasłonka (odsunięta)
    }
    for dx in PAX_DOORS {
        for sg in [1.0f32, -1.0] {
            let z = (hw(fl + 2.0, dx) - 0.7).max(0.4) * sg;
            k.b(0xe5e7eb, [dx + 0.02, fl + 2.0, z], [0.03, 0.15, 0.38]);
            k.e(0x22c55e, [dx, fl + 2.0, z], [0.03, 0.12, 0.34]);
        }
    }
    let (ex0, ex1) = (-14.6f32, 19.8f32);
    for sg in [1.0f32, -1.0] {
        k.b(0x3b4a63, [(ex0 + ex1) / 2.0, fl + 0.006, 0.97 * sg], [ex1 - ex0, 0.004, 0.52]); // chodnik
        k.e(0xfacc15, [(ex0 + ex1) / 2.0, fl + 0.012, 0.72 * sg], [ex1 - ex0, 0.006, 0.03]); // ścieżka ewakuacyjna
    }
    for zr in [-2.2f32, -1.7, -1.2, -0.25, 0.25, 1.2, 1.7, 2.2] {
        k.b(0x9ca3af, [(ex0 + ex1) / 2.0, fl + 0.008, zr], [ex1 - ex0, 0.006, 0.03]); // szyny foteli
    }
    let (cx0, cx1) = (-27.5f32, 19.5 + PA);
    let mid = (cx0 + cx1) / 2.0;
    for s in [1.0f32, -1.0] {
        k.e(0xbfdbfe, [mid, fl + 2.06, 1.72 * s], [cx1 - cx0, 0.03, 0.05]); // światło nad schowkami
    }
    k.e(0x93c5fd, [mid, 2.12 + FUS_DY, 0.0], [cx1 - cx0, 0.02, 0.28]); // światło sufitu
    // listwa pod oknami
    let mut x = -28.1f32;
    while x < 20.6 {
        let xm = x + 0.31;
        if !PAX_DOORS.iter().any(|d| (d - xm).abs() < 0.75) {
            let zl = hw(fl + 0.66, xm) - 0.06;
            for sg in [1.0f32, -1.0] {
                k.b(0xe9e4d8, [xm, fl + 0.66, zl * sg], [0.62, 0.035, 0.1]);
            }
        }
        x += 0.62;
    }
}

/// Instalacje nad sufitem: kanał klimatyzacji z kołnierzami, wieszakami i odgałęzieniami do nawiewów;
/// korytka kablowe z wiązkami zasilania i światłowodem.
fn overhead(k: &mut K) {
    let (d0, d1) = (-27.0f32, 21.5f32);
    let dy = 2.42 + FUS_DY;
    let dr = 0.22;
    let mut x = d0;
    let mut seg = 0;
    while x < d1 - 0.6 {
        let xm = x + 0.62;
        let (yc, h, _) = fus_sec(xm);
        let top = yc + h;
        let up = xm > CREW_REST_AFT[0] - 0.5 && xm < CREW_REST_AFT[1] + 0.5;
        let y = if up { top - 0.36 } else { dy };
        k.cyl(0xc3ced6, [xm, y, 0.0], Vec3::X, 2.0 * dr, 1.2, false); // odcinek (izolacja)
        k.cyl(0x7b8a96, [x, y, 0.0], Vec3::X, 2.0 * dr + 0.05, 0.05, false); // kołnierz
        let hang = (top - 0.08 - y - dr).max(0.02);
        for z in [0.16f32, -0.16] {
            k.b(0x8b939c, [xm, y + dr + hang / 2.0, z], [0.025, hang, 0.025]); // wieszak
        }
        k.b(0x8b939c, [xm, y + dr + 0.01, 0.0], [0.05, 0.02, 0.4]); // obejma
        if seg % 2 == 0 && !up {
            for s in [1.0f32, -1.0] {
                k.r(0xc3ced6, [xm, dy - 0.17, 0.55 * s], [0.13, 0.13, 0.75], [0.5 * s, 0.0, 0.0], false);
                k.b(0xc3ced6, [xm, 2.0 + FUS_DY, 0.92 * s], [0.13, 0.22, 0.13]);
                k.b(0x9ca3af, [xm, 1.88 + FUS_DY, 0.98 * s], [0.42, 0.04, 0.16]); // nawiew
            }
        }
        x += 1.24;
        seg += 1;
    }
    let (t0, t1) = (-29.5f32, 19.8f32);
    let mid = (t0 + t1) / 2.0;
    for s in [1.0f32, -1.0] {
        let z = 1.32 * s;
        k.b(0x6b7280, [mid, 2.15 + FUS_DY, z], [t1 - t0, 0.015, 0.3]); // dno korytka
        for dz in [0.15f32, -0.15] {
            k.b(0x6b7280, [mid, 2.19 + FUS_DY, z + dz], [t1 - t0, 0.08, 0.012]);
        }
        for (dz, d, col, lift) in [(-0.08f32, 0.06f32, 0xd1d5dbu32, 0.0f32), (0.0, 0.07, 0x4b5563, 0.0), (0.08, 0.05, 0xe5e7eb, 0.0), (0.03, 0.035, 0x3b82f6, 0.05)] {
            k.cyl(col, [mid, 2.19 + FUS_DY + lift, z + dz * s], Vec3::X, d, t1 - t0, false);
        }
        let mut x = t0 + 0.3;
        while x < t1 {
            k.b(0x9ca3af, [x, 2.27 + FUS_DY, z], [0.03, 0.26, 0.34]); // wspornik
            x += 1.24;
        }
    }
}

/// Odpoczynek załóg: pilotów nad wejściem za kokpitem (ze schodami od drzwi 1) i personelu nad tylną kabiną.
fn crew_rests(k: &mut K) {
    let room = |k: &mut K, x0: f32, x1: f32, yf: f32, yc: f32, bunks: &[f32]| {
        let xm = (x0 + x1) / 2.0;
        let h = yc - yf;
        k.b(0xc8c2b6, [xm, yf, 0.0], [x1 - x0, 0.06, 2.3]); // podłoga
        k.b(0xe8e3d8, [xm, yc, 0.0], [x1 - x0, 0.04, 2.3]); // sufit
        for x in [x0, x1] {
            k.b(0xe8e3d8, [x, yf + h / 2.0, 0.0], [0.04, h, 2.3]);
        }
        k.b(0xe8e3d8, [xm, yf + h / 2.0, 1.15], [x1 - x0, h, 0.04]); // ściana od burty (od strony patrzącego otwarte)
        for &bx in bunks {
            for z in [0.55f32, -0.55] {
                k.b(0x4f6b8a, [bx, yf + 0.1, z], [1.95, 0.12, 0.72]); // rama koi
                k.b(0xe2e8f0, [bx, yf + 0.19, z], [1.9, 0.07, 0.68]); // materac
                k.b(0xf8fafc, [bx - 0.78, yf + 0.26, z], [0.3, 0.08, 0.5]); // poduszka
                k.b(0x1e3a8a, [bx + 0.3, yf + 0.235, z], [1.2, 0.025, 0.7]); // koc
                k.b(0x475569, [bx + 0.9, yf + h / 2.0, z.signum() * 0.2], [0.22, h - 0.12, 0.05]); // zasłona
                k.e(0xfff2cc, [bx - 0.6, yc - 0.03, z], [0.1, 0.02, 0.1]); // lampka
            }
        }
    };
    room(k, -30.2, -27.4, 1.72 + FUS_DY, 2.52 + FUS_DY, &[-28.8]);
    room(k, CREW_REST_AFT[0], CREW_REST_AFT[1], 1.6 + FUS_DY, 2.38 + FUS_DY, &[15.2, 17.4]);
    // strome schody od drzwi 1 do przedziału pilotów
    let (xb, xt) = (-31.9f32, -30.3f32);
    let rest = 1.72 + FUS_DY;
    let (rise, run) = (rest - FLOOR, xt - xb);
    for i in 1..=11 {
        let f = i as f32 / 11.5;
        k.b(0x9ca3af, [xb + run * f, FLOOR + rise * f, 1.0], [0.2, 0.035, 0.55]); // stopnie
    }
    let len = run.hypot(rise);
    let ang = rise.atan2(run);
    for z in [0.71f32, 1.29] {
        k.r(0x6b7280, [(xb + xt) / 2.0, (FLOOR + rest) / 2.0, z], [len, 0.07, 0.04], [0.0, 0.0, ang], false);
    }
    k.r(0xd1d5db, [(xb + xt) / 2.0, (FLOOR + rest) / 2.0 + 0.7, 1.3], [len, 0.03, 0.03], [0.0, 0.0, ang], false); // poręcz
}

/// Przedział awioniki pod kokpitem: regały ze słupkami i półkami, moduły LRU z uchwytami i diodami,
/// kanały chłodzenia, pomost i drabinka do luku w spodzie.
fn avionics(k: &mut K) {
    let mut x = -30.1f32;
    while x <= -27.4 {
        for sg in [1.0f32, -1.0] {
            let z = 1.05 * sg;
            let face = z - 0.255 * sg;
            for dx in [-0.26f32, 0.26] {
                for dz in [-0.23f32, 0.23] {
                    k.b(0x9ca3af, [x + dx, -2.05, z + dz], [0.03, 0.9, 0.03]);
                }
            }
            for y in [-2.48f32, -2.18, -1.88] {
                k.b(0x6b7280, [x, y, z], [0.55, 0.02, 0.5]);
                for dx in [-0.13f32, 0.13] {
                    k.b(0x3f4752, [x + dx, y + 0.13, z], [0.24, 0.24, 0.44]);
                    k.b(0x9ca3af, [x + dx, y + 0.2, face - 0.012 * sg], [0.14, 0.02, 0.015]);
                    let led = if dx < 0.0 { 0x22c55e } else { 0xf59e0b };
                    k.e(led, [x + dx + 0.08, y + 0.06, face - 0.01 * sg], [0.025, 0.025, 0.01]);
                }
            }
            k.b(0xc3ced6, [x, -1.7, z - 0.1 * sg], [0.08, 0.12, 0.08]); // odgałęzienie chłodzenia
        }
        x += 0.65;
    }
    for sg in [1.0f32, -1.0] {
        k.cyl(0xc3ced6, [-28.75, -1.7, 0.85 * sg], Vec3::X, 0.16, 3.0, false); // kanał chłodzenia
    }
    k.b(0x4b5563, [-28.75, -2.5, 0.0], [3.0, 0.02, 1.05]); // pomost
    for i in 0..4 {
        k.b(0x9ca3af, [-27.15, -2.62 - i as f32 * 0.12, 0.0], [0.04, 0.02, 0.45]); // drabinka
    }
}
