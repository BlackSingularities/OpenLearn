//! Szkielet kadłuba (widoczny w przekroju, a w zakładce o konstrukcji – bez wyposażenia): wręgi o przekroju
//! dwuteowym co 0,635 m, podłużnice o przekroju omega, wzmocnione ramy drzwi (wręgi krawędziowe i progi),
//! ramy okien, belki podłogi ze słupkami, szyny foteli, dźwigary centropłatu, belka kilowa oraz złącza
//! odcinków kadłuba i szwy płyt poszycia z kompozytu. Kolory jak w tekście zakładki.
//!
//! Wręgi i podłużnice nie przechodzą przez otwory drzwi (pasażerskich po obu burtach, ładowni po prawej).
//! Nic nie sięga głębiej niż 0,13 m od poszycia – za okładziną kabiny i ładowni (0,14 m) szkielet jest schowany.

use glam::Vec3;

use super::{bx, half_w, APU_FW_X, AFT_HOLD_X, BULKHEAD_X, FLOOR, FWD_HOLD_X, HOLD_FLOOR};
use crate::geom::{refine, Mat, MeshBuilder, Piece};
use crate::model::a350::{fus_pt, fus_sec, fus_theta, side_pt, window_xs, DOOR_HW, DOOR_YB, DOOR_YT, FRAME0_X, PAX_DOORS, WIN_PITCH, WIN_Y};

const FRAME: Mat = Mat::new(0x5eead4, 0.35);
const STRINGER: Mat = Mat::new(0xfbbf24, 0.4);
const DOOR: Mat = Mat::new(0xfb923c, 0.4);
const WINDOW: Mat = Mat::new(0x38bdf8, 0.4);
const BEAM: Mat = Mat::new(0xa78bfa, 0.35);
const KEEL: Mat = Mat::new(0xf472b6, 0.4);
pub const SPAR: Mat = Mat::new(0xbef264, 0.35);
const SEAM: Mat = Mat::new(0x3a414c, 0.3);
const TRACK: Mat = Mat::new(0xa9b1ba, 0.6);
const PANEL: Mat = Mat::new(0x6b7078, 0.2);
const FITTING: Mat = Mat::new(0xc2410c, 0.5);
const COVER: Mat = Mat::new(0x8fa07a, 0.35);
const BULK: Mat = Mat::new(0xeaa2c6, 0.35);
/// Wnęka podwozia przedniego pod kokpitem (x od–do) – w spodzie otwór, wręgi go omijają.
const NOSE_BAY: (f32, f32) = (-33.7, -29.4);
/// Wnęka podwozia głównego (x od–do) między tylnym dźwigarem centropłatu a ładownią tylną.
const MAIN_BAY: (f32, f32) = (-0.95, 3.55);

/// Dźwigary centropłatu (przedni i tylny) – ściany kesonu.
pub const SPAR_F: f32 = -6.75;
pub const SPAR_R: f32 = -1.85;
/// Złącza odcinków kadłuba (obwodowe): nos z kokpitem, przód, środek ze skrzydłem, tył, stożek ogonowy.
const JOINTS: [f32; 4] = [-26.9, -12.6, 4.25, 17.0];
/// Odsunięcie wręgu krawędziowego od krawędzi otworu drzwi.
const EDGE: f32 = 0.07;

/// Czy punkt poszycia (x, θ) leży w otworze drzwi; `m` – zapas wokół otworu.
fn opening(x: f32, th: f32, m: f32) -> bool {
    let p = fus_pt(x, th, 0.0);
    let pax = PAX_DOORS.iter().any(|d| (x - d).abs() < DOOR_HW + m) && p.y > DOOR_YB - m && p.y < DOOR_YT + m;
    let (cy0, cy1) = crate::cy::CARGO_Y;
    let cargo = p.z < 0.0 && crate::cy::CARGO_X.iter().any(|d| (x - d).abs() < crate::cy::CARGO_HW + m) && p.y > cy0 - m && p.y < cy1 + m;
    pax || cargo
}

/// Promień krzywizny przekroju (m na radian kąta θ) w punkcie (x, θ).
fn arc_r(x: f32, th: f32) -> f32 {
    let e = 0.01;
    (fus_pt(x, th + e, 0.0) - fus_pt(x, th - e, 0.0)).length() / (2.0 * e)
}

/// Łuki wręgu w x (kąty θ) omijające otwory: granice otworów dokładnie dociągnięte bisekcją.
fn arcs(x: f32, m: f32) -> Vec<Vec<f32>> {
    arcs_by(|th| opening(x, th, m))
}

/// Łuki pierścienia (kąty θ) poza obszarem `inside(θ)`; granice dociągnięte bisekcją.
fn arcs_by(inside: impl Fn(f32) -> bool) -> Vec<Vec<f32>> {
    use std::f32::consts::PI;
    let n = 96;
    let th = |i: usize| -PI + 2.0 * PI * i as f32 / n as f32;
    let edge = |mut a: f32, mut b: f32| {
        // a – poza otworem, b – w otworze
        for _ in 0..20 {
            let c = (a + b) / 2.0;
            if inside(c) { b = c } else { a = c }
        }
        a
    };
    let mut out = Vec::new();
    let mut cur: Vec<f32> = Vec::new();
    for i in 0..=n {
        let t = th(i);
        if inside(t) {
            if !cur.is_empty() {
                cur.push(edge(th(i - 1), t));
                out.push(std::mem::take(&mut cur));
            }
        } else {
            if cur.is_empty() && i > 0 {
                cur.push(edge(t, th(i - 1)));
            }
            cur.push(t);
        }
    }
    if cur.len() > 1 {
        out.push(cur);
    }
    out
}

/// Przekrój zamknięty przeciągnięty wzdłuż łuku wręgu: punkty (przesunięcie w x, odsunięcie od poszycia).
fn sweep_arc(m: &mut MeshBuilder, x: f32, ths: &[f32], prof: &[(f32, f32)], mat: Mat, p: u32) {
    let us: Vec<f32> = (0..prof.len()).map(|i| i as f32).collect();
    m.add(&Piece::grid(ths, &us, |th, u| { let (dx, o) = prof[u as usize]; fus_pt(x + dx, th, o) }, None), mat, p);
}

