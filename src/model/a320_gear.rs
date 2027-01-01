//! Podwozie A320: przednie (dwa koła, chowane do przodu, sterowane) i główne (po dwa koła, goleń z amortyzatorem
//! chowana do środka, do wnęki w owiewce pod kadłubem). Golenie, nożyce i zastrzały pochodzą z modelu „A320
//! Cockpit 2” (davidmarton1987, CC-BY 4.0 – siatka w `a320_ckmesh.rs`); koła z hamulcami rysuje `a320_wheel`,
//! wnęki i wszystkie drzwi – `a320_gearbay`, według zdjęć prawdziwego podwozia.
//!
//! Ruch: goleń obraca się wokół osi w skrzydle (przednia – w kadłubie); tłoczysko z kołami wsuwa się
//! w cylinder amortyzatora (w modelu wysunięte do końca, jak w locie – na postoju ugięte o tyle, żeby opony
//! stały na płycie); nożyce amortyzatora, zastrzał boczny goleni głównej i zastrzał przedniej składają się
//! w kolanie (dwa ogniwa z końcami na swoich miejscach). Najpierw otwierają się drzwi hydrauliczne, potem rusza
//! goleń, a na końcu drzwi się zamykają – w obu położeniach krańcowych.
//!
//! Położenia w układzie programu (x od nosa ku ogonowi, y w górę, z dodatnie w lewo); lewa goleń główna –
//! prawa jest jej odbiciem (z → −z).

use std::f32::consts::PI;

use glam::{Mat4, Quat, Vec3};

use super::a320::{hinge, node, pt, Part, PlaneState};
use super::a320_wheel::{self as wh, aim};
use super::{a320_gearbay as bay};
use crate::geom::{Finish, Mat, MeshBuilder, Piece};

/// Ziemia (układ pomiarów `a320.rs`) – do holownika.
pub const G: f32 = 0.20;

/// Przesunięcie goleni z modelu na miejsca z danych Airbusa (rozstaw osi 12,64 m, rozstaw kół 7,59 m) – kadłub
/// programu jest mierzony osobno, a w modelu kokpitu goleń główna stoi 17 cm za blisko nosa i 8 cm za daleko
/// na bok.
const MAIN_DX: f32 = 0.167;
const MAIN_DZ: f32 = -0.076;
const NOSE_DX: f32 = -0.038;

/// Goleń główna (lewa): oś obrotu przy chowaniu (w skrzydle, wzdłuż kadłuba) i kąt chowania.
const MAIN_PIVOT: Vec3 = Vec3::new(-0.60, -0.78, 3.871);
const MAIN_SWING: f32 = 78.8;
/// Oś amortyzatora (w górę) i ugięcie na postoju (w pionie: opony z modelu stają na płycie).
const MAIN_AXIS: Vec3 = Vec3::new(-0.067, 0.998, 0.0);
const MAIN_SAG: f32 = 0.419;
/// Nożyce amortyzatora głównego: sworzeń na cylindrze, kolano, sworzeń na tłoczysku.
const MTL: [Vec3; 3] = [Vec3::new(-0.603, -2.945, 3.871), Vec3::new(-0.800, -3.300, 3.871), Vec3::new(-0.476, -3.585, 3.871)];
/// Oś kół głównych (amortyzator wysunięty) i odległość koła od osi goleni.
const MAIN_AXLE: Vec3 = Vec3::new(-0.327, -3.607, 3.871);
const MAIN_TRACK: f32 = 0.464;
/// Tłoczysko główne: górny koniec (schowany w cylindrze) i dolny.
const MAIN_PISTON: [Vec3; 2] = [Vec3::new(-0.462, -2.72, 3.871), Vec3::new(-0.380, -3.53, 3.871)];
/// Siłownik chowania: zaczep w skrzydle i na goleni; długość cylindra i tłoczyska.
const MAIN_JACK: [Vec3; 2] = [Vec3::new(-0.62, -0.98, 2.72), Vec3::new(-0.62, -1.13, 3.80)];
const MAIN_JACK_L: (f32, f32) = (0.62, 0.60);
/// Zastrzał boczny: koniec w kadłubie, kolano, koniec na goleni.
const BRACE: [Vec3; 3] = [Vec3::new(-1.383, -1.138, 2.827), Vec3::new(-0.99, -1.72, 3.22), Vec3::new(-0.514, -2.379, 3.733)];

