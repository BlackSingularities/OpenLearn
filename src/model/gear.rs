//! Podwozie A350-1000 (jak w dawnej wersji): golenie główne z amortyzatorem olejowo-gazowym (cylinder,
//! chromowane tłoczysko, dławnica), czop przegubu, nożyce liczone ze skoku amortyzatora, składany zastrzał
//! boczny z zamkiem i sprężynami, siłownik chowania (cylinder w skrzydle, tłoczysko na goleni), osłona na goleni
//! zamykająca szczelinę w skrzydle, przewody i węże hydrauliczne, wózek z kutą belką, widełkami, piastami,
//! rozdzielaczami i przewodami hamulców, drążkami reakcyjnymi, uchem holowniczym, siłownikiem ustawiającym
//! wózek i tylną osią skrętną; koła z bieżnikiem, felgą ze szprychami, piastą ze śrubami i hamulcami węglowymi.
//! Przednie: goleń z kołnierzem sterowania i siłownikami skrętu, zastrzał, nożyce, ucho holownicze, reflektory.
//! Drzwi wnęk (główne w owiewce, przednie dwie pary) i ciemne wnęki widoczne, gdy drzwi są otwarte.
//! Według rysunków Airbusa (AC 2-9-0): goleń główna ma dwa składane zastrzały boczne (przedni i tylny), każdy
//! z zastrzałem blokującym, jego siłownikiem i sprężynami ryglującymi; przednia – składany zastrzał (górny
//! drążek w kształcie litery A i dolny), zastrzał blokujący, siłownik chowania na dźwigni nad osią obrotu,
//! zespół sterowania z panelami serwisowymi 1GN i 2GN; przednie drzwi wnęki przedniej na trzech zawiasach,
//! z siłownikiem, płytą ochronną i ogranicznikami. Na postoju: bolce w zastrzałach blokujących i kołnierze
//! na siłownikach drzwi z czerwonymi flagami REMOVE BEFORE FLIGHT.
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
/// Oś kół głównych nad ziemią.
pub const WY: f32 = GROUND + R_MAIN;
/// Kąt obrotu goleni głównej przy chowaniu (do środka kadłuba).
const SWING: f32 = 79.0 * std::f32::consts::PI / 180.0;
/// Koła główne A350-1000: opony radialne 50×20R22 – średnica 50″ (1,27 m), szerokość 20″ (0,508 m), felga 22″.
/// (A350-900 ma większe, 1400×530R23 – stąd dawny promień 0,7 m.)
pub const R_MAIN: f32 = 0.635;
const W_MAIN: f32 = 0.508;
/// Promień osadzenia stopki opony głównej (felga 22″ z rantem).
const RIM_MAIN: f32 = 0.279 + 0.03;
/// Rozstaw osi wózka głównego: obrys opon trzech osi ma 4,11 m długości (rysunek dołu serwisowego Airbusa).
pub const AXLE: f32 = 1.355;
/// Koła przednie: opony 1050×395R16 – średnica 1,05 m, szerokość 0,395 m, felga 16″.
pub const R_NOSE: f32 = 0.525;
const W_NOSE: f32 = 0.395;
const RIM_NOSE: f32 = 0.203 + 0.028;
/// Pełny skok amortyzatora od postoju do lotu (m).
pub const STROKE_AIR: f32 = 0.46;

/// Goleń przednia: oś skrętu (x), przegub (y), środek kół (y).
pub const NX: f32 = -31.4;
const NL: f32 = NX - 0.06;
const NP: f32 = -1.95;
const NY: f32 = GROUND + R_NOSE;
/// Reflektor kołowania na goleni przedniej.
/// Reflektory na goleni przedniej (szybki, goleń wypuszczona): kołowania pośrodku niżej, startowe po bokach
/// wyżej, zjazdu z pasa ukośnie w boki (rysunek świateł zewnętrznych Airbusa).
pub const TAXI_LAMP: Vec3 = Vec3::new(NL - 0.226, -4.0, 0.0);
pub const TAKEOFF_LAMP: [Vec3; 2] = [Vec3::new(NL - 0.24, -3.85, 0.12), Vec3::new(NL - 0.24, -3.85, -0.12)];
pub const TURNOFF_LAMP: [Vec3; 2] = [Vec3::new(NL - 0.12 - 0.0566, -3.62, 0.17 + 0.0566), Vec3::new(NL - 0.12 - 0.0566, -3.62, -0.17 - 0.0566)];

/// Wnęka podwozia głównego w owiewce (x) i drzwi: od osi kadłuba (z0) po bok owiewki (kąt a1 od grzbietu).
const BAY_X: (f32, f32) = (MX - 2.25, MX + 2.25);
const BAY_Z0: f32 = 0.15;
const BAY_A1: f32 = 1.45;
/// Wnęka przednia: przód, podział drzwi, tył (x) i półszerokość (z).
const NB: (f32, f32, f32, f32) = (-35.0 + super::a350::FWD, -31.95, -31.0, 0.56);

const GREY: Mat = Mat::new(0xc5cbd0, 0.52).finish(crate::geom::Finish::Paint);
const STEEL: Mat = Mat::metal(0xa4adb7, 0.7);
const CHROME: Mat = Mat::metal(0xe6ebf0, 0.965);
const DARK: Mat = Mat::metal(0x3d434b, 0.45);
const TYRE: Mat = Mat::new(0x303236, 0.15).finish(crate::geom::Finish::Rubber);
const GROOVE: Mat = Mat::new(0x0a0c0e, 0.05).finish(crate::geom::Finish::Rubber);
const RIM: Mat = Mat::metal(0xc9cfd6, 0.7).finish(crate::geom::Finish::Brushed);
const RIM_FACE: Mat = Mat::new(0x2a2f35, 0.3);
const SPOKE: Mat = Mat::metal(0xd6dbe1, 0.7).finish(crate::geom::Finish::Brushed);
const HUB: Mat = Mat::metal(0xe2e6ea, 0.75).finish(crate::geom::Finish::Brushed);
const BRAKE: Mat = Mat::metal(0x2b2f35, 0.4);
const CALIPER: Mat = Mat::metal(0x9aa2ab, 0.55);
const PISTON: Mat = Mat::metal(0xb9c0c8, 0.6);
const MANIFOLD: Mat = Mat::metal(0x8b939c, 0.5);
const ROD: Mat = Mat::metal(0x7c848e, 0.5);
const PIPE: Mat = Mat::metal(0x3b4048, 0.4);
const HOSE: Mat = Mat::new(0x2a2e34, 0.25).finish(crate::geom::Finish::Rubber);
const CABLE: Mat = Mat::new(0x11151a, 0.2);
const SPRING: Mat = Mat::metal(0xc9ced4, 0.7);
const LENS: Mat = Mat::new(0xf2f6fa, 0.95);
const BELLY: Mat = Mat::new(0xd6dadf, 0.45).finish(crate::geom::Finish::Paint);
const WING: Mat = Mat::new(0xd3d8de, 0.45).finish(crate::geom::Finish::Paint);
const PAINT: Mat = Mat::new(0xeef1f4, 0.62).finish(crate::geom::Finish::Paint);
const BAY: Mat = Mat::new(0x0d1013, 0.1);
const SEAM: Mat = Mat::new(0x59616a, 0.2);
const FITTING: Mat = Mat::metal(0xb08a3a, 0.5);
/// Wnętrze drzwi wnęk: podkład antykorozyjny (zielonkawoszary).
const PRIMER: Mat = Mat::new(0x9fb3a6, 0.35);
const RUBBER: Mat = Mat::new(0x16191d, 0.15).finish(crate::geom::Finish::Rubber);
const PANEL: Mat = Mat::new(0xc3c8ce, 0.5);
const SAFETY: Mat = Mat::new(0xf08a1c, 0.5);
const FLAG: Mat = Mat::new(0xd91c1c, 0.35);

