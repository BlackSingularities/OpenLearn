//! Warianty rodziny A320 – tylko dla modułu „Warianty”. Cały program używa jednego zestawu domyślnego
//! (A320ceo, CFM56-5B, wingtip fence); tutaj powstaje z niego przekształcona kopia siatki:
//!
//! - długość kadłuba: odcinki walcowej części (po jednej ramie z oknem, 0,538 m) dokładane albo wycinane
//!   przed skrzydłem (od 6,95 m) i za nim (do 22,20 m) – jak w prawdziwych A318, A319 i A321;
//! - wyższy statecznik pionowy A318 (+0,8 m);
//! - silniki: V2500 oraz LEAP-1A i PW1100G (neo) jako przeskalowana wzdłuż własnej osi gondola CFM56 –
//!   pokazuje różnicę proporcji, nie odwzorowuje szczegółów tych silników;
//! - sharklety zamiast wingtip fence, dodatkowe drzwi A321 i liczba wyjść nad skrzydłem.
//!
//! Części ruchome (węzły) dostają to samo przekształcenie `a[n]`, a ich macierze z `Plane::pose` są nim
//! sprzęgane (`conjugate`), więc stery, drzwi i wirniki działają w każdym wariancie.

use glam::{Mat4, Vec3};

use super::a320::{engine_inlet, node, Light, Part, Plane, DX, DY};
use super::a320_skin::{extra_doors, EXIT_X, WINDOW_Y_PUB};
use crate::geom::{Mat, MeshBuilder, Vertex, F_SKIN};

/// Rozstaw ram (okien) w walcowej części kadłuba.
pub const FRAME: f32 = 0.538;
/// Cięcie przednie i tylne (układ pomiarów): w połowie między oknami.
const CUT_F: f32 = 6.95;
const CUT_A: f32 = 22.20;
/// Statecznik pionowy: nasada i wierzchołek (wysokość w układzie pomiarów).
const FIN_ROOT: f32 = 5.6;
const FIN_TOP: f32 = 11.944;
/// Drzwi A321 przed i za skrzydłem (x, układ pomiarów).
const A321_DOORS: [f32; 2] = [12.34, 20.575];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    Cfm56,
    V2500,
    Leap1a,
    Pw1100g,
}

