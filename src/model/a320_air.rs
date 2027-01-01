//! Powietrze w kabinie A320: upust z silników (porty w sprężarce wysokiego ciśnienia, chłodnica w pylonie,
//! przewód wzdłuż krawędzi natarcia), dwa pakiety klimatyzacji w owiewce pod centropłatem (zawór przepływu,
//! wlot i wylot powietrza chłodzącego w spodzie owiewki, wymiennik ciepła, maszyna chłodząca – sprężarka,
//! turbina i wentylator na jednym wale, skraplacz i oddzielacz wody), mieszalnik przed centropłatem, filtry
//! HEPA i wentylatory recyrkulacji, zawory gorącego powietrza (trim) trzech stref, piony w ścianach, kanały
//! nad sufitem, kratki wywiewne przy podłodze, zawór wylotowy na prawej burcie za tylnymi drzwiami ładowni
//! (dwie klapy na wspólnym cięgnie) i dwa zawory bezpieczeństwa w tylnej grodzi. Do tego maski tlenowe nad
//! fotelami (klapka panelu, maski na przewodach) do zakładki o dekompresji.
//!
//! Położenia: układ instalacji z ogólnodostępnych opisów Airbusa (pakiety pod centropłatem, mieszalnik pod
//! podłogą przed nim, zawór wylotowy z prawej za drzwiami tylnej ładowni, zawory bezpieczeństwa w grodzi);
//! wymiary części przybliżone. Układ pomiarów jak w `a320.rs` (z > 0 – lewa burta).

use std::f32::consts::PI;

use glam::{Mat4, Vec3};

use super::a320::{engine_inlet, fus_point, fus_row, fus_shell, node, pt, wing_chord, Part, PlaneState};
use super::a320_cabin::{inner, FLOOR, ROWS, X0};
use crate::geom::{Mat, MeshBuilder, Piece};

/// Węzły: klapy zaworu wylotowego (przednia, tylna), maski, przewody masek, klapki paneli (lewe, prawe).
pub const N_OFV: u32 = 162;
pub const N_MASKS: u32 = 164;
pub const N_HOSE: u32 = 165;
pub const N_LID: u32 = 166;

/// Pakiet (lewy; prawy – odbicie): środek w poprzek, zawór przepływu, maszyna chłodząca, oddzielacz wody.
pub const PACK_Z: f32 = 0.85;
const FCV: [f32; 3] = [13.05, 2.30, 1.30];
const HX: [f32; 3] = [13.55, 2.10, PACK_Z];
const ACM: [f32; 3] = [14.25, 2.08, PACK_Z];
const WSEP: [f32; 3] = [15.25, 2.10, 0.45];
/// Mieszalnik (pionowy walec na osi), wentylatory recyrkulacji i filtry HEPA (lewe; prawe – odbicie).
const MIXER: [f32; 3] = [12.45, 3.0, 0.0];
const MIXER_R: f32 = 0.22;
const FAN: [f32; 3] = [12.05, 3.12, 0.72];
const HEPA: [f32; 3] = [12.0, 3.16, 1.12];
/// Zawory trim (kokpit, przód kabiny, tył kabiny) – na kanałach za mieszalnikiem.
const TRIM: [[f32; 3]; 3] = [[12.9, 3.30, 0.0], [12.9, 3.30, 0.36], [12.9, 3.30, -0.36]];
/// Kanały nad sufitem: wysokość i odsunięcie od osi; pion w ścianie (x).
const DUCT_Y: f32 = 5.88;
const DUCT_Z: f32 = 0.42;
const RISER_X: f32 = 12.275;
/// Granica stref kabiny (przód / tył) – mniej więcej nad centropłatem.
pub const ZONE_X: f32 = 16.0;
/// Zawór wylotowy (prawa burta, x, wysokość) i jego wymiary (długość, szerokość).
const OFV_X: f32 = 28.55;
const OFV_Y: f32 = 2.95;
const OFV_L: f32 = 0.36;
const OFV_W: f32 = 0.26;