/// Goleń przednia: oś obrotu w kadłubie, kąt chowania (do przodu), oś amortyzatora i skrętu, ugięcie na postoju.
const NOSE_PIVOT: Vec3 = Vec3::new(-12.53, -1.87, 0.0);
const NOSE_SWING: f32 = 100.0;
const NOSE_AXIS: Vec3 = Vec3::new(0.01, 1.0, 0.0);
const NOSE_SAG: f32 = 0.278;
const NOSE_AXLE: Vec3 = Vec3::new(-12.764, -3.667, 0.0);
/// Nożyce amortyzatora przedniego (za goleniom): sworzeń górny, kolano, sworzeń dolny.
const NTL: [Vec3; 3] = [Vec3::new(-12.682, -3.11, 0.0), Vec3::new(-12.422, -3.42, 0.0), Vec3::new(-12.693, -3.716, 0.0)];
/// Odległość koła przedniego od osi goleni.
const NOSE_TRACK: f32 = 0.236;
/// Zastrzał przedni: rozwidlony koniec w kadłubie, kolano, koniec na goleni; zaczep rozpórki blokującej na goleni.
const DRAG: [Vec3; 3] = [Vec3::new(-13.86, -1.03, 0.0), Vec3::new(-13.17, -2.09, 0.0), Vec3::new(-12.84, -2.59, 0.0)];
const LOCK: [Vec3; 2] = [Vec3::new(-13.12, -2.09, 0.0), Vec3::new(-12.72, -1.93, 0.0)];
/// Siłownik chowania goleni przedniej: zaczep w kadłubie i na goleni; długość cylindra i tłoczyska.
const NOSE_JACK: [Vec3; 2] = [Vec3::new(-13.55, -1.15, -0.10), Vec3::new(-12.68, -2.25, -0.10)];
const NOSE_JACK_L: (f32, f32) = (0.70, 0.74);

/// Obszary brył w siatce (lewa goleń; prawa – odbicie): nożyce górne i dolne, przednie górne i dolne.
const BOX_MTL_UP: (Vec3, Vec3) = (Vec3::new(-0.85, -3.35, 3.74), Vec3::new(-0.56, -2.90, 4.0));
const BOX_MTL_LO: (Vec3, Vec3) = (Vec3::new(-0.82, -3.62, 3.74), Vec3::new(-0.43, -3.28, 4.0));
const BOX_NTL_UP: (Vec3, Vec3) = (Vec3::new(-12.72, -3.45, -0.12), Vec3::new(-12.38, -3.08, 0.12));
/// Zastrzał przedni (górne, rozwidlone ogniwo i dolne), rozpórka blokująca, płytka, która zawadza osłonie goleni.
const BOX_DRAG_UP: (Vec3, Vec3) = (Vec3::new(-13.95, -2.12, -0.60), Vec3::new(-13.12, -0.95, 0.60));
const BOX_DRAG_LO: (Vec3, Vec3) = (Vec3::new(-13.24, -2.68, -0.12), Vec3::new(-12.79, -2.03, 0.12));
const BOX_LOCK: (Vec3, Vec3) = (Vec3::new(-13.16, -2.12, -0.12), Vec3::new(-12.68, -1.88, 0.12));
const BOX_STEP: (Vec3, Vec3) = (Vec3::new(-12.58, -2.56, -0.14), Vec3::new(-12.29, -2.50, 0.14));
const BOX_NTL_LO: (Vec3, Vec3) = (Vec3::new(-12.73, -3.73, -0.12), Vec3::new(-12.38, -3.39, 0.12));
/// Dolna krawędź cylindra amortyzatora: bryły niżej należą do tłoczyska (główna, przednia).
const MAIN_CUT: f32 = -3.05;
const NOSE_CUT: f32 = -2.98;
/// Obiekty modelu (kolejność w pliku): koła główne L/P, ogniwa zastrzału górne i dolne L/P, osłony goleni,
/// koła przednie.
const OBJ_WHEELS: [u8; 2] = [6, 1];
const OBJ_BRACE_UP: [&[u8]; 2] = [&[11], &[12, 13]];
const OBJ_BRACE_LO: [u8; 2] = [4, 3];
const OBJ_DOORS: [u8; 2] = [14, 15];
const OBJ_NOSE_WHEELS: u8 = 10;

/// Węzły: goleń główna L/P, goleń przednia, koła przednie (skręt), drzwi wnęki przedniej L/P.
pub const N_MAIN: u32 = 60;
pub const N_NOSE: u32 = 62;
pub const N_STEER: u32 = 63;
pub const N_NOSE_DOOR: u32 = 64;
/// Siłowniki chowania (cylinder L/P, tłoczysko L/P; przedni: cylinder, tłoczysko) i zastrzał przedni (ogniwo górne,
/// dolne, rozpórka blokująca).
const N_JACK: u32 = 502;
const N_NOSE_JACK: u32 = 506;
const N_DRAG: u32 = 508;
/// Holownik z dyszlem (cykl lotu) – bez numeru części, niewidoczny, gdy go nie ma.
pub const N_TUG: u32 = 66;
/// Tłoczysko z kołami goleni głównej (lewa, prawa) – przesuwa się w cylindrze o ugięcie amortyzatora.
pub const N_MAIN_LOW: u32 = 67;
/// Nożyce amortyzatora głównego: górne ogniwo L/P, dolne L/P; zastrzał boczny: górne ogniwo L/P, dolne L/P;
/// nożyce przednie: górne, dolne.
pub const N_MTL: u32 = 200;
pub const N_BRACE: u32 = 204;
pub const N_NTL: u32 = 208;

const TYRE: Mat = Mat::new(0x1c1c1e, 0.15).finish(Finish::Rubber);
const HUB: Mat = Mat::metal(0xb3b7bc, 0.55);
const BRAKE: Mat = Mat::metal(0x5d5650, 0.35);
const DARK: Mat = Mat::new(0x2a2d31, 0.25);

fn p3(a: (f32, f32, f32)) -> Vec3 {
    pt(a.0, a.1, a.2)
}

