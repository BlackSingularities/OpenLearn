//! Skrzydło A350 jak w dawnej wersji: część stała z zaokrąglonym noskiem za slotami, sloty na łukowych szynach,
//! nosek opuszczany przy kadłubie, zdejmowany panel górnego poszycia lewego skrzydła i pod nim keson (dźwigary,
//! żebra z otworami odciążającymi, podłużnice, paliwo, przewód i pompy) oraz drobne elementy poszycia
//! (wyładowniki statyczne, włazy rewizyjne, wlot odpowietrzenia, pas do chodzenia, linie łączeń).

use super::{Hinge, Surf, W_ENG, W_SIDE, W_TIP};
use crate::geom::{lin, refine, Mat, MeshBuilder, Piece, F_SHEER};
use glam::Vec3;

/// Krawędź natarcia: górny i dolny brzeg slotów i noska opuszczanego (ułamek cięciwy).
pub const S_SLAT_U: f32 = 0.12;
pub const S_SLAT_L: f32 = 0.04;
pub const S_DROOP_U: f32 = 0.1;
pub const S_DROOP_L: f32 = 0.035;
/// Dźwigar przedni i tylny.
pub const S_FS: f32 = 0.15;
pub const S_RS: f32 = 0.6;
/// Zdjęty panel górnego poszycia lewego skrzydła: cięciwa s0–s1, rozpiętość r0–r1.
pub const HOLE: (f32, f32, f32, f32) = (0.17, 0.58, 4.6, 19.2);
/// Rozpiętość noska opuszczanego i slotów; sześć slotów z wąskimi przerwami.
pub const DROOP: (f32, f32) = (3.4, 9.3);
pub const SLAT_SPAN: (f32, f32) = (11.9, W_TIP - 0.6);

pub fn slats() -> Vec<(f32, f32)> {
    let (a, b) = SLAT_SPAN;
    (0..6).map(|i| (a + (b - a) * i as f32 / 6.0 + if i > 0 { 0.04 } else { 0.0 }, a + (b - a) * (i + 1) as f32 / 6.0 - if i < 5 { 0.04 } else { 0.0 })).collect()
}

const PRIMER: Mat = Mat::new(0x9fb38c, 0.35);
const CAP: Mat = Mat::new(0x86a36b, 0.35);
const STRINGER: Mat = Mat::new(0xb5c99a, 0.35);
const FLOOR: Mat = Mat::new(0x6f8a5c, 0.25);
const FUEL: Mat = Mat { rgb: [0xe0, 0xa8, 0x3c], gloss: 0.8, flags: F_SHEER };
const PIPE: Mat = Mat::metal(0xa4adb7, 0.7);
const SEAM: Mat = Mat::new(0x9aa1a9, 0.2);
const HATCH: Mat = Mat::new(0xc8cdd3, 0.45);
const VENT: Mat = Mat::new(0x3a3f45, 0.3);
const VENT_IN: Mat = Mat::new(0x23272c, 0.2);
const WALK: Mat = Mat::new(0x59606a, 0.3);
const ROD: Mat = Mat::new(0x2e3238, 0.3);

/// Punkt poszycia skrzydła cofnięty w głąb skrzydła o `inset` (ujemne – na zewnątrz).
pub fn wsp(r: f32, s: f32, upper: bool, inset: f32) -> Vec3 {
    let n = Surf::Wing.st(r).n;
    Surf::Wing.pt(r, s, upper) + n * if upper { -inset } else { inset }
}

fn chord(r: f32) -> f32 {
    Surf::Wing.st(r).c
}

