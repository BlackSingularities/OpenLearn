//! Nos A320 pod owiewką: radar pogodowy (płaska antena szczelinowa, napęd w dwóch osiach, falowód), lico grodzi
//! przedniej z płytami i użebrowaniem, anteny lądowania (ILS), zawiasy, podpórki i wnętrze owiewki.
//!
//! Układ części odtworzony ze zdjęć otwartych nosów A320 z obsługi technicznej (zdjęcia tylko do porównania –
//! żadnego nie ma w programie): dwie beżowe płyty w górnej połowie grodzi, między nimi napęd anteny, niżej poziome
//! usztywnienia i białe pętle anten, po bokach teleskopowe podpórki. Wielkości drobnych części są przybliżone,
//! wysokość płyty (ok. 74 cm) typowa dla samolotów tej wielkości. Układ pomiarów jak w `a320.rs`.

use std::f32::consts::{PI, TAU};

use glam::{Mat4, Quat, Vec3};

use super::a320::{self, hinge, node, Part, PlaneState, RADOME_X};
use crate::geom::{lin, Mat, MeshBuilder, Piece, F_SKIN};

/// Podpórki owiewki (lewa, prawa) – wydłużają się przy otwieraniu.
const N_ROD: u32 = 132;
/// Głowica anteny: obraca się tylko na boki (płyta dodatkowo się pochyla).
const N_HEAD: u32 = 134;

/// Oś obrotu anteny (x, y), promień płyty i odległość jej środka od osi.
const PIVOT: (f32, f32) = (0.84, 3.38);
const DISH_R: f32 = 0.37;
/// Boki płyty są ścięte – tyle ma ona w poziomie od środka do brzegu.
const DISH_W: f32 = 0.318;
const DISH_ARM: f32 = 0.15;
/// Przednia krawędź kołnierza, o który opiera się owiewka, i lico grodzi – cofnięte w głąb kołnierza.
const LIP: f32 = RADOME_X - 0.008;
pub(super) const FACE: f32 = 1.32;
/// Wysokości w tym pliku liczone są od poziomu podniesionego o tyle nad układ pomiarów (cała zabudowa razem).
const UP: f32 = 0.10;
/// Kąt otwarcia owiewki (°).
const OPEN: f32 = 80.0;
/// Podpórka: koniec na grodzi i koniec w owiewce (zamkniętej).
const ROD_A: (f32, f32, f32) = (FACE - 0.05, 3.76, 0.47);
const ROD_B: (f32, f32, f32) = (0.76, 3.84, 0.47);

const PLATE: Mat = Mat::new(0xc6c3b4, 0.5);
const PLATE_BACK: Mat = Mat::new(0xaeab9c, 0.45);
const SLOT: Mat = Mat::new(0x2c2b27, 0.2);
const ALU: Mat = Mat::metal(0xb4b8bc, 0.55);
const STEEL: Mat = Mat::metal(0xd2d5d8, 0.7);
const HOUSING: Mat = Mat::new(0x858c93, 0.4);
const BLACK: Mat = Mat::new(0x202327, 0.35);
const RUBBER: Mat = Mat::new(0x2a2c2e, 0.15);
const BRASS: Mat = Mat::metal(0xb99a5b, 0.55);
const WALL: Mat = Mat::new(0xd3d6d0, 0.35);
const RIB: Mat = Mat::new(0xc2c6c0, 0.35);
const TAN: Mat = Mat::new(0xb3a68e, 0.2);
const LINER: Mat = Mat::new(0xab9d84, 0.15);
const WHITE: Mat = Mat::new(0xf0f1ee, 0.5);
const YELLOW: Mat = Mat::new(0xf2c21a, 0.35);
const RED: Mat = Mat::new(0xc62f26, 0.35);
const LATCH: Mat = Mat::new(0x8fa3b4, 0.4);
const SEAM: Mat = Mat::new(0x7d7360, 0.15);
const STRIP: Mat = Mat::new(0x9a9da0, 0.35);
const BLUE: Mat = Mat::new(0x2f5f9e, 0.3);

fn pt(x: f32, y: f32, z: f32) -> Vec3 {
    a320::pt(x, y + UP, z)
}
fn fus_row(x: f32) -> [f32; 6] {
    let r = a320::fus_row(x);
    [r[0] - UP, r[1] - UP, r[2], r[3] - UP, r[4], r[5]]
}
fn fus_shell(x: f32, t: f32) -> (f32, f32) {
    let (y, z) = a320::fus_shell(x, t);
    (y - UP, z)
}

/// Zatrzaski owiewki (kąt od góry, °) i położenie zawiasów.
const LATCHES: [f32; 8] = [48.0, 82.0, 115.0, 150.0, 210.0, 245.0, 278.0, 312.0];
const HINGE_Z: f32 = 0.26;
/// Paski odgromowe na owiewce (kąt od góry, °) i ich przedni koniec.
const STRIPS: [(f32, f32); 5] = [(26.0, 0.42), (60.0, 0.30), (94.0, 0.24), (128.0, 0.30), (160.0, 0.42)];

fn v(q: (f32, f32, f32)) -> Vec3 {
    pt(q.0, q.1, q.2)
}

/// Lokalny pomocnik: siatka i numer części.
struct Out<'a> {
    m: &'a mut MeshBuilder,
    part: u32,
}