/// Koło z oponą (zaokrąglony bark), felgą i tarczą hamulca – oś wzdłuż z (do holownika).
fn wheel(c: Vec3, r: f32, w: f32, inner: f32) -> Vec<(Piece, Mat)> {
    let h = w * 0.5;
    let tyre: Vec<(f32, f32)> = (0..=12)
        .map(|i| {
            let a = i as f32 / 12.0 * PI;
            // przekrój opony: półkole szerokości w, wysokości bocznej r − r_felgi
            let rim = r * 0.55;
            (h * a.cos(), rim + (r - rim) * (0.35 + 0.65 * a.sin()))
        })
        .collect();
    let axis_z = |p: &Piece| p.transformed(|q| c + Vec3::new(q.y, q.z, q.x));
    let rim = r * 0.55;
    vec![
        (axis_z(&Piece::revolve(&tyre, 36, Vec3::ZERO)), TYRE),
        (axis_z(&Piece::revolve(&[(h * 0.95, 0.0), (h * 0.95, rim * 0.55), (h * 0.8, rim), (-h * 0.8, rim), (-h * 0.95, rim * 0.55), (-h * 0.95, 0.0)], 28, Vec3::ZERO)), HUB),
        (Piece::cylinder(c - Vec3::Z * inner * h * 0.2, Vec3::Z, rim * 0.85, w * 0.7, 20), BRAKE),
    ]
}

/// Oś kół przednich na postoju (amortyzator ugięty).
fn nose_axle_parked() -> Vec3 {
    NOSE_AXLE + NOSE_AXIS.normalize() * (NOSE_SAG / NOSE_AXIS.normalize().y) + Vec3::X * NOSE_DX
}

/// Holownik przed nosem: niski ciągnik z kabiną z boku i dyszel do osi koła przedniego (układ pomiarów).
fn tug(mesh: &mut MeshBuilder) {
    let n = node::bits(N_TUG);
    let yellow = Mat::new(0xe8b512, 0.4);
    let glass = Mat::new(0x1b2128, 0.9);
    let cube = |mesh: &mut MeshBuilder, c: (f32, f32, f32), h: (f32, f32, f32), m: Mat| mesh.add_all(&Piece::cuboid(p3(c), Vec3::new(h.0, h.1, h.2)), m, n);
    cube(mesh, (-3.4, G + 0.85, 0.0), (2.6, 0.45, 1.25), yellow);
    cube(mesh, (-5.0, G + 1.75, 0.75), (0.55, 0.45, 0.45), yellow);
    cube(mesh, (-4.44, G + 1.8, 0.75), (0.02, 0.3, 0.38), glass);
    cube(mesh, (-0.75, G + 0.6, 0.0), (0.12, 0.12, 0.3), DARK);
    for x in [-1.6f32, -5.2] {
        for z in [1.15f32, -1.15] {
            let c = p3((x, G + 0.5, z));
            for (pc, m) in wheel(c, 0.5, 0.35, 0.0) {
                mesh.add(&pc, m, n);
            }
        }
    }
    // dyszel: od zaczepu holownika do osi koła przedniego
    let a = p3((-0.7, G + 0.6, 0.0));
    let axle = nose_axle_parked();
    let b = axle - Vec3::X * 0.45;
    mesh.add(&Piece::tube(a, b, 0.06, 8), DARK, n);
    for z in [0.25f32, -0.25] {
        mesh.add(&Piece::tube(b, axle + Vec3::Z * z, 0.04, 6), DARK, n);
    }
}

/// Dwa ogniwa połączone kolanem: `a` – stały koniec pierwszego, `k0`, `b0` – kolano i koniec drugiego w modelu,
/// `b` – nowe położenie końca drugiego, `n` – oś zgięcia kolana. Zwraca ruch obu ogniw (kolano zgina się
/// w tę samą stronę co w modelu).
fn fold(a: Vec3, k0: Vec3, b0: Vec3, b: Vec3, n: Vec3) -> (Mat4, Mat4) {
    fold_to(a, k0, b0, b, n, (k0 - a).dot(n.cross((b0 - a).normalize())).signum())
}

/// To samo z podaną stroną, w którą wychodzi kolano (+1 – w stronę n × kierunek a→b).
fn fold_to(a: Vec3, k0: Vec3, b0: Vec3, b: Vec3, n: Vec3, side: f32) -> (Mat4, Mat4) {
    let (l1, l2) = ((k0 - a).length(), (b0 - k0).length());
    let u = (b - a).normalize();
    let d = (b - a).length().clamp((l1 - l2).abs() + 1e-4, l1 + l2 - 1e-4);
    let w = n.cross(u).normalize_or_zero();
    let x = (l1 * l1 - l2 * l2 + d * d) / (2.0 * d);
    let k = a + u * x + w * side * (l1 * l1 - x * x).max(0.0).sqrt();
    let r1 = Quat::from_rotation_arc((k0 - a).normalize(), (k - a).normalize());
    let r2 = Quat::from_rotation_arc((b0 - k0).normalize(), (b - k).normalize());
    (Mat4::from_translation(a) * Mat4::from_quat(r1) * Mat4::from_translation(-a), Mat4::from_translation(k) * Mat4::from_quat(r2) * Mat4::from_translation(-k0))
}

