//! Wnętrze kadłuba A350-1000 (widoczne w przekroju): podłoga kabiny, fotele czterech klas (pierwsza 1-1-1,
//! biznes 1-2-1 w jodełkę, premium 2-4-2, ekonomiczna 3-3-3 – zob. `layout`), schowki, kuchnie i toalety
//! przy drzwiach, odpoczynek załogi, kanał klimatyzacji, przedział awioniki, zbiorniki wody, ładownie
//! z kontenerami LD3, centropłat, wnęka podwozia z belką kilową, grodzie i gródź ogniowa APU, wręgi i podłużnice.
//! Ściany z oknami, schowki, sufit i drzwi od środka mają tekstury z autorskiego moda kabiny (zob. `shell`).

use glam::Vec3;

mod detail;
pub mod layout;
pub mod fire;
pub mod plumbing;
mod shell;
mod structure;

use structure::{keel, structure, SPAR, SPAR_F, SPAR_R};

pub use detail::row_k;

use super::a350::{fus_pt, fus_sec, node, Part};
use crate::geom::{lin, Mat, MeshBuilder, Piece, F_CARGO};

pub const FLOOR: f32 = -1.08;
/// Podłoga ładowni.
pub const HOLD_FLOOR: f32 = -3.05;
/// Ładownie według dokumentacji A350-1000 (x od–do): przednia 20,03 m (24 kontenery LD3), tylna 16,12 m
/// (20 kontenerów), za nią ładownia na bagaż luzem (1,91 m).
pub const FWD_HOLD_X: (f32, f32) = (-27.3, -7.27);
pub const AFT_HOLD_X: (f32, f32) = (4.0, 20.12);
pub const BULK_X: (f32, f32) = (20.12, 22.03);
/// Kontenery LD3: x początku kolejnych stanowisk (po dwa obok siebie), z przegrodami między grupami.
pub const FWD_SLOTS: [f32; 12] = [-27.15, -25.57, -23.99, -22.29, -20.71, -19.13, -17.43, -15.85, -14.27, -12.57, -10.99, -9.41];
pub const AFT_SLOTS: [f32; 10] = [4.1, 5.66, 7.22, 8.78, 10.34, 11.9, 13.46, 15.17, 16.73, 18.29];
/// Drzwi ładowni (prawa burta): środki.
pub const CARGO_DOORS: [f32; 2] = crate::cy::CARGO_X;
/// Zbiorniki pod podłogą za ładownią luzem: ścieki i woda pitna (środki).
pub const WASTE_X: f32 = 22.75;
pub const WATER_X: f32 = 24.45;
/// Krawędź tylnej grodzi ciśnieniowej (kopuła wybrzuszona ku ogonowi).
pub const BULKHEAD_X: f32 = 25.9;
/// Gródź ogniowa APU (przednia ściana przedziału APU).
pub const APU_FW_X: f32 = 33.2;

/// Połowa szerokości wnętrza kadłuba na wysokości `y` w miejscu `x`.
pub fn half_w(x: f32, y: f32) -> f32 {
    let (yc, h, w) = fus_sec(x);
    let k = ((y - yc) / h).abs().min(1.0);
    w * (1.0 - k.powf(2.2)).max(0.0).powf(1.0 / 2.2)
}

fn bx(m: &mut MeshBuilder, c: Vec3, half: Vec3, mat: Mat, part: u32) {
    m.add_all(&Piece::cuboid(c, half), mat, part);
}

/// Kontener LD3: podstawa 1,56 m, góra 2,01 m (skos ku burcie), wysokość 1,63 m, głębokość 1,53 m.
fn container(m: &mut MeshBuilder, x: f32, side: f32, part: u32) {
    let y0 = HOLD_FLOOR + 0.02;
    let z_in = side * 0.05;
    let prof = [(0.0f32, 0.0f32), (1.56, 0.0), (2.0, 0.65), (2.0, 1.63), (0.0, 1.63)];
    let ring = |xx: f32| -> Vec<Vec3> { prof.iter().map(|&(dz, dy)| Vec3::new(xx, y0 + dy, z_in + side * dz * 0.78)).collect() };
    let shell = Piece::loft(&[ring(x), ring(x + 1.53)], true);
    m.add(&shell, Mat::new(0xb9c0c8, 0.45), part | F_CARGO);
}

/// Jak daleko punkt jest od osi przekroju kadłuba w x (1 – na poszyciu, mniej – w środku).
fn skin_s(x: f32, y: f32, z: f32) -> f32 {
    let (yc, h, w) = fus_sec(x);
    ((y - yc) / h).abs().powf(2.2) + (z / w).abs().powf(2.2)
}

/// Wnętrze nigdzie nie wychodzi przez poszycie: punkt za poszyciem dociągnięty do jego wewnętrznej strony
/// (np. pasy podłogi i krawędź grodzi przy zwężeniu ogona).
fn keep_inside(m: &mut MeshBuilder, from: usize) {
    const LIM: f32 = 0.985;
    for v in &mut m.verts[from..] {
        let [x, y, z] = v.pos;
        let s = skin_s(x, y, z);
        if s > LIM {
            let (yc, _, _) = fus_sec(x);
            let k = (LIM / s).powf(1.0 / 2.2);
            v.pos = [x, yc + (y - yc) * k, z * k];
        }
    }
}