/// Podział cięciwy części stałej od `sa` do `se`: gęsto przy nosku, brzegi panelu i dźwigarów dokładnie na liniach.
fn s_list(sa: f32, se: f32) -> Vec<f32> {
    let mut v: Vec<f32> = if sa == 0.0 { (0..14).map(|i| 0.15 * (1.0 - (i as f32 / 14.0 * std::f32::consts::FRAC_PI_2).cos())).collect() } else { refine(&[sa, 0.15], 0.015) };
    v.pop();
    let mut br: Vec<f32> = [0.15, 0.17, 0.3, 0.45, 0.58, 0.6, 0.64, 0.75].into_iter().filter(|&b| b < se - 1e-4).collect();
    br.push(se);
    v.extend(refine(&br, 0.022));
    v
}

/// Stały nosek za slotem: od górnego poszycia (`su`) przez wypukły łuk do dolnego (`sl`).
fn nose_pts(r: f32, su: f32, sl: f32) -> Vec<Vec3> {
    let c = chord(r);
    let hi = wsp(r, su + 0.003, true, 0.04);
    let lo = wsp(r, sl + 0.003, false, 0.004);
    let mut p = vec![Surf::Wing.pt(r, su, true)];
    for i in 0..=12 {
        let t = i as f32 / 12.0;
        let q = hi.lerp(lo, t);
        p.push(Vec3::new(q.x - (std::f32::consts::PI * t).sin() * 0.02 * c + 0.012, q.y, q.z));
    }
    p.push(Surf::Wing.pt(r, sl, false));
    p
}

/// Przekrój zamknięty części stałej (do zaślepek na końcach odcinków).
fn ring(r: f32, su: f32, sl: f32, se: f32) -> Vec<Vec3> {
    let us = s_list(su, se);
    let ls = s_list(sl, se);
    let mut p: Vec<Vec3> = us.iter().rev().map(|&s| Surf::Wing.pt(r, s, true)).collect();
    if su > 0.0 {
        let n = nose_pts(r, su, sl);
        p.extend(n[1..n.len() - 1].iter().copied());
    }
    p.extend(ls.iter().skip(if sl > 0.0 { 0 } else { 1 }).map(|&s| Surf::Wing.pt(r, s, false)));
    p
}

/// Profil części stałej na odcinku rozpiętości: nosek (0 – pełny profil), koniec (`se`).
#[derive(Clone, Copy, PartialEq)]
pub struct Seg {
    pub r0: f32,
    pub r1: f32,
    pub su: f32,
    pub sl: f32,
    pub se: f32,
}

/// Część stała skrzydła na odcinku: górne i dolne poszycie, nosek za slotem, tylna ścianka.
/// `hole` – w górnym poszyciu otwór zdjętego panelu (lewe skrzydło); zwraca też sam panel.
pub fn body(g: Seg, hole: bool, cap0: bool, cap1: bool) -> (Vec<Piece>, Option<Piece>) {
    let rs = refine(&[g.r0, g.r1], 0.32);
    let us = s_list(g.su, g.se);
    let ls = s_list(g.sl, g.se);
    let (h0, h1, hr0, hr1) = HOLE;
    let in_hole = hole && g.r0 >= hr0 - 1e-4 && g.r1 <= hr1 + 1e-4;
    let skip = move |s: f32, _r: f32| in_hole && s > h0 && s < h1;
    let mut out = vec![
        Piece::grid(&us, &rs, |s, r| Surf::Wing.pt(r, s, true), Some(&skip)),
        Piece::grid(&ls, &rs, |s, r| Surf::Wing.pt(r, s, false), None),
    ];
    if g.su > 0.0 {
        let n = nose_pts(g.r0, g.su, g.sl).len();
        let ks: Vec<f32> = (0..n).map(|k| k as f32).collect();
        out.push(Piece::grid(&ks, &rs, |k, r| nose_pts(r, g.su, g.sl)[k as usize], None));
    }
    if g.se < 0.999 {
        out.push(Piece::grid(&[0.0, 1.0], &rs, |u, r| Surf::Wing.pt(r, g.se, u > 0.5), None));
    }
    for (on, r) in [(cap0, g.r0), (cap1, g.r1)] {
        if on {
            let rg = ring(r, g.su, g.sl, g.se);
            out.push(Piece::loft(&[rg.clone(), rg], true));
        }
    }
    let panel = in_hole.then(|| {
        let ps: Vec<f32> = us.iter().copied().filter(|&s| s >= h0 - 1e-4 && s <= h1 + 1e-4).collect();
        Piece::grid(&ps, &rs, |s, r| Surf::Wing.pt(r, s, true), None)
    });
    (out, panel)
}

