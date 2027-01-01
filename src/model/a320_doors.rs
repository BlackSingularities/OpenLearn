//! Drzwi i wyjścia awaryjne A320 od środka: otwór w poszyciu z ramą, grubość drzwi, wykładzina z okienkiem,
//! dźwignia otwierania, dźwignia uzbrajania z tabliczką ARMED / DISARMED, uchwyt, pojemnik zjeżdżalni z drążkiem
//! (girt bar) i uchwyty w podłodze; zjeżdżalnie przy drzwiach i za skrzydłami, klapy wyjść nad skrzydłem.
//!
//! Wymiary: drzwi typu C 0,81 × 1,85 m (dokumentacja lotniskowa Airbusa), próg ok. 3,4 m nad płytą;
//! zjeżdżalnie jednotorowe – długość i szerokość przybliżone (zjeżdżalnia schodzi pod kątem ok. 30°).

use std::f32::consts::PI;

use glam::{Mat4, Vec3};

use super::a320::{hinge, node, wing_chord, Part, PlaneState, GROUND, PAINT};
use super::a320_cabin::FLOOR;
use super::a320_skin::{at_height, door_pose, leaf_around, patch, rrect, by_height, DOOR_AFT, DOOR_FWD, EXITS, GAP, WIN_DY};
use crate::geom::{lin, Mat, MeshBuilder, Piece};

/// Stan drzwi i wyjść (laboratoria drzwi): drzwi 1L, 2L, 1R, 2R – otwarcie, dźwignia otwierania, dźwignia
/// uzbrajania, drążek zjeżdżalni w podłodze (0–1); zjeżdżalnie 1L, 2L, 1R, 2R, za lewym i prawym skrzydłem
/// (napełnienie 0–1); wyjścia nad skrzydłem L przednie, L tylne, R przednie, R tylne (klapa, uchwyt).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Doors {
    pub u: [f32; 4],
    pub handle: [f32; 4],
    pub lever: [f32; 4],
    pub girt: [f32; 4],
    pub slide: [f32; 6],
    pub hatch: [f32; 4],
    pub latch: [f32; 4],
}

/// Węzły: dźwignie otwierania, dźwignie uzbrajania, drążki zjeżdżalni (po 4: 1L, 2L, 1R, 2R), zjeżdżalnie (6),
/// klapy wyjść nad skrzydłem (4).
pub const N_HANDLE: u32 = 140;
pub const N_ARMLEV: u32 = 144;
pub const N_GIRT: u32 = 148;
pub const N_SLIDE: u32 = 152;
pub const N_HATCH: u32 = 158;

const DOORS: [(f32, f32, f32, f32, f32); 2] = [DOOR_FWD, DOOR_AFT];

const LINING: Mat = Mat::new(0xc9ccd0, 0.45);
const EDGE: Mat = Mat::new(0xa9aeb4, 0.4);
const JAMB: Mat = Mat::new(0x8d939a, 0.35);
const STEEL: Mat = Mat::metal(0x9ba1a8, 0.55);
const DARK: Mat = Mat::new(0x2b2f35, 0.35);
const SHELL: Mat = Mat::new(0xbfc3c7, 0.35);
const WHITE: Mat = Mat::new(0xf1f1ee, 0.4);
const RED: Mat = Mat::new(0xd8322c, 0.3);
const GREEN: Mat = Mat::new(0x2fa24a, 0.3);
const SLIDE_BED: Mat = Mat::new(0xe9c46a, 0.35);
const SLIDE_TUBE: Mat = Mat::new(0xe0a92a, 0.5);
const LAMP: Mat = Mat::emit(0xfff3cf);

/* ------------------------------------------------------------------ położenia */

/// Wysokość progu drzwi (układ pomiarów).
fn sill() -> f32 {
    DOOR_FWD.1 - DOOR_FWD.3 * 0.5
}

/// Próg drzwi w układzie programu (wysokość).
pub fn sill_y() -> f32 {
    sill() + super::a320::DY
}

/// Punkt na drzwiach lewej burty (x, y w układzie pomiarów), odsunięty o `off` wzdłuż normalnej (− do kabiny).
fn on(x: f32, y: f32, off: f32) -> Vec3 {
    let (p, n) = at_height(x, y);
    p + n * off
}