impl Out<'_> {
    /// Prostopadłościan od narożnika do narożnika.
    fn bx(&mut self, a: (f32, f32, f32), b: (f32, f32, f32), mat: Mat) {
        let (a, b) = (v(a), v(b));
        self.m.add_all(&Piece::cuboid((a + b) * 0.5, (b - a).abs() * 0.5), mat, self.part);
    }
    fn rod(&mut self, a: (f32, f32, f32), b: (f32, f32, f32), r: f32, mat: Mat) {
        // ostre krawędzie: boki i denka osobno
        let (a, b) = (v(a), v(b));
        let seg = if r < 0.009 { 8 } else { 24 };
        let d = (b - a).normalize();
        let u = d.cross(if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalize();
        let w = d.cross(u);
        let ring = |c: Vec3, k: f32| -> Vec<Vec3> { (0..seg).map(|i| c + (u * (i as f32 / seg as f32 * TAU).cos() + w * (i as f32 / seg as f32 * TAU).sin()) * r * k).collect() };
        self.m.add(&Piece::loft(&[ring(a, 1.0), ring(b, 1.0)], false), mat, self.part);
        self.m.add(&Piece::loft(&[ring(a, 1e-3), ring(a, 1.0)], false), mat, self.part);
        self.m.add(&Piece::loft(&[ring(b, 1.0), ring(b, 1e-3)], false), mat, self.part);
    }
    /// Przewód przez podane punkty (gładka krzywa).
    fn cable(&mut self, pts: &[(f32, f32, f32)], r: f32, mat: Mat) {
        let q: Vec<Vec3> = pts.iter().map(|&p| v(p)).collect();
        let at = |i: isize| q[i.clamp(0, q.len() as isize - 1) as usize];
        let mut line = Vec::new();
        for i in 0..q.len() as isize - 1 {
            let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            for k in 0..8 {
                let t = k as f32 / 8.0;
                line.push(0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t));
            }
        }
        line.push(at(q.len() as isize - 1));
        // pierścienie prostopadłe do przebiegu, bez skręcania się przewodu
        let mut u = Vec3::ZERO;
        let rows: Vec<Vec<Vec3>> = (0..line.len())
            .map(|i| {
                let d = (line[(i + 1).min(line.len() - 1)] - line[i.saturating_sub(1)]).normalize();
                u = (if i == 0 { d.any_orthonormal_vector() } else { u - d * u.dot(d) }).normalize();
                let w = d.cross(u);
                (0..10).map(|k| line[i] + (u * (k as f32 / 10.0 * TAU).cos() + w * (k as f32 / 10.0 * TAU).sin()) * r).collect()
            })
            .collect();
        self.m.add(&Piece::loft(&rows, true), mat, self.part);
    }
    /// Płyta o obrysie (y, z), od `x0` (przód) do `x1`.
    fn slab(&mut self, o: &[(f32, f32)], x0: f32, x1: f32, mat: Mat) {
        let flat: Vec<[f32; 2]> = o.iter().map(|q| [q.1, q.0]).collect();
        let front: Vec<Vec3> = o.iter().map(|q| pt(x0, q.0, q.1)).collect();
        self.m.add(&Piece::polygon(&front, &flat), mat, self.part);
        for i in 0..o.len() {
            let (a, b) = (o[i], o[(i + 1) % o.len()]);
            let pos = vec![pt(x0, a.0, a.1), pt(x0, b.0, b.1), pt(x1, b.0, b.1), pt(x1, a.0, a.1)];
            self.m.add(&Piece { pos, idx: vec![0, 1, 2, 0, 2, 3], cols: None }, mat, self.part);
        }
    }
    /// Blacha w płaszczyźnie (x, y): pas o szerokości `w` wzdłuż linii `mid`, od `z0` do `z1`.
    fn fin(&mut self, mid: &[(f32, f32)], w: f32, z0: f32, z1: f32, mat: Mat) {
        let n = mid.len();
        let side = |s: f32| -> Vec<(f32, f32)> {
            (0..n)
                .map(|i| {
                    let (a, b) = (mid[i.saturating_sub(1)], mid[(i + 1).min(n - 1)]);
                    let l = (b.0 - a.0).hypot(b.1 - a.1);
                    (mid[i].0 - (b.1 - a.1) / l * w * 0.5 * s, mid[i].1 + (b.0 - a.0) / l * w * 0.5 * s)
                })
                .collect()
        };
        let (p, q) = (side(1.0), side(-1.0));
        let line = |e: &[(f32, f32)], z: f32| -> Vec<Vec3> { e.iter().map(|c| pt(c.0, c.1, z)).collect() };
        // cztery osobne powierzchnie – ostre krawędzie
        for (a, b) in [(line(&p, z0), line(&q, z0)), (line(&p, z1), line(&q, z1)), (line(&p, z0), line(&p, z1)), (line(&q, z0), line(&q, z1))] {
            let idx = (0..n as u32 - 1).flat_map(|i| [i, i + 1, i + 1 + n as u32, i, i + 1 + n as u32, i + n as u32]).collect();
            self.m.add(&Piece { pos: a.into_iter().chain(b).collect(), idx, cols: None }, mat, self.part);
        }
    }
    /// Łeb śruby na licu grodzi.
    fn bolt(&mut self, x: f32, y: f32, z: f32, r: f32) {
        self.rod((x, y, z), (x - 0.004, y, z), r, STEEL);
    }
}

/// Punkt obrysu grodzi pomniejszonego `k` razy (y, z); `t` – kąt od góry.
fn rim(k: f32, t: f32) -> (f32, f32) {
    let yc = fus_row(RADOME_X)[3];
    let (y, z) = fus_shell(RADOME_X, t);
    (yc + (y - yc) * k, z * k)
}

/// Połowa szerokości grodzi (pomniejszonej `k` razy) na wysokości `y`.
fn half_width(k: f32, y: f32) -> f32 {
    (0..=180).map(|i| rim(k, i as f32 / 180.0 * PI)).min_by(|a, b| (a.0 - y).abs().total_cmp(&(b.0 - y).abs())).map_or(0.0, |q| q.1)
}

pub fn build(mesh: &mut MeshBuilder) {
    bulkhead(&mut Out { m: mesh, part: Part::Fuselage.id() });
    ils(&mut Out { m: mesh, part: Part::Radar.id() });
    drive(&mut Out { m: mesh, part: Part::Radar.id() });
    head(&mut Out { m: mesh, part: Part::Radar.id() | node::bits(N_HEAD) });
    antenna(&mut Out { m: mesh, part: Part::Radar.id() | node::bits(node::ANTENNA) });
    radome(mesh);
}

