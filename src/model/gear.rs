//! Podwozie A350-1000 (jak w dawnej wersji): golenie główne z amortyzatorem olejowo-gazowym (cylinder,
//! chromowane tłoczysko, dławnica), czop przegubu, nożyce liczone ze skoku amortyzatora, składany zastrzał
//! boczny z zamkiem i sprężynami, siłownik chowania (cylinder w skrzydle, tłoczysko na goleni), osłona na goleni
//! zamykająca szczelinę w skrzydle, przewody i węże hydrauliczne, wózek z kutą belką, widełkami, piastami,
//! rozdzielaczami i przewodami hamulców, drążkami reakcyjnymi, uchem holowniczym, siłownikiem ustawiającym
//! wózek i tylną osią skrętną; koła z bieżnikiem, felgą ze szprychami, piastą ze śrubami i hamulcami węglowymi.
//! Przednie: goleń z kołnierzem sterowania i siłownikami skrętu, zastrzał, nożyce, ucho holownicze, reflektory.
//! Drzwi wnęk (główne w owiewce, przednie dwie pary) i ciemne wnęki widoczne, gdy drzwi są otwarte.
//!
//! Model budowany dla lewej goleni głównej; prawa to odbicie (siatka i macierze węzłów: S·M·S).

use glam::{Mat4, Quat, Vec3};

use super::a350::{fair_sec, fus_sec, node, wing_pt, Part, GROUND};
use crate::geom::{smooth, Mat, MeshBuilder, Piece};

/// Goleń główna lewa: oś (x, z), przegub w skrzydle (y), dół cylindra, środek kół.
pub const MX: f32 = 1.3;
pub const MZ: f32 = 5.37;
pub const TOP: f32 = -1.62;
const CYL_END: f32 = -4.0;
const WY: f32 = GROUND + 0.7;
/// Kąt obrotu goleni głównej przy chowaniu (do środka kadłuba).
const SWING: f32 = 79.0 * std::f32::consts::PI / 180.0;
/// Promienie kół: głównych i przednich (m).
pub const R_MAIN: f32 = 0.7;
pub const R_NOSE: f32 = 0.53;
/// Pełny skok amortyzatora od postoju do lotu (m).
pub const STROKE_AIR: f32 = 0.46;

/// Goleń przednia: oś skrętu (x), przegub (y), środek kół (y).
pub const NX: f32 = -31.4;
const NL: f32 = NX - 0.06;
const NP: f32 = -1.95;
const NY: f32 = GROUND + 0.53;
/// Reflektor kołowania na goleni przedniej.
pub const TAXI_LAMP: Vec3 = Vec3::new(NL - 0.245, -3.85, 0.12);

/// Wnęka podwozia głównego w owiewce (x) i drzwi: od osi kadłuba (z0) po bok owiewki (kąt a1 od grzbietu).
const BAY_X: (f32, f32) = (MX - 2.25, MX + 2.25);
const BAY_Z0: f32 = 0.15;
const BAY_A1: f32 = 1.45;
/// Wnęka przednia: przód, podział drzwi, tył (x) i półszerokość (z).
const NB: (f32, f32, f32, f32) = (-35.0 + super::a350::FWD, -31.95, -31.0, 0.56);

const GREY: Mat = Mat::metal(0xb9bfc7, 0.6);
const STEEL: Mat = Mat::metal(0xa4adb7, 0.7);
const CHROME: Mat = Mat::metal(0xe6ebf0, 0.9);
const DARK: Mat = Mat::metal(0x3d434b, 0.45);
const TYRE: Mat = Mat::new(0x1b1e22, 0.12);
const GROOVE: Mat = Mat::new(0x0a0c0e, 0.05);
const RIM: Mat = Mat::metal(0xc9cfd6, 0.7);
const RIM_FACE: Mat = Mat::new(0x2a2f35, 0.3);
const SPOKE: Mat = Mat::metal(0xd6dbe1, 0.7);
const HUB: Mat = Mat::metal(0xe2e6ea, 0.75);
const BRAKE: Mat = Mat::metal(0x2b2f35, 0.4);
const CALIPER: Mat = Mat::metal(0x9aa2ab, 0.55);
const PISTON: Mat = Mat::metal(0xb9c0c8, 0.6);
const MANIFOLD: Mat = Mat::metal(0x8b939c, 0.5);
const ROD: Mat = Mat::metal(0x7c848e, 0.5);
const PIPE: Mat = Mat::metal(0x3b4048, 0.4);
const HOSE: Mat = Mat::new(0x2a2e34, 0.25);
const CABLE: Mat = Mat::new(0x11151a, 0.2);
const SPRING: Mat = Mat::metal(0xc9ced4, 0.7);
const LENS: Mat = Mat::new(0xf2f6fa, 0.95);
const BELLY: Mat = Mat::new(0xd6dadf, 0.45);
const WING: Mat = Mat::new(0xd3d8de, 0.45);
const PAINT: Mat = Mat::new(0xeef1f4, 0.62);
const BAY: Mat = Mat::new(0x0d1013, 0.1);
const SEAM: Mat = Mat::new(0x59616a, 0.2);

fn id(n: u32) -> u32 {
    Part::Gear.id() | (n << 16)
}

/// Pisze do modelu z opcjonalnym odbiciem lustrzanym (prawa goleń).
struct G<'a> {
    m: &'a mut MeshBuilder,
    mirror: bool,
}

