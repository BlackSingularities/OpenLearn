//! Kokpit A350 budowany w kodzie: panel główny z sześcioma ekranami w ramkach, osłona przeciwsłoneczna
//! z panelem autopilota (FCU), panelami EFIS i lampkami MASTER WARN / MASTER CAUT, pulpit środkowy
//! (klawiatury z kulką, dźwignie ciągu, panele radiowe, ENG MASTER, dźwignie klap i hamulców aerodynamicznych),
//! konsole boczne z sidestickami i kierownicą przedniego koła, fotele z pasami, pedały, panel górny oraz tylna ściana
//! z drzwiami. Lica paneli (panel górny, FCU, EFIS, panele radiowe, KCCU, ECAM CP) są narysowane według A350
//! w `tools/tekstury`, a przyciski, pokrętła i przełączniki stoją na nich w 3D według `panel_keys` (legendy
//! i dźwignie przełączników zmieniane w scenariuszu); tekstury i naklejki – patrz `render::tex`.
//!
//! Układ kokpitu (metry): x – w prawo, y – w górę od podłogi stanowiska, −z – do przodu; oczy kapitana
//! w (−0,53; ok. 1,1; 0). `ck` przelicza go na układ samolotu. Wszystko mieści się w poszyciu nosa –
//! szerokość osłony, konsol i panelu górnego wynika z kształtu kadłuba (patrz test na końcu pliku).

use glam::{Mat3, Mat4, Vec3};

use super::a350::{fus_pt, fus_theta, fus_theta_z, node, Part, NOSE_X};
use crate::geom::{Mat, MeshBuilder, Piece, F_EMIT, T_DARK, T_FABRIC, T_FLOOR, T_LIGHT, T_WALL};
use super::ck_ctl::{self, Ctl, CtlSt, Kind};
use super::panel_keys::{self, Key};
use crate::render::tex::{Nak, Panel};

/// Oczy pilotów (x samolotu) i podłoga stanowiska (y samolotu) – według dokumentacji Airbusa.
pub const EYE_X: f32 = NOSE_X + 3.04;
pub const FLOOR: f32 = -1.08;

/// Punkt kokpitu → układ samolotu.
pub fn ck(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(EYE_X + z, FLOOR + y, -x)
}

fn ckv(p: Vec3) -> Vec3 {
    ck(p.x, p.y, p.z)
}

/// Ekran (DU): środek, kierunek „w prawo” i „w górę” obrazu w układzie kokpitu, szerokość i wysokość
/// pola obrazu (m).
#[derive(Clone, Copy, Debug)]
pub struct Du {
    pub c: [f32; 3],
    pub x: [f32; 3],
    pub y: [f32; 3],
    pub w: f32,
    pub h: f32,
}

const DU_W: f32 = 0.372;
const DU_H: f32 = 0.214;
/// Pochylenie panelu głównego: górna krawędź ekranów dalej od pilota (ok. 17°).
const MIP_Y: [f32; 3] = [0.0, 0.9563, -0.2924];

/// Sześć ekranów A350: OIT kapitana, PFD+ND kapitana, ECAM (środek), ND+PFD pierwszego oficera, OIT p. oficera,
/// dolny ekran na czole pulpitu. Skrajne ekrany są skręcone ku środkowi, dolny mocno odchylony do tyłu.
pub const DUS: [Du; 6] = [
    Du { c: [-0.8406, 0.7639, -0.698], x: [0.9301, -0.0424, -0.3648], y: [-0.0469, 0.9714, -0.2326], w: DU_W, h: DU_H },
    Du { c: [-0.47, 0.7552, -0.7744], x: [1.0, 0.0, 0.0], y: MIP_Y, w: DU_W, h: DU_H },
    Du { c: [0.0, 0.7552, -0.7744], x: [1.0, 0.0, 0.0], y: MIP_Y, w: DU_W, h: DU_H },
    Du { c: [0.47, 0.7552, -0.7744], x: [1.0, 0.0, 0.0], y: MIP_Y, w: DU_W, h: DU_H },
    Du { c: [0.8406, 0.7639, -0.698], x: [0.9301, 0.0424, 0.3648], y: [0.0469, 0.9714, -0.2326], w: DU_W, h: DU_H },
    Du { c: [0.0, 0.5523, -0.6475], x: [1.0, 0.0, 0.0], y: [0.0, 0.6756, -0.7373], w: DU_W, h: DU_H },
];

/// Narożniki ekranu w układzie samolotu (lewy górny, prawy górny, prawy dolny, lewy dolny).
pub fn du_corners(d: &Du) -> [Vec3; 4] {
    let (c, x, y) = (Vec3::from_array(d.c), Vec3::from_array(d.x), Vec3::from_array(d.y));
    let (hx, hy) = (x * d.w / 2.0, y * d.h / 2.0);
    [c - hx + hy, c + hx + hy, c + hx - hy, c - hx - hy].map(ckv)
}

/// Punkt na ekranie w układzie samolotu: `u`, `v` – metry od środka (w prawo, w górę), `lift` – odsunięcie
/// od szyby w stronę pilota (obraz nad czarnym licem ekranu).
pub fn du_point(d: &Du, u: f32, v: f32, lift: f32) -> Vec3 {
    let (c, x, y) = (Vec3::from_array(d.c), Vec3::from_array(d.x), Vec3::from_array(d.y));
    ckv(c + x * u + y * v + x.cross(y).normalize() * lift)
}

/// Przegub sidesticka (lewy, prawy), dźwigni ciągu, klap i hamulców aerodynamicznych (układ kokpitu).
pub const STICK: [[f32; 3]; 2] = [[-0.894, 0.546, -0.37], [0.894, 0.546, -0.37]];
pub const THR: [[f32; 3]; 2] = [[-0.03, 0.4, -0.3], [0.03, 0.4, -0.3]];
/// Dźwignie klap i hamulców aerodynamicznych – jak w A350 na tylnych panelach pulpitu (FLAPS z prawej,
/// SPEED BRAKE z lewej), w szczelinach bliżej środka.
pub const FLAP_LEVER: [f32; 3] = [0.196, 0.4, 0.109];
pub const SPD_LEVER: [f32; 3] = [-0.196, 0.4, 0.108];

/* ------------------------------------------------------------------ barwy */

const PANEL: Mat = Mat::new(0x8796a5, 0.3).tex(T_LIGHT);
const FACE: Mat = Mat::new(0x9aa8b6, 0.3).tex(T_LIGHT);
const LIGHT: Mat = Mat::new(0xc9d0d7, 0.25).tex(T_LIGHT);
const DARK: Mat = Mat::new(0x3d434b, 0.3).tex(T_DARK);
const BLACK: Mat = Mat::new(0x0c0e11, 0.6);
const GLARE: Mat = Mat::new(0x2c2f33, 0.1).tex(T_DARK);
const KNOB: Mat = Mat::new(0xe3e6e9, 0.45);
// ciemne pokrętła (FCU, EFIS, RMP) i jasna obwódka przycisków panelu górnego
const DKNOB: Mat = Mat::new(0x2b2f35, 0.4);
const BEZEL: Mat = Mat::new(0xaeaca6, 0.35);
const CAP: Mat = Mat::new(0x1d2024, 0.5);
const LEGEND: Mat = Mat::new(0xdfe5ea, 0.3);
const RED: Mat = Mat::new(0xb3261e, 0.45);
const WARN: Mat = Mat::new(0x5a1a16, 0.5);
const CAUT: Mat = Mat::new(0x5a4212, 0.5);
const CARPET: Mat = Mat::new(0x343a41, 0.1).tex(T_FLOOR);
// tkanina foteli w swoim kolorze (średnia barwa faktury)
const SEAT: Mat = Mat::new(0x505b6b, 0.15).tex(T_FABRIC);
const FLEECE: Mat = Mat::new(0x9ba1a9, 0.1);
const STRAP: Mat = Mat::new(0x23272c, 0.2);
const METAL: Mat = Mat::metal(0xaab2bb, 0.6);
const WALL: Mat = Mat::new(0x9aa3ad, 0.2).tex(T_WALL);

/* ------------------------------------------------------------------ poszycie */

/// Półszerokość wnętrza poszycia w stacji `z` na wysokości `y` (układ kokpitu).
fn skin_hw(z: f32, y: f32) -> f32 {
    let x = EYE_X + z;
    fus_pt(x, fus_theta(x, FLOOR + y), 0.0).z
}

/// Wysokość poszycia nad podłogą w stacji `z`, w odległości `xl` od osi.
fn skin_top(z: f32, xl: f32) -> f32 {
    let x = EYE_X + z;
    fus_pt(x, fus_theta_z(x, xl.abs().max(0.02)), 0.0).y - FLOOR
}

/// Odstęp od poszycia (wykładzina, izolacja).
const GAP: f32 = 0.07;

/* ------------------------------------------------------------------ bryły */

/// Prostopadłościan w układzie kokpitu: środek, osie (kolumny `r`), półwymiary.
fn obox(m: &mut MeshBuilder, c: Vec3, r: Mat3, h: Vec3, mat: Mat, part: u32) {
    for pc in Piece::cuboid(Vec3::ZERO, h) {
        m.add(&pc.transformed(|p| ckv(c + r * p)), mat, part);
    }
}

fn bx(m: &mut MeshBuilder, c: [f32; 3], h: [f32; 3], mat: Mat, part: u32) {
    obox(m, Vec3::from_array(c), Mat3::IDENTITY, Vec3::from_array(h), mat, part);
}

/// Obrót wokół osi x kokpitu (dodatni – górą do tyłu, ku pilotowi).
fn rx(a: f32) -> Mat3 {
    Mat3::from_rotation_x(a)
}

/// Bryła „poduszkowa” (superelipsoida): środek, półwymiary, wykładnik zaokrąglenia (0,1 – prawie
/// prostopadłościan, 1 – elipsoida), obrót.
fn pillow(m: &mut MeshBuilder, c: Vec3, h: Vec3, e: f32, r: Mat3, mat: Mat, part: u32) {
    let f = |t: f32| t.signum() * t.abs().powf(e);
    let us: Vec<f32> = (0..=12).map(|i| -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / 12.0).collect();
    let vs: Vec<f32> = (0..=20).map(|i| -std::f32::consts::PI + std::f32::consts::TAU * i as f32 / 20.0).collect();
    let g = Piece::grid(&us, &vs, |u, v| {
        let p = Vec3::new(h.x * f(u.cos()) * f(v.cos()), h.y * f(u.sin()), h.z * f(u.cos()) * f(v.sin()));
        ckv(c + r * p)
    }, None);
    m.add(&g, mat, part);
}

/// Zaokrąglony kwadrat (przekrój poziomy) wokół `c`: pół szerokości `hx`, pół głębokości `hz`, promień rogu `r`.
/// Kolejność punktów zgodna z bryłami `Piece::loft` rosnącymi ku górze.
fn rounded_sq(c: Vec3, hx: f32, hz: f32, r: f32) -> Vec<Vec3> {
    let mut v = Vec::new();
    for (k, (sx, sz)) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].into_iter().enumerate() {
        let a0 = k as f32 * std::f32::consts::FRAC_PI_2;
        for j in 0..=4 {
            let a = a0 + std::f32::consts::FRAC_PI_2 * j as f32 / 4.0;
            v.push(c + Vec3::new(sx * (hx - r) + r * a.cos(), 0.0, -(sz * (hz - r) + r * a.sin())));
        }
    }
    v
}

