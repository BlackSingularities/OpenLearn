//! Wnętrze kadłuba A350-1000 (widoczne w przekroju): podłoga kabiny, fotele czterech klas (pierwsza 1-1-1,
//! biznes 1-2-1 w jodełkę, premium 2-4-2, ekonomiczna 3-3-3 – zob. `layout`), schowki, kuchnie i toalety
//! przy drzwiach, odpoczynek załogi, kanał klimatyzacji, przedział awioniki, zbiorniki wody, ładownie
//! z kontenerami LD3, centropłat, wnęka podwozia z belką kilową, grodzie i gródź ogniowa APU, wręgi i podłużnice.
//! Ściany z oknami, schowki, sufit i drzwi od środka mają tekstury z autorskiego moda kabiny (zob. `shell`).

use glam::Vec3;

mod detail;
pub mod layout;
mod shell;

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

fn build_parts(m: &mut MeshBuilder) {
    let p = Part::Fuselage.id();
    let floor_m = Mat::new(0x6b7078, 0.2);
    let carpet = Mat::new(0x3b4a63, 0.1);
    let dark = Mat::new(0x4b525b, 0.35);
    let wingbox = Mat::new(0x6b7a6b, 0.35);
    let frame = Mat::new(0x7fa8a3, 0.35);
    let stringer = Mat::new(0xb59a52, 0.35);

    // podłoga kabiny (pasy co 0,5 m – idzie za zwężeniem kadłuba)
    for x in lin(-30.3, BULKHEAD_X - 0.1, 112) {
        let hw = half_w(x, FLOOR) - 0.08;
        bx(m, Vec3::new(x, FLOOR - 0.05, 0.0), Vec3::new(0.26, 0.05, hw), floor_m, p);
        bx(m, Vec3::new(x, FLOOR + 0.002, 0.0), Vec3::new(0.26, 0.002, (hw - 0.05).max(0.1)), carpet, p);
    }
    // wyłożenie z moda: ściany z oknami, schowki boczne i środkowe, sufit, obramowania drzwi
    shell::build(m, p);
    // kuchnie, toalety, fotele, panele, instalacje, odpoczynek załóg, awionika
    detail::build(m, p);
    // ładownie: podłoga i kontenery LD3 (po dwa obok siebie)
    for (x0, x1) in [FWD_HOLD_X, AFT_HOLD_X] {
        bx(m, Vec3::new((x0 + x1) / 2.0, HOLD_FLOOR - 0.03, 0.0), Vec3::new((x1 - x0) / 2.0, 0.03, half_w((x0 + x1) / 2.0, HOLD_FLOOR) - 0.05), floor_m, p);
    }
    // okładzina ładowni: jasne panele po bokach (wręgi i poszycie za nimi), w prawej burcie otwór drzwi
    // z obramowaniem, przez który widać pomost podnośnika
    hold_lining(m, p);
    // ładownia luzem: płytsza podłoga, siatka od przodu i walizki
    {
        let (x0, x1) = BULK_X;
        let fy = HOLD_FLOOR + 0.3;
        let w = half_w((x0 + x1) / 2.0, fy) - 0.1;
        bx(m, Vec3::new((x0 + x1) / 2.0, fy - 0.03, 0.0), Vec3::new((x1 - x0) / 2.0, 0.03, w), floor_m, p);
        let net = Mat::new(0x5b6470, 0.2);
        for k in 0..6 {
            let z = -w + 0.1 + k as f32 * (2.0 * w - 0.2) / 5.0;
            bx(m, Vec3::new(x0 + 0.05, (fy + FLOOR) / 2.0, z), Vec3::new(0.01, (FLOOR - fy) / 2.0 - 0.05, 0.01), net, p);
        }
        for k in 0..4 {
            let y = fy + 0.25 + k as f32 * 0.4;
            bx(m, Vec3::new(x0 + 0.05, y, 0.0), Vec3::new(0.01, 0.01, w - 0.1), net, p);
        }
        let bags = [(0.4f32, -0.9f32, 0x1f2937u32), (0.45, 0.0, 0x7f1d1d), (0.4, 0.85, 0x1e3a8a), (1.2, -0.5, 0x374151), (1.25, 0.55, 0x065f46), (0.8, 0.3, 0x78350f)];
        for (i, (dx, z, col)) in bags.iter().enumerate() {
            let h = 0.34 + 0.05 * (i % 3) as f32;
            bx(m, Vec3::new(x0 + dx, fy + h / 2.0 + if i == 5 { 0.4 } else { 0.0 }, *z), Vec3::new(0.38, h / 2.0, 0.25), Mat::new(*col, 0.3), p);
        }
    }
    for x in FWD_SLOTS.iter().chain(AFT_SLOTS.iter()) {
        for s in [-1.0f32, 1.0] {
            container(m, *x, s, p);
        }
    }
    // centropłat (zbiornik centralny) i wnęka podwozia z belką kilową
    bx(m, Vec3::new(-4.3, -2.1, 0.0), Vec3::new(2.4, 0.85, 2.6), wingbox, p);
    bx(m, Vec3::new(1.4, -1.4, 0.0), Vec3::new(2.6, 0.03, 2.2), dark, p);
    bx(m, Vec3::new(1.4, -3.45, 0.0), Vec3::new(2.6, 0.12, 0.14), Mat::new(0xbe7a9a, 0.4), p);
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
        }, None), Mat::new(0xd8b4c8, 0.35), p);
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
    // wręgi co 0,635 m i podłużnice (szkielet kadłuba widoczny w przekroju) – za grodzią ciśnieniową też, aż do
    // przedziału APU
    let ths = lin(-std::f32::consts::PI, std::f32::consts::PI, 64);
    let mut x = super::a350::FRAME0_X;
    while x < APU_FW_X {
        let ring = |xx: f32, off: f32| -> Vec<Vec3> { ths.iter().map(|&t| fus_pt(xx, t, off)).collect() };
        let rows = vec![ring(x - 0.025, -0.015), ring(x - 0.025, -0.13), ring(x + 0.025, -0.13), ring(x + 0.025, -0.015)];
        m.add(&Piece::loft(&rows, false), frame, p);
        x += super::a350::WIN_PITCH;
    }
    for k in 0..36 {
        let t = -std::f32::consts::PI + (k as f32 + 0.5) / 36.0 * std::f32::consts::TAU;
        // w pasie okien podłużnic nie ma (są ramy okien)
        if (t.abs() - std::f32::consts::FRAC_PI_2).abs() < 0.18 {
            continue;
        }
        let xs = lin(-29.8, APU_FW_X, 70);
        m.add(&Piece::grid(&xs, &[t - 0.012, t + 0.012], |xx, tt| fus_pt(xx, tt, -0.05), None), stringer, p);
    }
    // maski tlenowe nad fotelami (wypadają przy dekompresji) – rzędy nad skrzydłem: tylny przedział biznes i premium
    let mp = p | (node::MASKS << 16);
    for r in layout::rows().iter().filter(|r| r.x > -11.0 && r.x < 2.0) {
        for z in r.zs.iter().map(|z| z * detail::row_k(r.x)) {
            // (przy burtach wysuwają się przy opadaniu z dna schowka; wszystkie spadają o tyle samo)
            bx(m, Vec3::new(r.x + 0.1, FLOOR + 1.62, z), Vec3::new(0.05, 0.035, 0.05), Mat::new(0xf2c94c, 0.4), mp);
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
