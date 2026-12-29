//! Siatki z modelu „A320 Cockpit 2” (davidmarton1987, CC-BY 4.0 – patrz CREDITS.md): kokpit z teksturami
//! paneli i podwozie. Pliki `.olck` to wycinki modelu (bez kadłuba, silników LEAP i malowania) przeliczone
//! na układ programu: x od nosa ku ogonowi, y w górę, z dodatnie w lewo, skala 1:1 (metry), skompresowane
//! zlibem. Układ: „OLCK”, liczba wierzchołków, indeksów i obiektów (u32), wierzchołki (położenie 3×f32,
//! normalna 3×i8, współrzędne tekstury 2×f32, materiał u8, obiekt u8), indeksy (u32).
//!
//! Tekstury (pliki JPEG) łączy w jeden atlas [`crate::render::tex`]; tu współrzędne tekstury każdego
//! materiału przechodzą na jego prostokąt w atlasie i trafiają do koloru wierzchołka (16 bitów na oś).

use glam::{Mat4, Vec3};

use crate::geom::{MeshBuilder, Vertex, T_CABIN};

/// Kokpit (panele, pedestał, panel górny, konsole, fotele, ściany, podłoga).
pub const COCKPIT: &[u8] = include_bytes!("../../assets/a320_cockpit/kokpit.olck");
/// Podwozie: goleń przednia i dwie główne z kołami, zastrzałami i osłonami goleni.
pub const GEAR: &[u8] = include_bytes!("../../assets/a320_gear/podwozie.olck");
/// Detale zewnętrzne z modelu „Airbus A320-200” (Dlourine) – zob. `a320_outer`.
pub const OUTER: &[u8] = include_bytes!("../../assets/a320_outer/detale.olck");

/// Rozmiar atlasu kokpitu (piksele).
pub const ATLAS: [u32; 2] = [4096, 3072];

/// Tekstury w atlasie: plik, lewy górny róg i bok (kwadrat, piksele).
pub const IMAGES: [(&[u8], u32, u32, u32); 6] = [
    (include_bytes!("../../assets/a320_cockpit/panele.jpg"), 0, 0, 2048),
    (include_bytes!("../../assets/a320_cockpit/czesci.jpg"), 2048, 0, 2048),
    (include_bytes!("../../assets/a320_cockpit/lampki.jpg"), 0, 2048, 1024),
    (include_bytes!("../../assets/a320_cockpit/sciany.jpg"), 1024, 2048, 1024),
    (include_bytes!("../../assets/a320_cockpit/podloga.jpg"), 2048, 2048, 512),
    (include_bytes!("../../assets/a320_gear/podwozie.jpg"), 2560, 2048, 1024),
];

/// Materiał modelu → numer tekstury w [`IMAGES`] albo kolor jednolity (sRGB i połysk).
fn material(m: u8) -> Result<usize, [u8; 4]> {
    match m {
        5 => Ok(0),
        6 => Ok(1),
        3 => Ok(2),
        4 => Ok(3),
        7 => Ok(4),
        9 => Ok(5),
        // tkanina foteli (drobny wzór granatowej tkaniny)
        2 => Err([0x24, 0x33, 0x5e, 70]),
        // osłony goleni głównych – malowane jak spód samolotu
        10 => Err([0xdf, 0xe2, 0xe6, 70]),
        // detale zewnętrzne: lakier kadłuba, lakier skrzydła, czarne części, metal
        20 => Err([0xf2, 0xf3, 0xf5, 140]),
        21 => Err([0xd9, 0xdc, 0xe0, 115]),
        22 => Err([0x26, 0x29, 0x2d, 60]),
        23 => Err([0x9b, 0xa1, 0xa8, 120]),
        _ => Err([0xc4, 0xc8, 0xcc, 70]),
    }
}