impl G<'_> {
    fn add(&mut self, p: &Piece, mat: Mat, n: u32) {
        if self.mirror {
            self.m.add(&p.mirrored_z(), mat, id(n));
        } else {
            self.m.add(p, mat, id(n));
        }
    }
    fn all(&mut self, ps: Vec<Piece>, mat: Mat, n: u32) {
        for p in &ps {
            self.add(p, mat, n);
        }
    }
    fn rod(&mut self, a: Vec3, b: Vec3, r: f32, mat: Mat, n: u32) {
        self.add(&Piece::tube(a, b, r, if r > 0.08 { 24 } else { 12 }), mat, n);
    }
    /// Sworzeń / walec o osi `axis` (domyślnie poprzecznej, wzdłuż z).
    fn pin(&mut self, c: Vec3, axis: Vec3, r: f32, len: f32, mat: Mat, n: u32) {
        self.add(&Piece::cylinder(c, axis, r, len, if r > 0.08 { 24 } else { 12 }), mat, n);
    }
    fn cube(&mut self, c: Vec3, half: Vec3, mat: Mat, n: u32) {
        self.all(Piece::cuboid(c, half), mat, n);
    }
    /// Łamana z rurek z kulkami na załamaniach.
    fn pipe(&mut self, pts: &[Vec3], r: f32, mat: Mat, n: u32) {
        for w in pts.windows(2) {
            self.add(&Piece::tube(w[0], w[1], r, 8), mat, n);
        }
        for q in &pts[1..pts.len() - 1] {
            self.add(&Piece::sphere(*q, r, 4), mat, n);
        }
    }
    /// Elastyczny wąż: krzywa Catmulla-Roma przez punkty.
    fn hose(&mut self, pts: &[Vec3], r: f32, mat: Mat, n: u32) {
        let mut c = Vec::new();
        for i in 0..pts.len() - 1 {
            let p0 = pts[i.saturating_sub(1)];
            let (p1, p2) = (pts[i], pts[i + 1]);
            let p3 = pts[(i + 2).min(pts.len() - 1)];
            for k in 0..12 {
                let t = k as f32 / 12.0;
                let (t2, t3) = (t * t, t * t * t);
                c.push(0.5 * (2.0 * p1 + (p2 - p0) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2 + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3));
            }
        }
        c.push(*pts.last().unwrap());
        self.add(&sweep(&c, r, 6), mat, n);
    }
    /// Sprężyna śrubowa między a i b.
    fn spring(&mut self, a: Vec3, b: Vec3, rad: f32, turns: usize, n: u32) {
        let ax = (b - a).normalize();
        let u = ax.any_orthonormal_vector();
        let w = ax.cross(u);
        let k = turns * 12;
        let pts: Vec<Vec3> = (0..=k)
            .map(|i| {
                let t = i as f32 / k as f32;
                let ang = t * turns as f32 * std::f32::consts::TAU;
                a + (b - a) * t + (u * ang.cos() + w * ang.sin()) * rad
            })
            .collect();
        self.add(&sweep(&pts, 0.007, 4), SPRING, n);
    }
    /// Bryła obrotowa wokół osi z przez `c`: profil (z, r).
    fn rev_z(&mut self, c: Vec3, prof: &[(f32, f32)], seg: usize, mat: Mat, n: u32) {
        let p = Piece::revolve(prof, seg, Vec3::ZERO).transformed(|q| c + Vec3::new(q.y, q.z, q.x));
        self.add(&p, mat, n);
    }
    /// Pierścień (torus) wokół osi z: promień R, grubość r, w odległości `dz` od środka.
    fn ring_z(&mut self, c: Vec3, rr: f32, r: f32, seg: usize, mat: Mat, n: u32) {
        let prof: Vec<(f32, f32)> = (0..=6)
            .map(|k| {
                let a = k as f32 / 6.0 * std::f32::consts::TAU;
                (r * a.cos(), rr + r * a.sin())
            })
            .collect();
        self.rev_z(c, &prof, seg, mat, n);
    }
}

/// Rura wzdłuż łamanej (ramki przenoszone wzdłuż krzywej).
fn sweep(pts: &[Vec3], r: f32, seg: usize) -> Piece {
    let mut rows = Vec::with_capacity(pts.len());
    let mut nrm = Vec3::ZERO;
    for i in 0..pts.len() {
        let t = (pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::X);
        nrm = if i == 0 { t.any_orthonormal_vector() } else { (nrm - t * nrm.dot(t)).normalize_or(t.any_orthonormal_vector()) };
        let b = t.cross(nrm);
        rows.push((0..seg).map(|k| {
            let a = k as f32 / seg as f32 * std::f32::consts::TAU;
            pts[i] + (nrm * a.cos() + b * a.sin()) * r
        }).collect::<Vec<_>>());
    }
    Piece::loft(&rows, true)
}

/// Prostopadłościan obrócony: środek, osie (jednostkowe) i półwymiary.
fn obox(c: Vec3, ax: [Vec3; 3], h: Vec3) -> Vec<Piece> {
    let m = Mat4::from_cols(ax[0].extend(0.0), ax[1].extend(0.0), ax[2].extend(0.0), c.extend(1.0));
    Piece::cuboid(Vec3::ZERO, h).into_iter().map(|p| p.transformed(|q| m.transform_point3(q))).collect()
}

/// Koło: opona z rowkami bieżnika, felga ze szprychami, piasta ze śrubami, od strony wózka hamulec z tłoczkami.
/// Oś koła wzdłuż z, `hub` – strona zewnętrzna (+1 / −1), `brake` – koło główne z hamulcem węglowym.
/// Opona, felga i piasta toczą się na węźle `nr`; obudowa hamulca z tłoczkami zostaje na osi (węzeł `n`).
fn wheel(g: &mut G, c: Vec3, r: f32, w: f32, hub: f32, brake: bool, n: u32, nr: u32) {
    let hw = w / 2.0;
    let ri = r * 0.6;
    let rc = (hw * 0.6).min(r * 0.2);
    let mut prof = vec![(-hw * 0.82, ri)];
    for i in 0..=8 {
        let t = -std::f32::consts::FRAC_PI_2 + i as f32 / 8.0 * std::f32::consts::FRAC_PI_2;
        prof.push((-hw + rc + t.sin() * rc, r - rc + t.cos() * rc));
    }
    for i in 0..=8 {
        let t = i as f32 / 8.0 * std::f32::consts::FRAC_PI_2;
        prof.push((hw - rc + t.sin() * rc, r - rc + t.cos() * rc));
    }
    prof.push((hw * 0.82, ri));
    g.rev_z(c, &prof, 44, TYRE, nr);
    // cztery rowki wzdłuż obwodu (opony lotnicze nie mają poprzecznego wzoru)
    for u in [-0.3f32, -0.1, 0.1, 0.3] {
        g.ring_z(c + Vec3::Z * u * w, r + 0.001, 0.009, 56, GROOVE, nr);
    }
    // felga: obręcz, ciemne wnętrze, szprychy, kołnierz
    g.rev_z(c, &[(-0.42 * w, ri * 1.01), (0.42 * w, ri * 1.01)], 40, RIM, nr);
    let face = c + Vec3::Z * hub * w * 0.36;
    g.rev_z(face, &[(0.0, 0.0), (0.0, ri * 0.98)], 40, RIM_FACE, nr);
    let sp = c + Vec3::Z * hub * w * 0.375;
    for i in 0..12 {
        let t = i as f32 / 12.0 * std::f32::consts::TAU;
        let rad = Vec3::new(t.cos(), t.sin(), 0.0);
        let tan = Vec3::new(-t.sin(), t.cos(), 0.0);
        g.all(obox(sp + rad * ri * 0.62, [rad, tan, Vec3::Z], Vec3::new(ri * 0.36, ri * 0.065, 0.015)), SPOKE, nr);
    }
    g.ring_z(sp, ri * 0.97, 0.025, 40, SPOKE, nr);
    // piasta z kołpakiem i dziesięcioma śrubami
    let a = hub * w * 0.4;
    g.rev_z(c, &[(a - 0.045 * hub, r * 0.24), (a + 0.045 * hub, r * 0.17), (a + 0.045 * hub, 0.0)], 28, HUB, nr);
    g.rev_z(c, &[(a + 0.045 * hub, r * 0.12), (a + 0.085 * hub, r * 0.08), (a + 0.085 * hub, 0.0)], 20, STEEL, nr);
    for i in 0..10 {
        let t = i as f32 / 10.0 * std::f32::consts::TAU;
        g.pin(c + Vec3::new(t.cos() * r * 0.205, t.sin() * r * 0.205, hub * w * 0.43), Vec3::Z, 0.016, 0.05, DARK, nr);
    }
    if brake {
        // pakiet tarcz węglowych i obudowa tłoczków od strony wózka
        g.pin(c - Vec3::Z * hub * w * 0.12, Vec3::Z, ri * 0.92, w * 0.62, BRAKE, n);
        g.pin(c - Vec3::Z * hub * w * 0.46, Vec3::Z, ri * 0.78, 0.08, CALIPER, n);
        for i in 0..8 {
            let t = i as f32 / 8.0 * std::f32::consts::TAU;
            g.pin(c + Vec3::new(t.cos() * ri * 0.62, t.sin() * ri * 0.62, -hub * w * 0.5), Vec3::Z, 0.035, 0.06, PISTON, n);
        }
    } else {
        g.rev_z(c - Vec3::Z * hub * w * 0.36, &[(0.0, 0.0), (0.0, ri * 0.98)], 40, RIM_FACE, nr);
    }
}