/// Pierścień przekroju (superelipsa) wokół `c` w płaszczyźnie `u`, `v`: pół osi `hu`, `hv`, wykładnik `e`
/// (1 – elipsa, mniej – bardziej kanciasty, ok. 2 – romb). Bryła `Piece::loft` rośnie w kierunku u × v.
fn ring(c: Vec3, u: Vec3, v: Vec3, hu: f32, hv: f32, e: f32) -> Vec<Vec3> {
    (0..28)
        .map(|k| {
            let a = std::f32::consts::TAU * k as f32 / 28.0;
            let f = |t: f32| t.signum() * t.abs().powf(e);
            c + u * hu * f(a.cos()) + v * hv * f(a.sin())
        })
        .collect()
}

fn tube(m: &mut MeshBuilder, a: Vec3, b: Vec3, r: f32, mat: Mat, part: u32) {
    m.add(&Piece::tube(ckv(a), ckv(b), r, 10), mat, part);
}

fn cyl(m: &mut MeshBuilder, c: Vec3, axis: Vec3, r: f32, w: f32, mat: Mat, part: u32) {
    m.add(&Piece::cylinder(ckv(c), ck(axis.x, axis.y, axis.z) - ck(0.0, 0.0, 0.0), r, w, 16), mat, part);
}

/// Płaszczyzna panelu: początek, kierunki w prawo (`u`) i w górę (`v`), normalna ku pilotowi (`n`).
#[derive(Clone, Copy)]
struct Pl {
    o: Vec3,
    u: Vec3,
    v: Vec3,
    n: Vec3,
}

impl Pl {
    fn new(o: Vec3, u: Vec3, v: Vec3) -> Self {
        let (u, v) = (u.normalize(), v.normalize());
        Self { o, u, v, n: u.cross(v).normalize() }
    }
    fn du(d: &Du) -> Self {
        Self::new(Vec3::from_array(d.c), Vec3::from_array(d.x), Vec3::from_array(d.y))
    }
    /// Ta sama płaszczyzna podniesiona o `h` (lico płyty, na której stoją przyciski).
    fn up(&self, h: f32) -> Self {
        Self { o: self.o + self.n * h, ..*self }
    }
    fn p(&self, a: f32, b: f32, h: f32) -> Vec3 {
        self.o + self.u * a + self.v * b + self.n * h
    }
    fn rot(&self) -> Mat3 {
        Mat3::from_cols(self.u, self.v, self.n)
    }
    /// Płytka (a, b – środek; w, h – wymiary; d – grubość, `lift` – odsunięcie spodu od płaszczyzny).
    fn plate(&self, m: &mut MeshBuilder, a: f32, b: f32, w: f32, h: f32, d: f32, lift: f32, mat: Mat, part: u32) {
        obox(m, self.p(a, b, lift + d / 2.0), self.rot(), Vec3::new(w / 2.0, h / 2.0, d / 2.0), mat, part);
    }
    /// Pokrętło: walec z białą kreską wskaźnika.
    fn knob(&self, m: &mut MeshBuilder, a: f32, b: f32, r: f32, hgt: f32, mat: Mat, part: u32) {
        cyl(m, self.p(a, b, hgt / 2.0), self.n, r * 1.25, hgt * 0.35, DARK, part);
        cyl(m, self.p(a, b, hgt * 0.6), self.n, r, hgt * 0.8, mat, part);
        let tick = if mat.rgb[0] > 128 { CAP } else { LEGEND };
        self.plate(m, a, b + r * 0.55, r * 0.18, r * 0.8, 0.002, hgt, tick, part);
    }
    /// Naklejka `n` o wysokości `h` (szerokość z proporcji naklejki), środek w (a, b), odsunięta o `lift`.
    fn decal(&self, m: &mut MeshBuilder, a: f32, b: f32, h: f32, n: Nak, lift: f32, part: u32) {
        let (w, id) = (h * n.aspect(), n as u8);
        let pos = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(su, sv)| ckv(self.p(a + su * w / 2.0, b + sv * h / 2.0, lift)));
        let cols = [(false, false), (true, false), (true, true), (false, true)].map(|(u, v)| Mat::decal(id, u, v, 0.35));
        m.add(&Piece { pos: pos.to_vec(), idx: vec![0, 1, 2, 0, 2, 3], cols: Some(cols.to_vec()) }, cols[0], part);
    }
    /// Świecąca legenda przycisku (naklejka `n` jako światło), jak `decal`.
    fn legend(&self, m: &mut MeshBuilder, a: f32, b: f32, h: f32, n: Nak, lift: f32, part: u32) {
        let (w, id) = (h * n.aspect(), n as u8);
        let pos = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(su, sv)| ckv(self.p(a + su * w / 2.0, b + sv * h / 2.0, lift)));
        let cols = [(false, false), (true, false), (true, true), (false, true)].map(|(u, v)| { let c = Mat::decal(id, u, v, 0.0); Mat { flags: c.flags | F_EMIT, ..c } });
        m.add(&Piece { pos: pos.to_vec(), idx: vec![0, 1, 2, 0, 2, 3], cols: Some(cols.to_vec()) }, cols[0], part);
    }
    /// Lico panelu `f` z atlasu paneli: prostokąt w × h (górna krawędź obrazu ku +b), środek w (a, b), odsunięty o `lift`.
    fn face(&self, m: &mut MeshBuilder, a: f32, b: f32, w: f32, h: f32, f: Panel, lift: f32, part: u32) {
        self.face_lit(m, a, b, w, h, f, lift, false, part);
    }
    /// Jak `face`; `lit` – lico podświetlane (świeci własnym światłem tekstury, np. FCU).
    fn face_lit(&self, m: &mut MeshBuilder, a: f32, b: f32, w: f32, h: f32, f: Panel, lift: f32, lit: bool, part: u32) {
        let pos = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(su, sv)| ckv(self.p(a + su * w / 2.0, b + sv * h / 2.0, lift)));
        let cols = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(u, v)| {
            let c = Mat::panel(f as u8, u, v, 0.3);
            if lit { Mat { flags: c.flags | F_EMIT, ..c } } else { c }
        });
        m.add(&Piece { pos: pos.to_vec(), idx: vec![0, 1, 2, 0, 2, 3], cols: Some(cols.to_vec()) }, cols[0], part);
    }
    /// Wycinek lica `f` (u0..u1, v0..v1 – ułamki lica) położony w (a, b) jako prostokąt w × h na wysokości `lift`.
    fn face_sub(&self, m: &mut MeshBuilder, a: f32, b: f32, w: f32, h: f32, f: Panel, uv: [f32; 4], lift: f32, lit: bool, part: u32) {
        let pos = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(su, sv)| ckv(self.p(a + su * w / 2.0, b + sv * h / 2.0, lift)));
        // v w Mat::panel liczone od dołu lica, v w tabeli – od góry
        let cols = [(uv[0], 1.0 - uv[3]), (uv[2], 1.0 - uv[3]), (uv[2], 1.0 - uv[1]), (uv[0], 1.0 - uv[1])].map(|(u, v)| {
            let c = Mat::panel(f as u8, u, v, 0.3);
            if lit { Mat { flags: c.flags | F_EMIT, ..c } } else { c }
        });
        m.add(&Piece { pos: pos.to_vec(), idx: vec![0, 1, 2, 0, 2, 3], cols: Some(cols.to_vec()) }, cols[0], part);
    }
    /// Kwadratowe przyciski FCU (rodzaj 9) jako wypukłe klawisze w ramce, z wierzchem z tekstury (świecące zielone
    /// paski i napis), i okienka LCD (rodzaj 10) wpuszczone w ramkę.
    /// Część elementu nazwanego (własny węzeł; zapisuje jego położenie) albo `part` dla elementu bez nazwy.
    fn tag_part(&self, k: &Key, x: f32, y: f32, w: f32, h: f32, part: u32) -> u32 {
        match Ctl::from_tag(k.tag) {
            Some(c) => {
                ck_ctl::register(c, ck_ctl::Frame { c: self.p(x, y, 0.0), u: self.u, v: self.v, n: self.n, w, h, kind: ck_ctl::kind_of_key(k.kind), group: 255 });
                (part & 0xffff) | (c.node() << 16)
            }
            None => part,
        }
    }
    fn raised_keys(&self, m: &mut MeshBuilder, a: f32, b: f32, w: f32, h: f32, f: Panel, keys: &[Key], part: u32) {
        for k in keys {
            let (x, y) = (a - w / 2.0 + k.u * w, b + h / 2.0 - k.v * h);
            let (kw, kh) = (k.w * w, k.h * h);
            match k.kind {
                9 => {
                    let t = kw * 0.07;
                    self.frame(m, x, y, kw, kh, t, 0.003, 0.0, Mat::new(0x2a3036, 0.45), part);
                    let part = self.tag_part(k, x, y, kw, kh, part);
                    let (cw, ch) = (kw - 2.6 * t, kh - 2.6 * t);
                    self.plate(m, x, y, cw, ch, 0.0045, 0.0, Mat::new(0x0e0e10, 0.5), part);
                    let uv = [k.u - k.w * cw / kw / 2.0, k.v - k.h * ch / kh / 2.0, k.u + k.w * cw / kw / 2.0, k.v + k.h * ch / kh / 2.0];
                    self.face_sub(m, x, y, cw, ch, f, uv, 0.0047, true, part);
                }
                10 => {
                    // okienko LCD: ciemna ramka i świecące cyfry
                    self.frame(m, x, y, kw + 0.003, kh + 0.003, 0.0018, 0.0016, 0.0, Mat::new(0x1d2228, 0.5), part);
                    self.face_sub(m, x, y, kw, kh, f, [k.u - k.w / 2.0, k.v - k.h / 2.0, k.u + k.w / 2.0, k.v + k.h / 2.0], 0.0007, true, part);
                    if matches!(f, Panel::Fcu) {
                        let c = [(-1.0f32, 1.0f32), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].map(|(su, sv)| ckv(self.p(x + su * kw / 2.0, y + sv * kh / 2.0, 0.0012)));
                        ck_ctl::register_lcd(if k.u < 0.5 { 0 } else { 1 }, c);
                    }
                }
                _ => {}
            }
        }
    }
    /// Ramka z czterech listew (obwódka przycisku, osłona): środek (a, b), wymiary zewnętrzne w × h, szerokość listwy t.
    fn frame(&self, m: &mut MeshBuilder, a: f32, b: f32, w: f32, h: f32, t: f32, d: f32, lift: f32, mat: Mat, part: u32) {
        self.plate(m, a, b + (h - t) / 2.0, w, t, d, lift, mat, part);
        self.plate(m, a, b - (h - t) / 2.0, w, t, d, lift, mat, part);
        self.plate(m, a - (w - t) / 2.0, b, t, h - 2.0 * t, d, lift, mat, part);
        self.plate(m, a + (w - t) / 2.0, b, t, h - 2.0 * t, d, lift, mat, part);
    }
    /// Lico `f` (środek (a, b), wymiary w × h) z elementami 3D z tabeli `keys`: pokrętła i przełączniki dźwigienkowe
    /// (przyciski i okienka są na teksturze).
    fn face_keys(&self, m: &mut MeshBuilder, a: f32, b: f32, w: f32, h: f32, f: Panel, keys: &[Key], part: u32) {
        self.face(m, a, b, w, h, f, 0.0005, part);
        self.face_keys_only(m, a, b, w, h, keys, part);
    }
    /// Same elementy 3D z tabeli, nad licem położonym wcześniej.
    fn face_keys_only(&self, m: &mut MeshBuilder, a: f32, b: f32, w: f32, h: f32, keys: &[Key], part: u32) {
        for k in keys {
            let (x, y) = (a - w / 2.0 + k.u * w, b + h / 2.0 - k.v * h);
            let r = k.w * w / 2.0;
            let part = self.tag_part(k, x, y, k.w * w, k.h * h, part);
            match k.kind {
                1 => self.knob(m, x, y, r * 0.82, (r * 1.1).clamp(0.006, 0.016), KNOB, part),
                5 => self.knob(m, x, y, r * 0.85, (r * 1.0).clamp(0.006, 0.014), DKNOB, part),
                2 => {
                    cyl(m, self.p(x, y, 0.001), self.n, r * 0.5, 0.003, METAL, part);
                    tube(m, self.p(x, y, 0.002), self.p(x, y + r * 0.6, r * 2.0), r * 0.22, METAL, part);
                }
                7 => {
                    // okrągły przycisk FCU: czarny grzybek w metalowej obwódce
                    cyl(m, self.p(x, y, 0.0015), self.n, r * 1.18, 0.003, Mat::metal(0xa9aeb3, 0.5), part);
                    cyl(m, self.p(x, y, 0.0045), self.n, r * 0.92, 0.007, Mat::new(0x101113, 0.65), part);
                }
                8 | 11 => {
                    // pokrętło osłony: ciemny kołnierz, jasny radełkowany korpus i gładki wierzch (jak w A350);
                    // HDG (11) ma pod spodem gwiaździsty kołnierz
                    let rb = if k.kind == 11 { r * 0.66 } else { r * 0.86 };
                    if k.kind == 11 {
                        cyl(m, self.p(x, y, 0.002), self.n, r * 0.95, 0.004, Mat::new(0x3a424a, 0.4), part);
                        for i in 0..12 {
                            let a = i as f32 * std::f32::consts::TAU / 12.0;
                            let (sn, cs) = a.sin_cos();
                            let q = self.p(x + cs * r * 1.12, y + sn * r * 1.12, 0.002);
                            obox(m, q, self.rot() * Mat3::from_rotation_z(a), Vec3::new(r * 0.22, r * 0.12, 0.002), Mat::new(0x48525c, 0.4), part);
                        }
                    } else {
                        cyl(m, self.p(x, y, 0.002), self.n, r, 0.004, Mat::new(0x3a424a, 0.4), part);
                    }
                    cyl(m, self.p(x, y, 0.0115), self.n, rb, 0.015, Mat::metal(0xaeb3b8, 0.5), part);
                    for i in 0..24 {
                        let a = i as f32 * std::f32::consts::TAU / 24.0;
                        let (sn, cs) = a.sin_cos();
                        let q = self.p(x + cs * rb, y + sn * rb, 0.0115);
                        obox(m, q, self.rot() * Mat3::from_rotation_z(a), Vec3::new(0.0009, 0.0009, 0.0072), Mat::metal(0x8e949a, 0.5), part);
                    }
                    cyl(m, self.p(x, y, 0.0192), self.n, rb * 0.8, 0.0006, Mat::metal(0xd6d9dc, 0.6), part);
                }
                _ => {}
            }
        }
    }
}