/// Gródź: kołnierz pod owiewkę ze śrubami i uszczelką, cofnięta ściana z węzłówkami, beżowe płyty, usztywnienia.
fn bulkhead(o: &mut Out) {
    let ts = lin(0.0, TAU, 120);
    let ring = |x: f32, a: f32, b: f32| Piece::grid(&[a, b], &ts, |k, t| { let (y, z) = rim(k, t); pt(x, y, z) }, None);
    let tube = |k: f32, a: f32, b: f32| Piece::grid(&[a, b], &ts, |x, t| { let (y, z) = rim(k, t); pt(x, y, z) }, None);
    o.m.add(&ring(FACE, 0.0, 0.94), WALL, o.part);
    o.m.add(&tube(0.925, LIP - 0.014, FACE), WALL, o.part);
    // kołnierz: podwyższony pierścień, na zewnątrz uszczelka
    o.m.add(&ring(LIP, 0.98, 1.0), WALL, o.part);
    o.m.add(&ring(LIP - 0.014, 0.925, 0.985), RIB, o.part);
    o.m.add(&tube(0.985, LIP - 0.014, LIP), RIB, o.part);
    o.m.add(&ring(LIP - 0.018, 0.968, 0.985), RUBBER, o.part);
    // stopka kołnierza na licu
    o.m.add(&ring(FACE - 0.006, 0.895, 0.93), RIB, o.part);
    for i in 0..84 {
        let t = (i as f32 + 0.5) / 84.0 * TAU;
        let (y, z) = rim(0.946, t);
        o.bolt(LIP - 0.014, y, z, 0.0065);
        let (y, z) = rim(0.910, t);
        o.bolt(FACE - 0.006, y, z, 0.0045);
    }
    // węzłówki: trójkątne blachy między ścianą a kołnierzem
    for i in 0..24 {
        let t = (i as f32 + 0.5) / 24.0 * TAU;
        for d in [-0.004f32, 0.004] {
            let c = |x: f32, k: f32| { let (y, z) = rim(k, t + d); pt(x, y, z) };
            o.m.add(&Piece { pos: vec![c(LIP - 0.005, 0.926), c(FACE, 0.926), c(FACE, 0.885), c(FACE - 0.025, 0.885)], idx: if d > 0.0 { vec![0, 1, 2, 0, 2, 3] } else { vec![0, 2, 1, 0, 3, 2] }, cols: None }, RIB, o.part);
        }
    }
    // zatrzaski owiewki na obwodzie: okucie i zaczep
    for deg in LATCHES {
        let (y, z) = rim(0.89, deg.to_radians());
        o.bx((LIP - 0.02, y - 0.024, z - 0.024), (LIP + 0.03, y + 0.024, z + 0.024), LATCH);
        o.bx((LIP - 0.045, y - 0.008, z - 0.016), (LIP - 0.02, y + 0.008, z + 0.016), STEEL);
        o.rod((LIP - 0.036, y, z - 0.022), (LIP - 0.036, y, z + 0.022), 0.006, STEEL);
    }
    // beżowe płyty po obu stronach napędu, z listwą, śrubami i przeszyciem w pasy
    let low = 3.20;
    for s in [1.0f32, -1.0] {
        let outline = |k: f32, inner: f32, base: f32, top: f32| -> Vec<(f32, f32)> {
            let mut p: Vec<(f32, f32)> = (0..=90).map(|i| rim(k, i as f32 / 90.0 * PI)).filter(|q| q.1 > inner && q.0 > base && q.0 < top).collect();
            let (first, last) = (p[0], p[p.len() - 1]);
            p.push((base, last.1));
            p.push((base, inner));
            p.push((first.0, inner));
            p.iter_mut().for_each(|q| q.1 *= s);
            p
        };
        o.slab(&outline(0.845, 0.165, low, 4.08), FACE - 0.012, FACE, RIB);
        o.slab(&outline(0.825, 0.180, low + 0.015, 4.065), FACE - 0.030, FACE, TAN);
        let edge = outline(0.805, 0.198, low + 0.033, 4.047);
        let mut left = 0.0;
        for i in 0..edge.len() {
            let (a, b) = (edge[i], edge[(i + 1) % edge.len()]);
            let len = (b.0 - a.0).hypot(b.1 - a.1);
            while left < len {
                let k = left / len;
                o.bolt(FACE - 0.030, a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k, 0.006);
                left += 0.07;
            }
            left -= len;
        }
        for k in 1..7 {
            let y = low + 0.015 + k as f32 * 0.115;
            let w = half_width(0.80, y);
            if w > 0.25 {
                o.bx((FACE - 0.0312, y - 0.0012, s * 0.20), (FACE - 0.029, y + 0.0012, s * w), SEAM);
            }
        }
        // osłona izolacji nad napędem i listwa przewodów przy płycie
        for k in 0..5 {
            let y = 3.30 + k as f32 * 0.15;
            o.bx((FACE - 0.040, y - 0.010, s * 0.152), (FACE - 0.026, y + 0.010, s * 0.172), BLACK);
        }
        o.cable(&[(FACE - 0.035, 3.26, s * 0.162), (FACE - 0.035, 3.55, s * 0.162), (FACE - 0.035, 3.85, s * 0.162), (FACE - 0.030, 3.97, s * 0.150), (FACE + 0.01, 4.02, s * 0.120)], 0.007, if s > 0.0 { BLUE } else { BLACK });
    }
    // poziome usztywnienia (ceowniki) z nitami w dolnej połowie, pionowe obok napędu
    for y in [3.13f32, 2.99, 2.76, 2.50, 2.42] {
        let w = half_width(0.885, y);
        o.bx((FACE - 0.040, y - 0.005, -w), (FACE, y + 0.005, w), RIB);
        o.bx((FACE - 0.045, y - 0.020, -w), (FACE - 0.039, y + 0.005, w), RIB);
        let n = (w / 0.04) as i32;
        for i in -n..=n {
            o.bolt(FACE, y + 0.022, i as f32 * 0.04, 0.004);
        }
    }
    for z in [-0.145f32, 0.145] {
        o.bx((FACE - 0.036, 3.14, z - 0.006), (FACE, 4.10, z + 0.006), RIB);
        for i in 0..23 {
            o.bolt(FACE, 3.18 + i as f32 * 0.040, z * 0.86, 0.004);
        }
    }
    for y in [3.72f32, 3.90] {
        o.bx((FACE - 0.032, y - 0.006, -0.14), (FACE, y + 0.006, 0.14), RIB);
    }
    // okrągłe pokrywy rewizyjne na śrubach
    for (y, z) in [(2.63f32, 0.46f32), (2.63, -0.46), (3.99, 0.0)] {
        o.rod((FACE - 0.008, y, z), (FACE, y, z), 0.072, RIB);
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU;
            o.bolt(FACE - 0.008, y + a.cos() * 0.058, z + a.sin() * 0.058, 0.005);
        }
    }
    // okrągłe złącze z wiązką rozchodzących się przewodów i rurka odpływu wody
    let (cy, cz) = (2.88, -0.56);
    o.rod((FACE - 0.045, cy, cz), (FACE, cy, cz), 0.034, ALU);
    o.rod((FACE - 0.058, cy, cz), (FACE - 0.045, cy, cz), 0.026, BLACK);
    for i in 0..10 {
        let a = i as f32 / 10.0 * TAU;
        let (c, d) = (a.cos(), a.sin());
        o.cable(&[(FACE - 0.050, cy + c * 0.018, cz + d * 0.018), (FACE - 0.062, cy + c * 0.036, cz + d * 0.036), (FACE - 0.030, cy + c * 0.058, cz + d * 0.058), (FACE, cy + c * 0.064, cz + d * 0.064)], 0.0045, if i % 3 == 0 { BLUE } else { BLACK });
    }
    o.cable(&[(FACE - 0.02, 2.46, 0.02), (FACE - 0.045, 2.40, 0.05), (FACE - 0.06, 2.37, 0.12), (FACE - 0.03, 2.36, 0.20)], 0.009, STEEL);
    // tabliczki informacyjne
    for (y, z, w, m) in [(3.07f32, 0.36f32, 0.055f32, YELLOW), (3.07, -0.30, 0.040, WHITE), (2.57, 0.20, 0.035, WHITE), (3.81, 0.0, 0.045, RED)] {
        o.bx((FACE - 0.002, y - 0.018, z - w), (FACE, y + 0.018, z + w), m);
        for k in 0..2 {
            o.bx((FACE - 0.003, y - 0.008 + k as f32 * 0.012, z - w * 0.8), (FACE - 0.002, y - 0.004 + k as f32 * 0.012, z + w * (0.8 - k as f32 * 0.3)), BLACK);
        }
    }
    // wiązka przewodów w głębi kołnierza, w uchwytach co kilkanaście stopni
    let arc: Vec<(f32, f32, f32)> = (0..=26).map(|i| { let (y, z) = rim(0.905, (100.0 + i as f32 * 6.0f32).to_radians()); (FACE - 0.030, y, z) }).collect();
    o.cable(&arc, 0.006, BLACK);
    for c in arc.iter().step_by(3) {
        o.bx((c.0 - 0.012, c.1 - 0.012, c.2 - 0.012), (FACE, c.1 + 0.012, c.2 + 0.012), ALU);
    }
    // okucia zawiasów owiewki; ramiona rysuje `radome`
    let top = fus_row(RADOME_X)[0] - 0.02;
    for z in [-HINGE_Z, HINGE_Z] {
        for d in [-0.024f32, 0.024] {
            o.bx((LIP + 0.012, top - 0.135, z + d - 0.005), (FACE, top - 0.035, z + d + 0.005), ALU);
        }
        o.rod((LIP + 0.045, top - 0.070, z - 0.036), (LIP + 0.045, top - 0.070, z + 0.036), 0.010, STEEL);
    }
}