pub fn build(m: &mut MeshBuilder) {
    let from = m.verts.len();
    build_parts(m);
    keep_inside(m, from);
    door_cut(m, from);
}

/// Otwory drzwi ładowni (prawa burta): wręgi i podłużnice nie przechodzą przez pole drzwi – trójkąty
/// szkieletu między okładziną a poszyciem w tym polu są usuwane.
fn door_cut(m: &mut MeshBuilder, from: usize) {
    let (cy0, cy1) = crate::cy::CARGO_Y;
    let hw = crate::cy::CARGO_HW - 0.01;
    let from = from as u32;
    let verts = &m.verts;
    let cut = |t: &[u32]| {
        if t.iter().any(|&i| i < from || verts[i as usize].part & F_CARGO != 0) {
            return false;
        }
        let c = t.iter().fold(Vec3::ZERO, |a, &i| a + Vec3::from_array(verts[i as usize].pos)) / 3.0;
        c.z < 0.0
            && c.y > cy0 + 0.01
            && c.y < cy1 - 0.01
            && CARGO_DOORS.iter().any(|d| (c.x - d).abs() < hw)
            && skin_s(c.x, c.y, c.z) > 0.86
    };
    let idx: Vec<u32> = m.idx.chunks(3).filter(|t| !cut(t)).flatten().copied().collect();
    m.idx = idx;
}

/// Wierzchołki od `from` do końca należą do wyposażenia (węzeł `FURNISH`, chowany w zakładce o konstrukcji);
/// te, które mają już własny węzeł (np. maski tlenowe), zostają przy nim.
fn furnish(m: &mut MeshBuilder, from: usize) {
    for v in &mut m.verts[from..] {
        if node::of(v.part) == 0 {
            v.part |= node::bits(node::FURNISH);
        }
    }
}

