//! Detale zewnętrzne z modelu „Airbus A320-200” (Dlourine, CC BY 4.0 – patrz CREDITS.md): pylony silników,
//! owiewki prowadnic klap, anteny i kopuły łączności na kadłubie, wycieraczki, sondy ciśnienia, płetwy na gondolach i odprowadzacze ładunków na skrzydłach.
//!
//! Kadłub, skrzydła i usterzenie zostają z równań (`a320`): kształt obu modeli różni się o centymetry, a własne
//! poszycie ma otwierane drzwi, przekroje i warianty. Każdy detal jest dosunięty do naszego poszycia
//! (plik `detale.olck`, format jak w `a320_ckmesh`).

use glam::{Mat4, Vec3};

use super::a320::{fus_row, node, wing_chord, wing_pt, Part, DX, DY};
use super::a320_ckmesh;
use crate::geom::{MeshBuilder, F_SKIN};

/// Numery obiektów w pliku.
mod obj {
    pub const PYLON: u8 = 1;
    pub const TRACK_OUT: u8 = 2;
    pub const TRACK_MID: u8 = 3;
    pub const TRACK_IN: u8 = 4;
    pub const ANTENNA: u8 = 6;
    pub const WIPER: u8 = 8;
    pub const PROBE: u8 = 9;
    pub const STRIP: u8 = 10;
    pub const STRAKE: u8 = 11;
}

/// Podzespół, węzeł (lewa strona; `true` – prawa ma następny numer) i flaga poszycia obiektu.
fn target(o: u8) -> (Part, u32, bool, u32) {
    match o {
        obj::PYLON | obj::STRAKE => (Part::Engine, node::STATIC, false, if o == obj::STRAKE { F_SKIN } else { 0 }),
        obj::TRACK_IN => (Part::Wing, node::TRACK, true, 0),
        obj::TRACK_MID => (Part::Wing, node::TRACK + 2, true, 0),
        obj::TRACK_OUT => (Part::Wing, node::TRACK + 4, true, 0),
        obj::ANTENNA | obj::PROBE => (Part::Fuselage, node::STATIC, false, F_SKIN),
        obj::WIPER => (Part::Cockpit, node::STATIC, false, F_SKIN),
        obj::STRIP => (Part::Radar, node::RADOME, false, F_SKIN),
        // odprowadzacze ładunków na nieruchomej końcówce skrzydła (jeden wypada jeszcze na lotce)
        _ => (Part::Wing, node::STATIC, false, 0),
    }
}

pub fn add(mesh: &mut MeshBuilder) {
    let from = mesh.verts.len();
    a320_ckmesh::add(mesh, a320_ckmesh::OUTER, 0, |lo, hi, o| {
        let c = 0.5 * (lo + hi);
        let (part, mut n, mut pair, skin) = target(o);
        // odprowadzacz przy z ≈ 16,04 m siedzi na lotce (12,7–16,3 m) i rusza się razem z nią
        if part == Part::Wing && n == node::STATIC && c.z.abs() < 16.2 {
            (n, pair) = (node::AILERON, true);
        }
        let n = if pair && c.z < 0.0 { n + 1 } else { n };
        // płetwy gondoli siedzą na osłonach wentylatora i odchylają się razem z nimi
        let n = if o == obj::STRAKE {
            let e = super::a320::engine_inlet();
            super::cfm56::N_COWL + if c.z < 0.0 { 2 } else { 0 } + if c.z.abs() < e.z { 1 } else { 0 }
        } else {
            n
        };
        // paski odgromowe owiewki są cieńsze i dłuższe niż w tym modelu – rysuje je `a320_radar`
        let m = if o == obj::STRIP { Mat4::ZERO } else if c.x - DX < 4.2 && matches!(o, obj::WIPER | obj::PROBE) { Mat4::from_translation(nose_shift(c)) } else { Mat4::IDENTITY };
        (part.id() | node::bits(n) | skin, m)
    });
    // pylony i dzioby owiewek kończą się na dolnym poszyciu skrzydła – nie wchodzą do zbiornika ani na wierzch
    for v in &mut mesh.verts[from..] {
        let z = v.pos[2].abs();
        if !(2.3..16.0).contains(&z) || v.part & 0xff == Part::Fuselage.id() || node::of(v.part) as u32 == node::AILERON {
            continue;
        }
        let (a, b) = (wing_chord(z, 0.0).x, wing_chord(z, 1.0).x);
        let s = (v.pos[0] - a) / (b - a);
        if (0.06..0.995).contains(&s) {
            v.pos[1] = v.pos[1].min(wing_pt(z, s, false).y - 0.002);
        }
    }
    // podstawy anten i kopuł na grzbiecie kończą się w grubości ściany – nie wystają z sufitu kabiny
    for v in &mut mesh.verts[from..] {
        let x = v.pos[0] - DX;
        if node::of(v.part) == 0 && v.pos[1] > 5.0 + DY && v.pos[2].abs() < 0.6 {
            v.pos[1] = v.pos[1].max(fus_row(x)[0] - 0.13 + DY);
        }
    }
    split_fairings(mesh, from);
}