/* ------------------------------------------------------------------ punkty kinematyki (goleń lewa, postój) */

/// Nożyce: górny przegub na cylindrze, dolny na tłoczysku, kolano z przodu goleni.
fn torque_pts() -> (Vec3, Vec3, Vec3) {
    let u = Vec3::new(MX - 0.24, CYL_END + 0.12, MZ);
    let p = Vec3::new(MX - 0.18, WY + 0.25, MZ);
    let k = Vec3::new(MX - 0.95, (u.y + p.y) / 2.0, MZ);
    (u, k, p)
}
/// Zastrzał boczny: zawieszenie w konstrukcji skrzydła, kolano, punkt na goleni.
fn stay_pts() -> (Vec3, Vec3, Vec3) {
    (Vec3::new(MX + 0.3, -1.95, MZ - 1.15), Vec3::new(MX + 0.2, -3.05, MZ - 1.1), Vec3::new(MX, -3.6, MZ - 0.18))
}
/// Siłownik chowania: cylinder zawieszony w skrzydle (a), ucho na goleni (b), długość cylindra.
fn ret_pts() -> (Vec3, Vec3, f32) {
    (Vec3::new(MX - 0.3, TOP + 0.3, MZ + 0.9), Vec3::new(MX - 0.3, TOP - 1.0, MZ), 1.1)
}
/// Zawias drzwi wnęki głównej (lewej) – oś wzdłuż x.
fn bay_hinge() -> Vec3 {
    let a0 = bay_a0();
    fair_pt(MX, a0, 0.008)
}
/// Punkt owiewki centropłata: kąt od grzbietu (lewa burta +), odsunięcie na zewnątrz.
fn fair_pt(x: f32, a: f32, out: f32) -> Vec3 {
    let (yc, h, w) = fair_sec(x);
    let se = |c: f32| c.signum() * c.abs().powf(2.0 / 2.6);
    Vec3::new(x, yc + (h + out) * se(a.cos()), (w + out) * se(a.sin()))
}
/// Kąt, przy którym spód owiewki ma z = BAY_Z0.
fn bay_a0() -> f32 {
    let (_, _, w) = fair_sec(MX);
    std::f32::consts::PI - (BAY_Z0 / w).powf(1.3).asin()
}
/// Spód kadłuba w (x, z) – drzwi wnęki przedniej.
fn fus_bottom(x: f32, z: f32, out: f32) -> Vec3 {
    let (yc, h, w) = fus_sec(x);
    let n = 2.2;
    let t = (1.0 - (z.abs() / (w + out)).powf(n)).max(0.0).powf(1.0 / n);
    Vec3::new(x, yc - (h + out) * t, z)
}
/// Oś zawiasu drzwi wnęki przedniej (lewa strona): punkt i kierunek.
fn nose_hinge(xa: f32, xb: f32) -> (Vec3, Vec3) {
    let p0 = fus_bottom(xa, NB.3, 0.006);
    let p1 = fus_bottom(xb, NB.3, 0.006);
    (p0, (p1 - p0).normalize())
}

/* ------------------------------------------------------------------ budowa */

pub fn build(m: &mut MeshBuilder) {
    for (i, mirror) in [false, true].into_iter().enumerate() {
        let mut g = G { m, mirror };
        main_leg(&mut g, i);
    }
    let mut g = G { m, mirror: false };
    nose_leg(&mut g);
    bays(&mut g);
}