/// Środek drzwi `k` (0 – przednie, 1 – tylne) na poszyciu lewej burty.
pub fn door_center(k: usize) -> Vec3 {
    let d = DOORS[k % 2];
    at_height(d.0, d.1).0
}

/// Środek wyjścia nad skrzydłem `k` (0 – przednie, 1 – tylne) na lewej burcie.
pub fn exit_center(k: usize) -> Vec3 {
    let e = EXITS[k % 2];
    at_height(e.0, e.1).0
}

/// Punkty drzwi od środka (dla nakładki): dźwignia, dźwignia uzbrajania, okienko, drążek – drzwi 1L zamknięte.
pub fn handle_pivot(k: usize) -> Vec3 {
    let d = DOORS[k % 2];
    on(d.0 + 0.2, d.1, -0.16)
}
pub fn lever_pivot(k: usize) -> Vec3 {
    let d = DOORS[k % 2];
    on(d.0 + 0.25, d.1 + WIN_DY - 0.02, -0.14)
}
pub fn window_in(k: usize) -> Vec3 {
    let d = DOORS[k % 2];
    on(d.0, d.1 + WIN_DY, -0.12)
}
pub fn girt_rest(k: usize) -> Vec3 {
    let d = DOORS[k % 2];
    on(d.0, sill() + 0.10, -0.30)
}
/// Przesunięcie drążka z drzwi do uchwytów w podłodze.
fn girt_off(k: usize) -> Vec3 {
    let g = girt_rest(k);
    Vec3::new(0.0, (FLOOR + 0.035 + super::a320::DY) - g.y, -0.14)
}
pub fn girt_floor(k: usize) -> Vec3 {
    girt_rest(k) + girt_off(k)
}

/// Zjeżdżalnia przy drzwiach `k` (0, 1) albo za skrzydłem (2): początek i koniec na płycie (lewa burta).
pub fn slide_ends(k: usize) -> (Vec3, Vec3) {
    if k < 2 {
        let d = DOORS[k];
        let a = on(d.0, sill() + 0.03, 0.06);
        (a, Vec3::new(a.x + 0.3, GROUND + 0.35, a.z + 5.2))
    } else {
        let a = wing_chord(3.6, 1.0) + Vec3::new(0.05, 0.15, 0.0);
        (a, Vec3::new(a.x + 2.7, GROUND + 0.35, a.z + 1.5))
    }
}
pub fn wing_slide_top() -> Vec3 {
    slide_ends(2).0
}

/// Kierunki zjeżdżalni: w bok (poziomo), wzdłuż (poziomo).
fn slide_axes(a: Vec3, e: Vec3) -> (Vec3, Vec3) {
    let h = Vec3::new(e.x - a.x, 0.0, e.z - a.z).normalize();
    (Vec3::Y.cross(h).normalize(), h)
}

/// Punkt rozwiniętej zjeżdżalni `k` (0 – 1L, 1 – 2L, 2 – 1R, 3 – 2R, 4 – za lewym, 5 – za prawym skrzydłem):
/// `u` od góry (0) do końca na płycie (1), `w` w poprzek (m).
pub fn slide_point(k: usize, u: f32, w: f32) -> Vec3 {
    let (geo, right) = match k {
        0..=3 => (k % 2, k >= 2),
        _ => (2, k == 5),
    };
    let p = slide_left(geo, u, w);
    if right {
        Vec3::new(p.x, p.y, -p.z)
    } else {
        p
    }
}

fn slide_left(k: usize, u: f32, w: f32) -> Vec3 {
    let (a, e) = slide_ends(k);
    let (side, _) = slide_axes(a, e);
    // rampa lekko wklęsła, na końcu płaski odcinek wyhamowania
    let f = if u < 0.85 { u / 0.85 * 0.96 - (u / 0.85 * PI).sin() * 0.08 } else { 0.96 + 0.04 * (u - 0.85) / 0.15 };
    let mut p = a.lerp(e, u);
    p.y = a.y + (e.y - a.y) * f;
    p + side * w
}

/* ------------------------------------------------------------------ budowa */

