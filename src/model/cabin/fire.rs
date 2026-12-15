//! Ochrona przeciwpożarowa ładowni: butle gaśnicze (szybkiego wyrzutu i dozowania) z głowicami, nabojami
//! wyzwalającymi i manometrami, zawory kierujące gaz do ładowni przedniej albo tylnej, rury pod stropem ładowni
//! z dyszami, czujniki dymu parami w stropie (przednia, tylna i luzem) oraz wentylacja ładowni przedniej
//! z zaworami odcinającymi i wentylatorem wyciągowym. Wszystko po lewej stronie (z > 0) – widać to w przekroju.
//! Te same położenia rysuje nakładka zakładki o pożarze.

use glam::Vec3;

use super::{AFT_HOLD_X, BULK_X, FLOOR, FWD_HOLD_X, HOLD_FLOOR};
use crate::geom::{Mat, MeshBuilder, Piece};

/// Butle (x, z) i ich podstawa (y): pierwsza – szybki wyrzut, druga – dozowanie.
pub const BOTTLE_X: f32 = -7.0;
pub const BOTTLE_Z: [f32; 2] = [0.62, 1.22];
pub const BOTTLE_Y: f32 = -3.0;
pub const BOTTLE_R: f32 = 0.19;
pub const BOTTLE_H: f32 = 0.78;
/// Rura gaśnicza pod stropem ładowni (między belkami podłogi, obok instalacji wody).
pub const PIPE_Y: f32 = FLOOR - 0.22;
pub const PIPE_Z: f32 = 1.3;
/// Zawory kierujące (przednia / tylna ładownia) nad butlami.
pub const VALVE_Y: f32 = FLOOR - 0.24;
/// Czujniki dymu: wysokość i odległość od osi.
pub const DET_Y: f32 = FLOOR - 0.3;
pub const DET_Z: f32 = 1.75;
/// Wentylacja ładowni przedniej: zawór wlotowy pod stropem i zawór wylotowy z wentylatorem przy podłodze.
pub const VENT_IN: Vec3 = Vec3::new(-8.0, FLOOR - 0.25, 2.1);
pub const VENT_OUT: Vec3 = Vec3::new(-7.85, HOLD_FLOOR + 0.35, 1.75);
const VENT_Z: f32 = 2.15;

/// Głowica butli `i` (wylot gazu).
pub fn head(i: usize) -> Vec3 {
    Vec3::new(BOTTLE_X, BOTTLE_Y + BOTTLE_H + 0.1, BOTTLE_Z[i])
}

/// Zawór kierujący gaz do ładowni przedniej (0) albo tylnej (1).
pub fn dir_valve(h: usize) -> Vec3 {
    Vec3::new(BOTTLE_X + if h == 0 { -0.18 } else { 0.18 }, VALVE_Y, PIPE_Z)
}

/// Odcinki rury z dyszami w ładowni: przednia, tylna (z ładownią luzem).
pub fn spans() -> [(f32, f32); 2] {
    [(FWD_HOLD_X.0 + 0.8, dir_valve(0).x), (dir_valve(1).x, BULK_X.1 - 0.5)]
}

/// Dysze w stropie ładowni `h` (co ok. 3,2 m).
pub fn nozzles(h: usize) -> Vec<Vec3> {
    let (a, b) = if h == 0 { (FWD_HOLD_X.0 + 1.2, FWD_HOLD_X.1 - 0.8) } else { (AFT_HOLD_X.0 + 1.0, BULK_X.1 - 0.6) };
    let n = ((b - a) / 3.2).round() as usize;
    (0..=n).map(|k| Vec3::new(a + (b - a) * k as f32 / n as f32, PIPE_Y - 0.1, PIPE_Z)).collect()
}