/// Przekrój przeciągnięty wzdłuż kadłuba: `th(x)` – kąt osi listwy, punkty (przesunięcie po obwodzie w m, odsunięcie).
fn sweep_x(m: &mut MeshBuilder, xs: &[f32], th: impl Fn(f32) -> f32, prof: &[(f32, f32)], mat: Mat, p: u32) {
    let us: Vec<f32> = (0..prof.len()).map(|i| i as f32).collect();
    m.add(&Piece::grid(xs, &us, |x, u| { let (d, o) = prof[u as usize]; let t = th(x); fus_pt(x, t + d / arc_r(x, t), o) }, None), mat, p);
}

/// Odcinki listwy wzdłuż kadłuba pod kątem θ, przerwane w otworach drzwi.
fn runs(th: f32, x0: f32, x1: f32, m: f32) -> Vec<Vec<f32>> {
    let mut br = vec![x0, x1];
    for d in PAX_DOORS {
        br.extend([d - DOOR_HW - m, d + DOOR_HW + m]);
    }
    for d in crate::cy::CARGO_X {
        br.extend([d - crate::cy::CARGO_HW - m, d + crate::cy::CARGO_HW + m]);
    }
    let br: Vec<f32> = br.into_iter().filter(|x| *x >= x0 && *x <= x1).collect();
    let xs = refine(&br, 0.6);
    let mut out: Vec<Vec<f32>> = Vec::new();
    let mut cur: Vec<f32> = Vec::new();
    for w in xs.windows(2) {
        if opening((w[0] + w[1]) / 2.0, th, m - 0.01) {
            if cur.len() > 1 {
                out.push(std::mem::take(&mut cur));
            }
            cur.clear();
        } else {
            if cur.is_empty() {
                cur.push(w[0]);
            }
            cur.push(w[1]);
        }
    }
    if cur.len() > 1 {
        out.push(cur);
    }
    out
}

/// Wręg zwykły – „pływający”: dwuteownik (środnik 12 mm, półka wewnętrzna 50 mm, zewnętrzna 36 mm) stoi nad
/// podłużnicami, a z poszyciem łączą go łączniki (patrz `CLIP_PROF`). Wzmocniony (krawędź drzwi) – pełnej
/// wysokości, grubszy, z szerszą półką.
const FRAME_PROF: [(f32, f32); 13] = [(-0.018, -0.062), (0.018, -0.062), (0.018, -0.07), (0.006, -0.07), (0.006, -0.118), (0.025, -0.118), (0.025, -0.13), (-0.025, -0.13), (-0.025, -0.118), (-0.006, -0.118), (-0.006, -0.07), (-0.018, -0.07), (-0.018, -0.062)];
/// Łącznik wręgu z poszyciem (kątownik: pionowa ścianka przy środniku wręgu i stopka na poszyciu) – po jednym
/// między każdą parą podłużnic.
const CLIP_PROF: [(f32, f32); 7] = [(-0.004, -0.066), (-0.004, -0.012), (0.024, -0.012), (0.024, -0.018), (0.004, -0.018), (0.004, -0.066), (-0.004, -0.066)];
/// Podłużnice (co 10° obwodu) – kąt k-tej.
fn stringer_th(k: usize) -> f32 {
    -std::f32::consts::PI + (k as f32 + 0.5) / 36.0 * std::f32::consts::TAU
}
/// Czy podłużnica pod kątem θ wypada w pasie okien (tam jej nie ma – są ramy okien i belki pasa okien).
fn in_window_belt(th: f32) -> bool {
    (fus_pt(-10.0, th, 0.0).y - WIN_Y).abs() < 0.47
}
const HEAVY_PROF: [(f32, f32); 9] = [(-0.016, -0.02), (0.016, -0.02), (0.016, -0.112), (0.045, -0.112), (0.045, -0.13), (-0.045, -0.13), (-0.045, -0.112), (-0.016, -0.112), (-0.016, -0.02)];