const STEEL: Mat = Mat::metal(0xa4adb7, 0.6);
const HXM: Mat = Mat::metal(0xc9a46a, 0.45);
const FIN: Mat = Mat::new(0x6b5a3e, 0.3);
const DARK: Mat = Mat::new(0x3b4048, 0.35);
const DUCT: Mat = Mat::new(0x8b96a3, 0.4);
const INSUL: Mat = Mat::new(0xd9c9a3, 0.3);
const VALVE: Mat = Mat::metal(0x7dd3fc, 0.5);
const WHITE: Mat = Mat::new(0xd4d9de, 0.45);
const FILTER: Mat = Mat::new(0xf1f5f9, 0.3);
const TRIMM: Mat = Mat::new(0xf97316, 0.4);
const GRILLE: Mat = Mat::new(0x2a3038, 0.3);
const SAFETY: Mat = Mat::metal(0x94a3b8, 0.6);
const MASK: Mat = Mat::new(0xf2c94c, 0.35);
const HOSE: Mat = Mat::new(0xe8e4d8, 0.3);

fn v(a: [f32; 3]) -> Vec3 {
    pt(a[0], a[1], a[2])
}
fn q(x: f32, y: f32, z: f32) -> Vec3 {
    pt(x, y, z)
}
fn bx(m: &mut MeshBuilder, c: Vec3, h: Vec3, mat: Mat, p: u32, sym: bool) {
    for pc in Piece::cuboid(c, h) {
        if sym {
            m.add_sym(&pc, mat, p);
        } else {
            m.add(&pc, mat, p);
        }
    }
}
/// Rura po łamanej (z kulkami w kolanach), obie burty albo jedna. Długie odcinki są dzielone co ok. 0,5 m –
/// warianty kadłuba przesuwają każdy trójkąt według jego środka, więc jeden długi walec nie skróciłby się z kadłubem.
fn pipe(m: &mut MeshBuilder, pts: &[Vec3], r: f32, mat: Mat, p: u32, sym: bool) {
    for w in pts.windows(2) {
        let n = ((w[1] - w[0]).length() / 0.5).ceil().max(1.0) as usize;
        for k in 0..n {
            let a = w[0].lerp(w[1], k as f32 / n as f32);
            let b = w[0].lerp(w[1], (k + 1) as f32 / n as f32);
            let pc = Piece::tube(a, b, r, 14);
            if sym {
                m.add_sym(&pc, mat, p);
            } else {
                m.add(&pc, mat, p);
            }
        }
    }
    for c in &pts[1..pts.len() - 1] {
        let pc = Piece::sphere(*c, r, 6);
        if sym {
            m.add_sym(&pc, mat, p);
        } else {
            m.add(&pc, mat, p);
        }
    }
}

/* ------------------------------------------------------------------ przebiegi powietrza (lewa burta) */

