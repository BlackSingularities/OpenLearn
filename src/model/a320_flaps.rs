//! Klapy A320 i ich napęd, rysowane od zera według zdjęć i schematu przekroju prowadnicy (Wikimedia Commons).
//!
//! Silnik hydrauliczny klap stoi we wnęce podwozia głównego i kręci długim wałem wzdłuż obu skrzydeł. Przy każdej
//! prowadnicy przekładnia zamienia szybki obrót wału na powolny ruch korby. Korba pcha ramię klapy, a klapa jedzie
//! na wózku po pochyłej szynie: najpierw prawie tylko do tyłu, potem coraz bardziej w dół. Tył owiewki opada razem
//! z nią, ciągnięty dźwignią.
//!
//! Ruch liczy się z tej geometrii (`Track::solve`): kąt korby → miejsce wózka na szynie → wychylenie klapy.
//! Miejsca na prowadnicy są w metrach od sworznia klapy na wózku: `x` do tyłu, `y` w górę.

use std::f32::consts::{PI, TAU};

use glam::{Mat4, Vec2, Vec3};

use super::a320::{flap_nose_x, flap_pt, hinge, node, pt, wing_chord, wing_le, wing_pt, wing_te, Part, PlaneState, FLAP_IN, FLAP_OUT, WING_KINK};
use super::a320_apu::sweep;
use crate::geom::{lin, Mat, MeshBuilder, Piece};

/// Węzły (pary lewy, prawy, po trzy prowadnice): przednia część owiewki, korba, wózek, dźwignia owiewki, cięgna.
pub const N_FAIR: u32 = 260;
const N_CRANK: u32 = 266;
const N_CAR: u32 = 272;
const N_LEVER: u32 = 278;
const N_ROD: u32 = 284;
const N_LINK: u32 = 290;

const BEAM: Mat = Mat::new(0xc6cac6, 0.40);
const BEAM_D: Mat = Mat::new(0xa9aea8, 0.36);
const RAIL: Mat = Mat::metal(0xc9ced2, 0.8);
const BODY: Mat = Mat::new(0x8d9484, 0.42);
const STEEL: Mat = Mat::metal(0x7f858b, 0.6);
const CHROME: Mat = Mat::metal(0xd6dade, 0.85);
const WHITE: Mat = Mat::new(0xe4e6e4, 0.45);
const BLUE: Mat = Mat::new(0x3464b4, 0.45);
const ARM: Mat = Mat::new(0xb9bcae, 0.42);
const BRONZE: Mat = Mat::metal(0xb08a48, 0.55);
const DARK: Mat = Mat::new(0x24272b, 0.35);
const HOLE: Mat = Mat::new(0x14161a, 0.15);
const HYD_G: Mat = Mat::new(0x3f9a50, 0.45);
const HYD_Y: Mat = Mat::new(0xd0a52c, 0.45);
const TAG: Mat = Mat::new(0xe5c62f, 0.4);

/// Prowadnice pod owiewkami: z od osi samolotu, skala mechanizmu (m na jednostkę schematu), klapa zewnętrzna?
/// (Pierwsza prowadnica klapy wewnętrznej jest schowana w kadłubie i nie ma owiewki.)
pub const TRACKS: [(f32, f32, bool); 3] = [(4.88, 0.00264, false), (8.29, 0.00228, true), (11.92, 0.00228, true)];
/// Spłaszczenie schematu w pionie – prawdziwe owiewki są niższe niż na rysunku.
const FLAT: f32 = 0.72;
/// Odsunięcie górnych ramion dźwigni owiewki od środka (m).
const J_SIDE: f32 = 0.017;
/// Odsunięcie płaszczyzny korby od szyny (m).
const SIDE: f32 = 0.088;

/// Położenia dźwigni 0, 1, 1+F, 2, 3, FULL: sloty i klapy (stopnie, silniki CFM56).
pub const STEPS: [(f32, f32, f32); 6] = [(0.0, 0.0, 0.0), (0.2, 18.0, 0.0), (0.4, 18.0, 10.0), (0.6, 22.0, 15.0), (0.8, 22.0, 20.0), (1.0, 27.0, 35.0)];

/// Wychylenie slotów (stopnie) dla położenia `f` 0–1.
pub fn slat_deg(f: f32) -> f32 {
    step(f, |s| s.1)
}
fn step(f: f32, g: impl Fn(&(f32, f32, f32)) -> f32) -> f32 {
    let f = f.clamp(0.0, 1.0);
    let i = STEPS.iter().position(|s| s.0 >= f).unwrap_or(5).max(1);
    let (a, b) = (&STEPS[i - 1], &STEPS[i]);
    g(a) + (g(b) - g(a)) * (f - a.0) / (b.0 - a.0)
}

/// Mechanizm jednej prowadnicy w płaszczyźnie lotu.
struct Track {
    u: f32,
}

/// Rozwiązanie dla jednego położenia: kąt korby, droga wózka po szynie i obrót klapy (rad, nos w górę).
#[derive(Clone, Copy, Debug)]
pub struct Pos {
    crank: f32,
    travel: f32,
    pub turn: f32,
}

impl Track {
    fn v(&self, x: f32, y: f32) -> Vec2 {
        Vec2::new(x, y * FLAT) * self.u
    }
    /// Oś korby, sworzeń korby z ramieniem klapy (schowane), koniec ramienia ciągnącego owiewkę.
    fn c(&self) -> Vec2 {
        self.v(-170.0, 65.0)
    }
    fn a(&self) -> Vec2 {
        self.v(-224.0, -70.0)
    }
    fn e(&self) -> Vec2 {
        self.v(269.5, -17.0)
    }
    /// Szyna: linia pod sworzniem klapy, koniec belki.
    fn rail(&self) -> (Vec2, Vec2) {
        (self.v(-128.0, -12.0), self.v(253.0, -113.0))
    }
    fn dir(&self) -> Vec2 {
        let (a, b) = self.rail();
        (b - a).normalize()
    }
    /// Dźwignia owiewki o dwóch ramionach: dolne ciągnie klapa, górne ciągnie owiewkę; zaczep na owiewce.
    /// (Proporcje dobrane tak, żeby owiewka opadała płynnie i cięgna nigdy się nie prostowały.)
    fn lever(&self) -> (Vec2, Vec2, Vec2) {
        (self.v(370.7, -129.0), self.v(321.0, -15.5), self.v(344.4, -89.0))
    }
    /// Zawias tylnej części owiewki (na szwie, przy skrzydle).
    fn seam(&self) -> Vec2 {
        self.v(-325.0, -30.0)
    }