/* ------------------------------------------------------------------ budowa */

pub fn build(m: &mut MeshBuilder) {
    let p = Part::Cockpit.id();
    floor_and_pedals(m, p);
    main_panel(m, p);
    glareshield(m, p);
    pedestal(m, p);
    consoles(m, p);
    for s in [-1.0f32, 1.0] {
        seat(m, s * 0.5475, p);
    }
    overhead(m, p);
    rear_wall(m, p);
    levers(m, p);
    placards(m, p);
}

/// Naklejki z napisami: wyposażenie awaryjne na tylnej ścianie, maski tlenowe przy burtach, ostrzeżenia
/// przy pulpicie i pedałach, zakaz odkładania rzeczy na osłonie przeciwsłonecznej.
fn placards(m: &mut MeshBuilder, p: u32) {
    // tylna ściana (lico ku przodowi): po obu stronach drzwi
    let wall = Pl::new(Vec3::new(0.0, 0.0, 1.044), -Vec3::X, Vec3::Y);
    for (a, list) in [(0.72f32, [Nak::Flashlight, Nak::BreathingHood, Nak::LifeVests]), (-0.72, [Nak::Flashlight, Nak::Gloves, Nak::LgPins])] {
        for (k, n) in list.into_iter().enumerate() {
            wall.decal(m, a, 1.3 - k as f32 * 0.075, 0.034, n, 0.0, p);
        }
        wall.decal(m, a, 0.78, 0.05, Nak::FireExting, 0.0, p);
    }
    wall.decal(m, 0.72, 0.56, 0.09, Nak::FirstAid, 0.0, p);
    let door = Pl::new(Vec3::new(0.0, 0.0, 1.05 - 0.029), -Vec3::X, Vec3::Y);
    door.decal(m, 0.0, 1.45, 0.035, Nak::NoSmoking, 0.0, p);
    for s in [-1.0f32, 1.0] {
        // skrzynka maski tlenowej: lico od strony pilota
        let ox = Pl::new(Vec3::new(s * 0.93, 0.0, 0.0), Vec3::new(0.0, 0.0, s), Vec3::Y);
        ox.decal(m, s * 0.15, 0.6, 0.03, Nak::OxygenMask, 0.002, p);
        // bok pulpitu przy kolanach
        let ped = Pl::new(Vec3::new(s * 0.34, 0.0, 0.0), Vec3::new(0.0, 0.0, -s), Vec3::Y);
        ped.decal(m, s * 0.35, 0.22, 0.07, Nak::CautionFeet, 0.002, p);
        // wnęka na nogi pod panelem
        let r = rx(0.3);
        let knee = Pl::new(Vec3::new(s * 0.66, 0.52, -0.83) + r * Vec3::new(0.0, 0.0, 0.03), Vec3::X, r * Vec3::Y);
        knee.decal(m, -s * 0.2, -0.02, 0.06, Nak::PullPedals, 0.002, p);
        // blat osłony przeciwsłonecznej przed pilotem
        let z = -0.66;
        let y = 1.1 - (-0.56 - z) * 0.28;
        let hw = (skin_hw(z, y) - GAP).min(1.06);
        let t = 0.42 / hw;
        let gs = Pl::new(Vec3::new(s * 0.42, y + 0.02 * (1.0 - t * t), z), Vec3::X, Vec3::new(0.0, -0.28, -1.0));
        gs.decal(m, 0.0, 0.0, 0.03, Nak::NoStowage, 0.003, p);
        // stolik na konsoli: dopuszczalne obciążenie
        let tb = Pl::new(Vec3::new(s * 0.86, 0.552 + 0.013, -0.2), Vec3::X, -Vec3::Z);
        tb.decal(m, 0.05, -0.27, 0.035, Nak::MaxLoad, 0.001, p);
    }
}

/// Otwarty pas przez kolejne rzędy punktów (`Piece::loft` zamyka pierścień, co przy pasach dubluje ścianki).
fn strip(rows: &[Vec<Vec3>]) -> Piece {
    let us: Vec<f32> = (0..rows.len()).map(|i| i as f32).collect();
    let vs: Vec<f32> = (0..rows[0].len()).map(|i| i as f32).collect();
    Piece::grid(&us, &vs, |u, v| rows[u as usize][v as usize], None)
}

fn floor_and_pedals(m: &mut MeshBuilder, p: u32) {
    // podłoga stanowiska (zwęża się ku przodowi razem z nosem)
    let rows: Vec<Vec<Vec3>> = (0..=12)
        .map(|i| {
            let z = -1.15 + 2.2 * i as f32 / 12.0;
            let hw = (skin_hw(z, 0.02) - GAP).min(1.2);
            vec![ck(-hw, 0.0, z), ck(hw, 0.0, z)]
        })
        .collect();
    m.add(&strip(&rows), CARPET, p);
    // pedały: po dwa przed każdym pilotem, na wspólnym wsporniku
    for s in [-1.0f32, 1.0] {
        let x0 = s * 0.53;
        bx(m, [x0, 0.06, -1.0], [0.24, 0.05, 0.06], DARK, p);
        for k in [-1.0f32, 1.0] {
            let x = x0 + k * 0.13;
            let piv = Vec3::new(x, 0.08, -0.99);
            tube(m, piv, piv + Vec3::new(0.0, 0.22, 0.05), 0.015, METAL, p);
            obox(m, piv + Vec3::new(0.0, 0.25, 0.07), rx(-0.35), Vec3::new(0.055, 0.09, 0.012), DARK, p);
            obox(m, piv + Vec3::new(0.0, 0.25, 0.084), rx(-0.35), Vec3::new(0.045, 0.075, 0.003), Mat::new(0x4a5058, 0.2), p);
        }
    }
}