/// Anteny lądowania według przyrządów: kierunku (biała poprzeczka na dwóch wysięgnikach) i ścieżki schodzenia (niżej).
fn ils(o: &mut Out) {
    let y = 2.87;
    let tip = FACE - 0.27;
    for s in [-1.0f32, 1.0] {
        let z = s * 0.17;
        o.bx((FACE - 0.014, y - 0.040, z - 0.040), (FACE, y + 0.040, z + 0.040), ALU);
        for (a, b) in [(-0.03, -0.03), (-0.03, 0.03), (0.03, -0.03), (0.03, 0.03)] {
            o.bolt(FACE - 0.014, y + a, z + b, 0.005);
        }
        // wysięgnik zwęża się ku przodowi
        o.fin(&[(FACE - 0.014, y), (FACE - 0.10, y)], 0.052, z - 0.013, z + 0.013, WHITE);
        o.fin(&[(FACE - 0.10, y), (tip, y)], 0.030, z - 0.009, z + 0.009, WHITE);
        o.rod((FACE - 0.095, y, z - 0.020), (FACE - 0.095, y, z + 0.020), 0.011, STEEL);
        // ramię poprzeczki z odgiętą końcówką i izolatorem
        o.cable(&[(tip, y, s * 0.022), (tip, y, z), (tip, y, s * 0.29), (tip + 0.02, y, s * 0.335), (tip + 0.07, y, s * 0.350), (tip + 0.10, y, s * 0.325), (tip + 0.105, y, s * 0.27), (tip + 0.105, y, z)], 0.0095, WHITE);
        o.rod((tip, y, s * 0.004), (tip, y, s * 0.030), 0.014, BLACK);
    }
    // ścieżka schodzenia: skrzynka i dwa pręty z krótką poprzeczką
    let g = 2.635;
    o.bx((FACE - 0.012, g - 0.050, -0.115), (FACE, g + 0.050, 0.115), ALU);
    for (a, b) in [(-0.036, -0.10), (-0.036, 0.10), (0.036, -0.10), (0.036, 0.10)] {
        o.bolt(FACE - 0.012, g + a, b, 0.005);
    }
    o.bx((FACE - 0.062, g - 0.030, -0.075), (FACE - 0.012, g + 0.030, 0.075), BLACK);
    for z in [-0.045f32, 0.045] {
        o.rod((FACE - 0.19, g, z), (FACE - 0.062, g, z), 0.0075, WHITE);
        o.rod((FACE - 0.075, g, z), (FACE - 0.062, g, z), 0.014, ALU);
    }
    o.rod((FACE - 0.19, g, -0.085), (FACE - 0.19, g, 0.085), 0.0085, WHITE);
    // przewody anten do złączy na grodzi
    o.cable(&[(FACE - 0.04, g + 0.03, 0.05), (FACE - 0.05, g + 0.09, 0.10), (FACE - 0.065, 2.74, 0.24), (FACE - 0.055, 2.83, 0.36), (FACE - 0.02, 2.87, 0.40)], 0.006, BLACK);
    o.cable(&[(FACE - 0.03, y - 0.030, -0.17), (FACE - 0.055, y - 0.08, -0.20), (FACE - 0.060, 2.80, -0.30), (FACE - 0.050, 2.83, -0.38), (FACE - 0.02, 2.87, -0.42)], 0.006, BLACK);
    for z in [0.40f32, -0.42] {
        o.rod((FACE - 0.03, 2.87, z), (FACE, 2.87, z), 0.017, ALU);
        o.rod((FACE - 0.010, 2.87, z), (FACE, 2.87, z), 0.025, ALU);
    }
}