    /// Położenie wózka i klapy dla obrotu korby `k` (rad, 0 – schowane).
    fn solve(&self, k: f32) -> Pos {
        let (c, a, d) = (self.c(), self.a(), self.dir());
        let pin = c + Vec2::from_angle(k).rotate(a - c);
        // sworzeń klapy leży na szynie, w stałej odległości od sworznia korby
        let q = -pin;
        let b = d.dot(q);
        let travel = -b + (b * b - q.length_squared() + a.length_squared()).max(0.0).sqrt();
        let r = pin - d * travel;
        Pos { crank: k, travel, turn: a.angle_to(r) * -1.0 }
    }

    /// Kąt korby, przy którym klapa wychyla się o `deg` stopni (za początkowym odcinkiem prawie bez obrotu).
    fn crank_for(&self, deg: f32) -> f32 {
        if deg <= 0.0 {
            return 0.0;
        }
        let (mut lo, mut hi) = (0.5, 2.6);
        for _ in 0..30 {
            let m = 0.5 * (lo + hi);
            if self.solve(m).turn < deg.to_radians() { lo = m } else { hi = m }
        }
        hi
    }

    fn at(&self, f: f32) -> Pos {
        self.solve(step(f, |s| self.crank_for(s.2)))
    }
}

/// Sworzeń klapy na wózku (układ samolotu) dla prowadnicy w miejscu `z`.
fn pivot(z: f32, u: f32) -> Vec3 {
    let x = flap_nose_x(z) + 122.0 * u;
    let s = (x - wing_chord(z, 0.0).x) / (wing_te(z) - wing_le(z));
    Vec3::new(x, wing_pt(z, s, false).y - 0.022, z)
}

/// Macierze klapy wewnętrznej i zewnętrznej (lewe skrzydło) dla położenia `f`.
pub fn mats(f: f32) -> (Mat4, Mat4) {
    let one = |u: f32, za: f32, zb: f32| {
        let t = Track { u };
        let p = t.at(f);
        let d = t.dir() * p.travel;
        Mat4::from_translation(d.extend(0.0)) * hinge(pivot(za, u), pivot(zb, u), -p.turn)
    };
    (one(TRACKS[0].1, FLAP_IN.0, TRACKS[0].0), one(TRACKS[1].1, TRACKS[1].0, TRACKS[2].0))
}

/// Wychylenie klap w stopniach.
pub fn flap_deg(f: f32) -> f32 {
    Track { u: TRACKS[1].1 }.at(f).turn.to_degrees()
}

/// Szew owiewki `k`: miejsce, w którym tylna część jest zawieszona na przedniej (nieruchomej).
pub fn seam(k: usize) -> Vec3 {
    let (z, u, _) = TRACKS[k];
    pivot(z, u) + Track { u }.seam().extend(0.0)
}

/// Punkt przecięcia okręgów (środek `a`, promień `ra`) i (`b`, `rb`) po stronie `side`.
fn meet(a: Vec2, ra: f32, b: Vec2, rb: f32, side: f32) -> Vec2 {
    let d = b - a;
    let l = d.length().max(1e-5);
    let x = (l * l + ra * ra - rb * rb) / (2.0 * l);
    let h = (ra * ra - x * x).max(0.0).sqrt() * side;
    a + d / l * x + d.perp() / l * h
}

/// Ruchome części prowadnicy `k`: korba, wózek, dźwignia, cięgno od klapy, cięgno do owiewki, owiewka.
fn parts(k: usize, f: f32) -> [Mat4; 6] {
    let (z, u, out) = TRACKS[k];
    let t = Track { u };
    let p = t.at(f);
    let o = pivot(z, u);
    let w = |v: Vec2| o + v.extend(0.0);
    let spin = |c: Vec2, a: f32| Mat4::from_translation(w(c)) * Mat4::from_rotation_z(a) * Mat4::from_translation(-w(c));
    let (fi, fo) = mats(f);
    let flap = if out { fo } else { fi };
    // koniec ramienia klapy ciągnie dźwignię na końcu belki, a dźwignia – owiewkę
    let e = (flap.transform_point3(w(t.e())) - o).truncate();
    let hub = t.rail().1;
    let (g, j, b) = t.lever();
    let side = |a: Vec2, m: Vec2, b: Vec2| (b - a).perp().dot(m - a).signum();
    let g1 = meet(hub, (g - hub).length(), e, (g - t.e()).length(), side(hub, g, t.e()));
    let lever = (g - hub).angle_to(g1 - hub);
    let j1 = hub + Vec2::from_angle(lever).rotate(j - hub);
    let s = t.seam();
    let b1 = meet(s, (b - s).length(), j1, (b - j).length(), side(s, b, j));
    let fair = (b - s).angle_to(b1 - s);
    // cięgno między dwoma ruchomymi punktami
    let link = |a: Vec2, b: Vec2, a1: Vec2, b1: Vec2| Mat4::from_translation((a1 - a).extend(0.0)) * spin(a, (b - a).angle_to(b1 - a1));
    [spin(t.c(), p.crank), Mat4::from_translation((t.dir() * p.travel).extend(0.0)), spin(hub, lever), link(t.e(), g, e, g1), link(j, b, j1, b1), spin(s, fair)]
}

/// Części rysowane na lewym skrzydle i jako odbicie na prawym.
struct Kit<'a> {
    m: &'a mut MeshBuilder,
    node: (u32, u32),
}