fn main_leg(g: &mut G, i: usize) {
    let gp = node::MAIN_GEAR[i];
    let gl = node::MAIN_LOW[i];
    let up = Vec3::Y;
    // czop przegubu wzdłuż osi obrotu (wzdłuż kadłuba) i kołnierz u góry cylindra
    g.pin(Vec3::new(MX, TOP - 0.02, MZ), Vec3::X, 0.09, 0.56, GREY, gp);
    g.rod(Vec3::new(MX, TOP, MZ), Vec3::new(MX, TOP - 0.55, MZ), 0.26, GREY, gp);
    g.rod(Vec3::new(MX, TOP - 0.5, MZ), Vec3::new(MX, CYL_END, MZ), 0.22, GREY, gp);
    // ucho siłownika chowania, czujnik „koła na ziemi”, dławnica na dole cylindra
    g.cube(Vec3::new(MX - 0.3, TOP - 1.0, MZ + 0.06), Vec3::new(0.08, 0.11, 0.15), GREY, gp);
    g.cube(Vec3::new(MX - 0.3, CYL_END + 0.05, MZ + 0.2), Vec3::new(0.04, 0.06, 0.04), DARK, gp);
    g.pin(Vec3::new(MX, CYL_END - 0.03, MZ), up, 0.25, 0.14, DARK, gp);
    // przewody hydrauliczne wzdłuż goleni i elastyczne węże ku tłoczysku
    for s in [1.0f32, -1.0] {
        g.pipe(&[Vec3::new(MX + 0.24 * s, TOP - 0.3, MZ + 0.12), Vec3::new(MX + 0.24 * s, -4.3, MZ + 0.12)], 0.014, PIPE, gp);
        g.hose(&[Vec3::new(MX + 0.24 * s, -4.3, MZ + 0.12), Vec3::new(MX + 0.43 * s, -4.6, MZ + 0.3), Vec3::new(MX + 0.3 * s, -4.95, MZ + 0.22)], 0.018, HOSE, gl);
    }
    g.hose(&[Vec3::new(MX + 0.1, -3.4, MZ + 0.24), Vec3::new(MX + 0.3, -3.9, MZ + 0.4), Vec3::new(MX + 0.26, -4.3, MZ + 0.2)], 0.012, CABLE, gp);
    // obejmy przewodów
    for y in [-2.6f32, -3.2, -3.8] {
        g.pin(Vec3::new(MX, y, MZ), up, 0.235, 0.04, STEEL, gp);
    }
    // osłona na goleni: po schowaniu leży na spodzie skrzydła (1 cm niżej) – liczona w położeniu schowanym
    {
        let pv = Vec3::new(MX, TOP, MZ);
        let back = Mat4::from_translation(pv) * Mat4::from_rotation_x(-SWING) * Mat4::from_translation(-pv);
        let xs: Vec<f32> = (0..=8).map(|k| 0.85 + k as f32 / 8.0).collect();
        let zs: Vec<f32> = (0..=12).map(|k| 3.25 + k as f32 / 12.0 * 1.3).collect();
        let panel = Piece::grid(&xs, &zs, |x, z| {
            let st = wing_pt(z, 0.0, false);
            let te = wing_pt(z, 1.0, false);
            let s = ((x - st.x) / (te.x - st.x)).clamp(0.0, 1.0);
            let q = wing_pt(z, s, false) - Vec3::Y * 0.012;
            back.transform_point3(Vec3::new(x, q.y, z))
        }, None);
        g.add(&panel, WING, gp);
        g.add(&panel.clone().flipped(), WING, gp);
    }

    // nożyce (dwa ramiona z kolanem z przodu goleni) – węzły liczone ze skoku amortyzatora
    let (tu, tk, tp) = torque_pts();
    g.rod(tu, tk, 0.05, GREY, node::TORQUE_UP[i]);
    g.pin(tu, Vec3::Z, 0.06, 0.18, STEEL, gp);
    g.rod(tk, tp, 0.05, GREY, node::TORQUE_LO[i]);
    g.pin(tk, Vec3::Z, 0.065, 0.16, STEEL, node::TORQUE_LO[i]);
    g.pin(tp, Vec3::Z, 0.06, 0.18, STEEL, gl);
    // zastrzał boczny: górne ramię w konstrukcji, dolne na goleni, kolano z zamkiem i sprężynami
    let (sa, sk, sb) = stay_pts();
    g.rod(sa, sk, 0.075, GREY, node::STAY_UP[i]);
    g.pin(sa, Vec3::X, 0.09, 0.26, STEEL, node::STATIC);
    g.rod(sk, sb, 0.085, GREY, node::STAY_LO[i]);
    g.pin(sk, Vec3::X, 0.09, 0.24, STEEL, node::STAY_LO[i]);
    g.pin(sb, Vec3::X, 0.08, 0.22, STEEL, gp);
    let lock = node::STAY_LO[i];
    g.pipe(&[sk, Vec3::new(MX + 0.05, -3.2, MZ - 0.45), Vec3::new(MX, -3.05, MZ - 0.2)], 0.03, DARK, lock);
    g.spring(Vec3::new(MX + 0.32, -2.95, MZ - 1.15), Vec3::new(MX + 0.12, -3.3, MZ - 0.43), 0.035, 9, lock);
    g.spring(Vec3::new(MX + 0.08, -2.95, MZ - 1.15), Vec3::new(MX - 0.08, -3.3, MZ - 0.43), 0.035, 9, lock);
    // siłownik chowania: cylinder w skrzydle i chromowane tłoczysko zaczepione u góry goleni
    let (ra, rb, body) = ret_pts();
    let d0 = (rb - ra).normalize();
    g.rod(ra, ra + d0 * body, 0.1, GREY, node::RET_BODY[i]);
    g.pin(ra, Vec3::X, 0.11, 0.24, STEEL, node::RET_BODY[i]);
    g.rod(ra + d0 * (body - 0.15), rb, 0.055, CHROME, node::RET_ROD[i]);

    // tłoczysko z widełkami (sięga w głąb cylindra dalej niż pełny skok)
    g.rod(Vec3::new(MX, CYL_END + 0.75, MZ), Vec3::new(MX, WY + 0.18, MZ), 0.155, CHROME, gl);
    g.pin(Vec3::new(MX, WY + 0.12, MZ), Vec3::Z, 0.15, 0.56, GREY, gl);
    g.cube(Vec3::new(MX, WY + 0.32, MZ), Vec3::new(0.21, 0.07, 0.26), GREY, gl);
    for s in [1.0f32, -1.0] {
        g.cube(Vec3::new(MX, WY + 0.16, MZ + 0.235 * s), Vec3::new(0.2, 0.21, 0.025), GREY, gl);
        g.add(&Piece::cylinder(Vec3::new(MX, WY + 0.12, MZ + 0.3 * s), Vec3::Z, 0.1, 0.05, 6), STEEL, gl);
    }
    // siłownik ustawiający wózek: z goleni do ucha na końcu belki
    g.rod(Vec3::new(MX + 0.22, -4.05, MZ), Vec3::new(MX + 1.2, WY + 0.6, MZ), 0.07, DARK, gl);
    g.rod(Vec3::new(MX + 1.1, WY + 0.67, MZ), Vec3::new(MX + 1.9, WY + 0.15, MZ), 0.04, CHROME, node::BOGIE[i]);

    // ---- wózek: kuta belka gruba w środku i zwężająca się ku końcom
    let b = node::BOGIE[i];
    let by = WY + 0.06;
    g.pin(Vec3::new(MX, by, MZ), Vec3::X, 0.15, 3.0, GREY, b);
    for e in [1.0f32, -1.0] {
        let c = Vec3::new(MX + e * 1.85, by, MZ);
        let p = Piece::revolve(&[(-0.35, 0.15), (0.35, 0.1), (0.35, 0.0)], 24, Vec3::ZERO).transformed(|q| c + Vec3::new(q.x * e, q.y, q.z));
        g.add(&if e < 0.0 { p.flipped() } else { p }, GREY, b);
    }
    g.cube(Vec3::new(MX, WY + 0.1, MZ), Vec3::new(0.31, 0.18, 0.18), GREY, b);
    for (j, dx) in [-1.5f32, 0.0, 1.5].into_iter().enumerate() {
        let n = if dx > 1.0 { node::REAR_AXLE[i] } else { b };
        let nr = node::WHEEL[i * 3 + j];
        g.pin(Vec3::new(MX + dx, WY, MZ), Vec3::Z, 0.17, 0.4, GREY, b);
        g.add(&Piece::sphere(Vec3::new(MX + dx, WY - 0.19, MZ), 0.07, 8), STEEL, b);
        g.cube(Vec3::new(MX + dx + 0.24, WY + 0.2, MZ), Vec3::new(0.08, 0.04, 0.1), MANIFOLD, b);
        g.pin(Vec3::new(MX + dx, WY, MZ), Vec3::Z, 0.095, 1.5, STEEL, n);
        for s in [1.0f32, -1.0] {
            // węże do hamulców i drążki reakcyjne (moment hamowania z obudowy hamulca na belkę)
            let (hx, kx) = if dx > 1.0 { (dx + 0.3, dx - 0.6) } else { (dx + 0.3, dx + 0.62) };
            g.hose(&[Vec3::new(MX + hx, WY + 0.22, MZ + 0.06 * s), Vec3::new(MX + hx + 0.12, WY + 0.34, MZ + 0.24 * s), Vec3::new(MX + hx, WY + 0.3, MZ + 0.38 * s)], 0.014, HOSE, n);
            g.rod(Vec3::new(MX + dx, WY - 0.3, MZ + 0.34 * s), Vec3::new(MX + kx, WY - 0.06, MZ + 0.14 * s), 0.028, ROD, n);
            wheel(g, Vec3::new(MX + dx, WY, MZ + 0.72 * s), R_MAIN, 0.5, s, true, n, nr);
        }
    }
    // ucho holownicze z przodu belki, ucha siłownika z tyłu
    g.ring_z(Vec3::new(MX - 2.24, by, MZ), 0.07, 0.025, 20, STEEL, b);
    for s in [1.0f32, -1.0] {
        g.cube(Vec3::new(MX + 1.92, WY + 0.17, MZ + 0.07 * s), Vec3::new(0.09, 0.08, 0.0175), GREY, b);
        // przewody hamulców wzdłuż belki (dwa niezależne układy hydrauliczne)
        let z1 = MZ + 0.1 * s;
        let z2 = MZ + 0.19 * s;
        g.pipe(&[Vec3::new(MX - 1.3, WY + 0.24, z1), Vec3::new(MX - 0.32, WY + 0.24, z1), Vec3::new(MX - 0.32, WY + 0.3, z2), Vec3::new(MX + 0.32, WY + 0.3, z2), Vec3::new(MX + 0.32, WY + 0.24, z1), Vec3::new(MX + 1.72, WY + 0.24, z1)], 0.014, PIPE, b);
    }
    g.pin(Vec3::new(MX + 1.92, WY + 0.2, MZ), Vec3::Z, 0.03, 0.2, STEEL, b);
    // siłownik tylnej osi skrętnej
    g.rod(Vec3::new(MX + 0.55, WY + 0.06, MZ + 0.18), Vec3::new(MX + 1.35, WY + 0.02, MZ + 0.18), 0.05, DARK, b);
}