/// Wierzchołek modelu po rozpakowaniu.
pub struct Raw {
    pub pos: Vec3,
    pub nrm: Vec3,
    pub uv: [f32; 2],
    pub mat: u8,
    pub obj: u8,
}

/// Rozpakowana siatka: wierzchołki i trójkąty.
pub fn load(data: &[u8]) -> (Vec<Raw>, Vec<u32>) {
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib(data).expect("plik .olck: uszkodzony");
    assert_eq!(&raw[0..4], b"OLCK");
    let u32_at = |o: usize| u32::from_le_bytes(raw[o..o + 4].try_into().unwrap());
    let f32_at = |o: usize| f32::from_le_bytes(raw[o..o + 4].try_into().unwrap());
    let (nv, ni) = (u32_at(4) as usize, u32_at(8) as usize);
    const STRIDE: usize = 12 + 3 + 8 + 2;
    let mut verts = Vec::with_capacity(nv);
    for k in 0..nv {
        let o = 16 + k * STRIDE;
        let n = |i: usize| raw[o + 12 + i] as i8 as f32 / 127.0;
        verts.push(Raw {
            pos: Vec3::new(f32_at(o), f32_at(o + 4), f32_at(o + 8)),
            nrm: Vec3::new(n(0), n(1), n(2)).normalize_or(Vec3::Y),
            uv: [f32_at(o + 15), f32_at(o + 19)],
            mat: raw[o + 23],
            obj: raw[o + 24],
        });
    }
    let io = 16 + nv * STRIDE;
    let idx = (0..ni).map(|k| u32_at(io + k * 4)).collect();
    (verts, idx)
}

/// Spójne bryły siatki: numer bryły każdego wierzchołka (łączone wspólnymi trójkątami i tym samym położeniem
/// – szwy tekstury rozdzielają wierzchołki) i ich obrys (najmniejszy, największy narożnik).
fn bodies(verts: &[Raw], idx: &[u32]) -> (Vec<u32>, Vec<(Vec3, Vec3)>) {
    let mut par: Vec<u32> = (0..verts.len() as u32).collect();
    fn root(par: &mut [u32], mut a: u32) -> u32 {
        while par[a as usize] != a {
            par[a as usize] = par[par[a as usize] as usize];
            a = par[a as usize];
        }
        a
    }
    let join = |par: &mut Vec<u32>, a: u32, b: u32| {
        let (ra, rb) = (root(par, a), root(par, b));
        if ra != rb {
            par[rb as usize] = ra;
        }
    };
    for t in idx.chunks(3) {
        join(&mut par, t[0], t[1]);
        join(&mut par, t[0], t[2]);
    }
    let mut seen = std::collections::HashMap::new();
    for (k, r) in verts.iter().enumerate() {
        let key = (r.pos * 10000.0).round().as_ivec3();
        if let Some(&o) = seen.get(&key) {
            join(&mut par, o, k as u32);
        } else {
            seen.insert(key, k as u32);
        }
    }
    let lab: Vec<u32> = (0..verts.len() as u32).map(|k| root(&mut par, k)).collect();
    let mut bb = vec![(Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)); verts.len()];
    for (k, r) in verts.iter().enumerate() {
        let b = &mut bb[lab[k] as usize];
        b.0 = b.0.min(r.pos);
        b.1 = b.1.max(r.pos);
    }
    (lab, bb)
}