/// Upust: z portu sprężarki, przez chłodnicę w pylonie, wzdłuż krawędzi natarcia do zaworu pakietu.
pub fn bleed_path() -> Vec<Vec3> {
    let e = engine_inlet();
    let mut v = vec![e + Vec3::new(2.40, 0.33, 0.0), e + Vec3::new(2.45, 0.98, 0.0), precooler(), precooler() + Vec3::new(0.25, 0.12, 0.0)];
    for z in [4.6f32, 3.4, 2.3] {
        v.push(wing_chord(z, 0.10) + Vec3::new(0.0, 0.02, 0.0));
    }
    v.extend([q(13.95, 2.88, 1.6), q(13.35, 2.45, 1.38), v_(FCV)]);
    v
}
fn v_(a: [f32; 3]) -> Vec3 {
    v(a)
}
/// Chłodnica upustu na grzbiecie pylonu (lewy silnik).
pub fn precooler() -> Vec3 {
    let e = engine_inlet();
    Vec3::new(e.x + 2.85, pt(0.0, 3.12, 0.0).y, e.z)
}
/// Powietrze chłodzące: wlot w spodzie owiewki – wymiennik – wentylator maszyny – wylot.
pub fn ram_path() -> Vec<Vec3> {
    vec![belly(12.85, PACK_Z) - Vec3::Y * 0.05, q(12.95, 1.95, PACK_Z), q(13.55, 1.95, PACK_Z), q(14.05, 1.9, 1.15), q(15.0, 1.9, 1.2), q(15.55, 1.92, 1.2), belly(15.75, 1.2) - Vec3::Y * 0.05]
}
/// Powietrze pakietu: zawór – wymiennik – maszyna chłodząca – oddzielacz wody.
pub fn pack_path() -> Vec<Vec3> {
    vec![v(FCV), q(13.3, 2.28, 1.1), q(13.55, 2.22, PACK_Z), v(HX), q(13.9, 2.08, PACK_Z), v(ACM), q(14.9, 2.08, PACK_Z), q(15.25, 2.10, 0.7), v(WSEP)]
}
/// Z pakietu do mieszalnika.
pub fn to_mixer() -> Vec<Vec3> {
    vec![v(WSEP) + Vec3::Y * 0.2, q(15.0, 2.34, 0.35), q(13.4, 2.34, 0.3), q(12.75, 2.55, 0.12), v(MIXER) - Vec3::Y * 0.28]
}
/// Recyrkulacja: z kratek przy podłodze, przez filtr HEPA i wentylator, do mieszalnika.
pub fn recirc_path() -> Vec<Vec3> {
    let w = inner(12.2, FLOOR + 0.1) - 0.05;
    vec![q(12.2, FLOOR + 0.1, w), q(12.1, 3.36, w - 0.2), v(HEPA), v(FAN), q(12.3, 3.05, 0.25), v(MIXER) + Vec3::new(0.0, 0.05, 0.0)]
}
/// Pion z mieszalnika w ścianie (lewej) do kanału nad sufitem.
pub fn riser_path() -> Vec<Vec3> {
    // odsunięty prostopadle do ściany, która u góry się pochyla
    let w = |y: f32| inner(RISER_X, y) + 0.057 * (inner(RISER_X, y + 0.05) - inner(RISER_X, y - 0.05)).hypot(0.1) / 0.1;
    let mut out = vec![v(MIXER) + Vec3::Y * 0.2, q(RISER_X, 3.34, 1.0), q(RISER_X, 3.4, w(3.4))];
    for y in [3.7f32, 4.0, 4.4, 4.8, 5.1, 5.4, 5.6, 5.76] {
        out.push(q(RISER_X, y, w(y)));
    }
    let end = duct_path(RISER_X, RISER_X + 0.1)[0];
    out.push(end + Vec3::Z * 0.12);
    out.push(end);
    out
}
/// Kanał nad sufitem (lewy) od – do; w zwężającym się przodzie i tyle kadłuba schodzi razem z jego grzbietem.
pub fn duct_path(x0: f32, x1: f32) -> Vec<Vec3> {
    let at = |x: f32| {
        // 16 cm od osi kanału do poszycia: promień kanału z izolacją i wręga
        let (mut y, r) = (DUCT_Y, 0.16);
        let [top, _, hw, yw, nu, _] = fus_row(x);
        let roof = yw + (top - r - yw) * (1.0 - (DUCT_Z / (hw - r)).powf(nu)).max(0.0).powf(1.0 / nu);
        y = y.min(roof);
        q(x, y, DUCT_Z)
    };
    let n = ((x1 - x0).abs() / 0.6).ceil().max(1.0) as usize;
    (0..=n).map(|k| at(x0 + (x1 - x0) * k as f32 / n as f32)).collect()
}
/// Gorące powietrze trim: od zaworu regulacyjnego przy pakiecie do zaworów trim za mieszalnikiem.
pub fn trim_path() -> Vec<Vec3> {
    vec![q(13.35, 2.45, 1.38), q(13.25, 2.62, 0.7), q(13.1, 3.22, 0.5), v(TRIM[1])]
}
/// Zawory trim (kokpit, przód, tył) i miejsca stref (do podpisów).
pub fn trim_valves() -> [Vec3; 3] {
    TRIM.map(v)
}
pub fn zone_centers() -> [Vec3; 3] {
    [q(2.2, 4.9, 0.0), q(9.5, 5.2, 0.0), q(23.0, 5.2, 0.0)]
}
/// Nawiew w kabinie (lewa burta, w miejscu `x`): z kanału przez nawiew przy suficie, w dół przy oknach,
/// do kratki przy podłodze.
pub fn cabin_path(x: f32) -> Vec<Vec3> {
    let w = |y: f32| inner(x, y) - 0.12;
    vec![q(x, DUCT_Y, DUCT_Z + 0.1), q(x, 5.63, 0.84), q(x, 5.36, 0.80), q(x, 4.98, 0.98), q(x, 4.7, w(4.7) - 0.1), q(x, 4.2, w(4.2)), q(x, 3.75, w(3.75)), q(x, FLOOR + 0.12, inner(x, FLOOR + 0.12) - 0.02)]
}
/// Spod kabiny do zaworu wylotowego (prawa burta).
pub fn outflow_path() -> Vec<Vec3> {
    let (o, n) = outflow();
    vec![q(20.0, 3.36, -1.2), q(26.4, 3.36, -1.4), q(27.9, 3.1, -1.5), o - n * 0.35, o + n * 0.45]
}
/// Mieszalnik, wentylator, filtr, wymiennik, maszyna chłodząca, oddzielacz, zawór przepływu (lewe).
pub fn mixer() -> Vec3 {
    v(MIXER)
}
pub fn fan() -> Vec3 {
    v(FAN)
}
pub fn hepa() -> Vec3 {
    v(HEPA)
}
pub fn hx() -> Vec3 {
    v(HX)
}
pub fn acm() -> Vec3 {
    v(ACM)
}
pub fn wsep() -> Vec3 {
    v(WSEP)
}
pub fn fcv() -> Vec3 {
    v(FCV)
}
/// Spód owiewki w miejscu (x, z).
fn belly(x: f32, z: f32) -> Vec3 {
    // najniższy punkt obrysu przy danym z: szukanie po kącie od spodu
    let mut best = (f32::MAX, 0.0f32);
    for k in 0..200 {
        let t = PI - 1.2 + k as f32 * 0.012;
        let (y, zz) = fus_point(x, t);
        let d = (zz - z).abs();
        if d < best.0 {
            best = (d, y);
        }
    }
    q(x, best.1, z)
}

