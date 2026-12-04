//! Wyłożenie kabiny z autorskiego moda kabiny A350 (`assets/kabina.bin` i atlas `assets/kabina.tex`,
//! przygotowane przez `tools/tekstury/kabina.py`): ściany z oknami i schowkami bocznymi, sufit, obramowania
//! drzwi i schowki środkowe. Mod jest zrobiony dla krótszego A350-900, więc kabina -1000 jest z niego składana
//! z klocków: przęsło z oknem w miejscu każdego okna kadłuba, odcinek z obramowaniem przy każdych drzwiach
//! (gładkie ściany obok drzwi rozciągnięte do najbliższych okien), a pośrodku sufitu schowki albo panel sufitu.
//! Do każdych drzwi doklejone jest skrzydło od środka (wyłożenie, okienko) – otwiera się razem z drzwiami.
//! Fotele klasy ekonomicznej (trójki i para) i premium (pary szerokich foteli z konsolą, zwężone do rozstawu
//! 2-4-2) też są z moda; pierwsza klasa i biznes w jodełkę zostają własne (kapsuły moda potrzebują 1,8 m na rząd).

use glam::Vec3;

use super::layout::{self, Class};
use super::{detail, half_w, BULKHEAD_X, FLOOR};
use crate::geom::{MeshBuilder, Vertex, T_CABIN};
use crate::model::a350::{node, window_xs, Part, PAX_DOORS, WIN_PITCH};

/// Klocek: wierzchołki w osiach moda (x w prawo, y od podłogi, z do tyłu od środka klocka).
struct Block {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    uv: Vec<[u16; 2]>,
    idx: Vec<u32>,
    len: f32,
}

const BAY: usize = 0;
const DOOR: usize = 1;
const CEIL: usize = 2;
const BIN: usize = 3;
/// Skrzydło drzwi od środka: lewa burta (z > 0) i prawa.
const LEAF: [usize; 2] = [4, 5];
/// Trójki foteli ekonomicznych: lewa burta (z > 0), środek, prawa; para przy lewej burcie.
const ECO: [usize; 3] = [6, 7, 8];
const ECO_PAIR: usize = 9;
/// Pary szerokich foteli: lewa burta, środek, prawa.
const PREM: [usize; 3] = [10, 11, 12];
/// Rozstaw foteli w parze w modzie (0,75 m) zwężony do premium 2-4-2 (0,58 m).
const PREM_SCALE: f32 = 0.77;

/// Krawędzie odcinka drzwiowego (względem środka drzwi) i część, która się nie rozciąga (obramowanie).
const DOOR_Z: (f32, f32) = (-1.264, 1.255);
const DOOR_CORE: f32 = 0.95;

fn blocks() -> Vec<Block> {
    let b: &[u8] = include_bytes!("../../../assets/kabina.bin");
    let u32_at = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
    let f32_at = |o: usize| f32::from_bits(u32_at(o));
    assert_eq!(&b[..4], b"OLCB");
    let mut o = 8;
    (0..u32_at(4))
        .map(|_| {
            let (nv, ni, len) = (u32_at(o) as usize, u32_at(o + 4) as usize, f32_at(o + 8));
            o += 12;
            let mut bl = Block { pos: Vec::with_capacity(nv), nrm: Vec::with_capacity(nv), uv: Vec::with_capacity(nv), idx: Vec::with_capacity(ni), len };
            for _ in 0..nv {
                bl.pos.push([f32_at(o), f32_at(o + 4), f32_at(o + 8)]);
                bl.nrm.push([f32_at(o + 12), f32_at(o + 16), f32_at(o + 20)]);
                bl.uv.push([u16::from_le_bytes([b[o + 24], b[o + 25]]), u16::from_le_bytes([b[o + 26], b[o + 27]])]);
                o += 28;
            }
            for _ in 0..ni {
                bl.idx.push(u32_at(o));
                o += 4;
            }
            bl
        })
        .collect()
}