/// Ruch części podwozia lewej strony (bez macierzy świata) – na postoju i w każdym innym położeniu.
struct Local {
    main: Mat4,
    low: Mat4,
    mtl: [Mat4; 2],
    brace: [Mat4; 2],
    nose: Mat4,
    steer: Mat4,
    ntl: [Mat4; 2],
    jack: [Mat4; 2],
    nose_jack: [Mat4; 2],
    drag: [Mat4; 3],
}

/// Położenie dźwigni „schowane” (0–1) rozłożone na ruch goleni i otwarcie drzwi: drzwi, goleń, drzwi.
pub fn phase(up: f32) -> (f32, f32) {
    const D: f32 = 0.18;
    let sm = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    (sm((up - D) / (1.0 - 2.0 * D)), sm(up / D).min(sm((1.0 - up) / D)))
}

/// `up` – schowanie (0–1), `ext_m`, `ext_n` – ugięcie amortyzatorów w pionie (m), `steer` – skręt kół (rad).
fn local(up: f32, ext_m: f32, ext_n: f32, steer: f32) -> Local {
    // główne: obrót do środka wokół osi wzdłuż kadłuba, tłoczysko w górę wzdłuż osi amortyzatora
    let main = hinge(MAIN_PIVOT, MAIN_PIVOT + Vec3::X, up * MAIN_SWING.to_radians());
    let ax = MAIN_AXIS.normalize();
    let t = ax * (ext_m / ax.y);
    let low = main * Mat4::from_translation(t);
    let (m1, m2) = fold(MTL[0], MTL[1], MTL[2], MTL[2] + t, Vec3::Z);
    // zastrzał: koniec w kadłubie stoi, koniec na goleni idzie z nią
    let [f, k, s] = BRACE;
    let (b1, b2) = fold(f, k, s, main.transform_point3(s), (k - f).cross(s - f).normalize());
    // przednie: obrót do przodu, tłoczysko w górę, koła skręcane wokół osi amortyzatora
    let nose = hinge(NOSE_PIVOT, NOSE_PIVOT + Vec3::Z, -up * NOSE_SWING.to_radians());
    let na = NOSE_AXIS.normalize();
    let tn = na * (ext_n / na.y);
    let axle = NOSE_AXLE + tn;
    let turn = nose * hinge(axle, axle + na, steer);
    let (n1, n2) = fold(NTL[0], NTL[1], NTL[2], NTL[2] + tn, Vec3::Z);
    // zastrzał przedni: ogniwo rozwidlone na sworzniach w kadłubie, dolne na goleni, kolano wychodzi do góry
    let [f, k, s] = DRAG;
    let (d1, d2) = fold_to(f, k, s, nose.transform_point3(s), Vec3::Z, if up > 0.0 { 1.0 } else { (k - f).dot(Vec3::Z.cross((s - f).normalize())).signum() });
    let lock = {
        let (a, b) = (d2.transform_point3(LOCK[0]), nose.transform_point3(LOCK[1]));
        let l0 = LOCK[1] - LOCK[0];
        // rozpórka blokująca składa się razem z zastrzałem – pokazana jako odcinek między zaczepami
        let k = (b - a).length() / l0.length();
        let u = l0.normalize();
        let squash = Mat4::from_translation(LOCK[0]) * Mat4::from_quat(Quat::from_rotation_arc(Vec3::X, u)) * Mat4::from_scale(Vec3::new(k, 1.0, 1.0)) * Mat4::from_quat(Quat::from_rotation_arc(u, Vec3::X)) * Mat4::from_translation(-LOCK[0]);
        aim(LOCK[0], LOCK[1], a, b) * squash
    };
    // siłowniki: cylinder obraca się na zaczepie, tłoczysko wysuwa się z niego za golenią
    let pull = |[a, b]: [Vec3; 2], m: Mat4| {
        let e = m.transform_point3(b);
        [aim(a, b, a, e), aim(b, a, e, a)]
    };
    let (jack, nose_jack) = (pull(MAIN_JACK, main), pull(NOSE_JACK, nose));
    Local { jack, nose_jack, drag: [d1, d2, lock], main, low, mtl: [main * m1, main * m2], brace: [b1, b2], nose, steer: turn * Mat4::from_translation(tn), ntl: [turn * n1, turn * n2] }
}

/// Położenie na postoju: podwozie wypuszczone, amortyzatory ugięte pod ciężarem.
fn parked() -> Local {
    local(0.0, MAIN_SAG, NOSE_SAG, 0.0)
}

/// Miejsce podpisu na przednim zastrzale: górne ogniwo tuż nad kolanem (na postoju).
pub fn drag_mark() -> Vec3 {
    let [f, k, _] = DRAG;
    parked().drag[0].transform_point3(k.lerp(f, 0.25))
}

fn inside(b: (Vec3, Vec3), lo: Vec3, hi: Vec3) -> bool {
    lo.cmpge(b.0).all() && hi.cmple(b.1).all()
}