/// Zawór wylotowy (prawa burta): środek i normalna na zewnątrz.
pub fn outflow() -> (Vec3, Vec3) {
    let (p, n) = super::a320_skin::at_height(OFV_X, OFV_Y);
    (Vec3::new(p.x, p.y, -p.z), Vec3::new(n.x, n.y, -n.z))
}
/// Oś obrotu klap zaworu wylotowego: kierunek w poprzek (styczny do poszycia, prostopadły do x).
fn ofv_frame() -> (Vec3, Vec3, Vec3) {
    let (o, n) = outflow();
    let ax = Vec3::X;
    let u = n.cross(ax).normalize();
    (o, n, u)
}

/// Zawory bezpieczeństwa w tylnej grodzi (prawa połowa kopuły): środek i kierunek na zewnątrz (ku ogonowi).
pub fn safety_valves() -> [(Vec3, Vec3); 2] {
    let ax = 31.35f32;
    let yc = fus_row(ax)[3];
    [(0.52f32, 2.25f32), (0.55, 2.75)].map(|(rho, t)| {
        let (y, z) = fus_shell(ax, t);
        let (y, z) = (yc + (y - yc) * rho, -z * rho);
        let x = ax + 0.6 * (1.0 - rho * rho);
        // normalna kopuły: pochylona ku tyłowi i na zewnątrz
        let n = Vec3::new(1.0, 1.2 * rho * (y - yc).signum() * 0.5, 1.2 * rho * z.signum() * 0.5).normalize();
        (q(x + 0.02, y, z), n)
    })
}