/// Odcinkami liniowe przejście z osi klocka na x samolotu (punkty węzłowe rosnąco; poza nimi – jak skrajny odcinek).
fn map(knots: &[(f32, f32)], z: f32) -> f32 {
    let i = knots.windows(2).position(|w| z <= w[1].0).unwrap_or(knots.len() - 2);
    let ((z0, x0), (z1, x1)) = (knots[i], knots[i + 1]);
    x0 + (z - z0) * (x1 - x0) / (z1 - z0)
}

/// Kładzie klocek: wzdłuż według `knots`, w poprzek zwężany razem z kadłubem (nos, ogon).
fn put(m: &mut MeshBuilder, b: &Block, knots: &[(f32, f32)], part: u32) {
    let base = m.verts.len() as u32;
    for ((p, n), uv) in b.pos.iter().zip(&b.nrm).zip(&b.uv) {
        let x = map(knots, p[2]);
        let y = FLOOR + p[1];
        let k = half_w(x, y) / half_w(0.0, y).max(0.05);
        let nrm = Vec3::new(n[2], n[1], -n[0] / k.max(0.2)).normalize_or(Vec3::Y);
        let [u, v] = uv.map(|c| c.to_be_bytes());
        m.verts.push(Vertex { pos: [x, y, -p[0] * k], nrm: nrm.to_array(), col: [u[0], u[1], v[0], v[1]], part: part | T_CABIN });
    }
    // X-Plane zapisuje trójkąty zgodnie z ruchem wskazówek zegara – tu strona przednia jest odwrotna.
    // Nad obniżonym sufitem pod przedziałami odpoczynku sufit moda (2,6 m nad podłogą) przechodziłby przez
    // przedział – trójkąty leżące w całości w jego obrysie są pomijane.
    let inside = |i: u32| {
        let p = m.verts[(base + i) as usize].pos;
        layout::rest_zone(p[0]) && p[2].abs() <= layout::REST_HW + 0.06 && p[1] > FLOOR + 2.2
    };
    for t in b.idx.chunks(3) {
        if t.iter().all(|&i| inside(i)) {
            continue;
        }
        m.idx.extend([t[0] + base, t[2] + base, t[1] + base]);
    }
}

/// Zespół foteli: środek siedziska w `x`, środek zespołu w `z`, w poprzek skalowany o `sc` (bez zwężania z kadłubem).
fn seat_unit(m: &mut MeshBuilder, b: &Block, x: f32, z: f32, sc: f32, part: u32) {
    let base = m.verts.len() as u32;
    for ((p, n), uv) in b.pos.iter().zip(&b.nrm).zip(&b.uv) {
        let nrm = Vec3::new(n[2], n[1], -n[0] / sc).normalize_or(Vec3::Y);
        let [u, v] = uv.map(|c| c.to_be_bytes());
        m.verts.push(Vertex { pos: [x + p[2], FLOOR + p[1], z - p[0] * sc], nrm: nrm.to_array(), col: [u[0], u[1], v[0], v[1]], part: part | T_CABIN });
    }
    for t in b.idx.chunks(3) {
        m.idx.extend([t[0] + base, t[2] + base, t[1] + base]);
    }
}