/// Przekrój slotu (albo noska): góra od `su` do noska, dół do `sl`, wklęsły tył.
fn slat_ring(r: f32, su: f32, sl: f32) -> Vec<Vec3> {
    let mut p = Vec::new();
    for i in 0..=14 {
        p.push(Surf::Wing.pt(r, su * (1.0 - (i as f32 / 14.0 * std::f32::consts::FRAC_PI_2).sin()), true));
    }
    for i in 1..=8 {
        p.push(Surf::Wing.pt(r, sl * (1.0 - (i as f32 / 8.0 * std::f32::consts::FRAC_PI_2).cos()), false));
    }
    let lo = Surf::Wing.pt(r, sl, false);
    let hi = wsp(r, su, true, 0.035);
    let c = chord(r);
    for i in 1..8 {
        let t = i as f32 / 8.0;
        let q = lo.lerp(hi, t);
        p.push(Vec3::new(q.x - (std::f32::consts::PI * t).sin() * 0.02 * c, q.y, q.z));
    }
    p.push(hi);
    p
}

/// Slot (albo nosek opuszczany) na odcinku a–b.
pub fn slat(a: f32, b: f32, droop: bool) -> Piece {
    let (su, sl) = if droop { (S_DROOP_U, S_DROOP_L) } else { (S_SLAT_U, S_SLAT_L) };
    let rows: Vec<Vec<Vec3>> = refine(&[a + 0.02, b - 0.02], 0.5).iter().map(|&r| slat_ring(r, su, sl)).collect();
    Piece::loft(&rows, true)
}

/// Oś obrotu slotów: daleko za i pod nimi (jak środek łukowej szyny) – obrót wysuwa je do przodu i w dół.
pub fn slat_hinge(mirror: bool) -> Hinge {
    let mz = |v: Vec3| if mirror { v * Vec3::new(1.0, 1.0, -1.0) } else { v };
    let (a, b) = SLAT_SPAN;
    Hinge::new(mz(wsp(a, 0.22, false, -0.5)), mz(wsp(b, 0.22, false, -0.5)), mz(Surf::Wing.pt((a + b) / 2.0, 0.0, true)), Vec3::Y)
}

/// Oś noska opuszczanego: na górnym poszyciu tuż za nim – nosek opada bez szczeliny.
pub fn droop_hinge(mirror: bool) -> Hinge {
    let mz = |v: Vec3| if mirror { v * Vec3::new(1.0, 1.0, -1.0) } else { v };
    let (a, b) = DROOP;
    Hinge::new(mz(wsp(a, S_DROOP_U + 0.004, true, 0.025)), mz(wsp(b, S_DROOP_U + 0.004, true, 0.025)), mz(Surf::Wing.pt((a + b) / 2.0, 0.0, true)), Vec3::Y)
}

/// Szyny slotu: łuki okręgu wokół osi obrotu, od tylnego dolnego narożnika slotu w głąb skrzydła
/// (po wysunięciu wychodzą ze skrzydła jak prawdziwe szyny).
pub fn slat_tracks(a: f32, b: f32) -> Vec<Piece> {
    let h = slat_hinge(false);
    let mut out = Vec::new();
    for f in [0.25, 0.75] {
        let r = a + (b - a) * f;
        let att = wsp(r, S_SLAT_L * 0.55, false, 0.06);
        let th = if r < 15.0 { 0.18 } else { 0.18 - 0.0085 * (r - 15.0) };
        let rad = if r > 26.0 { 0.025 } else { 0.045 };
        let pts: Vec<Vec3> = (0..14).map(|k| h.rot(-th * k as f32 / 13.0).transform_point3(att)).collect();
        for w in pts.windows(2) {
            out.push(Piece::tube(w[0], w[1], rad, 6));
        }
    }
    out
}