/// Nieruchoma część napędu: skrzynka z elektroniką, jarzmo, silnik obrotu na boki, falowód i przewody.
fn drive(o: &mut Out) {
    let (px, py) = PIVOT;
    // płyta mocująca na czterech śrubach
    o.bx((FACE - 0.030, py - 0.21, -0.13), (FACE - 0.012, py + 0.21, 0.13), ALU);
    for (y, z) in [(-0.19, -0.11), (-0.19, 0.11), (0.19, -0.11), (0.19, 0.11)] {
        o.bolt(FACE - 0.030, py + y, z, 0.010);
        o.rod((FACE - 0.03, py + y, z), (FACE, py + y, z), 0.014, BLACK);
    }
    // skrzynka z żebrami chłodzącymi i pokrywą na śrubach
    let (b0, b1) = (1.07f32, FACE - 0.030);
    o.bx((b0, py - 0.155, -0.095), (b1, py + 0.155, 0.095), HOUSING);
    o.bx((b0 - 0.006, py - 0.140, -0.082), (b0, py + 0.140, 0.082), ALU);
    for (y, z) in [(-0.128, -0.07), (-0.128, 0.07), (0.0, -0.07), (0.0, 0.07), (0.128, -0.07), (0.128, 0.07)] {
        o.bolt(b0 - 0.006, py + y, z, 0.005);
    }
    for i in 0..12 {
        let x = b0 + 0.022 + i as f32 * 0.016;
        for s in [-1.0f32, 1.0] {
            o.bx((x, py - 0.13, s * 0.095), (x + 0.004, py + 0.03, s * 0.112), HOUSING);
        }
    }
    // tabliczki: ostrzeżenie i dane urządzenia
    for s in [-1.0f32, 1.0] {
        o.bx((b0 + 0.03, py + 0.055, s * 0.0955), (b0 + 0.12, py + 0.115, s * 0.097), YELLOW);
        for k in 0..3 {
            o.bx((b0 + 0.04, py + 0.068 + k as f32 * 0.014, s * 0.0965), (b0 + 0.11 - k as f32 * 0.012, py + 0.074 + k as f32 * 0.014, s * 0.0978), BLACK);
        }
    }
    // jarzmo: dwa ramiona z łożyskami na osi pionowej
    for s in [-1.0f32, 1.0] {
        let y = py + s * 0.115;
        let arm: Vec<(f32, f32)> = [(b0, -0.075), (px + 0.01, -0.042), (px - 0.025, -0.03), (px - 0.04, 0.0), (px - 0.025, 0.03), (px + 0.01, 0.042), (b0, 0.075)].to_vec();
        let (y0, y1) = (y - 0.009, y + 0.009);
        let flat: Vec<[f32; 2]> = arm.iter().map(|q| [q.0, q.1]).collect();
        for yy in [y0, y1] {
            let pts: Vec<Vec3> = arm.iter().map(|q| pt(q.0, yy, q.1)).collect();
            o.m.add(&Piece::polygon(&pts, &flat), HOUSING, o.part);
        }
        for i in 0..arm.len() {
            let (a, b) = (arm[i], arm[(i + 1) % arm.len()]);
            let pos = vec![pt(a.0, y0, a.1), pt(b.0, y0, b.1), pt(b.0, y1, b.1), pt(a.0, y1, a.1)];
            o.m.add(&Piece { pos, idx: vec![0, 1, 2, 0, 2, 3], cols: None }, HOUSING, o.part);
        }
        o.rod((px, y - s * 0.012, 0.0), (px, y + s * 0.018, 0.0), 0.030, STEEL);
    }
    // silnik obrotu na boki pod dolnym ramieniem, z przekładnią
    o.rod((px + 0.075, py - 0.124, 0.0), (px + 0.075, py - 0.225, 0.0), 0.036, BLACK);
    o.rod((px + 0.075, py - 0.225, 0.0), (px + 0.075, py - 0.240, 0.0), 0.028, ALU);
    o.rod((px + 0.075, py - 0.106, 0.0), (px + 0.075, py - 0.094, 0.0), 0.022, BRASS);
    // czujniki kąta na obu końcach osi pionowej, z przewodami do skrzynki
    for s in [-1.0f32, 1.0] {
        let y = py + s * 0.133;
        o.rod((px, y, 0.0), (px, y + s * 0.034, 0.0), 0.022, BLACK);
        o.rod((px, y + s * 0.034, 0.0), (px, y + s * 0.040, 0.0), 0.016, ALU);
        o.cable(&[(px + 0.02, y + s * 0.018, 0.0), (px + 0.07, y + s * 0.030, 0.02), (px + 0.15, y + s * 0.022, 0.045), (b0 + 0.02, py + s * 0.150, 0.05)], 0.0045, BLACK);
    }
    // przepust falowodu przez skrzynkę do osi (złącze obrotowe) i śruby na bokach
    o.bx((px + 0.06, py - 0.082, -0.013), (b0, py - 0.066, 0.013), BRASS);
    o.bx((b0 - 0.014, py - 0.094, -0.024), (b0 - 0.006, py - 0.054, 0.024), ALU);
    for s in [-1.0f32, 1.0] {
        for (x, y) in [(0.012, -0.14), (0.205, -0.14), (0.012, 0.14), (0.205, 0.14)] {
            o.rod((b0 + x, py + y, s * 0.095), (b0 + x, py + y, s * 0.099), 0.005, STEEL);
        }
        o.bx((b0 + 0.135, py + 0.060, s * 0.0955), (b0 + 0.195, py + 0.110, s * 0.097), STEEL);
    }
    // falowód: ze skrzynki w dół, odcinek elastyczny, kolano i kołnierz na grodzi
    let (wx, wz) = (1.175, -0.03);
    let wg = |o: &mut Out, y0: f32, y1: f32| o.bx((wx - 0.008, y0, wz - 0.015), (wx + 0.008, y1, wz + 0.015), BRASS);
    let flange = |o: &mut Out, y: f32| o.bx((wx - 0.021, y - 0.005, wz - 0.025), (wx + 0.021, y + 0.005, wz + 0.025), ALU);
    wg(o, py - 0.20, py - 0.155);
    flange(o, py - 0.165);
    flange(o, py - 0.200);
    for i in 0..11 {
        let y = py - 0.209 - i as f32 * 0.008;
        o.bx((wx - 0.013, y - 0.0028, wz - 0.020), (wx + 0.013, y + 0.0028, wz + 0.020), RUBBER);
    }
    wg(o, py - 0.30, py - 0.20);
    flange(o, py - 0.300);
    wg(o, py - 0.345, py - 0.30);
    o.bx((wx - 0.008, py - 0.361, wz - 0.015), (FACE, py - 0.345, wz + 0.015), BRASS);
    o.bx((FACE - 0.012, py - 0.378, wz - 0.030), (FACE, py - 0.328, wz + 0.030), ALU);
    // przewody ze złączami: ze skrzynki do grodzi
    for (z, y, mat, end) in [(0.045, py - 0.155, BLUE, 0.24), (0.072, py - 0.155, BLACK, 0.31)] {
        let x = 1.15;
        o.rod((x, y + 0.004, z), (x, y - 0.030, z), 0.013, ALU);
        o.cable(&[(x, y - 0.025, z), (x - 0.01, y - 0.085, z + 0.02), (x + 0.03, 3.09, z + 0.09), (FACE - 0.06, 3.055, end - 0.03), (FACE - 0.01, 3.06, end)], 0.0085, mat);
        o.rod((FACE - 0.03, 3.06, end), (FACE, 3.06, end), 0.018, ALU);
    }
}