impl Kit<'_> {
    fn on(&mut self, l: u32) {
        self.node = if l == node::STATIC { (l, l) } else { (l, l + 1) };
    }
    fn add(&mut self, p: &Piece, mat: Mat) {
        let part = Part::Wing.id();
        self.m.add(p, mat, part | node::bits(self.node.0));
        self.m.add(&p.mirrored_z(), mat, part | node::bits(self.node.1));
    }
    fn rod(&mut self, a: Vec3, b: Vec3, r: f32, mat: Mat) {
        self.add(&Piece::tube(a, b, r, if r < 0.012 { 8 } else { 20 }), mat);
    }
    fn pipe(&mut self, pts: &[Vec3], r: f32, mat: Mat) {
        self.add(&sweep(pts, r), mat);
    }
    fn block(&mut self, c: Vec3, h: Vec3, mat: Mat) {
        for p in Piece::cuboid(c, h) {
            self.add(&p, mat);
        }
    }
    /// Sworzeń w poprzek prowadnicy, z łbami.
    fn pin(&mut self, c: Vec3, half: f32, r: f32) {
        self.rod(c - Vec3::Z * half, c + Vec3::Z * half, r, STEEL);
        for s in [-1.0f32, 1.0] {
            let q = c + Vec3::Z * half * s;
            self.rod(q, q + Vec3::Z * 0.008 * s, r * 1.45, CHROME);
        }
    }
    /// Płyta o obrysie `pts` (x, y) i grubości 2·`h`, środek w płaszczyźnie `z`.
    fn plate(&mut self, o: Vec3, pts: &[Vec2], z: f32, h: f32, mat: Mat) {
        let flat: Vec<[f32; 2]> = pts.iter().map(|p| [p.x, p.y]).collect();
        let row = |d: f32| pts.iter().map(|p| o + p.extend(z + d)).collect::<Vec<_>>();
        for d in [-h, h] {
            self.add(&Piece::polygon(&row(d), &flat), mat);
        }
        self.add(&Piece::loft(&[row(-h), row(h)], false), mat);
    }
    /// Dźwignia: płaskownik między okami `a` i `b`.
    fn arm(&mut self, o: Vec3, a: Vec2, b: Vec2, (ra, rb): (f32, f32), z: f32, h: f32, mat: Mat) {
        let d = (b - a).normalize();
        let base = d.y.atan2(d.x);
        let mut pts = Vec::new();
        for (c, r, from) in [(b, rb, base - PI / 2.0), (a, ra, base + PI / 2.0)] {
            pts.extend(lin(0.0, PI, 9).into_iter().map(|t| c + Vec2::from_angle(from + t) * r));
        }
        self.plate(o, &pts, z, h, mat);
    }
}

pub fn add(m: &mut MeshBuilder) {
    let mut o = Kit { m, node: (0, 0) };
    for k in 0..3 {
        track(&mut o, k);
    }
    shafts(&mut o);
    power_unit(&mut o);
    flap_details(&mut o);
}