fn nose_leg(g: &mut G) {
    let gp = node::NOSE_GEAR;
    let gl = node::NOSE_LOW;
    let x = NL;
    let up = Vec3::Y;
    g.pin(Vec3::new(x, NP, 0.0), Vec3::Z, 0.09, 0.5, GREY, gp);
    g.rod(Vec3::new(x, NP, 0.0), Vec3::new(x + 0.04, -4.6, 0.0), 0.13, GREY, gp);
    g.pin(Vec3::new(x + 0.03, -4.1, 0.0), up, 0.2, 0.2, GREY, gp);
    g.pin(Vec3::new(x + 0.04, -4.6, 0.0), up, 0.15, 0.1, DARK, gp);
    // zastrzał: dwa ramiona z zamkiem w kolanie
    g.rod(Vec3::new(x - 0.75, -2.35, 0.0), Vec3::new(x - 0.5, -3.4, 0.0), 0.06, GREY, gp);
    g.rod(Vec3::new(x - 0.5, -3.4, 0.0), Vec3::new(x, -4.28, 0.0), 0.065, GREY, gp);
    g.pin(Vec3::new(x - 0.5, -3.4, 0.0), Vec3::Z, 0.07, 0.2, STEEL, gp);
    g.pin(Vec3::new(x - 0.75, -2.35, 0.0), Vec3::Z, 0.06, 0.2, STEEL, gp);
    // siłowniki sterowania kołem po obu stronach kołnierza
    for z in [0.21f32, -0.21] {
        g.rod(Vec3::new(x + 0.32, -4.05, z), Vec3::new(x + 0.02, -4.1, z * 1.05), 0.045, GREY, gp);
        g.rod(Vec3::new(x + 0.02, -4.1, z * 1.05), Vec3::new(x - 0.14, -4.12, z * 0.9), 0.028, STEEL, gp);
    }
    g.hose(&[Vec3::new(x + 0.32, -3.0, 0.16), Vec3::new(x + 0.4, -3.6, 0.22), Vec3::new(x + 0.33, -4.0, 0.22)], 0.018, HOSE, gp);
    g.pipe(&[Vec3::new(x + 0.16, -2.9, 0.1), Vec3::new(x + 0.16, -4.0, 0.1), Vec3::new(x + 0.2, -4.1, 0.05)], 0.014, PIPE, gp);
    // reflektory: kołowania i startu (przód goleni), zjazdu z pasa (ukośnie na boki)
    for z in [0.12f32, -0.12] {
        g.cube(Vec3::new(x - 0.17, -3.85, z), Vec3::new(0.06, 0.08, 0.08), DARK, gp);
        g.pin(Vec3::new(x - 0.232, -3.85, z), Vec3::X, 0.062, 0.012, LENS, gp);
    }
    for s in [1.0f32, -1.0] {
        let d = Vec3::new(-0.7, 0.0, 0.7 * s).normalize();
        let c = Vec3::new(x - 0.12, -3.62, 0.17 * s);
        g.all(obox(c, [d, Vec3::Y, d.cross(Vec3::Y)], Vec3::new(0.06, 0.065, 0.065)), DARK, gp);
        g.pin(c + d * 0.065, d, 0.05, 0.012, LENS, gp);
    }
    // tłoczysko z kołami (skręca razem z dolną częścią goleni)
    g.rod(Vec3::new(x + 0.035, -4.1, 0.0), Vec3::new(x + 0.08, NY + 0.12, 0.0), 0.09, CHROME, gl);
    g.pin(Vec3::new(x + 0.08, NY, 0.0), Vec3::Z, 0.065, 0.98, STEEL, gl);
    g.cube(Vec3::new(x + 0.08, NY + 0.1, 0.0), Vec3::new(0.15, 0.11, 0.16), GREY, gl);
    // ucho holownicze: tu zaczepia się dyszel ciągnika przy wypychaniu
    g.cube(Vec3::new(x - 0.12, NY + 0.02, 0.0), Vec3::new(0.08, 0.05, 0.1), DARK, gl);
    g.pin(Vec3::new(x - 0.2, NY + 0.02, 0.0), Vec3::Z, 0.03, 0.24, STEEL, gl);
    // nożyce
    g.rod(Vec3::new(x - 0.12, -4.5, 0.0), Vec3::new(x - 0.36, -4.92, 0.0), 0.035, GREY, gl);
    g.rod(Vec3::new(x - 0.36, -4.92, 0.0), Vec3::new(x - 0.06, NY + 0.2, 0.0), 0.035, GREY, gl);
    g.pin(Vec3::new(x - 0.36, -4.92, 0.0), Vec3::Z, 0.035, 0.12, STEEL, gl);
    for z in [0.375f32, -0.375] {
        wheel(g, Vec3::new(x + 0.08, NY, z), R_NOSE, 0.33, z.signum(), false, gl, node::WHEEL[6]);
    }
}