fn build_parts(m: &mut MeshBuilder) {
    let p = Part::Fuselage.id();
    let floor_m = Mat::new(0x6b7078, 0.2);
    let carpet = Mat::new(0x3b4a63, 0.1);
    let dark = Mat::new(0x4b525b, 0.35);
    let wingbox = Mat::new(0x6b7a6b, 0.35);

    // podłoga kabiny (pasy co 0,5 m – idzie za zwężeniem kadłuba)
    for x in lin(-30.3, BULKHEAD_X - 0.1, 112) {
        let hw = half_w(x, FLOOR) - 0.08;
        bx(m, Vec3::new(x, FLOOR + 0.002, 0.0), Vec3::new(0.26, 0.002, (hw - 0.05).max(0.1)), carpet, p | node::bits(node::FURNISH));
    }
    // wyposażenie (znika w zakładce o konstrukcji): od tego miejsca do szkieletu – zob. `furnish`
    let f0 = m.verts.len();
    // wyłożenie z moda: ściany z oknami, schowki boczne i środkowe, sufit, obramowania drzwi
    shell::build(m, p);
    // kuchnie, toalety, fotele, panele, instalacje, odpoczynek załóg, awionika
    detail::build(m, p);
    furnish(m, f0);
    // ładownie: podłoga i kontenery LD3 (po dwa obok siebie)
    // (płyty co ok. 0,5 m – szerokość idzie za zwężeniem kadłuba, brzegi opierają się na wręgach)
    for (x0, x1) in [FWD_HOLD_X, AFT_HOLD_X] {
        let n = ((x1 - x0) / 0.5).ceil() as usize;
        for k in 0..n {
            let (xa, xb) = (x0 + (x1 - x0) * k as f32 / n as f32, x0 + (x1 - x0) * (k + 1) as f32 / n as f32);
            let w = half_w(xa, HOLD_FLOOR).min(half_w(xb, HOLD_FLOOR)) - 0.08;
            bx(m, Vec3::new((xa + xb) / 2.0, HOLD_FLOOR - 0.03, 0.0), Vec3::new((xb - xa) / 2.0, 0.03, w), floor_m, p);
        }
    }
    // okładzina ładowni: jasne panele po bokach (wręgi i poszycie za nimi), w prawej burcie otwór drzwi
    // z obramowaniem, przez który widać pomost podnośnika
    let f1 = m.verts.len();
    hold_lining(m, p);
    fire::build(m, p);
    // ładownia luzem: płytsza podłoga, siatka od przodu i walizki
    {
        let (x0, x1) = BULK_X;
        let fy = HOLD_FLOOR + 0.3;
        let w = half_w((x0 + x1) / 2.0, fy) - 0.1;
        bx(m, Vec3::new((x0 + x1) / 2.0, fy - 0.03, 0.0), Vec3::new((x1 - x0) / 2.0, 0.03, w), floor_m, p);
        // pod podłogą: belki poprzeczne co ok. 0,5 m i słupki do dna kadłuba
        let beam = Mat::new(0x64748b, 0.4);
        let n = ((x1 - x0) / 0.5).round() as usize;
        for i in 0..=n {
            let x = x0 + 0.08 + (x1 - x0 - 0.16) * i as f32 / n as f32;
            bx(m, Vec3::new(x, fy - 0.1, 0.0), Vec3::new(0.025, 0.04, w), beam, p);
            let (yc, h, wf) = fus_sec(x);
            for z in [-w * 0.6, 0.0, w * 0.6] {
                let kz = (z.abs() / (wf - 0.15)).powf(2.2);
                let yf = yc - (h - 0.15) * (1.0 - kz).max(0.0).powf(1.0 / 2.2);
                if yf < fy - 0.15 {
                    bx(m, Vec3::new(x, (fy - 0.14 + yf) / 2.0, z), Vec3::new(0.02, (fy - 0.14 - yf) / 2.0, 0.02), beam, p);
                    bx(m, Vec3::new(x, yf + 0.015, z), Vec3::new(0.05, 0.015, 0.05), beam, p);
                }
            }
        }
        let net = Mat::new(0x5b6470, 0.2);
        for k in 0..6 {
            let z = -w + 0.1 + k as f32 * (2.0 * w - 0.2) / 5.0;
            bx(m, Vec3::new(x0 + 0.05, (fy + FLOOR) / 2.0, z), Vec3::new(0.01, (FLOOR - fy) / 2.0 - 0.05, 0.01), net, p);
        }
        for k in 0..4 {
            let y = fy + 0.25 + k as f32 * 0.4;
            bx(m, Vec3::new(x0 + 0.05, y, 0.0), Vec3::new(0.01, 0.01, w - 0.1), net, p);
        }
        let bags = [(0.4f32, -0.9f32, 0x475569u32), (0.45, 0.0, 0xb91c1c), (0.4, 0.85, 0x2563eb), (1.2, -0.5, 0x6b7280), (1.25, 0.55, 0x059669), (0.8, 0.3, 0xb45309)];
        for (i, (dx, z, col)) in bags.iter().enumerate() {
            let h = 0.34 + 0.05 * (i % 3) as f32;
            let c = Vec3::new(x0 + dx, fy + h / 2.0 + if i == 5 { 0.4 } else { 0.0 }, *z);
            suitcase(m, c, Vec3::new(0.38, h / 2.0, 0.25), Mat::new(*col, 0.3), p);
        }
        // torby miękkie (walce z uchwytami) i złożony wózek dziecięcy przy siatce
        let duffel = Mat::new(0x3f3f46, 0.15);
        for (dx, z, y) in [(1.55f32, -0.85f32, 0.14f32), (1.6, 0.1, 0.14)] {
            let c = Vec3::new(x0 + dx, fy + y, z);
            m.add(&Piece::cylinder(c, Vec3::Z, 0.14, 0.6, 16), duffel, p);
            for s in [1.0f32, -1.0] {
                m.add(&Piece::cylinder(c + Vec3::Z * s * 0.3, Vec3::Z, 0.141, 0.02, 16), Mat::new(0x18181b, 0.2), p);
            }
            m.add(&Piece::tube(c + Vec3::new(-0.06, 0.13, -0.12), c + Vec3::new(0.0, 0.22, 0.0), 0.012, 6), Mat::new(0x18181b, 0.2), p);
            m.add(&Piece::tube(c + Vec3::new(0.0, 0.22, 0.0), c + Vec3::new(-0.06, 0.13, 0.12), 0.012, 6), Mat::new(0x18181b, 0.2), p);
        }
        {
            let alu = Mat::metal(0xb8bec6, 0.6);
            let c = Vec3::new(x0 + 0.3, fy, 0.95f32.min(w - 0.35));
            for s in [1.0f32, -1.0] {
                m.add(&Piece::tube(c + Vec3::new(0.0, 0.05, s * 0.2), c + Vec3::new(0.85, 0.3, s * 0.2), 0.012, 6), alu, p);
                m.add(&Piece::tube(c + Vec3::new(0.05, 0.3, s * 0.2), c + Vec3::new(0.8, 0.06, s * 0.2), 0.012, 6), alu, p);
                for dx in [0.0f32, 0.85] {
                    m.add(&Piece::cylinder(c + Vec3::new(dx, 0.07, s * 0.24), Vec3::Z, 0.07, 0.04, 12), Mat::new(0x111111, 0.3), p);
                }
            }
            bx(m, c + Vec3::new(0.45, 0.2, 0.0), Vec3::new(0.3, 0.05, 0.19), Mat::new(0x1e3a5f, 0.2), p);
        }
    }
    for x in FWD_SLOTS.iter().chain(AFT_SLOTS.iter()) {
        for s in [-1.0f32, 1.0] {
            // miejsce płonącego kontenera z zakładki o pożarze: tam zastępuje go kontener w przekroju
            let burning = (*x - fire::CAN_X).abs() < 0.01 && s > 0.0;
            container(m, *x, s, if burning { p | node::bits(node::CAN_FULL) } else { p });
        }
    }
    furnish(m, f1);
    // centropłat (zbiornik centralny) z dźwigarami i wnęka podwozia z belką kilową
    bx(m, Vec3::new(-4.3, -2.1, 0.0), Vec3::new(2.4, 0.85, 2.6), wingbox, p | node::bits(node::FURNISH));
    for x in [SPAR_F, SPAR_R] {
        bx(m, Vec3::new(x, -2.1, 0.0), Vec3::new(0.05, 0.9, 2.62), SPAR, p);
    }
    bx(m, Vec3::new(1.4, -1.4, 0.0), Vec3::new(2.6, 0.03, 2.2), dark, p);
    keel(m, p);
    // gródź ciśnieniowa tylna – kopuła wypukła ku ogonowi, krawędź na wręgu w `BULKHEAD_X`
    {
        let r = 3.2f32;
        let yc = fus_sec(BULKHEAD_X).0;
        let tmax = (half_w(BULKHEAD_X, yc) / r).min(0.99).asin();
        let c = Vec3::new(BULKHEAD_X - r * tmax.cos(), yc, 0.0);
        let ts = lin(0.0, 1.0, 14);
        let ps = lin(0.0, std::f32::consts::TAU, 48);
        m.add(&Piece::grid(&ts, &ps, |t, ph| {
            let a = t * tmax;
            c + Vec3::new(r * a.cos(), r * a.sin() * ph.cos(), r * a.sin() * ph.sin())
        }, None), Mat::new(0xeaa2c6, 0.35), p);
    }
    // stożek ogonowy za grodzią: usztywnienia kopuły, okucia usterzenia, przewody
    tail_cone(m, p);
    // gródź ogniowa APU
    {
        let x = APU_FW_X;
        let (yc, _, _) = fus_sec(x);
        let ths = lin(-std::f32::consts::PI, std::f32::consts::PI, 48);
        m.add(&Piece::grid(&lin(0.0, 1.0, 4), &ths, |u, th| {
            let rim = fus_pt(x, th, -0.03);
            Vec3::new(x, yc + (rim.y - yc) * u, rim.z * u)
        }, None), Mat::new(0xa6adb5, 0.6), p);
    }
    // szkielet: wręgi, podłużnice, ramy drzwi i okien, belki podłogi, złącza odcinków
    structure(m, p);
    // maski tlenowe nad fotelami (wypadają przy dekompresji)
    oxygen_masks(m, p);
}