fn track(o: &mut Kit, k: usize) {
    let (z, u, out) = TRACKS[k];
    let t = Track { u };
    let c0 = pivot(z, u);
    let big = u / 0.00264;
    let (r0, r1) = t.rail();
    let d = t.dir();
    let up = d.perp();
    let half = 0.034 * big;
    // belka: skrzynia z blachy pod skrzydłem, ku tyłowi coraz niższa; górna krawędź niesie szynę
    o.on(node::STATIC);
    let skin = |x: f32| {
        let s = (c0.x + x - wing_chord(z, 0.0).x) / (wing_te(z) - wing_le(z));
        wing_pt(z, s, false).y - 0.006 - c0.y
    };
    let low = r1.y - 0.035 * big;
    let x0 = -300.0 * u;
    let mut line: Vec<Vec2> = lin(x0 + 0.05, r0.x - 0.03, 6).into_iter().map(|x| Vec2::new(x, skin(x))).collect();
    line.extend([r0, r1, r1 + Vec2::new(0.035, -0.012), r1 + Vec2::new(0.03, -0.045 * big), Vec2::new(0.4 * r1.x, low + 0.02), Vec2::new(-0.10, low + 0.012), Vec2::new(0.6 * x0, low * 0.94)]);
    line.extend([Vec2::new(x0 * 0.95, low * 0.72), Vec2::new(x0, low * 0.45)]);
    o.plate(c0, &line, 0.0, half, BEAM);
    // usztywnienia i rzędy nitów na bokach belki
    let top = |x: f32| if x < r0.x { skin(x) } else { r0.y + (x - r0.x) * d.y / d.x };
    let bot = |x: f32| {
        let n = line.len();
        (0..n).filter_map(|i| {
            let (a, b) = (line[i], line[(i + 1) % n]);
            let (lo, hi) = (a.x.min(b.x), a.x.max(b.x));
            (hi - lo > 1e-5 && (lo..=hi).contains(&x)).then(|| a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x))
        })
        .fold(9.0f32, f32::min)
    };
    for s in [-1.0f32, 1.0] {
        let zz = half * s;
        for x in [0.72 * x0, 0.38 * x0, 0.05 * x0 - 0.02] {
            for e in [-0.028f32, 0.028] {
                o.rod(c0 + Vec3::new(x + e * big, top(x) - 0.012, zz), c0 + Vec3::new(x + e * big, bot(x) + 0.012, zz), 0.0065, BEAM_D);
            }
        }
        for i in 0..26 {
            let x = x0 * 0.92 + (r1.x - x0 * 0.92) * (i as f32 + 0.5) / 26.0;
            for y in [top(x) - 0.016, bot(x) + 0.014] {
                let q = c0 + Vec3::new(x, y, zz);
                o.rod(q, q + Vec3::Z * 0.003 * s, 0.0042, STEEL);
            }
        }
        // otwory ulżeniowe z wywiniętym brzegiem
        for (x, r) in [(0.55 * x0, 0.034f32), (0.22 * x0, 0.030), (0.18 * r1.x, 0.022)] {
            let q = c0 + Vec3::new(x, 0.5 * (top(x) + bot(x)), zz);
            let r = r * big;
            o.rod(q - Vec3::Z * 0.002 * s, q + Vec3::Z * 0.004 * s, r * 1.18, BEAM_D);
            o.rod(q, q + Vec3::Z * 0.0055 * s, r, HOLE);
        }
    }
    // szyna: dwie polerowane listwy, po których toczą się rolki, i zderzaki na końcach
    for q in [0.0f32, -0.020 * big] {
        let e = |x: f32, dy: f32, dz: f32| c0 + (r0.lerp(r1, x) + up * (q + dy)).extend(dz);
        let w = half + 0.018 * big;
        for (dy, m) in [(0.004f32, RAIL), (-0.004, RAIL)] {
            o.add(&Piece::grid(&lin(0.0, 0.97, 4), &[-w, w], |x, dz| e(x, dy, dz), None), m);
        }
        for dz in [-w, w] {
            o.add(&Piece::grid(&lin(0.0, 0.97, 4), &[-0.004, 0.004], |x, dy| e(x, dy, dz), None), RAIL);
        }
    }
    for x in [0.015f32, 0.965] {
        let q = c0 + (r0.lerp(r1, x) + up * 0.016 * big).extend(0.0);
        o.block(q, Vec3::new(0.007, 0.016, half) * Vec3::new(big, big, 1.0), BRONZE);
    }
    // wiązki kabli i przewód obchodzące belkę od dołu
    for (i, m) in [DARK, DARK, STEEL].into_iter().enumerate() {
        let x = 0.72 * x0 + (i as f32 - 1.0) * 0.022;
        let w = half + 0.010;
        let q = |y: f32, dz: f32| c0 + Vec3::new(x, y, dz);
        o.pipe(&[q(top(x) - 0.01, -w), q(bot(x) - 0.008, -w), q(bot(x) - 0.012, w), q(top(x) - 0.01, w)], 0.0075, m);
    }

    // przekładnia: korpus z kołnierzami przykręcony do dźwigara, obok szyny
    let c = c0 + t.c().extend(0.0);
    let ra = 0.052 * big.max(0.92);
    let zs = Vec3::Z * SIDE;
    o.rod(c - Vec3::Z * 0.135, c + zs - Vec3::Z * 0.030, ra, BODY);
    o.rod(c + zs + Vec3::Z * 0.030, c + Vec3::Z * 0.185, ra, BODY);
    for q in [-0.135f32, -0.09, -0.02, SIDE - 0.034, SIDE + 0.034, 0.183] {
        o.rod(c + Vec3::Z * (q - 0.006), c + Vec3::Z * (q + 0.006), ra * 1.16, STEEL);
        for i in 0..10 {
            let a = i as f32 / 10.0 * TAU;
            let b = c + Vec3::new(a.cos() * ra * 1.08, a.sin() * ra * 1.08, q);
            o.rod(b - Vec3::Z * 0.009, b + Vec3::Z * 0.009, 0.0045, CHROME);
        }
    }
    let spar = wing_chord(z, super::a320_wing::SPAR_R).x;
    for q in [-0.112f32, 0.155] {
        let reach = 0.5 * (c.x - ra * 0.6 - spar);
        o.block(Vec3::new(spar + reach, c.y, c.z + q), Vec3::new(reach, ra * 0.75, 0.010), BODY);
        o.block(Vec3::new(spar + 0.008, c.y, c.z + q), Vec3::new(0.006, ra * 1.05, 0.034), BODY);
    }
    o.block(c + Vec3::new(0.0, ra * 1.0, -0.055), Vec3::new(ra * 0.5, 0.003, 0.018), TAG);

    // korba na wale wyjściowym przekładni
    o.on(N_CRANK + 2 * k as u32);
    let (rc, rp) = (ra * 0.72, 0.026 * big);
    o.arm(c0, t.c(), t.a(), (rc, rp), SIDE, 0.017, STEEL);
    o.rod(c + zs - Vec3::Z * 0.026, c + zs + Vec3::Z * 0.026, ra * 0.80, STEEL);
    o.pin(c0 + t.a().extend(SIDE), 0.045, 0.012 * big);

    // wózek: dwie białe płyty z rolkami nad i pod szyną, sworzeń klapy u góry
    o.on(N_CAR + 2 * k as u32);
    let along = |a: f32, b: f32| d * a * big + up * b * big;
    // punkt szyny pod sworzniem
    let foot = {
        let q = r0 - d * r0.dot(d);
        up * q.dot(up)
    };
    let plate = half + 0.030 * big;
    for s in [-1.0f32, 1.0] {
        let pts = [along(-0.078, -0.046), along(0.078, -0.046), along(0.088, 0.018), along(0.034, 0.030)].map(|q| foot + q);
        let mut v = pts.to_vec();
        v.extend([Vec2::new(0.024, 0.012) * big, Vec2::new(-0.024, 0.012) * big, foot + along(-0.034, 0.030), foot + along(-0.088, 0.018)]);
        o.plate(c0, &v, plate * s, 0.007, WHITE);
        for (a, b) in [(-0.056f32, 0.015f32), (0.056, 0.015), (-0.050, -0.036), (0.050, -0.036)] {
            let q = c0 + (foot + along(a, b)).extend(0.0);
            let (i, e) = (half * 0.35 * s, (plate + 0.010) * s);
            o.rod(q + Vec3::Z * i, q + Vec3::Z * (plate - 0.008) * s, 0.0125 * big, BLUE);
            o.rod(q + Vec3::Z * (plate - 0.008) * s, q + Vec3::Z * e, 0.009 * big, CHROME);
        }
    }
    o.pin(c0, plate + 0.034, 0.013 * big);

    // okucie klapy: dwie blachy od jej spodu do sworznia, ramię do korby i cienkie ramię ciągnące owiewkę
    o.on(if out { node::FLAP_OUT } else { node::FLAP_IN });
    let belly = |x: f32| {
        let s = (c0.x + x - wing_chord(z, 0.0).x) / (wing_te(z) - wing_le(z));
        flap_pt(z, s.min(0.99), -1.0).y - c0.y + 0.004
    };
    let (xa, xb) = (-88.0 * u, 120.0 * u);
    for s in [-1.0f32, 1.0] {
        let zz = (plate + 0.020) * s;
        let mut v = vec![Vec2::new(xa, belly(xa)), Vec2::new(xa * 0.9, belly(xa) - 0.025), Vec2::new(-0.03, -0.030), Vec2::new(0.02, -0.032), Vec2::new(0.06, -0.014)];
        v.extend([Vec2::new(xb, belly(xb))]);
        v.extend(lin(xb, xa, 7)[1..6].iter().map(|&x| Vec2::new(x, belly(x) + 0.006)));
        o.plate(c0, &v, zz, 0.006, ARM);
    }
    // widełki ramienia obejmują korbę
    for s in [-1.0f32, 1.0] {
        o.arm(c0, Vec2::new(-0.015, -0.006), t.a(), (0.030 * big, 0.024 * big), SIDE + 0.030 * s, 0.007, ARM);
    }
    let boot = c0 + (t.a() * 0.55).extend(SIDE);
    o.rod(boot - Vec3::Z * 0.034, boot + Vec3::Z * 0.034, 0.011 * big, STEEL);
    let e = t.e();
    o.arm(c0, Vec2::new(0.03, -0.008), e, (0.020 * big, 0.011 * big), 0.0, 0.007, ARM);
    o.pin(c0 + e.extend(0.0), 0.018, 0.006 * big);

    // napęd owiewki: dźwignia na końcu belki, cięgno od klapy (regulowane) i cięgno do owiewki
    let hub = t.rail().1;
    let (g, j, b) = t.lever();
    o.on(N_LEVER + 2 * k as u32);
    for s in [-1.0f32, 1.0] {
        let zz = (half + 0.012) * s;
        o.arm(c0, hub, g, (0.017 * big, 0.013 * big), zz, 0.005, BLUE);
        // górne ramię schodzi się do środka, bo owiewka zwęża się ku tyłowi
        o.arm(c0, hub, j, (0.016 * big, 0.011 * big), J_SIDE * s, 0.004, BLUE);
    }
    for (q, w) in [(hub, half + 0.018), (g, half + 0.018), (j, J_SIDE + 0.013)] {
        o.pin(c0 + q.extend(0.0), w, 0.006 * big);
    }
    o.on(N_ROD + 2 * k as u32);
    let (p0, p1) = (c0 + e.extend(0.0), c0 + g.extend(0.0));
    o.rod(p0, p1, 0.0055 * big, CHROME);
    o.rod(p0.lerp(p1, 0.22), p0.lerp(p1, 0.78), 0.010 * big, HYD_G);
    o.on(N_LINK + 2 * k as u32);
    for s in [-1.0f32, 1.0] {
        o.arm(c0, j, b, (0.010 * big, 0.012 * big), (J_SIDE + 0.009) * s, 0.004, BLUE);
    }
    // zaczep na owiewce
    o.on(node::TRACK + 2 * k as u32);
    o.pin(c0 + b.extend(0.0), half, 0.006 * big);
    for s in [-1.0f32, 1.0] {
        o.block(c0 + (b + Vec2::new(0.012, 0.012)).extend((half - 0.006) * s), Vec3::new(0.024, 0.022, 0.004), BEAM_D);
    }
    // kołnierz przedniej części owiewki zakrywa wycięcie w dolnej blasze skrzydła
    o.on(N_FAIR + 2 * k as u32);
    let end = flap_nose_x(z) - 0.004;
    o.add(&Piece::grid(&lin(z - 0.152, z + 0.202, 6), &lin(0.0, 1.0, 8), |zz, q| {
        let a = super::a320_wing::SPAR_R;
        let s1 = (end + (flap_nose_x(zz) - flap_nose_x(z)) - wing_chord(zz, 0.0).x) / (wing_te(zz) - wing_le(zz));
        wing_pt(zz, a + (s1 - a) * q, false) - Vec3::Y * 0.001
    }, None), WHITE);
}