impl Engine {
    /// Skala gondoli: (wzdłuż osi, promieniowo).
    fn scale(self) -> (f32, f32) {
        match self {
            Engine::Cfm56 => (1.0, 1.0),
            Engine::V2500 => (1.22, 0.97),
            Engine::Leap1a => (1.06, 1.14),
            Engine::Pw1100g => (1.04, 1.19),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub name: &'static str,
    /// Ramy dołożone (+) albo wycięte (−) przed i za skrzydłem.
    pub fwd: i32,
    pub aft: i32,
    /// Statecznik pionowy wyższy o (m).
    pub fin: f32,
    pub engine: Engine,
    pub sharklet: bool,
    /// Drzwi 2 i 3 przy skrzydle zamiast wyjść nad skrzydłem (A321).
    pub a321_doors: bool,
    /// Pary wyjść nad skrzydłem (0–2).
    pub exits: usize,
}

const fn spec(name: &'static str, fwd: i32, aft: i32, fin: f32, engine: Engine, sharklet: bool, a321_doors: bool, exits: usize) -> Spec {
    Spec { name, fwd, aft, fin, engine, sharklet, a321_doors, exits }
}

/// Warianty pokazywane w module (numer – parametr zakładki `EP::Variant`). 0 – zestaw domyślny.
pub const SPECS: [Spec; 8] = [
    spec("A320ceo", 0, 0, 0.0, Engine::Cfm56, false, false, 2),
    spec("A318", -6, -5, 0.8, Engine::Cfm56, false, false, 1),
    spec("A319", -4, -3, 0.0, Engine::Cfm56, false, false, 1),
    spec("A321ceo", 8, 5, 0.0, Engine::Cfm56, false, true, 0),
    spec("A320ceo V2500", 0, 0, 0.0, Engine::V2500, false, false, 2),
    spec("A320neo LEAP-1A", 0, 0, 0.0, Engine::Leap1a, true, false, 2),
    spec("A320neo PW1100G", 0, 0, 0.0, Engine::Pw1100g, true, false, 2),
    spec("A321neo", 8, 5, 0.0, Engine::Leap1a, true, true, 0),
];

/// Długość kadłuba wariantu (m) – do testów i podpisów.
pub fn length(s: &Spec) -> f32 {
    37.57 + (s.fwd + s.aft) as f32 * FRAME
}

/// Pierścienie kadłuba wymagane na granicach odcinków (układ pomiarów).
pub fn stations() -> Vec<f32> {
    let mut v: Vec<f32> = (0..=6).map(|k| CUT_F + k as f32 * FRAME).collect();
    v.extend((-1..=5).map(|k| CUT_A + k as f32 * FRAME));
    v
}

/// Przekształcony model wariantu.
pub struct Built {
    pub mesh: MeshBuilder,
    pub lamps: Vec<(Vec3, [u8; 3], u32)>,
    pub lights: Vec<Light>,
    /// Przekształcenie węzłów (układ samolotu): macierz pozy węzła `n` to `world·a[n]·local·a[n]⁻¹`.
    pub a: Vec<Mat4>,
}

impl Built {
    /// Pozy węzłów wariantu z póz modelu domyślnego.
    pub fn conjugate(&self, nodes: &mut [Mat4]) {
        let world = nodes[node::WORLD as usize];
        let wi = world.inverse();
        for (n, a) in self.a.iter().enumerate() {
            if *a != Mat4::IDENTITY && n != node::WORLD as usize {
                nodes[n] = world * *a * wi * nodes[n] * a.inverse();
            }
        }
    }
}

/// Przesunięcia wzdłuż kadłuba (układ pomiarów).
struct Plan {
    /// Długość dołożona (+) albo wycięta (−) z przodu i z tyłu.
    lf: f32,
    la: f32,
    nf: i32,
    na: i32,
}

impl Plan {
    /// Przesunięcie części niepowtarzalnych (podwozie, światła, kokpit, usterzenie) w miejscu `x`.
    fn unique(&self, x: f32) -> f32 {
        if x < CUT_F {
            -self.lf
        } else if x > CUT_A {
            if self.la >= 0.0 {
                self.la
            } else if x > CUT_A - self.la {
                self.la
            } else {
                0.0
            }
        } else {
            0.0
        }
    }

    /// Kopie powtarzalnej części kadłuba (poszycie, okna, kabina) w miejscu `x`: przesunięcia (puste – wycięte).
    fn periodic(&self, x: f32, out: &mut Vec<f32>) {
        out.clear();
        if x < CUT_F {
            out.push(-self.lf);
        } else if x < CUT_F + FRAME && self.nf > 0 {
            out.extend((0..=self.nf).map(|k| -(k as f32) * FRAME));
        } else if x < CUT_F - self.lf && self.nf < 0 {
        } else if x > CUT_A {
            if self.la >= 0.0 {
                out.push(self.la);
            } else if x > CUT_A - self.la {
                out.push(self.la);
            }
        } else if x > CUT_A - FRAME && self.na > 0 {
            out.extend((0..=self.na).map(|k| k as f32 * FRAME));
        } else {
            out.push(0.0);
        }
    }
}

/// Przekształcenie zależne od miejsca (przed przesunięciem): statecznik pionowy i gondole silników.
#[derive(Clone, Copy)]
struct Shape {
    fin_k: f32,
    eng: (f32, f32),
    inlet: Vec3,
}

impl Shape {
    fn fin(&self) -> Mat4 {
        let r = FIN_ROOT + DY;
        Mat4::from_translation(Vec3::Y * r) * Mat4::from_scale(Vec3::new(1.0, self.fin_k, 1.0)) * Mat4::from_translation(-Vec3::Y * r)
    }
    fn engine(&self, side: f32) -> Mat4 {
        let c = Vec3::new(self.inlet.x, self.inlet.y, self.inlet.z * side);
        Mat4::from_translation(c) * Mat4::from_scale(Vec3::new(self.eng.0, self.eng.1, self.eng.1)) * Mat4::from_translation(-c)
    }
    /// Przekształcenie punktu `p` części `part` (bez węzła).
    fn at(&self, p: Vec3, part: u32) -> Option<Mat4> {
        if part == Part::Engine.id() && self.eng != (1.0, 1.0) {
            Some(self.engine(p.z.signum()))
        } else if part == Part::Tail.id() && self.fin_k != 1.0 && p.y > FIN_ROOT + DY && p.z.abs() < 0.5 {
            Some(self.fin())
        } else {
            None
        }
    }
}

/// Części przy skrzydle zostają na miejscu: skrzydło, silniki i wszystko poza obrysem kadłuba
/// (podwozie główne, światła końcówek) – oprócz usterzenia.
fn on_wing(part: u32, p: Vec3) -> bool {
    part == Part::Wing.id() || part == Part::Engine.id() || (part != Part::Tail.id() && p.z.abs() > 2.2)
}

/// Węzły rozłożone wzdłuż całej kabiny (maski tlenowe, ich przewody i klapki): ruch nie zależy od miejsca
/// na długości, więc rzędy są przesuwane i powielane jak reszta kabiny, a poza węzła zostaje bez zmian.
fn along_cabin(n: u32) -> bool {
    use super::a320_air::{N_HOSE, N_LID, N_MASKS};
    n == N_MASKS || n == N_HOSE || n == N_LID || n == N_LID + 1
}

fn normal_of(m: &Mat4, n: [f32; 3]) -> [f32; 3] {
    let t = m.inverse().transpose().transform_vector3(Vec3::from(n));
    t.normalize_or(Vec3::from(n)).to_array()
}

/// Wariant `spec` z modelu domyślnego.
pub fn build(base: &Plane, s: &Spec) -> Built {
    let plan = Plan { lf: s.fwd as f32 * FRAME, la: s.aft as f32 * FRAME, nf: s.fwd, na: s.aft };
    let shape = Shape { fin_k: (FIN_TOP - FIN_ROOT + s.fin) / (FIN_TOP - FIN_ROOT), eng: s.engine.scale(), inlet: engine_inlet() };
    // elementy dodatkowe: sharklety, drzwi A321
    let mut extra = MeshBuilder::default();
    if s.sharklet {
        let mat = Mat::new(0xd9dce0, 0.45);
        for p in super::a320::sharklet() {
            extra.add(&p, mat, Part::Wing.id() | node::bits(node::SHARKLET));
            extra.add(&p.mirrored_z(), mat, Part::Wing.id() | node::bits(node::SHARKLET + 1));
        }
    }
    if s.a321_doors {
        extra_doors(&mut extra, &A321_DOORS);
    }
    let sources = [&base.mesh, &extra];
    let mx = |p: Vec3| p.x - DX;
    let tri_c = |m: &MeshBuilder, t: &[u32]| (Vec3::from(m.verts[t[0] as usize].pos) + Vec3::from(m.verts[t[1] as usize].pos) + Vec3::from(m.verts[t[2] as usize].pos)) / 3.0;
    let doors = Part::Doors.id();
    let window_y = WINDOW_Y_PUB + DY;
    // trójkąty usuwane w tym wariancie
    let dropped = |m: &MeshBuilder, t: &[u32]| -> bool {
        let v = &m.verts[t[0] as usize];
        let (part, n) = (v.part & 0xff, node::of(v.part) as u32);
        let c = tri_c(m, t);
        if s.sharklet && (n == node::FENCE || n == node::FENCE + 1) {
            return true;
        }
        if part == doors && n == node::STATIC && (c.y - (4.45 + DY)).abs() < 0.6 {
            if let Some(k) = EXIT_X.iter().position(|&e| (mx(c) - e).abs() < 0.32) {
                return k >= s.exits;
            }
        }
        if s.a321_doors && part == Part::Fuselage.id() && v.part & F_SKIN == 0 && (c.y - window_y).abs() < 0.25 {
            return A321_DOORS.iter().any(|&d| (mx(c) - d).abs() < 0.45);
        }
        false
    };

    // drzwi i luki: grupy (przedziały x zachodzące na siebie) przesuwane w całości, bez nakładania się
    let mut spans: Vec<(f32, f32)> = Vec::new();
    for m in sources {
        for t in m.idx.chunks(3) {
            if m.verts[t[0] as usize].part & 0xff == doors && !dropped(m, t) {
                let xs = [0, 1, 2].map(|k| m.verts[t[k] as usize].pos[0] - DX);
                spans.push((xs.iter().copied().fold(f32::MAX, f32::min), xs.iter().copied().fold(f32::MIN, f32::max)));
            }
        }
    }
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut groups: Vec<(f32, f32, f32)> = Vec::new(); // (min, max, przesunięcie)
    for (a, b) in spans {
        match groups.last_mut() {
            Some(g) if a <= g.1 + 0.01 => g.1 = g.1.max(b),
            _ => groups.push((a, b, 0.0)),
        }
    }
    let mut prev = f32::MIN;
    for g in groups.iter_mut() {
        let c = 0.5 * (g.0 + g.1);
        let mut shift = if c < CUT_F {
            -plan.lf
        } else if c > CUT_A {
            plan.la
        } else {
            0.0
        };
        // po wycięciu z tyłu luki nie wchodzą przed cięcie (na owiewkę skrzydła)
        if plan.la < 0.0 && c > CUT_A {
            shift = shift.max(CUT_A - g.0);
        }
        if g.0 + shift < prev + 0.2 {
            shift = prev + 0.2 - g.0;
        }
        g.2 = shift;
        prev = g.1 + shift;
    }
    let door_shift = |x: f32| groups.iter().find(|g| x >= g.0 - 0.01 && x <= g.1 + 0.01).map_or(0.0, |g| g.2);

    // węzły: przesunięcie z położenia środka (drzwi – z grupy) i kształt części
    let mut sum = vec![(Vec3::ZERO, 0u32, 0u32); node::COUNT];
    for m in sources {
        for t in m.idx.chunks(3) {
            let v = &m.verts[t[0] as usize];
            let n = node::of(v.part);
            if n != 0 {
                sum[n].0 += tri_c(m, t);
                sum[n].1 += 1;
                sum[n].2 = v.part & 0xff;
            }
        }
    }
    let mut a = vec![Mat4::IDENTITY; node::COUNT];
    for (n, &(c, k, part)) in sum.iter().enumerate() {
        if k == 0 || along_cabin(n as u32) {
            continue;
        }
        let c = c / k as f32;
        let shift = if part == doors {
            door_shift(mx(c))
        } else if on_wing(part, c) {
            0.0
        } else {
            plan.unique(mx(c))
        };
        let shp = shape.at(c, part).unwrap_or(Mat4::IDENTITY);
        a[n] = Mat4::from_translation(Vec3::X * shift) * shp;
    }

    // siatka: wierzchołki powielane osobno dla każdego przesunięcia
    let mut mesh = MeshBuilder::default();
    let mut classes: Vec<(f32, usize, Vec<u32>)> = Vec::new();
    let mut shifts = Vec::new();
    for (si, m) in sources.iter().enumerate() {
        let periodic_part = |p: u32| p == Part::Fuselage.id() || p == Part::Cabin.id() || p == Part::Hold.id();
        for t in m.idx.chunks(3) {
            if dropped(m, t) {
                continue;
            }
            let v0 = &m.verts[t[0] as usize];
            let (part, n) = (v0.part & 0xff, node::of(v0.part));
            let c = tri_c(m, t);
            if n != 0 && !along_cabin(n as u32) {
                shifts.clear();
                shifts.push(f32::NAN); // węzeł: przekształcenie a[n]
            } else if part == doors {
                shifts.clear();
                shifts.push(door_shift(mx(c)));
            } else if on_wing(part, c) {
                shifts.clear();
                shifts.push(0.0);
            } else if periodic_part(part) {
                plan.periodic(mx(c), &mut shifts);
            } else {
                shifts.clear();
                shifts.push(plan.unique(mx(c)));
            }
            for &sh in &shifts {
                let ci = match classes.iter().position(|c| (c.0 == sh || (c.0.is_nan() && sh.is_nan())) && c.1 == si) {
                    Some(i) => i,
                    None => {
                        classes.push((sh, si, vec![u32::MAX; m.verts.len()]));
                        classes.len() - 1
                    }
                };
                let mut tri = [0u32; 3];
                for k in 0..3 {
                    let o = t[k] as usize;
                    let slot = classes[ci].2[o];
                    tri[k] = if slot != u32::MAX {
                        slot
                    } else {
                        let v = m.verts[o];
                        let p = Vec3::from(v.pos);
                        let mt = if sh.is_nan() { a[n] } else { Mat4::from_translation(Vec3::X * sh) * shape.at(p, part).unwrap_or(Mat4::IDENTITY) };
                        let nv = Vertex { pos: mt.transform_point3(p).to_array(), nrm: normal_of(&mt, v.nrm), ..v };
                        mesh.verts.push(nv);
                        let id = (mesh.verts.len() - 1) as u32;
                        classes[ci].2[o] = id;
                        id
                    };
                }
                mesh.idx.extend(tri);
            }
        }
    }

    // światła: w układzie węzła albo (węzeł 0) według miejsca
    let point = |p: Vec3, n: u32| {
        if n != 0 {
            a[n as usize].transform_point3(p)
        } else if on_wing(0, p) {
            p
        } else {
            p + Vec3::X * plan.unique(mx(p))
        }
    };
    let lamps = base.lamps.iter().map(|&(p, c, n)| (point(p, n), c, n)).collect();
    let lights = base
        .lights
        .iter()
        .map(|l| {
            let mut l = *l;
            l.pos = point(l.pos, l.node);
            if l.node != 0 {
                l.dir = a[l.node as usize].transform_vector3(l.dir).normalize_or(l.dir);
            }
            l
        })
        .collect();
    Built { mesh, lamps, lights, a }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn extent(m: &MeshBuilder, part: u32) -> (f32, f32) {
        m.verts.iter().filter(|v| v.part & 0xff == part).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.pos[0]), b.max(v.pos[0])))
    }

    /// Maski tlenowe przesuwają się z kabiną i nie wychodzą przez zwężający się ogon.
    #[test]
    fn masks_move_with_the_cabin() {
        let base = Plane::build();
        let end = |m: &MeshBuilder| m.verts.iter().filter(|v| node::of(v.part) as u32 == super::super::a320_air::N_MASKS).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.pos[0]), b.max(v.pos[0])));
        let (b0, b1) = end(&base.mesh);
        for s in SPECS.iter().skip(1) {
            let (v0, v1) = end(&build(&base, s).mesh);
            assert!((v0 - b0 + s.fwd as f32 * FRAME).abs() < 0.01, "{}: przód {v0}", s.name);
            assert!((v1 - b1 - s.aft as f32 * FRAME).abs() < 0.01, "{}: tył {v1}", s.name);
        }
    }

    #[test]
    fn variants_change_length_and_keep_parts() {
        let base = Plane::build();
        let (b0, b1) = extent(&base.mesh, Part::Fuselage.id());
        for s in SPECS.iter().skip(1) {
            let v = build(&base, s);
            let (v0, v1) = extent(&v.mesh, Part::Fuselage.id());
            let d = (v1 - v0) - (b1 - b0);
            let want = (s.fwd + s.aft) as f32 * FRAME;
            assert!((d - want).abs() < 0.05, "{}: długość zmieniona o {d}, oczekiwane {want}", s.name);
            assert!(v.mesh.idx.len() > base.mesh.idx.len() / 2, "{}: zgubione trójkąty", s.name);
            assert!(v.mesh.idx.iter().all(|&i| (i as usize) < v.mesh.verts.len()));
        }
    }

    #[test]
    fn wing_stays_in_place() {
        let base = Plane::build();
        let v = build(&base, &SPECS[3]);
        let (w0, w1) = extent(&base.mesh, Part::Wing.id());
        let (x0, x1) = extent(&v.mesh, Part::Wing.id());
        assert!((w0 - x0).abs() < 1e-3 && (w1 - x1).abs() < 1e-3);
    }
}