/* ------------------------------------------------------------------ budowa */

pub fn add(m: &mut MeshBuilder) {
    let p = Part::Fuselage.id();
    // ---------------- upust: porty w sprężarce, chłodnica w pylonie, przewód do pakietu (obie burty)
    let e = engine_inlet();
    let pc = precooler();
    bx(m, pc, Vec3::new(0.24, 0.08, 0.11), HXM, p, true);
    for k in 0..8 {
        bx(m, pc + Vec3::new(-0.21 + k as f32 * 0.06, 0.0, 0.112), Vec3::new(0.008, 0.07, 0.004), FIN, p, true);
    }
    pipe(m, &bleed_path(), 0.045, INSUL, p, true);
    // zawory na przewodzie: odcinający w pylonie i krzyżowy przy kadłubie
    m.add_sym(&Piece::cylinder(e + Vec3::new(2.45, 0.98, 0.0), Vec3::Y, 0.07, 0.1, 14), VALVE, p);
    // ---------------- pakiety
    for s in [1.0f32] {
        let _ = s;
        // wlot powietrza chłodzącego (kanał od spodu owiewki do wymiennika) i komora wymiennika
        let inl = belly(12.85, PACK_Z);
        bx(m, (inl + q(12.95, 1.98, PACK_Z)) * 0.5, Vec3::new(0.16, ((q(0.0, 1.98, 0.0).y - inl.y) * 0.5).max(0.02), 0.18), DARK, p, true);
        bx(m, v(HX), Vec3::new(0.30, 0.2, 0.36), HXM, p, true);
        for k in 0..14 {
            let x = HX[0] - 0.27 + k as f32 * 0.042;
            for side in [-1.0f32, 1.0] {
                bx(m, q(x, HX[1], HX[2] + side * 0.362), Vec3::new(0.008, 0.18, 0.004), FIN, p, true);
            }
        }
        bx(m, v(HX), Vec3::new(0.012, 0.205, 0.365), DARK, p, true);
        // zawór przepływu z siłownikiem
        m.add_sym(&Piece::cylinder(v(FCV), Vec3::X, 0.08, 0.16, 18), VALVE, p);
        m.add_sym(&Piece::cylinder(v(FCV), Vec3::X, 0.1, 0.03, 18), STEEL, p);
        bx(m, v(FCV) + Vec3::new(0.0, 0.11, 0.0), Vec3::new(0.04, 0.05, 0.05), DARK, p, true);
        // maszyna chłodząca: sprężarka, turbina i wentylator na wspólnym wale
        let a = v(ACM) - Vec3::X * 0.3;
        let prof = |pts: &[(f32, f32)]| -> Vec<(f32, f32)> { pts.iter().map(|&(x, r)| (x * 0.75, r * 0.75)).collect() };
        m.add_sym(&Piece::revolve(&prof(&[(0.0, 0.0), (0.0, 0.16), (0.1, 0.21), (0.3, 0.21), (0.36, 0.13)]), 24, a), STEEL, p);
        m.add_sym(&Piece::revolve(&prof(&[(0.36, 0.13), (0.62, 0.13)]), 24, a), DARK, p);
        m.add_sym(&Piece::revolve(&prof(&[(0.62, 0.13), (0.68, 0.19), (0.88, 0.19), (0.92, 0.14)]), 24, a), STEEL, p);
        m.add_sym(&Piece::revolve(&prof(&[(0.92, 0.14), (0.96, 0.25), (1.2, 0.25), (1.24, 0.0)]), 24, a), DUCT, p);
        // skraplacz i podgrzewacz (bloki przy maszynie), oddzielacz wody
        bx(m, q(14.95, 2.12, 1.1), Vec3::new(0.12, 0.12, 0.14), HXM, p, true);
        bx(m, q(14.95, 2.12, 0.72), Vec3::new(0.1, 0.1, 0.1), STEEL, p, true);
        let ws = v(WSEP);
        m.add_sym(&Piece::tube(ws - Vec3::Y * 0.18, ws + Vec3::Y * 0.18, 0.1, 18), WHITE, p);
        m.add_sym(&Piece::tube(ws + Vec3::Y * 0.18, ws + Vec3::Y * 0.2, 0.065, 14), DARK, p);
        // wylot powietrza chłodzącego do spodu owiewki
        let ram = ram_path();
        pipe(m, &ram[3..], 0.1, DUCT, p, true);
        // rama nośna pakietu (pod centropłatem)
        bx(m, q(14.2, 2.38, PACK_Z), Vec3::new(1.2, 0.012, 0.48), DARK, p, true);
        for x in [13.1f32, 15.3] {
            for dz in [-0.45f32, 0.45] {
                bx(m, q(x, 2.33, PACK_Z + dz), Vec3::new(0.025, 0.05, 0.025), DARK, p, true);
            }
        }
    }
    // kratki wlotu i wylotu powietrza chłodzącego w spodzie owiewki (ciemne prostokąty)
    for (x, z, l) in [(12.85f32, PACK_Z, 0.36f32), (15.75, 1.2, 0.3)] {
        let c = belly(x, z) - Vec3::Y * 0.008;
        bx(m, c, Vec3::new(l, 0.006, 0.17), GRILLE, p, true);
    }
    // przewód z pakietu do mieszalnika
    pipe(m, &to_mixer(), 0.08, DUCT, p, true);
    // ---------------- mieszalnik: pionowy walec z opaskami i dennicami
    let mx = v(MIXER);
    m.add(&Piece::tube(mx - Vec3::Y * 0.3, mx + Vec3::Y * 0.3, MIXER_R, 28), WHITE, p);
    for dy in [-0.2f32, 0.0, 0.2] {
        m.add(&Piece::tube(mx + Vec3::Y * (dy - 0.015), mx + Vec3::Y * (dy + 0.015), MIXER_R + 0.015, 28), STEEL, p);
    }
    for dy in [-0.33f32, 0.33] {
        m.add(&Piece::cylinder(mx + Vec3::Y * dy, Vec3::Y, MIXER_R * 0.85, 0.06, 28), STEEL, p);
    }
    // ---------------- recyrkulacja: filtry HEPA (plisowane wkłady) i wentylatory
    bx(m, v(HEPA), Vec3::new(0.16, 0.13, 0.15), STEEL, p, true);
    for k in 0..6 {
        bx(m, v(HEPA) + Vec3::new(0.0, 0.0, -0.12 + k as f32 * 0.048), Vec3::new(0.165, 0.11, 0.01), FILTER, p, true);
    }
    m.add_sym(&Piece::cylinder(v(FAN), Vec3::Z, 0.14, 0.22, 22), DUCT, p);
    for dz in [-0.11f32, 0.11] {
        m.add_sym(&Piece::cylinder(v(FAN) + Vec3::Z * dz, Vec3::Z, 0.165, 0.04, 22), DARK, p);
    }
    pipe(m, &recirc_path()[2..], 0.07, DUCT, p, true);
    // ---------------- zawory trim i przewód gorącego powietrza; kanał do kokpitu
    for c in trim_valves() {
        m.add(&Piece::cylinder(c, Vec3::X, 0.06, 0.14, 14), TRIMM, p);
        bx(m, c + Vec3::new(0.0, 0.08, 0.0), Vec3::new(0.035, 0.035, 0.035), DARK, p, false);
    }
    pipe(m, &trim_path(), 0.035, TRIMM, p, true);
    pipe(m, &[v(TRIM[0]), q(12.0, 3.38, 0.0), q(X0 + 0.2, 3.38, 0.0), q(X0 - 0.15, 3.9, 0.0)], 0.06, DUCT, p, false);
    // ---------------- piony w ścianach i kanały nad sufitem
    pipe(m, &riser_path(), 0.045, DUCT, p, true);
    pipe(m, &duct_path(X0 + 0.3, 30.9), 0.07, DUCT, p, true);
    // nawiewy przy suficie (szczeliny nad schowkami) i kratki wywiewne przy podłodze
    let mut x = 6.2;
    while x < 28.2 {
        bx(m, q(x, 5.640, 0.885), Vec3::new(0.35, 0.004, 0.007), GRILLE, p, true);
        let y = FLOOR + 0.1;
        let w = inner(x, y) - 0.015;
        bx(m, q(x, y, w), Vec3::new(0.25, 0.05, 0.008), GRILLE, p, true);
        for k in 0..6 {
            bx(m, q(x - 0.2 + k as f32 * 0.08, y, w - 0.01), Vec3::new(0.01, 0.04, 0.003), STEEL, p, true);
        }
        x += 1.6;
    }
    // ---------------- zawór wylotowy: rama na poszyciu, ciemny otwór i dwie klapy na osiach w poprzek
    let (o, n, u) = ofv_frame();
    let ax = Vec3::X;
    let plate = |c: Vec3, hx: f32, hu: f32, off: f32| Piece::grid(&[-1.0, 1.0], &[-1.0, 1.0], move |a, b| c + ax * a * hx + u * b * hu + n * off, None);
    m.add(&plate(o, OFV_L / 2.0 + 0.05, OFV_W / 2.0 + 0.05, 0.003).flipped(), STEEL, p);
    m.add(&plate(o, OFV_L / 2.0 + 0.05, OFV_W / 2.0 + 0.05, 0.003), STEEL, p);
    m.add(&plate(o, OFV_L / 2.0, OFV_W / 2.0, 0.005).flipped(), DARK, p);
    m.add(&plate(o, OFV_L / 2.0, OFV_W / 2.0, 0.005), DARK, p);
    for (side, k) in [(-1.0f32, 0u32), (1.0, 1)] {
        let ctr = o + ax * side * OFV_L / 4.0;
        let out = plate(ctr, OFV_L / 4.0 - 0.006, OFV_W / 2.0 - 0.006, 0.012);
        let back = plate(ctr, OFV_L / 4.0 - 0.006, OFV_W / 2.0 - 0.006, 0.008);
        m.add(&out.clone().flipped(), SAFETY, p | node::bits(N_OFV + k));
        m.add(&out, SAFETY, p | node::bits(N_OFV + k));
        m.add(&back.clone().flipped(), DARK, p | node::bits(N_OFV + k));
        m.add(&back, DARK, p | node::bits(N_OFV + k));
    }
    // ---------------- zawory bezpieczeństwa w tylnej grodzi
    for (c, nn) in safety_valves() {
        m.add(&Piece::cylinder(c + nn * 0.03, nn, 0.12, 0.06, 22), SAFETY, p);
        m.add(&Piece::cylinder(c + nn * 0.08, nn, 0.08, 0.05, 22), DARK, p);
        m.add(&Piece::tube(c + nn * 0.1, c + nn * 0.2, 0.025, 10), SAFETY, p);
    }
    masks(m);
}