/// Oś wału napędowego od wnęki podwozia do końca klapy zewnętrznej; prawie wszystkie odcinki łączą przeguby.
fn shaft_line() -> Vec<Vec3> {
    let c = |k: usize| {
        let (z, u, _) = TRACKS[k];
        pivot(z, u) + Track { u }.c().extend(0.0)
    };
    let at = |z: f32, s: f32, v: f32| wing_pt(z, s, false).lerp(wing_pt(z, s, true), v);
    let (c0, c1, c2) = (c(0), c(1), c(2));
    let mut v = vec![pt(17.05, 3.00, 0.38), pt(17.05, 3.00, 1.74), at(2.45, 0.655, 0.44), at(4.30, 0.622, 0.50), c0, at(WING_KINK - 0.10, 0.648, 0.50), c1, c2];
    v.push(c2 + (c2 - c1) * (0.48 / (c2.z - c1.z)));
    v
}

/// Wał napędu klap: odcinki ze sprzęgłami, przeguby, przekładnie kątowe, podpory i hamulec na końcu.
fn shafts(o: &mut Kit) {
    o.on(node::STATIC);
    let v = shaft_line();
    for (i, w) in v.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let l = (b - a).length();
        let d = (b - a) / l;
        o.rod(a, b, 0.0145, CHROME);
        let n = (l / 0.85).round().max(1.0) as usize;
        for k in 0..n {
            // sprzęgło wielowypustowe i łożysko w uchwycie do dźwigara
            let q = a + d * l * (k as f32 + 0.5) / n as f32;
            o.rod(q - d * 0.045, q + d * 0.045, 0.021, STEEL);
            if i >= 2 && l > 0.7 {
                let q = q + d * 0.12;
                o.rod(q - d * 0.012, q + d * 0.012, 0.034, BODY);
                let x = wing_chord(q.z, super::a320_wing::SPAR_R).x;
                o.block(Vec3::new(0.5 * (x + q.x), q.y + 0.026, q.z), Vec3::new(0.5 * (q.x - x).abs(), 0.005, 0.022), BODY);
            }
        }
    }
    for (i, q) in v.iter().enumerate().skip(1).take(v.len() - 2) {
        let (a, b) = ((*q - v[i - 1]).normalize(), (v[i + 1] - *q).normalize());
        // przegub krzyżakowy po obu stronach węzła
        for (p, d) in [(*q - a * 0.19, a), (*q + b * 0.23, b)] {
            o.rod(p - d * 0.024, p + d * 0.024, 0.026, STEEL);
            o.rod(p - Vec3::Y * 0.030, p + Vec3::Y * 0.030, 0.008, BRONZE);
        }
        if matches!(i, 1..=3 | 5) {
            // przekładnia kątowa tam, gdzie wał zmienia kierunek
            o.add(&Piece::sphere(*q, 0.052, 16), BODY);
            o.rod(*q - a * 0.085, *q, 0.038, BODY);
            o.rod(*q, *q + b * 0.085, 0.038, BODY);
            for (p, d) in [(*q - a * 0.085, a), (*q + b * 0.085, b)] {
                o.rod(p - d * 0.006, p + d * 0.006, 0.047, STEEL);
            }
        }
    }
    // hamulec na końcu: stos tarcz w obudowie, dwa zawory (dwa układy hydrauliczne) i czujnik położenia
    let (q, d) = (v[v.len() - 1], (v[v.len() - 1] - v[v.len() - 2]).normalize());
    o.rod(q - d * 0.10, q, 0.052, BODY);
    for k in [0.0f32, 0.05, 0.10] {
        o.rod(q - d * (k + 0.005), q - d * (k - 0.005), 0.060, STEEL);
    }
    for (s, m) in [(-1.0f32, HYD_G), (1.0, HYD_Y)] {
        let c = q - d * 0.05 + Vec3::new(0.020 * s, 0.056, 0.0);
        o.block(c, Vec3::new(0.015, 0.015, 0.026), DARK);
        o.pipe(&[c, c + Vec3::new(-0.02, 0.012, -0.05), c + Vec3::new(-0.06, 0.0, -0.16)], 0.005, m);
    }
    o.rod(q, q + d * 0.075, 0.030, DARK);
    o.pipe(&[q + d * 0.07, q + d * 0.10 + Vec3::Y * 0.02, q + d * 0.02 + Vec3::new(-0.05, 0.035, 0.0)], 0.005, DARK);
}