fn main_panel(m: &mut MeshBuilder, p: u32) {
    // ramki ekranów: czarna szyba w ciemnej obudowie z rzędem drobnych przycisków na dolnej krawędzi
    for (i, d) in DUS.iter().enumerate() {
        let pl = Pl::du(d);
        pl.plate(m, 0.0, 0.0, d.w + 0.024, d.h + 0.06, 0.03, -0.033, DARK, p);
        pl.plate(m, 0.0, 0.0, d.w + 0.01, d.h + 0.01, 0.004, -0.004, BLACK, p);
        if i < 5 {
            for k in 0..6 {
                pl.plate(m, -0.15 + k as f32 * 0.06, -d.h / 2.0 - 0.02, 0.016, 0.008, 0.004, -0.003, CAP, p);
            }
        }
    }
    // lico panelu za ekranami: środek (trzy ekrany) i skrzydła ze skręconymi ekranami OIT
    let mid = Pl::du(&DUS[2]);
    mid.plate(m, 0.0, 0.005, 1.4, 0.36, 0.06, -0.095, PANEL, p);
    for i in [0usize, 4] {
        let pl = Pl::du(&DUS[i]);
        pl.plate(m, 0.0, 0.005, 0.47, 0.36, 0.06, -0.095, PANEL, p);
    }
    // pasy między ekranami (jak w A350): z lewej tabliczka i dwa przełączniki źródeł (AIR DATA u góry, niżej drugi),
    // z prawej dwa czarne przyciski z pokrętłami nad ramką dźwigni podwozia ze strzałkami UP (biała) i DOWN (czerwona)
    let gap = (DUS[1].c[0] + DUS[2].c[0]) / 2.0;
    let frame_mat = Mat::new(0x2a3036, 0.45);
    mid.plate(m, gap, 0.088, 0.04, 0.03, 0.002, -0.03, Mat::new(0xc9d0d6, 0.35), p);
    mid.plate(m, gap, -0.045, 0.04, 0.002, 0.001, -0.03, LEGEND, p);
    for b in [0.012f32, -0.085] {
        mid.knob(m, gap, b, 0.01, 0.016, KNOB, p);
    }
    let g = -gap;
    mid.frame(m, g - 0.008, 0.098, 0.02, 0.02, 0.0025, 0.004, -0.03, frame_mat, p);
    mid.plate(m, g - 0.008, 0.098, 0.015, 0.015, 0.006, -0.03, CAP, p);
    mid.knob(m, g + 0.012, 0.098, 0.007, 0.012, DKNOB, p);
    // pokrętło autobrake nad dźwignią podwozia
    let abrk = p | (Ctl::Autobrake.node() << 16);
    ck_ctl::register(Ctl::Autobrake, ck_ctl::Frame { c: mid.p(g, 0.058, -0.03), u: mid.u, v: mid.v, n: mid.n, w: 0.018, h: 0.018, kind: Kind::Knob, group: 255 });
    mid.knob(m, g, 0.058, 0.009, 0.014, KNOB, abrk);
    mid.frame(m, g, 0.02, 0.02, 0.02, 0.0025, 0.004, -0.03, frame_mat, p);
    mid.plate(m, g, 0.02, 0.015, 0.015, 0.006, -0.03, CAP, p);
    // dźwignia podwozia w ramce: szczelina, trzonek i okrągła rączka; obok strzałki położeń
    mid.frame(m, g, -0.065, 0.05, 0.11, 0.003, 0.003, -0.03, frame_mat, p);
    mid.plate(m, g - 0.01, -0.065, 0.01, 0.085, 0.002, -0.03, BLACK, p);
    let gl = p | (Ctl::GearLever.node() << 16);
    ck_ctl::register(Ctl::GearLever, ck_ctl::Frame { c: mid.p(g - 0.01, -0.09, 0.026), u: mid.u, v: mid.v, n: mid.n, w: 0.022, h: 0.022, kind: Kind::Slide, group: 255 });
    tube(m, mid.p(g - 0.01, -0.085, -0.03), mid.p(g - 0.01, -0.09, 0.02), 0.004, METAL, gl);
    cyl(m, mid.p(g - 0.01, -0.09, 0.026), mid.n, 0.011, 0.014, KNOB, gl);
    mid.plate(m, g + 0.013, -0.04, 0.006, 0.03, 0.001, -0.03, LEGEND, p);
    mid.plate(m, g + 0.013, -0.09, 0.006, 0.03, 0.001, -0.03, Mat::new(0xc0281e, 0.4), p);
    // boczne panele przy burtach: dwa pokrętła oświetlenia i przełącznik, ramka z pokrętłem i przyciskiem, a niżej
    // skrzynka głośnika z kratką, dwoma pokrętłami i przełącznikiem
    for (i, s) in [(0usize, -1.0f32), (4, 1.0)] {
        let pl = Pl::du(&DUS[i]);
        let a = s * (0.47 / 2.0 + 0.055);
        pl.plate(m, a, 0.02, 0.11, 0.32, 0.05, -0.085, PANEL, p);
        let sp = pl.up(-0.035);
        let ao = a + s * 0.022;
        sp.knob(m, ao, 0.12, 0.012, 0.016, KNOB, p);
        sp.knob(m, ao, 0.065, 0.012, 0.016, KNOB, p);
        cyl(m, sp.p(ao, 0.015, 0.002), sp.n, 0.006, 0.004, METAL, p);
        tube(m, sp.p(ao, 0.015, 0.003), sp.p(ao, 0.022, 0.018), 0.0025, METAL, p);
        let ai = a - s * 0.03;
        sp.frame(m, ai, 0.07, 0.038, 0.13, 0.0025, 0.002, 0.0, LEGEND, p);
        sp.knob(m, ai, 0.1, 0.008, 0.014, DKNOB, p);
        sp.frame(m, ai, 0.045, 0.022, 0.022, 0.0025, 0.004, 0.0, frame_mat, p);
        sp.plate(m, ai, 0.045, 0.016, 0.016, 0.006, 0.0, CAP, p);
        // głośnik pod ekranem bocznym
        let gb = -DU_H / 2.0 - 0.09;
        pl.plate(m, a * 0.55, gb, 0.36, 0.1, 0.04, -0.05, FACE, p);
        let gp = pl.up(-0.01);
        gp.plate(m, a * 0.55 - s * 0.11, gb, 0.09, 0.08, 0.002, 0.0, Mat::new(0x6f7f8e, 0.3), p);
        gp.knob(m, a * 0.55 - s * 0.13, gb + 0.018, 0.011, 0.014, KNOB, p);
        gp.knob(m, a * 0.55 - s * 0.13, gb - 0.022, 0.011, 0.014, KNOB, p);
        cyl(m, gp.p(a * 0.55 - s * 0.085, gb - 0.005, 0.002), gp.n, 0.005, 0.004, METAL, p);
        tube(m, gp.p(a * 0.55 - s * 0.085, gb - 0.005, 0.003), gp.p(a * 0.55 - s * 0.085, gb + 0.001, 0.015), 0.0022, METAL, p);
        for r in 0..5 {
            for c in 0..12 {
                let (u, v) = (a * 0.55 + s * 0.02 + (c as f32 - 5.5) * 0.008, gb + (r as f32 - 2.0) * 0.008);
                if ((c as f32 - 5.5) / 6.5).powi(2) + ((r as f32 - 2.0) / 2.6).powi(2) < 1.0 {
                    gp.plate(m, u, v, 0.003, 0.003, 0.0006, 0.0, BLACK, p);
                }
            }
        }
    }
    // kolana: ciemne dolne części panelu przed pilotami (wnęki na nogi), środkowa część schodzi do pulpitu
    for s in [-1.0f32, 1.0] {
        let x = s * 0.66;
        let hw = 0.4f32.min(skin_hw(-0.8, 0.45) - GAP - 0.66);
        obox(m, Vec3::new(x, 0.52, -0.83), rx(0.3), Vec3::new(hw, 0.1, 0.03), DARK, p);
        obox(m, Vec3::new(x, 0.35, -0.95), rx(-0.2), Vec3::new(hw, 0.09, 0.02), BLACK, p);
    }
}

