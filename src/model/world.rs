//! Lotnisko i obsługa naziemna do cyklu „Od lądowania do lądowania”: terminal, wieża, hangar, światła pasa,
//! rękawy, holownik, samochody cateringowe, wozy z wodą i do toalet, kliny, pachołki, ludzie (siatka lotniska)
//! oraz podnośniki, drzwi ładowni, pociągi wózków i kontenery (siatka załadunku). Nawierzchnie i oznakowanie
//! rysuje shader płyty (`fs_ground`).

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Mat4, Quat, Vec3};

use super::a350::{self, GROUND as G};
use crate::cy::{self, St, CARGO_HW, CARGO_X, CARGO_Y, GATE, N_CAN, NOSE, TERM_V, TRAIN_N};
use crate::geom::{Mat, MeshBuilder, Piece};
use crate::story::sm;

const YEL: Mat = Mat::new(0xf4c20d, 0.45);
const WHITE: Mat = Mat::new(0xf1f3f5, 0.45);
const GREY: Mat = Mat::new(0xc3c9cf, 0.45);
const ROOF: Mat = Mat::new(0x8f979f, 0.3);
const DARK: Mat = Mat::new(0x374151, 0.3);
const BLACK: Mat = Mat::new(0x16191d, 0.2);
const TYRE: Mat = Mat::new(0x1b1e22, 0.12);
const PANE: Mat = Mat::new(0x24394c, 0.92);
const STEEL: Mat = Mat::metal(0xa4adb7, 0.6);
const RED: Mat = Mat::new(0xc8352b, 0.3);

/// Węzły siatki lotniska.
mod w {
    pub const APT: u32 = 0;
    pub const GATE: u32 = 1;
    /// Rękaw `i`: + segment wewnętrzny, zewnętrzny, kabina, wózek jezdny, słup, miech.
    pub const BRIDGE: [u32; 2] = [2, 8];
    pub const TUG: u32 = 14;
    pub const BAR: u32 = 15;
    /// Catering: + podwozie, skrzynia, nożyce.
    pub const CAT: [u32; 2] = [16, 19];
    /// Wozy serwisowe: + wóz, wąż.
    pub const SERV: [u32; 2] = [22, 24];
    pub const CHOCKS: u32 = 26;
    pub const CONES: u32 = 27;
    pub const CREW: [u32; 2] = [28, 29];
    pub const WALKER: u32 = 30;
    /// Pasażerowie: 6 przy drzwiach 1L i 6 przy 2L.
    pub const PAX: u32 = 31;
    pub const SOCK: u32 = 43;
    pub const COUNT: usize = 44;
}