/// Punkt wewnątrz kesonu: s wzdłuż cięciwy, t – od dolnego (0) do górnego (1) poszycia.
fn in_box(r: f32, s: f32, t: f32) -> Vec3 {
    wsp(r, s, false, 0.03).lerp(wsp(r, s, true, 0.03), t)
}

/// Keson lewego skrzydła (pod zdjętym panelem): dźwigary z pasami i usztywnieniami, żebra z otworami
/// odciążającymi i półkami, dolne podłużnice, zagruntowane dno, paliwo, przewód paliwa i pompy.
pub fn wing_box(m: &mut MeshBuilder, part: u32) {
    let (r0, r1) = (3.6f32, 20.4f32);
    let rs = refine(&[3.1, W_TIP - 0.4], 0.5);
    for s in [S_FS, S_RS] {
        m.add(&Piece::grid(&[0.0, 1.0], &rs, |u, r| wsp(r, s, u > 0.5, 0.03), None), PRIMER, part);
    }
    // pasy dźwigarów: półki u góry i u dołu ścianki, skierowane do wnętrza kesonu
    for (s, dir) in [(S_FS, 1.0f32), (S_RS, -1.0)] {
        for upper in [true, false] {
            m.add(&Piece::grid(&[0.0, 1.0], &rs, |u, r| wsp(r, s + dir * u * 0.13 / chord(r), upper, 0.03), None), CAP, part);
        }
    }
    let mut ribs = Vec::new();
    let mut r = r0;
    while r < r1 {
        ribs.push(r);
        r += 0.72;
    }
    let (a, b) = (S_FS + 0.004, S_RS - 0.004);
    for &r in &ribs {
        // pionowe usztywnienia ścianek dźwigarów przy każdym żebrze
        for s in [a, b] {
            m.add(&Piece::tube(in_box(r + 0.03, s, 0.0), in_box(r + 0.03, s, 1.0), 0.022, 4), CAP, part);
        }
        // żebro: płyta z czterema owalnymi otworami (pierścień od elipsy do brzegu komórki)
        let cw = (b - a) / 4.0;
        for rr in [r - 0.01, r + 0.01] {
            for k in 0..4 {
                let sc = a + cw * (k as f32 + 0.5);
                let th = lin(0.0, std::f32::consts::TAU, 33);
                let plate = Piece::grid(&th, &[0.0, 0.5, 1.0], |t, u| {
                    let (c, s) = (t.cos(), t.sin());
                    let k = c.abs().max(s.abs());
                    let e = (sc + cw * 0.32 * c, 0.5 + 0.26 * s);
                    let q = (sc + cw * 0.5 * c / k, 0.5 + 0.5 * s / k);
                    in_box(rr, e.0 + (q.0 - e.0) * u, e.1 + (q.1 - e.1) * u)
                }, None);
                m.add(&plate, PRIMER, part);
            }
        }
        // półki żeber u góry i u dołu
        for upper in [true, false] {
            m.add(&Piece::grid(&refine(&[S_FS, S_RS], 0.03), &[r - 0.05, r + 0.05], |s, rr| wsp(rr, s, upper, 0.031), None), CAP, part);
        }
    }
    // wnętrze dolnego poszycia – zagruntowane
    m.add(&Piece::grid(&refine(&[S_FS, S_RS], 0.03), &refine(&[r0 - 0.4, r1 + 0.4], 0.5), |s, r| wsp(r, s, false, 0.026), None), FLOOR, part);
    // podłużnice o przekroju T na dolnym poszyciu: półka przy skórze i ścianka w głąb kesonu
    let sr = refine(&[r0, r1], 0.5);
    for s in [0.2, 0.26, 0.32, 0.38, 0.44, 0.5, 0.555] {
        m.add(&Piece::grid(&[-1.0, 1.0], &sr, |u, r| wsp(r, s + u * 0.025 / chord(r), false, 0.032), None), STRINGER, part);
        m.add(&Piece::grid(&[0.0, 1.0], &sr, |u, r| wsp(r, s, false, 0.032 + u * 0.07), None), STRINGER, part);
    }
    // przewód paliwa wzdłuż tylnego dźwigara do pomp przy silniku i dwie pompy na dnie zbiornika
    let gal: Vec<Vec3> = refine(&[3.2, W_ENG - 1.2], 0.8).iter().map(|&r| in_box(r, S_RS - 0.035, 0.18)).collect();
    for w in gal.windows(2) {
        m.add(&Piece::tube(w[0], w[1], 0.045, 8), PIPE, part);
    }
    for r in [W_ENG - 1.2, W_ENG - 2.0] {
        m.add(&Piece::cylinder(in_box(r, S_RS - 0.06, 0.2), Vec3::Y, 0.11, 0.26, 16), PIPE, part);
    }
    // paliwo: do ok. 58% wysokości kesonu, półprzezroczyste (widać przez nie dno i podłużnice)
    let rows: Vec<Vec<Vec3>> = refine(&[3.1, 23.5], 0.6)
        .iter()
        .map(|&r| {
            let mut p: Vec<Vec3> = (0..9).map(|i| {
                let s = S_FS + 0.01 + (S_RS - S_FS - 0.02) * i as f32 / 8.0;
                wsp(r, s, false, 0.04).lerp(wsp(r, s, true, 0.04), 0.58)
            }).collect();
            p.extend((0..9).map(|i| wsp(r, S_RS - 0.01 - (S_RS - S_FS - 0.02) * i as f32 / 8.0, false, 0.04)));
            p
        })
        .collect();
    m.add(&Piece::loft(&rows, true), FUEL, part);
}