fn id(n: u32) -> u32 {
    Part::Gear.id() | node::bits(n)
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

/// Koło: opona radialna z rowkami bieżnika, felga dzielona (dwie połówki skręcone śrubami), piasta z kołpakiem,
/// zawór do pompowania i czujnik ciśnienia opony; od strony wózka hamulec z tłoczkami, trzpieniami zużycia
/// i czujnikiem temperatury. Oś koła wzdłuż z, `rim` – promień osadzenia stopki opony, `hub` – strona
/// zewnętrzna (+1 / −1), `brake` – koło główne z hamulcem węglowym. Opona, felga i piasta toczą się na węźle
/// `nr`; obudowa hamulca z tłoczkami zostaje na osi (węzeł `n`).
#[allow(clippy::too_many_arguments)]
fn wheel(g: &mut G, c: Vec3, r: f32, rim: f32, w: f32, hub: f32, brake: bool, n: u32, nr: u32) {
    let hw = w / 2.0;
    let ri = rim;
    // profil opony radialnej (od stopki do bieżnika): bok wybrzuszony najszerzej mniej więcej w połowie
    // wysokości, zaokrąglony bark i płaski bieżnik na ok. 60% szerokości
    let side: [(f32, f32); 12] = [(0.0, 0.8), (0.05, 0.86), (0.15, 0.94), (0.3, 0.99), (0.45, 1.0), (0.6, 0.98), (0.72, 0.94), (0.82, 0.88), (0.9, 0.8), (0.95, 0.72), (0.985, 0.65), (1.0, 0.6)];
    let mut prof: Vec<(f32, f32)> = side.iter().map(|&(t, k)| (-hw * k, ri + t * (r - ri))).collect();
    prof.extend(side.iter().rev().map(|&(t, k)| (hw * k, ri + t * (r - ri))));
    let mut tyre = Piece::revolve(&prof, 48, Vec3::ZERO).transformed(|q| c + Vec3::new(q.y, q.z, q.x));
    tyre.cols = Some(tyre.pos.iter().map(|&q| {
        let v = q - c;
        let angle = v.y.atan2(v.x);
        let dust = (10.0 + 5.0 * (angle * 7.0 + v.z * 41.0).sin() + 4.0 * (angle * 13.0).cos()) as u8;
        if v.z.abs() < w * 0.33 {
            Mat { rgb: [66 + dust, 65 + dust, 64 + dust], gloss: 0.22, ..TYRE }
        } else {
            Mat { rgb: [53 + dust, 54 + dust, 56 + dust], ..TYRE }
        }
    }).collect());
    g.add(&tyre, TYRE, nr);
    // cztery rowki wzdłuż obwodu (opony lotnicze nie mają poprzecznego wzoru)
    for u in [-0.22f32, -0.075, 0.075, 0.22] {
        g.ring_z(c + Vec3::Z * u * w, r + 0.001, 0.008, 60, GROOVE, nr);
    }
    // żeberko ochronne nad stopką po obu bokach
    for s in [1.0f32, -1.0] {
        g.ring_z(c + Vec3::Z * s * hw * 0.84, ri + 0.045, 0.007, 48, TYRE, nr);
    }
    // felga: obręcz pod oponą i ranty trzymające stopki
    g.rev_z(c, &[(-0.42 * w, ri * 0.99), (0.42 * w, ri * 0.99)], 40, RIM, nr);
    for s in [1.0f32, -1.0] {
        g.ring_z(c + Vec3::Z * s * hw * 0.8, ri, 0.016, 48, RIM, nr);
    }
    // tarcza zewnętrznej połówki felgi: stożkowo wgłębiona ku piaście, z żebrami
    let z = |k: f32| hub * w * k;
    let web = [(z(0.4), ri * 0.98), (z(0.36), ri * 0.82), (z(0.3), ri * 0.6), (z(0.26), ri * 0.45), (z(0.26), 0.0)];
    g.rev_z(c, &web, 40, RIM_FACE, nr);
    g.ring_z(c + Vec3::Z * z(0.4), ri * 0.97, 0.018, 40, SPOKE, nr);
    for i in 0..10 {
        let t = (i as f32 + 0.5) / 10.0 * std::f32::consts::TAU;
        let rad = Vec3::new(t.cos(), t.sin(), 0.0);
        let tan = Vec3::new(-t.sin(), t.cos(), 0.0);
        let ax = (rad * ri * 0.27 + Vec3::Z * z(0.07)).normalize();
        g.all(obox(c + rad * ri * 0.66 + Vec3::Z * z(0.315), [ax, tan, ax.cross(tan)], Vec3::new(ri * 0.15, 0.008, 0.012)), SPOKE, nr);
    }
    // śruby łączące połówki felgi: łeb z podkładką i nakrętka sześciokątna na wieńcu tarczy
    let bolts = if brake { 18 } else { 14 };
    for i in 0..bolts {
        let t = i as f32 / bolts as f32 * std::f32::consts::TAU;
        let p = c + Vec3::new(t.cos() * ri * 0.86, t.sin() * ri * 0.86, z(0.37));
        g.add(&Piece::cylinder(p, Vec3::Z, 0.019, 0.018, 6), STEEL, nr);
        g.pin(p + Vec3::Z * z(0.035), Vec3::Z, 0.009, 0.02, DARK, nr);
    }
    // piasta z kołpakiem i śrubami kołpaka
    let a = z(0.3);
    let rh = ri * 0.48;
    g.rev_z(c, &[(a - 0.03 * hub, rh), (a + 0.05 * hub, rh * 0.82), (a + 0.05 * hub, 0.0)], 28, HUB, nr);
    g.rev_z(c, &[(a + 0.05 * hub, rh * 0.6), (a + 0.09 * hub, rh * 0.5), (a + 0.11 * hub, rh * 0.3), (a + 0.115 * hub, 0.0)], 24, STEEL, nr);
    for i in 0..8 {
        let t = i as f32 / 8.0 * std::f32::consts::TAU;
        g.pin(c + Vec3::new(t.cos() * rh * 0.7, t.sin() * rh * 0.7, a + 0.055 * hub), Vec3::Z, 0.011, 0.02, DARK, nr);
    }
    let nut = c + Vec3::Z * (a + 0.116 * hub);
    g.add(&Piece::cylinder(nut, Vec3::Z, rh * 0.26, 0.026, 6), DARK, nr);
    let lock = nut + Vec3::Z * hub * 0.014;
    g.ring_z(lock + Vec3::Y * 0.032, 0.007, 0.002, 10, STEEL, nr);
    for sign in [-1.0, 1.0] {
        g.pipe(&[lock + Vec3::Y * 0.026, lock - Vec3::Y * 0.009,
            lock + Vec3::new(sign * 0.014, -0.035, -0.008 * hub)], 0.002, STEEL, nr);
    }
    // zawór do pompowania (azot) z kapturkiem i czujnik ciśnienia opony po przeciwnej stronie piasty;
    // obok zaworu – zawór nadmiarowy (chroni przed przepompowaniem)
    let (tv, tp) = (0.35f32, 0.35 + std::f32::consts::PI);
    let vp = c + Vec3::new(tv.cos(), tv.sin(), 0.0) * ri * 0.7 + Vec3::Z * z(0.33);
    g.pin(vp + Vec3::Z * z(0.05), Vec3::Z, 0.007, 0.09, STEEL, nr);
    g.pin(vp + Vec3::Z * z(0.1), Vec3::Z, 0.011, 0.022, DARK, nr);
    let ov = c + Vec3::new((tv + 0.5).cos(), (tv + 0.5).sin(), 0.0) * ri * 0.7 + Vec3::Z * z(0.33);
    g.pin(ov + Vec3::Z * z(0.025), Vec3::Z, 0.014, 0.04, STEEL, nr);
    let sp = c + Vec3::new(tp.cos(), tp.sin(), 0.0) * ri * 0.66 + Vec3::Z * z(0.32);
    g.pin(sp + Vec3::Z * z(0.035), Vec3::Z, 0.026, 0.05, DARK, nr);
    g.pin(sp + Vec3::Z * z(0.065), Vec3::Z, 0.018, 0.012, CALIPER, nr);
    if brake {
        // pakiet tarcz węglowych i obudowa tłoczków od strony wózka
        g.pin(c - Vec3::Z * z(0.12), Vec3::Z, ri * 0.60, w * 0.62, BRAKE, n);
        for j in 0..9 {
            let rotor = j % 2 == 1;
            let center = c + Vec3::Z * z(0.15 - j as f32 * 0.067);
            let mat = if rotor { Mat::new(0x443f3a, 0.22).finish(crate::geom::Finish::Composite) } else { BRAKE };
            g.pin(center, Vec3::Z, ri * if rotor { 0.93 } else { 0.87 }, w * 0.056, mat, if rotor { nr } else { n });
        }
        g.ring_z(c - Vec3::Z * z(0.46), ri * 0.78, 0.012, 36, Mat::metal(0x655346, 0.34), n);
        for j in 0..8 {
            let t = (j as f32 + 0.5) * std::f32::consts::FRAC_PI_4;
            let key = c + Vec3::new(t.cos(), t.sin(), 0.0) * ri * 0.94;
            g.pin(key - Vec3::Z * z(0.12), Vec3::Z, 0.012, w * 0.62, STEEL, nr);
        }
        g.pin(c - Vec3::Z * hub * w * 0.46, Vec3::Z, ri * 0.78, 0.08, CALIPER, n);
        for i in 0..8 {
            let t = i as f32 / 8.0 * std::f32::consts::TAU;
            g.pin(c + Vec3::new(t.cos() * ri * 0.62, t.sin() * ri * 0.62, -hub * w * 0.5), Vec3::Z, 0.03, 0.06, PISTON, n);
        }
        // dwa trzpienie zużycia: im krócej wystają z obudowy, tym cieńszy pakiet tarcz
        for t in [0.8f32, 0.8 + std::f32::consts::PI] {
            let q = c + Vec3::new(t.cos(), t.sin(), 0.0) * ri * 0.86 - Vec3::Z * hub * w * 0.46;
            g.pin(q, Vec3::Z, 0.025, 0.05, CALIPER, n);
            g.pin(q - Vec3::Z * hub * 0.07, Vec3::Z, 0.008, 0.1, CHROME, n);
        }
        // czujnik temperatury hamulca na górze obudowy, z przewodem ku osi
        let ts = c + Vec3::Y * ri * 0.8 - Vec3::Z * hub * w * 0.47;
        g.pin(ts, Vec3::Y, 0.018, 0.07, DARK, n);
        g.hose(&[ts + Vec3::Y * 0.035, ts + Vec3::new(0.05, 0.06, -hub * 0.05), c + Vec3::new(0.12, 0.13, -hub * (w * 0.5 + 0.12))], 0.006, CABLE, n);
    } else {
        g.rev_z(c - Vec3::Z * hub * w * 0.36, &[(0.0, 0.0), (0.0, ri * 0.98)], 40, RIM_FACE, nr);
        // wewnętrzna połówka felgi też ma śruby łączące (widać je od strony goleni)
        for i in 0..bolts {
            let t = i as f32 / bolts as f32 * std::f32::consts::TAU;
            let p = c + Vec3::new(t.cos() * ri * 0.86, t.sin() * ri * 0.86, -hub * w * 0.37);
            g.add(&Piece::cylinder(p, Vec3::Z, 0.017, 0.018, 6), STEEL, nr);
        }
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
/// Zastrzały boczne (przedni i tylny): zawieszenie w konstrukcji skrzydła, kolano (lekko do środka i w dół
/// od linii zastrzału – tak się składa przy chowaniu), punkt na goleni.
fn stays() -> [(Vec3, Vec3, Vec3); 2] {
    [-1.0f32, 1.0].map(|s| {
        // Tylne okucie pod stałą częścią skrzydła, przed obrysem opuszczonej klapy.
        let a = Vec3::new(MX + if s < 0.0 { -1.05 } else { -0.31 }, -1.95, MZ - 1.2);
        let b = Vec3::new(MX + 0.12 * s, -3.5, MZ - 0.17);
        let (dy, dz) = (b.y - a.y, b.z - a.z);
        let l = dy.hypot(dz);
        (a, a.lerp(b, 0.5) + Vec3::new(0.0, -dz / l, dy / l) * 0.35, b)
    })
}
/// Kolano dwóch równych ramion między g i e, odsunięte w kierunku `side` tak, żeby ramiona były o `slack`
/// dłuższe od odległości końców (przy chowaniu końce trochę się oddalają).
fn bent(g: Vec3, e: Vec3, side: Vec3, slack: f32) -> Vec3 {
    let d = e - g;
    let n = (side - d * side.dot(d) / d.length_squared()).normalize();
    g.lerp(e, 0.5) + n * d.length() / 2.0 * ((1.0 + slack).powi(2) - 1.0).sqrt()
}
/// Zastrzał blokujący zastrzału `k`: ucho na goleni (od środka, poniżej dolnego okucia zastrzału), kolano,
/// kolano zastrzału bocznego. Punkty dobrane tak, żeby przy chowaniu końce prawie się nie oddalały.
fn lock_pts(k: usize) -> (Vec3, Vec3, Vec3) {
    let (_, sk, _) = stays()[k];
    let s = if k == 0 { -1.0 } else { 1.0 };
    let g = Vec3::new(MX + 0.12 * s, -3.9, MZ - 0.25);
    (g, bent(g, sk, Vec3::new(0.0, 1.0, 1.0), 0.03), sk)
}
/// Zastrzał przedniej goleni: zawieszenie w przedniej górnej części wnęki, kolano (lekko przed linią
/// zastrzału), ucho na goleni.
fn ndrag_pts() -> (Vec3, Vec3, Vec3) {
    let a = Vec3::new(NL - 2.4, -1.45, 0.0);
    let b = Vec3::new(NL + 0.02, -3.4, 0.0);
    let d = (b - a).normalize();
    (a, a.lerp(b, 0.53) + Vec3::new(-d.y.abs(), -d.x, 0.0) * 0.12, b)
}
/// Zastrzał blokujący przedniej goleni: ucho z przodu goleni (poniżej ucha zastrzału), kolano, kolano zastrzału.
fn nlock_pts() -> (Vec3, Vec3, Vec3) {
    let (_, k, _) = ndrag_pts();
    let g = Vec3::new(NL - 0.2, -3.75, 0.12);
    let e = k + Vec3::Z * 0.12;
    (g, bent(g, e, Vec3::new(1.0, 1.0, 0.0), 0.02), e)
}
/// Siłownik chowania przedniej goleni: cylinder zawieszony pod podłogą kokpitu, ucho na dźwigni nad osią
/// obrotu goleni; długość cylindra.
fn nret_pts() -> (Vec3, Vec3, f32) {
    (Vec3::new(NL - 0.8, -1.38, 0.22), Vec3::new(NL, -1.5, 0.22), 0.7)
}
/// Siłownik przednich drzwi wnęki przedniej (strona `s`): zawieszenie w konstrukcji, ucho na dźwigni drzwi
/// przy przednim zawiasie.
fn ndoor_act_pts(s: f32) -> (Vec3, Vec3) {
    let p0 = fus_bottom(NB.0 + 0.1, s * NB.3, 0.006);
    (p0 + Vec3::new(0.42, 0.24, -s * 0.16), p0 + Vec3::new(0.0, 0.16, -s * 0.06))
}
/// Siłownik chowania: cylinder zawieszony w skrzydle (a), ucho na goleni (b), długość cylindra.
fn ret_pts() -> (Vec3, Vec3, f32) {
    (Vec3::new(MX - 0.3, TOP + 0.3, MZ + 0.9), Vec3::new(MX - 0.3, TOP - 1.0, MZ), 1.1)
}
/// Rolka zamka górnego goleni głównej (lewej): na goleni wypuszczonej i po schowaniu (tam stoi hak zamka).
fn uplock_main() -> (Vec3, Vec3) {
    // Po złożeniu goleni rolka i hak trafiają do wnęki po wewnętrznej stronie klapy.
    let r = Vec3::new(MX + 0.34, -4.0, MZ - 0.05);
    let pv = Vec3::new(MX, TOP, MZ);
    let up = Mat4::from_translation(pv) * Mat4::from_rotation_x(SWING) * Mat4::from_translation(-pv);
    (r, up.transform_point3(r))
}
/// Rolka zamka górnego goleni przedniej (z przodu goleni): wypuszczona i schowana.
fn uplock_nose() -> (Vec3, Vec3) {
    let r = Vec3::new(NL - 0.2, -2.55, 0.0);
    let np = Vec3::new(NL, NP, 0.0);
    let up = Mat4::from_translation(np) * Mat4::from_rotation_z(-std::f32::consts::FRAC_PI_2) * Mat4::from_translation(-np);
    (r, up.transform_point3(r))
}
/// Otwarcie drzwi wnęk w fazie chowania `r` (0 – wypuszczone, 1 – schowane): drzwi wnęk głównych i przednie
/// skrzydła wnęki przedniej otwierają się na początku (0–0,12) i zamykają na końcu (0,88–1) – tak samo przy
/// wypuszczaniu, w odwrotnej kolejności; tylne skrzydła wnęki przedniej są otwarte, dopóki goleń jest wypuszczona.
pub fn doors(r: f32) -> (f32, f32) {
    let door = smooth(0.0, 1.0, r / 0.12).min(smooth(0.0, 1.0, (1.0 - r) / 0.12));
    let aft = 1.0 - smooth(0.0, 1.0, (r - 0.86) / 0.12);
    (door, aft)
}
/// Siłownik drzwi wnęki głównej (strona `s`, + lewa): zawieszenie na belce kilowej nad zawiasem i ucho na
/// dźwigni drzwi przy tylnej krawędzi wnęki.
fn main_door_act_pts(s: f32) -> (Vec3, Vec3) {
    let x = BAY_X.1 - 0.45;
    let h = fair_pt(x, bay_a0(), 0.008);
    let lug = fair_pt(x, bay_a0() + 0.1, -0.07);
    let m = Vec3::new(1.0, 1.0, s);
    ((Vec3::new(x, h.y + 0.5, h.z - 0.1)) * m, lug * m)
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

fn clamp(g: &mut G, center: Vec3, sign: f32, node: u32) {
    g.cube(center - Vec3::X * sign * 0.023, Vec3::new(0.043, 0.016, 0.033), STEEL, node);
    g.pin(center, Vec3::Y, 0.021, 0.044, DARK, node);
    g.add(&Piece::cylinder(center + Vec3::X * sign * 0.025, Vec3::X, 0.013, 0.012, 6), HUB, node);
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
        for s in [-1.0, 1.0] {
            clamp(g, Vec3::new(MX + 0.24 * s, y, MZ + 0.12), s, gp);
        }
    }
    // rolka zamka górnego z tyłu goleni: po schowaniu wchodzi w hak zamka w konstrukcji nad wnęką
    // (oś rolki wzdłuż x – prostopadle do płaszczyzny, w której goleń się obraca)
    let (ur, _) = uplock_main();
    g.cube(ur - Vec3::new(0.08, 0.0, 0.0), Vec3::new(0.06, 0.05, 0.045), GREY, gp);
    g.pin(ur, Vec3::X, 0.04, 0.07, STEEL, gp);
    g.pin(ur, Vec3::X, 0.018, 0.1, DARK, gp);
    // zawór napełniania amortyzatora azotem (z kapturkiem) i tabliczka z wykresem napełniania na
    // zewnętrznej stronie cylindra
    let v = Vec3::new(MX + 0.06, -2.4, MZ + 0.215);
    g.cube(v, Vec3::new(0.035, 0.045, 0.03), STEEL, gp);
    g.pin(v + Vec3::Z * 0.045, Vec3::Z, 0.012, 0.04, STEEL, gp);
    g.pin(v + Vec3::Z * 0.07, Vec3::Z, 0.016, 0.02, DARK, gp);
    g.cube(Vec3::new(MX - 0.08, -2.75, MZ + 0.205), Vec3::new(0.075, 0.1, 0.012), GREY, gp);
    g.cube(Vec3::new(MX - 0.08, -2.75, MZ + 0.218), Vec3::new(0.068, 0.092, 0.002), PANEL, gp);
    // wiązka przewodów czujników (temperatura hamulców, ciśnienie opon, prędkość kół) w osłonie
    // spiralnej wzdłuż goleni, z przewężeniem ku tłoczysku
    g.pipe(&[Vec3::new(MX - 0.2, TOP - 0.4, MZ - 0.12), Vec3::new(MX - 0.2, -3.9, MZ - 0.12)], 0.016, CABLE, gp);
    g.hose(&[Vec3::new(MX - 0.2, -3.9, MZ - 0.12), Vec3::new(MX - 0.36, -4.3, MZ - 0.24), Vec3::new(MX - 0.22, -4.75, MZ - 0.18), Vec3::new(MX - 0.2, WY + 0.4, MZ - 0.17)], 0.013, CABLE, gl);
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
    // zastrzały boczne (przedni i tylny): górne ramię w konstrukcji, dolne na goleni; każdy z zastrzałem
    // blokującym (dwa ramiona od goleni do kolana zastrzału), siłownikiem zastrzału blokującego i dwiema
    // sprężynami ryglującymi
    let stay_n = [[node::STAY_UP[i], node::STAY_LO[i]], [node::STAY2_UP[i], node::STAY2_LO[i]]];
    for (k, (sa, sk, sb)) in stays().into_iter().enumerate() {
        let [nu, nl] = stay_n[k];
        g.rod(sa, sk, 0.075, GREY, nu);
        g.pin(sa, Vec3::X, 0.09, 0.26, STEEL, node::STATIC);
        g.cube(sa + Vec3::Y * 0.1, Vec3::new(0.14, 0.08, 0.12), GREY, node::STATIC); // okucie w skrzydle
        g.rod(sk, sb, 0.085, GREY, nl);
        g.pin(sk, Vec3::X, 0.09, 0.24, STEEL, nl);
        g.pin(sb, Vec3::X, 0.08, 0.22, STEEL, gp);
        let (lg, lk, le) = lock_pts(k);
        let [lu, ll] = [node::LOCK[i][2 * k], node::LOCK[i][2 * k + 1]];
        g.rod(lg, lk, 0.04, GREY, lu);
        g.rod(lk, le, 0.04, GREY, ll);
        g.cube(lg, Vec3::new(0.06, 0.06, 0.06), GREY, gp); // ucho na goleni
        g.pin(lg, Vec3::X, 0.045, 0.16, STEEL, gp);
        g.pin(lk, Vec3::X, 0.05, 0.16, STEEL, ll);
        g.pin(le, Vec3::X, 0.045, 0.16, STEEL, nl);
        let off = Vec3::X * if k == 0 { -0.08 } else { 0.08 };
        let (a1, a2) = (lg.lerp(lk, 0.12) + off, lg.lerp(lk, 0.85) + off);
        g.rod(a1, a1.lerp(a2, 0.55), 0.026, DARK, lu); // siłownik zastrzału blokującego
        g.rod(a1.lerp(a2, 0.5), a2, 0.012, CHROME, lu);
        for dx in [-0.05f32, 0.05] {
            g.spring(lk.lerp(le, 0.2) + Vec3::new(dx, 0.0, 0.0), sk.lerp(sb, 0.45) + Vec3::new(dx, 0.0, 0.0), 0.02, 8, ll);
        }
        // czujnik zbliżeniowy zamka (podwójny – dla obu komputerów podwozia) i jego płytka na ramieniu:
        // gdy zamek jest wyprostowany, płytka stoi tuż przed czujnikiem
        let ps = lk.lerp(lg, 0.22) + Vec3::Y * 0.065;
        g.cube(ps, Vec3::new(0.03, 0.02, 0.025), GREY, lu);
        g.pin(ps + Vec3::Y * 0.035, Vec3::Y, 0.014, 0.05, DARK, lu);
        g.hose(&[ps + Vec3::new(0.0, 0.06, 0.0), ps + Vec3::new(0.0, 0.1, 0.06), lg + Vec3::new(0.0, 0.08, 0.05)], 0.005, CABLE, lu);
        g.cube(lk.lerp(le, 0.18) + Vec3::Y * 0.06, Vec3::new(0.03, 0.006, 0.02), STEEL, ll);
    }
    // zamek górny (hak z siłownikiem odblokowania) w konstrukcji nad schowaną goleną
    {
        let (_, st) = uplock_main();
        let bx = st + Vec3::new(0.15, 0.04, 0.0);
        g.cube(bx, Vec3::new(0.09, 0.11, 0.08), GREY, node::STATIC);
        g.cube(st + Vec3::new(0.02, -0.06, 0.0), Vec3::new(0.08, 0.016, 0.035), DARK, node::STATIC); // hak pod rolką
        g.rod(bx + Vec3::new(0.0, 0.11, 0.0), bx + Vec3::new(0.0, 0.32, 0.0), 0.04, GREY, node::STATIC);
        g.rod(bx + Vec3::new(0.09, 0.0, 0.05), bx + Vec3::new(0.32, 0.05, 0.05), 0.022, DARK, node::STATIC); // siłownik
        g.hose(&[bx + Vec3::new(0.32, 0.05, 0.05), bx + Vec3::new(0.42, 0.2, 0.08), bx + Vec3::new(0.45, 0.35, 0.05)], 0.008, HOSE, node::STATIC);
        g.pin(bx + Vec3::new(-0.04, 0.0, 0.09), Vec3::Z, 0.012, 0.03, DARK, node::STATIC); // czujnik „zamknięty”
    }
    // siłownik chowania: cylinder w skrzydle i chromowane tłoczysko zaczepione u góry goleni
    let (ra, rb, body) = ret_pts();
    let d0 = (rb - ra).normalize();
    g.rod(ra, ra + d0 * body, 0.1, GREY, node::RET_BODY[i]);
    g.pin(ra, Vec3::X, 0.11, 0.24, STEEL, node::RET_BODY[i]);
    g.rod(ra + d0 * (body - 0.15), rb, 0.055, CHROME, node::RET_ROD[i]);

    // tłoczysko z widełkami (sięga w głąb cylindra dalej niż pełny skok)
    g.pin(Vec3::new(MX, CYL_END - 0.105, MZ), up, 0.216, 0.035, STEEL, gp);
    g.pin(Vec3::new(MX, CYL_END - 0.13, MZ), up, 0.173, 0.024, GROOVE, gp);
    g.pin(Vec3::new(MX, CYL_END - 0.19, MZ), up, 0.156, 0.009, Mat::metal(0x847465, 0.58), gl);
    g.rod(Vec3::new(MX, CYL_END + 0.75, MZ), Vec3::new(MX, WY + 0.18, MZ), 0.155, CHROME, gl);
    g.pin(Vec3::new(MX, WY + 0.12, MZ), Vec3::Z, 0.15, 0.56, GREY, gl);
    g.cube(Vec3::new(MX, WY + 0.32, MZ), Vec3::new(0.21, 0.07, 0.26), GREY, gl);
    for s in [1.0f32, -1.0] {
        g.cube(Vec3::new(MX, WY + 0.16, MZ + 0.235 * s), Vec3::new(0.2, 0.21, 0.025), GREY, gl);
        g.add(&Piece::cylinder(Vec3::new(MX, WY + 0.12, MZ + 0.3 * s), Vec3::Z, 0.1, 0.05, 6), STEEL, gl);
    }
    // siłownik ustawiający wózek: z goleni do ucha na końcu belki
    g.rod(Vec3::new(MX + 0.22, -4.05, MZ), Vec3::new(MX + 1.1, WY + 0.6, MZ), 0.07, DARK, gl);
    g.rod(Vec3::new(MX + 1.0, WY + 0.67, MZ), Vec3::new(MX + 1.77, WY + 0.15, MZ), 0.04, CHROME, node::BOGIE[i]);

    // ---- wózek: kuta belka gruba w środku i zwężająca się ku końcom
    let b = node::BOGIE[i];
    let by = WY + 0.06;
    g.pin(Vec3::new(MX, by, MZ), Vec3::X, 0.15, 2.7, GREY, b);
    for e in [1.0f32, -1.0] {
        let c = Vec3::new(MX + e * 1.7, by, MZ);
        let p = Piece::revolve(&[(-0.35, 0.15), (0.35, 0.1), (0.35, 0.0)], 24, Vec3::ZERO).transformed(|q| c + Vec3::new(q.x * e, q.y, q.z));
        g.add(&if e < 0.0 { p.flipped() } else { p }, GREY, b);
    }
    g.cube(Vec3::new(MX, WY + 0.1, MZ), Vec3::new(0.31, 0.18, 0.18), GREY, b);
    for (j, dx) in [-AXLE, 0.0, AXLE].into_iter().enumerate() {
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
            // ucho obudowy hamulca, na którym kończy się drążek reakcyjny
            g.rod(Vec3::new(MX + dx, WY - 0.3, MZ + 0.32 * s), Vec3::new(MX + dx, WY - 0.24, MZ + 0.5 * s), 0.035, CALIPER, n);
            wheel(g, Vec3::new(MX + dx, WY, MZ + 0.72 * s), R_MAIN, RIM_MAIN, W_MAIN, s, true, n, nr);
        }
    }
    // ucho holownicze z przodu belki, ucha siłownika z tyłu
    g.ring_z(Vec3::new(MX - 2.09, by, MZ), 0.07, 0.025, 20, STEEL, b);
    for s in [1.0f32, -1.0] {
        g.cube(Vec3::new(MX + 1.79, WY + 0.17, MZ + 0.07 * s), Vec3::new(0.09, 0.08, 0.0175), GREY, b);
        // przewody hamulców wzdłuż belki (dwa niezależne układy hydrauliczne)
        let z1 = MZ + 0.1 * s;
        let z2 = MZ + 0.19 * s;
        g.pipe(&[Vec3::new(MX - 1.15, WY + 0.24, z1), Vec3::new(MX - 0.32, WY + 0.24, z1), Vec3::new(MX - 0.32, WY + 0.3, z2), Vec3::new(MX + 0.32, WY + 0.3, z2), Vec3::new(MX + 0.32, WY + 0.24, z1), Vec3::new(MX + 1.57, WY + 0.24, z1)], 0.014, PIPE, b);
        // przewody czujników wzdłuż boku belki, z obejmami, do każdej osi
        let zc = MZ + 0.165 * s;
        g.pipe(&[Vec3::new(MX - AXLE, WY + 0.08, zc), Vec3::new(MX + 0.5, WY + 0.08, zc), Vec3::new(MX + 0.6, WY + 0.17, zc), Vec3::new(MX + AXLE - 0.2, WY + 0.17, zc)], 0.008, CABLE, b);
        for xc in [-0.9f32, -0.45, 0.4] {
            g.pin(Vec3::new(MX + xc, WY + 0.08, zc), Vec3::X, 0.014, 0.025, STEEL, b);
        }
    }
    g.pin(Vec3::new(MX + 1.79, WY + 0.2, MZ), Vec3::Z, 0.03, 0.2, STEEL, b);
    // siłownik tylnej osi skrętnej
    g.rod(Vec3::new(MX + 0.55, WY + 0.06, MZ + 0.18), Vec3::new(MX + 1.2, WY + 0.02, MZ + 0.18), 0.05, DARK, b);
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
    // dźwignia nad osią obrotu – za nią ciągnie siłownik chowania
    g.rod(Vec3::new(x, NP, 0.22), Vec3::new(x, -1.5, 0.22), 0.06, GREY, gp);
    g.pin(Vec3::new(x, NP, 0.11), Vec3::Z, 0.075, 0.24, GREY, gp);
    // siłownik chowania: cylinder zawieszony pod podłogą kokpitu, tłoczysko do dźwigni
    let (ra, rb, body) = nret_pts();
    let d0 = (rb - ra).normalize();
    g.rod(ra, ra + d0 * body, 0.065, GREY, node::N_RET[0]);
    g.pin(ra, Vec3::Z, 0.07, 0.16, STEEL, node::N_RET[0]);
    g.cube(ra + Vec3::Y * 0.09, Vec3::new(0.08, 0.06, 0.1), GREY, node::STATIC);
    g.rod(rb - d0 * 0.75, rb, 0.032, CHROME, node::N_RET[1]);
    g.pin(rb, Vec3::Z, 0.045, 0.12, STEEL, node::N_RET[1]);
    // zastrzał: górny drążek w kształcie litery A (zawieszony na rurze w poprzek wnęki) i dolny do goleni
    let (da, dk, db) = ndrag_pts();
    for z in [0.32f32, -0.32] {
        g.rod(da + Vec3::Z * z, dk + Vec3::Z * z * 0.25, 0.05, GREY, node::N_DRAG[0]);
        g.cube(da + Vec3::new(0.0, 0.1, z * 1.15), Vec3::new(0.09, 0.07, 0.05), GREY, node::STATIC); // okucia we wnęce
    }
    g.pin(da, Vec3::Z, 0.055, 0.78, STEEL, node::N_DRAG[0]);
    g.rod(da.lerp(dk, 0.55) + Vec3::Z * 0.25, da.lerp(dk, 0.55) - Vec3::Z * 0.25, 0.035, GREY, node::N_DRAG[0]);
    g.pin(dk, Vec3::Z, 0.065, 0.26, STEEL, node::N_DRAG[1]);
    g.rod(dk, db, 0.06, GREY, node::N_DRAG[1]);
    g.pin(db, Vec3::Z, 0.06, 0.2, STEEL, gp);
    // zastrzał blokujący z siłownikiem i dwiema sprężynami ryglującymi
    let (lg, lk, le) = nlock_pts();
    g.rod(lg, lk, 0.032, GREY, node::N_LOCK[0]);
    g.rod(lk, le, 0.032, GREY, node::N_LOCK[1]);
    g.cube(lg, Vec3::new(0.05, 0.05, 0.05), GREY, gp);
    g.pin(lg, Vec3::Z, 0.04, 0.12, STEEL, gp);
    g.pin(lk, Vec3::Z, 0.042, 0.13, STEEL, node::N_LOCK[1]);
    g.pin(le, Vec3::Z, 0.04, 0.12, STEEL, node::N_DRAG[1]);
    let (a1, a2) = (lg.lerp(lk, 0.15) + Vec3::Z * 0.07, lg.lerp(lk, 0.85) + Vec3::Z * 0.07);
    g.rod(a1, a1.lerp(a2, 0.55), 0.022, DARK, node::N_LOCK[0]); // siłownik zastrzału blokującego
    g.rod(a1.lerp(a2, 0.5), a2, 0.01, CHROME, node::N_LOCK[0]);
    for dz in [-0.05f32, 0.05] {
        g.spring(lk.lerp(le, 0.2) + Vec3::Z * dz, dk.lerp(db, 0.4) + Vec3::Z * (0.06 + dz), 0.018, 8, node::N_LOCK[1]);
    }
    // panele serwisowe na zespole sterowania: 1GN (prawa strona) i 2GN (lewa) – holowanie, sterowanie,
    // interkom, wezwanie kokpitu, wyłączenie APU, oświetlenie
    for s in [1.0f32, -1.0] {
        let c = Vec3::new(x + 0.13, -3.9, 0.25 * s);
        g.cube(c, Vec3::new(0.08, 0.075, 0.05), PANEL, gp);
        g.cube(c + Vec3::Z * 0.052 * s, Vec3::new(0.075, 0.07, 0.003), Mat::new(0xb3b9c0, 0.55), gp); // pokrywa
        g.cube(c + Vec3::new(-0.06, 0.0, 0.058 * s), Vec3::new(0.008, 0.02, 0.006), DARK, gp); // zamek
        g.pin(c + Vec3::new(0.088, 0.03, 0.0), Vec3::X, 0.018, 0.02, DARK, gp); // złącze
        g.cube(c - Vec3::Z * 0.06 * s, Vec3::new(0.05, 0.05, 0.012), GREY, gp); // wspornik
    }
    // rolka zamka górnego z przodu goleni (oś w poprzek – goleń obraca się wokół osi z) i hak zamka we wnęce
    // nad schowaną goleną: szczęka od przodu rolki, z siłownikiem odblokowania i czujnikiem
    let (ur, st) = uplock_nose();
    g.cube(ur + Vec3::X * 0.06, Vec3::new(0.05, 0.045, 0.04), GREY, gp);
    g.pin(ur, Vec3::Z, 0.035, 0.1, STEEL, gp);
    g.pin(ur, Vec3::Z, 0.016, 0.13, DARK, gp);
    let bx = st + Vec3::Y * 0.12;
    g.cube(bx, Vec3::new(0.08, 0.07, 0.07), GREY, node::STATIC);
    g.cube(st + Vec3::new(-0.06, 0.01, 0.0), Vec3::new(0.016, 0.05, 0.03), DARK, node::STATIC);
    g.rod(bx + Vec3::Y * 0.07, bx + Vec3::Y * 0.3, 0.035, GREY, node::STATIC);
    g.rod(bx + Vec3::new(0.08, 0.02, 0.05), bx + Vec3::new(0.3, 0.06, 0.05), 0.02, DARK, node::STATIC);
    g.pin(bx + Vec3::new(-0.03, 0.0, -0.08), Vec3::Z, 0.011, 0.03, DARK, node::STATIC);
    // zawór napełniania amortyzatora azotem i tabliczka napełniania (prawa strona goleni)
    let v = Vec3::new(x + 0.03, -3.3, -0.135);
    g.cube(v, Vec3::new(0.03, 0.04, 0.025), STEEL, gp);
    g.pin(v - Vec3::Z * 0.04, Vec3::Z, 0.011, 0.035, STEEL, gp);
    g.pin(v - Vec3::Z * 0.062, Vec3::Z, 0.014, 0.018, DARK, gp);
    g.cube(Vec3::new(x + 0.03, -3.02, -0.128), Vec3::new(0.06, 0.08, 0.01), GREY, gp);
    g.cube(Vec3::new(x + 0.03, -3.02, -0.139), Vec3::new(0.055, 0.074, 0.002), PANEL, gp);
    // siłowniki sterowania kołem po obu stronach kołnierza
    for z in [0.21f32, -0.21] {
        g.rod(Vec3::new(x + 0.32, -4.05, z), Vec3::new(x + 0.02, -4.1, z * 1.05), 0.045, GREY, gp);
        g.rod(Vec3::new(x + 0.02, -4.1, z * 1.05), Vec3::new(x - 0.14, -4.12, z * 0.9), 0.028, STEEL, gp);
    }
    g.hose(&[Vec3::new(x + 0.32, -3.0, 0.16), Vec3::new(x + 0.4, -3.6, 0.22), Vec3::new(x + 0.33, -4.0, 0.22)], 0.018, HOSE, gp);
    g.pipe(&[Vec3::new(x + 0.16, -2.9, 0.1), Vec3::new(x + 0.16, -4.0, 0.1), Vec3::new(x + 0.2, -4.1, 0.05)], 0.014, PIPE, gp);
    g.pipe(&[Vec3::new(x + 0.16, -2.9, -0.1), Vec3::new(x + 0.16, -4.0, -0.1), Vec3::new(x + 0.2, -4.1, -0.05)], 0.014, PIPE, gp);
    for z in [-0.1, 0.1] {
        for y in [-3.1, -3.48, -3.9] {
            clamp(g, Vec3::new(x + 0.16, y, z), 1.0, gp);
        }
        g.add(&Piece::cylinder(Vec3::new(x + 0.16, -3.98, z), Vec3::Y, 0.022, 0.042, 6), STEEL, gp);
    }
    g.pin(Vec3::new(x + 0.04, -4.21, 0.0), Vec3::Y, 0.115, 0.04, STEEL, gp);
    g.pin(Vec3::new(x + 0.04, -4.24, 0.0), Vec3::Y, 0.101, 0.025, GROOVE, gp);
    // reflektory: kołowania i startu (przód goleni), zjazdu z pasa (ukośnie na boki)
    let glow = crate::geom::Mat::emit(0xfff4dc);
    for z in [0.12f32, -0.12] {
        g.cube(Vec3::new(x - 0.17, -3.85, z), Vec3::new(0.06, 0.08, 0.08), DARK, gp);
        g.pin(Vec3::new(x - 0.232, -3.85, z), Vec3::X, 0.062, 0.012, LENS, gp);
        g.pin(Vec3::new(x - 0.24, -3.85, z), Vec3::X, 0.05, 0.003, glow, node::TAKEOFF);
    }
    g.cube(Vec3::new(x - 0.17, -4.0, 0.0), Vec3::new(0.045, 0.045, 0.06), DARK, gp);
    g.pin(Vec3::new(x - 0.219, -4.0, 0.0), Vec3::X, 0.04, 0.01, LENS, gp);
    g.pin(Vec3::new(x - 0.226, -4.0, 0.0), Vec3::X, 0.032, 0.003, glow, node::TAXI);
    for s in [1.0f32, -1.0] {
        let d = Vec3::new(-0.7, 0.0, 0.7 * s).normalize();
        let c = Vec3::new(x - 0.12, -3.62, 0.17 * s);
        g.all(obox(c, [d, Vec3::Y, d.cross(Vec3::Y)], Vec3::new(0.06, 0.065, 0.065)), DARK, gp);
        g.pin(c + d * 0.065, d, 0.05, 0.012, LENS, gp);
        g.pin(c + d * 0.072, d, 0.04, 0.003, glow, node::TURNOFF);
    }
    // tłoczysko z kołami (skręca razem z dolną częścią goleni)
    g.rod(Vec3::new(x + 0.035, -4.1, 0.0), Vec3::new(x + 0.08, NY + 0.12, 0.0), 0.09, CHROME, gl);
    g.pin(Vec3::new(x + 0.08, NY, 0.0), Vec3::Z, 0.065, 1.06, STEEL, gl);
    g.cube(Vec3::new(x + 0.08, NY + 0.1, 0.0), Vec3::new(0.15, 0.11, 0.16), GREY, gl);
    // ucho holownicze: tu zaczepia się dyszel ciągnika przy wypychaniu
    g.cube(Vec3::new(x - 0.12, NY + 0.02, 0.0), Vec3::new(0.08, 0.05, 0.1), DARK, gl);
    g.pin(Vec3::new(x - 0.2, NY + 0.02, 0.0), Vec3::Z, 0.03, 0.24, STEEL, gl);
    // nożyce
    g.rod(Vec3::new(x - 0.12, -4.5, 0.0), Vec3::new(x - 0.36, -4.92, 0.0), 0.035, GREY, gl);
    g.rod(Vec3::new(x - 0.36, -4.92, 0.0), Vec3::new(x - 0.06, NY + 0.2, 0.0), 0.035, GREY, gl);
    g.pin(Vec3::new(x - 0.36, -4.92, 0.0), Vec3::Z, 0.035, 0.12, STEEL, gl);
    for z in [0.405f32, -0.405] {
        wheel(g, Vec3::new(x + 0.08, NY, z), R_NOSE, RIM_NOSE, W_NOSE, z.signum(), false, gl, node::WHEEL[6]);
    }
}

/// Czerwona flaga REMOVE BEFORE FLIGHT zwisająca od `top`; `n` – kierunek, z którego ją widać (napis po obu
/// stronach, czytany z góry na dół).
fn flag(m: &mut MeshBuilder, top: Vec3, n: Vec3, len: f32) {
    use super::a350::stencil::{width, Canvas, WHITE};
    let part = id(node::GEAR_PINS);
    let u = -Vec3::Y;
    let w = n.cross(u).normalize();
    for p in obox(top + u * (len / 2.0), [w, Vec3::Y, n], Vec3::new(0.026, len / 2.0, 0.002)) {
        m.add(&p, FLAG, part);
    }
    let txt = "REMOVE BEFORE FLIGHT";
    let h = 0.019;
    for nn in [n, -n] {
        let v = nn.cross(u);
        let at = move |a: f32, b: f32, lift: f32| top + u * a + v * b + nn * lift;
        let mut c = Canvas { m: &mut *m, part, at: &at, lift: 0.0035 };
        c.text(WHITE, txt, (len - width(txt) * h) / 2.0, -0.5 * h, h);
    }
}

/// Zabezpieczenia naziemne (węzeł widoczny tylko na postoju): bolce w kolanach zastrzałów blokujących obu
/// goleni głównych i przedniej oraz kołnierze na tłoczyskach siłowników przednich drzwi wnęki przedniej –
/// każde z linką i czerwoną flagą.
fn ground_locks(m: &mut MeshBuilder) {
    let part = id(node::GEAR_PINS);
    let add = |m: &mut MeshBuilder, p: Piece, mat: Mat| m.add(&p, mat, part);
    // bolec wzdłuż osi `ax` przez punkt `c`: trzpień, łeb, kółko, linka do flagi
    let pin = |m: &mut MeshBuilder, c: Vec3, ax: Vec3, n: Vec3| {
        add(m, Piece::cylinder(c, ax, 0.013, 0.24, 10), SAFETY);
        let head = c + ax * 0.13;
        add(m, Piece::cylinder(head, ax, 0.032, 0.025, 14), SAFETY);
        let ring: Vec<Vec3> = (0..=12).map(|k| {
            let a = k as f32 / 12.0 * std::f32::consts::TAU;
            head + ax * 0.03 + (Vec3::Y * a.cos() - Vec3::Y * 1.0 + n * a.sin()) * 0.022
        }).collect();
        add(m, sweep(&ring, 0.003, 4), SAFETY);
        let top = head + ax * 0.03 - Vec3::Y * 0.2;
        add(m, sweep(&[head + ax * 0.03 - Vec3::Y * 0.044, head + ax * 0.05 - Vec3::Y * 0.12, top], 0.0025, 4), SAFETY);
        flag(m, top, n, 0.44);
    };
    for s in [1.0f32, -1.0] {
        let mz = Vec3::new(1.0, 1.0, s);
        for k in 0..2 {
            let (_, lk, _) = lock_pts(k);
            let ax = Vec3::X * if k == 0 { -1.0 } else { 1.0 };
            pin(m, lk * mz, ax, Vec3::Z * s);
        }
        // kołnierz na tłoczysku siłownika drzwi: dwie połówki z bolcami, linka i flaga
        let (ca, hd) = ndoor_act_pts(s);
        let dir = (hd - ca).normalize();
        let c = ca.lerp(hd, 0.66);
        add(m, Piece::cylinder(c, dir, 0.032, 0.1, 14), SAFETY);
        for t in [-0.035f32, 0.035] {
            let q = c + dir * t;
            let side = dir.cross(Vec3::Y).normalize() * s;
            add(m, Piece::cylinder(q + side * 0.034, side, 0.008, 0.03, 8), SAFETY);
        }
        let top = c - Vec3::Y * 0.12;
        add(m, sweep(&[c - Vec3::Y * 0.03, c - Vec3::Y * 0.08 + dir * 0.02, top], 0.0025, 4), SAFETY);
        flag(m, top, Vec3::Z * s, 0.36);
    }
    let (_, lk, _) = nlock_pts();
    pin(m, lk, Vec3::Z, Vec3::Z);
}

/// Drzwi wnęk i ciemne wnęki pod nimi.
// Wiązka, przewody sztywne i skrzynki przy krawędzi wnęki.
fn bay_lines(g: &mut G, xs: &[f32], surface: impl Fn(f32, f32) -> Vec3, n: u32) {
    for (j, mat) in [PIPE, STEEL, CABLE].into_iter().enumerate() {
        let path: Vec<_> = xs.iter().map(|&x| surface(x, j as f32 - 1.0)).collect();
        g.pipe(&path, if j == 2 { 0.017 } else { 0.012 }, mat, n);
    }
    for (i, &x) in xs.iter().enumerate().skip(1).step_by(2) {
        let q = surface(x, 0.0);
        if i == 3 {
            g.cube(q, Vec3::new(0.085, 0.053, 0.104), DARK, n);
            g.cube(q - Vec3::Y * 0.055, Vec3::new(0.074, 0.007, 0.092), STEEL, n);
        } else {
            g.cube(q, Vec3::new(0.012, 0.022, 0.078), GREY, n);
        }
    }
}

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
        g.add(&mk(0.0).flipped(), PRIMER, n); // wewnętrzne poszycie w podkładzie
        let pt = |x: f32, a: f32, out: f32| fair_pt(x, a, out) * Vec3::new(1.0, 1.0, side);
        // konstrukcja od środka: rama na obwodzie, żebra poprzeczne co ok. 0,75 m, podłużnica, uszczelka
        let ain: Vec<f32> = (0..=14).map(|k| a0 + 0.02 + k as f32 / 14.0 * (BAY_A1 - a0 - 0.04)).collect();
        let xin: Vec<f32> = (0..=12).map(|k| BAY_X.0 + 0.04 + k as f32 / 12.0 * (BAY_X.1 - BAY_X.0 - 0.08)).collect();
        let mut frame: Vec<Vec3> = xin.iter().map(|&x| pt(x, ain[0], -0.025)).collect();
        frame.extend(ain.iter().map(|&a| pt(*xin.last().unwrap(), a, -0.025)));
        frame.extend(xin.iter().rev().map(|&x| pt(x, *ain.last().unwrap(), -0.025)));
        frame.extend(ain.iter().rev().map(|&a| pt(xin[0], a, -0.025)));
        g.pipe(&frame, 0.024, PRIMER, n);
        let mut seal = frame.clone();
        for q in seal.iter_mut() {
            *q = *q + (*q - Vec3::new(q.x, fair_sec(q.x).0, 0.0)).normalize_or_zero() * 0.02;
        }
        g.pipe(&seal, 0.008, RUBBER, n);
        for k in 1..6 {
            let x = BAY_X.0 + k as f32 / 6.0 * (BAY_X.1 - BAY_X.0);
            let rib: Vec<Vec3> = ain.iter().map(|&a| pt(x, a, -0.03)).collect();
            g.pipe(&rib, 0.016, PRIMER, n);
        }
        let am = (a0 + BAY_A1) / 2.0;
        let lon: Vec<Vec3> = xin.iter().map(|&x| pt(x, am, -0.032)).collect();
        g.pipe(&lon, 0.014, PRIMER, n);
        // zawiasy: okucia na drzwiach i na belce kilowej, sworznie wzdłuż osi zawiasu
        for x in [BAY_X.0 + 0.35, MX, BAY_X.1 - 0.35] {
            let hp = fair_pt(x, a0, 0.008) * Vec3::new(1.0, 1.0, side);
            g.cube(pt(x, a0 + 0.035, -0.04), Vec3::new(0.035, 0.035, 0.03), FITTING, n);
            g.pin(hp, Vec3::X, 0.018, 0.12, STEEL, n);
            g.cube(hp + Vec3::new(0.0, 0.07, -side * 0.03), Vec3::new(0.03, 0.06, 0.025), FITTING, node::STATIC);
        }
        // zamek drzwi: rolka na wolnej krawędzi i hak w konstrukcji owiewki
        let rl = pt(MX, BAY_A1 - 0.05, -0.05);
        g.cube(rl, Vec3::new(0.05, 0.03, 0.03), FITTING, n);
        g.pin(rl + Vec3::Y * 0.03, Vec3::X, 0.025, 0.06, STEEL, n);
        let hk = pt(MX, BAY_A1 - 0.05, -0.16);
        g.cube(hk, Vec3::new(0.07, 0.06, 0.05), GREY, node::STATIC);
        g.cube(hk + Vec3::new(0.0, -0.06, 0.0), Vec3::new(0.02, 0.03, 0.04), DARK, node::STATIC);
        // siłownik drzwi: dźwignia na drzwiach, cylinder zawieszony na belce kilowej, tłoczysko
        let (ca, lug) = main_door_act_pts(side);
        let i = if side > 0.0 { 0 } else { 1 };
        g.rod(pt(BAY_X.1 - 0.45, a0 + 0.02, -0.03), lug, 0.025, FITTING, n);
        g.cube(lug, Vec3::splat(0.03), FITTING, n);
        let dir = (lug - ca).normalize();
        g.rod(ca, ca + dir * 0.42, 0.04, DARK, node::MAIN_DOOR_ACT[i][0]);
        g.pin(ca, Vec3::X, 0.04, 0.1, STEEL, node::MAIN_DOOR_ACT[i][0]);
        g.cube(ca + Vec3::Y * 0.07, Vec3::new(0.06, 0.05, 0.05), GREY, node::STATIC);
        g.rod(lug - dir * 0.45, lug, 0.018, CHROME, node::MAIN_DOOR_ACT[i][1]);
        g.pin(lug, Vec3::X, 0.024, 0.07, STEEL, node::MAIN_DOOR_ACT[i][1]);
        g.hose(&[ca + Vec3::new(0.08, 0.05, 0.0), ca + Vec3::new(0.25, 0.2, 0.0), ca + Vec3::new(0.5, 0.3, 0.0)], 0.01, HOSE, node::STATIC);
        // szczelina dookoła drzwi – zamknięte drzwi widać na spodzie owiewki
        let e = |x: f32, a: f32| fair_pt(x, a, 0.01) * Vec3::new(1.0, 1.0, side);
        let mut rim: Vec<Vec3> = xs.iter().map(|&x| e(x, a0)).collect();
        rim.extend(as_.iter().map(|&a| e(BAY_X.1, a)));
        rim.extend(xs.iter().rev().map(|&x| e(x, BAY_A1)));
        rim.extend(as_.iter().rev().map(|&a| e(BAY_X.0, a)));
        g.pipe(&rim, 0.012, SEAM, n);
        for t in [0.12, 0.42] {
            bay_lines(g, &xs, |x, j| pt(x, a0 + t * (BAY_A1 - a0) + j * 0.012, 0.038), node::BAY);
        }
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
            g.add(&mk(0.0).flipped(), PRIMER, open[k]); // wewnętrzne poszycie w podkładzie
            // usztywnienia od środka: dwie podłużnice, poprzeczki przy krawędziach i uszczelka na obwodzie
            for t in [0.3f32, 0.72] {
                let st: Vec<Vec3> = xs.iter().map(|&x| fus_bottom(x, side * NB.3 * t, -0.02)).collect();
                g.pipe(&st, 0.012, PRIMER, open[k]);
            }
            for x in [xa + 0.05, xb - 0.05, (xa + xb) / 2.0] {
                let cr: Vec<Vec3> = zs.iter().map(|&z| fus_bottom(x, z, -0.02)).collect();
                g.pipe(&cr, 0.012, PRIMER, open[k]);
            }
            let ei = |x: f32, z: f32| fus_bottom(x, z, -0.004);
            let mut seal: Vec<Vec3> = xs.iter().map(|&x| ei(x, zs[0])).collect();
            seal.extend(zs.iter().map(|&z| ei(xb - 0.01, z)));
            seal.extend(xs.iter().rev().map(|&x| ei(x, zs[5])));
            seal.extend(zs.iter().rev().map(|&z| ei(xa + 0.01, z)));
            g.pipe(&seal, 0.007, RUBBER, open[k]);
            let e = |x: f32, z: f32| fus_bottom(x, z, 0.01);
            let mut rim: Vec<Vec3> = xs.iter().map(|&x| e(x, zs[0])).collect();
            rim.extend(zs.iter().map(|&z| e(xb, z)));
            rim.extend(xs.iter().rev().map(|&x| e(x, zs[5])));
            rim.extend(zs.iter().rev().map(|&z| e(xa, z)));
            g.pipe(&rim, 0.01, SEAM, open[k]);
            let patch = mk(0.003);
            bay_lines(g, &xs, |x, j| fus_bottom(x, side * (0.41 + 0.05 * j), 0.036), dark);
            g.add(&patch, BAY, dark);
            g.add(&patch.flipped(), BAY, dark);
        }
    }
    // drzwi wnęki przedniej od środka: zawiasy (po trzy na skrzydło, okucia na drzwiach i w konstrukcji),
    // płyta ochronna i ogranicznik na przednich, ogranicznik i okucie drążka na tylnych; siłowniki przednich
    for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
        for (xa, xb, n) in [(NB.0, NB.1, node::NOSE_DOOR[k]), (NB.1, NB.2, node::NOSE_DOOR[2 + k])] {
            let (h0, d) = nose_hinge(xa, xb);
            let d = d * Vec3::new(1.0, 1.0, s);
            for t in [0.12f32, 0.5, 0.88] {
                let x = xa + t * (xb - xa);
                let q = fus_bottom(x, s * (NB.3 - 0.05), 0.008);
                g.cube(q + Vec3::Y * 0.05, Vec3::new(0.025, 0.05, 0.04), FITTING, n);
                let hp = fus_bottom(x, s * NB.3, 0.006) + Vec3::Y * 0.03;
                g.pin(hp, d, 0.014, 0.09, STEEL, n);
                g.cube(fus_bottom(x, s * (NB.3 + 0.05), 0.0) + Vec3::Y * 0.07, Vec3::new(0.022, 0.05, 0.035), FITTING, node::STATIC);
            }
            let _ = h0;
        }
        let pl = fus_bottom((NB.0 + NB.1) / 2.0 + 0.15, s * 0.3, 0.008) + Vec3::Y * 0.008;
        g.cube(pl, Vec3::new(0.45, 0.006, 0.045), FITTING, node::NOSE_DOOR[k]); // płyta ochronna
        g.cube(fus_bottom(NB.1 - 0.04, s * 0.2, 0.008) + Vec3::Y * 0.03, Vec3::new(0.015, 0.03, 0.02), FITTING, node::NOSE_DOOR[k]); // ogranicznik
        g.cube(fus_bottom(NB.1 + 0.04, s * 0.3, 0.008) + Vec3::Y * 0.03, Vec3::new(0.015, 0.03, 0.02), FITTING, node::NOSE_DOOR[2 + k]); // ogranicznik między drzwiami
        let rf = fus_bottom(NB.1 + 0.55 * (NB.2 - NB.1), s * 0.38, 0.008);
        g.cube(rf + Vec3::Y * 0.05, Vec3::new(0.03, 0.05, 0.02), FITTING, node::NOSE_DOOR[2 + k]); // okucie drążka
        // siłownik: dźwignia na drzwiach przy przednim zawiasie, cylinder w konstrukcji, tłoczysko
        let (ca, hd) = ndoor_act_pts(s);
        let p0 = fus_bottom(NB.0 + 0.1, s * NB.3, 0.006);
        g.rod(p0, hd, 0.02, FITTING, node::NOSE_DOOR[k]);
        let dir = (hd - ca).normalize();
        g.rod(ca, ca + dir * 0.24, 0.032, DARK, node::N_DOOR_ACT[k][0]);
        g.pin(ca, Vec3::X, 0.035, 0.08, STEEL, node::N_DOOR_ACT[k][0]);
        g.cube(ca + Vec3::Y * 0.06, Vec3::new(0.04, 0.04, 0.04), GREY, node::STATIC);
        g.rod(hd - dir * 0.27, hd, 0.014, CHROME, node::N_DOOR_ACT[k][1]);
        g.pin(hd, Vec3::X, 0.022, 0.06, STEEL, node::N_DOOR_ACT[k][1]);
    }
    ground_locks(g.m);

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
    /// Postój: założone bolce i kołnierze zabezpieczające z flagami.
    pub pins: bool,
}