/// Dokłada siatkę `data` do siatki samolotu. `node` wybiera węzeł bryły z jej obrysu (najmniejszy, największy
/// narożnik) i numeru obiektu modelu – 0 to część nieruchoma – oraz przesunięcie, z jakim bryła trafia do
/// siatki (np. goleń ugięta na postoju; zwykle macierz jednostkowa).
pub fn add(mesh: &mut MeshBuilder, data: &[u8], part: u32, node: impl Fn(Vec3, Vec3, u8) -> (u32, Mat4)) {
    let (verts, idx) = load(data);
    let (lab, bb) = bodies(&verts, &idx);
    let enc = |v: f32| {
        let q = (v.clamp(0.0, 1.0) * 65535.0).round() as u32;
        [(q >> 8) as u8, (q & 255) as u8]
    };
    let vertex = |r: &Raw, bits: u32, m: &Mat4| {
        let (col, flags) = match material(r.mat) {
            Ok(t) => {
                let (_, x0, y0, s) = IMAGES[t];
                // współrzędne poza 0–1 (kilka obiektów wychodzi o włos) – przycięte do prostokąta tekstury
                let u = (x0 as f32 + r.uv[0].clamp(0.0, 1.0) * s as f32) / ATLAS[0] as f32;
                let v = (y0 as f32 + r.uv[1].clamp(0.0, 1.0) * s as f32) / ATLAS[1] as f32;
                let (a, b) = (enc(u), enc(v));
                ([a[0], a[1], b[0], b[1]], T_CABIN)
            }
            Err(c) => (c, 0),
        };
        Vertex { pos: m.transform_point3(r.pos).to_array(), nrm: m.transform_vector3(r.nrm).to_array(), col, part: part | flags | bits }
    };
    let mut body_node = std::collections::HashMap::new();
    let mut node_of = |b: u32, obj: u8| *body_node.entry(b).or_insert_with(|| node(bb[b as usize].0, bb[b as usize].1, obj));
    // wierzchołki części nieruchomych wspólne; trójkąty ruchomych brył dostają własne (z bitami węzła)
    // (wspólne wierzchołki trafiają do siatki dopiero przy pierwszym użyciu – bez osieroconych punktów)
    let mut shared = vec![u32::MAX; verts.len()];
    for t in idx.chunks(3) {
        let (bits, m) = node_of(lab[t[0] as usize], verts[t[0] as usize].obj);
        if bits == 0 && m == Mat4::IDENTITY {
            for &i in t {
                if shared[i as usize] == u32::MAX {
                    shared[i as usize] = mesh.verts.len() as u32;
                    mesh.verts.push(vertex(&verts[i as usize], 0, &Mat4::IDENTITY));
                }
                mesh.idx.push(shared[i as usize]);
            }
            continue;
        }
        let (a, b, c) = (&verts[t[0] as usize], &verts[t[1] as usize], &verts[t[2] as usize]);
        let k = mesh.verts.len() as u32;
        mesh.verts.extend([vertex(a, bits, &m), vertex(b, bits, &m), vertex(c, bits, &m)]);
        mesh.idx.extend([k, k + 1, k + 2]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cockpit_mesh_in_the_nose() {
        let (v, i) = load(COCKPIT);
        assert!(v.len() > 500_000 && i.len() % 3 == 0);
        assert!(i.iter().all(|&k| (k as usize) < v.len()));
        // cały kokpit między nosem a kabiną pasażerską
        let (mn, mx) = v.iter().fold((Vec3::splat(1e9), Vec3::splat(-1e9)), |(a, b), r| (a.min(r.pos), b.max(r.pos)));
        assert!(mn.x > -17.0 && mx.x < -13.9, "{mn} {mx}");
        assert!(mx.z < 1.8 && mn.z > -1.8);
    }

    #[test]
    fn gear_mesh_under_the_plane() {
        let (v, i) = load(GEAR);
        assert!(v.len() > 50_000 && i.iter().all(|&k| (k as usize) < v.len()));
        // koła główne przy z ≈ ±3,9 m, przednie pod nosem; wszystko pod kadłubem
        let (mn, mx) = v.iter().fold((Vec3::splat(1e9), Vec3::splat(-1e9)), |(a, b), r| (a.min(r.pos), b.max(r.pos)));
        assert!(mn.x > -14.2 && mx.x < 0.5 && mx.y < -0.7, "{mn} {mx}");
        assert!((mx.z - 4.53).abs() < 0.05 && (mn.z + 4.53).abs() < 0.05, "{mn} {mx}");
    }
}