/// Głowica: obraca się na boki, niesie silnik pochylania.
fn head(o: &mut Out) {
    let (px, py) = PIVOT;
    o.rod((px, py - 0.100, 0.0), (px, py + 0.100, 0.0), 0.017, STEEL);
    o.bx((px - 0.030, py - 0.050, -0.045), (px + 0.030, py + 0.050, 0.045), ALU);
    // koło zębate obrotu na boki
    o.rod((px, py - 0.104, 0.0), (px, py - 0.096, 0.0), 0.054, BRASS);
    for i in 0..36 {
        let a = i as f32 / 36.0 * TAU;
        let (c, s) = (a.cos() * 0.055, a.sin() * 0.055);
        o.bx((px + c - 0.002, py - 0.104, s - 0.002), (px + c + 0.002, py - 0.096, s + 0.002), BRASS);
    }
    // oś pochylania i jej silnik
    o.rod((px, py, -0.100), (px, py, 0.100), 0.012, STEEL);
    o.rod((px + 0.018, py + 0.035, 0.045), (px + 0.018, py + 0.035, 0.125), 0.026, BLACK);
    o.rod((px + 0.018, py + 0.035, 0.125), (px + 0.018, py + 0.035, 0.134), 0.020, ALU);
    // zwinięty przewód, który pozwala głowicy się obracać
    o.cable(&[(px + 0.03, py + 0.02, -0.03), (px + 0.07, py + 0.03, -0.05), (px + 0.10, py + 0.01, -0.03), (px + 0.17, py - 0.01, -0.02), (px + 0.232, py, -0.02)], 0.006, BLACK);
}

/// Płyta anteny: z przodu gęste rzędy szczelin, z tyłu falowody rzędów, pionowy falowód zasilający i uchwyty.
fn antenna(o: &mut Out) {
    let (px, py) = PIVOT;
    let (x0, x1) = (px - DISH_ARM - 0.009, px - DISH_ARM + 0.009);
    let part = o.part;
    // obrys: koło ze ściętymi bokami
    let ring = |x: f32, k: f32| -> Vec<Vec3> {
        (0..120)
            .map(|i| {
                let a = i as f32 / 120.0 * TAU;
                pt(x, py + a.cos() * DISH_R * k, (a.sin() * DISH_R).clamp(-DISH_W, DISH_W) * k)
            })
            .collect()
    };
    o.m.add(&Piece::loft(&[ring(x0, 1e-3), ring(x0, 0.990)], false), PLATE, part);
    o.m.add(&Piece::loft(&[ring(x1, 1e-3), ring(x1, 0.990)], false), PLATE_BACK, part);
    o.m.add(&Piece::loft(&[ring(x0, 0.990), ring(x0 + 0.003, 1.0), ring(x1 - 0.003, 1.0), ring(x1, 0.990)], false), ALU, part);
    let half = |y: f32| (DISH_R * DISH_R - y * y).max(0.0).sqrt().min(DISH_W);
    // szczeliny: w rzędzie na przemian nad i pod osią falowodu, co drugi rząd przesunięty; między rzędami rowek
    for row in -10..=10i32 {
        let y = row as f32 * 0.0338;
        let w = half(y) - 0.016;
        let shift = if row.rem_euclid(2) == 0 { 0.0 } else { 0.017 };
        for k in -10..=10i32 {
            let z = k as f32 * 0.034 + shift;
            if z.abs() + 0.011 > w {
                continue;
            }
            let yy = py + y + if k.rem_euclid(2) == 0 { 0.0045 } else { -0.0045 };
            o.bx((x0 - 0.0008, yy - 0.0019, z - 0.011), (x0 + 0.001, yy + 0.0019, z + 0.011), SLOT);
        }
        let g = y + 0.0169;
        if row < 10 {
            let w = half(g) - 0.010;
            o.bx((x0 - 0.0004, py + g - 0.0007, -w), (x0 + 0.001, py + g + 0.0007, w), PLATE_BACK);
        }
        // tył: falowód rzędu (płaska rurka) z nitami
        let w = half(y.abs() + 0.012) - 0.014;
        if w > 0.05 {
            o.bx((x1, py + y - 0.0125, -w), (x1 + 0.005, py + y + 0.0125, w), PLATE);
            for z in [-0.30f32, -0.25, -0.20, -0.14, 0.14, 0.20, 0.25, 0.30] {
                if z.abs() < w {
                    o.rod((x1 + 0.004, py + y, z), (x1 + 0.0072, py + y, z), 0.0032, ALU);
                }
            }
        }
    }
    // pionowy falowód zasilający ze śrubami i dwa żebra usztywniające
    let h = DISH_R - 0.03;
    o.bx((x1 + 0.005, py - h, -0.018), (x1 + 0.018, py + h, 0.018), PLATE);
    for i in -8..=8i32 {
        for s in [-1.0f32, 1.0] {
            o.rod((x1 + 0.018, py + i as f32 * 0.04, s * 0.013), (x1 + 0.0205, py + i as f32 * 0.04, s * 0.013), 0.0032, STEEL);
        }
    }
    for z in [-0.17f32, 0.17] {
        let h = half(0.0).hypot(0.0).min((DISH_R * DISH_R - z * z).sqrt()) - 0.03;
        o.bx((x1 + 0.004, py - h, z - 0.004), (x1 + 0.020, py + h, z + 0.004), PLATE);
    }
    // ciężarki wyważające przy brzegu, tabliczka i strzałka „góra”
    for (y, z) in [(-0.29f32, 0.09f32), (-0.29, -0.09), (0.30, 0.0)] {
        o.bx((x1 + 0.005, py + y - 0.014, z - 0.022), (x1 + 0.018, py + y + 0.014, z + 0.022), BLACK);
        o.rod((x1 + 0.018, py + y, z), (x1 + 0.022, py + y, z), 0.006, STEEL);
    }
    o.bx((x1 + 0.005, py + 0.13, 0.07), (x1 + 0.0065, py + 0.17, 0.13), WHITE);
    o.bx((x1 + 0.0065, py + 0.145, 0.078), (x1 + 0.0072, py + 0.149, 0.122), BLACK);
    o.bx((x1 + 0.0065, py + 0.155, 0.078), (x1 + 0.0072, py + 0.159, 0.110), BLACK);
    // elastyczny falowód od złącza obrotowego do zasilania płyty
    let bend = [(x1 + 0.026, py - 0.075, 0.0), (x1 + 0.060, py - 0.078, 0.0), (px - 0.045, py - 0.078, 0.0), (px - 0.012, py - 0.070, 0.0)];
    o.cable(&bend, 0.011, RUBBER);
    for i in 0..7 {
        let x = x1 + 0.036 + i as f32 * 0.011;
        o.rod((x, py - 0.0775, 0.0), (x + 0.004, py - 0.0775, 0.0), 0.0145, RUBBER);
    }
    o.bx((x1 + 0.018, py - 0.097, -0.024), (x1 + 0.028, py - 0.055, 0.024), ALU);
    // kołnierz pośrodku i dwa uchwyty na osi pochylania
    o.bx((x1 + 0.017, py - 0.034, -0.034), (x1 + 0.028, py + 0.034, 0.034), ALU);
    for s in [-1.0f32, 1.0] {
        o.bx((x1, py - 0.055, s * 0.072), (x1 + 0.012, py + 0.055, s * 0.105), HOUSING);
        o.bx((x1, py - 0.028, s * 0.066), (px + 0.018, py + 0.028, s * 0.078), HOUSING);
        for y in [-0.042f32, 0.042] {
            o.rod((x1 + 0.012, py + y, s * 0.092), (x1 + 0.017, py + y, s * 0.092), 0.006, STEEL);
        }
        // przeciwwaga za osią
        o.bx((px + 0.018, py - 0.016, s * 0.066), (px + 0.050, py + 0.016, s * 0.078), BLACK);
    }
    // łuk zębaty pochylania
    for i in -5..=5i32 {
        let a = i as f32 * 0.13;
        let (y, x) = (a.sin() * 0.048, a.cos() * 0.048);
        o.bx((px + x - 0.006, py + y - 0.0035, 0.079), (px + x + 0.004, py + y + 0.0035, 0.086), BRASS);
    }
}