pub fn structure(m: &mut MeshBuilder, p: u32) {
    let edges: Vec<f32> = PAX_DOORS.iter().flat_map(|d| [d - DOOR_HW - EDGE, d + DOOR_HW + EDGE])
        .chain(crate::cy::CARGO_X.iter().flat_map(|d| [d - crate::cy::CARGO_HW - EDGE, d + crate::cy::CARGO_HW + EDGE]))
        .collect();
    // wręgi co 0,635 m – od kokpitu do przedziału APU; przy krawędziach drzwi zastępują je wręgi wzmocnione
    let mut frames = Vec::new();
    let mut x = FRAME0_X;
    while x < APU_FW_X {
        if edges.iter().all(|e| (x - e).abs() > 0.2) {
            frames.push(x);
        }
        x += WIN_PITCH;
    }
    for &x in &frames {
        for a in arcs(x, 0.0) {
            sweep_arc(m, x, &a, &FRAME_PROF, FRAME, p);
        }
        // łączniki wręgu z poszyciem: w każdym polu między podłużnicami, poza otworami drzwi
        for k in 0..36 {
            let t = stringer_th(k) + std::f32::consts::PI / 36.0;
            let d = 0.04 / arc_r(x, t);
            if !opening(x, t - d, 0.03) && !opening(x, t + d, 0.03) {
                sweep_arc(m, x, &[t - d, t + d], &CLIP_PROF, FRAME, p);
            }
        }
    }
    // ramy drzwi: wręgi krawędziowe (pełne pierścienie) i progi nad i pod otworem na całą głębokość szkieletu
    let ring: Vec<f32> = refine(&[-std::f32::consts::PI, std::f32::consts::PI], 0.06);
    for &x in &edges {
        sweep_arc(m, x, &ring, &HEAVY_PROF, DOOR, p);
    }
    let sill = [(-0.045, -0.02), (0.045, -0.02), (0.045, -0.13), (-0.045, -0.13), (-0.045, -0.02)];
    // progi wychodzą o jedno pole wręgów za ramę drzwi – rozkładają siły z narożników otworu na sąsiednie wręgi
    for d in PAX_DOORS {
        let xs = refine(&[d - DOOR_HW - EDGE - WIN_PITCH, d + DOOR_HW + EDGE + WIN_PITCH], 0.15);
        for s in [1.0f32, -1.0] {
            for y in [DOOR_YB - 0.06, DOOR_YT + 0.06] {
                sweep_x(m, &xs, |x| s * fus_theta(x, y), &sill, DOOR, p);
            }
        }
    }
    let (cy0, cy1) = crate::cy::CARGO_Y;
    for d in crate::cy::CARGO_X {
        let xs = refine(&[d - crate::cy::CARGO_HW - EDGE - WIN_PITCH, d + crate::cy::CARGO_HW + EDGE + WIN_PITCH], 0.15);
        for y in [cy0 - 0.06, cy1 + 0.06] {
            sweep_x(m, &xs, |x| -fus_theta(x, y), &sill, DOOR, p);
        }
    }
    // ramy okien: kute obramowanie wokół każdego okna (obie burty) – płaski kołnierz i ścianka otworu
    let (hx, hy) = (0.16f32, 0.235f32);
    let e = 2.0 / 2.8;
    let se = |c: f32| c.signum() * c.abs().powf(e);
    let angs = refine(&[0.0, std::f32::consts::TAU], 0.22);
    for wx in window_xs() {
        for s in [1.0f32, -1.0] {
            let pt = |a: f32, k: f32, o: f32| side_pt(wx + (hx + k) * se(a.cos()), WIN_Y + (hy + k) * se(a.sin()), o) * Vec3::new(1.0, 1.0, s);
            let rows = [(0.02, -0.075), (0.02, -0.025), (0.06, -0.025), (0.06, -0.04)];
            m.add(&Piece::grid(&angs, &[0.0, 1.0, 2.0, 3.0], |a, u| { let (k, o) = rows[u as usize]; pt(a, k, o) }, None), WINDOW, p);
        }
    }
    // podłużnice (przekrój omega) co 10°, przerwane w otworach drzwi; w pasie okien ich nie ma (są ramy okien)
    let hat = [(-0.032, -0.024), (-0.014, -0.024), (-0.009, -0.058), (0.009, -0.058), (0.014, -0.024), (0.032, -0.024)];
    for k in 0..36 {
        let t = stringer_th(k);
        if in_window_belt(t) {
            continue;
        }
        for xs in runs(t, -29.8, APU_FW_X, EDGE) {
            sweep_x(m, &xs, |_| t, &hat, STRINGER, p);
        }
    }
    // poszycie z kompozytu: cztery wielkie płyty na odcinek (góra, dwa boki, spód) – szwy wzdłuż i obwodowe
    // złącza odcinków (nakładki od środka)
    let strip = [(-0.05, -0.017), (0.05, -0.017)];
    for t in [0.78f32, -0.78, 2.36, -2.36] {
        for xs in runs(t, -27.5, 31.0, 0.02) {
            sweep_x(m, &xs, |_| t, &strip, SEAM, p);
        }
    }
    let band = [(-0.09, -0.017), (0.09, -0.017)];
    for x in JOINTS {
        for a in arcs(x, 0.1) {
            sweep_arc(m, x, &a, &band, SEAM, p);
        }
    }
    floor_beams(m, &frames, p);
    nose(m, p);
    window_belt(m, p);
    door_fittings(m, p);
    floor_panels(m, &frames, p);
    wing_box(m, p);
    gear_bay(m, &frames, p);
    hold_floor(m, &frames, p);
    gear_bay_systems(m, p);
}

/// Nos przed pierwszym wręgiem kabiny: wręgi co 0,5 m i podłużnice w dolnej części (pod podłogą kokpitu,
/// wokół przedziału awioniki), z otworem wnęki podwozia przedniego; górę zajmuje kokpit z szybami.
fn nose(m: &mut MeshBuilder, p: u32) {
    let mut x = -34.2;
    let bay = |x: f32, th: f32| x > NOSE_BAY.0 && x < NOSE_BAY.1 && th.abs() > std::f32::consts::PI - 0.32;
    while x < FRAME0_X - 0.2 {
        for a in arcs_by(|th| fus_pt(x, th, 0.0).y > FLOOR - 0.12 || bay(x, th)) {
            sweep_arc(m, x, &a, &FRAME_PROF, FRAME, p);
        }
        x += 0.5;
    }
    let hat = [(-0.032, -0.024), (-0.014, -0.024), (-0.009, -0.058), (0.009, -0.058), (0.014, -0.024), (0.032, -0.024)];
    for k in 0..36 {
        let t = -std::f32::consts::PI + (k as f32 + 0.5) / 36.0 * std::f32::consts::TAU;
        if fus_pt(-31.0, t, 0.0).y > FLOOR - 0.15 {
            continue;
        }
        let xs: Vec<f32> = refine(&[-34.2, FRAME0_X], 0.4);
        // przy otworze wnęki podłużnice dolne zaczynają się za nim
        let xs: Vec<f32> = xs.into_iter().filter(|x| !bay(*x, t) && !(t.abs() > std::f32::consts::PI - 0.32 && *x < NOSE_BAY.1)).collect();
        if xs.len() > 1 {
            sweep_x(m, &xs, |_| t, &hat, STRINGER, p);
        }
    }
    // ściany boczne wnęki przedniej (szczelne – nad nimi jest kokpit pod ciśnieniem) ze strzemionami
    let (_, h, _) = fus_sec(-31.5);
    let yb = fus_sec(-31.5).0 - h;
    for s in [1.0f32, -1.0] {
        bx(m, Vec3::new((NOSE_BAY.0 + NOSE_BAY.1) / 2.0, (yb + FLOOR - 0.3) / 2.0 + 0.1, s * 0.62), Vec3::new((NOSE_BAY.1 - NOSE_BAY.0) / 2.0, (FLOOR - 0.3 - yb) / 2.0 - 0.1, 0.01), BULK, p);
        let mut xx = NOSE_BAY.0 + 0.3;
        while xx < NOSE_BAY.1 {
            bx(m, Vec3::new(xx, (yb + FLOOR - 0.3) / 2.0 + 0.1, s * 0.6), Vec3::new(0.012, (FLOOR - 0.3 - yb) / 2.0 - 0.1, 0.025), BULK, p);
            xx += 0.5;
        }
    }
    bx(m, Vec3::new((NOSE_BAY.0 + NOSE_BAY.1) / 2.0, FLOOR - 0.32, 0.0), Vec3::new((NOSE_BAY.1 - NOSE_BAY.0) / 2.0, 0.012, 0.63), BULK, p);
}