/// Droga gazu z butli `i` do ładowni `h`: głowica, (dla dozowania – reduktor), zawór kierujący, rura z dyszami.
pub fn discharge(i: usize, h: usize) -> Vec<Vec3> {
    let hd = head(i);
    let mut p = vec![hd, Vec3::new(hd.x, VALVE_Y - 0.12, hd.z)];
    if i == 1 {
        p.push(Vec3::new(BOTTLE_X, VALVE_Y - 0.12, PIPE_Z));
    } else {
        p.push(Vec3::new(BOTTLE_X, VALVE_Y - 0.12, PIPE_Z));
    }
    let v = dir_valve(h);
    p.push(Vec3::new(v.x, VALVE_Y - 0.12, PIPE_Z));
    p.push(v);
    let far = if h == 0 { spans()[0].0 } else { spans()[1].1 };
    // w tylnej części rura przechodzi nad centropłatem i wnęką podwozia tuż pod podłogą
    if h == 1 {
        p.push(Vec3::new(v.x + 0.3, FLOOR - 0.13, PIPE_Z));
        p.push(Vec3::new(AFT_HOLD_X.0 - 0.3, FLOOR - 0.13, PIPE_Z));
        p.push(Vec3::new(AFT_HOLD_X.0, PIPE_Y, PIPE_Z));
    }
    p.push(Vec3::new(far, PIPE_Y, PIPE_Z));
    p
}

/// Reduktor (dozownik) na rurze butli dozującej.
pub fn meter() -> Vec3 {
    Vec3::new(BOTTLE_X, VALVE_Y - 0.12, (BOTTLE_Z[1] + PIPE_Z) / 2.0 + 0.0)
}

/// Pary czujników dymu w stropie: (x, ładownia 0 – przednia, 1 – tylna, 2 – luzem).
pub fn detectors() -> Vec<(f32, usize)> {
    let mut v: Vec<(f32, usize)> = [-25.0f32, -20.0, -15.0, -10.0].iter().map(|x| (*x, 0)).collect();
    v.extend([6.5f32, 11.5, 16.5].iter().map(|x| (*x, 1)));
    v.push(((BULK_X.0 + BULK_X.1) / 2.0, 2));
    v
}

/// Kanał nawiewu ładowni przedniej (pod stropem przy burcie) od zaworu wlotowego do przodu.
pub fn vent_in_path() -> Vec<Vec3> {
    vec![VENT_IN + Vec3::new(0.6, 0.0, 0.0), VENT_IN, Vec3::new(FWD_HOLD_X.0 + 1.0, VENT_IN.y, VENT_Z)]
}

/// Wyciąg: kratki przy podłodze ładowni, kanał wzdłuż burty, wentylator i zawór wylotowy.
pub fn vent_out_path() -> Vec<Vec3> {
    let y = HOLD_FLOOR + 0.35;
    vec![Vec3::new(FWD_HOLD_X.0 + 1.0, y, VENT_OUT.z), VENT_OUT, VENT_OUT + Vec3::new(0.35, 0.0, 0.0), VENT_OUT + Vec3::new(0.55, 0.6, 0.0)]
}

fn tube(m: &mut MeshBuilder, pts: &[Vec3], r: f32, mat: Mat, p: u32) {
    for w in pts.windows(2) {
        if w[0].distance(w[1]) > 1e-4 {
            m.add(&Piece::tube(w[0], w[1], r, 10), mat, p);
        }
    }
    for q in &pts[1..pts.len().saturating_sub(1)] {
        m.add(&Piece::sphere(*q, r, 6), mat, p);
    }
}

fn bx(m: &mut MeshBuilder, c: Vec3, s: Vec3, mat: Mat, p: u32) {
    m.add_all(&Piece::cuboid(c, s * 0.5), mat, p);
}