/// Dwa ramiona przegubu złożonego (zastrzał): końce a0, b0 przechodzą w a, b, kolano k0 zostaje po tej samej
/// stronie linii końców (w płaszczyźnie prostopadłej do osi `ax`: 0 – x, 2 – z). Macierze ramion: od a i do b.
fn fold2(a0: Vec3, k0: Vec3, b0: Vec3, a: Vec3, b: Vec3, ax: usize) -> (Mat4, Mat4) {
    let axv = if ax == 0 { Vec3::X } else { Vec3::Z };
    let flat = |v: Vec3| v - axv * v.dot(axv);
    let side = |a: Vec3, b: Vec3, c: Vec3| flat(b - a).cross(flat(c - a)).dot(axv);
    let s0 = side(a0, b0, k0) > 0.0;
    let mut k = knee(a, b, flat(k0 - a0).length(), flat(b0 - k0).length(), ax, |c1, _| (side(a, b, c1) > 0.0) == s0);
    k[ax] = k0[ax] + ((a - a0)[ax] + (b - b0)[ax]) / 2.0;
    (rigid(a0, k0, a, k), rigid(k0, b0, k, b))
}

pub fn pose(out: &mut [Mat4], p: &GearPose) {
    let r = p.up;
    // chowanie: drzwi otwierają się (0–0,12), goleń obraca się (0,15–0,85), drzwi się zamykają (0,88–1)
    let sw = smooth(0.0, 1.0, (r - 0.15) / 0.7);
    let (door, aft) = doors(r);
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
    let rp = Vec3::new(MX + AXLE, WY, MZ);
    let rear_m = |a: f32| bogie * Mat4::from_translation(rp) * Mat4::from_rotation_y(a) * Mat4::from_translation(-rp);
    // nożyce (w układzie goleni)
    let (tu, tk0, tp0) = torque_pts();
    let tp = tp0 + Vec3::Y * s_main;
    let tk = knee(tu, tp, tu.distance(tk0), tk0.distance(tp0), 2, |a, b| a.x < b.x);
    let t_up = leg * rigid(tu, tk0, tu, tk);
    let t_lo = leg * rigid(tk0, tp0, tk, tp);
    // zastrzały boczne: punkt na goleni obraca się z nią, kolano składa się do środka; zastrzały blokujące
    // między uchem na goleni a dolnym ramieniem zastrzału
    let mut stay_m = [[Mat4::IDENTITY; 2]; 2];
    let mut lock_m = [[Mat4::IDENTITY; 2]; 2];
    for (k, (sa, sk0, sb0)) in stays().into_iter().enumerate() {
        let (u, l) = fold2(sa, sk0, sb0, sa, leg.transform_point3(sb0), 0);
        let (g0, lk0, e0) = lock_pts(k);
        let (lu, ll) = fold2(g0, lk0, e0, leg.transform_point3(g0), l.transform_point3(e0), 0);
        stay_m[k] = [u, l];
        lock_m[k] = [lu, ll];
    }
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
        out[node::STAY_UP[i] as usize] = m(stay_m[0][0]);
        out[node::STAY_LO[i] as usize] = m(stay_m[0][1]);
        out[node::STAY2_UP[i] as usize] = m(stay_m[1][0]);
        out[node::STAY2_LO[i] as usize] = m(stay_m[1][1]);
        for k in 0..2 {
            out[node::LOCK[i][2 * k] as usize] = m(lock_m[k][0]);
            out[node::LOCK[i][2 * k + 1] as usize] = m(lock_m[k][1]);
        }
        out[node::RET_BODY[i] as usize] = m(r_body);
        out[node::RET_ROD[i] as usize] = m(r_rod);
        out[node::MAIN_DOOR[i] as usize] = m(d_main);
        // siłownik drzwi: cylinder obraca się wokół zawieszenia, tłoczysko trzyma się ucha na dźwigni drzwi
        let (ca, lug0) = main_door_act_pts(if i == 0 { 1.0 } else { -1.0 });
        let lug = out[node::MAIN_DOOR[i] as usize].transform_point3(lug0);
        let q = Quat::from_rotation_arc((lug0 - ca).normalize(), (lug - ca).normalize());
        out[node::MAIN_DOOR_ACT[i][0] as usize] = Mat4::from_translation(ca) * Mat4::from_quat(q) * Mat4::from_translation(-ca);
        out[node::MAIN_DOOR_ACT[i][1] as usize] = Mat4::from_translation(lug) * Mat4::from_quat(q) * Mat4::from_translation(-lug0);
        // koła toczą się wokół swoich osi (odbicie z nie zmienia obrotu wokół osi z)
        for (j, dx) in [-AXLE, 0.0, AXLE].into_iter().enumerate() {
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
    // zastrzał przedni i zastrzał blokujący składają się w płaszczyźnie symetrii; siłownik chowania obraca się
    // wokół zawieszenia, a tłoczysko trzyma się dźwigni nad osią obrotu
    let (da, dk0, db0) = ndrag_pts();
    let (du, dl) = fold2(da, dk0, db0, da, nleg.transform_point3(db0), 2);
    out[node::N_DRAG[0] as usize] = du;
    out[node::N_DRAG[1] as usize] = dl;
    let (g0, lk0, e0) = nlock_pts();
    let (lu, ll) = fold2(g0, lk0, e0, nleg.transform_point3(g0), dl.transform_point3(e0), 2);
    out[node::N_LOCK[0] as usize] = lu;
    out[node::N_LOCK[1] as usize] = ll;
    let (na, nb0, _) = nret_pts();
    let nb = nleg.transform_point3(nb0);
    let q = Quat::from_rotation_arc((nb0 - na).normalize(), (nb - na).normalize());
    out[node::N_RET[0] as usize] = Mat4::from_translation(na) * Mat4::from_quat(q) * Mat4::from_translation(-na);
    out[node::N_RET[1] as usize] = Mat4::from_translation(nb) * Mat4::from_quat(q) * Mat4::from_translation(-nb0);
    out[node::GEAR_PINS as usize] = if p.pins && r <= 0.001 { Mat4::IDENTITY } else { hide };
    // szybki reflektorów na goleni przedniej jadą z nią (gaszenie – model/a350.rs)
    for n in [node::TAXI, node::TAKEOFF, node::TURNOFF] {
        out[n as usize] = nleg;
    }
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
    // siłowniki przednich drzwi: cylinder obraca się wokół zawieszenia, tłoczysko trzyma się dźwigni drzwi
    for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
        let (ca, hd0) = ndoor_act_pts(s);
        let hd = out[node::NOSE_DOOR[k] as usize].transform_point3(hd0);
        let q = Quat::from_rotation_arc((hd0 - ca).normalize(), (hd - ca).normalize());
        out[node::N_DOOR_ACT[k][0] as usize] = Mat4::from_translation(ca) * Mat4::from_quat(q) * Mat4::from_translation(-ca);
        out[node::N_DOOR_ACT[k][1] as usize] = Mat4::from_translation(hd) * Mat4::from_quat(q) * Mat4::from_translation(-hd0);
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
                pose(&mut out, &GearPose { up, stroke, stroke_nose: 0.0, air: 0.0, steer: 0.0, wheel: [0.0; 3], pins: false });
                // nożyce: końce ramion na cylindrze i na tłoczysku, wspólne kolano
                let (tu, tk, tp) = torque_pts();
                let leg = out[node::MAIN_GEAR[0] as usize];
                let low = out[node::MAIN_LOW[0] as usize];
                assert!(out[node::TORQUE_UP[0] as usize].transform_point3(tu).distance(leg.transform_point3(tu)) < 1e-3);
                assert!(out[node::TORQUE_LO[0] as usize].transform_point3(tp).distance(low.transform_point3(tp)) < 1e-3, "{up} {stroke}");
                let k1 = out[node::TORQUE_UP[0] as usize].transform_point3(tk);
                let k2 = out[node::TORQUE_LO[0] as usize].transform_point3(tk);
                assert!(k1.distance(k2) < 1e-3, "{up} {stroke}: {k1:?} {k2:?}");
                // zastrzały boczne i blokujące: kolana wspólne, końce na goleni i na zastrzale
                let ss = stays();
                for (k, (up_n, lo_n)) in [(node::STAY_UP, node::STAY_LO), (node::STAY2_UP, node::STAY2_LO)].into_iter().enumerate() {
                    let (_, sk, sb) = ss[k];
                    let a = out[up_n[0] as usize].transform_point3(sk);
                    let b = out[lo_n[0] as usize].transform_point3(sk);
                    assert!(a.distance(b) < 2e-3, "{up} {k}: {a:?} {b:?}");
                    assert!(out[lo_n[0] as usize].transform_point3(sb).distance(leg.transform_point3(sb)) < 2e-3);
                    // prawa strona lustrzanie
                    let r = out[lo_n[1] as usize].transform_point3(sb * Vec3::new(1.0, 1.0, -1.0));
                    assert!((r * Vec3::new(1.0, 1.0, -1.0)).distance(leg.transform_point3(sb)) < 2e-3);
                    let (lg, lk, le) = lock_pts(k);
                    let (lu, ll) = (out[node::LOCK[0][2 * k] as usize], out[node::LOCK[0][2 * k + 1] as usize]);
                    assert!(lu.transform_point3(lg).distance(leg.transform_point3(lg)) < 2e-3);
                    assert!(lu.transform_point3(lk).distance(ll.transform_point3(lk)) < 2e-3, "{up} {k} zamek");
                    assert!(ll.transform_point3(le).distance(out[lo_n[0] as usize].transform_point3(le)) < 0.03, "{up} {k} zamek–zastrzał");
                }
            }
        }
    }

    #[test]
    fn wheels_spin_about_axles() {
        let mut out = vec![Mat4::IDENTITY; node::COUNT];
        pose(&mut out, &GearPose { up: 0.0, stroke: 0.05, stroke_nose: 0.0, air: 0.0, steer: 0.5, wheel: [1.0, 2.0, 0.7], pins: false });
        for i in 0..2 {
            let side = if i == 0 { 1.0 } else { -1.0 };
            for (j, dx) in [-AXLE, 0.0, AXLE].into_iter().enumerate() {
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
        pose(&mut out, &GearPose { up: 0.0, stroke: 0.0, stroke_nose: 0.0, air: 0.0, steer: 0.0, wheel: [0.1, 0.1, 0.1], pins: false });
        let top = Vec3::new(MX, WY + R_MAIN, MZ);
        assert!(out[node::WHEEL[1] as usize].transform_point3(top).x < out[node::BOGIE[0] as usize].transform_point3(top).x);
    }

    /// Zastrzały przedniej goleni: kolana wspólne, końce na swoich miejscach, kolano zastrzału zostaje we wnęce
    /// (między spodem kadłuba a podłogą kokpitu) w całym chowaniu.
    #[test]
    fn nose_braces_fold_inside() {
        let mut out = vec![Mat4::IDENTITY; node::COUNT];
        for k in 0..=20 {
            let up = k as f32 / 20.0;
            pose(&mut out, &GearPose { up, stroke: 0.0, stroke_nose: 0.0, air: 1.0, steer: 0.0, wheel: [0.0; 3], pins: false });
            let leg = out[node::NOSE_GEAR as usize];
            let (da, dk, db) = ndrag_pts();
            let (du, dl) = (out[node::N_DRAG[0] as usize], out[node::N_DRAG[1] as usize]);
            assert!(du.transform_point3(da).distance(da) < 1e-3);
            let kk = du.transform_point3(dk);
            assert!(kk.distance(dl.transform_point3(dk)) < 2e-3, "{up}: {kk:?} {:?} b {:?} a {da:?}", dl.transform_point3(dk), leg.transform_point3(db));
            assert!(dl.transform_point3(db).distance(leg.transform_point3(db)) < 2e-3, "{up}");
            let (yc, h, _) = fus_sec(kk.x);
            assert!(kk.y > yc - h + 0.05 && kk.y < -1.2, "{up}: kolano {kk:?}");
            let (lg, lk, le) = nlock_pts();
            let (lu, ll) = (out[node::N_LOCK[0] as usize], out[node::N_LOCK[1] as usize]);
            assert!(lu.transform_point3(lg).distance(leg.transform_point3(lg)) < 2e-3);
            assert!(lu.transform_point3(lk).distance(ll.transform_point3(lk)) < 2e-3, "{up}");
            assert!(ll.transform_point3(le).distance(dl.transform_point3(le)) < 0.03, "{up}");
        }
    }

    #[test]
    fn stowed_gear_fits_inside() {
        let mut out = vec![Mat4::IDENTITY; node::COUNT];
        pose(&mut out, &GearPose { up: 1.0, stroke: 0.0, stroke_nose: 0.0, air: 1.0, steer: 0.0, wheel: [0.0; 3], pins: false });
        // koła główne nad spodem owiewki, przednie nad spodem kadłuba
        for dx in [-AXLE, 0.0, AXLE] {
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