/// Wnętrze owiewki: beżowy kompozyt, okucie brzegu ze śrubami, gniazda zatrzasków, okucia podpórek i podpórki.
fn radome(mesh: &mut MeshBuilder) {
    let id = Part::Radar.id() | node::bits(node::RADOME);
    // ściana odsunięta do środka o grubość kompozytu (ok. 2 cm)
    let inner = |x: f32, t: f32, d: f32| {
        let (y, z) = fus_shell(x, t);
        let yc = fus_row(x)[3];
        let len = (y - yc).hypot(z).max(1e-3);
        let k = ((len - d) / len).max(0.0);
        pt(x, yc + (y - yc) * k, z * k)
    };
    let ts = lin(0.0, TAU, 96);
    let xs: Vec<f32> = lin(0.0, 1.0, 26).into_iter().map(|u| 0.022 + (RADOME_X - 0.004 - 0.022) * u * u).collect();
    mesh.add(&Piece::grid(&xs, &ts, |x, t| inner(x, t, if x < 0.03 { 9.0 } else { 0.022 }), None), LINER, id | F_SKIN);
    let edge = RADOME_X - 0.002;
    mesh.add(&Piece::grid(&[0.001, 0.055], &ts, |d, t| inner(edge, t, d), None), ALU, id | F_SKIN);
    mesh.add(&Piece::grid(&[edge - 0.05, edge], &ts, |x, t| inner(x, t, 0.030), None), ALU, id | F_SKIN);
    // szczelina na złączu owiewki z kadłubem
    let seam: Vec<(f32, f32, f32)> = ts.iter().map(|&t| { let (y, z) = fus_shell(RADOME_X, t); (RADOME_X, y, z) }).collect();
    Out { m: mesh, part: Part::Fuselage.id() | F_SKIN }.cable(&seam, 0.0035, RUBBER);
    let mut o = Out { m: mesh, part: id | F_SKIN };
    // paski odgromowe: na zewnątrz cienkie listwy (od obręczy grubszy koniec), w środku taśma z wkrętami
    for (deg, x0) in STRIPS {
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, d: f32| {
                let q = inner(x, deg.to_radians(), d) - pt(0.0, 0.0, 0.0);
                (q.x, q.y, q.z * s)
            };
            let run = |a: f32, b: f32, d: f32| -> Vec<(f32, f32, f32)> { lin(a, b, 12).into_iter().map(|x| at(x, d)).collect() };
            o.cable(&run(x0, 1.17, 0.0), 0.0024, STRIP);
            o.cable(&run(1.06, 1.18, -0.001), 0.005, STRIP);
            o.cable(&run(x0, 1.14, 0.024), 0.0045, ALU);
            for x in lin(x0 + 0.04, 1.12, 8) {
                let (a, b) = (at(x, 0.022), at(x, 0.034));
                o.rod(a, b, 0.0065, STEEL);
            }
        }
    }
    o.part = id;
    // zawiasy: wygięte ramiona od sworznia do okucia w owiewce
    let top = fus_row(RADOME_X)[0] - 0.02;
    for z in [-HINGE_Z, HINGE_Z] {
        let (px, py) = (LIP + 0.045, top - 0.070);
        let arm = [(px, py), (1.18, top - 0.105), (1.11, top - 0.150), (1.02, top - 0.180), (0.92, top - 0.205), (0.82, top - 0.245)];
        for d in [-0.011f32, 0.011] {
            o.fin(&arm, 0.046, z + d - 0.004, z + d + 0.004, HOUSING);
        }
        o.rod((px, py, z - 0.017), (px, py, z + 0.017), 0.021, HOUSING);
        o.bx((0.80, top - 0.235, z - 0.045), (0.98, top - 0.222, z + 0.045), ALU);
    }
    for i in 0..60 {
        let q = inner(edge, (i as f32 + 0.5) / 60.0 * TAU, 0.04) - pt(0.0, 0.0, 0.0);
        o.rod((edge, q.y, q.z), (edge + 0.003, q.y, q.z), 0.005, STEEL);
    }
    for deg in LATCHES {
        let q = inner(edge - 0.03, deg.to_radians(), 0.055) - pt(0.0, 0.0, 0.0);
        o.bx((edge - 0.06, q.y - 0.02, q.z - 0.02), (edge - 0.01, q.y + 0.02, q.z + 0.02), BLACK);
        o.bx((edge - 0.02, q.y - 0.006, q.z - 0.010), (edge + 0.016, q.y + 0.006, q.z + 0.010), STEEL);
    }
    for s in [-1.0f32, 1.0] {
        let b = ROD_B;
        o.bx((b.0 - 0.03, b.1 - 0.015, s * b.2 - 0.022), (b.0 + 0.03, b.1 + 0.05, s * b.2 + 0.022), ALU);
        o.part = Part::Radar.id();
        // okucie na grodzi, ze szpilką
        let a = ROD_A;
        o.bx((a.0 - 0.012, a.1 - 0.02, s * a.2 - 0.024), (FACE, a.1 + 0.02, s * a.2 - 0.012), ALU);
        o.bx((a.0 - 0.012, a.1 - 0.02, s * a.2 + 0.012), (FACE, a.1 + 0.02, s * a.2 + 0.024), ALU);
        o.bx((FACE - 0.032, a.1 - 0.05, s * a.2 - 0.04), (FACE - 0.02, a.1 + 0.05, s * a.2 + 0.04), ALU);
        // podpórka (położenie przy zamkniętej owiewce): rura, wysuwane ramię i czerwona blokada
        o.part = Part::Radar.id() | node::bits(N_ROD + if s > 0.0 { 0 } else { 1 });
        let at = |k: f32| (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k, s * a.2);
        o.rod(at(0.0), at(0.52), 0.014, BLACK);
        o.rod(at(0.50), at(0.56), 0.019, RED);
        o.rod(at(0.55), at(1.0), 0.009, STEEL);
        o.part = id;
    }
}