pub fn build(m: &mut MeshBuilder, p: u32) {
    build_can(m, p);
    let red = Mat::new(0xc0262d, 0.35);
    let steel = Mat::metal(0xb8bec6, 0.55);
    let dark = Mat::new(0x334155, 0.35);
    let pipe = Mat::metal(0xd1d5db, 0.5);
    let brass = Mat::metal(0xc8a24a, 0.5);
    let black = Mat::new(0x111827, 0.3);
    // --- butle: walec z kopułą, obejmy do ramy, głowica z wylotem, nabój wyzwalający z kablem, manometr,
    // przełącznik ciśnienia, tabliczka
    for (i, z) in BOTTLE_Z.iter().enumerate() {
        let base = Vec3::new(BOTTLE_X, BOTTLE_Y, *z);
        let body = BOTTLE_H - BOTTLE_R;
        m.add(&Piece::cylinder(base + Vec3::Y * body / 2.0, Vec3::Y, BOTTLE_R, body, 20), red, p);
        m.add(&Piece::sphere(base + Vec3::Y * body, BOTTLE_R, 12), red, p);
        m.add(&Piece::sphere(base + Vec3::Y * 0.02, BOTTLE_R * 0.98, 12), red, p);
        for dy in [0.18f32, body - 0.08] {
            m.add(&Piece::cylinder(base + Vec3::Y * dy, Vec3::Y, BOTTLE_R + 0.012, 0.04, 20), dark, p);
            bx(m, base + Vec3::new(-BOTTLE_R - 0.06, dy, 0.0), Vec3::new(0.12, 0.05, 0.06), dark, p);
        }
        let hd = head(i);
        m.add(&Piece::cylinder(hd - Vec3::Y * 0.06, Vec3::Y, 0.07, 0.1, 14), steel, p);
        m.add(&Piece::cylinder(hd + Vec3::new(0.09, -0.06, 0.0), Vec3::X, 0.035, 0.08, 10), brass, p); // nabój
        tube(m, &[hd + Vec3::new(0.13, -0.06, 0.0), hd + Vec3::new(0.2, -0.06, 0.0), hd + Vec3::new(0.2, 0.25, 0.0)], 0.007, black, p);
        m.add(&Piece::cylinder(hd + Vec3::new(-0.04, -0.07, -0.09), Vec3::Z, 0.045, 0.025, 14), Mat::new(0xf8fafc, 0.3), p); // manometr
        bx(m, hd + Vec3::new(-0.06, -0.12, 0.07), Vec3::new(0.05, 0.05, 0.05), dark, p); // przełącznik ciśnienia
        bx(m, base + Vec3::new(0.0, body * 0.55, -BOTTLE_R - 0.003), Vec3::new(0.16, 0.1, 0.005), Mat::new(0xf8fafc, 0.3), p);
    }
    // rama butli: podstawa i słupki do belek pod podłogą
    bx(m, Vec3::new(BOTTLE_X, BOTTLE_Y - 0.03, (BOTTLE_Z[0] + BOTTLE_Z[1]) / 2.0), Vec3::new(0.5, 0.04, 1.1), dark, p);
    for z in [BOTTLE_Z[0] - 0.3, BOTTLE_Z[1] + 0.3] {
        for dx in [-0.22f32, 0.22] {
            let y1 = FLOOR - 0.1;
            bx(m, Vec3::new(BOTTLE_X + dx, (BOTTLE_Y + y1) / 2.0, z), Vec3::new(0.04, y1 - BOTTLE_Y, 0.04), dark, p);
        }
    }
    // --- rury z obu butli przez zawory kierujące do obu ładowni
    for i in 0..2 {
        for h in 0..2 {
            tube(m, &discharge(i, h), 0.022, pipe, p);
        }
    }
    // reduktor dozowania: walec z filtrem i pokrętłem
    let mt = meter();
    m.add(&Piece::cylinder(mt, Vec3::Z, 0.06, 0.2, 14), steel, p);
    m.add(&Piece::cylinder(mt + Vec3::Y * 0.07, Vec3::Y, 0.03, 0.05, 10), dark, p);
    // zawory kierujące z siłownikami i kablami
    for h in 0..2 {
        let v = dir_valve(h);
        m.add(&Piece::sphere(v, 0.05, 10), steel, p);
        bx(m, v + Vec3::new(0.0, 0.07, -0.07), Vec3::new(0.08, 0.08, 0.08), dark, p);
        bx(m, v + Vec3::new(0.0, 0.07, -0.12), Vec3::new(0.06, 0.02, 0.004), if h == 0 { Mat::new(0x22c55e, 0.3) } else { Mat::new(0x3b82f6, 0.3) }, p);
    }
    // dysze: krótki króciec w dół i płaska tarcza rozpraszająca w stropie, obejmy co ok. 1 m
    for h in 0..2 {
        for q in nozzles(h) {
            tube(m, &[Vec3::new(q.x, PIPE_Y, PIPE_Z), q + Vec3::Y * 0.02], 0.012, pipe, p);
            m.add(&Piece::cylinder(q, Vec3::Y, 0.045, 0.02, 14), steel, p);
        }
        let (a, b) = spans()[h];
        let n = ((b - a) / 1.0) as usize;
        for k in 1..n {
            let x = a + (b - a) * k as f32 / n as f32;
            if h == 1 && x < AFT_HOLD_X.0 {
                continue;
            }
            m.add(&Piece::cylinder(Vec3::new(x, PIPE_Y, PIPE_Z), Vec3::X, 0.03, 0.025, 10), dark, p);
            bx(m, Vec3::new(x, (PIPE_Y + FLOOR) / 2.0, PIPE_Z), Vec3::new(0.02, FLOOR - PIPE_Y, 0.02), dark, p);
        }
    }
    // --- czujniki dymu: dwa obok siebie (dwa niezależne obwody), obudowa z kratką wlotu i diodą
    for (x, _) in detectors() {
        for dx in [-0.16f32, 0.16] {
            let c = Vec3::new(x + dx, DET_Y, DET_Z);
            bx(m, c, Vec3::new(0.24, 0.07, 0.16), Mat::new(0xe5e7eb, 0.3), p);
            for j in 0..4 {
                bx(m, c + Vec3::new(-0.08 + j as f32 * 0.053, -0.037, 0.0), Vec3::new(0.025, 0.004, 0.11), Mat::new(0x6b7280, 0.3), p);
            }
            m.add(&Piece::sphere(c + Vec3::new(0.1, -0.035, 0.06), 0.008, 6), Mat::emit(0x22c55e), p);
            bx(m, c + Vec3::new(0.0, 0.05, 0.0), Vec3::new(0.04, 0.04, 0.04), dark, p);
        }
        tube(m, &[Vec3::new(x - 0.16, DET_Y + 0.07, DET_Z), Vec3::new(x + 0.16, DET_Y + 0.07, DET_Z)], 0.006, black, p);
    }
    // wiązka czujników wzdłuż stropu przedniej i tylnej ładowni
    for (a, b) in [(FWD_HOLD_X.0 + 0.5, FWD_HOLD_X.1), (AFT_HOLD_X.0, BULK_X.1 - 0.3)] {
        tube(m, &[Vec3::new(a, DET_Y + 0.07, DET_Z), Vec3::new(b, DET_Y + 0.07, DET_Z)], 0.006, black, p);
    }
    // --- wentylacja ładowni przedniej: kanał nawiewu z kratkami, zawór odcinający wlotu (przepustnica
    // z siłownikiem), kanał wyciągu przy podłodze z kratkami, wentylator i zawór odcinający wylotu
    let duct = Mat::new(0x9ca3af, 0.35);
    tube(m, &vent_in_path(), 0.05, duct, p);
    tube(m, &vent_out_path(), 0.055, duct, p);
    for k in 0..6 {
        let x = FWD_HOLD_X.0 + 2.0 + k as f32 * 3.3;
        bx(m, Vec3::new(x, VENT_IN.y - 0.05, VENT_Z), Vec3::new(0.22, 0.02, 0.1), Mat::new(0x4b5563, 0.3), p);
        bx(m, Vec3::new(x, HOLD_FLOOR + 0.35, VENT_OUT.z - 0.06), Vec3::new(0.22, 0.1, 0.02), Mat::new(0x4b5563, 0.3), p);
    }
    for (q, ax) in [(VENT_IN, Vec3::X), (VENT_OUT + Vec3::new(0.55, 0.3, 0.0), Vec3::Y)] {
        m.add(&Piece::cylinder(q, ax, 0.13, 0.12, 16), steel, p);
        bx(m, q + Vec3::new(0.0, 0.0, -0.13), Vec3::new(0.1, 0.1, 0.08), dark, p);
    }
    // wentylator wyciągu: obudowa z silnikiem
    let f = VENT_OUT + Vec3::new(0.35, 0.0, 0.0);
    m.add(&Piece::cylinder(f, Vec3::X, 0.15, 0.16, 18), Mat::new(0x64748b, 0.4), p);
    m.add(&Piece::cylinder(f + Vec3::new(0.14, 0.0, 0.0), Vec3::X, 0.09, 0.12, 14), dark, p);
}