/* ------------------------------------------------------------------ maski tlenowe */

/// Maski: zakres klapki panelu (x względem oparcia rzędu, z), położenia masek w poprzek.
/// Spód klapki – w kolorze panelu, więc zamknięta prawie znika.
const LID: Mat = Mat::new(0xd6d3cb, 0.15);
const LID_X: (f32, f32) = (-0.36, -0.08);
const LID_Z: (f32, f32) = (1.16, 1.46);
const LID_Y: f32 = 5.048;
const MASK_Z: [f32; 4] = [1.2, 1.28, 1.36, 1.44];
/// O ile spadają maski (m).
pub const DROP: f32 = 0.36;

fn masks(m: &mut MeshBuilder) {
    let c = Part::Cabin.id();
    for &xb in &ROWS {
        let (x0, x1) = (xb + LID_X.0, xb + LID_X.1);
        // klapka (od spodu w kolorze panelu), obie burty – osobne węzły, bo obracają się w przeciwne strony
        let lid = Piece::grid(&[x0, x1], &[LID_Z.0, LID_Z.1], |x, z| q(x, LID_Y, z), None);
        let under = lid.transformed(|w| w - Vec3::Y * 0.004).flipped();
        for (pc, mat) in [(&lid, WHITE), (&under, LID)] {
            m.add(pc, mat, c | node::bits(N_LID));
            m.add(&pc.mirrored_z(), mat, c | node::bits(N_LID + 1));
        }
        // otwór panelu (widać go po opadnięciu klapki)
        let hole = Piece::grid(&[x0 + 0.01, x1 - 0.01], &[LID_Z.0 + 0.01, LID_Z.1 - 0.01], |x, z| q(x, LID_Y + 0.004, z), None);
        m.add_sym(&hole, DARK, c);
        for (k, &z) in MASK_Z.iter().enumerate() {
            let xm = (x0 + x1) / 2.0 + (k as f32 - 1.5) * 0.05;
            // maska: miseczka (spłaszczona kula) z gumką – schowana nad panelem
            let mc = q(xm, LID_Y + 0.045, z);
            let cup = Piece::sphere(Vec3::ZERO, 0.055, 10).transformed(|w| mc + Vec3::new(w.x, w.y * 0.6, w.z));
            m.add_sym(&cup, MASK, c | node::bits(N_MASKS));
            // przewód: krótki odcinek przy panelu, rozciągany w dół razem z opadaniem maski
            let h = Piece::tube(q(xm, LID_Y + 0.06, z), q(xm, LID_Y + 0.01, z), 0.003, 5);
            m.add_sym(&h, HOSE, c | node::bits(N_HOSE));
        }
    }
}