/// Pas okien: belki wzdłuż kadłuba nad i pod rzędem okien (obie burty), przerwane przy drzwiach.
fn window_belt(m: &mut MeshBuilder, p: u32) {
    let ws = window_xs();
    let (x0, x1) = (ws[0] - 0.3, ws[ws.len() - 1] + 0.3);
    let prof = [(-0.025, -0.022), (0.025, -0.022), (0.025, -0.032), (0.004, -0.032), (0.004, -0.07), (-0.004, -0.07), (-0.004, -0.032), (-0.025, -0.032)];
    for y in [WIN_Y - 0.35, WIN_Y + 0.35] {
        for s in [1.0f32, -1.0] {
            let t0 = s * fus_theta(-10.0, y);
            for xs in runs(t0, x0, x1, EDGE + 0.05) {
                sweep_x(m, &xs, |x| s * fus_theta(x, y), &prof, WINDOW, p);
            }
        }
    }
}

/// Okucia drzwi pasażerskich: po sześć zaczepów („stopów”) na każdym wręgu krawędziowym – drzwi pod ciśnieniem
/// opierają się na nich jak korek, więc to wręgi niosą siłę z drzwi.
fn door_fittings(m: &mut MeshBuilder, p: u32) {
    for d in PAX_DOORS {
        for s in [1.0f32, -1.0] {
            for (xe, dir) in [(d - DOOR_HW - EDGE, 1.0f32), (d + DOOR_HW + EDGE, -1.0)] {
                for k in 0..6 {
                    let y = DOOR_YB + 0.18 + k as f32 * (DOOR_YT - DOOR_YB - 0.36) / 5.0;
                    let c = side_pt(xe + dir * 0.05, y, -0.075) * Vec3::new(1.0, 1.0, s);
                    bx(m, c, Vec3::new(0.035, 0.03, 0.03), FITTING, p);
                }
            }
        }
    }
}

/// Płyty podłogi kabiny między wręgami, rozdzielone szczelinami (wzdłuż szyn foteli) – pod wykładziną.
fn floor_panels(m: &mut MeshBuilder, frames: &[f32], p: u32) {
    let mut br = vec![-30.3f32];
    br.extend(frames.iter().copied().filter(|x| *x > -30.2 && *x < BULKHEAD_X - 0.2));
    br.push(BULKHEAD_X - 0.1);
    for w in br.windows(2) {
        let (a, b) = (w[0] + 0.008, w[1] - 0.008);
        let hw = half_w(a, FLOOR).min(half_w(b, FLOOR)) - 0.08;
        let xc = (a + b) / 2.0;
        let hx = (b - a) / 2.0;
        for (z0, z1) in [(-hw, -0.83), (-0.81, 0.81), (0.83, hw)] {
            if z1 - z0 > 0.1 {
                bx(m, Vec3::new(xc, FLOOR - 0.0115, (z0 + z1) / 2.0), Vec3::new(hx, 0.0115, (z1 - z0) / 2.0), PANEL, p);
            }
        }
    }
}

/// Keson centropłatu od środka: pokrycia górne i dolne z podłużnicami, ścianki dźwigarów z żebrami
/// usztywniającymi i żebra (w osi i przy burtach) z otworami odciążającymi. Na zewnątrz – pełna bryła zbiornika.
fn wing_box(m: &mut MeshBuilder, p: u32) {
    let (x0, x1) = (SPAR_F + 0.05, SPAR_R - 0.05);
    let (yb, yt) = (-2.93, -1.27);
    let hz = 2.58;
    let xc = (x0 + x1) / 2.0;
    bx(m, Vec3::new(xc, yt - 0.012, 0.0), Vec3::new((x1 - x0) / 2.0, 0.012, hz), COVER, p);
    bx(m, Vec3::new(xc, yb + 0.012, 0.0), Vec3::new((x1 - x0) / 2.0, 0.012, hz), COVER, p);
    let mut x = x0 + 0.25;
    while x < x1 - 0.1 {
        bx(m, Vec3::new(x, yt - 0.06, 0.0), Vec3::new(0.008, 0.035, hz), SPAR, p);
        bx(m, Vec3::new(x, yb + 0.06, 0.0), Vec3::new(0.008, 0.035, hz), SPAR, p);
        x += 0.4;
    }
    for xs in [SPAR_F + 0.06, SPAR_R - 0.06] {
        let mut z = -hz + 0.25;
        while z < hz {
            bx(m, Vec3::new(xs, (yb + yt) / 2.0, z), Vec3::new(0.02, (yt - yb) / 2.0 - 0.03, 0.008), SPAR, p);
            z += 0.5;
        }
    }
    let xs = refine(&[x0, x1], 0.03);
    let ys = refine(&[yb, yt], 0.03);
    let holes = |x: f32, y: f32| {
        let cy = (yb + yt) / 2.0;
        [x0 + (x1 - x0) * 0.25, x0 + (x1 - x0) * 0.5, x0 + (x1 - x0) * 0.75].iter().any(|hx| ((x - hx) / 0.42).powi(2) + ((y - cy) / 0.5).powi(2) < 1.0)
    };
    for z in [-hz + 0.02, 0.0, hz - 0.02] {
        m.add(&Piece::grid(&xs, &ys, |x, y| Vec3::new(x, y, z), Some(&holes)), SPAR, p);
    }
}