/// Napęd klap we wnęce podwozia, na przedniej ścianie: dwa silniki hydrauliczne z dwóch układów, blok zaworów
/// i wspólna przekładnia. Lewa i prawa połowa są odbiciem, różni je kolor opaski silnika.
fn power_unit(o: &mut Kit) {
    o.on(node::STATIC);
    let c = pt(17.05, 3.00, 0.0);
    let q = |x: f32, y: f32, z: f32| c + Vec3::new(x, y, z);
    // przekładnia wystaje z belki kilowej na obie strony
    o.rod(q(0.0, 0.0, 0.10), q(0.0, 0.0, 0.30), 0.075, BODY);
    for z in [0.15f32, 0.225, 0.30] {
        o.rod(q(0.0, 0.0, z - 0.006), q(0.0, 0.0, z + 0.006), 0.088, STEEL);
    }
    o.rod(q(0.0, 0.0, 0.30), q(0.0, 0.0, 0.40), 0.036, STEEL);
    o.block(q(-0.05, 0.0, 0.225), Vec3::new(0.045, 0.10, 0.085), BODY);
    // silnik nad przekładnią, blok zaworów pod nią
    o.rod(q(-0.005, 0.135, 0.17), q(-0.005, 0.135, 0.38), 0.048, BODY);
    for z in [0.17f32, 0.255, 0.38] {
        o.rod(q(-0.005, 0.135, z - 0.006), q(-0.005, 0.135, z + 0.006), 0.057, STEEL);
    }
    o.block(q(-0.005, 0.075, 0.20), Vec3::new(0.035, 0.05, 0.03), BODY);
    o.block(q(-0.01, -0.125, 0.245), Vec3::new(0.050, 0.045, 0.085), Mat::new(0x9aa0a4, 0.5));
    for z in [0.19f32, 0.245, 0.30] {
        o.rod(q(0.04, -0.125, z), q(0.075, -0.125, z), 0.015, DARK);
    }
    o.block(q(0.042, -0.095, 0.245), Vec3::new(0.002, 0.010, 0.045), TAG);
    let part = Part::Wing.id() | node::bits(node::STATIC);
    for (s, m) in [(1.0f32, HYD_G), (-1.0, HYD_Y)] {
        let f = |x: f32, y: f32, z: f32| q(x, y, z * s);
        o.m.add(&Piece::tube(f(-0.005, 0.135, 0.29), f(-0.005, 0.135, 0.335), 0.0495, 24), m, part);
        for (k, y) in [(0.0f32, 0.150f32), (1.0, 0.118)] {
            o.m.add(&sweep(&[f(-0.005, y, 0.38), f(-0.01, y, 0.43 + 0.03 * k), f(-0.07, y - 0.02, 0.45 + 0.04 * k), f(-0.075, y - 0.40, 0.45 + 0.04 * k), f(-0.082, y - 0.425, 0.45 + 0.04 * k), f(-0.105, y - 0.435, 0.45 + 0.04 * k)], 0.010), m, part);
        }
    }
}