/// Maski tlenowe we wszystkich rzędach z panelami nad fotelami (premium i ekonomiczna; biznes i pierwsza mają
/// maski w obudowach foteli). Jak w prawdziwym samolocie w każdym zespole foteli jest o jedną maskę więcej niż
/// miejsc (dla dziecka na kolanach). Środkowe zespoły – z dna schowka środkowego, zespoły przy burtach – z panelu
/// pod schowkiem bocznym: maski rozchodzą się po długości panelu, więc ta dla fotela od przejścia wisi nieco
/// bliżej burty niż sam fotel. Wszystkie wiszą na wysokości twarzy siedzącego, tuż przed nią.
/// Części: miseczki z workami spadają spod swojego pojemnika (węzeł zależny od wysokości pojemnika), przewody
/// i linki rozwijają się od pojemnika w dół, a otwarte klapki i otwory zostają na miejscu.
fn oxygen_masks(m: &mut MeshBuilder, p: u32) {
    let lids = p | node::bits(node::MASK_LIDS);
    for r in layout::rows().iter().filter(|r| matches!(r.class, layout::Class::Premium | layout::Class::Economy)) {
        let k = detail::row_k(r.x);
        let w = if r.class == layout::Class::Premium { layout::PREM_W } else { layout::ECO_W };
        let zs: Vec<f32> = r.zs.iter().map(|z| z * k).collect();
        let bin_z = 2.41 * half_w(r.x, FLOOR + 1.455) / half_w(0.0, FLOOR + 1.455);
        for (g0, g1) in detail::groups(&zs, w * k) {
            let n = zs.iter().filter(|z| **z >= g0 - 1e-3 && **z <= g1 + 1e-3).count() + 1;
            let centre = g0.abs() < 1.3 && g1.abs() < 1.3;
            if centre && !(layout::centre_bins(r.x) || layout::rest_zone(r.x)) {
                continue;
            }
            // maski rozłożone równo po zespole (o jedną więcej niż foteli); przy burcie – po długości panelu
            let (a, b, kind) = if centre {
                (g0 - 0.05, g1 + 0.05, if layout::rest_zone(r.x) { 2 } else { 0 })
            } else {
                let s = g0.signum();
                (s * (bin_z - 0.36), s * (bin_z + 0.2), 1)
            };
            let hatch = [MASK_BIN_Y, MASK_PSU_Y, MASK_REST_Y][kind];
            let fall = p | node::bits([node::MASKS, node::MASKS_PSU, node::MASKS_REST][kind]);
            let hose = p | node::bits(node::MASK_HOSE[kind]);
            for i in 0..n {
                let z = a + (b - a) * i as f32 / (n - 1) as f32;
                // co druga maska odrobinę dalej do przodu – nie zderzają się, gdy wiszą gęsto
                let x = r.x - 0.1 - if i % 2 == 1 { 0.05 } else { 0.0 };
                mask(m, x, z, hatch, fall, hose);
            }
            // otwarta klapka pojemnika nad całym zespołem: wisi pionowo na zawiasie od strony oparć
            let lid = Vec3::new(r.x + 0.06, FLOOR + hatch - 0.07, (a + b) / 2.0);
            let hw = (b - a).abs() / 2.0 + 0.08;
            m.add_all(&Piece::cuboid(lid, Vec3::new(0.004, 0.07, hw)), Mat::new(0xd6d1c4, 0.35), lids);
            // zatrzask na wolnej krawędzi klapki i zawiasy na górnej
            m.add_all(&Piece::cuboid(lid + Vec3::new(-0.005, -0.065, 0.0), Vec3::new(0.004, 0.006, 0.03)), Mat::new(0x6b7280, 0.4), lids);
            for e in [-1.0f32, 1.0] {
                m.add(&Piece::cylinder(lid + Vec3::new(0.0, 0.07, e * (hw - 0.05)), Vec3::Z, 0.005, 0.05, 8), Mat::new(0x9ca3af, 0.5), lids);
            }
            // otwór pojemnika: ciemne wnętrze w dnie schowka albo panelu
            let open = Vec3::new(r.x - 0.07, FLOOR + hatch - 0.003, (a + b) / 2.0);
            m.add_all(&Piece::cuboid(open, Vec3::new(0.12, 0.002, hw - 0.02)), Mat::new(0x26292e, 0.2), lids);
        }
    }
}