/// Wnęka podwozia głównego: belki stropu (płyty ciśnieniowej nad kołami) i ściana tylna z żebrami.
fn gear_bay(m: &mut MeshBuilder, frames: &[f32], p: u32) {
    for &x in frames.iter().filter(|x| **x > MAIN_BAY.0 + 0.1 && **x < MAIN_BAY.1) {
        bx(m, Vec3::new(x, -1.437, 0.0), Vec3::new(0.025, 0.006, 2.15), BEAM, p);
        bx(m, Vec3::new(x, -1.5, 0.0), Vec3::new(0.004, 0.06, 2.15), BEAM, p);
        bx(m, Vec3::new(x, -1.563, 0.0), Vec3::new(0.022, 0.006, 2.15), BEAM, p);
    }
    let xw = MAIN_BAY.1 + 0.32;
    let (y0, y1) = (-3.35, -1.43);
    bx(m, Vec3::new(xw, (y0 + y1) / 2.0, 0.0), Vec3::new(0.01, (y1 - y0) / 2.0, half_w(xw, -2.4) - 0.15), BULK, p);
    let mut z = -2.0;
    while z <= 2.01 {
        bx(m, Vec3::new(xw - 0.03, (y0 + y1) / 2.0, z), Vec3::new(0.025, (y1 - y0) / 2.0, 0.01), BULK, p);
        z += 0.5;
    }
}

/// Podłoga ładowni: belki poprzeczne pod nią, słupki do spodu kadłuba i tory z rolkami, po których jadą kontenery.
fn hold_floor(m: &mut MeshBuilder, frames: &[f32], p: u32) {
    for (x0, x1) in [FWD_HOLD_X, AFT_HOLD_X] {
        for &x in frames.iter().filter(|x| **x > x0 && **x < x1) {
            let yt = HOLD_FLOOR - 0.065;
            let (yc, h, _) = fus_sec(x);
            let d = (yt - (yc - h) - 0.12).min(0.2);
            if d < 0.08 {
                continue;
            }
            // belka od wręgu do wręgu: końce wchodzą w środnik wręgu (0,1 m od poszycia)
            let hw = half_w(x, yt) - 0.1;
            let hb = half_w(x, yt - d) - 0.1;
            bx(m, Vec3::new(x, yt - 0.006, 0.0), Vec3::new(0.025, 0.006, hw), BEAM, p);
            bx(m, Vec3::new(x, yt - d / 2.0, 0.0), Vec3::new(0.004, d / 2.0, hb), BEAM, p);
            bx(m, Vec3::new(x, yt - d + 0.006, 0.0), Vec3::new(0.022, 0.006, hb), BEAM, p);
            // okucia końców belki: kątowniki przykręcone do wręgu na całej wysokości belki
            for sg in [1.0f32, -1.0] {
                bx(m, Vec3::new(x + 0.012, yt - d / 2.0, sg * (hb + hw) / 2.0), Vec3::new(0.004, d / 2.0, (hw - hb) / 2.0 + 0.05), FITTING, p);
            }
            // pionowe słupki do wręgu w dnie kadłuba: trzy pod każdą belką (środek i dwa przy torach kontenerów)
            let (_, _, w) = fus_sec(x);
            for z in [-0.8f32, 0.0, 0.8] {
                let kz = (z.abs() / (w - 0.1)).powf(2.2);
                let yb = yc - (h - 0.1) * (1.0 - kz).max(0.0).powf(1.0 / 2.2);
                if yb < yt - d - 0.03 {
                    m.add(&Piece::tube(Vec3::new(x, yt - d, z), Vec3::new(x, yb, z), 0.02, 8), BEAM, p);
                    bx(m, Vec3::new(x, yb + 0.02, z), Vec3::new(0.03, 0.02, 0.04), FITTING, p);
                }
            }
        }
        for z in [-1.15f32, -0.45, 0.45, 1.15] {
            bx(m, Vec3::new((x0 + x1) / 2.0, HOLD_FLOOR - 0.004, z), Vec3::new((x1 - x0) / 2.0 - 0.1, 0.006, 0.045), TRACK, p);
            let mut x = x0 + 0.2;
            while x < x1 - 0.15 {
                m.add(&Piece::tube(Vec3::new(x, HOLD_FLOOR + 0.006, z - 0.035), Vec3::new(x, HOLD_FLOOR + 0.006, z + 0.035), 0.016, 6), TRACK, p);
                x += 0.3;
            }
        }
    }
}

/// Belki podłogi (dwuteowniki) na każdym wręgu, słupki podpierające je od spodu przy burtach i szyny foteli.
fn floor_beams(m: &mut MeshBuilder, frames: &[f32], p: u32) {
    let top = FLOOR - 0.025;
    for (i, &x) in frames.iter().enumerate() {
        if x < -30.3 || x > BULKHEAD_X - 0.3 {
            continue;
        }
        // nad kesonem centropłatu belki płytsze
        let over_box = x > SPAR_F - 0.15 && x < SPAR_R + 0.15;
        let d = if over_box { 0.12 } else { 0.18 };
        let hw = half_w(x, top - d) - 0.06;
        if hw < 0.5 {
            continue;
        }
        bx(m, Vec3::new(x, top - 0.006, 0.0), Vec3::new(0.03, 0.006, hw), BEAM, p);
        bx(m, Vec3::new(x, top - d / 2.0, 0.0), Vec3::new(0.004, d / 2.0 - 0.012, hw), BEAM, p);
        bx(m, Vec3::new(x, top - d + 0.006, 0.0), Vec3::new(0.025, 0.006, hw), BEAM, p);
        // okucia końców belki: płyta łącząca belkę ze środnikiem wręgu przy burcie
        for sg in [1.0f32, -1.0] {
            bx(m, Vec3::new(x + 0.012, top - d / 2.0 - 0.03, sg * (hw - 0.04)), Vec3::new(0.004, d / 2.0 + 0.03, 0.07), FITTING, p);
        }
        // słupki przy każdym wręgu – od belki skośnie do wręgu przy burcie (w ładowniach za okładziną); nad
        // kesonem centropłatu i wnęką podwozia belki leżą na nich samych, więc słupków tam nie ma
        let _ = i;
        let free = !over_box && !(x > MAIN_BAY.0 - 0.1 && x < MAIN_BAY.1 + 0.1) && x > -28.5 && x < BULKHEAD_X - 1.5;
        if free {
            for s in [1.0f32, -1.0] {
                let a = Vec3::new(x, top - d, s * (half_w(x, top - d) - 0.09));
                let y1 = -2.35;
                let b = Vec3::new(x, y1, s * (half_w(x, y1) - 0.09));
                m.add(&Piece::tube(a, b, 0.022, 8), BEAM, p);
            }
        }
    }
    // szyny foteli wzdłuż podłogi (pod wykładziną; widać je, gdy wyposażenie jest schowane)
    for z in [0.42f32, 1.22, 2.02] {
        for s in [1.0f32, -1.0] {
            let (x0, x1) = (-26.5, BULKHEAD_X - 1.2);
            let w = half_w((x0 + x1) / 2.0, FLOOR) - 0.2;
            if z < w {
                bx(m, Vec3::new((x0 + x1) / 2.0, FLOOR + 0.0015, s * z), Vec3::new((x1 - x0) / 2.0, 0.0015, 0.018), TRACK, p);
            }
        }
    }
}