/// Szczegóły samych klap: wycięcia na ramiona napędu z ramką wkrętów, rolka w kadłubie, zderzaki i łącznik klap.
fn flap_details(o: &mut Kit) {
    for (z, u, out) in TRACKS {
        o.on(if out { node::FLAP_OUT } else { node::FLAP_IN });
        let ch = wing_te(z) - wing_le(z);
        let n = (flap_nose_x(z) - wing_chord(z, 0.0).x) / ch;
        let w = 0.15 * u / 0.00264;
        // łukowa ramka na spodzie, w środku ciemne wgłębienie na okucie
        let edge = |a: f32, k: f32| {
            let s = n + 0.030 + 0.20 * (a.sin() * k) * (u / 0.00264) / ch * 1.3;
            flap_pt(z + a.cos() * w * k, s, -1.0) - Vec3::Y * 0.003
        };
        let ang = lin(0.0, PI, 21);
        o.add(&Piece::grid(&ang, &[0.0, 1.0], |a, k| edge(a, k) - Vec3::Y * 0.001, None), HOLE);
        o.add(&Piece::grid(&ang, &[1.0, 1.16], |a, k| edge(a, k) - Vec3::Y * 0.003, None), BEAM);
        for &a in &ang[1..20] {
            let q = edge(a, 1.08) - Vec3::Y * 0.003;
            o.rod(q, q - Vec3::Y * 0.004, 0.0045, STEEL);
        }
    }
    // listwa na nosku (styka się ze spodem spoilera) i drobne nity wzdłuż klapy
    for (r, n) in [(FLAP_IN, node::FLAP_IN), (FLAP_OUT, node::FLAP_OUT)] {
        o.on(n);
        let place = |z: f32, m: f32| (flap_nose_x(z) + m - wing_chord(z, 0.0).x) / (wing_te(z) - wing_le(z));
        for m in [0.13f32, 0.42] {
            for z in lin(r.0 + 0.10, r.1 - 0.10, ((r.1 - r.0) / 0.11) as usize) {
                let q = flap_pt(z, place(z, m), -1.0);
                o.rod(q, q - Vec3::Y * 0.002, 0.004, BEAM_D);
            }
        }
    }
    // łącznik między klapami: teleskopowy drążek ukryty w noskach, pilnuje, żeby jedna nie została w tyle
    let mid = |z: f32, m: f32| {
        let s = (flap_nose_x(z) + m - wing_chord(z, 0.0).x) / (wing_te(z) - wing_le(z));
        flap_pt(z, s, 1.0).lerp(flap_pt(z, s, -1.0), 0.5)
    };
    let (a, b) = (mid(WING_KINK - 0.02, 0.10), mid(WING_KINK + 0.02, 0.26));
    let j = a.lerp(b, 0.5);
    o.on(node::FLAP_IN);
    o.rod(j - Vec3::Z * 0.16, j + Vec3::Z * 0.03, 0.020, BLUE);
    o.on(node::FLAP_OUT);
    o.rod(j - Vec3::Z * 0.03, j + Vec3::Z * 0.16, 0.012, CHROME);
    // pierwsza prowadnica jest w kadłubie: z boku klapy wystaje czop z rolką, w owiewce jest szczelina
    let u = TRACKS[0].1;
    let p = pivot(FLAP_IN.0, u);
    o.on(node::FLAP_IN);
    o.rod(p + Vec3::new(0.0, 0.05, 0.10), p + Vec3::new(0.0, 0.05, -0.12), 0.024, STEEL);
    o.block(p + Vec3::new(0.0, 0.045, 0.05), Vec3::new(0.09, 0.035, 0.012), ARM);
}

/// Położenia mechanizmu i owiewek; `st.flap_open` zdejmuje lewe owiewki.
pub fn pose(out: &mut [Mat4; node::COUNT], world: Mat4, st: &PlaneState) {
    let mirror = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
    let k = st.flap_open.clamp(0.0, 1.0);
    let off = if k > 0.97 { Mat4::ZERO } else { Mat4::from_translation(-Vec3::Y * 1.4 * k * k) };
    for i in 0..3u32 {
        let [crank, car, lever, rod, link, fair] = parts(i as usize, st.flaps);
        for (n, m) in [(N_CRANK, crank), (N_CAR, car), (N_LEVER, lever), (N_ROD, rod), (N_LINK, link), (node::TRACK, fair), (N_FAIR, Mat4::IDENTITY)] {
            let l = if n == node::TRACK || n == N_FAIR { off * m } else { m };
            out[(n + 2 * i) as usize] = world * l;
            out[(n + 2 * i) as usize + 1] = world * mirror * m * mirror;
        }
    }
}