/// Węzły siatki załadunku.
mod c {
    /// Podnośnik i otwór drzwi (stoją), drzwi, most, platforma, nożyce mostu i platformy – po jednym na ładownię.
    pub const FIX: u32 = 0;
    pub const DOOR: [u32; 2] = [1, 2];
    pub const DECK: [u32; 2] = [3, 4];
    pub const LIFT: [u32; 2] = [5, 6];
    pub const SC_F: [u32; 2] = [7, 8];
    pub const SC_R: [u32; 2] = [9, 10];
    /// Pociągi: 4 przednie i 3 tylne, każdy to ciągnik i 4 wózki.
    pub const TRAIN: [u32; 2] = [11, 31];
    pub const CAN: [u32; 2] = [46, 60];
    pub const COUNT: usize = 72;
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

struct B {
    m: MeshBuilder,
}

impl B {
    fn bx(&mut self, p: Vec3, size: Vec3, mat: Mat, n: u32) {
        self.m.add_all(&Piece::cuboid(p, size / 2.0), mat, n << 16);
    }
    fn tube(&mut self, a: Vec3, b: Vec3, r: f32, seg: usize, mat: Mat, n: u32) {
        self.m.add(&Piece::tube(a, b, r, seg), mat, n << 16);
    }
    /// Koło o osi poziomej `ax` (z kołpakiem).
    fn wheel(&mut self, p: Vec3, ax: Vec3, r: f32, wd: f32, n: u32) {
        self.m.add(&Piece::cylinder(p, ax, r, wd, 20), TYRE, n << 16);
        self.m.add(&Piece::cylinder(p, ax, r * 0.52, wd + 0.03, 14), STEEL, n << 16);
    }
    /// Pas ostrzegawczy z czarno-żółtych prostokątów wzdłuż osi `along`.
    fn hazard(&mut self, p: Vec3, along: Vec3, len: f32, h: f32, th: Vec3, n: u32) {
        let k = (len / 0.45).round().max(2.0) as usize;
        let d = len / k as f32;
        for i in 0..k {
            let q = p + along * ((i as f32 + 0.5) * d - len / 2.0);
            self.bx(q, along.abs() * d + Vec3::Y * h + th, if i % 2 == 0 { YEL } else { BLACK }, n);
        }
    }
}

/* ------------------------------------------------------------------ rękawy */

/// Rotunda rękawu przy terminalu, postój kabiny i miejsce przy drzwiach.
fn rotunda(i: usize) -> Vec3 {
    v(-44.5, G + 5.2, [10.0, 22.0][i])
}
fn dock(i: usize) -> Vec3 {
    let s = cy::sill(i, 1.0);
    v(s.x, s.y - 0.1, s.z + 1.55)
}
fn park(i: usize) -> Vec3 {
    let r = rotunda(i);
    v(r.x + 8.5, G + 4.6, r.z + 8.0 + i as f32 * 4.0)
}

/// Odcinek jednostkowy wzdłuż +z rozciągnięty między punktami a i b.
fn span_mat(a: Vec3, b: Vec3) -> Mat4 {
    let d = b - a;
    let f = d.normalize_or(Vec3::Z);
    let r = Vec3::Y.cross(f).normalize_or(Vec3::X);
    let u = f.cross(r);
    Mat4::from_cols((r).extend(0.0), u.extend(0.0), d.extend(0.0), a.extend(1.0))
}
/// Pręt jednostkowy (średnica rzeczywista) między punktami.
fn rod_mat(a: Vec3, b: Vec3) -> Mat4 {
    span_mat(a, b)
}

fn bridges(b: &mut B) {
    for i in 0..2 {
        let r = rotunda(i);
        let gn = w::GATE;
        b.tube(v(r.x, r.y - 0.3, r.z), v(r.x, r.y + 2.9, r.z), 2.4, 32, GREY, gn);
        b.tube(v(r.x, r.y + 1.05, r.z), v(r.x, r.y + 2.05, r.z), 2.43, 32, PANE, gn);
        b.tube(v(r.x, r.y + 2.9, r.z), v(r.x, r.y + 3.15, r.z), 2.7, 32, ROOF, gn);
        b.tube(v(r.x, G, r.z), v(r.x, r.y - 0.3, r.z), 0.6, 18, DARK, gn);
        // łącznik do fasady terminalu
        b.bx(v(r.x - 2.6, r.y + 1.3, r.z), v(2.4, 2.7, 2.8), GREY, gn);
        let n = w::BRIDGE[i];
        // segmenty tunelu: ściany, okna po bokach, dach
        for (k, (wd, h, mat)) in [(2.8f32, 2.7f32, GREY), (3.1, 3.0, Mat::new(0xd0d6dc, 0.45))].into_iter().enumerate() {
            let nk = n + k as u32;
            b.bx(v(0.0, 0.0, 0.5), v(wd, h, 1.0), mat, nk);
            for s in [-1.0f32, 1.0] {
                b.bx(v(s * wd / 2.0, 0.25, 0.5), v(0.03, h * 0.32, 0.96), PANE, nk);
                for f in 0..9 {
                    b.bx(v(s * (wd / 2.0 + 0.02), 0.0, 0.04 + f as f32 * 0.115), v(0.06, h, 0.008), ROOF, nk);
                }
            }
            b.bx(v(0.0, h / 2.0 + 0.04, 0.5), v(wd * 0.94, 0.08, 1.0), ROOF, nk);
        }
        // kabina z oknami, daszkiem i wnętrzem od strony drzwi
        let c = n + 2;
        let wall = Mat::new(0xdde2e7, 0.4);
        b.bx(v(0.0, -0.04, 1.1), v(3.6, 0.12, 3.0), DARK, c);
        b.bx(v(0.0, 2.6, 1.1), v(3.6, 0.3, 3.0), wall, c);
        for s in [-1.0f32, 1.0] {
            b.bx(v(s * 1.77, 0.4, 1.1), v(0.07, 0.8, 3.0), wall, c);
            b.bx(v(s * 1.77, 2.3, 1.1), v(0.07, 0.4, 3.0), wall, c);
            b.bx(v(s * 1.77, 1.45, 1.1), v(0.02, 1.35, 2.9), Mat::glass(0x9fb8c8), c);
            for z in [-0.37f32, 0.6, 1.6, 2.57] {
                b.bx(v(s * 1.77, 1.4, z), v(0.08, 1.5, 0.07), wall, c);
            }
        }
        b.bx(v(0.0, 2.85, 0.8), v(3.9, 0.18, 3.8), ROOF, c);
        b.bx(v(0.0, -0.05, 0.1), v(3.0, 0.12, 1.5), DARK, c);
        b.hazard(v(0.0, -0.05, -0.66), Vec3::X, 3.0, 0.14, v(0.0, 0.0, 0.05), c);
        // podpora: wózek jezdny i siłowniki
        let l = n + 3;
        b.bx(v(0.0, 0.55, 0.0), v(3.8, 0.45, 1.1), DARK, l);
        b.hazard(v(0.0, 0.55, 0.57), Vec3::X, 3.8, 0.28, v(0.0, 0.0, 0.03), l);
        b.hazard(v(0.0, 0.55, -0.57), Vec3::X, 3.8, 0.28, v(0.0, 0.0, 0.03), l);
        for x in [-1.5f32, 1.5] {
            for z in [-0.32f32, 0.32] {
                b.wheel(v(x, 0.5, z), Vec3::X, 0.5, 0.42, l);
            }
        }
        for x in [-0.6f32, 0.6] {
            b.tube(v(x, 0.8, 0.0), v(x, 3.6, 0.0), 0.1, 12, STEEL, l);
        }
        b.bx(v(0.0, 0.5, 0.0), v(0.5, 1.0, 0.5), Mat::new(0x5b636c, 0.4), n + 4);
        // miech: fałdy otwartej ramki (dwa boki i góra), dosuwa się do kadłuba
        for f in 0..5 {
            let k = if f % 2 == 0 { Mat::new(0x1b1e22, 0.1) } else { Mat::new(0x2c3138, 0.1) };
            let z = -0.07 - f as f32 * 0.14;
            let e = f as f32 * 0.02;
            for s in [-1.0f32, 1.0] {
                b.bx(v(s * (1.5 - e), 1.2, z), v(0.3, 2.5, 0.12), k, n + 5);
            }
            b.bx(v(0.0, 2.5 - e, z), v(3.2, 0.3, 0.12), k, n + 5);
        }
    }
}

/* ------------------------------------------------------------------ pojazdy i ludzie */

fn vehicles(b: &mut B) {
    // holownik: niski i ciężki, kabina z tyłu; początek układu – środek pojazdu na płycie, +x ku samolotowi
    let t = w::TUG;
    b.bx(v(0.0, 0.85, 0.0), v(7.2, 0.95, 3.4), YEL, t);
    b.bx(v(0.2, 1.36, 0.0), v(6.2, 0.1, 3.0), DARK, t);
    for x in [-2.5f32, 1.2] {
        b.bx(v(x, 1.95, 0.75), v(1.7, 1.1, 1.5), DARK, t);
        b.bx(v(x, 2.05, 0.75), v(1.74, 0.66, 1.54), PANE, t);
        b.bx(v(x, 2.55, 0.75), v(1.85, 0.1, 1.65), YEL, t);
    }
    b.hazard(v(3.62, 0.75, 0.0), Vec3::Z, 3.4, 0.4, v(0.05, 0.0, 0.0), t);
    b.hazard(v(-3.62, 0.75, 0.0), Vec3::Z, 3.4, 0.4, v(0.05, 0.0, 0.0), t);
    for x in [-2.4f32, 2.4] {
        for z in [-1.55f32, 1.55] {
            b.wheel(v(x, 0.6, z), Vec3::Z, 0.6, 0.5, t);
        }
    }
    b.m.add(&Piece::sphere(v(-2.5, 2.72, 0.75), 0.12, 8), Mat::emit(0xffa020), t << 16);
    // dyszel: pręt jednostkowy
    b.tube(v(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), 0.09, 12, Mat::new(0xe5e7eb, 0.5), w::BAR);

    // samochody cateringowe: +z ku samolotowi (prawa burta, z rośnie do kadłuba)
    for n in w::CAT {
        b.bx(v(0.0, 0.9, -1.6), v(2.3, 0.35, 9.0), DARK, n);
        b.bx(v(0.0, 1.85, -5.2), v(2.4, 1.8, 1.9), WHITE, n);
        b.bx(v(0.0, 2.2, -6.16), v(2.1, 0.8, 0.04), PANE, n);
        for s in [-1.0f32, 1.0] {
            b.bx(v(s * 1.21, 2.2, -5.3), v(0.03, 0.75, 1.2), PANE, n);
            // podpory hydrauliczne
            b.tube(v(s * 1.35, 0.05, -2.2), v(s * 1.35, 0.9, -2.2), 0.07, 10, STEEL, n);
            b.bx(v(s * 1.35, 0.04, -2.2), v(0.35, 0.08, 0.35), DARK, n);
        }
        for x in [-1.05f32, 1.05] {
            for z in [-5.0f32, 1.5] {
                b.wheel(v(x, 0.5, z), Vec3::X, 0.5, 0.35, n);
            }
        }
        // skrzynia z pasem i mostkiem do drzwi (początek – spód skrzyni)
        let k = n + 1;
        b.bx(v(0.0, 1.35, -0.7), v(2.5, 2.5, 6.2), Mat::new(0xf8fafc, 0.5), k);
        b.bx(v(0.0, 1.5, -0.7), v(2.53, 0.45, 6.23), Mat::new(0x0ea5e9, 0.5), k);
        b.bx(v(0.0, 0.02, 3.0), v(1.5, 0.1, 1.5), ROOF, k);
        for s in [-1.0f32, 1.0] {
            for z in [2.5f32, 3.6] {
                b.tube(v(s * 0.75, 0.05, z), v(s * 0.75, 1.05, z), 0.025, 6, STEEL, k);
            }
            b.tube(v(s * 0.75, 1.05, 2.4), v(s * 0.75, 1.05, 3.65), 0.025, 6, STEEL, k);
        }
        scissor(b, n + 2, -2.8, 1.4, 1.0);
    }

    // wozy do toalet i z wodą: kabina, zbiornik, wąż (pręt jednostkowy)
    for (j, col) in [0x2563ebu32, 0x7dd3fc].into_iter().enumerate() {
        let n = w::SERV[j];
        let m = Mat::new(col, 0.5);
        b.bx(v(0.0, 0.75, 0.0), v(4.8, 0.3, 1.8), DARK, n);
        b.bx(v(-1.6, 1.5, 0.0), v(1.4, 1.35, 1.75), WHITE, n);
        b.bx(v(-2.31, 1.75, 0.0), v(0.04, 0.6, 1.5), PANE, n);
        for s in [-1.0f32, 1.0] {
            b.bx(v(-1.65, 1.75, s * 0.88), v(1.0, 0.6, 0.03), PANE, n);
        }
        b.m.add(&Piece::cylinder(v(0.8, 1.55, 0.0), Vec3::X, 0.75, 2.8, 24), m, n << 16);
        for x in [-0.4f32, 0.8, 2.0] {
            b.m.add(&Piece::cylinder(v(x, 1.55, 0.0), Vec3::X, 0.765, 0.06, 24), STEEL, n << 16);
        }
        for x in [-1.6f32, 1.5] {
            for z in [-0.8f32, 0.8] {
                b.wheel(v(x, 0.4, z), Vec3::Z, 0.4, 0.26, n);
            }
        }
        b.tube(Vec3::ZERO, Vec3::Z, 0.06, 10, m, n + 1);
    }

    // kliny pod kołem przednim i skrajnymi osiami wózków głównych
    let cn = w::CHOCKS;
    let mut chock = |x: f32, z: f32, span: f32, len: f32| {
        for s in [-1.0f32, 1.0] {
            let prof = [(-0.16f32, 0.0f32), (0.17, 0.0), (0.03, 0.2), (-0.16, 0.2)];
            let ring = |dz: f32| prof.iter().map(|&(a, y)| v(x + s * (span - a), G + 0.01 + y, z + dz)).collect::<Vec<_>>();
            b.m.add(&Piece::loft(&[ring(-len / 2.0), ring(len / 2.0)], true), YEL, cn << 16);
            b.m.add_all(&Piece::cuboid(v(x + s * (span + 0.165), G + 0.1, z), v(0.005, 0.04, len * 0.45)), BLACK, cn << 16);
        }
    };
    let reach = |dx: f32, r: f32| dx + (r * r - (r - 0.2) * (r - 0.2)).sqrt() + 0.03;
    chock(NOSE, 0.0, reach(0.0, 0.53), 1.05);
    for s in [-1.0f32, 1.0] {
        chock(cy::MLG.0, s * cy::MLG.1, reach(1.0, 0.69), 1.7);
    }
    // pachołki: podstawa, stożek, odblaskowy pas
    let e = a350::engine_origin();
    for (x, z) in [(e.x - 3.6, e.z), (e.x - 3.6, -e.z), (9.0, 33.5), (9.0, -33.5), (38.5, 0.0), (NOSE - 8.5, 1.5)] {
        let n = w::CONES;
        let o = Mat::new(0xf25c05, 0.3);
        b.bx(v(x, G + 0.02, z), v(0.45, 0.04, 0.45), BLACK, n);
        let ring = |y: f32, r: f32| (0..16).map(|k| { let a = k as f32 / 16.0 * TAU; v(x + r * a.cos(), G + y, z + r * a.sin()) }).collect::<Vec<_>>();
        b.m.add(&Piece::loft(&[ring(0.04, 0.17), ring(0.32, 0.11)], true), o, n << 16);
        b.m.add(&Piece::loft(&[ring(0.32, 0.112), ring(0.5, 0.078)], true), WHITE, n << 16);
        b.m.add(&Piece::loft(&[ring(0.5, 0.075), ring(0.75, 0.03)], true), o, n << 16);
    }

    // ludzie: obsługa w kamizelkach i pilot na obchodzie, pasażerowie w rękawach
    person(b, w::CREW[0], Mat::new(0xf97316, 0.2), true);
    person(b, w::CREW[1], Mat::new(0xd9f21a, 0.2), true);
    person(b, w::WALKER, Mat::new(0xf8fafc, 0.2), true);
    let cols = [0x2563ebu32, 0xdc2626, 0x16a34a, 0x9333ea, 0xea580c, 0x0891b2];
    for k in 0..12 {
        person(b, w::PAX + k, Mat::new(cols[k as usize % 6], 0.15), false);
    }
}

/// Człowiek (stopy w początku układu, twarzą do +x).
fn person(b: &mut B, n: u32, coat: Mat, vest: bool) {
    let trousers = Mat::new(0x27303c, 0.15);
    let skin = Mat::new(0xd7a77f, 0.25);
    for s in [-1.0f32, 1.0] {
        b.tube(v(0.0, 0.08, s * 0.1), v(0.0, 0.85, s * 0.09), 0.08, 10, trousers, n);
        b.bx(v(0.05, 0.05, s * 0.1), v(0.26, 0.1, 0.1), BLACK, n);
        b.tube(v(0.0, 1.4, s * 0.22), v(0.04, 0.92, s * 0.27), 0.05, 8, coat, n);
        b.m.add(&Piece::sphere(v(0.04, 0.87, s * 0.27), 0.05, 6), skin, n << 16);
    }
    let ring = |y: f32, a: f32, c: f32| (0..14).map(|k| { let t = k as f32 / 14.0 * TAU; v(a * t.cos(), y, c * t.sin()) }).collect::<Vec<_>>();
    b.m.add(&Piece::loft(&[ring(0.82, 0.12, 0.17), ring(1.1, 0.12, 0.17), ring(1.38, 0.13, 0.22), ring(1.5, 0.07, 0.1)], true), coat, n << 16);
    if vest {
        b.m.add(&Piece::loft(&[ring(1.02, 0.128, 0.18), ring(1.08, 0.128, 0.182)], false), Mat::new(0xe5e7eb, 0.8), n << 16);
    }
    b.tube(v(0.0, 1.48, 0.0), v(0.0, 1.58, 0.0), 0.05, 8, skin, n);
    b.m.add(&Piece::sphere(v(0.0, 1.68, 0.0), 0.12, 10), skin, n << 16);
    b.m.add(&Piece::sphere(v(-0.02, 1.715, 0.0), 0.122, 10), Mat::new(0x3b2a1e, 0.2), n << 16);
}

/// Nożyce o wysokości 1 (skalowane w pionie węzłem): środek z, połowa długości, połowa rozstawu.
fn scissor(b: &mut B, n: u32, z: f32, half: f32, hw: f32) {
    for s in [-1.0f32, 1.0] {
        for k in 0..2 {
            let (y0, y1) = (k as f32 * 0.5, (k + 1) as f32 * 0.5);
            for (a, c) in [(-1.0f32, 1.0f32), (1.0, -1.0)] {
                let (p, q) = (v(s * hw, y0, z + a * half), v(s * hw, y1, z + c * half));
                // belka o stałej grubości w pionie – po skali nadal wygląda jak płaskownik
                let d = v(0.04, 0.0, 0.0);
                let h = v(0.0, 0.035, 0.0);
                let ring = |o: Vec3| vec![o - d - h, o + d - h, o + d + h, o - d + h];
                b.m.add(&Piece::loft(&[ring(p), ring(q)], true), STEEL, n << 16);
            }
        }
    }
}

/* ------------------------------------------------------------------ lotnisko */

fn airport(b: &mut B) {
    let a = w::APT;
    // terminal: parter, dwie przeszklone kondygnacje, dach z okapem, słupy, urządzenia na dachu
    let (u0, u1, d) = (1420.0f32, 1800.0f32, 26.0f32);
    let (uc, len) = ((u0 + u1) / 2.0, u1 - u0);
    b.bx(v(-uc, 2.25, TERM_V - d / 2.0), v(len, 4.5, d), Mat::new(0xa7adb4, 0.2), a);
    b.bx(v(-uc, 10.0, TERM_V - d / 2.0 - 1.0), v(len, 11.0, d - 2.0), Mat::new(0x31485c, 0.85), a);
    let n = (len / 4.0) as usize;
    for k in 0..=n {
        let x = -(u0 + k as f32 * 4.0);
        b.bx(v(x, 10.0, TERM_V - 0.95), v(0.14, 11.0, 0.2), Mat::new(0xe2e5e9, 0.4), a);
    }
    for y in [4.6f32, 8.2, 11.8, 15.4] {
        b.bx(v(-uc, y, TERM_V - 0.9), v(len, if y == 8.2 || y == 11.8 { 0.5 } else { 0.25 }, 0.25), Mat::new(0xe2e5e9, 0.4), a);
    }
    b.bx(v(-uc, 15.95, TERM_V - d / 2.0 + 1.5), v(len + 6.0, 0.9, d + 3.0), Mat::new(0xe2e5e9, 0.35), a);
    for k in 0..=(len / 24.0) as usize {
        let x = -(u0 + k as f32 * 24.0);
        b.tube(v(x, 0.0, TERM_V + 1.2), v(x, 15.5, TERM_V + 1.2), 0.35, 14, Mat::new(0xd5d9de, 0.35), a);
        // bramy i okna parteru
        b.bx(v(x - 8.0, 1.7, TERM_V + 0.02), v(6.0, 3.4, 0.06), Mat::new(0x6b7683, 0.3), a);
        b.bx(v(x - 16.0, 2.4, TERM_V + 0.02), v(5.0, 1.2, 0.06), PANE, a);
    }
    for f in [0.15f32, 0.35, 0.6, 0.82] {
        b.bx(v(-(u0 + f * len), 17.4, TERM_V - d / 2.0 - 2.0), v(14.0, 2.0, 6.0), Mat::new(0x9aa1a9, 0.2), a);
    }
    // tablica dokowania na fasadzie przy stanowisku (napis rysuje nakładka)
    let bx = -GATE.0;
    b.bx(v(bx, 11.0, TERM_V + 0.1), v(3.6, 2.4, 0.5), BLACK, a);
    b.bx(v(bx, 11.0, TERM_V + 0.36), v(3.3, 2.1, 0.02), Mat::new(0x05070a, 0.3), a);
    for s in [-1.0f32, 1.0] {
        b.tube(v(bx + s * 1.2, 11.0, TERM_V - 0.9), v(bx + s * 1.2, 11.0, TERM_V), 0.08, 8, STEEL, a);
    }
    // wieża kontroli lotów
    let (tu, tv) = (1250.0f32, -400.0f32);
    let cyl = |y0: f32, y1: f32, r0: f32, r1: f32, seg: usize| {
        let ring = |y: f32, r: f32| (0..seg).map(|k| { let t = k as f32 / seg as f32 * TAU; v(-tu + r * t.cos(), y, tv + r * t.sin()) }).collect::<Vec<_>>();
        Piece::loft(&[ring(y0, r0), ring(y1, r1)], true)
    };
    b.bx(v(-tu, 3.0, tv), v(16.0, 6.0, 16.0), Mat::new(0xa7adb4, 0.2), a);
    b.m.add(&cyl(3.0, 45.0, 4.0, 3.2, 20), Mat::new(0xd5d9de, 0.25), a << 16);
    b.m.add(&cyl(44.5, 46.5, 4.5, 6.5, 8), GREY, a << 16);
    b.m.add(&cyl(46.5, 50.5, 6.5, 7.0, 8), Mat::new(0x3f6180, 0.9), a << 16);
    b.m.add(&cyl(50.5, 51.5, 7.8, 7.8, 8), Mat::new(0xe2e5e9, 0.3), a << 16);
    for s in [-2.0f32, 2.0] {
        b.tube(v(-tu + s, 51.5, tv), v(-tu + s, 56.5, tv), 0.08, 6, STEEL, a);
    }
    // hangar z łukowym dachem i wrotami
    let (hu, hv) = (2250.0f32, -420.0f32);
    b.bx(v(-hu, 9.0, hv), v(96.0, 18.0, 70.0), Mat::new(0xc9ced4, 0.2), a);
    let arch = |x: f32| (0..=24).map(|k| { let t = PI * k as f32 / 24.0; v(x, 18.0 + 9.0 * t.sin(), hv - 36.0 * t.cos()) }).collect::<Vec<_>>();
    b.m.add(&Piece::loft(&[arch(-hu - 49.0), arch(-hu + 49.0)], true), Mat::new(0xb4bac1, 0.35), a << 16);
    for x in [-36.0f32, -12.0, 12.0, 36.0] {
        b.bx(v(-hu + x, 8.2, hv + 35.1), v(23.4, 16.4, 0.2), Mat::new(0x8e959d, 0.35), a);
    }
    // cargo, magazyn, skład paliwa
    b.bx(v(-1120.0, 7.0, -360.0), v(120.0, 14.0, 40.0), Mat::new(0xb7a88f, 0.15), a);
    b.bx(v(-2000.0, 4.0, -340.0), v(60.0, 8.0, 26.0), Mat::new(0x9aa5b1, 0.2), a);
    for i in 0..3 {
        let x = -(2450.0 + i as f32 * 34.0);
        b.tube(v(x, 0.0, -520.0), v(x, 14.0, -520.0), 14.0, 36, Mat::new(0xeef1f4, 0.35), a);
    }
    // maszty oświetlenia płyty
    for u in [1500.0f32, 1600.0, 1700.0, 1780.0] {
        let x = -u;
        b.tube(v(x, 0.0, TERM_V + 4.0), v(x, 26.0, TERM_V + 4.0), 0.28, 10, Mat::new(0x5b636c, 0.3), a);
        b.bx(v(x, 26.2, TERM_V + 4.0), v(3.4, 0.5, 1.2), DARK, a);
    }
    // światła krawędzi pasa, progi, światła podejścia, PAPI
    let warm = Mat::emit(0xffe9b8);
    let lamp = |b: &mut B, u: f32, vv: f32, y: f32, m: Mat| b.bx(v(-u, y, vv), v(0.28, 0.3, 0.28), m, a);
    for k in 0..=50 {
        for s in [-1.0f32, 1.0] {
            lamp(b, k as f32 * 60.0, s * 24.0, 0.2, warm);
        }
    }
    for k in 0..15 {
        let z = -21.0 + k as f32 * 3.0;
        lamp(b, -1.5, z, 0.15, Mat::emit(0x3dff7a));
        lamp(b, 3001.5, z, 0.15, Mat::emit(0xff3a30));
    }
    for k in 1..=30 {
        let u = -30.0 * k as f32;
        let y = 0.3 + k as f32 * 0.05;
        let wd = if k == 10 { 5 } else { 2 };
        for j in -wd..=wd {
            let z = j as f32 * if k == 10 { 3.0 } else { 1.0 };
            lamp(b, u, z, y, warm);
            if k % 2 == 0 {
                b.tube(v(-u, 0.0, z), v(-u, y, z), 0.04, 5, YEL, a);
            }
        }
    }
    for k in 0..4 {
        let z = 22.5 + 15.0 + k as f32 * 9.0;
        b.bx(v(-400.0, 0.7, z), v(1.2, 0.5, 1.6), Mat::new(0xe07a1a, 0.3), a);
        b.bx(v(-399.35, 0.7, z), v(0.05, 0.32, 1.3), Mat::emit(if k < 2 { 0xffffff } else { 0xff3020 }), a);
        for s in [-0.6f32, 0.6] {
            b.tube(v(-400.0, 0.0, z + s), v(-400.0, 0.5, z + s), 0.05, 6, STEEL, a);
        }
    }
    // czerwona poprzeczka zatrzymania przed pasem i tablice
    for k in 0..8 {
        b.bx(v(-(cy::A1_U - 10.5 + k as f32 * 3.0), 0.04, cy::HOLD_V + 0.6), v(0.3, 0.08, 0.3), Mat::emit(0xff2a20), a);
    }
    for s in [-1.0f32, 1.0] {
        let x = -(cy::A1_U + s * 18.0);
        b.bx(v(x, 0.95, cy::HOLD_V), v(3.0, 1.1, 0.3), BLACK, a);
        b.bx(v(x, 0.95, cy::HOLD_V - 0.16), v(2.85, 0.95, 0.02), RED, a);
        for q in [-1.0f32, 1.0] {
            b.bx(v(x + q, 0.2, cy::HOLD_V), v(0.12, 0.4, 0.12), STEEL, a);
        }
    }
    // maszt rękawa wiatrowego
    b.tube(v(-260.0, 0.0, 92.0), v(-260.0, 6.0, 92.0), 0.08, 8, WHITE, a);
    for i in 0..5 {
        let r = |k: usize| 0.45 - k as f32 * 0.06;
        let ring = |x: f32, r: f32| (0..16).map(|k| { let t = k as f32 / 16.0 * TAU; v(x, r * t.cos(), r * t.sin()) }).collect::<Vec<_>>();
        let x = 0.1 + i as f32 * 0.7;
        b.m.add(&Piece::loft(&[ring(x, r(i)), ring(x + 0.7, r(i + 1))], false), if i % 2 == 0 { Mat::new(0xf97316, 0.2) } else { WHITE }, w::SOCK << 16);
    }
    // las na horyzoncie: niskie, nierówne kępy
    let mut k = 21u32;
    let mut rnd = || {
        k = k.wrapping_mul(1103515245).wrapping_add(12345) & 0x7fff_ffff;
        k as f32 / 0x7fff_ffff as f32
    };
    for i in 0..520 {
        let u = -900.0 + i as f32 * 9.6;
        for (z, s) in [(340.0f32, 1.0f32), (-640.0, -1.0)] {
            let (h, r) = (7.0 + rnd() * 8.0, 5.0 + rnd() * 4.0);
            let c = v(-u + rnd() * 6.0, h * 0.45, z + s * rnd() * 45.0);
            let g = Piece::sphere(Vec3::ZERO, 1.0, 5).transformed(|p| c + p * v(r, h * 0.6, r));
            let shade = (rnd() * 18.0) as u32;
            b.m.add(&g, Mat::new(((0x2c + shade) << 16) | ((0x46 + shade) << 8) | (0x26 + shade / 2), 0.05), a << 16);
        }
    }
}

/* ------------------------------------------------------------------ załadunek */

fn cargo(b: &mut B) {
    for h in 0..2 {
        let xd = CARGO_X[h];
        // ciemny otwór w burcie i drzwi (skorupa z wręgami od środka)
        let (y0, y1) = CARGO_Y;
        let r = v(1.0, 1.0, -1.0);
        let us: Vec<f32> = (0..=10).map(|i| xd - CARGO_HW + 2.0 * CARGO_HW * i as f32 / 10.0).collect();
        let vs: Vec<f32> = (0..=14).map(|i| y0 + (y1 - y0) * i as f32 / 14.0).collect();
        let skin = |o: f32| Piece::grid(&us, &vs, |x, y| a350::side_pt(x, y, o) * r, None).flipped();
        b.m.add(&skin(0.006), Mat::new(0x0c0e12, 0.1), c::FIX << 16);
        let dn = c::DOOR[h] << 16;
        b.m.add(&skin(0.012), Mat::new(0xe6e9ed, 0.6), dn);
        b.m.add(&skin(-0.13), Mat::new(0xb7c0b4, 0.3), dn);
        for k in 0..6 {
            let x = xd - CARGO_HW + 0.05 + k as f32 * (2.0 * CARGO_HW - 0.1) / 5.0;
            let rib = Piece::grid(&vs, &[0.0, 1.0], |y, q| a350::side_pt(x, y, lin(0.01, -0.2, q)) * r, None);
            b.m.add(&rib, Mat::new(0x93a08f, 0.3), dn);
        }
        for y in [y0, y1] {
            let edge = Piece::grid(&us, &[0.0, 1.0], |x, q| a350::side_pt(x, y, lin(0.012, -0.13, q)) * r, None);
            b.m.add(&edge, Mat::new(0x93a08f, 0.3), dn);
        }
        // podnośnik: rama, koła, kabina operatora, silnik
        let n = c::FIX;
        let (z0, z1) = (-3.3f32, -8.0f32);
        let zc = (z0 + z1) / 2.0;
        for s in [-1.0f32, 1.0] {
            b.bx(v(xd + s * 1.1, G + 0.36, zc), v(0.2, 0.24, z0 - z1), YEL, n);
            for z in [-3.9f32, -7.35] {
                b.wheel(v(xd + s * 1.28, G + 0.3, z), Vec3::X, 0.3, 0.24, n);
            }
            for z in [z0 - 0.1, z1 + 0.1] {
                b.tube(v(xd + s * 1.4, G + 0.05, z), v(xd + s * 1.4, G + 0.55, z), 0.06, 10, STEEL, n);
                b.bx(v(xd + s * 1.4, G + 0.03, z), v(0.26, 0.06, 0.26), DARK, n);
            }
        }
        b.bx(v(xd, G + 0.29, zc), v(2.0, 0.1, z0 - z1 - 0.1), DARK, n);
        for z in [z0, z1] {
            b.hazard(v(xd, G + 0.36, z), Vec3::X, 2.4, 0.24, v(0.0, 0.0, 0.06), n);
        }
        b.bx(v(xd + 1.72, G + 0.75, -6.2), v(0.6, 0.8, 1.9), YEL, n);
        b.bx(v(xd + 2.03, G + 0.8, -6.2), v(0.02, 0.45, 1.5), DARK, n);
        // most do progu (z rolkami i barierkami) i tylna platforma – początek układu na pokładzie
        for (nd, zm, l) in [(c::DECK[h], -4.6f32, 2.5f32), (c::LIFT[h], cy::LZ, 2.0)] {
            b.bx(v(xd, -0.1, zm), v(2.3, 0.14, l), YEL, nd);
            b.bx(v(xd, -0.025, zm), v(2.1, 0.03, l - 0.05), DARK, nd);
            let k = (l / 0.25) as usize;
            for i in 0..k {
                let z = zm - l / 2.0 + (i as f32 + 0.5) * l / k as f32;
                b.tube(v(xd - 0.95, -0.01, z), v(xd + 0.95, -0.01, z), 0.03, 8, STEEL, nd);
            }
            for s in [-1.0f32, 1.0] {
                for q in [-0.45f32, 0.0, 0.45] {
                    b.tube(v(xd + s * 1.12, -0.05, zm + q * l), v(xd + s * 1.12, 1.0, zm + q * l), 0.022, 6, YEL, nd);
                }
                for y in [0.5f32, 1.0] {
                    b.tube(v(xd + s * 1.12, y, zm - 0.47 * l), v(xd + s * 1.12, y, zm + 0.47 * l), 0.022, 6, YEL, nd);
                }
            }
        }
        // stanowisko operatora przy moście
        b.bx(v(xd + 1.5, -0.08, -4.6), v(0.7, 0.1, 1.1), DARK, c::DECK[h]);
        b.bx(v(xd + 1.6, 0.55, -4.9), v(0.35, 1.1, 0.3), DARK, c::DECK[h]);
        for (nd, zm, hf) in [(c::SC_F[h], -4.6f32, 1.0f32), (c::SC_R[h], cy::LZ, 0.85)] {
            let k = b.m.verts.len();
            scissor(b, nd, zm, hf, 0.85);
            for q in &mut b.m.verts[k..] {
                q.pos[0] += xd;
            }
        }
        // pociągi: ciągnik i wózki (przód w +x)
        for m in 0..if h == 0 { 4 } else { 3 } {
            let t = c::TRAIN[h] + m * 5;
            b.bx(v(0.0, 0.62, 0.0), v(2.6, 0.5, 1.25), WHITE, t);
            b.bx(v(0.85, 0.95, 0.0), v(0.85, 0.35, 1.15), Mat::new(0x1d4ed8, 0.4), t);
            b.bx(v(-0.35, 0.95, 0.0), v(0.5, 0.2, 0.95), BLACK, t);
            b.bx(v(-0.6, 1.2, 0.0), v(0.12, 0.6, 0.95), BLACK, t);
            for x in [-0.95f32, 0.35] {
                for z in [-0.58f32, 0.58] {
                    b.bx(v(x, 1.45, z), v(0.05, 1.3, 0.05), DARK, t);
                }
            }
            b.bx(v(-0.3, 2.1, 0.0), v(1.55, 0.06, 1.35), WHITE, t);
            b.m.add(&Piece::sphere(v(-0.3, 2.2, 0.0), 0.08, 6), Mat::emit(0xffa020), t << 16);
            for x in [-0.85f32, 0.85] {
                for z in [-0.6f32, 0.6] {
                    b.wheel(v(x, 0.32, z), Vec3::Z, 0.32, 0.22, t);
                }
            }
            for k in 1..=TRAIN_N as u32 {
                let n = t + k;
                b.bx(v(0.0, 0.5, 0.0), v(1.7, 0.14, 2.1), Mat::new(0x6b7480, 0.35), n);
                for i in 0..6 {
                    let x = -0.7 + i as f32 * 0.28;
                    b.tube(v(x, 0.59, -0.95), v(x, 0.59, 0.95), 0.025, 6, STEEL, n);
                }
                b.tube(v(0.8, 0.42, 0.0), v(1.7, 0.4, 0.0), 0.04, 6, DARK, n);
                for x in [-0.55f32, 0.55] {
                    for z in [-0.8f32, 0.8] {
                        b.wheel(v(x, 0.22, z), Vec3::Z, 0.22, 0.14, n);
                    }
                }
            }
        }
        // kontenery LD3: skos od strony burty, żebra ścian, plandeka z przodu
        for j in 0..N_CAN[h] {
            let n = c::CAN[h] + j as u32;
            let s = cy::can_side(h, j);
            let prof = [(-0.78f32, 0.02f32), (0.5, 0.02), (0.8, 0.5), (0.8, 1.6), (-0.78, 1.6)];
            let ring = |x: f32| prof.iter().map(|&(z, y)| v(x, y, s * z)).collect::<Vec<_>>();
            let shell = Piece::loft(&[ring(-0.75), ring(0.75)], true);
            let shell = if s < 0.0 { shell.flipped() } else { shell };
            let tint = [0xc5ccd3u32, 0xb4bdc6, 0xd3d7db][j % 3];
            b.m.add(&shell, Mat::metal(tint, 0.4), n << 16);
            for x in [-0.5f32, -0.25, 0.0, 0.25, 0.5] {
                b.bx(v(x, 0.82, -s * 0.79), v(0.04, 1.5, 0.03), STEEL, n);
            }
            for x in [-0.76f32, 0.76] {
                b.bx(v(x, 0.9, -s * 0.1), v(0.02, 1.15, 1.2), Mat::new([0x1d4ed8, 0x2563eb, 0x475569][j % 3], 0.2), n);
            }
        }
    }
}

fn lin(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

/// Siatki: lotnisko z obsługą i załadunek.
pub fn build() -> [MeshBuilder; 2] {
    let mut a = B { m: MeshBuilder::default() };
    airport(&mut a);
    bridges(&mut a);
    vehicles(&mut a);
    let mut k = B { m: MeshBuilder::default() };
    cargo(&mut k);
    [a.m, k.m]
}

/* ------------------------------------------------------------------ położenia */

const HIDE: Mat4 = Mat4::ZERO;

fn at(p: Vec3, yaw: f32) -> Mat4 {
    Mat4::from_translation(p) * Mat4::from_rotation_y(yaw)
}

/// Węzły lotniska z obsługą; `time` – do chodu ludzi i rękawa wiatrowego.
pub fn pose(st: &St, time: f32) -> Vec<Mat4> {
    let mut o = vec![HIDE; w::COUNT];
    let apt = cy::airport_mat(st);
    let gate = cy::gate_mat(st);
    let mut set = |n: u32, m: Mat4| o[n as usize] = m;
    let ap = apt * Mat4::from_translation(Vec3::Y * G);
    set(w::APT, ap);
    set(w::GATE, gate);
    set(w::SOCK, ap * at(v(-260.0, 5.9, 92.0), 0.6 + (time * 0.7).sin() * 0.12) * Mat4::from_rotation_z(-0.12));
    // rękawy
    for i in 0..2 {
        let k = sm(st.bridge[i]);
        let n = w::BRIDGE[i];
        let cab = park(i).lerp(dock(i), k);
        let r = rotunda(i);
        let back = cab + v(0.0, 1.3, 2.3);
        let root = v(r.x, r.y + 1.3, r.z) + (back - r).with_y(0.0).normalize() * 2.1;
        let mid = root.lerp(back, 0.56);
        set(n, gate * span_mat(root, mid));
        set(n + 1, gate * span_mat(root.lerp(back, 0.42), back));
        set(n + 2, gate * at(cab, lin(0.5, 0.0, k)));
        let lp = mid.lerp(back, 0.55);
        let yaw = (back.x - root.x).atan2(back.z - root.z);
        set(n + 3, gate * at(v(lp.x, G, lp.z), yaw));
        let hc = lp.y - 1.5 - G - 0.8;
        set(n + 4, gate * at(v(lp.x, G + 0.8, lp.z), yaw) * Mat4::from_scale(v(1.0, hc, 1.0)));
        let bel = 0.35 + 0.65 * ((k - 0.88) * 9.0).clamp(0.0, 1.0);
        set(n + 5, gate * at(cab, lin(0.5, 0.0, k)) * Mat4::from_translation(v(0.0, 0.0, -0.4)) * Mat4::from_scale(v(1.0, 1.0, bel)));
    }
    // holownik jedzie z samolotem (układ samolotu)
    if st.tug > 0.001 {
        let hook = v(NOSE - 0.7, G + 0.5, 0.0);
        let e = sm(st.tug);
        let len = 5.2f32;
        let (c, s) = (st.steer.cos(), st.steer.sin());
        let near = v(hook.x - c * (len + 3.6), G, s * (len + 3.6));
        let far = v(NOSE - 12.0, G, -46.0);
        // podjazd z boku: najpierw wzdłuż płyty, potem ustawienie w osi samolotu
        let ctl = v(near.x - 1.5, G, -20.0);
        let p = far * (1.0 - e) * (1.0 - e) + ctl * 2.0 * e * (1.0 - e) + near * e * e;
        let t = (ctl - far) * (1.0 - e) + (near - ctl) * e;
        let yaw = lin((-t.z).atan2(t.x.abs().max(0.2)), st.steer, sm((e - 0.75) * 4.0));
        set(w::TUG, at(p, if e >= 1.0 { st.steer } else { yaw.clamp(-FRAC_PI_2, FRAC_PI_2) }));
        if st.towbar {
            set(w::BAR, rod_mat(v(near.x + c * 3.6, G + 0.6, near.z - s * 3.6), hook));
        }
    }
    // catering: dojazd w pierwszej połowie, skrzynia w górę w drugiej
    for (j, d) in [0usize, 3].into_iter().enumerate() {
        let k = st.catering[j];
        if k <= 0.001 {
            continue;
        }
        let s = cy::sill(d, -1.0);
        let (drv, up) = (sm(k * 2.0), sm(k * 2.0 - 1.0));
        let p = gate * Mat4::from_translation(v(s.x, G, lin(s.z - 44.0, s.z - 4.3, drv)));
        let lift = (s.y - G - 1.2) * up;
        set(w::CAT[j], p);
        set(w::CAT[j] + 1, p * Mat4::from_translation(Vec3::Y * (1.2 + lift)));
        set(w::CAT[j] + 2, p * Mat4::from_translation(Vec3::Y * 1.05) * Mat4::from_scale(v(1.0, 0.12 + lift, 1.0)));
    }
    // wozy serwisowe i węże
    let water_port = {
        let mut q = cy::belly_port(crate::model::cabin::WATER_X + 0.8);
        q.z = -q.z;
        q
    };
    for (j, (k, stop, port)) in [(st.lav, cy::LAV, cy::belly_port(crate::model::cabin::WASTE_X + 0.7)), (st.water, cy::WATER, water_port)].into_iter().enumerate() {
        if k <= 0.001 {
            continue;
        }
        let e = sm(k * 1.6);
        // wóz do toalet podjeżdża od ogona z prawej, wóz z wodą od skrzydła z lewej (tyłem do samolotu ma wąż)
        let side = if j == 0 { 1.0 } else { -1.0 };
        let zs = stop.z.signum();
        let p = stop + v(side * 26.0, 0.0, 22.0 * zs) * (1.0 - e);
        set(w::SERV[j], gate * at(p, if j == 0 { 0.0 } else { PI } + (1.0 - e) * 0.5 * side * -zs));
        if k > 0.75 {
            set(w::SERV[j] + 1, gate * rod_mat(stop + v(if j == 0 { 0.0 } else { -0.6 }, 1.6, -0.72 * zs), port));
        }
    }
    if st.chocks > 0.5 {
        set(w::CHOCKS, gate);
    }
    if st.cones > 0.5 {
        set(w::CONES, gate);
    }
    // ludzie; przy wypychaniu mechanik idzie obok samolotu
    let walk_bob = |m: bool| if m { (time * 9.0).sin().abs() * 0.05 } else { 0.0 };
    let frame = if st.tug > 0.0 && st.chocks < 0.5 { Mat4::from_translation(Vec3::ZERO) } else { gate };
    for (j, q) in st.crew.iter().enumerate() {
        if let Some([x, z]) = q {
            set(w::CREW[j], frame * at(v(*x, G, *z), if *x < NOSE { 0.0 } else { (*z).signum() * FRAC_PI_2 }));
        }
    }
    if let Some(t) = st.walk {
        let (p, yaw, moving) = cy::walk_pos(t);
        set(w::WALKER, gate * at(v(p[0], G + walk_bob(moving), p[1]), yaw));
    }
    if st.flow != 0.0 {
        for d in 0..2 {
            let s = cy::sill(d, 1.0);
            for j in 0..6 {
                let ph = (time * 0.22 + j as f32 / 6.0 + d as f32 * 0.37).fract();
                let k = if st.flow > 0.0 { ph } else { 1.0 - ph };
                let side = if j % 2 == 0 { 0.22 } else { -0.22 };
                let p = v(s.x + side, s.y + 0.03 + walk_bob(true), s.z - 0.9 + k * 3.2);
                set(w::PAX + (d * 6 + j) as u32, gate * at(p, if st.flow > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 }));
            }
        }
    }
    o
}

/// Węzły załadunku (pusto, gdy nie ma podnośników).
pub fn pose_cargo(st: &St) -> Option<Vec<Mat4>> {
    pose_cargo_keep(st, false)
}

/// Węzły załadunku; `keep` – załadowane kontenery zostają widoczne na swoich miejscach w ładowniach
/// (moduł kadłuba: ładownie samolotu są wtedy puste, w scenie lotniska – pełne).
pub fn pose_cargo_keep(st: &St, keep: bool) -> Option<Vec<Mat4>> {
    let t = st.cargo?;
    let gate = cy::gate_mat(st);
    let mut o = vec![HIDE; c::COUNT];
    o[c::FIX as usize] = gate;
    for h in 0..2 {
        let xd = CARGO_X[h];
        let hinge = a350::side_pt(xd, CARGO_Y.1, 0.0) * v(1.0, 1.0, -1.0);
        let a = 2.05 * cy::cargo_door(t);
        o[c::DOOR[h] as usize] = gate * Mat4::from_translation(hinge) * Mat4::from_quat(Quat::from_rotation_x(a)) * Mat4::from_translation(-hinge);
        let (yb, yl) = (cy::bridge_y(t), cy::lift_y(h, t, st.unload));
        o[c::DECK[h] as usize] = gate * Mat4::from_translation(Vec3::Y * yb);
        o[c::LIFT[h] as usize] = gate * Mat4::from_translation(Vec3::Y * yl);
        let base = G + 0.36;
        for (n, y) in [(c::SC_F[h], yb), (c::SC_R[h], yl)] {
            o[n as usize] = gate * Mat4::from_translation(Vec3::Y * base) * Mat4::from_scale(v(1.0, (y - 0.17 - base).max(0.05), 1.0));
        }
        for m in 0..if h == 0 { 4usize } else { 3 } {
            let Some(s) = cy::train_lead(h, m, t) else { continue };
            for k in 0..=TRAIN_N {
                let q = if k == 0 { s + cy::TUG_D } else { s - (k - 1) as f32 * cy::DOLLY_P };
                if let Some((x, z, yaw)) = cy::train_at(h, q) {
                    o[c::TRAIN[h] as usize + m * 5 + k] = gate * at(v(x, G, z), yaw);
                }
            }
        }
        for j in 0..N_CAN[h] {
            if let Some((p, yaw)) = cy::can_pose(h, j, t, st.unload) {
                o[c::CAN[h] as usize + j] = gate * at(p, yaw);
            } else if keep && !st.unload && cy::stowed(h, j, t) {
                o[c::CAN[h] as usize + j] = gate * at(cy::stow_pos(h, j), 0.0);
            }
        }
    }
    Some(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nodes_fit_renderer() {
        assert!(w::COUNT <= crate::render::MAX_NODES && c::COUNT <= crate::render::MAX_NODES);
        let m = build();
        for (b, n) in m.iter().zip([w::COUNT, c::COUNT]) {
            assert!(b.verts.iter().all(|q| crate::model::a350::node::of(q.part) < n));
        }
        let s = St::showcase();
        // samolot na stanowisku: układ stanowiska pokrywa się z układem samolotu
        let p = v(1.0, 2.0, 3.0);
        assert!((cy::gate_mat(&s).transform_point3(p) - p).length() < 0.01);
        assert_eq!(pose(&s, 0.0).len(), w::COUNT);
        assert_eq!(pose_cargo(&s).map(|o| o.len()), Some(c::COUNT));
    }
}