/// Obrys zaokrąglonego prostokąta o stałej liczbie punktów (do łączenia obrysów w pasy); promień 0 – ostre
/// narożniki.
fn outline(cx: f32, cy: f32, w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    let (hx, hy) = (w * 0.5 - r, h * 0.5 - r);
    let corners = [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];
    let segs = [6usize, 14, 6, 14];
    let mut v = Vec::new();
    for k in 0..4 {
        let a0 = k as f32 * PI * 0.5;
        let (sx, sy) = corners[k];
        let arc: Vec<(f32, f32)> = (0..=6).map(|i| {
            let a = a0 + i as f32 / 6.0 * PI * 0.5;
            (cx + sx * hx + r * a.cos(), cy + sy * hy + r * a.sin())
        }).collect();
        v.extend(&arc);
        let (nx, ny) = corners[(k + 1) % 4];
        let next = (cx + nx * hx + r * (a0 + PI * 0.5).cos(), cy + ny * hy + r * (a0 + PI * 0.5).sin());
        let last = *arc.last().unwrap();
        for j in 1..segs[k] {
            let t = j as f32 / segs[k] as f32;
            v.push((last.0 + (next.0 - last.0) * t, last.1 + (next.1 - last.1) * t));
        }
    }
    v
}

/// Pas między dwoma obrysami na poszyciu lewej burty (odsunięcia wzdłuż normalnej).
fn band(a: &[(f32, f32)], oa: f32, b: &[(f32, f32)], ob: f32) -> Piece {
    let row = |o: &[(f32, f32)], off: f32| o.iter().map(|&(x, y)| on(x, y, off)).collect::<Vec<_>>();
    Piece::loft(&[row(a, oa), row(b, ob)], false)
}

fn box_at(c: Vec3, h: Vec3) -> Vec<Piece> {
    Piece::cuboid(c, h)
}

/// Otwory w poszyciu lewej burty (prostokąty w układzie pomiarów: x od – do, y od – do) – drzwi pasażerskie.
pub fn skin_holes() -> Vec<(f32, f32, f32, f32)> {
    DOORS.iter().map(|d| (d.0 - d.2 * 0.5 - 0.02, d.0 + d.2 * 0.5 + 0.02, d.1 - d.3 * 0.5 - 0.02, d.1 + d.3 * 0.5 + 0.02)).collect()
}