/// Drzwi wnęk i ciemne wnęki pod nimi.
fn bays(g: &mut G) {
    // główne: spód owiewki od osi kadłuba i bok aż pod skrzydło
    let a0 = bay_a0();
    let xs: Vec<f32> = (0..=12).map(|k| BAY_X.0 + k as f32 / 12.0 * (BAY_X.1 - BAY_X.0)).collect();
    let as_: Vec<f32> = (0..=14).map(|k| a0 + k as f32 / 14.0 * (BAY_A1 - a0)).collect();
    for (side, n) in [(1.0f32, node::MAIN_DOOR[0]), (-1.0, node::MAIN_DOOR[1])] {
        let mk = |out: f32| {
            let p = Piece::grid(&xs, &as_, |x, a| fair_pt(x, a, out) * Vec3::new(1.0, 1.0, side), None);
            if side < 0.0 { p } else { p.flipped() }
        };
        let door = mk(0.008);
        g.add(&door, BELLY, n);
        g.add(&door.clone().flipped(), BELLY, n);
        // szczelina dookoła drzwi – zamknięte drzwi widać na spodzie owiewki
        let e = |x: f32, a: f32| fair_pt(x, a, 0.01) * Vec3::new(1.0, 1.0, side);
        let mut rim: Vec<Vec3> = xs.iter().map(|&x| e(x, a0)).collect();
        rim.extend(as_.iter().map(|&a| e(BAY_X.1, a)));
        rim.extend(xs.iter().rev().map(|&x| e(x, BAY_A1)));
        rim.extend(as_.iter().rev().map(|&a| e(BAY_X.0, a)));
        g.pipe(&rim, 0.012, SEAM, n);
        let dark = mk(0.003);
        g.add(&dark, BAY, node::BAY);
        g.add(&dark.flipped(), BAY, node::BAY);
    }
    // przednie: dwie pary skrzydeł z zawiasami przy zewnętrznych krawędziach
    for (xa, xb, open, dark) in [(NB.0, NB.1, [node::NOSE_DOOR[0], node::NOSE_DOOR[1]], node::BAY), (NB.1, NB.2, [node::NOSE_DOOR[2], node::NOSE_DOOR[3]], node::BAY_NOSE)] {
        let xs: Vec<f32> = (0..=10).map(|k| xa + k as f32 / 10.0 * (xb - xa)).collect();
        for (k, side) in [1.0f32, -1.0].into_iter().enumerate() {
            let zs: Vec<f32> = (0..=5).map(|j| side * (0.012 + j as f32 / 5.0 * (NB.3 - 0.012))).collect();
            let mk = |out: f32| {
                let p = Piece::grid(&xs, &zs, |x, z| fus_bottom(x, z, out), None);
                if side > 0.0 { p } else { p.flipped() }
            };
            let door = mk(0.008);
            g.add(&door, PAINT, open[k]);
            g.add(&door.clone().flipped(), PAINT, open[k]);
            let e = |x: f32, z: f32| fus_bottom(x, z, 0.01);
            let mut rim: Vec<Vec3> = xs.iter().map(|&x| e(x, zs[0])).collect();
            rim.extend(zs.iter().map(|&z| e(xb, z)));
            rim.extend(xs.iter().rev().map(|&x| e(x, zs[5])));
            rim.extend(zs.iter().rev().map(|&z| e(xa, z)));
            g.pipe(&rim, 0.01, SEAM, open[k]);
            let patch = mk(0.003);
            g.add(&patch, BAY, dark);
            g.add(&patch.flipped(), BAY, dark);
        }
    }
    // ostrzeżenie na lewym przednim skrzydle drzwi (czytane spod samolotu: u – do tyłu, v – w lewo)
    use super::a350::stencil::{Canvas, BLACK};
    let at = |u: f32, v: f32, lift: f32| fus_bottom(NB.0 + u, v, lift);
    let mut c = Canvas { m: &mut *g.m, part: id(node::NOSE_DOOR[0]), at: &at, lift: 0.0125 };
    c.text(BLACK, "WARNING", 0.45, 0.43, 0.04);
    c.lines(
        BLACK,
        &["FOR MAINTENANCE OPEN THE FRONT GEAR DOORS ON", "MAINTENANCE STAND ONLY, MAKE SURE THE AIRCRAFT", "IS NOT ON INTERNAL POWER, MAKE SURE NO FOREIGN", "OBJECTS ARE LEFT IN THE HOUSING AFTER MAINTENANCE."],
        0.45,
        0.36,
        0.024,
    );
}

/* ------------------------------------------------------------------ ruch */

/// Sztywne przeniesienie odcinka a0→b0 na a→b (ta sama długość): obrót najkrótszym łukiem wokół a.
fn rigid(a0: Vec3, b0: Vec3, a: Vec3, b: Vec3) -> Mat4 {
    let q = Quat::from_rotation_arc((b0 - a0).normalize(), (b - a).normalize());
    Mat4::from_translation(a) * Mat4::from_quat(q) * Mat4::from_translation(-a0)
}

/// Kolano dwóch ramion o długościach l1 (od a) i l2 (do b) w płaszczyźnie prostopadłej do osi `ax` (0 – x, 2 – z);
/// `pick` wybiera jedno z dwóch rozwiązań.
fn knee(a: Vec3, b: Vec3, l1: f32, l2: f32, ax: usize, pick: impl Fn(Vec3, Vec3) -> bool) -> Vec3 {
    let (i, j) = if ax == 0 { (1, 2) } else { (0, 1) };
    let (vi, vj) = (b[i] - a[i], b[j] - a[j]);
    let d = vi.hypot(vj).max(1e-4);
    let aa = (l1 * l1 - l2 * l2 + d * d) / (2.0 * d);
    let h = (l1 * l1 - aa * aa).max(0.0).sqrt();
    let (pi, pj) = (a[i] + aa * vi / d, a[j] + aa * vj / d);
    let mut c1 = a;
    let mut c2 = a;
    c1[i] = pi - h * vj / d;
    c1[j] = pj + h * vi / d;
    c2[i] = pi + h * vj / d;
    c2[j] = pj - h * vi / d;
    if pick(c1, c2) { c1 } else { c2 }
}