/// Fotele premium i ekonomiczne w rzędach z układu kabiny (zespoły stykających się foteli).
fn seats(m: &mut MeshBuilder, bl: &[Block], part: u32) {
    for r in layout::rows() {
        let kk = detail::row_k(r.x);
        let side = |zc: f32, lim: f32| if zc > lim { 0 } else if zc < -lim { 2 } else { 1 };
        match r.class {
            Class::Economy => {
                for (a, b) in detail::groups(&r.zs, layout::ECO_W) {
                    let zc = (a + b) / 2.0;
                    let n = ((b - a) / 0.47).round() as usize + 1;
                    let blk = if n == 2 { ECO_PAIR } else { ECO[side(zc, 0.5)] };
                    seat_unit(m, &bl[blk], r.x, zc * kk, 1.0, part);
                }
            }
            Class::Premium => {
                for (a, b) in detail::groups(&r.zs, layout::PREM_W) {
                    // czwórka pośrodku to dwie pary obok siebie (środek pary – pół rozstawu od skrajnego fotela)
                    let half = (layout::PREM_Z[1] - layout::PREM_Z[0]) / 2.0;
                    let centres = if b - a > 1.0 { vec![a + half, b - half] } else { vec![(a + b) / 2.0] };
                    for zc in centres {
                        seat_unit(m, &bl[PREM[side(zc, 1.2)]], r.x, zc * kk, PREM_SCALE, part);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Klocek powtórzony `n` razy równo na odcinku x0–x1 (klocek ma z od 0 do `len`).
fn tile(m: &mut MeshBuilder, b: &Block, x0: f32, x1: f32, part: u32) {
    let n = ((x1 - x0) / b.len).round().max(1.0) as usize;
    let s = (x1 - x0) / n as f32;
    for i in 0..n {
        let a = x0 + s * i as f32;
        put(m, b, &[(0.0, a), (b.len, a + s)], part);
    }
}

pub fn build(m: &mut MeshBuilder, part: u32) {
    let bl = blocks();
    let ws = window_xs();
    let half = WIN_PITCH / 2.0;
    // przęsła z oknami
    for &w in &ws {
        put(m, &bl[BAY], &[(-bl[BAY].len / 2.0, w - half), (bl[BAY].len / 2.0, w + half)], part);
    }
    // odcinki drzwiowe: od ostatniego okna przed drzwiami do pierwszego za nimi (przed drzwiami 1 – do
    // kuchni na początku kabiny, za drzwiami 4 – do tylnej grodzi)
    let front = PAX_DOORS[0] - 2.5;
    let back = BULKHEAD_X - 0.3;
    for d in PAX_DOORS {
        let l = ws.iter().filter(|&&w| w < d).last().map(|w| w + half).unwrap_or(front);
        let r = ws.iter().find(|&&w| w > d).map(|w| w - half).unwrap_or(back);
        let knots = [(DOOR_Z.0, l), (-DOOR_CORE, d - DOOR_CORE), (DOOR_CORE, d + DOOR_CORE), (DOOR_Z.1, r)];
        put(m, &bl[DOOR], &knots, part);
    }
    seats(m, &bl, part);
    // skrzydła drzwi (bez rozciągania): każde na węźle swoich drzwi, więc otwiera się z nimi
    for (i, d) in PAX_DOORS.iter().enumerate() {
        for (s, k) in [(0usize, i), (1, 4 + i)] {
            let p = Part::Doors.id() | (node::PAX_DOOR[k] << 16);
            put(m, &bl[LEAF[s]], &[(0.0, *d), (1.0, d + 1.0)], p);
        }
    }
    // środek sufitu: schowki środkowe tam, gdzie są w układzie kabiny, gdzie indziej panel sufitu;
    // pod odpoczynkiem personelu środek sufitu jest obniżony (panel rysuje przedział odpoczynku)
    let step = 0.05;
    let n = ((back - front) / step) as usize;
    let kind = |x: f32| if layout::rest_zone(x) { None } else { Some(layout::centre_bins(x) && layout::bin_free(x, 0.0)) };
    let mut x0 = front;
    for i in 1..=n {
        let x = front + step * i as f32;
        let k = kind(x0 + step / 2.0);
        if i == n || kind(x + step / 2.0) != k {
            if let Some(bin) = k {
                tile(m, if bin { &bl[BIN] } else { &bl[CEIL] }, x0, x, part);
            }
            x0 = x;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn blocks_parse() {
        let b = super::blocks();
        assert_eq!(b.len(), 13);
        assert!(b.iter().all(|k| !k.idx.is_empty() && k.idx.iter().all(|&i| (i as usize) < k.pos.len())));
        assert!((b[super::BAY].len - 0.642).abs() < 0.01);
        // normalne zgodne z kolejnością wierzchołków po odwróceniu trójkątów (jak w X-Plane: zgodnie ze wskazówkami)
        for k in &b {
            let bad = k.idx.chunks(3).filter(|t| {
                let p = |i: u32| glam::Vec3::from_array(k.pos[i as usize]);
                let n = glam::Vec3::from_array(k.nrm[t[0] as usize]);
                (p(t[2]) - p(t[0])).cross(p(t[1]) - p(t[0])).dot(n) < 0.0
            });
            assert!(bad.count() * 50 < k.idx.len() / 3);
        }
    }
}