/// Miejsca podpisów przy klapach w położeniu `f` (lewe skrzydło, środkowa prowadnica).
pub fn marks(f: f32) -> [Vec3; 8] {
    let (z, u, _) = TRACKS[1];
    let t = Track { u };
    let o = pivot(z, u);
    let p = parts(1, f);
    let w = |v: Vec2, dz: f32| o + v.extend(dz);
    let s = shaft_line();
    let flap = mats(f).1;
    [
        w(t.c(), 0.17),
        p[0].transform_point3(w(t.c().lerp(t.a(), 0.6), SIDE)),
        p[1].transform_point3(w(Vec2::new(0.0, -0.05), 0.07)),
        w(t.v(-215.0, -80.0), 0.03),
        w(t.rail().0.lerp(t.rail().1, 0.88), 0.04),
        p[2].transform_point3(w(t.lever().1, 0.05)),
        s[6].lerp(s[7], 0.24),
        flap.transform_point3(flap_pt(z + 0.75, 0.86, -1.0)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::a320::{spoiler_bottom, flap_shroud_x};

    #[test]
    fn mechanism_gives_the_real_angles() {
        for (_, u, _) in TRACKS {
            let t = Track { u };
            for s in STEPS {
                let p = t.at(s.0);
                assert!((p.turn.to_degrees() - s.2).abs() < 0.3, "{s:?}: {p:?}");
            }
            let full = t.at(1.0);
            println!("u {u}: korba {:.0}°, wózek {:.3} m", full.crank.to_degrees(), full.travel);
            for i in 0..=40 {
                let p = t.solve(full.crank * i as f32 / 40.0);
                assert!(p.turn > -0.03, "klapa unosi się: {p:?}");
            }
            let b = t.rail().1.dot(t.dir());
            assert!(full.travel + 0.05 < b, "wózek zjechał z szyny: {} / {b}", full.travel);
        }
    }

    /// W całym ruchu nosek klapy nie dotyka spodu spoilera, a przy FULL zostaje wąska szczelina.
    #[test]
    fn flap_clears_the_spoilers() {
        let mut worst = (9.0f32, String::new());
        for i in 0..=50 {
            let f = i as f32 / 50.0;
            let (a, b) = mats(f);
            for (m, zs) in [(a, [2.3f32, 4.0, 6.2]), (b, [6.5, 9.0, 12.5])] {
                for z in zs {
                    let (mut near, mut at) = (9.0f32, 0.0);
                    let sh = flap_shroud_x(z);
                    for k in 0..=60 {
                        let x = flap_nose_x(z) + 0.6 * k as f32 / 60.0;
                        let s = (x - wing_chord(z, 0.0).x) / (wing_te(z) - wing_le(z));
                        let q = m.transform_point3(flap_pt(z, s, 1.0));
                        if q.x < sh - 0.01 {
                            let d = spoiler_bottom(q.z, q.x).y - q.y;
                            if d < near {
                                (near, at) = (d, sh - q.x);
                            }
                        }
                    }
                    if near < worst.0 {
                        worst = (near, format!("f {f} z {z}, {at} przed krawędzią spoilera"));
                    }
                    if i == 50 {
                        let nose = (0..30).map(|k| {
                            let s = (flap_nose_x(z) + 0.004 * k as f32 - wing_chord(z, 0.0).x) / (wing_te(z) - wing_le(z));
                            m.transform_point3(flap_pt(z, s, 1.0))
                        });
                        let te = spoiler_bottom(z, sh);
                        let gap = nose.map(|q| (q.truncate() - te.truncate()).length()).fold(9.0f32, f32::min);
                        println!("z {z}: szczelina {gap:.3} m, najbliżej {near:.3}");
                        assert!((0.01..0.16).contains(&gap), "szczelina {gap}");
                    }
                }
            }
        }
        println!("najmniejszy prześwit: {worst:?}");
        assert!(worst.0 > 0.003, "{worst:?}");
    }

    /// Przy schowanych klapach mechanizm mieści się w owiewkach.
    #[test]
    fn mechanism_fits_in_the_fairings() {
        let mut m = MeshBuilder::default();
        super::super::a320_outer::add(&mut m);
        for (k, &(z, u, _)) in TRACKS.iter().enumerate() {
            let t = Track { u };
            let o = pivot(z, u);
            let big = u / 0.00264;
            let half = 0.034 * big;
            let (g, j, b) = t.lever();
            // przekrój owiewki w miejscu x: najdalsze ścianki na wysokości y
            let walls = |x: f32, y: f32| {
                let (mut lo, mut hi, mut low) = (9.0f32, -9.0f32, 9.0f32);
                for tri in m.idx.chunks(3) {
                    let v = [0, 1, 2].map(|i| &m.verts[tri[i] as usize]);
                    let n = node::of(v[0].part) as u32;
                    if n != node::TRACK + 2 * k as u32 && n != N_FAIR + 2 * k as u32 {
                        continue;
                    }
                    let mut seg = Vec::new();
                    for i in 0..3 {
                        let (p, q) = (Vec3::from(v[i].pos), Vec3::from(v[(i + 1) % 3].pos));
                        if (p.x < x) != (q.x < x) {
                            seg.push(p.lerp(q, (x - p.x) / (q.x - p.x)));
                        }
                    }
                    if let [p, q] = seg[..] {
                        low = low.min(p.y.min(q.y));
                        if (p.y < y) != (q.y < y) {
                            let zz = p.z + (q.z - p.z) * (y - p.y) / (q.y - p.y);
                            (lo, hi) = (lo.min(zz), hi.max(zz));
                        }
                    }
                }
                (lo, hi, low)
            };
            let mut worst = 9.0f32;
            for (what, q, a, c) in [("korba", t.a(), -0.06, SIDE + 0.055), ("przegub", t.rail().1, -half - 0.026, half + 0.026), ("dół", g, -half - 0.026, half + 0.026), ("góra", j, -J_SIDE - 0.021, J_SIDE + 0.021), ("zaczep", b, -half - 0.008, half + 0.008)] {
                let (lo, hi, low) = walls(o.x + q.x, o.y + q.y);
                let r = if hi < lo { 9.0 } else { (z + a - lo).min(hi - z - c) };
                println!("owiewka {k} {what}: bok {r:.3}, dół {:.3}", o.y + q.y - low);
                worst = worst.min(r).min(o.y + q.y - low - 0.012 * big);
            }
            assert!(worst > 0.0, "owiewka {k}: {worst}");
        }
    }

    /// Owiewka opada razem z klapą, a cięgna nie zmieniają długości.
    #[test]
    fn fairings_follow_the_flaps() {
        for (k, &(z, u, out)) in TRACKS.iter().enumerate() {
            let t = Track { u };
            let o = pivot(z, u);
            let w = |v: Vec2| o + v.extend(0.0);
            let (g, j, b) = t.lever();
            let mut last = 0.0;
            for i in 0..=20 {
                let f = i as f32 / 20.0;
                let [_, _, lever, rod, link, fair] = parts(k, f);
                let flap = if out { mats(f).1 } else { mats(f).0 };
                let close = |a: Vec3, b: Vec3, what: &str| assert!((a - b).truncate().length() < 0.006, "{what} {k} f {f}: {a} {b}");
                close(rod.transform_point3(w(t.e())), flap.transform_point3(w(t.e())), "cięgno–klapa");
                close(rod.transform_point3(w(g)), lever.transform_point3(w(g)), "cięgno–dźwignia");
                close(link.transform_point3(w(j)), lever.transform_point3(w(j)), "dźwignia–cięgno");
                close(link.transform_point3(w(b)), fair.transform_point3(w(b)), "cięgno–owiewka");
                last = (b - t.seam()).angle_to((fair.transform_point3(w(b)) - w(t.seam())).truncate()).to_degrees();
            }
            println!("owiewka {k}: {last:.1}°");
            assert!((-30.0..-8.0).contains(&last), "owiewka {k}: {last}");
        }
    }
}