/// Węzeł bryły podwozia (lewa strona – numer węzła; prawa – numer + 1) i ruch z modelu do postoju.
fn body(lo: Vec3, hi: Vec3, obj: u8) -> (u32, Mat4) {
    let p = parked();
    let (sm, sn) = (Mat4::from_translation(Vec3::new(MAIN_DX, 0.0, MAIN_DZ)), Mat4::from_translation(Vec3::X * NOSE_DX));
    if hi.x < -10.0 {
        // przednie
        let (n, m) = if obj == OBJ_NOSE_WHEELS {
            // koła rysuje `a320_wheel`
            (N_STEER, Mat4::ZERO)
        } else if inside(BOX_STEP, lo, hi) {
            (N_NOSE, Mat4::ZERO)
        } else if inside(BOX_LOCK, lo, hi) {
            (N_DRAG + 2, p.drag[2])
        } else if inside(BOX_DRAG_UP, lo, hi) {
            (N_DRAG, p.drag[0])
        } else if inside(BOX_DRAG_LO, lo, hi) {
            (N_DRAG + 1, p.drag[1])
        } else if inside(BOX_NTL_UP, lo, hi) {
            (N_NTL, p.ntl[0])
        } else if inside(BOX_NTL_LO, lo, hi) {
            (N_NTL + 1, p.ntl[1])
        } else if lo.y < NOSE_CUT {
            (N_STEER, p.steer)
        } else {
            (N_NOSE, p.nose)
        };
        return (n, sn * m);
    }
    // główne: lewa (z > 0) wprost, prawa przez odbicie (obszary, obiekty i ruch)
    let r = lo.z < 0.0;
    let i = r as usize;
    let mir = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
    let (lo, hi) = if r { (Vec3::new(lo.x, lo.y, -hi.z), Vec3::new(hi.x, hi.y, -lo.z)) } else { (lo, hi) };
    let (n, m) = if obj == OBJ_DOORS[i] || obj == OBJ_WHEELS[i] {
        // osłony goleni i koła rysują `a320_gearbay` i `a320_wheel`
        (N_MAIN, Mat4::ZERO)
    } else if OBJ_BRACE_UP[i].contains(&obj) {
        (N_BRACE, p.brace[0])
    } else if obj == OBJ_BRACE_LO[i] {
        (N_BRACE + 2, p.brace[1])
    } else if inside(BOX_MTL_UP, lo, hi) {
        (N_MTL, p.mtl[0])
    } else if inside(BOX_MTL_LO, lo, hi) {
        (N_MTL + 2, p.mtl[1])
    } else if lo.y < MAIN_CUT {
        (N_MAIN_LOW, p.low)
    } else {
        (N_MAIN, p.main)
    };
    (n + i as u32, if r { mir * sm * m * mir } else { sm * m })
}

pub fn add(mesh: &mut MeshBuilder) {
    tug(mesh);
    let part = Part::Gear.id();
    let from = mesh.verts.len();
    super::a320_ckmesh::add(mesh, super::a320_ckmesh::GEAR, part, |lo, hi, obj| {
        let (n, m) = body(lo, hi, obj);
        (node::bits(n), m)
    });
    // góra goleni głównej kryje się w skrzydle, pod płytą spoilera
    for v in &mut mesh.verts[from..] {
        let z = v.pos[2].abs();
        if z > 2.3 {
            let (a, b) = (super::a320::wing_chord(z, 0.0).x, super::a320::wing_chord(z, 1.0).x);
            let s = (v.pos[0] - a) / (b - a);
            if (0.1..0.98).contains(&s) {
                let (lo, hi) = (super::a320::wing_pt(z, s, false).y, super::a320::wing_pt(z, s, true).y);
                v.pos[1] = v.pos[1].min(lo + 0.6 * (hi - lo));
            }
        }
    }
    let p = parked();
    let (sm, sn) = (Vec3::new(MAIN_DX, 0.0, MAIN_DZ), Vec3::X * NOSE_DX);
    // koła, tłoczyska i siłowniki goleni głównych
    let tm = MAIN_AXIS.normalize() * (MAIN_SAG / MAIN_AXIS.normalize().y);
    let axle = MAIN_AXLE + tm + sm;
    let mut left = MeshBuilder::default();
    for s in [1.0f32, -1.0] {
        wh::add(&mut left, &wh::MAIN, axle + Vec3::Z * MAIN_TRACK * s, s, true, part | node::bits(N_MAIN_LOW));
    }
    let [a, b] = MAIN_PISTON.map(|q| q + tm + sm);
    wh::piston(&mut left, a, b, 0.074, part | node::bits(N_MAIN_LOW));
    let [a, b] = MAIN_JACK.map(|q| q + sm);
    wh::jack(&mut left, a, b, MAIN_JACK_L.0, MAIN_JACK_L.1, 0.050, |n| part | node::bits(n), (N_JACK, N_JACK + 2));
    mesh.append_pair(left);
    // goleń przednia
    let axle = nose_axle_parked();
    for s in [1.0f32, -1.0] {
        wh::add(mesh, &wh::NOSE, axle + Vec3::Z * NOSE_TRACK * s, s, false, part | node::bits(N_STEER));
    }
    let up = NOSE_AXIS.normalize();
    wh::piston(mesh, axle + up * 0.78, axle + up * 0.06, 0.067, part | node::bits(N_STEER));
    let [a, b] = NOSE_JACK.map(|q| q + sn);
    wh::jack(mesh, a, b, NOSE_JACK_L.0, NOSE_JACK_L.1, 0.040, |n| part | node::bits(n), (N_NOSE_JACK, N_NOSE_JACK + 1));
    // drzwi: osłony goleni narysowane tam, gdzie zamykają otwory, i przeniesione z położenia schowanego do postoju
    let gone = local(1.0, 0.0, 0.0, 0.0);
    let back = |d: Vec3, p: Mat4, c: Mat4| Mat4::from_translation(d) * p * c.inverse() * Mat4::from_translation(-d);
    bay::add(mesh, back(sm, p.main, gone.main), back(sn, p.nose, gone.nose), N_MAIN, N_NOSE, N_NOSE_DOOR);
}