/// Jedna maska wisząca na wysokości `MASK_HANG` (węzeł `fall` przesuwa ją przed opadnięciem w górę, do
/// pojemnika): miseczka na nos i usta otworem do twarzy (pasażer patrzy ku mniejszym x), miękki brzeg, gumka,
/// płaski worek pod spodem; przewód i linka do pojemnika na wysokości `hatch` (węzeł `hose` – rozwijany od góry).
fn mask(m: &mut MeshBuilder, x: f32, z: f32, hatch: f32, fall: u32, hose_p: u32) {
    let mp = fall;
    let yellow = Mat::new(0xf5c518, 0.45);
    let c = Vec3::new(x, FLOOR + MASK_HANG, z);
    let tau = std::f32::consts::TAU;
    // pierścień wokół osi x (lekko owalny – wyższy niż szerszy, jak na nos i usta)
    let ring = |dx: f32, r: f32| -> Vec<Vec3> { (0..16).map(|k| { let a = k as f32 / 16.0 * tau; c + Vec3::new(dx, r * 1.12 * a.sin(), r * a.cos()) }).collect() };
    // miseczka ze ścianką: z zewnątrz od króćca do brzegu, zawinięty miękki brzeg i do środka z powrotem
    let cup = [(-0.072, 0.016), (-0.06, 0.03), (-0.035, 0.046), (0.0, 0.058), (0.028, 0.066), (0.038, 0.066), (0.04, 0.06), (0.03, 0.055), (0.0, 0.048), (-0.03, 0.034), (-0.045, 0.02)];
    m.add(&Piece::loft(&cup.iter().map(|&(dx, r)| ring(dx, r)).collect::<Vec<_>>(), true), yellow, mp);
    // miękka uszczelka na brzegu (jaśniejsza) i dwa zaworki wydechowe z boku miseczki
    let rim = (0..16).map(|k| { let a = k as f32 / 16.0 * tau; c + Vec3::new(0.039, 0.064 * 1.12 * a.sin(), 0.064 * a.cos()) }).collect::<Vec<_>>();
    for w in 0..16 {
        m.add(&Piece::tube(rim[w], rim[(w + 1) % 16], 0.0045, 5), Mat::new(0xfbefb5, 0.4), mp);
    }
    for s in [1.0f32, -1.0] {
        m.add(&Piece::cylinder(c + Vec3::new(-0.018, 0.012, s * 0.051), Vec3::new(0.0, 0.2, s).normalize(), 0.012, 0.006, 10), Mat::new(0xe5e7eb, 0.4), mp);
    }
    // gumka: od boków brzegu pętla do tyłu (za głowę), zwisa luźno
    let band: Vec<Vec3> = (0..=10).map(|k| { let u = k as f32 / 10.0 * std::f32::consts::PI; c + Vec3::new(0.035 + 0.11 * u.sin(), -0.05 * u.sin(), 0.068 * u.cos()) }).collect();
    for w in band.windows(2) {
        m.add(&Piece::tube(w[0], w[1], 0.0025, 4), Mat::new(0x2b2b2b, 0.2), mp);
    }
    // króciec i worek zapasowy: cienki, przezroczysty, zwisa pod miseczką
    let nz = c - Vec3::X * 0.078;
    m.add(&Piece::cylinder(nz, Vec3::X, 0.014, 0.014, 10), Mat::new(0xd1d5db, 0.5), mp);
    let bag: Vec<Vec<Vec3>> = [(0.0, 0.008, 0.012), (0.03, 0.014, 0.038), (0.09, 0.018, 0.05), (0.15, 0.016, 0.048), (0.18, 0.006, 0.03)]
        .iter()
        .map(|&(d, rx, rz)| (0..12).map(|k| { let a = k as f32 / 12.0 * tau; nz + Vec3::new(rx * a.sin(), -0.012 - d, rz * a.cos()) }).collect())
        .collect();
    m.add(&Piece::loft(&bag, true), Mat::new(0xe6eee8, 0.6), mp);
    // przewód tlenowy: z króćca w górę do pojemnika, z zielonym wskaźnikiem przepływu w połowie
    let hose = Mat::new(0xdfe9ee, 0.6);
    let top = Vec3::new(nz.x, FLOOR + hatch, z);
    let bend = nz + Vec3::new(-0.012, 0.03, 0.0);
    m.add(&Piece::tube(nz, bend, 0.005, 6), hose, mp);
    m.add(&Piece::sphere(bend, 0.005, 6), hose, mp);
    m.add(&Piece::tube(bend, Vec3::new(bend.x, top.y, z), 0.004, 6), hose, hose_p);
    // wskaźnik przepływu tuż nad maską (na przewodzie rozwijanym od góry)
    let ind = bend + Vec3::Y * 0.12;
    m.add(&Piece::cylinder(ind, Vec3::Y, 0.008, 0.035, 10), Mat::new(0xe5e7eb, 0.5), hose_p);
    m.add(&Piece::cylinder(ind, Vec3::Y, 0.0085, 0.014, 10), Mat::new(0x22c55e, 0.5), hose_p);
    // linka do zawleczki generatora tlenu: pociągnięcie maski ją wyrywa (czerwona zawleczka przy pojemniku)
    let lan0 = c + Vec3::new(-0.02, 0.06, 0.012);
    let lan1 = Vec3::new(lan0.x, top.y - 0.03, z + 0.02);
    m.add(&Piece::tube(lan0, lan1, 0.0014, 4), Mat::new(0xf1f1ec, 0.3), hose_p);
    // czerwona zawleczka generatora zostaje w pojemniku, przy otworze
    m.add_all(&Piece::cuboid(lan1 + Vec3::new(0.0, 0.012, 0.0), Vec3::new(0.003, 0.012, 0.008)), Mat::new(0xc0262d, 0.4), p_lids(hose_p));
}