/// Pozy: klapy zaworu wylotowego (otwarcie 0–1), maski (0–1).
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    let (o, _, u) = ofv_frame();
    let a = st.ofv.clamp(0.0, 1.0) * 0.9;
    for (side, k) in [(-1.0f32, 0u32), (1.0, 1)] {
        let c = o + Vec3::X * side * OFV_L / 4.0 + outflow().1 * 0.01;
        // przednia klapa obraca się w jedną stronę, tylna w drugą (cięgno)
        let r = Mat4::from_axis_angle(u, a * if k == 0 { 1.0 } else { -1.0 });
        out[(N_OFV + k) as usize] = world * Mat4::from_translation(c) * r * Mat4::from_translation(-c);
    }
    let mk = st.masks.clamp(0.0, 1.0);
    // klapki: opadają na zawiasie przy burcie, maski zaraz za nimi
    let lid = (mk * 2.5).min(1.0) * 1.6;
    for (s, k) in [(1.0f32, 0u32), (-1.0, 1)] {
        let hz = q(0.0, LID_Y, s * LID_Z.1);
        out[(N_LID + k) as usize] = world * Mat4::from_translation(hz) * Mat4::from_rotation_x(s * lid) * Mat4::from_translation(-hz);
    }
    let fall = ((mk - 0.15) / 0.85).clamp(0.0, 1.0);
    let d = DROP * (1.0 - (1.0 - fall).powi(2));
    out[N_MASKS as usize] = world * Mat4::from_translation(-Vec3::Y * d);
    let top = q(0.0, LID_Y + 0.06, 0.0).y;
    let sc = (d + 0.05) / 0.05;
    out[N_HOSE as usize] = world * Mat4::from_translation(Vec3::Y * top) * Mat4::from_scale(Vec3::new(1.0, sc, 1.0)) * Mat4::from_translation(-Vec3::Y * top);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_fit_under_wing_box() {
        // pakiet mieści się między spodem owiewki a spodem centropłatu
        assert!(belly(14.2, PACK_Z).y < q(0.0, 2.08 - 0.19, 0.0).y);
        assert!(q(0.0, HX[1] + 0.2, 0.0).y < q(0.0, 2.42, 0.0).y);
        // zawór wylotowy na prawej burcie, pod podłogą
        let (o, n) = outflow();
        assert!(o.z < 0.0 && n.z < 0.0 && o.y < q(0.0, FLOOR, 0.0).y);
    }
}