/* ---------------- płonący kontener w przekroju ---------------- */

/// Płonący kontener: stanowisko w lewym rzędzie przedniej ładowni (x początku, jak w `FWD_SLOTS`).
pub const CAN_X: f32 = -17.43;
/// Głębokość kontenera LD3 wzdłuż kadłuba, spód i strona przy przejściu między rzędami.
pub const CAN_D: f32 = 1.53;
pub const CAN_Y: f32 = HOLD_FLOOR + 0.02;
pub const CAN_Z: f32 = 0.05;

/// Punkt profilu kontenera (dz – w poprzek od strony przejścia, dy – w górę) w układzie samolotu.
fn can_pt(x: f32, dz: f32, dy: f32) -> Vec3 {
    Vec3::new(x, CAN_Y + dy, CAN_Z + dz * 0.78)
}

/// Bagaż w kontenerze: środek spodu (dx od początku kontenera, dy nad spodem, z), wymiary (x, y, z),
/// kolor i rodzaj (0 – walizka leżąca, 1 – stojąca, 2 – torba, 3 – karton).
pub const BAGS: [([f32; 3], [f32; 3], u32, u8); 16] = [
    // na dnie
    ([0.40, 0.03, 0.36], [0.72, 0.28, 0.50], 0x1e3a8a, 0),
    ([1.12, 0.03, 0.36], [0.70, 0.26, 0.50], 0x7c2d12, 0),
    ([0.40, 0.03, 0.90], [0.74, 0.30, 0.48], 0x166534, 0),
    ([1.12, 0.03, 0.92], [0.68, 0.24, 0.50], 0x475569, 0),
    // druga warstwa – pierwsza walizka to ta, w której tli się bateria
    ([0.40, 0.32, 0.34], [0.70, 0.28, 0.48], 0x2b211c, 0),
    ([1.13, 0.30, 0.36], [0.66, 0.30, 0.46], 0x6b21a8, 0),
    ([0.40, 0.34, 0.90], [0.72, 0.26, 0.50], 0x0f766e, 0),
    ([1.10, 0.28, 0.92], [0.70, 0.32, 0.50], 0x9a3412, 0),
    // przy burcie, nad skosem: walizki stojące
    ([0.40, 0.66, 1.42], [0.44, 0.62, 0.24], 0x0f172a, 1),
    ([1.10, 0.66, 1.42], [0.46, 0.60, 0.25], 0x78350f, 1),
    // trzecia warstwa – nad walizką z baterią zostaje wolne miejsce (tam biją płomienie)
    ([1.10, 0.61, 0.40], [0.68, 0.30, 0.50], 0x334155, 0),
    ([0.40, 0.61, 0.98], [0.72, 0.30, 0.52], 0xbe123c, 0),
    ([1.12, 0.61, 1.00], [0.70, 0.28, 0.50], 0x1d4ed8, 0),
    // na wierzchu
    ([1.12, 0.91, 0.42], [0.50, 0.40, 0.50], 0xb08a5a, 3),
    ([1.12, 0.89, 1.00], [0.60, 0.34, 0.56], 0xa16207, 3),
    ([0.42, 0.91, 1.05], [0.68, 0.26, 0.44], 0x4d7c0f, 2),
];
/// Walizka z tlącą się baterią (indeks w `BAGS`).
pub const BURNING: usize = 4;