/// Maski tlenowe: dno schowka środkowego i panelu nad fotelami przy burcie (nad podłogą), wysokość, na której
/// wiszą po opadnięciu (miseczka na wysokości twarzy siedzącego), i droga opadania (od dna schowka środkowego).
pub const MASK_BIN_Y: f32 = 2.02;
pub const MASK_PSU_Y: f32 = 1.43;
pub const MASK_HANG: f32 = 1.2;
/// Dno schowków w strefie odpoczynku (tam też są maski).
pub const MASK_REST_Y: f32 = detail::REST_BIN_Y;

/// Ta sama część, ale w węźle klapek (stoi na miejscu).
fn p_lids(p: u32) -> u32 {
    (p & !node::bits(0x1ff)) | node::bits(node::MASK_LIDS)
}

/// Walizka na kółkach: korpus z zaokrąglonymi krawędziami (obwódka), suwak wokół, rączka na górze, wysuwany
/// uchwyt, cztery kółka i naroża.
fn suitcase(m: &mut MeshBuilder, c: Vec3, h: Vec3, mat: Mat, p: u32) {
    bx(m, c, h - Vec3::splat(0.015), mat, p);
    bx(m, c, Vec3::new(h.x, h.y - 0.03, h.z - 0.03), mat, p);
    bx(m, c, Vec3::new(h.x - 0.03, h.y, h.z - 0.03), mat, p);
    bx(m, c, Vec3::new(h.x - 0.03, h.y - 0.03, h.z), mat, p);
    let dark = Mat::new(0x111318, 0.3);
    // suwak wokół na wysokości połowy grubości
    bx(m, c, Vec3::new(h.x + 0.004, h.y + 0.004, 0.006), dark, p);
    // rączka na górze i uchwyt teleskopowy z tyłu
    bx(m, c + Vec3::new(0.0, h.y + 0.02, 0.0), Vec3::new(0.08, 0.012, 0.02), dark, p);
    for s in [1.0f32, -1.0] {
        bx(m, c + Vec3::new(-h.x + 0.02, h.y + 0.012, s * 0.1), Vec3::new(0.012, 0.012, 0.012), Mat::metal(0x9ca3af, 0.6), p);
    }
    // kółka w czterech narożnikach spodu
    for sx in [1.0f32, -1.0] {
        for sz in [1.0f32, -1.0] {
            m.add(&Piece::cylinder(c + Vec3::new(sx * (h.x - 0.05), -h.y - 0.02, sz * (h.z - 0.05)), Vec3::Z, 0.022, 0.02, 10), dark, p);
        }
    }
}