/// Dzieli owiewki prowadnic na szwie: przód zostaje przy skrzydle, tył opada z klapą (`a320_flaps`).
fn split_fairings(mesh: &mut MeshBuilder, from: usize) {
    use super::a320_flaps::{seam, N_FAIR};
    use crate::geom::Vertex;
    let tag = |part: u32, n: u32| part & !node::bits(511) | node::bits(n);
    let tris = std::mem::take(&mut mesh.idx);
    for t in tris.chunks(3) {
        let v = [mesh.verts[t[0] as usize], mesh.verts[t[1] as usize], mesh.verts[t[2] as usize]];
        let n = node::of(v[0].part) as u32;
        if (t[0] as usize) < from || !(node::TRACK..node::TRACK + 6).contains(&n) {
            mesh.idx.extend_from_slice(t);
            continue;
        }
        let x0 = seam((n - node::TRACK) as usize / 2).x;
        // wąska szczelina między częściami
        for (front, cut) in [(true, x0 - 0.004), (false, x0 + 0.004)] {
            let d = |q: &Vertex| if front { cut - q.pos[0] } else { q.pos[0] - cut };
            let mut poly: Vec<Vertex> = Vec::new();
            for i in 0..3 {
                let (a, b) = (v[i], v[(i + 1) % 3]);
                let (da, db) = (d(&a), d(&b));
                if da >= 0.0 {
                    poly.push(a);
                }
                if (da >= 0.0) != (db >= 0.0) {
                    let k = da / (da - db);
                    let mix = |p: [f32; 3], q: [f32; 3]| std::array::from_fn(|i| p[i] + (q[i] - p[i]) * k);
                    poly.push(Vertex { pos: mix(a.pos, b.pos), nrm: mix(a.nrm, b.nrm), ..a });
                }
            }
            let k = mesh.verts.len() as u32;
            for q in &mut poly {
                q.part = tag(q.part, if front { N_FAIR + n - node::TRACK } else { n });
            }
            for i in 2..poly.len() as u32 {
                mesh.idx.extend([k, k + i - 1, k + i]);
            }
            mesh.verts.extend(poly);
        }
    }
}

/// Obrys nosa, do którego dosunięto detale w pliku (x, góra, spód, półszerokość, środek); obecny jest wyższy.
const FILE_NOSE: [[f32; 5]; 9] = [
    [0.75, 4.086, 2.450, 0.809, 3.363],
    [1.25, 4.305, 2.281, 1.062, 3.403],
    [1.75, 4.750, 2.159, 1.278, 3.489],
    [2.25, 5.175, 2.064, 1.474, 3.555],
    [2.75, 5.424, 1.991, 1.633, 3.694],
    [3.25, 5.619, 1.990, 1.734, 3.728],
    [3.75, 5.745, 1.967, 1.796, 3.797],
    [4.25, 5.853, 1.940, 1.850, 3.850],
    [4.75, 5.927, 1.926, 1.890, 3.880],
];

/// Przesunięcie detalu o środku `c` z dawnego obrysu nosa na obecny.
fn nose_shift(c: Vec3) -> Vec3 {
    let (x, y) = (c.x - DX, c.y - DY);
    let i = FILE_NOSE.iter().position(|r| r[0] >= x).unwrap_or(FILE_NOSE.len() - 1).max(1);
    let (a, b) = (FILE_NOSE[i - 1], FILE_NOSE[i]);
    let k = ((x - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    let old: [f32; 5] = std::array::from_fn(|j| a[j] + (b[j] - a[j]) * k);
    let new = fus_row(x);
    // to samo miejsce na obwodzie: ułamek wysokości nad (pod) środkiem i ułamek szerokości
    let (up, was) = if y >= old[4] { ((y - old[4]) / (old[1] - old[4]), new[0] - new[3]) } else { ((y - old[4]) / (old[4] - old[2]), new[3] - new[1]) };
    Vec3::new(0.0, new[3] + up * was - y, c.z * (new[2] / old[3] - 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::a320::fus_point;

    #[test]
    fn details_sit_on_our_airframe() {
        let (v, _) = a320_ckmesh::load(a320_ckmesh::OUTER);
        let of = |o: u8| v.iter().filter(move |r| r.obj == o).map(|r| r.pos);
        // anteny i kopuły na grzbiecie: podstawa zanurzona w poszyciu, wierzchołek nad nim
        let top = fus_point(18.0, 0.0).0 + DY;
        let (lo, hi) = of(obj::ANTENNA).filter(|p| p.y > 0.0).fold((9f32, -9f32), |(a, b), p| (a.min(p.y), b.max(p.y)));
        assert!(lo < top && hi > top + 0.05 && hi < top + 0.5, "{lo} {hi} / {top}");
        // pylon: dół w gondoli, góra w skrzydle
        let (lo, hi) = of(obj::PYLON).fold((9f32, -9f32), |(a, b), p| (a.min(p.y), b.max(p.y)));
        assert!(lo < 1.92 + 1.0 + DY && hi > wing_pt(5.77, 0.2, false).y, "{lo} {hi}");
        // owiewki prowadnic zaczynają się pod skrzydłem i kończą za krawędzią spływu
        for (o, z) in [(obj::TRACK_IN, 4.89), (obj::TRACK_MID, 8.3), (obj::TRACK_OUT, 11.92)] {
            assert!(of(o).any(|p| p.x > wing_pt(z, 1.0, true).x + 0.2), "prowadnica {o}");
            assert!(of(o).all(|p| (p.z.abs() - z).abs() < 0.35));
        }
    }
}