/// Środek górnej ściany walizki `i` (stamtąd biją płomienie).
pub fn bag_top(i: usize) -> Vec3 {
    let (c, s, _, _) = BAGS[i];
    Vec3::new(CAN_X + c[0], CAN_Y + c[1] + s[1], c[2])
}

/// Wnętrze kontenera do nakładki: (x od–do, y od–do, z od–do) – prostopadłościan w obrysie.
pub fn can_inside() -> (Vec3, Vec3) {
    (Vec3::new(CAN_X + 0.04, CAN_Y + 0.04, CAN_Z + 0.03), Vec3::new(CAN_X + CAN_D - 0.04, CAN_Y + 1.58, CAN_Z + 1.5))
}

/// Ścianka o grubości `th` wzdłuż kadłuba między x0 i x1, w profilu od `a` do `b` (dz, dy);
/// grubość w stronę `inw` (dz, dy) – do środka kontenera.
fn wall(m: &mut MeshBuilder, x0: f32, x1: f32, a: (f32, f32), b: (f32, f32), th: f32, inw: (f32, f32), mat: Mat, p: u32) {
    let ring = |x: f32| {
        vec![
            can_pt(x, a.0, a.1),
            can_pt(x, b.0, b.1),
            can_pt(x, b.0 + inw.0 * th / 0.78, b.1 + inw.1 * th),
            can_pt(x, a.0 + inw.0 * th / 0.78, a.1 + inw.1 * th),
        ]
    };
    m.add(&Piece::loft(&[ring(x0), ring(x1)], true), mat, p);
}