/// Brzeg zdjętego panelu: grubość poszycia (wąska ścianka od skóry w głąb).
pub fn hole_edges() -> Vec<Piece> {
    let (s0, s1, r0, r1) = HOLE;
    let wall = |f: &dyn Fn(f32) -> (f32, f32), n: usize| {
        let us = lin(0.0, 1.0, n + 1);
        Piece::grid(&[0.0, 1.0], &us, |d, u| {
            let (s, r) = f(u);
            wsp(r, s, true, d * 0.035)
        }, None)
    };
    vec![
        wall(&|u| (s0 + (s1 - s0) * u, r0), 24),
        wall(&|u| (s0 + (s1 - s0) * u, r1), 24),
        wall(&|u| (s0, r0 + (r1 - r0) * u), 60),
        wall(&|u| (s1, r0 + (r1 - r0) * u), 60),
    ]
}

/// Pasek na poszyciu wzdłuż ścieżki (s, r): szerokość `w`, uniesiony o `lift`.
fn strip(path: &[(f32, f32)], upper: bool, w: f32, lift: f32) -> Piece {
    let pts: Vec<Vec3> = path.iter().map(|&(s, r)| wsp(r, s, upper, -lift)).collect();
    let n = Surf::Wing.st(path[0].1).n * if upper { 1.0 } else { -1.0 };
    let us: Vec<f32> = (0..pts.len()).map(|i| i as f32).collect();
    Piece::grid(&us, &[-1.0, 1.0], |i, v| {
        let i = i as usize;
        let d = (pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)]).normalize_or(Vec3::X);
        pts[i] + d.cross(n).normalize_or(Vec3::Z) * v * w / 2.0
    }, None)
}