/// Środek osi lewych kół głównych na postoju.
pub fn wheel_parked() -> Vec3 {
    MAIN_AXLE + MAIN_AXIS.normalize() * (MAIN_SAG / MAIN_AXIS.normalize().y) + Vec3::new(MAIN_DX, 0.0, MAIN_DZ)
}

/// Reflektory na goleni przedniej (na postoju, tuż przed szybą lampy): startu, kołowania i lewy do zjazdu z pasa
/// (prawy – odbicie; szyba odchylona o ok. 30° na bok).
pub const LAMP_TAKEOFF: Vec3 = Vec3::new(-12.752, -2.150, 0.186);
pub const LAMP_TAXI: Vec3 = Vec3::new(-12.701, -2.137, -0.205);
pub const LAMP_TURNOFF: Vec3 = Vec3::new(-12.757, -2.680, 0.186);

pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    let (up, open) = phase(st.gear_up.clamp(0.0, 1.0));
    let mirror = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
    // ugięcie amortyzatorów: na ziemi postój plus odchyłka z laboratorium; w powietrzu wysunięte do końca
    let ground = 1.0 - st.air.clamp(0.0, 1.0);
    let ext_m = ((MAIN_SAG + st.stroke) * ground).clamp(0.0, MAIN_SAG + 0.15);
    let ext_n = ((NOSE_SAG + st.stroke_nose) * ground).clamp(0.0, NOSE_SAG + 0.08);
    let cur = local(up, ext_m, ext_n, st.steer.clamp(-1.0, 1.0) * 75f32.to_radians() * (1.0 - up));
    let p = parked();
    // siatka leży w położeniu postoju (przesunięta na miejsce goleni): ruch = obecne położenie po cofnięciu postoju
    let shifted = |d: Vec3, c: Mat4, p: Mat4| Mat4::from_translation(d) * c * p.inverse() * Mat4::from_translation(-d);
    let rel = |c: Mat4, p: Mat4| shifted(Vec3::X * NOSE_DX, c, p);
    let mut pair = |n: u32, c: Mat4, p: Mat4| {
        let m = shifted(Vec3::new(MAIN_DX, 0.0, MAIN_DZ), c, p);
        out[n as usize] = world * m;
        out[(n + 1) as usize] = world * mirror * m * mirror;
    };
    pair(N_MAIN, cur.main, p.main);
    pair(N_MAIN_LOW, cur.low, p.low);
    pair(N_MTL, cur.mtl[0], p.mtl[0]);
    pair(N_MTL + 2, cur.mtl[1], p.mtl[1]);
    pair(N_BRACE, cur.brace[0], p.brace[0]);
    pair(N_BRACE + 2, cur.brace[1], p.brace[1]);
    pair(N_JACK, cur.jack[0], Mat4::IDENTITY);
    pair(N_JACK + 2, cur.jack[1], Mat4::IDENTITY);
    out[N_NOSE as usize] = world * rel(cur.nose, p.nose);
    out[N_STEER as usize] = world * rel(cur.steer, p.steer);
    out[N_NTL as usize] = world * rel(cur.ntl[0], p.ntl[0]);
    out[(N_NTL + 1) as usize] = world * rel(cur.ntl[1], p.ntl[1]);
    for k in 0..3 {
        out[N_DRAG as usize + k] = world * rel(cur.drag[k], p.drag[k]);
    }
    for k in 0..2 {
        out[N_NOSE_JACK as usize + k] = world * rel(cur.nose_jack[k], Mat4::IDENTITY);
    }
    bay::pose(out, world, up, open.max(st.gear_doors.clamp(0.0, 1.0)), N_NOSE_DOOR);
    // holownik: podpięty jedzie z samolotem, po odczepieniu odjeżdża do przodu i w bok
    out[N_TUG as usize] = if st.tug < 0.5 {
        Mat4::ZERO
    } else {
        let k = (st.tug - 1.0).max(0.0);
        world * Mat4::from_translation(Vec3::new(-35.0 * k, 0.0, 12.0 * k * k))
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(up: f32) -> PlaneState {
        PlaneState { gear_up: up, ..Default::default() }
    }

    #[test]
    fn gear_on_ground_and_tucked_away() {
        let mut out = [Mat4::IDENTITY; node::COUNT];
        // na postoju siatka stoi tak, jak jest (ruch – macierz jednostkowa)
        pose(&mut out, Mat4::IDENTITY, &st(0.0));
        for n in [N_MAIN, N_MAIN_LOW, N_MTL, N_MTL + 2, N_BRACE, N_BRACE + 2, N_NOSE, N_STEER, N_NTL, N_NTL + 1] {
            assert!(out[n as usize].abs_diff_eq(Mat4::IDENTITY, 1e-4), "węzeł {n}");
        }
        assert!(out[N_NOSE_DOOR as usize].abs_diff_eq(Mat4::IDENTITY, 1e-5));
        // nożyce i zastrzał: końce ogniw na swoich sworzniach także przy ugiętym i schowanym podwoziu
        for (up, ext) in [(0.0, 0.0), (0.0, MAIN_SAG + 0.1), (0.5, 0.0), (1.0, 0.0)] {
            let l = local(up, ext, 0.0, 0.0);
            let t = MAIN_AXIS.normalize() * (ext / MAIN_AXIS.normalize().y);
            assert!(l.mtl[0].transform_point3(MTL[0]).distance(l.main.transform_point3(MTL[0])) < 1e-3);
            assert!(l.mtl[1].transform_point3(MTL[2]).distance(l.main.transform_point3(MTL[2] + t)) < 1e-3);
            assert!(l.mtl[0].transform_point3(MTL[1]).distance(l.mtl[1].transform_point3(MTL[1])) < 1e-3, "kolano nożyc {up} {ext}");
            assert!(l.brace[0].transform_point3(BRACE[0]).distance(BRACE[0]) < 1e-3);
            assert!(l.brace[1].transform_point3(BRACE[2]).distance(l.main.transform_point3(BRACE[2])) < 2e-3, "zastrzał {up}");
            assert!(l.brace[0].transform_point3(BRACE[1]).distance(l.brace[1].transform_point3(BRACE[1])) < 1e-3, "kolano zastrzału {up}");
        }
        // w powietrzu amortyzatory wysunięte, koła niżej niż na postoju
        let mut air = st(0.0);
        air.air = 1.0;
        pose(&mut out, Mat4::IDENTITY, &air);
        let parked = MAIN_AXLE + MAIN_AXIS.normalize() * (MAIN_SAG / MAIN_AXIS.normalize().y) + Vec3::new(MAIN_DX, 0.0, MAIN_DZ);
        assert!(out[N_MAIN_LOW as usize].transform_point3(parked).y < parked.y - 0.3);
        // schowane koło główne (amortyzator wysunięty, jak w locie) leży w owiewce pod kadłubem (|z| < 1,4 m,
        // nad spodem owiewki)
        let mut gone = st(1.0);
        gone.air = 1.0;
        pose(&mut out, Mat4::IDENTITY, &gone);
        let parked_axle = MAIN_AXLE + MAIN_AXIS.normalize() * (MAIN_SAG / MAIN_AXIS.normalize().y) + Vec3::new(MAIN_DX, 0.0, MAIN_DZ);
        let a = out[N_MAIN_LOW as usize].transform_point3(parked_axle);
        assert!(a.z.abs() < 1.4 && a.y > pt(0.0, 2.3, 0.0).y, "{a}");
        // schowane koło przednie w nosie przed wnęką, nad spodem kadłuba
        let n = out[N_STEER as usize].transform_point3(nose_axle_parked());
        assert!(n.x < pt(4.0, 0.0, 0.0).x && n.y > pt(0.0, 2.4, 0.0).y, "{n}");
    }

    /// Drzwi czekają na goleń: ta rusza dopiero, gdy są otwarte do końca, a w obu położeniach krańcowych są zamknięte.
    #[test]
    fn doors_open_before_the_leg_moves() {
        let mut moved = false;
        for k in 0..=200 {
            let (leg, open) = phase(k as f32 / 200.0);
            if leg > 1e-3 && leg < 0.999 {
                moved = true;
                assert!(open > 0.98, "goleń {leg} przy drzwiach {open}");
            }
        }
        assert!(moved && phase(0.0) == (0.0, 0.0) && phase(1.0) == (1.0, 0.0));
        let mut out = [Mat4::IDENTITY; node::COUNT];
        for up in [0.0, 1.0] {
            pose(&mut out, Mat4::IDENTITY, &st(up));
            assert!(out[bay::N_MAIN_DOOR as usize].abs_diff_eq(Mat4::IDENTITY, 1e-5));
            assert!(out[N_NOSE_DOOR as usize].abs_diff_eq(Mat4::IDENTITY, 1e-5));
        }
    }

    /// Punkty podwozia (układ pomiarów, lewa strona i przód) w całym ruchu chowania.
    fn swept() -> Vec<Vec3> {
        use super::super::a320::{DX, DY};
        let mut m = MeshBuilder::default();
        add(&mut m);
        let nodes = [N_MAIN, N_MAIN_LOW, N_MTL, N_MTL + 2, N_BRACE, N_BRACE + 2, N_JACK, N_JACK + 2, N_NOSE, N_STEER, N_NTL, N_NTL + 1, N_NOSE_JACK, N_NOSE_JACK + 1, N_DRAG, N_DRAG + 1, N_DRAG + 2, 212, 214, 216, 218];
        let pts: Vec<(usize, Vec3)> = m.verts.iter().map(|v| (node::of(v.part), Vec3::from(v.pos))).filter(|(n, _)| nodes.contains(&(*n as u32))).collect();
        let mut out = [Mat4::IDENTITY; node::COUNT];
        let mut all = Vec::new();
        for k in 0..=24 {
            let mut s = st(k as f32 / 24.0);
            s.air = 1.0;
            pose(&mut out, Mat4::IDENTITY, &s);
            for &(n, p) in pts.iter().step_by(if k % 24 == 0 { 1 } else { 3 }) {
                let q = out[n].transform_point3(p) - Vec3::new(DX, DY, 0.0);
                if q.z > -0.7 && q.z < 1.9 && q.y > 1.5 && q.y < 3.6 {
                    all.push(q);
                }
            }
        }
        all
    }

    /// Osprzęt wnęk stoi poza drogą kół, goleni i siłowników w całym ruchu.
    #[test]
    fn bay_equipment_clears_the_moving_gear() {
        use super::super::a320::{DX, DY};
        const CELL: f32 = 0.05;
        let key = |p: Vec3| (p / CELL).floor().as_ivec3();
        let mut grid = std::collections::HashMap::<glam::IVec3, Vec<Vec3>>::new();
        for p in swept() {
            grid.entry(key(p)).or_default().push(p);
        }
        let mut m = MeshBuilder::default();
        super::super::a320_bayfit::add(&mut m);
        let mut bad = std::collections::BTreeMap::<(i32, i32, i32, i32), f32>::new();
        for t in m.idx.chunks(3) {
            let v = [0, 1, 2].map(|i| Vec3::from(m.verts[t[i] as usize].pos) - Vec3::new(DX, DY, 0.0));
            for i in 0..3 {
                let (a, b) = (v[i], v[(i + 1) % 3]);
                let n = ((b - a).length() / 0.03).ceil().max(1.0) as usize;
                for k in 0..n {
                    let q = a.lerp(b, k as f32 / n as f32);
                    let side = if q.z < 0.0 { -1 } else { 1 };
                    let q = if q.x > 10.0 { Vec3::new(q.x, q.y, q.z.abs()) } else { q };
                    let c = key(q);
                    let mut near = 9.0f32;
                    for (dx, dy, dz) in (0..27).map(|i| (i % 3 - 1, i / 3 % 3 - 1, i / 9 - 1)) {
                        for p in grid.get(&(c + glam::IVec3::new(dx, dy, dz))).into_iter().flatten() {
                            near = near.min(p.distance(q));
                        }
                    }
                    if near < 0.012 {
                        let r = |v: f32| (v * 10.0).round() as i32;
                        let e = bad.entry((side, r(q.x), r(q.y), r(q.z))).or_insert(9.0);
                        *e = e.min(near);
                    }
                }
            }
        }
        for (k, d) in &bad {
            println!("kolizja (strona, x, y, z w dm) {k:?}: {:.0} mm", d * 1000.0);
        }
        assert!(bad.is_empty());
    }

    /// Schowane koła mieszczą się między stropem wnęki a zamkniętymi drzwiami, a w ruchu przechodzą przez otwór.
    #[test]
    fn wheels_fit_in_the_bays() {
        use super::super::a320::{fus_point, DX, DY};
        let mut m = MeshBuilder::default();
        add(&mut m);
        let tyres: Vec<_> = m.verts.iter().filter(|v| v.col[..3] == [0x26, 0x26, 0x28] && v.pos[2] > 0.0).map(|v| (node::of(v.part), Vec3::from(v.pos))).collect();
        assert!(tyres.len() > 5000);
        let mut out = [Mat4::IDENTITY; node::COUNT];
        // odległość od środka przekroju kadłuba do poszycia w kierunku punktu
        let room = |q: Vec3| {
            let (x, y) = (q.x - DX, q.y - DY);
            let mid = super::super::a320::fus_row(x)[3];
            let (mut lo, mut hi) = (0.0f32, PI);
            for _ in 0..24 {
                let t = 0.5 * (lo + hi);
                let (a, b) = fus_point(x, t);
                if b.atan2(a - mid) < q.z.atan2(y - mid) { lo = t } else { hi = t }
            }
            let (a, b) = fus_point(x, lo);
            (a - mid).hypot(b) - (y - mid).hypot(q.z)
        };
        let mut s = st(1.0);
        s.air = 1.0;
        pose(&mut out, Mat4::IDENTITY, &s);
        let (mut near, mut top) = (9f32, -9f32);
        for &(n, p) in &tyres {
            let q = out[n].transform_point3(p);
            near = near.min(room(q));
            if n == N_MAIN_LOW as usize {
                top = top.max(q.y - DY);
            }
        }
        assert!(near > 0.040, "opona wystaje do {near}");
        assert!(top < bay::ROOF - 0.016, "opona w stropie: {top}");
        // w ruchu opona przechodzi przez poszycie tylko w obrysie otworów
        for k in 0..=40 {
            let mut s = st(k as f32 / 40.0);
            s.air = 1.0;
            pose(&mut out, Mat4::IDENTITY, &s);
            for &(n, p) in tyres.iter().step_by(7) {
                let q = out[n].transform_point3(p);
                let x = q.x - DX;
                if room(q).abs() < 0.01 && q.z < 1.9 {
                    let t = if n == N_MAIN_LOW as usize { bay::MAIN_X } else { (bay::NOSE_X.0, bay::NOSE_X.3) };
                    assert!(x > t.0 + 0.02 && x < t.1 - 0.02, "opona {n} przy {x} poza otworem");
                    assert!(n == N_MAIN_LOW as usize || q.z < 0.50, "opona przednia {q}");
                }
            }
        }
    }
}