/// Okładzina ładowni (przednia, tylna i luzem): panele po obu burtach od podłogi ładowni do podłogi kabiny,
/// tuż przed wręgami; w prawej burcie otwory drzwi ładowni z obramowaniem do poszycia.
fn hold_lining(m: &mut MeshBuilder, p: u32) {
    use super::a350::side_pt;
    const IN: f32 = -0.14;
    let liner = Mat::new(0xd9dcd3, 0.3);
    let trim = Mat::new(0x8d949c, 0.35);
    let (cy0, cy1) = crate::cy::CARGO_Y;
    let hw = crate::cy::CARGO_HW;
    let refine = crate::geom::refine;
    let ys = refine(&[HOLD_FLOOR - 0.06, cy0, cy1, FLOOR - 0.1], 0.2);
    for (x0, x1) in [FWD_HOLD_X, AFT_HOLD_X, BULK_X] {
        let doors: Vec<f32> = CARGO_DOORS.iter().copied().filter(|d| *d > x0 && *d < x1).collect();
        let mut br = vec![x0, x1];
        for d in &doors {
            br.extend([d - hw, d + hw]);
        }
        let xs = refine(&br, 0.5);
        for side in [1.0f32, -1.0] {
            let mz = Vec3::new(1.0, 1.0, side);
            let hole = |x: f32, y: f32| side < 0.0 && y > cy0 && y < cy1 && doors.iter().any(|d| (x - d).abs() < hw);
            let g = Piece::grid(&xs, &ys, |x, y| side_pt(x, y, IN) * mz, Some(&hole));
            m.add(&if side < 0.0 { g.flipped() } else { g }, liner, p);
        }
        // obramowanie otworu: od okładziny do poszycia
        let mz = Vec3::new(1.0, 1.0, -1.0);
        let q = [0.0f32, 1.0];
        for d in &doors {
            let ex = refine(&[d - hw, d + hw], 0.2);
            let ey = refine(&[cy0, cy1], 0.2);
            for y in [cy0, cy1] {
                m.add(&Piece::grid(&ex, &q, |x, k| side_pt(x, y, IN + (0.0 - IN) * k) * mz, None), trim, p);
            }
            for x in [d - hw, d + hw] {
                m.add(&Piece::grid(&ey, &q, |y, k| side_pt(x, y, IN + (0.0 - IN) * k) * mz, None), trim, p);
            }
        }
    }
}