/// Kontener w przekroju: bez ściany od strony przejścia (tam są drzwi z plandeką) i z bliższą ścianą
/// czołową uciętą ukośnie, żeby było widać bagaż. W środku walizki, torby i kartony; jedna walizka
/// osmalona – w niej tli się bateria litowa (ogień i dym rysuje nakładka).
pub fn build_can(m: &mut MeshBuilder, p: u32) {
    let p = p | crate::model::a350::node::bits(crate::model::a350::node::FIRE_CAN) | crate::geom::F_CARGO;
    let shell = Mat::new(0xb9c0c8, 0.45);
    let inner = Mat::new(0x9aa3ad, 0.3);
    let frame = Mat::metal(0x8b949e, 0.5);
    let cut = Mat::new(0xf97316, 0.2);
    let (x0, x1) = (CAN_X, CAN_X + CAN_D);
    // podstawa (gruba płyta z aluminium), skos, ściana przy burcie i dach
    wall(m, x0, x1, (0.0, 0.0), (1.56, 0.0), 0.035, (0.0, 1.0), frame, p);
    wall(m, x0, x1, (1.56, 0.0), (2.0, 0.65), 0.02, (-0.83, 0.56), inner, p);
    wall(m, x0, x1, (2.0, 0.65), (2.0, 1.63), 0.02, (-1.0, 0.0), inner, p);
    // dach ucięty od strony przejścia (widać przez niego dym zbierający się pod stropem kontenera)
    wall(m, x0, x1, (2.0, 1.63), (0.55, 1.63), 0.02, (0.0, -1.0), shell, p);
    // dalsza ściana czołowa – pełna; bliższa ucięta ukośnie
    let full = [(0.0f32, 0.0f32), (1.56, 0.0), (2.0, 0.65), (2.0, 1.63), (0.0, 1.63)];
    let part = [(1.05f32, 0.0f32), (1.56, 0.0), (2.0, 0.65), (2.0, 1.63), (1.35, 1.63)];
    for (x, d, prof) in [(x0, 0.02, &full[..]), (x1, -0.02, &part[..])] {
        let ring = |xx: f32| prof.iter().map(|&(dz, dy)| can_pt(xx, dz, dy)).collect::<Vec<_>>();
        m.add(&Piece::loft(&[ring(x), ring(x + d)], true), shell, p);
    }
    // krawędzie cięcia (pomarańczowe – jak przekrój) na bliższej ścianie czołowej i na dachu
    m.add(&Piece::tube(can_pt(x1 - 0.01, 1.05, 0.0), can_pt(x1 - 0.01, 1.35, 1.63), 0.012, 6), cut, p);
    m.add(&Piece::tube(can_pt(x0, 0.55, 1.63), can_pt(x1, 0.55, 1.63), 0.012, 6), cut, p);
    // rama: profile wzdłuż krawędzi, słupki przy drzwiach, szyna plandeki u góry
    for &(dz, dy) in &full {
        m.add(&Piece::tube(can_pt(x0, dz, dy), can_pt(x1, dz, dy), 0.022, 8), frame, p);
    }
    for x in [x0 + 0.02, x1 - 0.02] {
        m.add(&Piece::tube(can_pt(x, 0.0, 0.0), can_pt(x, 0.0, 1.63), 0.025, 8), frame, p);
    }
    // plandeka drzwi zwinięta pod dachem przy przejściu, z pasami
    let roll = Mat::new(0x1f4e79, 0.2);
    m.add(&Piece::cylinder(can_pt((x0 + x1) / 2.0, 0.08, 1.52), Vec3::X, 0.06, CAN_D - 0.1, 12), roll, p);
    for dx in [0.35f32, CAN_D - 0.35] {
        m.add(&Piece::cylinder(can_pt(x0 + dx, 0.08, 1.52), Vec3::X, 0.065, 0.04, 12), Mat::new(0xeab308, 0.3), p);
    }
    // bagaż
    for (i, &(c, s, col, kind)) in BAGS.iter().enumerate() {
        let base = Vec3::new(x0 + c[0], CAN_Y + c[1], c[2]);
        let mid = base + Vec3::Y * s[1] / 2.0;
        let mat = Mat::new(col, if kind == 3 { 0.1 } else { 0.35 });
        match kind {
            2 => {
                // torba: walec wzdłuż kadłuba z uchwytami
                let r = s[1].min(s[2]) / 2.0;
                m.add(&Piece::cylinder(base + Vec3::Y * r, Vec3::X, r, s[0], 14), mat, p);
                m.add(&Piece::tube(base + Vec3::new(-0.12, 2.0 * r, 0.0), base + Vec3::new(0.12, 2.0 * r + 0.05, 0.0), 0.01, 5), Mat::new(0x111111, 0.3), p);
            }
            3 => {
                bx(m, mid, Vec3::from_array(s), mat, p);
                bx(m, mid + Vec3::Y * (s[1] / 2.0 + 0.002), Vec3::new(s[0] + 0.004, 0.004, 0.06), Mat::new(0xd6c7a1, 0.2), p); // taśma
            }
            _ => {
                // walizka: skorupa, obwódka zamka, uchwyt, kółka (stojąca – u dołu, leżąca – z boku)
                bx(m, mid, Vec3::from_array(s), mat, p);
                let rim = Mat::new(if i == BURNING { 0x0c0a09 } else { 0x111827 }, 0.3);
                if kind == 1 {
                    bx(m, mid, Vec3::new(s[0] + 0.006, s[1] - 0.04, 0.012), rim, p);
                    m.add(&Piece::tube(mid + Vec3::new(-0.08, s[1] / 2.0, 0.0), mid + Vec3::new(0.08, s[1] / 2.0 + 0.04, 0.0), 0.012, 6), rim, p);
                    for dx in [-s[0] / 2.0 + 0.04, s[0] / 2.0 - 0.04] {
                        m.add(&Piece::cylinder(base + Vec3::new(dx, 0.025, s[2] / 2.0 - 0.04), Vec3::Z, 0.025, 0.02, 8), rim, p);
                    }
                } else {
                    bx(m, mid, Vec3::new(s[0] + 0.006, 0.014, s[2] + 0.006), rim, p);
                    m.add(&Piece::tube(mid + Vec3::new(-0.09, s[1] / 2.0 + 0.004, -s[2] / 2.0 + 0.05), mid + Vec3::new(0.09, s[1] / 2.0 + 0.004, -s[2] / 2.0 + 0.05), 0.012, 6), rim, p);
                }
            }
        }
    }
    // osmalona walizka: rozdarta pokrywa i powerbank w środku
    let b = bag_top(BURNING);
    bx(m, b + Vec3::new(0.05, 0.015, 0.02), Vec3::new(0.16, 0.03, 0.08), Mat::new(0x18181b, 0.4), p);
    bx(m, b + Vec3::new(-0.12, 0.05, -0.1), Vec3::new(0.3, 0.012, 0.2), Mat::new(0x1c1917, 0.4), p);
}