/// Garb osłony nad EFIS | FCU | EFIS: 1 w środku, 0 na skrzydłach, łagodne ramiona między nimi.
fn glare_hump(x: f32) -> f32 {
    let t = ((GLARE_SHOULDER.1 - x.abs()) / (GLARE_SHOULDER.1 - GLARE_SHOULDER.0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Ramiona garbu (|x| od – do) i obniżenie skrzydeł osłony.
const GLARE_SHOULDER: (f32, f32) = (0.52, 0.64);
const GLARE_DROP: f32 = 0.072;

/// Środek panelu EFIS i lampek MASTER WARN / CAUT po stronie `s` (−1 kapitan, +1 pierwszy oficer) – do podpisów.
pub fn glare_spots(s: f32) -> ([f32; 3], [f32; 3]) {
    let ph = 0.14;
    let (fw, ew) = (ph * Panel::Fcu.aspect(), ph * Panel::Efis.aspect());
    let at = |x: f32, b: f32| [x, 1.04 + b * 0.993, -0.565 + b * 0.119];
    (at(s * (fw / 2.0 + 0.004 + ew / 2.0), 0.0), at(s * (fw / 2.0 + 0.008 + ew + 0.032), 0.0))
}

fn glareshield(m: &mut MeshBuilder, p: u32) {
    // górna powierzchnia: od tylnej krawędzi nad panelem w dół ku szybom; szerokość z kształtu nosa; środek nad
    // EFIS-ami i FCU wyższy (garb), skrzydła nad ekranami bocznymi niższe – jak w A350
    let ys = |z: f32| 1.1 - (-0.56 - z) * 0.28;
    let zs: Vec<f32> = (0..=10).map(|i| -0.56 - 0.62 * i as f32 / 10.0).collect();
    let rows: Vec<Vec<Vec3>> = zs
        .iter()
        .map(|&z| {
            let y = ys(z);
            let hw = (skin_hw(z, y) - GAP).min(1.06);
            (0..=48).map(|k| {
                let t = -1.0 + 2.0 * k as f32 / 48.0;
                let x = t * hw;
                ck(x, y + 0.02 * (1.0 - t * t) - GLARE_DROP * (1.0 - glare_hump(x)), z)
            }).collect()
        })
        .collect();
    m.add(&strip(&rows), GLARE, p);
    let hw0 = (skin_hw(-0.57, 1.0) - GAP).min(1.06);
    let face = Pl::new(Vec3::new(0.0, 1.04, -0.565), Vec3::X, Vec3::new(0.0, 1.0, -0.12));
    // lakier lic osłony (kolor paneli modelu, przyciemniony)
    let gs = Mat::new(0x58687a, 0.3).tex(T_LIGHT);
    let ph = 0.14;
    let full = ph + 0.012;
    let bot = -full / 2.0;
    // czoło: w środku pełna wysokość, na skrzydłach niższe; ramiona garbu z wąskich pasków
    let wing_h = full - GLARE_DROP;
    let (s0, s1) = GLARE_SHOULDER;
    face.plate(m, 0.0, 0.0, 2.0 * s0, full, 0.02, -0.02, gs, p);
    for side in [-1.0f32, 1.0] {
        // ramię garbu: gładkie czoło z krzywą górną krawędzią i wierzch tej krawędzi (bez schodków)
        let xs: Vec<f32> = (0..=24).map(|i| side * (s0 + (s1 - s0) * i as f32 / 24.0)).collect();
        let top = |x: f32| bot + wing_h + GLARE_DROP * glare_hump(x);
        let front: Vec<Vec<Vec3>> = vec![
            xs.iter().map(|&x| ckv(face.p(x, bot, 0.0))).collect(),
            xs.iter().map(|&x| ckv(face.p(x, top(x), 0.0))).collect(),
        ];
        m.add(&strip(&front), gs, p);
        let cap: Vec<Vec<Vec3>> = vec![
            xs.iter().map(|&x| ckv(face.p(x, top(x), 0.0))).collect(),
            xs.iter().map(|&x| ckv(face.p(x, top(x), -0.02))).collect(),
        ];
        m.add(&strip(&cap), gs, p);
        let ww = hw0 - s1;
        face.plate(m, side * (s1 + ww / 2.0), bot + wing_h / 2.0, ww, wing_h, 0.02, -0.02, gs, p);
        // ciemna szczelina między bliższą i dalszą częścią skrzydła
        face.plate(m, side * (s1 + 0.235), bot + wing_h / 2.0, 0.003, wing_h - 0.006, 0.001, 0.0, BLACK, p);
    }
    // spód kończy się nad górną krawędzią ekranów, żeby nie zasłaniał ich z miejsca pilota
    obox(m, Vec3::new(0.0, 0.975, -0.635), rx(-0.75), Vec3::new(hw0.min(0.98), 0.012, 0.075), DARK, p);
    // gruby, zaokrąglony daszek nad pasem paneli (jak w A350): biegnie wzdłuż górnej krawędzi czoła razem z garbem,
    // wystaje ku pilotom i rzuca cień na EFIS-y i FCU; przekrój (nad krawędzią, odsunięcie ku pilotowi)
    let prof: [(f32, f32); 9] = [(0.006, -0.012), (0.014, 0.006), (0.017, 0.026), (0.012, 0.045), (0.002, 0.056), (-0.008, 0.053), (-0.013, 0.04), (-0.014, 0.02), (-0.013, 0.0)];
    let lx: Vec<f32> = (0..=120).map(|i| -hw0 + 2.0 * hw0 * i as f32 / 120.0).collect();
    let edge = |x: f32| bot + wing_h + GLARE_DROP * glare_hump(x);
    let lip: Vec<Vec<Vec3>> = prof.iter().map(|&(db, l)| lx.iter().map(|&x| ckv(face.p(x, edge(x) + db, l))).collect()).collect();
    m.add(&strip(&lip), GLARE, p);
    // FCU: lico w kolorze paneli, przyciski, pokrętła i okienka – bryły 3D
    let fw = ph * Panel::Fcu.aspect();
    face.plate(m, 0.0, 0.0, fw + 0.004, ph + 0.004, 0.004, 0.0, DARK, p);
    let fcu = face.up(0.004);
    fcu.face(m, 0.0, 0.0, fw, ph, Panel::Fcu, 0.0005, p);
    fcu.face_keys_only(m, 0.0, 0.0, fw, ph, &panel_keys::FCU, p);
    fcu.raised_keys(m, 0.0, 0.0, fw, ph, Panel::Fcu, &panel_keys::FCU, p);
    // panele EFIS tuż obok FCU (u pierwszego oficera odbite)
    let ew = ph * Panel::Efis.aspect();
    let wb = bot + wing_h / 2.0;
    for s in [-1.0f32, 1.0] {
        let c = s * (fw / 2.0 + 0.004 + ew / 2.0);
        let (pf, keys): (Panel, &[Key]) = if s < 0.0 { (Panel::Efis, &panel_keys::EFIS) } else { (Panel::EfisR, &panel_keys::EFIS_R) };
        face.plate(m, c, 0.0, ew + 0.004, ph + 0.004, 0.004, 0.0, DARK, p);
        face.up(0.004).face_keys(m, c, 0.0, ew, ph, pf, keys, p);
        face.up(0.004).raised_keys(m, c, 0.0, ew, ph, pf, keys, p);
        // MASTER WARN (czerwona) nad MASTER CAUT (bursztynową), w garbie tuż za EFIS-em
        let w = s * (fw / 2.0 + 0.008 + ew + 0.032);
        for (b, mat) in [(0.026f32, WARN), (-0.026, CAUT)] {
            face.frame(m, w, b, 0.05, 0.044, 0.004, 0.004, 0.0, Mat::new(0x2a3036, 0.45), p);
            face.plate(m, w, b, 0.042, 0.036, 0.006, 0.0, mat, p);
        }
        // skrzydło bliżej środka: SIDESTICK PRIORITY (zielony przycisk), CHRONO, pokrętła
        let x0 = s * (s1 + 0.035);
        face.frame(m, x0, wb, 0.04, 0.036, 0.0035, 0.004, 0.0, Mat::new(0x2a3036, 0.45), p);
        face.plate(m, x0, wb, 0.033, 0.029, 0.006, 0.0, Mat::new(0x1c3a22, 0.5), p);
        face.plate(m, x0, wb + 0.006, 0.022, 0.003, 0.001, 0.006, Mat::new(0x5ee070, 0.3), p);
        face.up(0.0).knob(m, x0 + s * 0.045, wb, 0.008, 0.01, DKNOB, p);
        face.up(0.0).knob(m, x0 + s * 0.085, wb, 0.011, 0.016, DKNOB, p);
        face.up(0.0).knob(m, x0 + s * 0.135, wb, 0.012, 0.016, KNOB, p);
        face.up(0.0).knob(m, x0 + s * 0.18, wb, 0.009, 0.014, DKNOB, p);
        // skrzydło przy burcie: tabliczka A/C REG · SELCAL, czerwony przycisk, pokrętła oświetlenia
        let sep = s1 + 0.235;
        let xo = s * (sep + 0.05);
        face.plate(m, xo, wb, 0.08, 0.036, 0.002, 0.0, Mat::new(0x7d8d9c, 0.3), p);
        face.plate(m, xo, wb, 0.002, 0.026, 0.001, 0.002, LEGEND, p);
        let xr = xo + s * 0.065;
        if sep + 0.115 + 0.017 < hw0 - 0.006 {
            face.frame(m, xr, wb, 0.034, 0.03, 0.003, 0.004, 0.0, Mat::new(0x2a3036, 0.45), p);
            face.plate(m, xr, wb, 0.028, 0.024, 0.006, 0.0, Mat::new(0x8a1a16, 0.5), p);
        }
        // pokrętła oświetlenia, o ile mieszczą się na skrzydle przed burtą
        for (dx, r, mat) in [(0.047f32, 0.012f32, KNOB), (0.088, 0.008, DKNOB)] {
            if sep + 0.115 + dx + r < hw0 - 0.008 {
                face.up(0.0).knob(m, xr + s * dx, wb, r, 0.014, mat, p);
            }
        }
    }
}

/// Przód panelu ENG na blacie pulpitu (tuż za osłoną dźwigni ciągu) i tył panelu ECAM za nim (m od środka blatu).
// osłona dźwigni ciągu sięga do b = 0,17
const ENG_TOP: f32 = 0.168;

fn pedestal(m: &mut MeshBuilder, p: u32) {
    // obudowa dolnego ekranu (czoło pulpitu, mocno odchylone)
    let low = Pl::du(&DUS[5]);
    low.plate(m, 0.0, 0.0, 0.52, 0.3, 0.07, -0.1, PANEL, p);
    for s in [-1.0f32, 1.0] {
        low.plate(m, s * 0.225, 0.07, 0.05, 0.05, 0.004, -0.03, BLACK, p);
        low.knob(m, s * 0.225, -0.03, 0.012, 0.016, KNOB, p);
    }
    // bryła pulpitu: wąska z przodu pod ekranem, szersza pod blatem
    bx(m, [0.0, 0.22, -0.58], [0.27, 0.22, 0.07], PANEL, p);
    bx(m, [0.0, 0.195, -0.06], [0.34, 0.195, 0.45], PANEL, p);
    bx(m, [0.0, 0.1, 0.5], [0.3, 0.1, 0.12], DARK, p);
    // blat: lica paneli z ciemnymi szczelinami między nimi; po bokach od przodu klawiatura z podpórką dłoni (KCCU),
    // panel radiowy i panel tylny, w środku dźwignie ciągu, ENG MASTER i tył pulpitu – lica z tekstury
    let top = Pl::new(Vec3::new(0.0, 0.392, 0.0), Vec3::X, -Vec3::Z);
    // boki 0,2 m, środek 0,27 m – obok osłony dźwigni ciągu mieszczą się dźwignie hamulców (z lewej) i klap (z prawej)
    const W: f32 = 0.2;
    const A: f32 = 0.235;
    // granice rzędów po bokach (b): KCCU, panel radiowy, panel tylny – długości z proporcji lic
    let b1 = 0.47 - W / Panel::KccuL.aspect();
    let b2 = b1 - W / Panel::Rmp.aspect();
    let cells: [(f32, f32, f32, f32); 9] = [
        (-A, (0.47 + b1) / 2.0, W, 0.47 - b1),
        (A, (0.47 + b1) / 2.0, W, 0.47 - b1),
        (0.0, 0.37, 0.27, 0.2), // dźwignie ciągu
        (-A, (b1 + b2) / 2.0, W, b1 - b2),
        (A, (b1 + b2) / 2.0, W, b1 - b2),
        (0.0, 0.15, 0.27, 0.24), // ENG MASTER (z przodu), ECP
        (-A, (b2 - 0.31) / 2.0, W, b2 + 0.31),
        (A, (b2 - 0.31) / 2.0, W, b2 + 0.31),
        (0.0, -0.14, 0.27, 0.34),
    ];
    for (a, b, w, h) in cells {
        top.plate(m, a, b, w, h, 0.008, 0.0, FACE, p);
    }
    let top = top.up(0.008);
    for (k, (a, b, w, h)) in cells.into_iter().enumerate() {
        let f = [Some(Panel::KccuL), Some(Panel::KccuR), None, Some(Panel::Rmp), Some(Panel::Rmp), None, Some(Panel::Rear), Some(Panel::RearR), Some(Panel::Center)][k];
        match (k, f) {
            (6, Some(f)) => top.face_keys(m, a, b, w - 0.006, h - 0.006, f, &panel_keys::REAR, p),
            (7, Some(f)) => top.face_keys(m, a, b, w - 0.006, h - 0.006, f, &panel_keys::REAR_R, p),
            (8, Some(f)) => {
                // tył środka za panelem ECAM (SURV, hamulce i trym steru, przełączanie): lico w swoich proporcjach
                let cw = 0.264;
                let ch = cw / f.aspect();
                let front = ENG_TOP - cw / Panel::Eng.aspect() - cw / Panel::Ecp.aspect() - 0.003;
                top.face_keys(m, a, front - ch / 2.0, cw, ch, f, &panel_keys::CENTER, p);
            }
            (_, Some(f)) => top.face(m, a, b, w - 0.006, h - 0.006, f, 0.0005, p),
            _ => {}
        }
    }
    // podpórki dłoni z kulką nad czarnym polem lica KCCU (kapitan – pole bliżej burty, pierwszy oficer – bliżej środka)
    // jasnoszare podpórki dłoni (jak na zdjęciach A350)
    let rest = Mat::new(0x9aa3ab, 0.3).tex(T_LIGHT);
    for (s, u) in [(-1.0f32, 0.31f32), (1.0, 0.69)] {
        let (a, b) = (s * A + (u - 0.5) * W, 0.47 - 0.7 * (0.47 - b1));
        pillow(m, top.p(a, b, 0.018), Vec3::new(0.05, 0.022, 0.06), 0.55, Mat3::IDENTITY, rest, p);
        cyl(m, top.p(a, b + 0.035, 0.04), Vec3::Y, 0.012, 0.006, BLACK, p);
    }
    // obudowa dźwigni ciągu: łukowa osłona z dwiema szczelinami
    let (pz, py) = (THR[0][2], THR[0][1]);
    let arc_pt = |i: usize, r: (f32, f32)| {
        let a = std::f32::consts::PI * i as f32 / 14.0;
        (pz + r.0 * a.cos(), py + r.1 * a.sin())
    };
    let band = |w0: f32, w1: f32, r: (f32, f32), i0: usize, i1: usize| -> Vec<Vec<Vec3>> {
        (i0..=i1).map(|i| { let (z, y) = arc_pt(i, r); vec![ck(w0, y, z), ck(w1, y, z)] }).collect()
    };
    m.add(&strip(&band(-0.085, 0.085, (0.13, 0.11), 0, 14)), DARK, p);
    // szczeliny dźwigni w osłonie
    for t in THR {
        m.add(&strip(&band(t[0] - 0.011, t[0] + 0.011, (0.1315, 0.1115), 2, 12)), Mat::new(0x0c0e11, 0.05), p);
    }
    for s in [-1.0f32, 1.0] {
        let side: Vec<Vec3> = (0..=14).map(|i| { let a = std::f32::consts::PI * i as f32 / 14.0; let (sn, cs) = a.sin_cos(); ck(s * 0.085, py + 0.11 * sn, pz + 0.13 * cs) }).collect();
        let base: Vec<Vec3> = side.iter().map(|q| Vec3::new(q.x, FLOOR + 0.392, q.z)).collect();
        m.add(&strip(&[side, base]), Mat::new(0x3d434b, 0.05).tex(T_DARK), p);
    }
    // jak w A350: tuż za osłoną dźwigni ciągu panel ENG z dźwigniami ENG MASTER 1 i 2 i ENG START, za nim panel
    // sterowania ECAM, a dalej tył środka pulpitu (lica z tekstury)
    let cw = 0.264;
    let gh = cw / Panel::Eng.aspect();
    let gb = ENG_TOP - gh / 2.0;
    top.face_keys(m, 0.0, gb, cw, gh, Panel::Eng, &panel_keys::ENG, p);
    let ch = cw / Panel::Ecp.aspect();
    top.face_keys(m, 0.0, ENG_TOP - gh - ch / 2.0, cw, ch, Panel::Ecp, &panel_keys::ECP, p);
    // dźwignie ENG MASTER zbudowane w położeniu OFF (z tyłu szczeliny); ON – przestawione do przodu
    for (u, c) in [(70.0f32 / 270.0, Ctl::EngMaster1), (200.0 / 270.0, Ctl::EngMaster2)] {
        let (x, y) = (-cw / 2.0 + u * cw, gb + gh / 2.0 - 60.0 / 118.0 * gh);
        top.plate(m, x, y, 0.016, 0.042, 0.006, 0.0, BLACK, p);
        let lp = p | (c.node() << 16);
        let yo = y - 0.012;
        ck_ctl::register(c, ck_ctl::Frame { c: top.p(x, yo, 0.026), u: top.u, v: top.v, n: top.n, w: 0.016, h: 0.016, kind: Kind::Master, group: 255 });
        tube(m, top.p(x, yo, 0.004), top.p(x, yo, 0.03), 0.004, METAL, lp);
        top.plate(m, x, yo, 0.014, 0.012, 0.016, 0.026, DKNOB, lp);
    }
    // pokrętła paneli radiowych
    for a in [-A, A] {
        top.face_keys_only(m, a, (b1 + b2) / 2.0, W - 0.006, b1 - b2 - 0.006, &panel_keys::RMP, p);
    }
    // szczeliny dźwigni klap i hamulców aerodynamicznych (podziałka położeń jest na licach FLAPS i SPEED BRAKE)
    top.plate(m, FLAP_LEVER[0], -FLAP_LEVER[2], 0.012, 0.14, 0.004, 0.0, BLACK, p);
    top.plate(m, SPD_LEVER[0], -SPD_LEVER[2], 0.012, 0.12, 0.004, 0.0, BLACK, p);
}

fn consoles(m: &mut MeshBuilder, p: u32) {
    for s in [-1.0f32, 1.0] {
        // bryła konsoli: od kolumny pod skrajnym ekranem do tyłu, zewnętrzna ściana idzie za poszyciem
        let rows: Vec<Vec<Vec3>> = (0..=10)
            .map(|i| {
                let z = -0.62 + 0.9 * i as f32 / 10.0;
                let out = (skin_hw(z, 0.55) - GAP).min(1.2).max(0.8);
                let (a, b) = (s * 0.79, s * out);
                vec![ck(a, 0.0, z), ck(a, 0.55, z), ck(b, 0.55, z), ck(b, 0.0, z)]
            })
            .collect();
        let rows = if s > 0.0 { rows.into_iter().map(|r| r.into_iter().rev().collect()).collect() } else { rows };
        m.add(&Piece::loft(&rows, true), PANEL, p);
        let top = Pl::new(Vec3::new(s * 0.86, 0.552, -0.2), Vec3::X, -Vec3::Z);
        // sidestick: ciemna kwadratowa podstawa pod gumową osłoną (osłona i uchwyt – w `levers`)
        let st = STICK[if s < 0.0 { 0 } else { 1 }];
        let (sa, sb) = (st[0] - s * 0.86, -st[2] - 0.2);
        top.plate(m, sa, sb, 0.15, 0.15, 0.003, 0.0, Mat::new(0x2b2f34, 0.5).tex(T_DARK), p);
        // podłokietnik za sidestickiem
        pillow(m, Vec3::new(s * 0.86, 0.6, -0.12), Vec3::new(0.05, 0.035, 0.16), 0.35, Mat3::IDENTITY, SEAT, p);
        // panel z przyciskami przed sidestickiem, od strony pulpitu
        let kl = 0.1 / Panel::SideKeys.aspect();
        top.plate(m, -s * 0.02, 0.27 + kl / 2.0, 0.106, kl + 0.006, 0.006, 0.0, DARK, p);
        top.face(m, -s * 0.02, 0.27 + kl / 2.0, 0.1, kl, Panel::SideKeys, 0.0065, p);
        // kierownica przedniego koła (tiller) przed sidestickiem, przy burcie
        tiller(m, Vec3::new(s * 0.95, 0.552, -0.52), p);
        // stolik (wysuwany blat) z tyłu konsoli
        let tlen = 0.2 / Panel::Table.aspect();
        top.plate(m, 0.0, -0.18, 0.206, tlen + 0.006, 0.01, 0.003, LIGHT, p);
        top.face(m, 0.0, -0.18, 0.2, tlen, Panel::Table, 0.0135, p);
        // skrzynka maski tlenowej
        bx(m, [s * 1.0, 0.62, 0.15], [0.07, 0.07, 0.1], Mat::new(0x58616b, 0.3).tex(T_DARK), p);
        bx(m, [s * 0.93, 0.66, 0.15], [0.002, 0.03, 0.05], Mat::new(0xe9ecef, 0.3), p);
    }
}

/// Tiller: zagłębienie w pulpicie, nieruchoma podstawa z pomarańczową podziałką skrętu (co 5° do 75° w obie
/// strony, biała kreska w środku), na niej piasta z wygiętą rączką zakończoną pionową gałką i przycisk
/// odłączenia pedałów pośrodku. `c` – środek na wierzchu konsoli.
fn tiller(m: &mut MeshBuilder, c: Vec3, p: u32) {
    let amber = Mat::new(0xf5a524, 0.4);
    let base = Mat::new(0x22262b, 0.35);
    // zagłębienie (ciemny pierścień) i podstawa
    cyl(m, c + Vec3::Y * 0.002, Vec3::Y, 0.062, 0.004, BLACK, p);
    cyl(m, c + Vec3::Y * 0.006, Vec3::Y, 0.055, 0.008, base, p);
    let ytop = 0.0101;
    for i in 0..31 {
        let deg = -75.0 + 5.0 * i as f32;
        let big = deg as i32 % 10 == 0 || deg.abs() > 74.0;
        let a = deg.to_radians();
        // 0° – do przodu (−z), w prawo dodatnie
        let dir = Vec3::new(a.sin(), 0.0, -a.cos());
        let (r0, r1) = (if big { 0.04 } else { 0.044 }, 0.051);
        let r = Mat3::from_rotation_y(-a);
        let mat = if i == 15 { Mat::new(0xf2f4f6, 0.4) } else { amber };
        obox(m, c + dir * ((r0 + r1) / 2.0) + Vec3::Y * ytop, r, Vec3::new(if big { 0.0012 } else { 0.0008 }, 0.0006, (r1 - r0) / 2.0), mat, p);
    }
    // piasta z białym wskaźnikiem
    let knob = Mat::new(0x1d2125, 0.45);
    cyl(m, c + Vec3::Y * 0.018, Vec3::Y, 0.019, 0.016, knob, p);
    obox(m, c + Vec3::new(0.0, 0.0265, -0.016), Mat3::IDENTITY, Vec3::new(0.0012, 0.0006, 0.003), Mat::new(0xf2f4f6, 0.4), p);
    // rączka: od piasty wygięta do przodu i w lewo, zwęża się ku gałce
    let pts = [Vec3::new(0.0, 0.02, -0.008), Vec3::new(-0.011, 0.022, -0.022), Vec3::new(-0.008, 0.024, -0.034), Vec3::new(0.0, 0.025, -0.041)];
    for (k, w) in pts.windows(2).enumerate() {
        tube(m, c + w[0], c + w[1], 0.0075 - 0.0012 * k as f32, knob, p);
    }
    // gałka do kręcenia jedną ręką
    let g = c + Vec3::new(0.002, 0.042, -0.041);
    cyl(m, g, Vec3::Y, 0.0075, 0.036, knob, p);
    cyl(m, g + Vec3::Y * 0.018, Vec3::Y, 0.0065, 0.003, Mat::new(0x3a4047, 0.6), p);
    // przycisk odłączenia pedałów (nie obraca się z piastą)
    cyl(m, c + Vec3::Y * 0.028, Vec3::Y, 0.011, 0.004, Mat::new(0x121417, 0.5), p);
    cyl(m, c + Vec3::Y * 0.0305, Vec3::Y, 0.009, 0.002, Mat::new(0x2a2e33, 0.5), p);
}

fn seat(m: &mut MeshBuilder, x: f32, p: u32) {
    // podstawa na szynach
    for k in [-1.0f32, 1.0] {
        bx(m, [x + k * 0.12, 0.012, -0.1], [0.02, 0.012, 0.45], METAL, p);
    }
    // słup fotela wyższy o 1,5 wysokości podłokietnika – siedzisko i wszystko nad nim podniesione o tyle samo
    let h = 0.09;
    // obudowa podstawy wypełnia całą przestrzeń między pulpitem (0,34 m od osi) a konsolą (0,79 m) – bez szpar
    let (x0, x1) = (0.345 * x.signum(), 0.785 * x.signum());
    bx(m, [(x0 + x1) / 2.0, 0.16 + h / 2.0, -0.08], [(x1 - x0).abs() / 2.0, 0.14 + h / 2.0, 0.2], DARK, p);
    // siedzisko i oparcie z futrzanymi pokrowcami; oparcie odchylone górą do tyłu (ok. 14°)
    pillow(m, Vec3::new(x, 0.4 + h, -0.1), Vec3::new(0.205, 0.07, 0.24), 0.3, Mat3::IDENTITY, SEAT, p);
    pillow(m, Vec3::new(x, 0.47 + h, -0.11), Vec3::new(0.175, 0.025, 0.21), 0.35, Mat3::IDENTITY, FLEECE, p);
    let back = rx(0.25);
    // n – przód oparcia (ku panelowi), bc – środek oparcia; punkt na oparciu: w bok, w górę, ku przodowi
    let n = back * -Vec3::Z;
    let bc = Vec3::new(x, 0.9 + h, 0.24);
    let on = |dx: f32, up: f32, fwd: f32| bc + back * Vec3::new(dx, up, 0.0) + n * fwd;
    pillow(m, bc, Vec3::new(0.215, 0.4, 0.065), 0.3, back, SEAT, p);
    pillow(m, on(0.0, -0.02, 0.06), Vec3::new(0.17, 0.33, 0.02), 0.35, back, FLEECE, p);
    // tył oparcia: ciemna plastikowa skorupa z kieszenią
    pillow(m, on(0.0, 0.0, -0.06), Vec3::new(0.205, 0.39, 0.02), 0.25, back, DARK, p);
    obox(m, on(0.0, -0.18, -0.083), back, Vec3::new(0.15, 0.1, 0.006), Mat::new(0x2a2e33, 0.5), p);
    // zagłówek złączony z górą oparcia, z poduszką z przodu
    pillow(m, on(0.0, 0.47, 0.0), Vec3::new(0.15, 0.11, 0.06), 0.4, back, SEAT, p);
    pillow(m, on(0.0, 0.46, 0.05), Vec3::new(0.12, 0.075, 0.018), 0.4, back, FLEECE, p);
    // podłokietniki
    for k in [-1.0f32, 1.0] {
        pillow(m, Vec3::new(x + k * 0.235, 0.65 + h, -0.02), Vec3::new(0.03, 0.03, 0.17), 0.4, Mat3::IDENTITY, SEAT, p);
        tube(m, Vec3::new(x + k * 0.235, 0.63 + h, 0.14), on(k * 0.215, -0.28, 0.0), 0.015, DARK, p);
    }
    // pasy: barkowe wychodzą z przodu oparcia pod zagłówkiem i schodzą do klamry, biodrowe od boków siedziska
    let buckle = Vec3::new(x, 0.53 + h, -0.08);
    for k in [-1.0f32, 1.0] {
        let a = on(k * 0.08, 0.33, 0.085);
        let b = on(k * 0.075, 0.02, 0.085);
        tube(m, a, b, 0.012, STRAP, p);
        tube(m, b, buckle, 0.012, STRAP, p);
        tube(m, Vec3::new(x + k * 0.18, 0.48 + h, 0.05), buckle, 0.012, STRAP, p);
    }
    cyl(m, buckle, Vec3::new(0.0, 0.3, 1.0).normalize(), 0.035, 0.012, METAL, p);
}

fn overhead(m: &mut MeshBuilder, p: u32) {
    // panel górny pochylony nad głowami: przód nad osłoną, tył w suficie; trzyma się pod poszyciem
    const HW: f32 = 0.58;
    let y_at = |z: f32| (1.4 + (z + 0.58) * 0.44).min(skin_top(z, HW + 0.02) - GAP);
    let zs: Vec<f32> = (0..=26).map(|i| -0.58 + 1.3 * i as f32 / 26.0).collect();
    let rows: Vec<Vec<Vec3>> = zs.iter().map(|&z| { let y = y_at(z); vec![ck(-HW, y, z), ck(HW, y, z)] }).collect();
    m.add(&strip(&rows), DARK, p);
    // lico z tekstury: trzy kolumny bloków z przełącznikami (ELEC, APU, AIR, FUEL, ANTI ICE, ENG FIRE, światła),
    // na całej długości panelu; góra obrazu ku tyłowi (pilot patrzący w górę ma tam górę widoku, więc napisy
    // czyta prosto), dół – ku szybom; szerokość z proporcji lica
    let mut len = vec![0.0f32];
    for w in zs.windows(2) {
        let (a, b) = (Vec3::new(0.0, y_at(w[0]), w[0]), Vec3::new(0.0, y_at(w[1]), w[1]));
        len.push(len.last().unwrap() + a.distance(b));
    }
    let total = *len.last().unwrap();
    let hw = (total * Panel::Overhead.aspect() / 2.0).min(HW - 0.07);
    let mut face = Piece::default();
    let mut cols = Vec::new();
    for (k, &z) in zs.iter().enumerate() {
        let y = y_at(z) - 0.004;
        for (u, x) in [(0.0f32, -hw), (1.0, hw)] {
            face.pos.push(ck(x, y, z));
            cols.push(Mat::panel(Panel::Overhead as u8, u, len[k] / total, 0.3));
        }
    }
    for k in 0..zs.len() as u32 - 1 {
        let (a, b) = (2 * k, 2 * k + 2);
        face.idx.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
    }
    face.cols = Some(cols.clone());
    m.add(&face, cols[0], p);
    // przyciski, pokrętła i przełączniki w otworach lica (położenia wykryte na teksturze, podpisy są na licu)
    let at_len = |l: f32| -> f32 {
        let k = len.windows(2).position(|w| l <= w[1]).unwrap_or(len.len() - 2);
        let t = ((l - len[k]) / (len[k + 1] - len[k]).max(1e-6)).clamp(0.0, 1.0);
        zs[k] + (zs[k + 1] - zs[k]) * t
    };
    for key in &panel_keys::OVERHEAD {
        let z = at_len((1.0 - key.v) * total);
        let (y0, y1) = (y_at(z - 0.01), y_at(z + 0.01));
        let aft = Vec3::new(0.0, y1 - y0, 0.02).normalize();
        // osie na licu: v ku tyłowi (góra napisów), normalna w dół, ku pilotom
        let pl = Pl::new(Vec3::new(-hw + key.u * 2.0 * hw, y_at(z) - 0.004, z), Vec3::X, aft);
        let (w, h) = (key.w * 2.0 * hw, key.h * total);
        // element nazwany (używany w scenach): własna bryła i legenda; bez nazwy – legendy grup
        let tagged = Ctl::from_tag(key.tag);
        if let Some(c) = tagged {
            ck_ctl::register(c, ck_ctl::Frame { c: pl.o, u: pl.u, v: pl.v, n: pl.n, w, h, kind: ck_ctl::kind_of_key(key.kind), group: key.group });
        }
        let lit = |g: u8| match tagged {
            Some(c) => p | (c.lit_node() << 16),
            None => p | (node::CK_LIGHT[g as usize] << 16),
        };
        let p = tagged.map(|c| p | (c.node() << 16)).unwrap_or(p);
        let pl = &pl;
        match key.kind {
            0 => {
                // jasna obwódka; czarne lico z legendami FAULT / OFF jest na teksturze, w środku obwódki
                pl.frame(m, 0.0, 0.0, w, h, w * 0.11, 0.005, 0.0, BEZEL, p);
                if key.group < 8 || tagged.is_some() {
                    let n = [Nak::LegOn, Nak::LegAvail, Nak::LegFire, Nak::LegAlign][if key.legend < 4 { key.legend } else { 0 } as usize];
                    pl.legend(m, 0.0, -h * 0.2, h * 0.3, n, 0.0015, lit(key.group));
                    if tagged.is_some() {
                        // czarne lico przycisku nad teksturą (wciska się razem z obwódką)
                        pl.plate(m, 0.0, 0.0, w * 0.76, h * 0.76, 0.0012, 0.0, CAP, p);
                    }
                }
            }
            4 => {
                // przezroczysta czerwona osłona (klapka) nad przyciskiem: ramka i zawias od strony napisu
                pl.frame(m, 0.0, 0.0, w, h, w * 0.12, 0.007, 0.0, RED, p);
                pl.plate(m, 0.0, h * 0.44, w, h * 0.12, 0.003, 0.007, RED, p);
            }
            3 => {
                // uchwyt gaszenia pożaru: czerwona rękojeść nad licem, w scenariuszu świeci FIRE
                pl.frame(m, 0.0, 0.0, w, h, h * 0.1, 0.014, 0.0, Mat::new(0xc22a1f, 0.55), p);
                pl.plate(m, 0.0, h * 0.35, w * 0.6, h * 0.08, 0.004, 0.014, Mat::new(0xc8c8c4, 0.4), p);
                if key.group < 8 || tagged.is_some() {
                    pl.legend(m, 0.0, 0.0, h * 0.34, Nak::LegFire, 0.0015, lit(key.group));
                }
            }
            1 | 5 => {
                // pokrętło: jasne (selektory) albo ciemne (LOGO), z kreską wskaźnika
                let r = w * 0.43;
                let mat = if key.kind == 1 { KNOB } else { DKNOB };
                cyl(m, pl.p(0.0, 0.0, 0.004), pl.n, r, 0.008, mat, p);
                pl.plate(m, 0.0, r * 0.5, r * 0.2, r * 0.9, 0.0015, 0.008, if key.kind == 1 { CAP } else { LEGEND }, p);
            }
            12 => {
                // okrągły przycisk testu / resetu: czarny grzybek w jasnym pierścieniu z tekstury
                cyl(m, pl.p(0.0, 0.0, 0.0025), pl.n, w * 0.34, 0.005, Mat::new(0x101113, 0.6), p);
            }
            _ => {
                // przełącznik dźwigienkowy: w górę napisów – ON; grupy NAV · BEACON i SEAT BELTS przestawiane w scenariuszu
                let r = w * 0.5;
                cyl(m, pl.p(0.0, 0.0, 0.0015), pl.n, r * 0.45, 0.003, METAL, p);
                let lever = |m: &mut MeshBuilder, dir: f32, part: u32| {
                    tube(m, pl.p(0.0, 0.0, 0.002), pl.p(0.0, dir * r * 0.75, r * 2.0), r * 0.17, METAL, part);
                    cyl(m, pl.p(0.0, dir * r * 0.78, r * 2.05), pl.n, r * 0.24, r * 0.25, METAL, part);
                };
                if tagged.is_some() {
                    // dźwignia na własnym węźle, zbudowana prosto – obraca ją scena
                    tube(m, pl.p(0.0, 0.0, 0.002), pl.p(0.0, 0.0, r * 2.1), r * 0.17, METAL, p);
                    cyl(m, pl.p(0.0, 0.0, r * 2.15), pl.n, r * 0.24, r * 0.25, METAL, p);
                } else {
                    lever(m, -1.0, p);
                }
            }
        }
    }
    // kratki wentylacji po bokach
    let at = |z: f32| -> Pl {
        let (y0, y1) = (y_at(z - 0.02), y_at(z + 0.02));
        let v = Vec3::new(0.0, y1 - y0, 0.04).normalize();
        // normalna w dół, ku pilotom
        Pl::new(Vec3::new(0.0, y_at(z) - 0.006, z), Vec3::X, v)
    };
    for s in [-1.0f32, 1.0] {
        let pl = at(-0.2);
        for k in 0..6 {
            pl.plate(m, s * (HW - 0.03), -0.1 + k as f32 * 0.035, 0.03, 0.012, 0.012, 0.0, BLACK, p);
        }
    }
}

fn rear_wall(m: &mut MeshBuilder, p: u32) {
    // tylna ściana z drzwiami do kabiny (wycięta do kształtu poszycia)
    let z = 1.05;
    let x = EYE_X + z;
    let th_floor = fus_theta(x, FLOOR);
    for s in [-1.0f32, 1.0] {
        let rim: Vec<Vec3> = (0..=24).map(|i| { let q = fus_pt(x, th_floor * i as f32 / 24.0, -0.03); Vec3::new(q.x, q.y, q.z * s) }).collect();
        let foot: Vec<Vec3> = rim.iter().map(|q| Vec3::new(q.x, FLOOR, q.z)).collect();
        m.add(&strip(&[rim, foot]), WALL, p);
    }
    bx(m, [0.0, 0.98, z - 0.022], [0.38, 0.96, 0.006], Mat::new(0x6d747d, 0.3), p);
    bx(m, [0.3, 1.0, z - 0.03], [0.012, 0.03, 0.01], METAL, p);
    bx(m, [0.0, 1.62, z - 0.03], [0.08, 0.05, 0.004], BLACK, p);
}

fn levers(m: &mut MeshBuilder, p: u32) {
    // sidesticki według zdjęć i renderów A350: gumowa osłona z czterech płaskich stopni, lśniący kwadratowy
    // kołnierz, uchwyt pochylony do przodu z dużą głowicą; na głowicy rombowa płytka z dwiema śrubami i kopułką,
    // od strony kciuka czerwony przycisk (odłączenie autopilota / pierwszeństwo) w zagłębieniu, z przodu płaskie
    // czoło i zakrzywiony spust radia (PTT) pod palec wskazujący, z boku mały przycisk
    for (i, s) in STICK.iter().enumerate() {
        let part = p | (node::CK_STICK[i] << 16);
        let o = Vec3::from_array(*s);
        // strona kciuka – ku środkowi kokpitu (kapitan trzyma lewą ręką, pierwszy oficer prawą)
        let ib = if i == 0 { 1.0 } else { -1.0 };
        let rubber = Mat::new(0x1b1d20, 0.6);
        let gloss = Mat::new(0x07080a, 0.06);
        let add = |m: &mut MeshBuilder, rows: &[Vec<Vec3>], mat: Mat| m.add(&Piece::loft(rows, true).transformed(ckv), mat, part);
        // punkt w układzie drążka: w bok (x), wysokość (y), do przodu (f)
        let at = |x: f32, y: f32, f: f32| o + Vec3::new(x, y, -f);
        // osłona: cztery płaskie stopnie, lekko wydłużone w osi przód–tył
        for (j, hw) in [0.066f32, 0.056, 0.047, 0.038].into_iter().enumerate() {
            let y0 = 0.006 + 0.01 * j as f32;
            let sq = |h: f32, y: f32| rounded_sq(o + Vec3::Y * y, h, h * 1.08, h * 0.3);
            add(m, &[sq(hw, y0), sq(hw, y0 + 0.006), sq(hw - 0.003, y0 + 0.0095), sq(hw - 0.008, y0 + 0.01)], rubber);
        }
        // lśniący kwadratowy kołnierz i wyoblone przejście w trzon
        add(m, &[rounded_sq(o + Vec3::Y * 0.045, 0.03, 0.03, 0.007), rounded_sq(o + Vec3::Y * 0.049, 0.03, 0.03, 0.007), rounded_sq(o + Vec3::Y * 0.0525, 0.026, 0.026, 0.008)], gloss);
        add(m, &[ring(at(0.0, 0.052, 0.0), Vec3::X, -Vec3::Z, 0.019, 0.02, 1.0), ring(at(0.0, 0.056, 0.0), Vec3::X, -Vec3::Z, 0.0145, 0.0155, 1.0), ring(at(0.0, 0.062, 0.001), Vec3::X, -Vec3::Z, 0.0125, 0.0138, 1.0)], gloss);
        // trzon: przekroje wzdłuż osi pochylonej coraz bardziej do przodu (wysokość, wysunięcie, pochylenie, pół szerokości, pół głębokości)
        let shaft = [
            (0.058f32, 0.0f32, 0.0f32, 0.0125f32, 0.0138f32),
            (0.078, 0.004, 0.22, 0.012, 0.014),
            (0.100, 0.012, 0.36, 0.0125, 0.0155),
            (0.122, 0.022, 0.42, 0.0135, 0.017),
            (0.143, 0.031, 0.42, 0.016, 0.019),
            (0.160, 0.037, 0.4, 0.017, 0.019),
        ];
        let rows: Vec<Vec<Vec3>> = shaft
            .iter()
            .map(|&(y, f, t, hx, hz)| {
                let r = Mat3::from_rotation_x(-t);
                ring(at(0.0, y, f), r * Vec3::X, r * -Vec3::Z, hx, hz, 0.8)
            })
            .collect();
        add(m, &rows, gloss);
        // głowica: bryła wzdłuż osi przód–tył, z tyłu zaokrąglona, z przodu ścięta
        let head = [
            (0.012f32, 0.162f32, 0.007f32, 0.011f32),
            (0.018, 0.163, 0.017, 0.02),
            (0.032, 0.164, 0.0215, 0.0235),
            (0.052, 0.165, 0.0225, 0.0235),
            (0.070, 0.166, 0.021, 0.022),
            (0.082, 0.167, 0.0175, 0.0195),
            (0.0865, 0.167, 0.012, 0.014),
        ];
        let rows: Vec<Vec<Vec3>> = head.iter().map(|&(f, y, hx, hy)| ring(at(0.0, y, f), Vec3::X, -Vec3::Y, hx, hy, 0.55)).collect();
        add(m, &rows, gloss);
        let top = 0.1885;
        // rombowa płytka na wierzchu (od strony zewnętrznej): obwódka, płytka, kopułka i dwie śruby na rogach
        let (px, pf) = (-ib * 0.007, 0.05);
        let dia = |y: f32, l: f32, w: f32| ring(at(px, y, pf), Vec3::X, -Vec3::Z, w, l, 1.7);
        add(m, &[dia(top - 0.002, 0.026, 0.0125), dia(top + 0.0008, 0.026, 0.0125), dia(top + 0.001, 0.0235, 0.011)], Mat::new(0x101215, 0.15));
        add(m, &[dia(top + 0.0005, 0.0225, 0.0105), dia(top + 0.0016, 0.0225, 0.0105)], gloss);
        pillow(m, at(px, top + 0.0016, pf), Vec3::new(0.0065, 0.0028, 0.0075), 0.9, Mat3::IDENTITY, gloss, part);
        for df in [-0.016f32, 0.016] {
            cyl(m, at(px, top + 0.0018, pf + df), Vec3::Y, 0.0026, 0.001, METAL, part);
            obox(m, at(px, top + 0.0024, pf + df), Mat3::from_rotation_y(0.785), Vec3::new(0.0018, 0.0002, 0.0004), Mat::new(0x30343a, 0.5), part);
        }
        // czerwony przycisk od strony kciuka: zagłębienie, czarna oprawka i sterczący czerwony walec
        let bn = Vec3::new(ib * 0.35, 1.0, 0.1).normalize();
        let bp = at(ib * 0.0155, top - 0.004, 0.038);
        cyl(m, bp, bn, 0.0075, 0.002, Mat::new(0x030304, 0.4), part);
        cyl(m, bp + bn * 0.0015, bn, 0.0055, 0.0025, Mat::new(0x121316, 0.2), part);
        cyl(m, bp + bn * 0.0055, bn, 0.0042, 0.007, Mat::new(0xff3b1f, 0.35), part);
        // płaskie czoło głowicy z małym otworem
        obox(m, at(0.0, 0.166, 0.0875), Mat3::IDENTITY, Vec3::new(0.0105, 0.012, 0.0012), Mat::new(0x101215, 0.2), part);
        cyl(m, at(0.0, 0.17, 0.089), -Vec3::Z, 0.0012, 0.0006, Mat::new(0x000000, 0.5), part);
        // spust radia: zakrzywione „pióro” zwisające spod czoła, zwężające się ku dołowi
        // (wysunięcie, wysokość, pół szerokości, pół grubości) wzdłuż łuku od głowicy w dół
        let trig = [(0.083f32, 0.156f32, 0.0095f32, 0.005f32), (0.086, 0.145, 0.0085, 0.0045), (0.0865, 0.135, 0.007, 0.0038), (0.084, 0.125, 0.0052, 0.003), (0.079, 0.116, 0.0034, 0.0022), (0.074, 0.111, 0.0015, 0.0012)];
        let rows: Vec<Vec<Vec3>> = (0..trig.len())
            .map(|k| {
                let (f, y, hw, ht) = trig[k];
                let (a, b) = (trig[k.saturating_sub(1)], trig[(k + 1).min(trig.len() - 1)]);
                let d = (at(0.0, b.1, b.0) - at(0.0, a.1, a.0)).normalize();
                ring(at(0.0, y, f), Vec3::X, d.cross(Vec3::X), hw, ht, 0.8)
            })
            .collect();
        add(m, &rows, gloss);
        // mały przycisk z boku głowicy (od strony zewnętrznej)
        cyl(m, at(-ib * 0.0225, 0.168, 0.062), Vec3::new(-ib, 0.0, 0.0), 0.0022, 0.001, Mat::new(0x1a1c20, 0.3), part);
    }
    // dźwignie ciągu: płaskie ramię i czarna rękojeść
    for (i, t) in THR.iter().enumerate() {
        let part = p | (node::CK_THR[i] << 16);
        let o = Vec3::from_array(*t);
        let k = if i == 0 { -1.0 } else { 1.0 };
        obox(m, o + Vec3::new(0.0, 0.09, 0.0), Mat3::IDENTITY, Vec3::new(0.008, 0.09, 0.012), METAL, part);
        pillow(m, o + Vec3::new(k * 0.006, 0.2, -0.01), Vec3::new(0.022, 0.03, 0.035), 0.35, Mat3::IDENTITY, BLACK, part);
        bx(m, [o.x + k * 0.006, 0.2 + o.y, o.z + 0.028], [0.012, 0.012, 0.006], Mat::new(0xcfd4d9, 0.4), part);
    }
    // dźwignia klap: białe pokrętło w kształcie klapy
    let fp = p | (node::CK_FLAP << 16);
    let f = Vec3::from_array(FLAP_LEVER);
    tube(m, f, f + Vec3::Y * 0.06, 0.006, METAL, fp);
    pillow(m, f + Vec3::new(0.0, 0.07, 0.0), Vec3::new(0.022, 0.012, 0.03), 0.4, Mat3::IDENTITY, KNOB, fp);
    // dźwignia hamulców aerodynamicznych: szara rękojeść w kształcie litery T
    let sp = p | (node::CK_SPD << 16);
    let s = Vec3::from_array(SPD_LEVER);
    tube(m, s, s + Vec3::Y * 0.06, 0.006, METAL, sp);
    pillow(m, s + Vec3::new(0.0, 0.068, 0.0), Vec3::new(0.02, 0.01, 0.014), 0.4, Mat3::IDENTITY, Mat::new(0x8a939c, 0.4), sp);
}

/// Stan ruchomych części kokpitu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CkPose {
    /// Sidestick: wychylenie w bok (w prawo +) i w przód/tył (do siebie +), −1–1.
    pub stick: (f32, f32),
    /// Dźwignie ciągu 0 (IDLE) – 1 (TOGA), klapy 0–1, hamulce aerodynamiczne 0–1.
    pub thr: f32,
    pub flap: f32,
    pub spd: f32,
    /// Zapalone grupy legend panelu górnego (BAT, EXT PWR, APU, pompy paliwa, ADIRS, NAV i BEACON, SIGNS, ENG FIRE).
    pub ovh: [bool; 8],
    /// Elementy sterujące używane w scenach (przyciski, pokrętła, przełączniki, dźwignie podwozia i ENG MASTER).
    pub ctl: [CtlSt; ck_ctl::N],
}

impl Default for CkPose {
    fn default() -> Self {
        Self { stick: (0.0, 0.0), thr: 0.0, flap: 0.0, spd: 0.0, ovh: [false; 8], ctl: [CtlSt::default(); ck_ctl::N] }
    }
}

/// Macierze ruchomych części kokpitu.
pub fn pose(out: &mut [Mat4], c: &CkPose) {
    let rot_at = |piv: [f32; 3], m: Mat4| {
        let p = ck(piv[0], piv[1], piv[2]);
        Mat4::from_translation(p) * m * Mat4::from_translation(-p)
    };
    for (i, s) in STICK.iter().enumerate() {
        // w układzie samolotu: w bok – obrót wokół osi x samolotu, do siebie – wokół osi z
        let m = Mat4::from_rotation_x(c.stick.0 * 0.32) * Mat4::from_rotation_z(-c.stick.1 * 0.3);
        out[node::CK_STICK[i] as usize] = rot_at(*s, m);
    }
    for (i, t) in THR.iter().enumerate() {
        out[node::CK_THR[i] as usize] = rot_at(*t, Mat4::from_rotation_z(0.9 * (c.thr - 0.35)));
    }
    out[node::CK_FLAP as usize] = rot_at(FLAP_LEVER, Mat4::from_rotation_z(0.6 * (c.flap - 0.5)));
    out[node::CK_SPD as usize] = rot_at(SPD_LEVER, Mat4::from_rotation_z(-0.6 * c.spd));
    // zgaszone legendy znikają (zerowa skala)
    for (k, on) in c.ovh.iter().enumerate() {
        out[node::CK_LIGHT[k] as usize] = if *on { Mat4::IDENTITY } else { Mat4::from_scale(Vec3::ZERO) };
    }
    for (k, g) in [5usize, 6].into_iter().enumerate() {
        out[node::CK_UNLIT[k] as usize] = if c.ovh[g] { Mat4::from_scale(Vec3::ZERO) } else { Mat4::IDENTITY };
    }
    // przełączniki grup NAV · BEACON i SEAT BELTS w scenariuszu uruchamiania kokpitu: w górę razem z grupą
    let mut st = c.ctl;
    for (ctl, g) in [(Ctl::Beacon, 5usize), (Ctl::Nav, 5), (Ctl::SeatBelts, 6)] {
        if c.ovh[g] {
            st[ctl as usize].pos = 1.0;
        }
    }
    ck_ctl::pose(out, &st, &c.ovh);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Żaden element kokpitu nie wychodzi przez poszycie nosa.
    #[test]
    fn cockpit_stays_inside_skin() {
        let mut m = MeshBuilder::default();
        build(&mut m);
        let mut worst = (0.0f32, Vec3::ZERO);
        for v in m.verts.iter().map(|v| Vec3::from_array(v.pos)) {
            let (yc, h, _) = crate::model::a350::fus_sec(v.x);
            let over = if v.y > yc + h { v.y - yc - h } else if v.y < yc - h { 0.0 } else { v.z.abs() - fus_pt(v.x, fus_theta(v.x, v.y), 0.0).z };
            if over > worst.0 {
                worst = (over, v);
            }
        }
        assert!(worst.0 <= 0.0, "wystaje {:.3} m w {:?}", worst.0, worst.1);
    }
}