pub fn add(mesh: &mut MeshBuilder) {
    let doors = Part::Doors.id();
    let both = |mesh: &mut MeshBuilder, p: &Piece, m: Mat, l: u32, r: u32| {
        mesh.add(p, m, doors | l);
        mesh.add(&p.mirrored_z(), m, doors | r);
    };
    for (k, d) in DOORS.into_iter().enumerate() {
        let (w, h, r) = (d.2, d.3, d.4);
        // rama otworu: wypełnienie narożników, szczelina, ościeże do wnętrza kabiny
        // ramka z farby zachodzi na brzeg otworu w poszyciu (otwór prostokątny, kadłub przy nosie się zwęża)
        let sharp = outline(d.0, d.1, w + 0.14, h + 0.14, 0.0);
        let round = outline(d.0, d.1, w + 0.04, h + 0.04, r + 0.02);
        let edge = outline(d.0, d.1, w, h, r);
        both(mesh, &band(&sharp, 0.002, &round, 0.002), PAINT, 0, 0);
        both(mesh, &band(&round, 0.002, &edge, 0.002), GAP, 0, 0);
        both(mesh, &band(&edge, 0.0, &edge, -0.10), JAMB, 0, 0);
        // obudowa otworu od środka: płaska ramka wykładziny zakrywa szkielet (ramę otworu, wręgi) wokół drzwi
        let trim = outline(d.0, d.1, w + 0.26, h + 0.2, 0.0);
        both(mesh, &band(&trim, -0.103, &edge, -0.103), LINING, 0, 0);
        // uchwyty drążka zjeżdżalni w podłodze
        let gf = girt_floor(k);
        for dx in [-0.3f32, 0.3] {
            for q in box_at(gf + Vec3::new(dx, -0.01, 0.0), Vec3::new(0.035, 0.025, 0.045)) {
                both(mesh, &q, STEEL, 0, 0);
            }
        }

        // skrzydło drzwi (węzeł drzwi): grubość, wykładzina, okienko, uchwyt, pojemnik zjeżdżalni, tabliczka
        let (nl, nr) = (node::bits(super::a320_skin::N_DOOR + k as u32), node::bits(super::a320_skin::N_DOOR + 2 + k as u32));
        both(mesh, &band(&edge, 0.012, &edge, -0.10), EDGE, nl, nr);
        let c = (d.0, d.1 + WIN_DY);
        both(mesh, &leaf_around((d.0, d.1, w - 0.01, h - 0.01, r), c, (0.20, 0.25, 0.08), -0.10), LINING, nl, nr);
        // okienko: ramka i studzienka aż do szyby w poszyciu drzwi
        let ring = |w: f32, h: f32, r: f32, off: f32| super::a320_window::outline(w, h, r).into_iter().map(|(a, b)| on(c.0 + a, c.1 + b, off)).collect::<Vec<_>>();
        both(mesh, &Piece::loft(&[ring(0.27, 0.32, 0.10, -0.101), ring(0.26, 0.31, 0.10, -0.106), ring(0.216, 0.266, 0.085, -0.106), ring(0.204, 0.246, 0.078, -0.06), ring(0.204, 0.246, 0.078, 0.004)], false), Mat::new(0xd5d3cc, 0.4), nl, nr);
        // uchwyt dla załogi
        let (g0, g1) = (on(d.0 - 0.27, d.1 - 0.2, -0.17), on(d.0 - 0.27, d.1 + 0.2, -0.17));
        both(mesh, &Piece::tube(g0, g1, 0.016, 8), STEEL, nl, nr);
        for g in [g0, g1] {
            both(mesh, &Piece::tube(g, g + (on(d.0, d.1, -0.10) - on(d.0, d.1, -0.17)), 0.012, 6), STEEL, nl, nr);
        }
        // pojemnik zjeżdżalni na dole drzwi
        let bc = on(d.0, sill() + 0.26, -0.20);
        // zaokrąglona obudowa; na górze wskaźnik ciśnienia w butli, która napełnia zjeżdżalnię
        let ring = |dz: f32, e: f32| rrect(0.0, 0.0, 0.68, 0.36, 0.05).into_iter().map(|(a, b)| bc + Vec3::new(a * (1.0 - e / 0.68), b * (1.0 - e / 0.36), dz)).collect::<Vec<_>>();
        both(mesh, &Piece::loft(&[ring(0.10, 0.0), ring(-0.055, 0.0), ring(-0.072, 0.012), ring(-0.080, 0.045)], true), SHELL, nl, nr);
        let g = bc + Vec3::new(0.26, 0.125, -0.080);
        both(mesh, &Piece::cylinder(g, Vec3::Z, 0.024, 0.006, 20), STEEL, nl, nr);
        both(mesh, &Piece::cylinder(g - Vec3::Z * 0.004, Vec3::Z, 0.018, 0.004, 20), GREEN, nl, nr);
        both(mesh, &Piece::tube(g - Vec3::Z * 0.0065, g + Vec3::new(0.010, 0.010, -0.0065), 0.0016, 6), DARK, nl, nr);
        // tabliczka kierunku otwierania nad okienkiem: strzałka w górę i napis
        let c = (d.0, d.1 + WIN_DY + 0.245);
        both(mesh, &patch(&rrect(c.0, c.1, 0.25, 0.085, 0.008), &by_height, -0.104), WHITE, nl, nr);
        // lewa strona tabliczki patrzącego: na lewej burcie ku ogonowi, na prawej ku nosowi
        for (s, n) in [(1.0f32, nl), (-1.0, nr)] {
            let at = |a: f32, b: f32| {
                let p = on(c.0 - s * b, c.1 + a, -0.106);
                Vec3::new(p.x, p.y, p.z * s)
            };
            mesh.add(&crate::glyph::ink("OPEN", 0.042, |a, b| at(a, b + 0.028)), RED, doors | n);
            mesh.add(&Piece::grid(&[-0.030, 0.006], &[-0.007, 0.007], |a, b| at(a, b - 0.088), None), RED, doors | n);
            let tip = [at(0.004, -0.108), at(0.004, -0.068), at(0.032, -0.088)];
            mesh.add(&Piece { pos: tip.to_vec(), idx: vec![0, 1, 2], cols: None }, RED, doors | n);
        }
        for q in box_at(bc + Vec3::new(0.0, 0.05, -0.081), Vec3::new(0.22, 0.035, 0.002)) {
            both(mesh, &q, RED, nl, nr);
        }
        // tabliczka dźwigni uzbrajania: zielone pole DISARMED u góry, czerwone ARMED na dole
        let lp = (d.0 + 0.25, d.1 + WIN_DY - 0.02);
        both(mesh, &patch(&rrect(lp.0, lp.1 + 0.08, 0.075, 0.1, 0.02), &by_height, -0.105), GREEN, nl, nr);
        both(mesh, &patch(&rrect(lp.0, lp.1 - 0.08, 0.075, 0.1, 0.02), &by_height, -0.105), RED, nl, nr);
        // osłona dźwigni otwierania
        both(mesh, &Piece::cylinder(handle_pivot(k), Vec3::Z, 0.045, 0.06, 14), DARK, nl, nr);

        // dźwignia otwierania (w spoczynku w dół, do przodu)
        let p = handle_pivot(k);
        let tip = p + Vec3::new(-0.88, -0.47, 0.0) * 0.40 - Vec3::Z * 0.03;
        let (hl, hr) = (node::bits(N_HANDLE + k as u32), node::bits(N_HANDLE + 2 + k as u32));
        both(mesh, &Piece::tube(p - Vec3::Z * 0.03, tip, 0.02, 8), STEEL, hl, hr);
        both(mesh, &Piece::tube(tip + Vec3::new(0.06, 0.03, 0.0), tip - Vec3::new(0.06, 0.03, 0.0), 0.03, 10), DARK, hl, hr);
        // dźwignia uzbrajania (w spoczynku w górę – DISARMED)
        let a = lever_pivot(k);
        let (ll, lr) = (node::bits(N_ARMLEV + k as u32), node::bits(N_ARMLEV + 2 + k as u32));
        both(mesh, &Piece::tube(a, a + Vec3::Y * 0.12 - Vec3::Z * 0.02, 0.012, 8), STEEL, ll, lr);
        both(mesh, &Piece::sphere(a + Vec3::Y * 0.12 - Vec3::Z * 0.02, 0.022, 8), DARK, ll, lr);
        both(mesh, &Piece::cylinder(a, Vec3::Z, 0.025, 0.03, 10), DARK, ll, lr);
        // drążek zjeżdżalni
        let g = girt_rest(k);
        let (gl, gr) = (node::bits(N_GIRT + k as u32), node::bits(N_GIRT + 2 + k as u32));
        both(mesh, &Piece::tube(g - Vec3::X * 0.36, g + Vec3::X * 0.36, 0.018, 8), STEEL, gl, gr);
    }

    // zjeżdżalnie (rysowane rozwinięte; napełnianie – skala węzła od początku)
    for k in 0..3 {
        let (l, r) = if k < 2 { (N_SLIDE + k as u32, N_SLIDE + 2 + k as u32) } else { (N_SLIDE + 4, N_SLIDE + 5) };
        let at = |u: f32, w: f32| slide_left(k, u, w);
        let us = lin(0.0, 1.0, 18);
        let bed = Piece::grid(&us, &lin(-0.5, 0.5, 4), |u, w| at(u, w), None);
        both(mesh, &bed, SLIDE_BED, node::bits(l), node::bits(r));
        for w in [-0.58f32, 0.58] {
            for i in 0..us.len() - 1 {
                let up = Vec3::Y * 0.12;
                both(mesh, &Piece::tube(at(us[i], w) + up, at(us[i + 1], w) + up, 0.2, 12), SLIDE_TUBE, node::bits(l), node::bits(r));
            }
            for u in [0.12f32, 0.3, 0.48, 0.66, 0.84, 0.98] {
                let s = if w > 0.0 { 0.2 } else { -0.2 };
                let (a, e) = slide_ends(k);
                let side = slide_axes(a, e).0;
                both(mesh, &Piece::sphere(at(u, w) + Vec3::Y * 0.12 + side * s, 0.035, 6), LAMP, node::bits(l), node::bits(r));
            }
        }
        both(mesh, &Piece::tube(at(0.0, -0.72) + Vec3::Y * 0.45, at(0.0, 0.72) + Vec3::Y * 0.45, 0.17, 12), SLIDE_TUBE, node::bits(l), node::bits(r));
        both(mesh, &Piece::tube(at(1.0, -0.72) + Vec3::Y * 0.12, at(1.0, 0.72) + Vec3::Y * 0.12, 0.2, 12), SLIDE_TUBE, node::bits(l), node::bits(r));
    }
}