/// Belka kilowa wzdłuż spodu wnęki podwozia: dwuteownik z żebrami usztywniającymi.
pub fn keel(m: &mut MeshBuilder, p: u32) {
    let (xc, hx) = (1.4f32, 2.6f32);
    bx(m, Vec3::new(xc, -3.55, 0.0), Vec3::new(hx, 0.025, 0.16), KEEL, p);
    bx(m, Vec3::new(xc, -3.32, 0.0), Vec3::new(hx, 0.21, 0.025), KEEL, p);
    bx(m, Vec3::new(xc, -3.1, 0.0), Vec3::new(hx, 0.02, 0.12), KEEL, p);
    for k in 0..=10 {
        let x = xc - hx + 0.1 + k as f32 * (2.0 * hx - 0.2) / 10.0;
        for s in [1.0f32, -1.0] {
            bx(m, Vec3::new(x, -3.32, s * 0.07), Vec3::new(0.008, 0.2, 0.045), KEEL, p);
        }
    }
}

// ---------------- instalacje we wnękach podwozia (znikają w zakładce o konstrukcji razem z wyposażeniem)

const PIPE: Mat = Mat::metal(0xb9c0c8, 0.7);
const PIPE_TI: Mat = Mat::metal(0x8c939b, 0.6);
const BAND_G: Mat = Mat::new(0x22a35a, 0.4);
const BAND_Y: Mat = Mat::new(0xe0b012, 0.4);
const HARNESS: Mat = Mat::new(0x2a2e35, 0.15);
const HARNESS_L: Mat = Mat::new(0xc9c4b6, 0.25);
const CLAMP: Mat = Mat::new(0x5d646e, 0.4);
const UNIT: Mat = Mat::metal(0xa7afb8, 0.55);
const UNIT_D: Mat = Mat::new(0x3d434b, 0.35);
const BOX: Mat = Mat::new(0x7d8591, 0.35);

/// Przewód po łamanej: odcinki rur i kulki w kolanach (gładkie zgięcia).
fn run(m: &mut MeshBuilder, pts: &[Vec3], r: f32, mat: Mat, p: u32) {
    for w in pts.windows(2) {
        m.add(&Piece::tube(w[0], w[1], r, 8), mat, p);
    }
    for q in &pts[1..pts.len() - 1] {
        m.add(&Piece::sphere(*q, r, 6), mat, p);
    }
}

/// Wiązka przewodów wzdłuż x (od `x0` do `x1`) w rzędzie `zs` na wysokości `y`; obejmy co 0,45 m z wieszakiem
/// do góry (do `hang`) i kolorowe opaski oznaczające układ hydrauliczny.
fn bundle(m: &mut MeshBuilder, x0: f32, x1: f32, y: f32, zs: &[(f32, f32, Mat)], hang: Option<f32>, p: u32) {
    for (k, &(z, r, mat)) in zs.iter().enumerate() {
        m.add(&Piece::tube(Vec3::new(x0, y, z), Vec3::new(x1, y, z), r, 8), mat, p);
        if r < 0.024 {
            let band = if k % 2 == 0 { BAND_G } else { BAND_Y };
            let mut x = x0 + 0.3;
            while x < x1 - 0.1 {
                m.add(&Piece::cylinder(Vec3::new(x, y, z), Vec3::X, r + 0.002, 0.04, 8), band, p);
                x += 1.1;
            }
        }
    }
    let (za, zb) = zs.iter().fold((f32::MAX, f32::MIN), |(a, b), &(z, r, _)| (a.min(z - r), b.max(z + r)));
    let rmax = zs.iter().fold(0.0f32, |a, &(_, r, _)| a.max(r));
    let mut x = x0 + 0.15;
    while x < x1 - 0.05 {
        bx(m, Vec3::new(x, y, (za + zb) / 2.0), Vec3::new(0.012, rmax + 0.008, (zb - za) / 2.0 + 0.01), CLAMP, p);
        if let Some(h) = hang {
            bx(m, Vec3::new(x, (y + h) / 2.0, (za + zb) / 2.0), Vec3::new(0.006, (h - y).abs() / 2.0, 0.015), CLAMP, p);
        }
        x += 0.45;
    }
}

/// Przewody wzdłuż z (poprzecznie) przy ścianie `x`, na wysokościach `ys`, od `z0` do `z1`, z obejmami do ściany.
fn cross(m: &mut MeshBuilder, x: f32, z0: f32, z1: f32, ys: &[(f32, f32, Mat)], wall: f32, p: u32) {
    for &(y, r, mat) in ys {
        m.add(&Piece::tube(Vec3::new(x, y, z0), Vec3::new(x, y, z1), r, 8), mat, p);
    }
    let (ya, yb) = ys.iter().fold((f32::MAX, f32::MIN), |(a, b), &(y, r, _)| (a.min(y - r), b.max(y + r)));
    let mut z = z0 + 0.2;
    while z < z1 - 0.05 {
        bx(m, Vec3::new((x + wall) / 2.0, (ya + yb) / 2.0, z), Vec3::new((x - wall).abs() / 2.0 + 0.01, (yb - ya) / 2.0 + 0.01, 0.01), CLAMP, p);
        z += 0.4;
    }
}