/// Lampy robocze przy otwartej owiewce: rozjaśniają gródź i napęd, które stoją w cieniu podniesionego nosa.
pub fn work_lamps(st: &PlaneState, world: Mat4) -> Vec<crate::render::SceneLight> {
    let k = st.radome.clamp(0.0, 1.0);
    if k < 0.05 {
        return Vec::new();
    }
    [(-0.55f32, 2.95f32, 1.15f32, 1.5f32), (-0.35, 3.05, -1.25, 0.9)]
        .into_iter()
        .map(|(x, y, z, p)| crate::render::SceneLight { pos: world.transform_point3(pt(x, y, z)), dir: Vec3::X, rgb: [1.0, 0.97, 0.92], power: p * k, cone: -2.0, range: 4.5 })
        .collect()
}

/// Środek przedniej strony płyty anteny (układ programu, bez położenia samolotu) przy kącie przemiatania
/// i pochyleniu (°) – stąd wychodzi wiązka w nakładce radaru.
pub fn radar_face(az: f32, tilt: f32) -> Vec3 {
    let (px, py) = PIVOT;
    (turn(az) * lean(tilt)).transform_point3(pt(px - DISH_ARM - 0.01, py, 0.0))
}

/// Obrót głowicy na boki (° w prawo, ku −z).
fn turn(az: f32) -> Mat4 {
    let c = pt(PIVOT.0, PIVOT.1, 0.0);
    hinge(c, c + Vec3::Y, -az.to_radians())
}

/// Pochylenie płyty (° w górę).
fn lean(tilt: f32) -> Mat4 {
    let c = pt(PIVOT.0, PIVOT.1, 0.0);
    hinge(c, c + Vec3::Z, -tilt.to_radians())
}

fn lift(open: f32) -> Mat4 {
    let top = pt(RADOME_X, fus_row(RADOME_X)[0] - 0.02, 0.0);
    hinge(top, top + Vec3::Z, -OPEN.to_radians() * open)
}

pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState, time: f32) {
    let open = st.radome.clamp(0.0, 1.0);
    let lifted = lift(open);
    out[node::RADOME as usize] = world * lifted;
    // podpórki: od grodzi do okucia w owiewce – obrót i wydłużenie wzdłuż osi
    for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
        let a = pt(ROD_A.0, ROD_A.1, s * ROD_A.2);
        let b0 = pt(ROD_B.0, ROD_B.1, s * ROD_B.2);
        let b1 = lifted.transform_point3(b0);
        let (d0, d1) = (b0 - a, b1 - a);
        let to_x = Quat::from_rotation_arc(d0.normalize(), Vec3::X);
        let stretch = Mat4::from_quat(to_x.inverse()) * Mat4::from_scale(Vec3::new(d1.length() / d0.length(), 1.0, 1.0)) * Mat4::from_quat(to_x);
        let swing = Mat4::from_quat(Quat::from_rotation_arc(d0.normalize(), d1.normalize()));
        out[N_ROD as usize + i] = world * Mat4::from_translation(a) * swing * stretch * Mat4::from_translation(-a);
    }
    // w laboratorium kąty z jego zegara; na pokaz (podniesiona owiewka) ±60° co 6 s z lekkim pochylaniem
    let [az, tilt] = st.radar.unwrap_or([60.0 * (time * TAU / 6.0).sin() * open, 7.0 * (time * TAU / 17.0).sin() * open]);
    out[N_HEAD as usize] = world * turn(az);
    out[node::ANTENNA as usize] = world * turn(az) * lean(tilt);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn antenna_clears_radome_and_bulkhead() {
        // brzeg płyty przy pełnym wychyleniu (±80°) i pochyleniu (±10°): w owiewce i przed grodzią
        for az in [-80.0f32, -45.0, 0.0, 45.0, 80.0] {
            for tilt in [-10.0f32, 0.0, 10.0] {
                let m = turn(az) * lean(tilt);
                for i in 0..24 {
                    let a = i as f32 / 24.0 * TAU;
                    let q = m.transform_point3(pt(PIVOT.0 - DISH_ARM, PIVOT.1 + DISH_R * a.cos(), (DISH_R * a.sin()).clamp(-DISH_W, DISH_W))) - pt(0.0, 0.0, 0.0);
                    assert!(q.x < FACE - 0.012, "gródź: {az} {tilt} {q:?}");
                    let yc = fus_row(q.x)[3];
                    let t = q.z.atan2(q.y - yc);
                    let (y, z) = fus_shell(q.x, t);
                    assert!((q.y - yc).hypot(q.z) < (y - yc).hypot(z) - 0.04, "owiewka: {az} {tilt} {q:?}");
                }
            }
        }
    }

    #[test]
    fn rods_reach_the_radome() {
        for open in [0.0f32, 0.5, 1.0] {
            let mut out = [Mat4::IDENTITY; node::COUNT];
            pose(&mut out, Mat4::IDENTITY, &PlaneState { radome: open, ..Default::default() }, 0.0);
            let b = v(ROD_B);
            let want = out[node::RADOME as usize].transform_point3(b);
            assert!((out[N_ROD as usize].transform_point3(b) - want).length() < 1e-3);
        }
    }
}