/* ------------------------------------------------------------------ ruch */

fn hide() -> Mat4 {
    Mat4::from_scale(Vec3::ZERO)
}

/// Zjeżdżalnia `k` (0, 1 – drzwi, 2 – skrzydło) w lewej burcie przy napełnieniu `s`: pakiet przy progu, potem
/// rozwija się w dół i na zewnątrz.
fn slide_pose(k: usize, s: f32) -> Mat4 {
    if s <= 0.002 {
        return hide();
    }
    let (a, e) = slide_ends(k);
    let (side, h) = slide_axes(a, e);
    let b = Mat4::from_cols(side.extend(0.0), h.extend(0.0), Vec3::Y.extend(0.0), glam::Vec4::W);
    let wide = if s < 0.12 { 0.3 + 5.0 * s } else { 1.0 };
    let sc = Mat4::from_scale(Vec3::new(wide.min(1.0), s.max(0.04), s.max(0.04)));
    Mat4::from_translation(a) * b * sc * b.transpose() * Mat4::from_translation(-a)
}

pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    let mirror = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
    let dr = &st.dr;
    for i in 0..4 {
        let (k, right) = (i % 2, i >= 2);
        let side = |m: Mat4| if right { world * mirror * m * mirror } else { world * m };
        let u = if right { dr.u[i] } else { dr.u[i].max(st.door) };
        let dm = door_pose(DOORS[k], u);
        let n = at_height(DOORS[k].0, DOORS[k].1).1;
        // dźwignia otwierania: w górę o ok. 100°; dźwignia uzbrajania: z góry (DISARMED) w dół (ARMED)
        let p = handle_pivot(k);
        out[(N_HANDLE + i as u32) as usize] = side(dm * hinge(p, p + n, -dr.handle[i] * 100f32.to_radians()));
        let a = lever_pivot(k);
        out[(N_ARMLEV + i as u32) as usize] = side(dm * hinge(a, a + n, -dr.lever[i] * 160f32.to_radians()));
        // drążek: w uzbrojonych drzwiach zostaje w podłodze, gdy drzwi się otwierają
        let g = dr.girt[i];
        let gm = if g >= 0.999 { Mat4::from_translation(girt_off(k)) } else { Mat4::from_translation(girt_off(k) * g) * dm };
        out[(N_GIRT + i as u32) as usize] = side(gm);
        out[(N_SLIDE + i as u32) as usize] = side(slide_pose(k, dr.slide[i]));
    }
    out[(N_SLIDE + 4) as usize] = world * slide_pose(2, dr.slide[4]);
    out[(N_SLIDE + 5) as usize] = world * mirror * slide_pose(2, dr.slide[5]) * mirror;
    // klapy wyjść nad skrzydłem: zawias u góry, klapa odchyla się do góry, na zewnątrz
    for i in 0..4 {
        let e = EXITS[i % 2];
        let top = at_height(e.0, e.1 + e.3 * 0.5).0;
        let m = hinge(top, top + Vec3::X, -dr.hatch[i] * 105f32.to_radians());
        out[(N_HATCH + i as u32) as usize] = if i >= 2 { world * mirror * m * mirror } else { world * m };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sill_at_cabin_floor_and_slide_reaches_ground() {
        assert!((sill() - FLOOR).abs() < 0.05);
        let h = sill_y() - GROUND;
        assert!(h > 3.0 && h < 3.7, "próg {h} m nad płytą");
        let (a, e) = slide_ends(0);
        assert!(e.y < GROUND + 0.5 && e.z > a.z + 4.0);
        let angle = ((a.y - e.y) / (e - a).with_y(0.0).length()).atan().to_degrees();
        assert!(angle > 25.0 && angle < 40.0, "kąt zjeżdżalni {angle}°");
    }

    #[test]
    fn girt_bar_goes_to_floor() {
        let f = girt_floor(0);
        assert!((f.y - (FLOOR + 0.035 + super::super::a320::DY)).abs() < 1e-4);
        assert!(f.z < girt_rest(0).z);
    }

    #[test]
    fn outline_has_fixed_size() {
        assert_eq!(outline(0.0, 0.0, 1.0, 2.0, 0.0).len(), outline(0.0, 0.0, 1.0, 2.0, 0.2).len());
    }
}