/// Zbiornik hydrauliczny: walec z kopułami na końcach (oś z), wskaźnik poziomu i obejmy do ściany.
fn reservoir(m: &mut MeshBuilder, c: Vec3, r: f32, len: f32, band: Mat, wall: f32, p: u32) {
    m.add(&Piece::cylinder(c, Vec3::Z, r, len, 24), UNIT, p);
    for s in [1.0f32, -1.0] {
        m.add(&Piece::sphere(c + Vec3::Z * s * len / 2.0, r * 0.97, 14), UNIT, p);
        bx(m, Vec3::new((c.x + wall) / 2.0, c.y, c.z + s * len * 0.3), Vec3::new((c.x - wall).abs() / 2.0, 0.015, 0.03), CLAMP, p);
        m.add(&Piece::cylinder(c + Vec3::Z * s * len * 0.3, Vec3::Z, r + 0.006, 0.03, 24), CLAMP, p);
    }
    m.add(&Piece::cylinder(c, Vec3::Z, r + 0.003, 0.06, 24), band, p);
    // wskaźnik poziomu płynu (okienko z podziałką) od strony wnęki
    let face = if wall > c.x { -1.0 } else { 1.0 };
    bx(m, c + Vec3::new(face * r, 0.0, -len * 0.18), Vec3::new(0.01, r * 0.6, 0.03), UNIT_D, p);
    m.add(&Piece::cylinder(c + Vec3::new(0.0, r + 0.03, len * 0.2), Vec3::Y, 0.03, 0.06, 12), UNIT_D, p);
}

/// Akumulator: pionowy walec z kulistymi dnami i manometrem.
fn accumulator(m: &mut MeshBuilder, c: Vec3, r: f32, h: f32, p: u32) {
    m.add(&Piece::cylinder(c, Vec3::Y, r, h, 20), UNIT, p);
    m.add(&Piece::sphere(c + Vec3::Y * h / 2.0, r * 0.97, 12), UNIT, p);
    m.add(&Piece::sphere(c - Vec3::Y * h / 2.0, r * 0.97, 12), UNIT, p);
    m.add(&Piece::cylinder(c + Vec3::Y * (h / 2.0 + r + 0.03), Vec3::Y, 0.03, 0.04, 12), UNIT_D, p);
    m.add(&Piece::cylinder(c + Vec3::new(0.0, h / 2.0 + r + 0.06, 0.0), Vec3::X, 0.035, 0.015, 16), Mat::new(0xf1f1ec, 0.4), p);
}

/// Blok zaworów: korpus z przyłączami i odchodzącymi rurkami, filtry (miseczki od spodu).
fn manifold(m: &mut MeshBuilder, c: Vec3, half: Vec3, filters: usize, wall: f32, p: u32) {
    bx(m, c, half, UNIT, p);
    bx(m, Vec3::new((c.x + wall) / 2.0, c.y, c.z), Vec3::new((c.x - wall).abs() / 2.0, half.y * 0.6, half.z * 0.8), CLAMP, p);
    for k in 0..filters {
        let z = c.z - half.z + (k as f32 + 0.5) * 2.0 * half.z / filters as f32;
        m.add(&Piece::cylinder(Vec3::new(c.x, c.y - half.y - 0.09, z), Vec3::Y, 0.045, 0.18, 16), UNIT, p);
        m.add(&Piece::cylinder(Vec3::new(c.x, c.y - half.y - 0.19, z), Vec3::Y, 0.02, 0.03, 10), UNIT_D, p);
        // rurki z góry bloku do wiązki pod stropem
        m.add(&Piece::tube(Vec3::new(c.x, c.y + half.y, z), Vec3::new(c.x, c.y + half.y + 0.12, z), 0.012, 6), PIPE, p);
    }
    // złącza czujników ciśnienia z kablami
    for s in [1.0f32, -1.0] {
        let q = Vec3::new(c.x - (c.x - wall).signum() * half.x, c.y + half.y * 0.4, c.z + s * half.z * 0.6);
        m.add(&Piece::cylinder(q, Vec3::X, 0.02, 0.05, 10), UNIT_D, p);
    }
}

/// Skrzynka elektryczna z wtyczkami i kablami w dół.
fn junction(m: &mut MeshBuilder, c: Vec3, half: Vec3, wall: f32, p: u32) {
    bx(m, c, half, BOX, p);
    let face = (c.x - wall).signum();
    for k in 0..3 {
        let q = Vec3::new(c.x + face * (half.x + 0.02), c.y - half.y * 0.5, c.z - half.z * 0.6 + k as f32 * half.z * 0.6);
        m.add(&Piece::cylinder(q, Vec3::X, 0.025, 0.04, 12), UNIT_D, p);
        run(m, &[q + Vec3::X * face * 0.02, q + Vec3::new(face * 0.06, -0.1, 0.0), q + Vec3::new(face * 0.06, -0.35, 0.0)], 0.012, HARNESS, p);
    }
}