/// Stan podwozia potrzebny do ułożenia węzłów.
pub struct GearPose {
    /// 0 – wypuszczone, 1 – schowane.
    pub up: f32,
    /// Ugięcie amortyzatorów względem postoju (m; ujemne – wysunięte), głównych i przedniego.
    pub stroke: f32,
    pub stroke_nose: f32,
    /// Lot (0–1): w powietrzu amortyzatory są wysunięte.
    pub air: f32,
    /// Skręt koła przedniego (rad, w lewo +).
    pub steer: f32,
    /// Kąt obrotu kół (rad, toczenie do przodu +): główne lewe, prawe, przednie.
    pub wheel: [f32; 3],
}

pub fn pose(out: &mut [Mat4], p: &GearPose) {
    let r = p.up;
    // chowanie: drzwi otwierają się (0–0,12), goleń obraca się (0,15–0,85), drzwi się zamykają (0,88–1)
    let sw = smooth(0.0, 1.0, (r - 0.15) / 0.7);
    let door = smooth(0.0, 1.0, r / 0.12).min(smooth(0.0, 1.0, (1.0 - r) / 0.12));
    let aft = 1.0 - smooth(0.0, 1.0, (r - 0.86) / 0.12);
    // amortyzatory: w powietrzu wysunięte, przy chowaniu wracają do długości z postoju
    let fold = 1.0 - smooth(0.0, 1.0, sw / 0.7);
    let s_main = p.stroke.min(-STROKE_AIR * p.air) * fold;
    let s_nose = p.stroke_nose.min(-STROKE_AIR * 0.6 * p.air) * fold;
    let ext = (-s_main / STROKE_AIR).clamp(0.0, 1.0);
    // wózek: w powietrzu pochylony (przednia oś niżej), przed obrotem goleni ustawiany równo
    let tilt = 0.19 * ext * (1.0 - smooth(0.0, 1.0, sw / 0.35));
    // tylna oś skręca przeciwnie do koła przedniego przy dużych skrętach (do 8°)
    let deg = p.steer.to_degrees();
    let rear = -deg.signum() * ((deg.abs() - 15.0) / 40.0).clamp(0.0, 1.0) * 8f32.to_radians() * (1.0 - r);
    let hide = Mat4::from_scale(Vec3::ZERO);
    let s = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));

    let pv = Vec3::new(MX, TOP, MZ);
    let leg = Mat4::from_translation(pv) * Mat4::from_rotation_x(SWING * sw) * Mat4::from_translation(-pv);
    let low = leg * Mat4::from_translation(Vec3::Y * s_main);
    let bp = Vec3::new(MX, WY + 0.12, MZ);
    let bogie = low * Mat4::from_translation(bp) * Mat4::from_rotation_z(tilt) * Mat4::from_translation(-bp);
    let rp = Vec3::new(MX + 1.5, WY, MZ);
    let rear_m = |a: f32| bogie * Mat4::from_translation(rp) * Mat4::from_rotation_y(a) * Mat4::from_translation(-rp);
    // nożyce (w układzie goleni)
    let (tu, tk0, tp0) = torque_pts();
    let tp = tp0 + Vec3::Y * s_main;
    let tk = knee(tu, tp, tu.distance(tk0), tk0.distance(tp0), 2, |a, b| a.x < b.x);
    let t_up = leg * rigid(tu, tk0, tu, tk);
    let t_lo = leg * rigid(tk0, tp0, tk, tp);
    // zastrzał: punkt na goleni obraca się z nią, kolano po zewnętrznej stronie linii zastrzału
    let (sa, sk0, sb0) = stay_pts();
    let sb = leg.transform_point3(sb0);
    let proj = |p: Vec3, q: Vec3| ((p - q).length_squared() - (p.x - q.x).powi(2)).max(1e-6).sqrt();
    let mut sk = knee(sa, sb, proj(sa, sk0), proj(sk0, sb0), 0, |c1, _| {
        let (vy, vz) = (sb.y - sa.y, sb.z - sa.z);
        vy * (c1.z - sa.z) - vz * (c1.y - sa.y) > 0.0
    });
    sk.x = sk0.x;
    let s_up = rigid(sa, sk0, sa, sk);
    let s_lo = rigid(sk0, sb0, sk, sb);
    // siłownik chowania: cylinder obraca się wokół zawieszenia, tłoczysko trzyma się ucha na goleni
    let (ra, rb0, _) = ret_pts();
    let rb = leg.transform_point3(rb0);
    let q = Quat::from_rotation_arc((rb0 - ra).normalize(), (rb - ra).normalize());
    let r_body = Mat4::from_translation(ra) * Mat4::from_quat(q) * Mat4::from_translation(-ra);
    let r_rod = Mat4::from_translation(rb) * Mat4::from_quat(q) * Mat4::from_translation(-rb0);
    // drzwi wnęki głównej: zawias wzdłuż osi kadłuba, otwierają się w dół
    let h = bay_hinge();
    let d_main = Mat4::from_translation(h) * Mat4::from_rotation_x(door * std::f32::consts::FRAC_PI_2) * Mat4::from_translation(-h);

    for i in 0..2 {
        let m = |x: Mat4| if i == 0 { x } else { s * x * s };
        out[node::MAIN_GEAR[i] as usize] = m(leg);
        out[node::MAIN_LOW[i] as usize] = m(low);
        out[node::BOGIE[i] as usize] = m(bogie);
        out[node::REAR_AXLE[i] as usize] = m(rear_m(if i == 0 { rear } else { -rear }));
        out[node::TORQUE_UP[i] as usize] = m(t_up);
        out[node::TORQUE_LO[i] as usize] = m(t_lo);
        out[node::STAY_UP[i] as usize] = m(s_up);
        out[node::STAY_LO[i] as usize] = m(s_lo);
        out[node::RET_BODY[i] as usize] = m(r_body);
        out[node::RET_ROD[i] as usize] = m(r_rod);
        out[node::MAIN_DOOR[i] as usize] = m(d_main);
        // koła toczą się wokół swoich osi (odbicie z nie zmienia obrotu wokół osi z)
        for (j, dx) in [-1.5f32, 0.0, 1.5].into_iter().enumerate() {
            let axle = if j == 2 { rear_m(if i == 0 { rear } else { -rear }) } else { bogie };
            let c = Vec3::new(MX + dx, WY, MZ);
            let spin = axle * Mat4::from_translation(c) * Mat4::from_rotation_z(p.wheel[i]) * Mat4::from_translation(-c);
            out[node::WHEEL[i * 3 + j] as usize] = m(spin);
        }
    }

    // przednie: chowa się do przodu
    let np = Vec3::new(NL, NP, 0.0);
    let nleg = Mat4::from_translation(np) * Mat4::from_rotation_z(-std::f32::consts::FRAC_PI_2 * sw) * Mat4::from_translation(-np);
    out[node::NOSE_GEAR as usize] = nleg;
    let ax = Vec3::new(NX, 0.0, 0.0);
    out[node::NOSE_LOW as usize] = nleg * Mat4::from_translation(Vec3::Y * s_nose) * Mat4::from_translation(ax) * Mat4::from_rotation_y(p.steer * (1.0 - r)) * Mat4::from_translation(-ax);
    let nc = Vec3::new(NL + 0.08, NY, 0.0);
    out[node::WHEEL[6] as usize] = out[node::NOSE_LOW as usize] * Mat4::from_translation(nc) * Mat4::from_rotation_z(p.wheel[2]) * Mat4::from_translation(-nc);
    // drzwi wnęki przedniej: przednie otwarte tylko w czasie ruchu, tylne – dopóki goleń jest wypuszczona
    for (k, (xa, xb, u)) in [(NB.0, NB.1, door), (NB.0, NB.1, door), (NB.1, NB.2, aft), (NB.1, NB.2, aft)].into_iter().enumerate() {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let (p0, d) = nose_hinge(xa, xb);
        let (p0, d) = (p0 * Vec3::new(1.0, 1.0, side), d * Vec3::new(1.0, 1.0, side));
        out[node::NOSE_DOOR[k] as usize] = Mat4::from_translation(p0) * Mat4::from_axis_angle(d, -side * 1.45 * u) * Mat4::from_translation(-p0);
    }
    out[node::BAY as usize] = if door <= 0.002 { hide } else { Mat4::IDENTITY };
    out[node::BAY_NOSE as usize] = if aft <= 0.002 { hide } else { Mat4::IDENTITY };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_stay_rigid() {
        let mut out = vec![Mat4::IDENTITY; node::COUNT];
        for up in [0.0f32, 0.3, 0.5, 0.8, 1.0] {
            for stroke in [-0.46f32, 0.0, 0.1] {
                pose(&mut out, &GearPose { up, stroke, stroke_nose: 0.0, air: 0.0, steer: 0.0, wheel: [0.0; 3] });
                // nożyce: końce ramion na cylindrze i na tłoczysku, wspólne kolano
                let (tu, tk, tp) = torque_pts();
                let leg = out[node::MAIN_GEAR[0] as usize];
                let low = out[node::MAIN_LOW[0] as usize];
                assert!(out[node::TORQUE_UP[0] as usize].transform_point3(tu).distance(leg.transform_point3(tu)) < 1e-3);
                assert!(out[node::TORQUE_LO[0] as usize].transform_point3(tp).distance(low.transform_point3(tp)) < 1e-3, "{up} {stroke}");
                let k1 = out[node::TORQUE_UP[0] as usize].transform_point3(tk);
                let k2 = out[node::TORQUE_LO[0] as usize].transform_point3(tk);
                assert!(k1.distance(k2) < 1e-3, "{up} {stroke}: {k1:?} {k2:?}");
                // zastrzał: kolano wspólne, dół na goleni
                let (_, sk, sb) = stay_pts();
                let a = out[node::STAY_UP[0] as usize].transform_point3(sk);
                let b = out[node::STAY_LO[0] as usize].transform_point3(sk);
                assert!(a.distance(b) < 2e-3, "{up}: {a:?} {b:?}");
                assert!(out[node::STAY_LO[0] as usize].transform_point3(sb).distance(leg.transform_point3(sb)) < 2e-3);
                // prawa strona lustrzanie
                let r = out[node::STAY_LO[1] as usize].transform_point3(sb * Vec3::new(1.0, 1.0, -1.0));
                assert!((r * Vec3::new(1.0, 1.0, -1.0)).distance(leg.transform_point3(sb)) < 2e-3);
            }
        }
    }

    #[test]
    fn wheels_spin_about_axles() {
        let mut out = vec![Mat4::IDENTITY; node::COUNT];
        pose(&mut out, &GearPose { up: 0.0, stroke: 0.05, stroke_nose: 0.0, air: 0.0, steer: 0.5, wheel: [1.0, 2.0, 0.7] });
        for i in 0..2 {
            let side = if i == 0 { 1.0 } else { -1.0 };
            for (j, dx) in [-1.5f32, 0.0, 1.5].into_iter().enumerate() {
                let axle = out[if j == 2 { node::REAR_AXLE[i] } else { node::BOGIE[i] } as usize];
                let w = out[node::WHEEL[i * 3 + j] as usize];
                // środek koła zostaje na osi, punkt na oponie się przesuwa
                for dz in [0.72f32, -0.72] {
                    let c = Vec3::new(MX + dx, WY, (MZ + dz) * side);
                    assert!(w.transform_point3(c).distance(axle.transform_point3(c)) < 1e-3, "{i} {j}");
                }
                let rim = Vec3::new(MX + dx, WY + R_MAIN, MZ * side);
                assert!(w.transform_point3(rim).distance(axle.transform_point3(rim)) > 0.3);
            }
        }
        let nc = Vec3::new(NL + 0.08, NY, 0.375);
        assert!(out[node::WHEEL[6] as usize].transform_point3(nc).distance(out[node::NOSE_LOW as usize].transform_point3(nc)) < 1e-3);
        // toczenie do przodu: górny punkt koła idzie w stronę nosa (−x)
        pose(&mut out, &GearPose { up: 0.0, stroke: 0.0, stroke_nose: 0.0, air: 0.0, steer: 0.0, wheel: [0.1, 0.1, 0.1] });
        let top = Vec3::new(MX, WY + R_MAIN, MZ);
        assert!(out[node::WHEEL[1] as usize].transform_point3(top).x < out[node::BOGIE[0] as usize].transform_point3(top).x);
    }

    #[test]
    fn stowed_gear_fits_inside() {
        let mut out = vec![Mat4::IDENTITY; node::COUNT];
        pose(&mut out, &GearPose { up: 1.0, stroke: 0.0, stroke_nose: 0.0, air: 1.0, steer: 0.0, wheel: [0.0; 3] });
        // koła główne nad spodem owiewki, przednie nad spodem kadłuba
        for dx in [-1.5f32, 0.0, 1.5] {
            for dz in [-0.72f32, 0.72] {
                let c = out[node::BOGIE[0] as usize].transform_point3(Vec3::new(MX + dx, WY, MZ + dz));
                assert!(c.y > crate::model::a350::belly_y(c.x, c.z) + 0.6 && c.z < 3.0, "{c:?}");
            }
        }
        let n = out[node::NOSE_LOW as usize].transform_point3(Vec3::new(NX, NY, 0.0));
        let (yc, h, _) = fus_sec(n.x);
        assert!(n.y - 0.53 > yc - h && n.x > -35.4, "{n:?}");
    }
}