/// Nieszczelna część ogona między grodzią ciśnieniową a przedziałem APU: żebra i pierścień obwodowy kopuły
/// grodzi, mocne wręgi z okuciami pod dźwigary statecznika pionowego i pod oś obrotu oraz śrubę trymera
/// statecznika poziomego, przewody hydrauliczne dwóch układów (zielony i żółty) do siłowników sterów, wiązki
/// kabli i osłonięty przewód paliwa do APU, a na spodzie pomost obsługowy przy luku w stożku.
fn tail_cone(m: &mut MeshBuilder, p: u32) {
    use std::f32::consts::{PI, TAU};
    let metal = Mat::new(0x8b939c, 0.5);
    let heavy = Mat::new(0x5f8f8a, 0.4);
    let fitting = Mat::metal(0xa1a1aa, 0.45);
    // kopuła grodzi: 16 żeber promieniowych od piasty do krawędzi i pierścień obwodowy na wręgu
    {
        let r = 3.2f32;
        let yc = fus_sec(BULKHEAD_X).0;
        let tmax = (half_w(BULKHEAD_X, yc) / r).min(0.99).asin();
        let c = Vec3::new(BULKHEAD_X - r * tmax.cos(), yc, 0.0);
        let on = |a: f32, ph: f32, rr: f32| c + Vec3::new(rr * a.cos(), rr * a.sin() * ph.cos(), rr * a.sin() * ph.sin());
        let ts = lin(0.1, 1.0, 12);
        for i in 0..16 {
            let ph = i as f32 / 16.0 * TAU;
            let rib = Piece::grid(&ts, &[0.0, 1.0], |t, u| on(t * tmax, ph, r + 0.01 + u * 0.09), None);
            m.add(&rib, metal, p);
        }
        m.add(&Piece::cylinder(on(0.0, 0.0, r + 0.02), Vec3::X, 0.36, 0.08, 20), metal, p); // piasta
        let ring = Piece::grid(&lin(0.0, TAU, 64), &[0.0, 1.0], |ph, u| {
            let q = on(tmax, ph, r);
            let rim = fus_pt(BULKHEAD_X, ph, -0.02 - u * 0.2);
            q.lerp(rim, 0.2 + 0.8 * u)
        }, None);
        m.add(&ring, metal, p);
    }
    // mocna wręga (głębsza) w x z okuciami
    let ths_th = lin(-PI, PI, 64);
    let heavy_frame = |m: &mut MeshBuilder, x: f32| {
        let ring = |xx: f32, off: f32| -> Vec<Vec3> { ths_th.iter().map(|&t| fus_pt(xx, t, off)).collect() };
        let rows = vec![ring(x - 0.05, -0.015), ring(x - 0.05, -0.3), ring(x + 0.05, -0.3), ring(x + 0.05, -0.015)];
        m.add(&Piece::loft(&rows, false), heavy, p);
    };
    let (fin, pivot, jack) = super::a350::tail_fittings();
    for x in fin {
        heavy_frame(m, x);
        // okucie pod dźwigar statecznika: stopa na wrędze i dwa ucha sięgające poszycia
        let top = fus_pt(x, 0.0, -0.3);
        m.add_all(&Piece::cuboid(top - Vec3::Y * 0.05, Vec3::new(0.12, 0.06, 0.32)), fitting, p);
        for z in [0.18f32, -0.18] {
            m.add_all(&Piece::cuboid(Vec3::new(x, (top.y + fus_pt(x, 0.0, -0.02).y) / 2.0, z), Vec3::new(0.1, 0.15, 0.025)), fitting, p);
        }
    }
    for c in [pivot, jack] {
        heavy_frame(m, c.x);
    }
    // podpora śruby trymera: belka poprzeczna na wrędze pod nakrętką i okucie przekładni
    {
        let x = jack.x;
        let y = jack.y - 1.75;
        let hw = half_w(x, y) - 0.1;
        m.add_all(&Piece::cuboid(Vec3::new(x, y, 0.0), Vec3::new(0.08, 0.08, hw)), heavy, p);
        m.add_all(&Piece::cuboid(Vec3::new(x + 0.12, y + 0.1, 0.0), Vec3::new(0.06, 0.04, 0.3)), fitting, p);
    }
    // przewody wzdłuż górnej części stożka: hydraulika (zielony z lewej, żółty z prawej) i wiązki kabli
    let run = |m: &mut MeshBuilder, th: f32, off: f32, r: f32, mat: Mat, x1: f32| {
        let xs = lin(BULKHEAD_X - 0.3, x1, 10);
        for w in xs.windows(2) {
            m.add(&Piece::tube(fus_pt(w[0], th, off), fus_pt(w[1], th, off), r, 8), mat, p);
        }
    };
    let x_end = pivot.x.max(jack.x) + 0.4;
    for (s, col) in [(1.0f32, 0x22c55e), (-1.0, 0xeab308)] {
        for (dt, off) in [(0.0f32, 0.0f32), (0.06, 0.03)] {
            run(m, s * (0.62 + dt), -0.2 - off, 0.022, Mat::metal(col, 0.4), x_end); // ciśnienie i powrót
        }
        run(m, s * 0.95, -0.18, 0.045, Mat::new(0x4b5563, 0.5), APU_FW_X - 0.1); // wiązka kabli
    }
    // osłonięty przewód paliwa do APU (rura w rurze) przy spodzie, do grodzi ogniowej
    run(m, PI - 0.55, -0.2, 0.05, Mat::new(0xb45309, 0.4), APU_FW_X - 0.05);
    // pomost obsługowy nad lukiem w spodzie stożka: kratka na poprzeczkach
    {
        let (x0, x1) = (BULKHEAD_X + 0.9, APU_FW_X - 0.4);
        for x in lin(x0, x1, 7) {
            let y = fus_pt(x, PI, -0.45).y;
            let hw = half_w(x, y) - 0.12;
            m.add_all(&Piece::cuboid(Vec3::new(x, y - 0.03, 0.0), Vec3::new(0.025, 0.03, hw.min(0.5))), metal, p);
        }
        let n = 6;
        for i in 0..n {
            let z = -0.42 + i as f32 * 0.84 / (n - 1) as f32;
            let a = Vec3::new(x0, fus_pt(x0, PI, -0.45).y + 0.005, z);
            let b = Vec3::new(x1, fus_pt(x1, PI, -0.45).y + 0.005, z);
            m.add(&Piece::tube(a, b, 0.012, 4), Mat::new(0x6b7280, 0.4), p);
        }
    }
}


#[cfg(test)]
mod tests {
    /// Nic z wnętrza kabiny nie przebija poszycia kadłuba (wcześniej panele nad fotelami, podłoga i gródź
    /// wystawały na zewnątrz).
    #[test]
    fn interior_inside_skin() {
        let mut m = crate::geom::MeshBuilder::default();
        super::build(&mut m);
        let worst = m.verts.iter().map(|v| super::skin_s(v.pos[0], v.pos[1], v.pos[2])).fold(0.0f32, f32::max);
        assert!(worst <= 0.99, "wnętrze wychodzi przez poszycie: {worst}");
    }
}