/// Wnęka podwozia głównego i przedniego od środka: wiązki rur hydraulicznych (układy zielony i żółty – opaski)
/// i kabli pod stropem, przy belce kilowej i na ścianach, zbiorniki, akumulatory, bloki zaworów z filtrami,
/// skrzynki elektryczne i zamki goleni.
pub fn gear_bay_systems(m: &mut MeshBuilder, p: u32) {
    let p = p | crate::model::a350::node::bits(crate::model::a350::node::FURNISH);
    let (bx0, bx1) = MAIN_BAY;
    let (xf, xa) = (bx0 + 0.12, bx1 + 0.2);
    let roof = -1.6;
    // strop: główna wiązka między schowanymi wózkami (nad belką kilową) i dwie wiązki kabli
    bundle(m, xf, xa, roof - 0.03, &[(-0.34, 0.019, PIPE), (-0.27, 0.016, PIPE_TI), (-0.2, 0.022, PIPE), (-0.12, 0.014, PIPE), (-0.05, 0.019, PIPE_TI), (0.03, 0.016, PIPE), (0.1, 0.022, PIPE), (0.18, 0.014, PIPE_TI), (0.26, 0.019, PIPE), (0.33, 0.016, PIPE)], Some(-1.56), p);
    bundle(m, xf, xa, roof - 0.02, &[(-0.6, 0.035, HARNESS), (-0.52, 0.026, HARNESS_L)], Some(-1.56), p);
    bundle(m, xf, xa, roof - 0.02, &[(0.55, 0.035, HARNESS), (0.63, 0.026, HARNESS_L)], Some(-1.56), p);
    // przy belce kilowej: rury po obu stronach środnika
    bundle(m, xf, xa, -3.0, &[(-0.21, 0.018, PIPE), (-0.16, 0.014, PIPE_TI), (0.16, 0.014, PIPE), (0.21, 0.018, PIPE_TI)], None, p);
    // zamki goleni pod stropem: skrzynka z hakiem i siłownikiem awaryjnego otwarcia
    for s in [1.0f32, -1.0] {
        let c = Vec3::new(crate::model::gear::MX, -1.62, s * 1.6);
        bx(m, c, Vec3::new(0.14, 0.06, 0.1), UNIT_D, p);
        bx(m, c + Vec3::new(0.0, -0.1, 0.0), Vec3::new(0.025, 0.05, 0.05), UNIT, p);
        m.add(&Piece::tube(c + Vec3::new(0.14, 0.0, 0.0), c + Vec3::new(0.45, 0.02, 0.0), 0.03, 10), UNIT, p);
        run(m, &[c + Vec3::new(0.45, 0.02, 0.0), c + Vec3::new(0.6, 0.02, -s * 0.2), Vec3::new(0.6 + c.x, roof - 0.03, s * 0.34)], 0.01, PIPE, p);
    }
    // ściana przednia (tylny dźwigar): rury poprzeczne do skrzydeł, skrzynki elektryczne, akumulator hamulców
    let wf = bx0 - 0.02;
    cross(m, xf - 0.02, -2.05, 2.05, &[(-1.75, 0.02, PIPE), (-1.82, 0.018, PIPE_TI), (-1.89, 0.022, PIPE), (-1.96, 0.016, PIPE), (-2.1, 0.03, HARNESS)], wf, p);
    junction(m, Vec3::new(xf + 0.06, -2.45, -0.55), Vec3::new(0.08, 0.16, 0.22), wf, p);
    junction(m, Vec3::new(xf + 0.06, -2.45, 0.55), Vec3::new(0.08, 0.16, 0.22), wf, p);
    accumulator(m, Vec3::new(xf + 0.14, -2.55, 0.0), 0.1, 0.35, p);
    run(m, &[Vec3::new(xf + 0.14, -2.2, 0.0), Vec3::new(xf + 0.14, -2.05, 0.0), Vec3::new(xf, -1.89, 0.0)], 0.012, PIPE, p);
    // ściana tylna: zbiorniki obu układów, akumulatory, bloki zaworów z filtrami, rury w dół do nich
    let wa = bx1 + 0.3;
    cross(m, wa - 0.05, -2.0, 2.0, &[(-1.7, 0.02, PIPE), (-1.77, 0.022, PIPE_TI), (-1.84, 0.018, PIPE), (-1.91, 0.016, PIPE), (-2.85, 0.03, HARNESS), (-2.93, 0.022, HARNESS_L)], wa, p);
    for (s, band) in [(-1.0f32, BAND_G), (1.0, BAND_Y)] {
        reservoir(m, Vec3::new(wa - 0.25, -2.25, s * 1.15), 0.18, 0.75, band, wa, p);
        manifold(m, Vec3::new(wa - 0.12, -2.55, s * 0.45), Vec3::new(0.08, 0.1, 0.22), 2, wa, p);
        accumulator(m, Vec3::new(wa - 0.16, -2.6, s * 1.75), 0.09, 0.3, p);
        // rury: od zbiornika i bloku w górę do rur poprzecznych przy ścianie
        for (z, y0) in [(s * 0.95, -2.1), (s * 1.35, -2.1), (s * 0.35, -2.45), (s * 0.55, -2.45), (s * 1.75, -2.35)] {
            run(m, &[Vec3::new(wa - 0.18, y0, z), Vec3::new(wa - 0.18, -1.98, z), Vec3::new(wa - 0.07, -1.91, z)], 0.011, PIPE, p);
        }
    }

    // wnęka przednia: rury i kable na ścianach (zgięte przy końcach do stropu), blok sterowania skrętem,
    // skrzynka elektryczna, akumulator
    let (nx0, nx1) = NOSE_BAY;
    let nroof = FLOOR - 0.34;
    for s in [1.0f32, -1.0] {
        let z = s * 0.56;
        let zs = |dz: f32| z - s * dz;
        for (k, (y, r, mat)) in [(nroof - 0.08, 0.016, PIPE), (nroof - 0.14, 0.014, PIPE_TI), (nroof - 0.2, 0.018, PIPE), (nroof - 0.3, 0.028, HARNESS), (nroof - 0.37, 0.02, HARNESS_L)].into_iter().enumerate() {
            let dz = k as f32 * 0.0;
            run(m, &[Vec3::new(nx0 + 0.15, nroof - 0.02, zs(0.12 + 0.04 * k as f32)), Vec3::new(nx0 + 0.3, y, zs(dz)), Vec3::new(nx1 - 0.1, y, zs(dz))], r, mat, p);
        }
        let mut x = nx0 + 0.45;
        while x < nx1 - 0.1 {
            bx(m, Vec3::new(x, nroof - 0.22, z + s * 0.02), Vec3::new(0.012, 0.18, 0.012), CLAMP, p);
            x += 0.5;
        }
    }
    manifold(m, Vec3::new(nx1 - 0.6, nroof - 0.55, -0.5), Vec3::new(0.18, 0.08, 0.06), 2, nx1 - 0.6, p);
    junction(m, Vec3::new(nx1 - 0.15, nroof - 0.35, 0.3), Vec3::new(0.06, 0.14, 0.16), nx1, p);
    accumulator(m, Vec3::new(nx1 - 0.2, nroof - 0.45, -0.25), 0.07, 0.24, p);
}