/// Owalna płytka na poszyciu w (r, s): półosie wzdłuż cięciwy `ax` i rozpiętości `az`.
fn oval(r: f32, s: f32, upper: bool, ax: f32, az: f32, lift: f32) -> Piece {
    let c = wsp(r, s, upper, -lift);
    let tx = (Surf::Wing.pt(r, s + 0.02, upper) - Surf::Wing.pt(r, s - 0.02, upper)).normalize();
    let tz = (Surf::Wing.pt(r + 0.1, s, upper) - Surf::Wing.pt(r - 0.1, s, upper)).normalize();
    let th = lin(0.0, std::f32::consts::TAU, 29);
    Piece::grid(&[0.0, 1.0], &th, |u, t| c + (tx * ax * t.cos() + tz * az * t.sin()) * u, None)
}

/// Drobne elementy poszycia obu skrzydeł. `panel` – część węzła zdejmowanego panelu (lewe skrzydło).
pub fn details(m: &mut MeshBuilder, part: u32, panel: u32) {
    // wyładowniki statyczne: cienkie pręciki za krawędzią spływu końcówki i wingletu
    for r in [W_TIP - 0.65, W_TIP - 0.15, W_TIP + 1.6, W_TIP + 2.6, W_TIP + 3.6] {
        let p = Surf::Wing.mid(r, 0.985);
        m.add_sym(&Piece::tube(p - Vec3::X * 0.12, p + Vec3::X * 0.24, 0.009, 5), ROD, part);
    }
    // linie łączeń wzdłuż dźwigarów (granice paneli kesonu), u góry i u dołu
    let rs = refine(&[W_SIDE, W_TIP], 0.4);
    for s in [S_FS, S_RS] {
        for upper in [true, false] {
            let path: Vec<(f32, f32)> = rs.iter().map(|&r| (s, r)).collect();
            m.add_sym(&strip(&path, upper, 0.02, 0.008), SEAM, part);
        }
    }
    // włazy rewizyjne zbiorników: owalne pokrywy w dolnym poszyciu co ok. 1,45 m, przerwa przy pylonie
    let mut r = 4.3f32;
    while r <= 25.0 {
        if (r - W_ENG).abs() >= 1.5 {
            let k = 1.0 - 0.35 * (r / 25.0);
            m.add_sym(&oval(r, 0.37, false, 0.29 * k, 0.185 * k, 0.005), SEAM, part);
            m.add_sym(&oval(r, 0.37, false, 0.25 * k, 0.15 * k, 0.008), HATCH, part);
        }
        r += 1.45;
    }
    // wlot odpowietrzenia zbiornika (NACA) pod końcem skrzydła: ciemne, zwężające się zagłębienie
    m.add_sym(&oval(27.3, 0.43, false, 0.31, 0.08, 0.008), VENT, part);
    m.add_sym(&oval(27.3, 0.47, false, 0.15, 0.05, 0.009), VENT_IN, part);
    // pas do chodzenia: obrys na górze skrzydła przy kadłubie; na lewym skrzydle część leży na zdjętym panelu
    let (s0, s1) = (0.2, 0.56);
    let (h0, h1, hr0, _) = HOLE;
    let edges: Vec<Vec<(f32, f32)>> = vec![
        refine(&[3.5, hr0], 0.25).iter().map(|&r| (s0, r)).collect(),
        refine(&[hr0, 8.6], 0.25).iter().map(|&r| (s0, r)).collect(),
        refine(&[3.5, hr0], 0.25).iter().map(|&r| (s1, r)).collect(),
        refine(&[hr0, 8.6], 0.25).iter().map(|&r| (s1, r)).collect(),
        lin(s0, s1, 12).into_iter().map(|s| (s, 3.5)).collect(),
        lin(s0, s1, 12).into_iter().map(|s| (s, 8.6)).collect(),
    ];
    for e in edges {
        let p = strip(&e, true, 0.05, 0.01);
        let (sm, rm) = e[e.len() / 2];
        let on_panel = sm > h0 && sm < h1 && rm > hr0;
        m.add(&p, WALK, if on_panel { panel } else { part });
        m.add(&p.mirrored_z(), WALK, part);
    }
}
